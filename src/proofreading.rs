//! Local spelling candidates. The phonetic key is a search index, not a
//! pronunciation or grammar analysis. Replacements always target verified text.
use std::{
    collections::BTreeSet,
    io::{Cursor, Read},
    sync::{Arc, OnceLock, RwLock},
};
use wordcraft_doc::{Document, Pos, StoryRef};
use wordcraft_engine::{Selection, Session};

struct Word {
    text: String,
    rank: u8,
}
pub struct Lexicon {
    words: Vec<Word>,
    keys: Vec<(String, usize)>,
    personal: RwLock<BTreeSet<String>>,
}
static LOCAL: OnceLock<Result<Arc<Lexicon>, String>> = OnceLock::new();
#[derive(Clone, Debug)]
pub struct Candidate {
    pub word: String,
    pub phonetic: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub at: Pos,
    pub end: usize,
    pub original: String,
}
#[derive(Clone, Debug)]
pub struct Issue {
    pub target: Target,
    pub suggestions: Vec<Candidate>,
}

pub fn fold(word: &str) -> String {
    crate::library::normalize(word).replace('’', "\'")
}
pub fn phonetic_key(word: &str) -> String {
    let mut s = fold(word).replace(['’', '\'', '-'], "");
    if s.ends_with('s') || s.ends_with('x') {
        s.pop();
    }
    for (a, b) in [
        ("ction", "ksion"),
        ("ph", "f"),
        ("eau", "o"),
        ("au", "o"),
        ("qu", "k"),
        ("ck", "k"),
        ("ch", "sh"),
        ("tion", "sion"),
        ("x", "ks"),
        ("y", "i"),
        ("h", ""),
    ] {
        s = s.replace(a, b);
    }
    let chars = s.chars().collect::<Vec<_>>();
    let mut out = String::new();
    for (i, c) in chars.iter().copied().enumerate() {
        let next = chars.get(i + 1).copied().unwrap_or(' ');
        let c = match c {
            'c' if "eiy".contains(next) => 's',
            'c' => 'k',
            'g' if "eiy".contains(next) => 'j',
            c => c,
        };
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    if out.ends_with('e') {
        out.pop();
    }
    out
}
fn personal_path() -> std::path::PathBuf {
    crate::storage::data_dir().join("mes-mots.json")
}
impl Lexicon {
    /// Call from a worker: the full dictionary is never built during typing.
    pub fn local() -> Result<Arc<Self>, String> {
        LOCAL.get_or_init(|| Self::load().map(Arc::new)).clone()
    }
    fn load() -> Result<Self, String> {
        let mut zip = zip::ZipArchive::new(Cursor::new(include_bytes!(
            "../assets/lexicon/fr-school.zip"
        )))
        .map_err(|e| e.to_string())?;
        let file = zip.by_name("words.tsv").map_err(|e| e.to_string())?;
        if file.size() > 96 * 1024 * 1024 {
            return Err("Lexique trop volumineux".into());
        }
        let mut text = String::new();
        file.take(96 * 1024 * 1024)
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())?;
        let words = text
            .lines()
            .filter_map(|line| {
                let (w, r) = line.split_once('\t')?;
                Some(Word {
                    text: w.into(),
                    rank: r.parse().ok()?,
                })
            })
            .collect::<Vec<_>>();
        if words.len() < 100_000 {
            return Err("Lexique local incomplet".into());
        }
        let mut keys = words
            .iter()
            .enumerate()
            .map(|(i, w)| (phonetic_key(&w.text), i))
            .collect::<Vec<_>>();
        keys.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        let personal = std::fs::read(personal_path())
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Ok(Self {
            words,
            keys,
            personal: RwLock::new(personal),
        })
    }
    pub fn len(&self) -> usize {
        self.words.len()
    }
    pub fn contains(&self, word: &str) -> bool {
        let w = word.to_lowercase().replace('’', "\'");
        self.words.binary_search_by(|a| a.text.cmp(&w)).is_ok()
            || self.personal.read().is_ok_and(|v| v.contains(&w))
    }
    pub fn add_personal(&self, word: &str) -> Result<(), String> {
        let word = word.trim().to_lowercase().replace('’', "'");
        if word.len() > 128
            || !word.chars().any(char::is_alphabetic)
            || !word
                .chars()
                .all(|c| c.is_alphabetic() || matches!(c, '-' | '\''))
        {
            return Err("Écris un seul mot.".into());
        }
        let path = personal_path();
        let mut words: BTreeSet<String> = match std::fs::read(&path) {
            Ok(b) => serde_json::from_slice(&b).map_err(|_| {
                "Le dictionnaire personnel est illisible ; son fichier est conservé.".to_string()
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeSet::new(),
            Err(e) => return Err(e.to_string()),
        };
        words.insert(word);
        std::fs::create_dir_all(path.parent().ok_or("Dossier absent")?)
            .map_err(|e| e.to_string())?;
        crate::storage::atomic_write(
            &path,
            &serde_json::to_vec_pretty(&words).map_err(|e| e.to_string())?,
        )?;
        *self.personal.write().map_err(|_| "Dictionnaire occupé")? = words;
        Ok(())
    }
    fn range(&self, key: &str, prefix: bool) -> std::ops::Range<usize> {
        let start = self.keys.partition_point(|(k, _)| k.as_str() < key);
        let mut end = start;
        while end < self.keys.len()
            && if prefix {
                self.keys[end].0.starts_with(key)
            } else {
                self.keys[end].0 == key
            }
        {
            end += 1;
            if prefix && end - start >= 10_000 {
                break;
            }
        }
        start..end
    }
    pub fn suggest(&self, word: &str, limit: usize) -> Vec<Candidate> {
        let folded = fold(word);
        let key = phonetic_key(word);
        if key.len() < 2 {
            return vec![];
        }
        let mut candidates = BTreeSet::new();
        for n in self.range(&key, false) {
            candidates.insert(self.keys[n].1);
        }
        if candidates.len() < limit {
            for n in self.range(
                &key[..key
                    .char_indices()
                    .nth(2)
                    .map(|(i, _)| i)
                    .unwrap_or(key.len())],
                true,
            ) {
                let (k, i) = &self.keys[n];
                if distance(k, &key, 2) <= 2 {
                    candidates.insert(*i);
                }
            }
        }
        let mut ranked = candidates
            .into_iter()
            .filter_map(|i| {
                let w = &self.words[i];
                let d = distance(&fold(&w.text), &folded, 4);
                let phonetic = phonetic_key(&w.text) == key;
                if d > 4 && !phonetic {
                    return None;
                }
                Some((
                    if phonetic { 0 } else { 1 },
                    d,
                    w.rank,
                    w.text.chars().count(),
                    &w.text,
                    phonetic,
                ))
            })
            .collect::<Vec<_>>();
        ranked.sort();
        ranked
            .into_iter()
            .take(limit)
            .map(|(_, _, _, _, w, p)| Candidate {
                word: case_like(w, word),
                phonetic: p,
            })
            .collect()
    }
    pub fn predict(&self, prefix: &str, limit: usize) -> Vec<Candidate> {
        let key = phonetic_key(prefix);
        let folded = fold(prefix);
        if folded.chars().count() < 2 {
            return vec![];
        }
        // A prefix ending in a silent e must keep that e while searching.
        let mut ids = BTreeSet::new();
        for k in [key.clone(), format!("{key}e")] {
            for n in self.range(&k, true) {
                let i = self.keys[n].1;
                if fold(&self.words[i].text).starts_with(&folded)
                    && self.words[i].text != prefix.to_lowercase()
                    && prediction_word(&self.words[i].text)
                {
                    ids.insert(i);
                }
            }
        }
        let mut ranked = ids
            .into_iter()
            .map(|i| {
                let w = &self.words[i];
                (
                    school_priority(&w.text),
                    w.rank,
                    w.text.chars().count(),
                    &w.text,
                )
            })
            .collect::<Vec<_>>();
        ranked.sort();
        if ranked.is_empty() {
            return if self.contains(prefix) {
                vec![]
            } else {
                self.suggest(prefix, limit)
                    .into_iter()
                    .filter(|c| prediction_word(&c.word))
                    .collect()
            };
        }
        ranked
            .into_iter()
            .take(limit)
            .map(|(_, _, _, w)| Candidate {
                word: case_like(w, prefix),
                phonetic: false,
            })
            .collect()
    }
}
fn case_like(word: &str, original: &str) -> String {
    if original.chars().all(char::is_uppercase) {
        return word.to_uppercase();
    }
    if original.chars().next().is_some_and(char::is_uppercase) {
        let mut c = word.chars();
        return c
            .next()
            .map(|v| v.to_uppercase().collect::<String>() + c.as_str())
            .unwrap_or_default();
    }
    word.into()
}
fn distance(a: &str, b: &str, cap: usize) -> usize {
    let b = b.chars().collect::<Vec<_>>();
    let mut row = (0..=b.len()).collect::<Vec<_>>();
    for (i, c) in a.chars().enumerate() {
        let mut next = vec![i + 1];
        for (j, d) in b.iter().enumerate() {
            next.push(
                (next[j] + 1)
                    .min(row[j + 1] + 1)
                    .min(row[j] + usize::from(c != *d)),
            );
        }
        if next.iter().copied().min().unwrap_or(0) > cap {
            return cap + 1;
        }
        row = next;
    }
    row[b.len()]
}

pub fn word_at_caret(s: &Session) -> Option<Target> {
    if !s.sel.is_collapsed() {
        return None;
    }
    let at = s.sel.focus.clone();
    let p = s.doc.para_at(&at)?;
    let before = p.text.get(..at.off)?;
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, c)| c.is_alphabetic() || matches!(c, '\'' | '’'))
        .last()
        .map(|(i, _)| i)?;
    let end = p
        .text
        .get(at.off..)?
        .char_indices()
        .take_while(|(_, c)| c.is_alphabetic() || matches!(c, '\'' | '’'))
        .last()
        .map_or(at.off, |(i, c)| at.off + i + c.len_utf8());
    let raw = p.text.get(start..end)?;
    let (begin, stop) = word_bounds(raw);
    let mut begin = begin;
    if let Some((prefix, suffix)) = raw.get(begin..stop)?.split_once(['\'', '’']) {
        if matches!(
            prefix.to_lowercase().as_str(),
            "l" | "d" | "j" | "m" | "n" | "s" | "t" | "c" | "qu"
        ) {
            begin = stop - suffix.len();
        }
    }
    let end = start + stop;
    let start = start + begin;
    if start >= end {
        return None;
    }
    Some(Target {
        original: p.text.get(start..end)?.into(),
        at: Pos { off: start, ..at },
        end,
    })
}
pub fn scan(doc: &Document, selection: Option<&Selection>, lexicon: &Lexicon) -> Vec<Issue> {
    let stories = if let Some(sel) = selection {
        vec![sel.focus.story]
    } else {
        std::iter::once(StoryRef::Body)
            .chain(
                doc.parts
                    .iter()
                    .filter(|(_, p)| p.kind == wordcraft_doc::PartKind::TextBox)
                    .map(|(id, _)| StoryRef::Part(*id)),
            )
            .collect()
    };
    let mut issues = Vec::new();
    for story in stories {
        for path in doc.para_paths(story) {
            if story == StoryRef::Body
                && path
                    .0
                    .first()
                    .and_then(|i| doc.body.get(*i as usize))
                    .and_then(|b| b.as_table())
                    .is_some_and(|t| t.props.caption.as_deref() == Some(crate::core::HEADER))
            {
                continue;
            }
            let Some(p) = doc.para(story, &path) else {
                continue;
            };
            let mut start = None;
            for (i, c) in p
                .text
                .char_indices()
                .chain(std::iter::once((p.text.len(), ' ')))
            {
                if c.is_alphabetic() || matches!(c, '\'' | '’') {
                    if start.is_none() {
                        start = Some(i);
                    }
                } else if let Some(a) = start.take() {
                    let raw = &p.text[a..i];
                    let (begin, stop) = word_bounds(raw);
                    let mut a = a + begin;
                    let i = a + stop - begin;
                    let mut word = &p.text[a..i];
                    if !lexicon.contains(word) {
                        if let Some((prefix, suffix)) = word.split_once(['\'', '’']) {
                            if matches!(
                                prefix.to_lowercase().as_str(),
                                "l" | "d" | "j" | "m" | "n" | "s" | "t" | "c" | "qu"
                            ) {
                                a = i - suffix.len();
                                word = suffix;
                            }
                        }
                    }
                    if word.chars().count() < 2
                        || word.chars().all(char::is_uppercase)
                        || lexicon.contains(word)
                    {
                        continue;
                    }
                    let at = Pos {
                        story,
                        path: path.clone(),
                        off: a,
                    };
                    if let Some(sel) = selection {
                        let (lo, hi) = sel.ordered();
                        if at.path < lo.path
                            || at.path > hi.path
                            || at.path == lo.path && a < lo.off
                            || at.path == hi.path && i > hi.off
                        {
                            continue;
                        }
                    }
                    issues.push(Issue {
                        target: Target {
                            at,
                            end: i,
                            original: word.into(),
                        },
                        suggestions: lexicon.suggest(word, 3),
                    });
                    if issues.len() >= 200 {
                        return issues;
                    }
                }
            }
        }
    }
    issues
}
pub fn replace(s: &mut Session, target: &Target, new_word: &str) -> Result<(), String> {
    let current = s
        .doc
        .para_at(&target.at)
        .and_then(|p| p.text.get(target.at.off..target.end));
    if current != Some(target.original.as_str()) {
        return Err("Le texte a changé : actualise les propositions.".into());
    }
    let before = s.edit_snapshot();
    s.checkpoint("Corriger un mot");
    s.sel = Selection {
        anchor: target.at.clone(),
        focus: Pos {
            off: target.end,
            ..target.at.clone()
        },
    };
    if let Err(e) = s.run("text.insert", &serde_json::json!({"text":new_word})) {
        s.restore(before);
        return Err(e.to_string());
    }
    Ok(())
}

// A teaching vocabulary priority, deliberately not presented as corpus frequency.
fn school_priority(word: &str) -> usize {
    const WORDS: &str = "fonction fonctions fonctionnement fonctionner géométrie géométrique définition propriété théorème parallèle périmètre diagonale triangle rectangle carré fraction proportionnalité conversion mesure longueur largeur hauteur volume masse aire angle symétrie translation rotation moyenne médiane étendue probabilité équation hypothèse résultat conclusion consigne connaissance connaître condition exemple exercice chapitre leçon évaluation vocabulaire histoire géographie français mathématiques sciences technologie anglais allemand espagnol cellule reproduction respiration photosynthèse circulation système énergie électricité lumière matière atome molécule expérience observation environnement population développement territoire révolution document analyse phrase argument question réponse cours titre auteur verbe adjectif sujet complément savoir comprendre apprendre expliquer décrire observer comparer calculer démontrer représenter écrire lire avec dans pour sans sous entre parce quand comment pourquoi être avoir faire pouvoir vouloir devoir dire";
    WORDS
        .split_whitespace()
        .position(|w| w == word)
        .unwrap_or(1000)
}
fn prediction_word(word: &str) -> bool {
    let word = word.to_lowercase();
    !matches!(
        word.as_str(),
        "con"
            | "cons"
            | "connard"
            | "connards"
            | "connasse"
            | "connasses"
            | "pute"
            | "putes"
            | "putain"
            | "salope"
            | "salopes"
            | "merde"
            | "merdes"
            | "enculer"
            | "enculé"
    ) && (word.chars().count() >= 4
        || matches!(
            word.as_str(),
            "de" | "des"
                | "du"
                | "et"
                | "en"
                | "est"
                | "une"
                | "un"
                | "sur"
                | "par"
                | "que"
                | "qui"
                | "les"
                | "la"
                | "le"
                | "ce"
                | "ces"
                | "cet"
                | "car"
                | "ou"
                | "où"
                | "pas"
        ))
}

fn word_bounds(word: &str) -> (usize, usize) {
    let start = word.len() - word.trim_start_matches(['\'', '’']).len();
    let end = word.trim_end_matches(['\'', '’']).len();
    (start.min(end), end)
}
