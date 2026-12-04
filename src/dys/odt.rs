//! Standard ODF properties omitted by Wordcraft's generic interchange model.
//! Preserve existing links, drawings, spans and text; add typography only.
use super::*;
use quick_xml::{
    Reader, Writer,
    events::{BytesEnd, BytesStart, BytesText, Event},
};
use std::io::{Cursor, Read, Write};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

fn attr(e: &BytesStart<'_>, key: &[u8]) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == key)
        .map(|a| String::from_utf8_lossy(&a.value).into_owned())
}
fn changed(e: &BytesStart<'_>, key: &[u8], value: &str) -> BytesStart<'static> {
    let mut out = e.to_owned();
    out.clear_attributes();
    for a in e.attributes().flatten() {
        if a.key.as_ref() != key {
            out.push_attribute((a.key.as_ref(), a.value.as_ref()));
        }
    }
    out.push_attribute((key, value.as_bytes()));
    out
}
fn decoded(t: &BytesText<'_>) -> Result<String, String> {
    let text = t.decode().map_err(|e| e.to_string())?;
    quick_xml::escape::unescape(&text)
        .map(|v| v.into_owned())
        .map_err(|e| e.to_string())
}
fn plain(events: &[Event<'_>]) -> Result<String, String> {
    let mut text = String::new();
    for e in events {
        match e {
            Event::Text(t) => text.push_str(&decoded(t)?),
            Event::GeneralRef(t) => {
                let entity = format!("&{};", t.decode().map_err(|e| e.to_string())?);
                text.push_str(&quick_xml::escape::unescape(&entity).map_err(|e| e.to_string())?);
            }
            Event::Empty(e) if e.name().as_ref() == b"text:s" => text.push_str(
                &" ".repeat(
                    attr(e, b"text:c")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(1usize)
                        .min(100000),
                ),
            ),
            Event::Empty(e) if e.name().as_ref() == b"text:tab" => text.push('\t'),
            Event::Empty(e) if e.name().as_ref() == b"text:line-break" => text.push('\n'),
            _ => {}
        }
    }
    Ok(text)
}
fn paragraph(
    doc: &Document,
    events: Vec<Event<'static>>,
    p: &Paragraph,
    n: usize,
    styles: &mut String,
) -> Result<Vec<u8>, String> {
    let mut out = Writer::new(Vec::new());
    let mut offset = 0;
    let first = events.first().ok_or("Paragraphe ODT vide")?;
    let Event::Start(start) = first else {
        return Err("Paragraphe ODT invalide".into());
    };
    let parent = attr(start, b"text:style-name").unwrap_or_else(|| "Standard".into());
    let mut properties = String::new();
    let resolved = doc.styles.resolve_para(&p.props);
    match resolved.line_spacing {
        LineSpacing::Multiple(v) => {
            properties.push_str(&format!(" fo:line-height=\"{}%\"", v * 100.))
        }
        LineSpacing::Exactly(v) => properties.push_str(&format!(" fo:line-height=\"{v}pt\"")),
        LineSpacing::AtLeast(v) => {
            properties.push_str(&format!(" style:line-height-at-least=\"{v}pt\""))
        }
    }
    {
        let value = resolved.space_after;
        properties.push_str(&format!(" fo:margin-bottom=\"{value}pt\""));
    }
    styles.push_str(&format!("<style:style style:name=\"EcrDysPara{n}\" style:family=\"paragraph\" style:parent-style-name=\"{}\"><style:paragraph-properties{properties}/></style:style>",quick_xml::escape::escape(&parent)));
    let emit = |writer: &mut Writer<Vec<u8>>,
                event: Event<'static>,
                at: usize,
                styles: &mut String|
     -> Result<(), String> {
        let c = p.props_of_char(at.min(p.len().saturating_sub(1)));
        let name = format!("EcrDysSpace{n}_{at}");
        let space = doc.styles.resolve_char(p.props.style.as_deref(), c).spacing;
        styles.push_str(&format!("<style:style style:name=\"{name}\" style:family=\"text\"><style:text-properties fo:letter-spacing=\"{space}pt\"/></style:style>"));
        let mut span = BytesStart::new("text:span");
        span.push_attribute(("text:style-name", name.as_str()));
        writer
            .write_event(Event::Start(span))
            .map_err(|e| e.to_string())?;
        writer.write_event(event).map_err(|e| e.to_string())?;
        writer
            .write_event(Event::End(BytesEnd::new("text:span")))
            .map_err(|e| e.to_string())?;
        Ok(())
    };
    out.write_event(Event::Start(changed(
        start,
        b"text:style-name",
        &format!("EcrDysPara{n}"),
    )))
    .map_err(|e| e.to_string())?;
    for event in events.into_iter().skip(1) {
        match event {
            Event::Text(t) => {
                let text = decoded(&t)?;
                let mut begin = 0;
                let mut space = None;
                for (at, ch) in text.char_indices() {
                    let current = doc
                        .styles
                        .resolve_char(
                            p.props.style.as_deref(),
                            p.props_of_char((offset + at).min(p.len().saturating_sub(1))),
                        )
                        .spacing;
                    if space.is_some_and(|v| v != current) {
                        emit(
                            &mut out,
                            Event::Text(BytesText::new(&text[begin..at]).into_owned()),
                            offset + begin,
                            styles,
                        )?;
                        begin = at;
                    }
                    space = Some(current);
                    let _ = ch;
                }
                if begin < text.len() {
                    emit(
                        &mut out,
                        Event::Text(BytesText::new(&text[begin..]).into_owned()),
                        offset + begin,
                        styles,
                    )?;
                }
                offset += text.len();
            }
            Event::GeneralRef(t) => {
                let entity = format!("&{};", t.decode().map_err(|e| e.to_string())?);
                let decoded = quick_xml::escape::unescape(&entity).map_err(|e| e.to_string())?;
                emit(&mut out, Event::GeneralRef(t), offset, styles)?;
                offset += decoded.len();
            }
            Event::Empty(e) if e.name().as_ref() == b"text:s" => {
                let count = attr(&e, b"text:c")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(1usize)
                    .min(100000);
                emit(&mut out, Event::Empty(e), offset, styles)?;
                offset += count;
            }
            Event::Empty(e)
                if e.name().as_ref() == b"text:tab" || e.name().as_ref() == b"text:line-break" =>
            {
                offset += 1;
                out.write_event(Event::Empty(e))
                    .map_err(|e| e.to_string())?;
            }
            e => out.write_event(e).map_err(|e| e.to_string())?,
        }
    }
    Ok(out.into_inner())
}
pub(crate) fn polish(raw: &[u8], doc: &Document) -> Result<Vec<u8>, String> {
    if !active(doc) {
        return Ok(raw.to_vec());
    }
    let mut candidates: Vec<_> = paragraphs(doc).into_iter().map(|(_, p)| p).collect();
    let mut input = ZipArchive::new(Cursor::new(raw)).map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    for i in 0..input.len() {
        let mut f = input.by_index(i).map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        files.push((f.name().to_owned(), bytes));
    }
    let file = files
        .iter_mut()
        .find(|(n, _)| n == "content.xml")
        .ok_or("ODT sans contenu")?;
    let text = String::from_utf8(file.1.clone()).map_err(|e| e.to_string())?;
    let mut reader = Reader::from_str(&text);
    let mut writer = Writer::new(Vec::new());
    let mut styles = String::new();
    let mut n = 0;
    loop {
        let e = reader.read_event().map_err(|e| e.to_string())?.into_owned();
        match e {
            Event::Start(ref p)
                if p.name().as_ref() == b"text:p" || p.name().as_ref() == b"text:h" =>
            {
                let name = p.name().as_ref().to_vec();
                let mut events = vec![e];
                let mut nested = 0;
                loop {
                    let e = reader.read_event().map_err(|e| e.to_string())?.into_owned();
                    let end = matches!(&e,Event::End(v)if v.name().as_ref()==name);
                    if matches!(e, Event::Eof) {
                        return Err("Paragraphe ODT incomplet".into());
                    }
                    if matches!(&e,Event::Start(v)if v.name().as_ref()==name) {
                        nested += 1;
                    }
                    events.push(e);
                    if end {
                        if nested == 0 {
                            break;
                        }
                        nested -= 1;
                    }
                }
                let text = plain(&events)?;
                if let Some(index) = candidates
                    .iter()
                    .position(|p| p.text == text && p.objects.is_empty())
                {
                    let p = candidates.remove(index);
                    if p.props
                        .style
                        .as_deref()
                        .is_some_and(|s| s.starts_with(PREFIX))
                    {
                        n += 1;
                        writer
                            .get_mut()
                            .extend(paragraph(doc, events, &p, n, &mut styles)?);
                    } else {
                        for e in events {
                            writer.write_event(e).map_err(|e| e.to_string())?;
                        }
                    }
                } else {
                    for e in events {
                        writer.write_event(e).map_err(|e| e.to_string())?;
                    }
                }
            }
            Event::Eof => break,
            e => writer.write_event(e).map_err(|e| e.to_string())?,
        }
    }
    file.1 = String::from_utf8(writer.into_inner())
        .map_err(|e| e.to_string())?
        .replace(
            "</office:automatic-styles>",
            &format!("{styles}</office:automatic-styles>"),
        )
        .into_bytes();

    if let Some((_, bytes)) = files.iter_mut().find(|(n, _)| n == "styles.xml") {
        let text = String::from_utf8(bytes.clone()).map_err(|e| e.to_string())?;
        let mut r = Reader::from_str(&text);
        let mut w = Writer::new(Vec::new());
        loop {
            let event = r.read_event().map_err(|e| e.to_string())?;
            let is_props = matches!(&event,Event::Start(e)|Event::Empty(e)if e.name().as_ref()==b"style:page-layout-properties");
            let event = if is_props {
                let empty = matches!(event, Event::Empty(_));
                let (Event::Start(e) | Event::Empty(e)) = event else {
                    unreachable!()
                };
                let mut e = e.into_owned();
                if let Some(bg) = doc.settings.page_color {
                    e = changed(&e, b"fo:background-color", &format!("#{}", bg.hex()));
                }
                if settings(doc).is_some_and(|s| s.landmarks) {
                    if let Some(b) = &doc.last_section.page_borders {
                        for (side, line) in [
                            ("top", &b.top),
                            ("right", &b.right),
                            ("bottom", &b.bottom),
                            ("left", &b.left),
                        ] {
                            if let Some(line) = line {
                                let value = format!(
                                    "{}pt solid #{}",
                                    line.width,
                                    line.color.unwrap_or(Rgb(0, 0, 0)).hex()
                                );
                                e = changed(&e, format!("fo:border-{side}").as_bytes(), &value);
                            }
                        }
                    }
                }
                if empty {
                    Event::Empty(e)
                } else {
                    Event::Start(e)
                }
            } else {
                event.into_owned()
            };
            if matches!(event, Event::Eof) {
                break;
            }
            w.write_event(event).map_err(|e| e.to_string())?;
        }
        *bytes = w.into_inner();
    }
    let mut result = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in files {
        result
            .start_file(
                &name,
                SimpleFileOptions::default().compression_method(if name == "mimetype" {
                    CompressionMethod::Stored
                } else {
                    CompressionMethod::Deflated
                }),
            )
            .map_err(|e| e.to_string())?;
        result.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    Ok(result.finish().map_err(|e| e.to_string())?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn colour_only_odf_keeps_inherited_spacing_when_aeration_is_off() {
        crate::verification::init_fonts();
        let mut doc = Document::new();
        doc.styles.styles.push(Style {
            id: "CourseSpacing".into(),
            kind: StyleKind::Paragraph,
            para: wordcraft_doc::ParaProps {
                line_spacing: Some(LineSpacing::Multiple(1.25)),
                space_after: Some(7.),
                ..Default::default()
            },
            chr: CharProps {
                spacing: Some(0.8),
                ..Default::default()
            },
            ..Default::default()
        });
        let mut p = Paragraph::with_text("Une école pour lire.", CharProps::default());
        p.props.style = Some("CourseSpacing".into());
        doc.body = vec![wordcraft_doc::para_block(p)];
        let c = Settings {
            typography: false,
            colour: Colour::Words,
            ..Default::default()
        };
        let adapted = prepare(&doc, &Selection::caret(Pos::body(0, 0)), &c, false)
            .unwrap()
            .doc;
        let bytes = crate::odt_project::encode(&adapted).unwrap();
        let mut zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("content.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert!(xml.contains("fo:line-height=\"125%\""));
        assert!(xml.contains("fo:margin-bottom=\"7pt\""));
        assert!(xml.contains("fo:letter-spacing=\"0.8pt\""));
        assert_eq!(clear_document(&adapted).unwrap(), doc);
    }
    #[test]
    fn standard_odf_preserves_spacing_text_and_page_landmarks() {
        crate::verification::init_fonts();
        let mut session = Session::new(Document::new());
        session.run("text.insert",&serde_json::json!({"text":"L’école & la nature : deux  espaces.\nUne seconde ligne."})).unwrap();
        let settings = Settings {
            letters: 0.8,
            words: 3.,
            line: 2.,
            landmarks: true,
            ..Default::default()
        };
        let prepared = prepare(&session.doc, &session.sel, &settings, false).unwrap();
        let bytes = crate::odt_project::encode(&prepared.doc).unwrap();
        let mut zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("content.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert!(xml.contains("fo:line-height=\"200%\""));
        assert!(xml.contains("fo:letter-spacing=\"3.8pt\""));
        assert!(xml.contains("fo:letter-spacing=\"0.8pt\""));
        let mut page = String::new();
        zip.by_name("styles.xml")
            .unwrap()
            .read_to_string(&mut page)
            .unwrap();
        assert!(page.contains("fo:border-left=\"1.5pt solid #007654\""));
        assert_eq!(
            crate::odt_project::open("cours.odt", &bytes)
                .unwrap()
                .plain_text(StoryRef::Body),
            session.doc.plain_text(StoryRef::Body)
        );
    }
}
