//! Printable page ruling; generated locally at 8 pixels/mm, never a text table.
use std::sync::Arc;
use wordcraft_doc::{Document, PagePicture};
use wordcraft_engine::Session;
pub const NAMES: [&str; 4] = [
    "Blanc",
    "Seyès · 8 mm",
    "Petits carreaux · 5 mm",
    "Millimétré",
];
pub fn current(d: &Document) -> usize {
    d.settings
        .page_picture
        .as_ref()
        .and_then(|p| p.title.strip_prefix("Ecrinator.Paper."))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}
fn install(d: &mut Document, kind: usize) -> Result<(), String> {
    if kind > 3 {
        return Err("Fond de page inconnu".into());
    }
    if kind == 0 {
        d.settings.page_picture = None;
        return Ok(());
    }
    let page = &d.last_section;
    if d.sections()
        .iter()
        .any(|(_, p)| (p.page_w - page.page_w).abs() > 0.1 || (p.page_h - page.page_h).abs() > 0.1)
    {
        return Err(
            "Les fonds réglés en millimètres nécessitent des pages de même format et orientation."
                .into(),
        );
    }
    let w = (page.page_w * 25.4 / 72. * 8.).round() as u32;
    let h = (page.page_h * 25.4 / 72. * 8.).round() as u32;
    if w == 0 || h == 0 || w as u64 * h as u64 > 10_000_000 {
        return Err("Format de page trop grand".into());
    }
    let mut im = image::RgbaImage::new(w, h);
    let major = if kind == 1 {
        64
    } else if kind == 2 {
        40
    } else {
        80
    };
    let minor = if kind == 1 {
        16
    } else if kind == 3 {
        8
    } else {
        40
    };
    for y in 0..h {
        for x in 0..w {
            let strong = y % major == 0 || x % major == 0;
            let fine = y % minor == 0 || (kind == 3 && x % minor == 0);
            if strong || fine {
                im.put_pixel(
                    x,
                    y,
                    image::Rgba(if strong {
                        [126, 151, 193, 175]
                    } else {
                        [173, 188, 217, 100]
                    }),
                );
            }
            if kind == 1 && x == 224 {
                im.put_pixel(x, y, image::Rgba([195, 80, 107, 180]));
            }
        }
    }
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(im)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let key = format!("ecr-paper-{kind}-{w}-{h}.png");
    d.media.insert(key.clone(), Arc::new(bytes.into_inner()));
    d.settings.page_picture = Some(PagePicture {
        media: key,
        fill_type: "frame".into(),
        title: format!("Ecrinator.Paper.{kind}"),
    });
    Ok(())
}
pub fn refresh(d: &mut Document) -> Result<(), String> {
    let kind = current(d);
    if kind > 0 {
        install(d, kind)?;
    }
    Ok(())
}
pub fn apply(s: &mut Session, kind: usize) -> Result<(), String> {
    if current(&s.doc) == kind {
        return Ok(());
    }
    let mut d = s.doc.clone();
    install(&mut d, kind)?;
    s.checkpoint("Fond de page");
    s.doc = d;
    s.touch();
    s.relayout();
    Ok(())
}
pub fn odt(files: &mut Vec<(String, Vec<u8>)>, d: &Document) -> Result<(), String> {
    if current(d) == 0 {
        return Ok(());
    }
    let p = d.settings.page_picture.as_ref().ok_or("Fond absent")?;
    let data = d.media.get(&p.media).ok_or("Image du fond absente")?;
    files.push(("Pictures/ecr-paper.png".into(), data.as_ref().clone()));
    let bg = r#"<style:background-image xlink:href="Pictures/ecr-paper.png" xlink:type="simple" xlink:actuate="onLoad" style:repeat="stretch"/>"#;
    for (name, data) in files.iter_mut() {
        if name == "styles.xml" || name == "content.xml" {
            let input = String::from_utf8(data.clone()).map_err(|e| e.to_string())?;
            let mut reader = quick_xml::Reader::from_str(&input);
            let mut writer = quick_xml::Writer::new(Vec::new());
            loop {
                use quick_xml::events::{BytesEnd, Event};
                let e = reader.read_event().map_err(|e| e.to_string())?;
                match e {
                    Event::Empty(e) if e.name().as_ref() == b"style:page-layout-properties" => {
                        writer
                            .write_event(Event::Start(e.into_owned()))
                            .map_err(|e| e.to_string())?;
                        writer.get_mut().extend_from_slice(bg.as_bytes());
                        writer
                            .write_event(Event::End(BytesEnd::new("style:page-layout-properties")))
                            .map_err(|e| e.to_string())?;
                    }
                    Event::End(e) if e.name().as_ref() == b"style:page-layout-properties" => {
                        writer.get_mut().extend_from_slice(bg.as_bytes());
                        writer
                            .write_event(Event::End(e.into_owned()))
                            .map_err(|e| e.to_string())?;
                    }
                    Event::Eof => break,
                    e => writer
                        .write_event(e.into_owned())
                        .map_err(|e| e.to_string())?,
                }
            }
            *data = writer.into_inner();
        } else if name == "META-INF/manifest.xml" {
            *data=String::from_utf8(data.clone()).map_err(|e|e.to_string())?.replace("</manifest:manifest>",r#"<manifest:file-entry manifest:full-path="Pictures/ecr-paper.png" manifest:media-type="image/png"/></manifest:manifest>"#).into_bytes();
        }
    }
    Ok(())
}
