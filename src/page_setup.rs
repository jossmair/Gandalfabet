//! Orientation changes preserve the document's typography and zoom preference.
use wordcraft_engine::Session;

pub fn landscape(s: &Session) -> bool {
    let block = s.sel.focus.path.0.first().copied().unwrap_or(0) as usize;
    let sections = s.doc.sections();
    let index = s.doc.section_index_of(block);
    sections
        .get(index)
        .is_some_and(|(_, p)| p.page_w > p.page_h)
}

pub fn set_orientation(s: &mut Session, wide: bool) -> Result<(), String> {
    if landscape(s) == wide {
        return Ok(());
    }
    if crate::paper::current(&s.doc)>0&&s.doc.sections().len()>1{return Err("Retire le fond réglé en millimètres avant de changer l’orientation d’un document à plusieurs sections.".into());}
    if !wide {
        let sections = s.doc.sections();
        let index = s
            .doc
            .section_index_of(s.sel.focus.path.0.first().copied().unwrap_or(0) as usize);
        if let Some((_, page)) = sections.get(index) {
            let available = page.page_w.min(page.page_h) - page.margin_left - page.margin_right;
            let mut drawing_too_wide=false;
            s.doc.objects_in_reading_order(&mut|o|{if crate::geometry::model(o).is_some(){if let wordcraft_doc::InlineObject::Graphic{w,..}=o{drawing_too_wide|=*w>available+1.;}}});
            if drawing_too_wide{return Err("Un dessin est trop large pour le portrait. Réduis sa largeur dans l’atelier pour conserver son échelle.".into());}
            if s.doc.body.iter().filter_map(|b| b.as_table()).any(|t| {
                t.props.caption.as_deref() != Some(crate::core::HEADER)
                    && t.props.width.is_some_and(|w| w > available + 1.)
            }) {
                return Err("Un tableau est trop large pour le portrait. Réduis sa largeur dans ses réglages ; la taille du texte sera conservée.".into());
            }
        }
    }
    s.run(
        "layout.orientation",
        &serde_json::json!({"value": if wide { "landscape" } else { "portrait" }}),
    )
    .map_err(|e| e.to_string())?;
    // Adapt only the banner's geometry: no reduction of font sizes, cell
    // values or the writing zoom. The engine command owns the undo checkpoint.
    crate::core::reflow_banner(&mut s.doc)?;
    crate::paper::refresh(&mut s.doc)?;
    s.touch();
    s.relayout();
    Ok(())
}
