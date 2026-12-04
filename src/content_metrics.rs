//! Counts the pupil's writing, excluding the fixed header and labelled scaffolds.
use wordcraft_doc::{Block, Blocks, Document};
pub const GUIDE: &str = "EcrGuide";
pub const SCAFFOLD: &str = "EcrScaffold";
pub fn guided_paragraph(hint: &str) -> Result<wordcraft_doc::Paragraph, String> {
    let mut p = crate::core::text(hint, 11., false, wordcraft_doc::props::Rgb(78, 94, 115));
    let props = crate::core::text("", 12., false, wordcraft_doc::props::Rgb(30, 49, 73)).mark;
    p.mark = props.clone();
    let end = p.text.len();
    p.insert_object(end, wordcraft_doc::InlineObject::ControlEnd, &props)
        .map_err(|e| e.to_string())?;
    let c = wordcraft_doc::ContentControl {
        tag: "ecr.answer".into(),
        title: "Écrire la réponse".into(),
        kind: wordcraft_doc::ControlKind::RichText,
        showing_placeholder: true,
        temporary: true,
        placeholder_text: hint.into(),
        run_props: Some(props.clone()),
        ..Default::default()
    };
    p.insert_object(
        0,
        wordcraft_doc::InlineObject::ControlStart {
            control: Box::new(c),
        },
        &props,
    )
    .map_err(|e| e.to_string())?;
    Ok(p)
}
pub fn words(doc: &Document) -> usize {
    fn count(doc:&Document,blocks: &Blocks, depth: usize,seen:&mut std::collections::HashSet<u32>) -> usize {
        if depth > 24 {
            return 0;
        }
        blocks
            .iter()
            .map(|b| match b.as_ref() {
                Block::Para(p) => {
                    if p.props
                        .style
                        .as_deref()
                        .is_some_and(|s| s == GUIDE || s == SCAFFOLD)
                    {
                        0
                    } else {
                        let mut hidden = 0usize;
                        let mut text = String::new();
                        for (off, c) in p.text.char_indices() {
                            match p.object_at(off) {
                                Some(wordcraft_doc::InlineObject::ControlStart { control })
                                    if control.showing_placeholder =>
                                {
                                    hidden += 1
                                }
                                Some(wordcraft_doc::InlineObject::ControlEnd) if hidden > 0 => {
                                    hidden -= 1
                                }
                                _ => {
                                    if hidden == 0 && c != '\u{fffc}' {
                                        text.push(c);
                                    }
                                }
                            }
                        }
                        let words=text.split_whitespace()
                            .filter(|w| w.chars().any(char::is_alphanumeric))
                            .count();
                        words+p.objects.iter().filter_map(|o|match o{wordcraft_doc::InlineObject::Shape{story:Some(id),..}=>Some(*id),_=>None}).map(|id|{if seen.insert(id){doc.parts.get(&id).filter(|p|p.kind==wordcraft_doc::PartKind::TextBox).map(|p|count(doc,&p.blocks,depth+1,seen)).unwrap_or(0)}else{0}}).sum::<usize>()
                    }
                }
                Block::Table(t) => {
                    if t.props.caption.as_deref() == Some(crate::core::HEADER) {
                        0
                    } else {
                        t.rows
                            .iter()
                            .flat_map(|r| &r.cells)
                            .map(|c| count(doc,&c.blocks, depth + 1,seen))
                            .sum()
                    }
                }
            })
            .sum()
    }
    count(doc,&doc.body, 0,&mut std::collections::HashSet::new())
}
