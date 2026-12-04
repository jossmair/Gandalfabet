//! Revision cards are derived views. Extraction never changes the source course.
use wordcraft_doc::{Block, Blocks, Document, InlineObject};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub course: String,
    pub kind: String,
    pub question: String,
    pub answer: String,
}
pub fn cards(doc: &Document, course: &str) -> Vec<Card> {
    fn paragraph(p: &wordcraft_doc::Paragraph) -> String {
        let mut hidden = 0;
        let mut out = String::new();
        for (off, ch) in p.text.char_indices() {
            match p.object_at(off) {
                Some(InlineObject::ControlStart { control }) if control.showing_placeholder => {
                    hidden += 1
                }
                Some(InlineObject::ControlEnd) if hidden > 0 => hidden -= 1,
                _ => {
                    if hidden == 0 && ch != '\u{fffc}' {
                        out.push(ch)
                    }
                }
            }
        }
        out.trim().to_string()
    }
    fn lines(blocks: &Blocks, depth: usize, out: &mut Vec<String>) {
        if depth > 24 {
            return;
        }
        for b in blocks {
            match b.as_ref() {
                Block::Para(p) => {
                    let t = paragraph(p);
                    if !t.is_empty() {
                        out.push(t);
                    }
                }
                Block::Table(t) => {
                    for row in &t.rows {
                        for cell in &row.cells {
                            lines(&cell.blocks, depth + 1, out);
                        }
                    }
                }
            }
        }
    }
    fn visit(blocks: &Blocks, depth: usize, course: &str, out: &mut Vec<Card>) {
        if depth > 24 {
            return;
        }
        for b in blocks {
            if let Block::Table(t) = b.as_ref() {
                if t.props.caption.as_deref() == Some(crate::core::HEADER) {
                    continue;
                }
                let kind = t
                    .props
                    .caption
                    .as_deref()
                    .and_then(|c| c.strip_prefix("Écrinator · "))
                    .filter(|s| matches!(*s, "À retenir" | "Définition" | "Vocabulaire"));
                if let Some(kind) = kind {
                    let mut content = vec![];
                    for row in &t.rows {
                        for cell in &row.cells {
                            lines(&cell.blocks, depth + 1, &mut content);
                        }
                    }
                    let title = if content.is_empty() {
                        kind.to_string()
                    } else {
                        content.remove(0)
                    };
                    let answer = content.join("\n");
                    if answer.trim().is_empty() {
                        continue;
                    }
                    if kind == "Vocabulaire" {
                        let mut pairs = vec![];
                        for line in &content {
                            if let Some((a, b)) = line
                                .split_once(" : ")
                                .or_else(|| line.split_once(" = "))
                                .or_else(|| line.split_once(" → "))
                            {
                                if !a.trim().is_empty() && !b.trim().is_empty() {
                                    pairs.push((a.trim().to_string(), b.trim().to_string()));
                                }
                            }
                        }
                        if pairs.len() == content.len() {
                            for (question, answer) in pairs {
                                out.push(Card {
                                    course: course.into(),
                                    kind: kind.into(),
                                    question,
                                    answer,
                                });
                            }
                            continue;
                        }
                    }
                    out.push(Card {
                        course: course.into(),
                        kind: kind.into(),
                        question: if title == kind {
                            {let first=answer.lines().next().unwrap_or("");let notion=[" : "," est "," possède "," désigne "," représente "].iter().find_map(|sep|first.split_once(sep).map(|(a,_)|a)).unwrap_or(first);format!("Explique « {} »",notion.chars().take(60).collect::<String>())}
                        } else {
                            title
                        },
                        answer,
                    });
                } else {
                    for row in &t.rows {
                        for cell in &row.cells {
                            visit(&cell.blocks, depth + 1, course, out);
                        }
                    }
                }
            }
        }
    }
    let mut out = vec![];
    visit(&doc.body, 0, course, &mut out);
    out
}
pub fn sheet(cards: &[Card]) -> String {
    cards
        .iter()
        .map(|c| format!("{} — {}\n{}\n{}", c.course, c.kind, c.question, c.answer))
        .collect::<Vec<_>>()
        .join("\n\n")
}
