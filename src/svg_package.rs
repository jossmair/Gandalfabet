//! Standard ODF SVG pictures with the existing PNG retained as a fallback.
use std::{
    collections::BTreeSet,
    io::{Cursor, Read, Write},
};
use wordcraft_doc::{Document, InlineObject};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};
pub const PLACEMENT:&str="Ecrinator.Placement.";
pub const MARKER: &str = "Écrinator.SVG.";
pub fn polish(raw: &[u8], doc: &Document) -> Result<Vec<u8>, String> {
    let mut vectors = Vec::new();
    doc.objects_in_reading_order(&mut |o| match o {
        InlineObject::Graphic { graphic, .. } => vectors.push(crate::vector_art::svg(graphic).ok()),
        InlineObject::Shape { .. } => vectors.push(None),
        _ => {}
    });
    let mut placements=Vec::new();
    doc.objects_in_reading_order(&mut |o|{let f=match o{InlineObject::Image{float,..}|InlineObject::Graphic{float,..}|InlineObject::Shape{float,..}=>float,_=>return};if f.wrap!=wordcraft_doc::para::Wrap::Inline&&f.h_rel==wordcraft_doc::para::Anchor::Page&&f.v_rel==wordcraft_doc::para::Anchor::Page{placements.push(f.clone());}});
    let max_pinned_page=if placements.iter().any(|f|f.pinned_page.is_some()){let mut s=wordcraft_engine::Session::new(doc.clone());s.layout().pages.len().saturating_sub(1)}else{usize::MAX};
    let mut input = ZipArchive::new(Cursor::new(raw)).map_err(|e| e.to_string())?;
    let mut occupied: BTreeSet<_> = input.file_names().map(str::to_owned).collect();
    let mut assets = Vec::<(String, String)>::new();
    let mut total = 0usize;
    let mut files = Vec::new();
    for i in 0..input.len() {
        let mut f = input.by_index(i).map_err(|e| e.to_string())?;
        let name = f.name().to_string();
        let mut data = Vec::new();
        f.read_to_end(&mut data).map_err(|e| e.to_string())?;
        if name == "content.xml" {
            let xml = String::from_utf8(data).map_err(|e| e.to_string())?;
            let mut result = String::new();let mut placement_styles=String::new();
            let mut rest = xml.as_str();
            while let Some(start) = rest.find("<draw:frame ") {
                result.push_str(&rest[..start]);
                rest = &rest[start..];
                let end = rest.find("</draw:frame>").ok_or("Cadre ODT incomplet")?
                    + "</draw:frame>".len();
                let mut frame = rest[..end].to_string();
                rest = &rest[end..];
                if let Some(at)=frame.find(PLACEMENT){let after=&frame[at+PLACEMENT.len()..];if let Some(colon)=after.find(':'){if let Ok(index)=after[..colon].parse::<usize>(){
                    let f=placements.get(index).ok_or("Position ODT sans illustration correspondante")?;
                    let marker=format!("{PLACEMENT}{index}:");frame=frame.replacen(&marker,"",1);
                    if !frame.contains("svg:x="){
                        let wrapping=match f.wrap{wordcraft_doc::para::Wrap::InFrontOfText=>r#"style:wrap="run-through" style:run-through="foreground""#,wordcraft_doc::para::Wrap::BehindText=>r#"style:wrap="run-through" style:run-through="background""#,_=>r#"style:wrap="parallel""#};
                        placement_styles.push_str(&format!(r#"<style:style style:name="EcrPlaced{index}" style:family="graphic"><style:graphic-properties {wrapping} style:horizontal-pos="from-left" style:horizontal-rel="page" style:vertical-pos="from-top" style:vertical-rel="page" fo:margin-left="8pt" fo:margin-right="8pt" fo:margin-top="4pt" fo:margin-bottom="4pt"/></style:style>"#));
                        let pinned_anchor=f.pinned_page.map(|p|format!(r#"text:anchor-type="page" text:anchor-page-number="{}""#,p.min(max_pinned_page).saturating_add(1)));
                        let anchor=if let Some(value)=&pinned_anchor{value.as_str()}else if matches!(f.wrap,wordcraft_doc::para::Wrap::InFrontOfText|wordcraft_doc::para::Wrap::BehindText){r#"text:anchor-type="char""#}else{r#"text:anchor-type="paragraph""#};
                        frame=frame.replacen("<draw:frame ",&format!(r#"<draw:frame draw:style-name="EcrPlaced{index}" svg:x="{}pt" svg:y="{}pt" "#,f.x,f.y),1).replace(r#"text:anchor-type="as-char""#,anchor);
                    }
                }}}
                let mut svg = None;
                if let Some(at) = frame.find(MARKER) {
                    let after = &frame[at + MARKER.len()..];
                    if let Some(colon) = after.find(':') {
                        if let Ok(index) = after[..colon].parse::<usize>() {
                            svg = vectors.get(index).cloned().flatten();
                            let marker = format!("{MARKER}{index}:");
                            frame = frame.replacen(&marker, "", 1);
                        }
                    }
                } else if let Some(at) = frame.find("<svg:desc>") {
                    if let Some(end) = frame[at..].find("</svg:desc>") {
                        let text = &frame[at + 10..at + end];
                        if let Ok(text) = quick_xml::escape::unescape(text) {
                            if let Some(json) = text.strip_prefix("Écrinator.Scratch.v1:") {
                                if let Ok(script) =
                                    serde_json::from_str::<crate::scratch::Script>(json)
                                {
                                    svg = script.svg().ok().map(|s| s.0);
                                }
                            }
                        }
                    }
                }
                if let Some(svg) = svg {
                    total = total.saturating_add(svg.len());
                    if total > 32_000_000 {
                        return Err("Les dessins vectoriels de cet export dépassent 32 Mo.".into());
                    }
                    let mut n = assets.len();
                    let file = loop {
                        let path = format!("Pictures/ecr-vector-{n}.svg");
                        if occupied.insert(path.clone()) {
                            break path;
                        }
                        n += 1;
                    };
                    let primary = format!(
                        r#"<draw:image xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad" draw:mime-type="image/svg+xml"/>"#
                    );
                    if let Some(at) = frame.find("<draw:image ") {
                        frame.insert_str(at, &primary);
                        assets.push((file, svg));
                    }
                }
                result.push_str(&frame);
            }
            result.push_str(rest);
            data = result.replace("</office:automatic-styles>",&format!("{placement_styles}</office:automatic-styles>")).into_bytes();
        }
        files.push((name, data));
    }
    let entries=assets.iter().map(|(name,_)|format!(r#"<manifest:file-entry manifest:full-path="{name}" manifest:media-type="image/svg+xml"/>"#)).collect::<String>();
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, mut data) in files {
        if name == "META-INF/manifest.xml" {
            let xml = String::from_utf8(data).map_err(|e| e.to_string())?;
            data = xml
                .replace(
                    "</manifest:manifest>",
                    &format!("{entries}</manifest:manifest>"),
                )
                .into_bytes();
        }
        out.start_file(
            &name,
            SimpleFileOptions::default().compression_method(if name == "mimetype" {
                CompressionMethod::Stored
            } else {
                CompressionMethod::Deflated
            }),
        )
        .map_err(|e| e.to_string())?;
        out.write_all(&data).map_err(|e| e.to_string())?;
    }
    for (name, svg) in assets {
        out.start_file(
            name,
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
        )
        .map_err(|e| e.to_string())?;
        out.write_all(svg.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(out.finish().map_err(|e| e.to_string())?.into_inner())
}
