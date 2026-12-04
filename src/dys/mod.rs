//! Reversible reading adaptations. Text, objects and the protected school banner never change.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};
use wordcraft_doc::{
    Block, Document, Paragraph, Path, Pos, Run, StoryRef,
    props::{Align, Border, Borders, CharProps, LineSpacing, Rgb, TextColor},
    styles::{Style, StyleKind},
};
use wordcraft_engine::{Selection, Session};
pub mod language;
pub(crate) mod odt;
pub mod verification;
const KEY: &str = "Ergonatus.Ecrinator.Dys.v1";
const PREFIX: &str = "EcrDys";
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Colour {
    #[default]
    None,
    Syllables,
    Words,
    Lines2,
    Lines3,
    Sounds,
    Vowels,
    Confusions,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub typography: bool,
    pub font: String,
    pub size: f32,
    pub line: f32,
    pub letters: f32,
    pub words: f32,
    pub paragraphs: f32,
    pub colour: Colour,
    pub palette: u8,
    pub bands: u8,
    pub silent: bool,
    pub sounds_detailed: bool,
    pub digits: bool,
    pub syllable_underline: bool,
    pub oral: bool,
    pub group_doubles: bool,
    pub corrections: String,
    pub background: Option<Rgb>,
    pub landmarks: bool,
    pub keep_titles: bool,
    pub live: bool,
    pub whole: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            typography: true,
            font: "Arial".into(),
            size: 20.,
            line: 2.,
            letters: 0.,
            words: 0.,
            paragraphs: 8.,
            colour: Colour::None,
            palette: 0,
            bands: 0,
            silent: false,
            sounds_detailed: false,
            digits: false,
            syllable_underline: false,
            oral: true,
            group_doubles: false,
            corrections: String::new(),
            background: None,
            landmarks: false,
            keep_titles: true,
            live: true,
            whole: true,
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        correction_rules(&self.corrections)?;
        if !["Arial", "OpenDyslexic", "Borel"].contains(&self.font.as_str())
            || ![
                self.size,
                self.line,
                self.letters,
                self.words,
                self.paragraphs,
            ]
            .iter()
            .all(|v| v.is_finite())
            || !(10. ..=48.).contains(&self.size)
            || !(1. ..=3.).contains(&self.line)
            || !(0. ..=4.).contains(&self.letters)
            || !(0. ..=12.).contains(&self.words)
            || !(0. ..=24.).contains(&self.paragraphs)
            || self.bands > 2 || self.palette > 2
        {
            Err("Réglages de lecture invalides.".into())
        } else {
            Ok(())
        }
    }
    pub fn has_adaptations(&self) -> bool {
        self.typography
            || self.colour != Colour::None
            || self.bands > 0
            || self.silent
            || self.digits
            || self.syllable_underline
            || self.background.is_some()
            || self.landmarks
    }
    pub fn needs_language(&self) -> bool {
        self.colour == Colour::Syllables
            || self.colour == Colour::Sounds
            || self.silent
            || self.syllable_underline
    }
}
#[derive(Clone, Serialize, Deserialize)]
struct Record {
    original: Value,
    applied: Value,
}
#[derive(Clone, Serialize, Deserialize)]
struct Meta {
    version: u32,
    settings: Settings,
    records: BTreeMap<String, Record>,
    page_before: Option<Rgb>,
    page_applied: Option<Rgb>,
    #[serde(default)]
    borders_before: Vec<Option<Borders>>,
    #[serde(default)]
    borders_applied: Option<Borders>,
    #[serde(default)]
    presentation_only: bool,
    #[serde(default)]
    scopes: Vec<(Path, usize, usize)>,
}
impl Meta {
    fn fresh(doc: &Document, settings: Settings) -> Self {
        Self {
            version: 1,
            settings,
            records: BTreeMap::new(),
            page_before: doc.settings.page_color,
            page_applied: doc.settings.page_color,
            borders_before: doc
                .sections()
                .iter()
                .map(|(_, p)| p.page_borders.clone())
                .collect(),
            borders_applied: None,
            presentation_only: false,
            scopes: Vec::new(),
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub paragraphs: usize,
    pub words: usize,
    pub unknown: usize,
    pub lines: usize,
}
pub struct Prepared {
    pub doc: Document,
    pub stats: Stats,
}
fn read_meta(doc: &Document) -> Result<Option<Meta>, String> {
    let Some(data) = doc.custom_prop(KEY) else {
        return Ok(None);
    };
    if data.len() > 8_000_000 {
        return Err("Les réglages DYS du document sont trop volumineux.".into());
    }
    let m: Meta = serde_json::from_str(data).map_err(|_| "Réglages DYS du document illisibles")?;
    if m.version != 1 || m.records.len() > 6000 || m.scopes.len() > 6000 {
        return Err("Version ou quantité de réglages DYS non prise en charge.".into());
    }
    m.settings.validate()?;
    Ok(Some(m))
}
pub fn settings(doc: &Document) -> Option<Settings> {
    read_meta(doc).ok().flatten().map(|m| m.settings)
}
pub fn active(doc: &Document) -> bool {
    doc.custom_prop(KEY).is_some()
}
fn collect(
    blocks: &[Arc<Block>],
    path: &mut Vec<u32>,
    out: &mut Vec<(Path, Paragraph)>,
    depth: usize,
) {
    if depth > 24 {
        return;
    }
    for (i, b) in blocks.iter().enumerate() {
        path.push(i as u32);
        match b.as_ref() {
            Block::Para(p) => out.push((Path(path.clone()), p.clone())),
            Block::Table(t) => {
                if !t.props.content_locked
                    && t.props.caption.as_deref() != Some(crate::core::HEADER)
                    && !t
                        .props
                        .description
                        .as_deref()
                        .is_some_and(|s| s.starts_with("ecrinator-math-table"))
                {
                    for (r, row) in t.rows.iter().enumerate() {
                        for (c, cell) in row.cells.iter().enumerate() {
                            path.extend([r as u32, c as u32]);
                            collect(&cell.blocks, path, out, depth + 1);
                            path.truncate(path.len() - 2);
                        }
                    }
                }
            }
        }
        path.pop();
    }
}
fn paragraphs(doc: &Document) -> Vec<(Path, Paragraph)> {
    let mut v = Vec::new();
    collect(&doc.body, &mut Vec::new(), &mut v, 0);
    // Retention boxes deliberately stay smaller than the working digits.
    v.retain(|(_,p)|p.props.style.as_deref()!=Some(crate::arithmetic::CARRY_STYLE));
    v
}
fn decode<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| e.to_string())
}
// Revert only the fields still carrying our value. Later user formatting is retained.
fn restore<T: Serialize + serde::de::DeserializeOwned + Clone>(
    props: &T,
    meta: &Meta,
    fields: &[&str],
) -> Result<T, String> {
    let mut v = serde_json::to_value(props).map_err(|e| e.to_string())?;
    let Some(id) = v.get("style").and_then(Value::as_str) else {
        return Ok(props.clone());
    };
    let Some(r) = meta.records.get(id) else {
        return Ok(props.clone());
    };
    let Some(map) = v.as_object_mut() else {
        return Err("Style invalide".into());
    };
    for key in fields {
        if map.get(*key) == r.applied.get(*key) {
            match r.original.get(*key) {
                Some(value) => {
                    map.insert((*key).into(), value.clone());
                }
                None => {
                    map.remove(*key);
                }
            }
        }
    }
    decode(v)
}
const CF: &[&str] = &[
    "style",
    "font",
    "size",
    "sizeCs",
    "spacing",
    "color",
    "shading",
    "underline",
    "underlineColor",
];
const PF: &[&str] = &[
    "style",
    "lineSpacing",
    "spaceAfter",
    "align",
    "suppressHyphens",
];
fn restore_para(p: &mut Paragraph, m: &Meta) -> Result<(), String> {
    p.props = restore(&p.props, m, PF)?;
    p.mark = restore(&p.mark, m, CF)?;
    for r in &mut p.runs {
        r.props = restore(&r.props, m, CF)?;
    }
    p.normalize();
    p.touch();
    Ok(())
}
fn tagged(props: &CharProps) -> bool {
    props
        .style
        .as_deref()
        .is_some_and(|s| s.starts_with(PREFIX))
}
fn register<T: Serialize>(
    old: &T,
    new: &T,
    paragraph: bool,
    m: &mut Meta,
    styles: &mut Vec<Style>,
) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let original = serde_json::to_value(old).map_err(|e| e.to_string())?;
    let mut applied = serde_json::to_value(new).map_err(|e| e.to_string())?;
    let bytes = serde_json::to_vec(&(&original, &applied)).map_err(|e| e.to_string())?;
    let hash = Sha256::digest(bytes);
    let hex: String = hash[..12].iter().map(|v| format!("{v:02x}")).collect();
    let id = format!("{PREFIX}{}{hex}", if paragraph { "P" } else { "C" });
    if !m.records.contains_key(&id) {
        if m.records.len() >= 6000 {
            return Err("Ce document contient trop de styles DYS différents.".into());
        }
        let based_on = original
            .get("style")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let Some(map) = applied.as_object_mut() else {
            return Err("Style invalide".into());
        };
        map.insert("style".into(), Value::String(id.clone()));
        m.records.insert(id.clone(), Record { original, applied });
        styles.push(Style {
            id: id.clone(),
            name: "Écrinator · adaptation DYS".into(),
            kind: if paragraph {
                StyleKind::Paragraph
            } else {
                StyleKind::Character
            },
            based_on,
            hidden: true,
            ..Default::default()
        });
    }
    Ok(id)
}
pub fn clear_document(doc: &Document) -> Result<Document, String> {
    let Some(m) = read_meta(doc)? else {
        return Ok(doc.clone());
    };
    let mut out = doc.clone();
    for (path, mut p) in paragraphs(doc) {
        restore_para(&mut p, &m)?;
        *out.para_mut(StoryRef::Body, &path)
            .map_err(|e| e.to_string())? = p;
    }
    if out.settings.page_color == m.page_applied {
        out.settings.page_color = m.page_before;
    }
    if m.settings.landmarks {
        let mut i = 0;
        sections_mut(&mut out, &mut |p| {
            if p.page_borders == m.borders_applied {
                p.page_borders = m.borders_before.get(i).cloned().flatten();
            }
            i += 1;
        });
    }
    out.remove_custom_prop(KEY);
    out.styles.styles.retain(|s| !m.records.contains_key(&s.id));
    Ok(out)
}
fn selected_range(
    path: &Path,
    p: &Paragraph,
    sel: &Selection,
    whole: bool,
) -> Option<(usize, usize)> {
    if whole {
        return Some((0, p.text.len()));
    }
    if sel.is_collapsed() || sel.anchor.story != StoryRef::Body || sel.focus.story != StoryRef::Body
    {
        return None;
    }
    let (a, b) = sel.ordered();
    if *path < a.path || *path > b.path {
        return None;
    }
    let start = if *path == a.path {
        a.off.min(p.text.len())
    } else {
        0
    };
    let end = if *path == b.path {
        b.off.min(p.text.len())
    } else {
        p.text.len()
    };
    (p.text.is_char_boundary(start) && p.text.is_char_boundary(end) && end >= start)
        .then_some((start, end))
}
fn is_title(doc: &Document, p: &Paragraph) -> bool {
    p.props.outline_level.is_some_and(|v| v < 9)
        || p.props.style.as_deref().is_some_and(|s| {
            s.starts_with("Heading")
                || s == crate::core::CHAPTER
                || doc
                    .styles
                    .get(s)
                    .is_some_and(|t| t.para.outline_level.is_some_and(|v| v < 9))
        })
}
pub fn palette(n:usize)->Rgb{palette_for(0,n)}
pub fn palette_for(choice:u8,n:usize)->Rgb{
 let colours=match choice{1=>[Rgb(131,73,0),Rgb(94,50,135),Rgb(0,102,108)],2=>[Rgb(35,45,58),Rgb(151,34,74),Rgb(0,105,86)],_=>[Rgb(127,40,125),Rgb(0,105,82),Rgb(151,65,0)]};colours[n%3]
}
fn digit_colours(text: &str) -> BTreeMap<usize, Rgb> {
    let mut result = BTreeMap::new();
    let chars: Vec<_> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].1.is_ascii_digit() {
            i += 1;
            continue;
        }
        let begin = i;
        while i < chars.len()
            && (chars[i].1.is_ascii_digit()
                || matches!(chars[i].1, ',' | '.' | ' ' | '\u{00a0}' | '\u{202f}'))
        {
            i += 1;
        }
        let end = i;
        let decimal = (begin..end).find(|&j| matches!(chars[j].1, ',' | '.'));
        let stop = decimal.unwrap_or(end);
        let mut place = 0;
        for j in (begin..stop).rev() {
            if chars[j].1.is_ascii_digit() {
                result.insert(
                    chars[j].0,
                    [Rgb(28, 76, 175), Rgb(176, 41, 51), Rgb(0, 117, 83)][place % 3],
                );
                place += 1;
            }
        }
        if let Some(d) = decimal {
            let mut frac = 0;
            for j in d + 1..end {
                if chars[j].1.is_ascii_digit() {
                    result.insert(
                        chars[j].0,
                        [Rgb(176, 41, 51), Rgb(0, 117, 83), Rgb(28, 76, 175)][frac % 3],
                    );
                    frac += 1;
                }
            }
        }
    }
    result
}
/// Build on a clone, usually in a worker. `refresh` confines the update to existing DYS spans.
pub fn prepare(
    doc: &Document,
    selection: &Selection,
    s: &Settings,
    refresh: bool,
) -> Result<Prepared, String> {
    s.validate()?;
    if !s.has_adaptations() {
        return Ok(Prepared {
            doc: clear_document(doc)?,
            stats: Stats::default(),
        });
    }
    let previous = read_meta(doc)?;
    let before = paragraphs(doc);
    let mut targets = BTreeMap::new();
    for (path, p) in &before {
        let mut base = p.clone();
        if let Some(old) = &previous {
            restore_para(&mut base, old)?;
        }
        if s.keep_titles && is_title(doc, &base) {
            continue;
        }
        let ranges: Vec<_> = if refresh && !s.whole && previous.as_ref().is_some_and(|m|m.presentation_only) {
            previous.as_ref().into_iter().flat_map(|m|&m.scopes).filter(|(at,a,b)|at==path && *a<=*b && *b<=p.text.len() && p.text.is_char_boundary(*a) && p.text.is_char_boundary(*b)).map(|(_,a,b)|(*a,*b)).collect()
        } else if refresh && !s.whole {
            p.run_ranges()
                .filter(|(_, c)| tagged(c))
                .map(|(r, _)| (r.start, r.end))
                .collect()
        } else {
            selected_range(path, p, selection, s.whole)
                .into_iter()
                .collect()
        };
        if !ranges.is_empty() {
            targets.insert(path.clone(), ranges);
        }
    }
    if targets.is_empty() {
        return Err("Sélectionne du texte dans le cours, ou choisis Tout le cours.".into());
    }
    let mut out = clear_document(doc)?;
    let mut m = Meta::fresh(&out, s.clone());
    m.scopes=targets.iter().flat_map(|(p,r)|r.iter().map(|(a,b)|(p.clone(),*a,*b))).collect();
    if let Some(old) = previous {
        m.page_before = old.page_before;
    }
    let mut styles = Vec::new();
    let mut stats = Stats::default();
    let mut analyses = BTreeMap::new();
    if s.needs_language() {
        let items: Vec<_> = paragraphs(&out)
            .into_iter()
            .filter(|(p, _)| targets.contains_key(p))
            .collect();
        let texts: Vec<_> = items.iter().map(|(_, p)| p.text.clone()).collect();
        let all = language::analyse(&texts, s.oral, s.group_doubles)?;
        for ((path, paragraph), mut analysis) in items.into_iter().zip(all) {
            apply_corrections(&paragraph.text,&mut analysis,if s.oral{"triangle = tri/angle\ntriangles = tri/angles\npropriété = pro/pri/é/té\npropriétés = pro/pri/é/tés"}else{"triangle = tri/an/gle\ntriangles = tri/an/gles\npropriété = pro/pri/é/té\npropriétés = pro/pri/é/tés"})?;
            apply_corrections(&paragraph.text, &mut analysis, &s.corrections)?;
            stats.unknown += analysis.unknown;
            analyses.insert(path, analysis);
        }
    }
    for (path, mut p) in paragraphs(&out) {
        let Some(ranges) = targets.get(&path) else {
            continue;
        };
        stats.paragraphs += 1;
        let old = p.props.clone();
        let mut next = old.clone();
        if s.typography {
            next.line_spacing = Some(LineSpacing::Multiple(s.line));
            next.space_after = Some(s.paragraphs);
            next.suppress_hyphens = Some(true);
            next.align = Some(Align::Left);
        }
        next.style = Some(register(&old, &next, true, &mut m, &mut styles)?);
        p.props = next;
        let analysis = analyses.get(&path);
        let digits = digit_colours(&p.text);
        let (words, n) = word_colours(&p.text);
        stats.words += n;
        let mut runs = Vec::<Run>::new();
        for (off, ch) in p.text.char_indices() {
            let original = p.props_of_char(off).clone();
            let mut c = original.clone();
            let eligible = ranges.iter().any(|(a, b)| off >= *a && off < *b)
                && ch != '\u{fffc}'
                && !ch.is_control();
            if eligible {
                if s.typography {
                    c.font = Some(s.font.clone());
                    c.size = Some(s.size);
                    c.size_cs = Some(s.size);
                    c.spacing = Some(
                        s.letters
                            + if ch == ' ' || ch == '\u{a0}' {
                                s.words
                            } else {
                                0.
                            },
                    );
                }
                match s.colour {
                    Colour::Words => {
                        if let Some(i) = words.get(&off) {
                            c.color = Some(TextColor::Rgb(palette_for(s.palette,*i % 2)));
                        }
                    }
                    Colour::Vowels => {
                        if ch.is_alphabetic() {
                            c.color = Some(TextColor::Rgb(
                                if "aeiouyàâäæéèêëîïôöœùûüÿ"
                                    .contains(ch.to_lowercase().next().unwrap_or(ch))
                                {
                                    palette_for(s.palette,0)
                                } else {
                                    palette_for(s.palette,1)
                                },
                            ));
                        }
                    }
                    Colour::Confusions => {
                        if let Some(i) = "bdpq"
                            .chars()
                            .position(|v| Some(v) == ch.to_lowercase().next())
                        {
                            c.color = Some(TextColor::Rgb(
                                [palette_for(s.palette,0), palette_for(s.palette,1), palette_for(s.palette,2), Rgb(112, 59, 153)][i],
                            ));
                        }
                    }
                    _ => {}
                }
                if let Some(a) = analysis {
                    for span in a.spans.iter().filter(|v| v.start <= off && off < v.end) {
                        if span.kind == "syllable" {
                            if s.colour == Colour::Syllables {
                                c.color = Some(TextColor::Rgb(palette_for(s.palette,span.group % 2)));
                            }
                            if s.syllable_underline {
                                c.underline = Some(if span.group % 2 == 0 {
                                    wordcraft_doc::props::Underline::Single
                                } else {
                                    wordcraft_doc::props::Underline::Dotted
                                });
                            }
                        }
                        if span.kind == "sound" {
                            if s.colour == Colour::Sounds
                                && !span.code.starts_with('#')
                                && span.code != "verb_3p"
                                && span.code != "q_caduc"
                            {
                                c.color = Some(TextColor::Rgb(if s.sounds_detailed {
                                    detailed_sound_colour(&span.code)
                                } else {
                                    sound_colour(&span.code)
                                }));
                            }
                            if s.silent
                                && (span.code.starts_with('#')
                                    || span.code == "verb_3p"
                                    || span.code == "q_caduc")
                                && ch.is_alphabetic()
                            {
                                c.color = Some(TextColor::Rgb(Rgb(108, 114, 125)));
                            }
                        }
                    }
                }
                if s.digits {
                    if let Some(colour) = digits.get(&off) {
                        c.color = Some(TextColor::Rgb(*colour));
                    }
                }
                c.style = Some(register(&original, &c, false, &mut m, &mut styles)?);
            }
            if let Some(last) = runs.last_mut().filter(|r| r.props == c) {
                last.len += ch.len_utf8();
            } else {
                runs.push(Run {
                    len: ch.len_utf8(),
                    props: c,
                });
            }
        }
        p.runs = runs;
        if s.typography && (p.text.is_empty() || s.whole) {
            let old = p.mark.clone();
            let mut c = old.clone();
            c.font = Some(s.font.clone());
            c.size = Some(s.size);
            c.spacing = Some(s.letters);
            c.style = Some(register(&old, &c, false, &mut m, &mut styles)?);
            p.mark = c;
        }
        p.touch();
        *out.para_mut(StoryRef::Body, &path)
            .map_err(|e| e.to_string())? = p;
    }
    out.settings.page_color = s.background;
    m.page_applied = s.background;
    if s.landmarks {
        let line = |c| {
            Some(Border {
                color: Some(c),
                ..Border::single(1.5)
            })
        };
        let borders = Borders {
            top: line(Rgb(35, 89, 185)),
            bottom: line(Rgb(139, 88, 45)),
            left: line(Rgb(0, 118, 84)),
            right: line(Rgb(180, 43, 56)),
            ..Default::default()
        };
        m.borders_applied = Some(borders.clone());
        sections_mut(&mut out, &mut |p| p.page_borders = Some(borders.clone()));
    }
    out.styles.styles.extend(styles.drain(..));
    if matches!(s.colour, Colour::Lines2 | Colour::Lines3) || s.bands > 0 {
        let mut session = Session::new(out);
        let layout = session.layout().clone();
        out = session.doc;
        let mut seen = BTreeMap::new();
        let mut index = 0;
        for page in &layout.pages {
            for item in &page.items {
                if let wordcraft_engine::layout::Placed::Lines {
                    story: StoryRef::Body,
                    path,
                    para,
                    l0,
                    l1,
                    ..
                } = item
                {
                    let Some(ranges) = targets.get(path) else {
                        continue;
                    };
                    for line in para.lines.get(*l0..*l1).unwrap_or(&[]) {
                        if seen.insert((path.clone(), line.start), ()).is_some() {
                            continue;
                        }
                        let a = line.start;
                        let b = line.stop;
                        let band_index = index;
                        index += 1;
                        let mut p = out
                            .para_at(&Pos::new(StoryRef::Body, path.clone(), 0))
                            .cloned()
                            .ok_or("Paragraphe absent")?;
                        let text = p.text.clone();
                        for (off, ch) in text.char_indices().filter(|(o, _)| {
                            *o >= a && *o < b && ranges.iter().any(|(x, y)| *o >= *x && *o < *y)
                        }) {
                            if ch == '\u{fffc}' {
                                continue;
                            }
                            let mut c = p.props_of_char(off).clone();
                            let original = restore(&c, &m, CF)?;
                            if matches!(s.colour, Colour::Lines2 | Colour::Lines3) {
                                c.color =
                                    Some(TextColor::Rgb(palette_for(s.palette,if s.colour == Colour::Lines2 {
                                        [0, 2][band_index % 2]
                                    } else {
                                        band_index % 3
                                    })));
                            }
                            if s.bands > 0 {
                                c.shading = Some(if band_index % 2 == 0 {
                                    Rgb(255, 245, 191)
                                } else if s.bands == 2 {
                                    Rgb(230, 235, 241)
                                } else {
                                    Rgb(255, 255, 255)
                                });
                            }
                            c.style = Some(register(&original, &c, false, &mut m, &mut styles)?);
                            p.format(off, off + ch.len_utf8(), &|v| *v = c.clone())
                                .map_err(|e| e.to_string())?;
                        }
                        *out.para_mut(StoryRef::Body, path)
                            .map_err(|e| e.to_string())? = p;
                    }
                }
            }
        }
        stats.lines = index;
        out.styles.styles.extend(styles.drain(..));
    }
    object_typography(&mut out,s);
    let data = serde_json::to_string(&m).map_err(|e| e.to_string())?;
    out.set_custom_prop(KEY, &data);
    Ok(Prepared { doc: out, stats })
}
pub fn commit(s: &mut Session, prepared: Prepared, automatic: bool) {
    if !automatic {
        s.checkpoint("Appliquer les aides DYS");
    }
    s.doc = prepared.doc;
    if !automatic {
        let selection = s.sel.clone();
        let _ = s.run("caret.set", &serde_json::json!({"pos":selection.focus}));
        s.sel = selection;
    }
    s.touch();
    s.relayout();
}
pub fn clear(s: &mut Session) -> Result<(), String> {
    let doc = clear_document(&s.doc)?;
    s.checkpoint("Retirer les aides DYS");
    s.doc = doc;
    let selection = s.sel.clone();
    let _ = s.run("caret.set", &serde_json::json!({"pos":selection.focus}));
    s.sel = selection;
    s.touch();
    s.set_presentation(None);
    s.relayout();
    Ok(())
}

fn sections_mut(doc: &mut Document, f: &mut dyn FnMut(&mut wordcraft_doc::SectionProps)) {
    for b in &mut doc.body {
        if let Block::Para(p) = Arc::make_mut(b) {
            if let Some(section) = &mut p.section {
                f(section);
            }
        }
    }
    f(&mut doc.last_section);
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Session {
        crate::verification::init_fonts();
        let mut s = Session::new(crate::core::new_document(&Default::default()).unwrap());
        s.sel = Selection::caret(crate::core::writing_position(&s.doc));
        s.run("text.insert",&serde_json::json!({"text":"Chocolat, école et famille : 123,45.\nUne autre ligne pour lire."})).unwrap();
        s
    }
    #[test]
    fn adaptations_never_change_text_or_banner_and_undo_exactly() {
        let mut s = fixture();
        let before = s.doc.clone();
        let banner = before.body[0].clone();
        let config = Settings {
            colour: Colour::Syllables,
            silent: true,
            landmarks: true,
            ..Default::default()
        };
        let prepared = prepare(&s.doc, &s.sel, &config, false).unwrap();
        assert_eq!(
            prepared.doc.plain_text(StoryRef::Body),
            before.plain_text(StoryRef::Body)
        );
        assert_eq!(prepared.doc.body[0], banner);
        assert!(prepared.stats.words > 3);
        commit(&mut s, prepared, false);
        assert!(active(&s.doc));
        s.undo();
        assert_eq!(s.doc, before);
    }
    #[test]
    fn remove_restores_formatting_but_keeps_later_text_and_bold_edits() {
        let mut s = fixture();
        let before = s.doc.clone();
        let prepared = prepare(&s.doc, &s.sel, &Settings::default(), false).unwrap();
        commit(&mut s, prepared, false);
        let end = s.sel.focus.clone();
        s.sel = Selection::caret(end);
        s.run("format.bold", &serde_json::json!({"value":true}))
            .unwrap();
        s.run(
            "text.insert",
            &serde_json::json!({"text":" Ajout à conserver"}),
        )
        .unwrap();
        let text = s.doc.plain_text(StoryRef::Body);
        clear(&mut s).unwrap();
        assert_eq!(s.doc.plain_text(StoryRef::Body), text);
        assert!(
            s.doc
                .plain_text(StoryRef::Body)
                .contains("Ajout à conserver")
        );
        assert!(!active(&s.doc));
        assert!(
            s.doc
                .body
                .iter()
                .filter_map(|b| b.as_para())
                .flat_map(|p| p.runs.iter())
                .any(|r| r.props.bold == Some(true))
        );
        assert_eq!(s.doc.settings.page_color, before.settings.page_color);
    }
    #[test]
    fn clear_untouched_adapted_document_matches_original_exactly() {
        let s = fixture();
        let original = s.doc.clone();
        let c = Settings {
            landmarks: true,
            background: Some(Rgb(255, 248, 224)),
            ..Default::default()
        };
        let p = prepare(&s.doc, &s.sel, &c, false).unwrap();
        let restored = clear_document(&p.doc).unwrap();
        assert_eq!(restored, original);
    }
    #[test]
    fn selected_range_does_not_recolour_the_rest() {
        let mut s = fixture();
        let path = s.sel.focus.path.clone();
        s.sel = Selection {
            anchor: Pos::new(StoryRef::Body, path.clone(), 0),
            focus: Pos::new(StoryRef::Body, path.clone(), 3),
        };
        let c = Settings {
            whole: false,
            colour: Colour::Words,
            ..Default::default()
        };
        let old = s
            .doc
            .para_at(&s.sel.focus)
            .unwrap()
            .props_of_char(8)
            .clone();
        let p = prepare(&s.doc, &s.sel, &c, false).unwrap();
        let para = p.doc.para_at(&s.sel.focus).unwrap();
        assert!(tagged(para.props_of_char(0)));
        assert_eq!(para.props_of_char(8), &old);
    }
    #[test]
    fn line_colours_follow_real_wrapped_lines_and_native_odt_pdf_survive() {
        let mut s = fixture();
        s.sel = Selection::caret(s.sel.focus.clone());
        s.run("text.insert",&serde_json::json!({"text":" Du texte pour provoquer plusieurs lignes et vérifier leurs couleurs.".repeat(8)})).unwrap();
        let c = Settings {
            colour: Colour::Lines2,
            bands: 1,
            ..Default::default()
        };
        let p = prepare(&s.doc, &s.sel, &c, false).unwrap();
        assert!(p.stats.lines >= 3);
        let loaded = crate::storage::decode(&crate::storage::encode(&p.doc).unwrap()).unwrap();
        assert_eq!(loaded, p.doc);
        let odt = crate::odt_project::encode(&p.doc).unwrap();
        assert_eq!(crate::odt_project::open("dys.odt", &odt).unwrap(), p.doc);
        assert!(
            crate::exporters::bytes("dys.pdf", &p.doc)
                .unwrap()
                .starts_with(b"%PDF")
        );
    }
    #[test]
    fn custom_syllables_preserve_spelling_and_validate_rules() {
        assert!(correction_rules("école = é/co").is_err());
        let text = "ÉCOLE, l’école.";
        let mut a = language::analyse(&[text.into()], true, false)
            .unwrap()
            .remove(0);
        apply_corrections(text, &mut a, "école = é/co/le\nl’école = l’é/cole").unwrap();
        let parts: Vec<_> = a
            .spans
            .iter()
            .filter(|s| s.kind == "syllable")
            .map(|s| &text[s.start..s.end])
            .collect();
        assert_eq!(parts, vec!["É", "CO", "LE", "l’é", "cole"]);
        assert_eq!(text, "ÉCOLE, l’école.");
    }
    #[test]
    fn immediate_odt_save_refreshes_recent_typing_without_changing_editor() {
        let mut s = fixture();
        let c = Settings {
            colour: Colour::Syllables,
            ..Default::default()
        };
        let prepared = prepare(&s.doc, &s.sel, &c, false).unwrap();
        commit(&mut s, prepared, false);
        s.run("text.insert", &serde_json::json!({"text":" Chocolat"}))
            .unwrap();
        let original = s.doc.clone();
        let saved = crate::odt_project::encode(&s.doc).unwrap();
        let restored = crate::odt_project::open("dys.odt", &saved).unwrap();
        assert_eq!(s.doc, original);
        assert_eq!(
            restored.plain_text(StoryRef::Body),
            original.plain_text(StoryRef::Body)
        );
        let p = restored.para_at(&s.sel.focus).unwrap();
        let at = p.text.rfind("Chocolat").unwrap();
        assert_ne!(p.props_of_char(at).color, p.props_of_char(at + 3).color);
    }
    #[test]
    fn a_course_reduced_to_titles_can_still_be_saved() {
        let mut s = fixture();
        let prepared = prepare(&s.doc, &s.sel, &Settings::default(), false).unwrap();
        commit(&mut s, prepared, false);
        for (path, _) in paragraphs(&s.doc) {
            s.doc
                .para_mut(StoryRef::Body, &path)
                .unwrap()
                .props
                .outline_level = Some(0);
        }
        assert_eq!(export_copy(&s.doc).unwrap(), s.doc);
        assert!(crate::odt_project::encode(&s.doc).is_ok());
    }
    #[test]
    fn rejects_invalid_ranges_and_bad_options() {
        let mut s = fixture();
        let mut c = Settings::default();
        c.size = f32::NAN;
        assert!(prepare(&s.doc, &s.sel, &c, false).is_err());
        c = Settings {
            whole: false,
            ..Default::default()
        };
        s.sel = Selection::caret(s.sel.focus.clone());
        assert!(prepare(&s.doc, &s.sel, &c, false).is_err());
    }

    #[test]
    fn colours_do_not_enable_typography_or_change_paragraph_spacing() {
        let s = fixture();
        let original = s.doc.clone();
        let c = Settings {
            typography: false,
            colour: Colour::Syllables,
            ..Default::default()
        };
        let adapted = prepare(&s.doc, &s.sel, &c, false).unwrap().doc;
        for (path, p) in paragraphs(&adapted) {
            let old = original.para(StoryRef::Body, &path).unwrap();
            assert_eq!(p.props.line_spacing, old.props.line_spacing);
            assert_eq!(p.props.space_after, old.props.space_after);
            for (at, _) in p.text.char_indices() {
                assert_eq!(p.props_of_char(at).size, old.props_of_char(at).size);
                assert_eq!(p.props_of_char(at).spacing, old.props_of_char(at).spacing);
            }
        }
        assert!(!settings(&adapted).unwrap().typography);
        assert_eq!(clear_document(&adapted).unwrap(), original);
    }
    #[test]
    fn typography_can_be_removed_while_syllables_and_new_text_remain() {
        let mut s = fixture();
        let original = s.doc.clone();
        let mut c = Settings {
            colour: Colour::Syllables,
            ..Default::default()
        };
        let prepared = prepare(&s.doc, &s.sel, &c, false).unwrap();
        commit(&mut s, prepared, false);
        s.run(
            "text.insert",
            &serde_json::json!({"text":" Encore du chocolat."}),
        )
        .unwrap();
        let text = s.doc.plain_text(StoryRef::Body);
        c.typography = false;
        let prepared = prepare(&s.doc, &s.sel, &c, false).unwrap();
        commit(&mut s, prepared, false);
        assert_eq!(s.doc.plain_text(StoryRef::Body), text);
        for (path, p) in paragraphs(&s.doc) {
            let old = original.para(StoryRef::Body, &path).unwrap();
            assert_eq!(p.props.line_spacing, old.props.line_spacing);
            assert_eq!(p.props.space_after, old.props.space_after);
        }
        let p = s.doc.para_at(&s.sel.focus).unwrap();
        let at = p.text.rfind("chocolat").unwrap();
        assert_ne!(p.props_of_char(at).color, p.props_of_char(at + 3).color);
        assert_ne!(p.props_of_char(at).size, Some(c.size));
        c.colour = Colour::None;
        let prepared = prepare(&s.doc, &s.sel, &c, false).unwrap();
        commit(&mut s, prepared, false);
        assert!(!active(&s.doc));
        assert_eq!(s.doc.plain_text(StoryRef::Body), text);
    }
    #[test]
    fn old_settings_keep_their_typography_and_explicit_off_roundtrips() {
        let old: Settings =
            serde_json::from_value(serde_json::json!({"font":"Arial","size":20.})).unwrap();
        assert!(old.typography);
        let off = Settings {
            typography: false,
            ..old
        };
        assert!(
            !serde_json::from_value::<Settings>(serde_json::to_value(off).unwrap())
                .unwrap()
                .typography
        );
    }
}

/// Orthographic variants of the same phoneme share a colour.
pub fn sound_colour(code: &str) -> Rgb {
    if matches!(code, "a~" | "e~" | "o~" | "x~" | "w5") {
        return Rgb(0, 112, 84);
    }
    if matches!(
        code,
        "a" | "q"
            | "q_caduc"
            | "i"
            | "o"
            | "o_comp"
            | "o_ouvert"
            | "u"
            | "y"
            | "e"
            | "e_comp"
            | "e^"
            | "e^_comp"
            | "x"
            | "x^"
            | "wa"
    ) || code.starts_with("j_")
        || code.starts_with("w_")
        || code.starts_with("y_")
    {
        return Rgb(169, 43, 76);
    }
    Rgb(27, 77, 164)
}
fn detailed_sound_colour(code: &str) -> Rgb {
    let canonical = match code {
        "e_comp" => "e",
        "e^_comp" => "e^",
        "o_comp" => "o",
        "f_ph" => "f",
        "k_qu" => "k",
        "g_u" => "g",
        "s_c" | "s_t" => "s",
        "z_s" => "z",
        "z^_g" => "z^",
        "q_caduc" => "q",
        other => other,
    };
    // Explicit, stable phoneme palette: no hash collision between /s/ and /k/.
    let rgb = match canonical {
        "a" => (166, 45, 53),
        "e" => (24, 82, 174),
        "e^" => (104, 59, 155),
        "i" => (0, 112, 84),
        "o" => (164, 79, 0),
        "o_ouvert" => (140, 64, 26),
        "u" => (0, 112, 132),
        "y" => (151, 42, 110),
        "q" => (97, 83, 46),
        "a~" => (174, 44, 78),
        "e~" => (0, 97, 129),
        "o~" => (98, 65, 139),
        "x~" => (36, 101, 61),
        "x" => (146, 67, 0),
        "x^" => (126, 69, 77),
        "s^" => (185, 47, 76),
        "z^" => (126, 47, 145),
        "s" => (0, 109, 113),
        "z" => (151, 56, 53),
        "k" => (117, 74, 0),
        "g" => (56, 91, 146),
        "f" => (31, 105, 64),
        "v" => (139, 48, 107),
        "p" => (50, 73, 140),
        "b" => (132, 76, 19),
        "t" => (0, 97, 119),
        "d" => (157, 51, 65),
        "l" => (100, 64, 145),
        "r" => (45, 96, 66),
        "m" => (148, 62, 16),
        "n" => (46, 81, 146),
        "n~" => (127, 48, 117),
        "j" => (100, 79, 9),
        "wa" | "w" | "w5" => (0, 102, 129),
        _ => (31, 50, 78),
    };
    Rgb(rgb.0, rgb.1, rgb.2)
}
/// One colour per lexical word, including internal apostrophes and hyphens.
fn word_colours(text: &str) -> (BTreeMap<usize, usize>, usize) {
    let chars: Vec<_> = text.char_indices().collect();
    let mut indices = BTreeMap::new();
    let mut at = 0;
    let mut count = 0;
    while at < chars.len() {
        if !chars[at].1.is_alphanumeric() {
            at += 1;
            continue;
        }
        let start = at;
        at += 1;
        while at < chars.len()
            && (chars[at].1.is_alphanumeric()
                || (matches!(chars[at].1, '\'' | '’' | '-' | '‐' | '‑')
                    && at + 1 < chars.len()
                    && chars[at + 1].1.is_alphanumeric()))
        {
            at += 1;
        }
        for &(off, _) in &chars[start..at] {
            indices.insert(off, count);
        }
        count += 1;
    }
    (indices, count)
}

/// Individual decoding choices never change the spelling of the course.
pub fn correction_rules(text: &str) -> Result<BTreeMap<String, Vec<String>>, String> {
    if text.len() > 6000 {
        return Err("Les découpages personnalisés sont limités à 6 000 caractères.".into());
    }
    let mut rules = BTreeMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (word, parts) = line
            .split_once('=')
            .ok_or("Écris un découpage par ligne : école = é/cole")?;
        let word = word.trim().to_lowercase().replace('’', "'");
        let parts: Vec<String> = parts
            .split('/')
            .map(|s| s.trim().to_lowercase().replace('’', "'"))
            .collect();
        if word.is_empty()
            || word.chars().any(char::is_whitespace)
            || parts.iter().any(|s| s.is_empty())
            || parts.concat() != word
            || word.chars().count() > 120
            || rules.len() >= 100
        {
            return Err(
                "Les syllabes doivent reproduire exactement le mot : école = é/cole".into(),
            );
        }
        rules.insert(word, parts);
    }
    Ok(rules)
}
fn apply_corrections(
    text: &str,
    analysis: &mut language::Analysis,
    rules: &str,
) -> Result<(), String> {
    let rules = correction_rules(rules)?;
    if rules.is_empty() {
        return Ok(());
    }
    let chars: Vec<_> = text.char_indices().collect();
    let mut i = 0;
    let mut word = analysis.spans.iter().map(|s| s.word).max().unwrap_or(0) + 1;
    while i < chars.len() {
        if !chars[i].1.is_alphabetic() {
            i += 1;
            continue;
        }
        let begin = i;
        i += 1;
        while i < chars.len()
            && (chars[i].1.is_alphabetic()
                || (matches!(chars[i].1, '\'' | '’' | '-')
                    && i + 1 < chars.len()
                    && chars[i + 1].1.is_alphabetic()))
        {
            i += 1;
        }
        let start = chars[begin].0;
        let end = chars.get(i).map(|c| c.0).unwrap_or(text.len());
        let key = text[start..end].to_lowercase().replace('’', "'");
        if let Some(parts) = rules.get(&key) {
            let known = analysis
                .spans
                .iter()
                .any(|s| s.kind == "syllable" && s.start >= start && s.end <= end);
            analysis
                .spans
                .retain(|s| s.kind != "syllable" || s.end <= start || s.start >= end);
            let mut cursor = begin;
            for (group, part) in parts.iter().enumerate() {
                let a = chars.get(cursor).map(|v| v.0).unwrap_or(text.len());
                cursor += part.chars().count();
                let b = chars.get(cursor).map(|v| v.0).unwrap_or(text.len());
                if b <= end {
                    analysis.spans.push(language::Span {
                        start: a,
                        end: b,
                        kind: "syllable".into(),
                        group,
                        word,
                        code: String::new(),
                    });
                }
            }
            if !known {
                analysis.unknown = analysis.unknown.saturating_sub(1);
            }
            word += 1;
        }
    }
    Ok(())
}

/// Refresh a detached copy before saving/exporting, including edits made just
/// before the idle refresh. The same copy supplies public ODF and native state.
pub fn export_copy(doc: &Document) -> Result<Document, String> {
    if read_meta(doc)?.is_some_and(|m|m.presentation_only){return Ok(doc.clone());}
    let Some(settings) = settings(doc).filter(|s| s.live) else {
        return Ok(doc.clone());
    };
    let selection = Selection::caret(crate::core::writing_position(doc));
    // Deleting all adapted text must not prevent the remaining course being saved.
    let eligible = paragraphs(doc).iter().any(|(_, p)| {
        !p.text.is_empty()
            && (!settings.keep_titles || !is_title(doc, p))
            && (settings.whole || p.run_ranges().any(|(_, c)| tagged(c)))
    });
    if !eligible {
        return Ok(doc.clone());
    }
    Ok(prepare(doc, &selection, &settings, true)?.doc)
}

/// Commit preferences separately from their screen appearance. The canonical runs,
/// paragraphs and objects retain their author's formatting for editing and copying.
pub fn commit_display(s:&mut Session,prepared:Prepared,automatic:bool)->Result<(),String>{
    let old=s.edit_snapshot();
    let view=prepared.doc;
    let meta=read_meta(&view)?;
    let mut content=clear_document(&s.doc)?;
    if let Some(m)=meta{
        let mut saved=Meta::fresh(&content,m.settings);saved.presentation_only=true;if !saved.settings.whole{saved.scopes=m.scopes;}
        content.set_custom_prop(KEY,&serde_json::to_string(&saved).map_err(|e|e.to_string())?);
    }
    if s.doc!=content{if !automatic{s.checkpoint("Modifier les aides d’affichage DYS");}s.doc=content;s.touch();}
    if active(&s.doc){if !s.set_presentation(Some(view)){s.restore(old);return Err("La présentation ne correspond plus au cours. Le contenu est conservé.".into());}}else{s.set_presentation(None);}
    s.relayout();Ok(())
}

pub fn display_copy(doc:&Document)->Result<Document,String>{
    let Some(settings)=settings(doc)else{return Ok(doc.clone());};
    let selection=Selection::caret(crate::core::writing_position(doc));
    Ok(prepare(doc,&selection,&settings,true)?.doc)
}

/// Immediate typography while the optional linguistic worker prepares its colours.
/// No process or per-character language analysis runs on the UI thread.
pub fn fast_display(doc:&Document,s:&Settings)->Document{
    let mut out=doc.clone();
    if !s.typography||!s.whole{return out;}
    for(path,mut p)in paragraphs(doc){if s.keep_titles&&is_title(doc,&p){continue;}p.props.line_spacing=Some(LineSpacing::Multiple(s.line));p.props.space_after=Some(s.paragraphs);let change=|c:&mut CharProps|{c.font=Some(s.font.clone());c.size=Some(s.size);c.spacing=Some(s.letters);};change(&mut p.mark);for r in &mut p.runs{change(&mut r.props);}p.touch();if let Ok(at)=out.para_mut(StoryRef::Body,&path){*at=p;}}
    object_typography(&mut out,s);out
}
fn object_typography(doc:&mut Document,s:&Settings){
 if !s.typography||!s.whole{return;}
 let available=doc.sections().first().map(|(_,p)|p.text_width()).unwrap_or(468.);let theme=doc.settings.theme_colors.clone();
 doc.objects_mut(&|o|matches!(o,wordcraft_doc::InlineObject::Graphic{..}),&mut|o|{
    if let Some(mut t)=crate::timeline::model(o){t.text_size=s.size.clamp(10.,24.);if let Ok(mut new)=t.object(available){if let(wordcraft_doc::InlineObject::Graphic{float:old,..},wordcraft_doc::InlineObject::Graphic{float:new_float,..})=(&*o,&mut new){*new_float=old.clone();}*o=new;}}
    else if let Some(mut m)=crate::charts::model(o){m.options.text_size=s.size.clamp(10.,24.);if let Ok(g)=crate::charts::graphic(&m,&theme,available){if let wordcraft_doc::InlineObject::Graphic{graphic,w,h,..}=o{*w=g.w;*h=g.h;*graphic=Arc::new(g);}}}
    else if let wordcraft_doc::InlineObject::Graphic{graphic,w,h,alt,..}=o{
        if alt.starts_with("Écrinator.Scratch.v1:"){let nominal=16.* *w/graphic.w.max(1.);let factor=(s.size/nominal.max(1.)).max(1.).min(available/w.max(1.));*w*=factor;*h*=factor;}
        else{let g=Arc::make_mut(graphic);for item in &mut g.items{if let wordcraft_doc::graphic::GraphicItem::Text{size,font,..}=item{*size=size.max(s.size.min(24.));*font=Some(s.font.clone());}}}
    }
 });
}

#[cfg(test)]
mod linguistic_colours {
    use super::*;
    #[test]
    fn one_word_keeps_one_colour_across_apostrophes_and_hyphens() {
        let text = "L’école, porte-monnaie aujourd’hui ! chat — chien";
        let (map, count) = word_colours(text);
        assert_eq!(count, 5);
        for (word, index) in [
            ("L’école", 0),
            ("porte-monnaie", 1),
            ("aujourd’hui", 2),
            ("chat", 3),
            ("chien", 4),
        ] {
            let start = text.find(word).unwrap();
            for (n, _) in word.char_indices() {
                assert_eq!(map.get(&(start + n)), Some(&index));
            }
        }
        assert!(!map.contains_key(&text.find(',').unwrap()));
    }
    #[test]
    fn same_sound_has_same_colour_regardless_of_spelling() {
        for (a, b) in [
            ("e", "e_comp"),
            ("e^", "e^_comp"),
            ("o", "o_comp"),
            ("s", "s_c"),
            ("s", "s_t"),
            ("z", "z_s"),
            ("k", "k_qu"),
            ("f", "f_ph"),
            ("g", "g_u"),
            ("z^", "z^_g"),
        ] {
            assert_eq!(sound_colour(a), sound_colour(b), "{a}/{b}");
        }
        assert_eq!(sound_colour("s"), sound_colour("k"));
        assert_ne!(sound_colour("s^"), sound_colour("u"));
    }
}

#[cfg(test)]
mod reading_render_regressions {
    use super::*;
    fn sample(config: Settings) -> Paragraph {
        crate::verification::init_fonts();
        let mut session = Session::new(crate::core::new_document(&Default::default()).unwrap());
        session.sel = Selection::caret(crate::core::writing_position(&session.doc));
        session
            .run(
                "text.insert",
                &serde_json::json!({"text":"équilibre violences chou photo cadeau L’école"}),
            )
            .unwrap();
        let prepared = prepare(&session.doc, &session.sel, &config, false).unwrap();
        paragraphs(&prepared.doc)
            .into_iter()
            .find(|(_, p)| p.text.contains("équilibre"))
            .unwrap()
            .1
    }
    #[test]
    fn final_e_and_es_are_grey_in_both_syllable_modes() {
        for oral in [false, true] {
            let p = sample(Settings {
                typography: false,
                silent: true,
                oral,
                ..Default::default()
            });
            for index in [
                "équilibre".len() - 1,
                p.text.find("violences").unwrap() + "violenc".len(),
                p.text.find("violences").unwrap() + "violence".len(),
            ] {
                assert_eq!(
                    p.props_of_char(index).color,
                    Some(TextColor::Rgb(Rgb(108, 114, 125))),
                    "{} {oral}",
                    p.text
                );
            }
            let en = p.text.find("violences").unwrap() + "viol".len();
            assert_ne!(
                p.props_of_char(en).color,
                Some(TextColor::Rgb(Rgb(108, 114, 125)))
            );
        }
    }
    #[test]
    fn all_sounds_are_coloured_with_three_stable_families_by_default() {
        let config = Settings {
            typography: false,
            colour: Colour::Sounds,
            ..Default::default()
        };
        let p = sample(config.clone());
        let baseline = sample(Settings {
            typography: false,
            ..Default::default()
        });
        assert_eq!(
            p.props_of_char("équi".len()).color,
            Some(TextColor::Rgb(sound_colour("l")))
        ); // l is a simple sound
        assert_eq!(
            p.props_of_char("équilibr".len()).color,
            baseline.props_of_char("équilibr".len()).color
        ); // final silent e
        for (word, code) in [("chou", "s^"), ("photo", "f_ph")] {
            let start = p.text.find(word).unwrap();
            assert_eq!(
                p.props_of_char(start).color,
                Some(TextColor::Rgb(sound_colour(code)))
            );
            assert_eq!(
                p.props_of_char(start + 1).color,
                p.props_of_char(start).color
            );
        }
        let full = sample(Settings {
            sounds_detailed: true,
            ..config
        });
        assert_eq!(
            full.props_of_char("équi".len()).color,
            Some(TextColor::Rgb(detailed_sound_colour("l")))
        );
    }
}
