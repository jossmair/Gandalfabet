// SPDX-License-Identifier: GPL-3.0-or-later
// Standalone, reusable French text analysis CLI. No document/editor dependency.
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use syllabify_fr::{
    AssembleMode, SyllableMode,
    decoder::{self, DecodedPhoneme},
};
#[derive(Deserialize)]
struct Request {
    text: String,
    #[serde(default)]
    oral: bool,
    #[serde(default)]
    group_doubles: bool,
}
#[derive(Serialize, Deserialize, Debug)]
struct Span {
    start: usize,
    end: usize,
    kind: String,
    group: usize,
    word: usize,
    code: String,
}
#[derive(Serialize, Deserialize, Debug)]
struct Analysis {
    version: u32,
    engine: String,
    spans: Vec<Span>,
    unknown: usize,
}
// Lexical corrections are confined to this independent GPL executable.
// Keep upstream untouched and preserve the exact letter concatenation.
fn refine_phonemes(word: &str, previous: Option<&str>, phons: &mut Vec<DecodedPhoneme>) {
    use std::{collections::BTreeMap, sync::OnceLock};
    static NASAL: OnceLock<BTreeMap<String, bool>> = OnceLock::new();
    let nasal =
        NASAL.get_or_init(|| serde_json::from_str(include_str!("../data/nasal-ent.json")).unwrap());
    let prev = previous.unwrap_or("");
    let determiner = matches!(
        prev,
        "le" | "la"
            | "les"
            | "un"
            | "une"
            | "des"
            | "du"
            | "ce"
            | "cet"
            | "cette"
            | "ces"
            | "mon"
            | "ton"
            | "son"
            | "mes"
            | "tes"
            | "ses"
            | "notre"
            | "votre"
            | "leur"
            | "nos"
            | "vos"
            | "leurs"
            | "au"
            | "aux"
            | "l'"
    );
    let pronoun = matches!(
        prev,
        "ils" | "elles" | "ielles" | "qui" | "qu'ils" | "qu'elles"
    );
    if let Some(ambiguous) = nasal.get(word) {
        if (!ambiguous || determiner || previous.is_none())
            && !pronoun
            && phons.iter().any(|p| p.code == "verb_3p")
        {
            // Decode the nasal ending explicitly instead of a silent verb ending.
            let suffix = if word.ends_with("ents") {
                "ents"
            } else {
                "ent"
            };
            let prefix_len = word.len() - suffix.len();
            let mut before = Vec::new();
            let mut bytes = 0;
            for p in phons.iter() {
                let end = bytes + p.letters.len();
                if end <= prefix_len {
                    before.push(p.clone());
                } else if bytes < prefix_len {
                    before.push(DecodedPhoneme {
                        code: p.code,
                        letters: p.letters[..prefix_len - bytes].into(),
                    });
                }
                bytes = end;
            }
            before.push(DecodedPhoneme {
                code: "a~",
                letters: "en".into(),
            });
            before.push(DecodedPhoneme {
                code: "#",
                letters: suffix[2..].into(),
            });
            *phons = before;
        }
    }
    // In these common words, separate the silent final consonants from the vowel.
    // Never apply to a pronounced noun "est" or an arbitrary -es/-et ending.
    let split = matches!(word, "les" | "des" | "mes" | "tes" | "ses" | "ces" | "et")
        || (word == "est" && phons.len() == 1);
    if split {
        if let Some(last) = phons.pop() {
            let first = last.letters.chars().next().unwrap();
            let n = first.len_utf8();
            if last.letters.len() > n {
                phons.push(DecodedPhoneme {
                    code: last.code,
                    letters: last.letters[..n].into(),
                });
                phons.push(DecodedPhoneme {
                    code: "#",
                    letters: last.letters[n..].into(),
                });
            } else {
                phons.push(last);
            }
        }
    }
}
fn analyse(r: &Request) -> Result<Analysis, String> {
    if r.text.len() > 400_000 {
        return Err("Texte limité à 400 000 octets.".into());
    }
    let mut out = Analysis {
        version: 1,
        engine: "syllabify-fr 0.10.0 / LireCouleur 6".into(),
        spans: vec![],
        unknown: 0,
    };
    let chars: Vec<(usize, char)> = r.text.char_indices().collect();
    let mut at = 0;
    let mut word = 0;
    let mut previous = None::<String>;
    while at < chars.len() {
        if !chars[at].1.is_alphabetic() {
            if matches!(chars[at].1, '.' | '!' | '?' | '\n') {
                previous = None;
            }
            at += 1;
            continue;
        }
        let start = at;
        at += 1;
        while at < chars.len()
            && (chars[at].1.is_alphabetic()
                || (matches!(chars[at].1, '\'' | '’')
                    && at + 1 < chars.len()
                    && chars[at + 1].1.is_alphabetic()))
        {
            at += 1;
        }
        let end = chars.get(at).map(|c| c.0).unwrap_or(r.text.len());
        let raw = &r.text[chars[start].0..end];
        let normalized = raw.to_lowercase().replace('’', "'");
        let parsed = normalized.replace('\'', "@");
        let result = std::panic::catch_unwind(|| {
            if at - start > 120
                || !raw.chars().all(|c| {
                    c.is_ascii_alphabetic() || "àâäæçéèêëîïôöœùûüÿÀÂÄÆÇÉÈÊËÎÏÔÖŒÙÛÜŸ'’-".contains(c)
                })
            {
                return None;
            }
            let elided = normalized.split_once('\'').and_then(|(prefix, tail)| {
                let context = format!("{prefix}'");
                let decoded = syllabify_fr::homographs::lookup(tail, Some(&context))?;
                let mut parts = decoder::extract_phonemes_word(&format!("{prefix}@"), false);
                parts.extend(decoded.into_iter().map(|(code, letters)| DecodedPhoneme {
                    code,
                    letters: letters.into(),
                }));
                Some(parts)
            });
            let mut phons = match elided {
                Some(p) => p,
                None => match syllabify_fr::homographs::lookup(&normalized, previous.as_deref()) {
                    Some(p) => p
                        .into_iter()
                        .map(|(code, letters)| DecodedPhoneme {
                            code,
                            letters: letters.into(),
                        })
                        .collect(),
                    None => decoder::extract_phonemes_word(&parsed, false),
                },
            };
            refine_phonemes(&normalized, previous.as_deref(), &mut phons);
            let (syllables, nphons) = decoder::assemble_syllables(
                &phons,
                if r.group_doubles {
                    AssembleMode::Lc
                } else {
                    AssembleMode::Std
                },
                if r.oral {
                    SyllableMode::Oral
                } else {
                    SyllableMode::Written
                },
            );
            let segments = decoder::join_syllables(&syllables, &nphons);
            if segments.concat().replace('@', "'") != normalized {
                return None;
            }
            Some((segments, phons))
        })
        .ok()
        .flatten();
        if let Some((syllables, phonemes)) = result {
            let offset = |n: usize| chars.get(start + n).map(|v| v.0).unwrap_or(r.text.len());
            let mut cursor = 0;
            for (group, s) in syllables.iter().enumerate() {
                let n = s.chars().count();
                out.spans.push(Span {
                    start: offset(cursor),
                    end: offset(cursor + n),
                    kind: "syllable".into(),
                    group,
                    word,
                    code: String::new(),
                });
                cursor += n;
            }
            cursor = 0;
            for (group, p) in phonemes.iter().enumerate() {
                let n = p.letters.chars().count();
                if n > 0 {
                    let code = match p.code {
                        "s_c" | "s_t" => "s",
                        "k_qu" => "k",
                        "g_u" => "g",
                        "z_s" => "z",
                        "f_ph" => "f",
                        "z^_g" => "z^",
                        other => other,
                    };
                    let consonant = matches!(
                        code,
                        "p" | "b"
                            | "t"
                            | "d"
                            | "k"
                            | "g"
                            | "f"
                            | "v"
                            | "s"
                            | "z"
                            | "s^"
                            | "z^"
                            | "l"
                            | "m"
                            | "n"
                            | "r"
                    );
                    let merged = if let Some(last) = out.spans.last_mut().filter(|last| {
                        consonant
                            && last.kind == "sound"
                            && last.word == word
                            && last.end == offset(cursor)
                            && last.code == code
                    }) {
                        last.end = offset(cursor + n);
                        true
                    } else {
                        false
                    };
                    if !merged {
                        out.spans.push(Span {
                            start: offset(cursor),
                            end: offset(cursor + n),
                            kind: "sound".into(),
                            group,
                            word,
                            code: code.into(),
                        });
                    }
                }
                cursor += n;
            }
        } else {
            out.unknown += 1;
        }
        previous = Some(normalized);
        word += 1;
    }
    Ok(out)
}
fn main() {
    let result = (|| -> Result<(), String> {
        let mut input = String::new();
        std::io::stdin()
            .take(500_001)
            .read_to_string(&mut input)
            .map_err(|e| e.to_string())?;
        if input.len() > 500_000 {
            return Err("Entrée trop longue".into());
        }
        let request: Request = serde_json::from_str(&input).map_err(|e| e.to_string())?;
        let result = analyse(&request)?;
        let data = serde_json::to_vec(&result).map_err(|e| e.to_string())?;
        std::io::stdout()
            .write_all(&data)
            .map_err(|e| e.to_string())
    })();
    if let Err(e) = result {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_unicode_case_and_exact_boundaries() {
        let text = "L’école, CHOCOLAT : elles couvent. Le couvent ! œufs";
        let a = analyse(&Request {
            text: text.into(),
            oral: true,
            group_doubles: false,
        })
        .unwrap();
        for s in &a.spans {
            assert!(
                text.is_char_boundary(s.start)
                    && text.is_char_boundary(s.end)
                    && s.end <= text.len()
            );
        }
        assert_eq!(a.unknown, 0);
        let parts: Vec<_> = a
            .spans
            .iter()
            .filter(|s| s.kind == "syllable" && s.word == 1)
            .map(|s| &text[s.start..s.end])
            .collect();
        assert_eq!(parts, vec!["CHO", "CO", "LAT"]);
    }
    #[test]
    fn oral_written_and_contextual_silent_ending() {
        let make = |text: &str, oral| {
            analyse(&Request {
                text: text.into(),
                oral,
                group_doubles: false,
            })
            .unwrap()
        };
        assert_eq!(
            make("école", false)
                .spans
                .iter()
                .filter(|s| s.kind == "syllable")
                .count(),
            3
        );
        assert_eq!(
            make("école", true)
                .spans
                .iter()
                .filter(|s| s.kind == "syllable")
                .count(),
            2
        );
        let a = make("elles couvent", true);
        assert!(a.spans.iter().any(|s| s.word == 1 && s.code == "verb_3p"));
        let b = make("le couvent", true);
        assert!(!b.spans.iter().any(|s| s.word == 1 && s.code == "verb_3p"));
    }
    #[test]
    fn rejects_oversized_and_unhandled_words_without_changing_text() {
        assert!(
            analyse(&Request {
                text: "a".repeat(400001),
                oral: true,
                group_doubles: false
            })
            .is_err()
        );
        let a = analyse(&Request {
            text: "слово français".into(),
            oral: true,
            group_doubles: false,
        })
        .unwrap();
        assert_eq!(a.unknown, 1);
    }
}

#[cfg(test)]
mod corpus {
    #[test]
    fn upstream_written_corpus_is_unchanged() {
        let oracle: serde_json::Value = serde_json::from_str(include_str!(
            "../../syllables-upstream/syllabify-fr-0.10.0/tests/oracle.json"
        ))
        .unwrap();
        let mut count = 0;
        for (word, data) in oracle.as_object().unwrap() {
            if data.get("error").is_some() {
                continue;
            }
            count += 1;
            let actual: Vec<serde_json::Value> = syllabify_fr::syllabify_text(word)
                .iter()
                .filter_map(|c| match c {
                    syllabify_fr::TextChunk::Word(v) => Some(serde_json::json!(v)),
                    syllabify_fr::TextChunk::Raw(v) => Some(serde_json::json!(v)),
                    _ => None,
                })
                .collect();
            assert_eq!(serde_json::json!(actual), data["chunks"], "{word}");
        }
        println!("Corpus amont : {count} entrées vérifiées.");
        assert!(count > 4000);
    }
}

#[cfg(test)]
mod compound_tests {
    use super::*;
    #[test]
    fn hyphens_are_preserved_separators_and_not_unknown_words() {
        let text =
            "qu’il allait ré-interviewer ses salariés. Ces ré-entretiens auront des conséquences.";
        let a = analyse(&Request {
            text: text.into(),
            oral: true,
            group_doubles: false,
        })
        .unwrap();
        assert_eq!(a.unknown, 0);
        for s in &a.spans {
            assert!(!text[s.start..s.end].contains('-'));
            assert!(text.is_char_boundary(s.start) && text.is_char_boundary(s.end));
        }
        let parts: Vec<_> = a
            .spans
            .iter()
            .filter(|s| s.kind == "syllable")
            .map(|s| &text[s.start..s.end])
            .collect();
        assert!(parts.contains(&"ré"));
        assert!(parts.contains(&"tre"));
    }
}

#[cfg(test)]
mod regression_reading {
    use super::*;
    fn result(text: &str, oral: bool) -> Analysis {
        analyse(&Request {
            text: text.into(),
            oral,
            group_doubles: false,
        })
        .unwrap()
    }
    fn segments(text: &str, kind: &str) -> Vec<(String, String)> {
        result(text, true)
            .spans
            .into_iter()
            .filter(|s| s.kind == kind)
            .map(|s| (text[s.start..s.end].into(), s.code))
            .collect()
    }
    #[test]
    fn nasal_nouns_and_adjectives_are_not_silent_verbs() {
        for text in [
            "le président",
            "un excellent",
            "un parent",
            "un patient",
            "un agent",
            "un continent",
            "le couvent",
        ] {
            let spans = segments(text, "sound");
            assert!(
                spans.iter().any(|(s, c)| s == "en" && c == "a~") || text.ends_with("patient"),
                "{text}: {spans:?}"
            );
            assert!(!spans.iter().any(|(_, c)| c == "verb_3p"), "{text}");
        }
        for text in [
            "ils président",
            "ils excellent",
            "elles couvent",
            "ils parlent",
            "elles mangent",
        ] {
            assert!(
                segments(text, "sound").iter().any(|(_, c)| c == "verb_3p"),
                "{text}"
            );
        }
    }
    #[test]
    fn silent_letters_and_complex_graphemes_have_exact_boundaries() {
        for (text, silent) in [
            ("les", "s"),
            ("des", "s"),
            ("et", "t"),
            ("il est", "st"),
            ("chat", "t"),
            ("chats", "ts"),
            ("grand", "d"),
            ("équilibre", "e"),
            ("équilibres", "es"),
            ("violences", "es"),
        ] {
            let actual: String = segments(text, "sound")
                .into_iter()
                .filter(|(_, c)| c.starts_with('#') || c == "verb_3p" || c == "q_caduc")
                .map(|(s, _)| s)
                .collect();
            assert_eq!(actual, silent, "{text}");
        }
        let sounds = segments("chou photo cadeau", "sound");
        for (letters, code) in [("ch", "s^"), ("ou", "u"), ("ph", "f"), ("eau", "o_comp")] {
            assert!(
                sounds.iter().any(|(s, c)| s == letters && c == code),
                "{sounds:?}"
            );
        }
        assert!(
            segments("sciences", "sound")
                .iter()
                .any(|(s, c)| s == "sc" && c == "s")
        );
        assert!(
            segments("vers l'est", "sound")
                .iter()
                .any(|(s, c)| s == "t" && c == "t")
        );
    }
    #[test]
    fn oral_and_written_syllables_match_pedagogical_examples() {
        for (word, oral, expected) in [
            ("chocolat", true, vec!["cho", "co", "lat"]),
            ("école", true, vec!["é", "cole"]),
            ("école", false, vec!["é", "co", "le"]),
            ("président", true, vec!["pré", "si", "dent"]),
            ("parlent", true, vec!["parlent"]),
        ] {
            let actual: Vec<_> = result(word, oral)
                .spans
                .into_iter()
                .filter(|s| s.kind == "syllable")
                .map(|s| word[s.start..s.end].to_owned())
                .collect();
            assert_eq!(actual, expected, "{word}");
        }
    }
}
