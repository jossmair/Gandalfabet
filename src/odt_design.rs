//! ODF 1.3 teaching-card styles and a standard table background for the banner.
//! This modifies only our generated interchange package, never the working model.
use quick_xml::{
    Reader, Writer,
    events::{BytesStart, Event},
};
use std::{
    io::{Cursor, Read, Write},
    sync::Arc,
};
use wordcraft_doc::{
    Block, Document, Paragraph, Table, para_block,
    props::{Border, BorderStyle},
};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};
fn tables<'a>(blocks: &'a [Arc<Block>], out: &mut Vec<&'a Table>, depth: usize) {
    if depth > 32 {
        return;
    }
    for b in blocks {
        if let Some(t) = b.as_table() {
            out.push(t);
            for row in &t.rows {
                for cell in &row.cells {
                    tables(&cell.blocks, out, depth + 1);
                }
            }
        }
    }
}
fn border(b: Option<&Border>) -> String {
    let Some(b) = b else { return "none".into() };
    if b.style == BorderStyle::None {
        return "none".into();
    }
    let kind = match b.style {
        BorderStyle::Double => "double",
        BorderStyle::Dashed => "dashed",
        BorderStyle::Dotted => "dotted",
        _ => "solid",
    };
    format!(
        "{}pt {kind} #{}",
        b.width.clamp(0.1, 8.),
        b.color
            .unwrap_or(wordcraft_doc::props::Rgb(135, 155, 181))
            .hex()
    )
}
fn cell_style(t: &Table, header: bool, tn: usize) -> String {
    let p = t.props.cell_margins.unwrap_or([6., 10., 6., 10.]);
    let borders = t.props.borders.as_ref();
    let mut attrs = format!(
        " style:vertical-align=\"middle\" fo:padding-top=\"{}pt\" fo:padding-right=\"{}pt\" fo:padding-bottom=\"{}pt\" fo:padding-left=\"{}pt\"",
        p[0], p[1], p[2], p[3]
    );
    attrs.push_str(&format!(
        " fo:background-color=\"{}\"",
        if header {
            "transparent".into()
        } else {
            t.props
                .shading
                .map(|c| format!("#{}", c.hex()))
                .unwrap_or_else(|| "transparent".into())
        }
    ));
    for (side, b) in [
        ("top", borders.and_then(|b| b.top.as_ref())),
        ("right", borders.and_then(|b| b.right.as_ref())),
        ("bottom", borders.and_then(|b| b.bottom.as_ref())),
        ("left", borders.and_then(|b| b.left.as_ref())),
    ] {
        attrs.push_str(&format!(
            " fo:border-{side}=\"{}\"",
            if header { "none".into() } else { border(b) }
        ));
    }
    format!(
        "<style:style style:name=\"EcrCell{tn}\" style:family=\"table-cell\"><style:table-cell-properties{attrs}/></style:style>"
    )
}
fn replace_attr(
    e: &BytesStart<'_>,
    key: &[u8],
    value: &str,
) -> Result<BytesStart<'static>, String> {
    let mut out = e.to_owned();
    out.clear_attributes();
    for attr in e.attributes() {
        let a = attr.map_err(|e| e.to_string())?;
        if a.key.as_ref() != key {
            out.push_attribute((a.key.as_ref(), a.value.as_ref()));
        }
    }
    out.push_attribute((key, value.as_bytes()));
    Ok(out)
}
fn banner_png(doc: &Document, t: &Table) -> Result<Vec<u8>, String> {
    let height = crate::core::banner_height(t);
    let mut scratch = Document::new();
    scratch.media = doc.media.clone();
    scratch.last_section.page_w = t.props.width.unwrap_or(doc.last_section.page_w);
    scratch.last_section.page_h = crate::core::banner_height(t) + 24.;
    scratch.last_section.margin_top = 0.;
    scratch.last_section.margin_bottom = 0.;
    let mut t = t.clone();
    for row in &mut t.rows {
        for c in &mut row.cells {
            c.blocks = vec![para_block(Paragraph::new())];
        }
    }
    scratch.body = vec![Arc::new(wordcraft_doc::Block::Table(t))];
    let mut s = wordcraft_engine::Session::new(scratch);
    let layout = s.layout();
    let page = layout.pages.first().ok_or("Fond de bandeau non composé")?;
    let r = wordcraft_engine::render::render_page(&s.doc, page, 3., &Default::default());
    let image = image::RgbaImage::from_raw(r.width, r.height, r.pixels)
        .ok_or("Fond de bandeau invalide")?;
    let h = ((height * 3.).ceil() as u32).min(image.height());
    let crop = image::DynamicImage::ImageRgba8(image).crop_imm(0, 0, r.width, h);
    let mut bytes = Cursor::new(Vec::new());
    crop.write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(bytes.into_inner())
}
fn install_banner_first_page(files:&mut [(String,Vec<u8>)])->Result<(),String>{
    let (_,data)=files.iter_mut().find(|(n,_)|n=="styles.xml").ok_or("ODT sans styles")?;
    let xml=String::from_utf8(data.clone()).map_err(|e|e.to_string())?;
    let start=xml.find("<style:page-layout ").ok_or("ODT sans mise en page")?;
    let end=start+xml[start..].find("</style:page-layout>").ok_or("Mise en page ODT incomplète")?+"</style:page-layout>".len();
    let mut reader=Reader::from_str(&xml[start..end]);let mut writer=Writer::new(Vec::new());
    loop{let event=reader.read_event().map_err(|e|e.to_string())?;let event=match event{
        Event::Start(e)if e.name().as_ref()==b"style:page-layout"=>Event::Start(replace_attr(&e,b"style:name","EcrFirstPageLayout")?),
        Event::Start(e)if e.name().as_ref()==b"style:page-layout-properties"=>Event::Start(replace_attr(&e,b"fo:margin-top","0pt")?),
        Event::Empty(e)if e.name().as_ref()==b"style:page-layout-properties"=>Event::Empty(replace_attr(&e,b"fo:margin-top","0pt")?),
        Event::Eof=>break,e=>e.into_owned(),};writer.write_event(event).map_err(|e|e.to_string())?;}
    let layout=String::from_utf8(writer.into_inner()).map_err(|e|e.to_string())?;
    let mut reader=Reader::from_str(&xml);let mut next="Standard".to_owned();
    loop{match reader.read_event().map_err(|e|e.to_string())?{Event::Start(e)|Event::Empty(e)if e.name().as_ref()==b"style:master-page"=>{for a in e.attributes(){let a=a.map_err(|e|e.to_string())?;if a.key.as_ref()==b"style:name"{next=String::from_utf8(a.value.to_vec()).map_err(|e|e.to_string())?;}}break;},Event::Eof=>break,_=>{}}}
    *data=xml.replace("</office:automatic-styles>",&format!("{layout}</office:automatic-styles>")).replace("</office:master-styles>",&format!(r#"<style:master-page style:name="EcrFirstPage" style:page-layout-name="EcrFirstPageLayout" style:next-style-name="{next}"/></office:master-styles>"#)).into_bytes();Ok(())
}
pub fn polish(raw: &[u8], doc: &Document) -> Result<Vec<u8>, String> {
    let dys_package = crate::dys::odt::polish(raw, doc)?;
    let math_package = polish_math(&dys_package, doc)?;
    let geometry_package = polish_geometry(&math_package, doc)?;
    let raw = geometry_package.as_slice();
    let mut all = Vec::new();
    tables(&doc.body, &mut all, 0);
    let managed: Vec<_> = all
        .iter()
        .enumerate()
        .filter_map(|(i, t)| {
            let caption = t.props.caption.as_deref()?;
            caption.starts_with("Écrinator · ").then_some((
                i + 1,
                *t,
                caption == crate::core::HEADER,
            ))
        })
        .collect();
    let credit_xml = crate::image_credits::metadata_xml(doc)?;
    if managed.is_empty() && credit_xml.is_empty() && crate::paper::current(doc)==0 {
        return Ok(raw.to_vec());
    }
    let mut source = ZipArchive::new(Cursor::new(raw)).map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    for i in 0..source.len() {
        let mut f = source.by_index(i).map_err(|e| e.to_string())?;
        let mut data = Vec::new();
        f.read_to_end(&mut data).map_err(|e| e.to_string())?;
        files.push((f.name().to_owned(), data));
    }
    if !credit_xml.is_empty() {
        if let Some((_, meta)) = files.iter_mut().find(|(n, _)| n == "meta.xml") {
            let xml = String::from_utf8(meta.clone()).map_err(|e| e.to_string())?;
            *meta = xml
                .replace("</office:meta>", &format!("{credit_xml}</office:meta>"))
                .into_bytes();
        }
    }
    let mut styles = String::new();
    let mut background = None;
    for (tn, t, header) in &managed {
        styles.push_str(&cell_style(t, *header, *tn));
        if *header {
            background = Some(banner_png(doc, t)?);
            install_banner_first_page(&mut files)?;
            let width = doc.last_section.page_w;
            let left=-doc.last_section.margin_left;let right=-doc.last_section.margin_right;
            let mut k=0;
            for row in &t.rows{for cell in &row.cells{for block in &cell.blocks{if let Some(p)=block.as_para(){
                let spacing=match p.props.line_spacing{Some(wordcraft_doc::props::LineSpacing::Multiple(v))=>format!("{}%",v*100.),_=>"100%".into()};
                let size=p.mark.size.unwrap_or(12.);let before=p.props.space_before.unwrap_or(0.);let after=p.props.space_after.unwrap_or(0.);
                styles.push_str(&format!(r#"<style:style style:name="EcrBannerP{k}" style:family="paragraph"><style:paragraph-properties fo:margin-top="{before}pt" fo:margin-bottom="{after}pt" fo:line-height="{spacing}"/><style:text-properties fo:font-size="{size}pt" fo:font-family="Arial"/></style:style>"#));k+=1;
            }}}}
            styles.push_str(&format!("<style:style style:name=\"EcrBanner\" style:family=\"table\" style:master-page-name=\"EcrFirstPage\"><style:table-properties style:width=\"{width}pt\" table:align=\"left\" fo:margin-left=\"{left}pt\" fo:margin-right=\"{right}pt\" fo:margin-bottom=\"12pt\"><style:background-image xlink:href=\"Pictures/ecr-banner.png\" xlink:type=\"simple\" xlink:actuate=\"onLoad\" style:repeat=\"stretch\"/></style:table-properties></style:style><style:style style:name=\"EcrBannerRow\" style:family=\"table-row\"><style:table-row-properties style:min-row-height=\"{}pt\" fo:keep-together=\"always\"/></style:style>",crate::core::banner_height(t)));
        }
    }
    let content = files
        .iter_mut()
        .find(|(name, _)| name == "content.xml")
        .ok_or("ODT sans contenu")?;
    let input = String::from_utf8(content.1.clone())
        .map_err(|e| e.to_string())?
        .replace(
            "</office:automatic-styles>",
            &format!("{styles}</office:automatic-styles>"),
        );
    let mut reader = Reader::from_str(&input);
    let mut writer = Writer::new(Vec::new());
    let mut stack: Vec<Option<(usize, bool)>> = Vec::new();
    let mut count = 0;
    let mut banner_paragraph=0;
    loop {
        let event = reader.read_event().map_err(|e| e.to_string())?;
        let next = match event {
            Event::Start(e) if e.name().as_ref() == b"table:table" => {
                count += 1;
                let m = managed
                    .iter()
                    .find(|(tn, _, _)| *tn == count)
                    .map(|(tn, _, h)| (*tn, *h));
                stack.push(m);
                Event::Start(if m.is_some_and(|(_, h)| h) {
                    replace_attr(&e, b"table:style-name", "EcrBanner")?
                } else {
                    e.into_owned()
                })
            }
            Event::Start(e) if e.name().as_ref() == b"table:table-cell" => {
                Event::Start(if let Some((tn, _)) = stack.last().copied().flatten() {
                    replace_attr(&e, b"table:style-name", &format!("EcrCell{tn}"))?
                } else {
                    e.into_owned()
                })
            }
            Event::Start(e)
                if e.name().as_ref() == b"table:table-row"
                    && stack.last().copied().flatten().is_some_and(|(_, h)| h) =>
            {
                Event::Start(replace_attr(&e, b"table:style-name", "EcrBannerRow")?)
            }
            Event::Start(e) if e.name().as_ref()==b"text:p" && stack.last().copied().flatten().is_some_and(|(_,h)|h)=>{
                let styled=replace_attr(&e,b"text:style-name",&format!("EcrBannerP{banner_paragraph}"))?;banner_paragraph+=1;Event::Start(styled)
            }
            Event::End(e) if e.name().as_ref() == b"table:table" => {
                stack.pop();
                Event::End(e.into_owned())
            }
            Event::Eof => break,
            e => e.into_owned(),
        };
        writer.write_event(next).map_err(|e| e.to_string())?;
    }
    content.1 = writer.into_inner();
    if let Some(data) = background {
        files.push(("Pictures/ecr-banner.png".into(), data));
        let manifest = files
            .iter_mut()
            .find(|(name, _)| name == "META-INF/manifest.xml")
            .ok_or("ODT sans manifeste")?;
        manifest.1=String::from_utf8(manifest.1.clone()).map_err(|e|e.to_string())?.replace("</manifest:manifest>","<manifest:file-entry manifest:full-path=\"Pictures/ecr-banner.png\" manifest:media-type=\"image/png\"/></manifest:manifest>").into_bytes();
    }
    crate::paper::odt(&mut files,doc)?;
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        let method = if name == "mimetype" {
            CompressionMethod::Stored
        } else {
            CompressionMethod::Deflated
        };
        zip.start_file(
            name,
            SimpleFileOptions::default().compression_method(method),
        )
        .map_err(|e| e.to_string())?;
        zip.write_all(&data).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

// Match the preorder used by the public ODF writer, including nested tables.
fn polish_math(raw: &[u8], doc: &Document) -> Result<Vec<u8>, String> {
    let mut all = Vec::new();
    tables(&doc.body, &mut all, 0);
    let maths: Vec<_> = all
        .iter()
        .enumerate()
        .filter(|(_, t)| {
            t.props
                .description
                .as_deref()
                .is_some_and(|d| d.starts_with("ecrinator-math-") || d.starts_with(crate::arithmetic::DESIGN))
        })
        .collect();
    if maths.is_empty() {
        return Ok(raw.to_vec());
    }
    let mut styles = String::new();
    for (i, t) in &maths {
        let n = i + 1;
        let width = t.props.width.unwrap_or_else(|| t.grid.iter().sum());
        styles.push_str(&format!(r#"<style:style style:name="EcrMath{n}" style:family="table"><style:table-properties style:width="{width}pt" table:align="left" fo:margin-left="0pt" fo:margin-right="0pt"/></style:style>"#));
        for (r, row) in t.rows.iter().enumerate() {
            let height = row.props.height.unwrap_or(24.);
            styles.push_str(&format!(r#"<style:style style:name="EcrMath{n}R{r}" style:family="table-row"><style:table-row-properties style:min-row-height="{height}pt" fo:keep-together="always"/></style:style>"#));
            for (c, cell) in row.cells.iter().enumerate() {
                let borders = cell.props.borders.as_ref().or(t.props.borders.as_ref());
                let mut attrs = String::new();
                for (side, b) in [
                    ("top", borders.and_then(|b| b.top.as_ref())),
                    ("right", borders.and_then(|b| b.right.as_ref())),
                    ("bottom", borders.and_then(|b| b.bottom.as_ref())),
                    ("left", borders.and_then(|b| b.left.as_ref())),
                ] {
                    attrs.push_str(&format!(" fo:border-{side}=\"{}\"", border(b)));
                }
                if let Some(color) = cell.props.shading {
                    attrs.push_str(&format!(" fo:background-color=\"#{}\"", color.hex()));
                }
                let valign=match cell.props.valign.unwrap_or_default(){wordcraft_doc::props::VAlign::Top=>"top",wordcraft_doc::props::VAlign::Bottom=>"bottom",_=>"middle"};
                styles.push_str(&format!(r#"<style:style style:name="EcrMath{n}R{r}C{c}" style:family="table-cell"><style:table-cell-properties fo:padding="0pt" style:vertical-align="{valign}"{attrs}/></style:style>"#));
                if let Some(p)=cell.blocks.first().and_then(|b|b.as_para()).filter(|p|cell.blocks.len()==1&&p.objects.is_empty()){
                    let stops=p.props.tabs.as_ref().map(|tabs|tabs.iter().map(|t|format!(r#"<style:tab-stop style:position="{}pt" style:type="center"/>"#,t.pos)).collect::<String>()).unwrap_or_default();
                    let tabs=if stops.is_empty(){String::new()}else{format!("<style:tab-stops>{stops}</style:tab-stops>")};
                    let overhang=if p.props.tabs.is_some(){r#" fo:margin-right="-4pt""#}else{""};
                    let align=match p.props.align.unwrap_or_default(){wordcraft_doc::props::Align::Center=>"center",wordcraft_doc::props::Align::Right=>"end",wordcraft_doc::props::Align::Justify|wordcraft_doc::props::Align::Distribute=>"justify",_=>"start"};
                    let before=p.props.space_before.unwrap_or(0.);let after=p.props.space_after.unwrap_or(0.);let size=p.mark.size.unwrap_or(12.);
                    let spacing=match p.props.line_spacing{Some(wordcraft_doc::props::LineSpacing::Multiple(v))=>format!("{}%",v*100.),_=>"normal".into()};
                    let font=quick_xml::escape::escape(p.mark.font.as_deref().unwrap_or("Arial"));
                    styles.push_str(&format!(r#"<style:style style:name="EcrMath{n}R{r}C{c}P" style:family="paragraph" style:parent-style-name="Standard"><style:paragraph-properties fo:text-align="{align}" fo:margin-top="{before}pt" fo:margin-bottom="{after}pt" fo:line-height="{spacing}"{overhang}>{tabs}</style:paragraph-properties><style:text-properties fo:font-size="{size}pt" fo:font-family="{font}"/></style:style>"#));
                }
            }
        }
    }
    let mut input = ZipArchive::new(Cursor::new(raw)).map_err(|e| e.to_string())?;
    let mut output = ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let mut file = input.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().to_string();
        let mut data = Vec::new();
        file.read_to_end(&mut data).map_err(|e| e.to_string())?;
        if name == "content.xml" {
            let xml = String::from_utf8(data).map_err(|e| e.to_string())?.replace(
                "</office:automatic-styles>",
                &format!("{styles}</office:automatic-styles>"),
            );
            let mut reader = Reader::from_str(&xml);
            let mut writer = Writer::new(Vec::new());
            let mut count = 0;
            let mut stack = Vec::<(usize, usize, usize)>::new();
            loop {
                let event = reader.read_event().map_err(|e| e.to_string())?;
                let next = match event {
                    Event::Start(e) if e.name().as_ref() == b"table:table" => {
                        count += 1;
                        stack.push((count, usize::MAX, 0));
                        let m = maths.iter().any(|(i, _)| i + 1 == count);
                        Event::Start(if m {
                            replace_attr(&e, b"table:style-name", &format!("EcrMath{count}"))?
                        } else {
                            e.into_owned()
                        })
                    }
                    Event::Start(e) if e.name().as_ref() == b"table:table-row" => {
                        let Some((n, r, c)) = stack.last_mut() else {
                            return Err("ODT : ligne hors tableau".into());
                        };
                        *r = r.wrapping_add(1);
                        *c = 0;
                        let m = maths.iter().any(|(i, _)| i + 1 == *n);
                        Event::Start(if m {
                            replace_attr(&e, b"table:style-name", &format!("EcrMath{n}R{r}"))?
                        } else {
                            e.into_owned()
                        })
                    }
                    Event::Start(e) if e.name().as_ref() == b"table:table-cell" => {
                        let Some((n, r, c)) = stack.last_mut() else {
                            return Err("ODT : cellule hors tableau".into());
                        };
                        let m = maths.iter().any(|(i, _)| i + 1 == *n);
                        let event = Event::Start(if m {
                            replace_attr(&e, b"table:style-name", &format!("EcrMath{n}R{r}C{c}"))?
                        } else {
                            e.into_owned()
                        });
                        *c += 1;
                        event
                    }
                    Event::Start(e)if e.name().as_ref()==b"text:p"=>{
                        if let Some((n,r,c))=stack.last(){let has_tabs=maths.iter().find(|(i,_)|i+1==*n).and_then(|(_,t)|t.rows.get(*r)).and_then(|row|row.cells.get(c.saturating_sub(1))).filter(|cell|cell.blocks.len()==1).and_then(|cell|cell.blocks.first()).and_then(|b|b.as_para()).is_some_and(|p|p.objects.is_empty());
                            Event::Start(if has_tabs{replace_attr(&e,b"text:style-name",&format!("EcrMath{n}R{r}C{}P",c.saturating_sub(1)))?}else{e.into_owned()})
                        }else{Event::Start(e.into_owned())}
                    }
                    Event::End(e) if e.name().as_ref() == b"table:table" => {
                        stack.pop();
                        Event::End(e.into_owned())
                    }
                    Event::Eof => break,
                    e => e.into_owned(),
                };
                writer.write_event(next).map_err(|e| e.to_string())?;
            }
            data = writer.into_inner();
        }
        output
            .start_file(
                &name,
                SimpleFileOptions::default().compression_method(if name == "mimetype" {
                    CompressionMethod::Stored
                } else {
                    CompressionMethod::Deflated
                }),
            )
            .map_err(|e| e.to_string())?;
        output.write_all(&data).map_err(|e| e.to_string())?;
    }
    Ok(output.finish().map_err(|e| e.to_string())?.into_inner())
}

// Preserve page-positioned geometry in the standard ODF picture fallback too.
fn polish_geometry(raw: &[u8], doc: &Document) -> Result<Vec<u8>, String> {
    use wordcraft_doc::{InlineObject, para::{Anchor, Wrap}};
    let mut figures = Vec::new();
    doc.objects_in_reading_order(&mut |o| {
        if crate::geometry::model(o).is_some() || matches!(o,InlineObject::Graphic{alt,..}if alt.starts_with("Écrinator.Scratch.v1:")) {
            if let InlineObject::Graphic { float, .. } = o { figures.push(float.clone()); }
        } else if let InlineObject::Image{alt,float,..}=o {
            if alt.starts_with("Écrinator.Scratch.v1:"){figures.push(float.clone());}
        }
    });
    if figures.iter().all(|f| f.wrap == Wrap::Inline) { return Ok(raw.to_vec()); }
    let mut input = ZipArchive::new(Cursor::new(raw)).map_err(|e| e.to_string())?;
    let mut output = ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let mut file = input.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().to_string();
        let mut data = Vec::new(); file.read_to_end(&mut data).map_err(|e| e.to_string())?;
        if name == "content.xml" {
            let xml = String::from_utf8(data).map_err(|e| e.to_string())?;
            let mut result = String::new(); let mut rest = xml.as_str(); let mut n = 0; let mut styles = String::new();
            while let Some(start) = rest.find("<draw:frame ") {
                result.push_str(&rest[..start]); rest = &rest[start..];
                let end = rest.find("</draw:frame>").ok_or("Cadre ODT incomplet")? + "</draw:frame>".len();
                let mut frame = rest[..end].to_string(); rest = &rest[end..];
                if frame.contains("Dessin de géométrie composé et modifiable") || frame.contains("Figure de géométrie modifiable") || frame.contains("Écrinator.Scratch.v1:") {
                    let f = figures.get(n).ok_or("Correspondance des figures ODT invalide")?;
                    if f.wrap != Wrap::Inline && f.h_rel == Anchor::Page && f.v_rel == Anchor::Page {
                        styles.push_str(&format!(r#"<style:style style:name="EcrGeometry{n}" style:family="graphic"><style:graphic-properties style:wrap="parallel" style:horizontal-pos="from-left" style:horizontal-rel="page" style:vertical-pos="from-top" style:vertical-rel="page" fo:margin-left="8pt" fo:margin-right="8pt" fo:margin-top="4pt" fo:margin-bottom="4pt"/></style:style>"#));
                        frame = frame.replacen("<draw:frame ", &format!(r#"<draw:frame draw:style-name="EcrGeometry{n}" svg:x="{}pt" svg:y="{}pt" "#, f.x, f.y), 1).replace(r#"text:anchor-type="as-char""#, r#"text:anchor-type="paragraph""#);
                    }
                    n += 1;
                }
                result.push_str(&frame);
            }
            result.push_str(rest);
            data = result.replace("</office:automatic-styles>", &format!("{styles}</office:automatic-styles>")).into_bytes();
        }
        output.start_file(name.as_str(), SimpleFileOptions::default().compression_method(if name == "mimetype" { CompressionMethod::Stored } else { CompressionMethod::Deflated })).map_err(|e|e.to_string())?;
        output.write_all(&data).map_err(|e|e.to_string())?;
    }
    Ok(output.finish().map_err(|e|e.to_string())?.into_inner())
}
