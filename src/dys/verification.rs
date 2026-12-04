//! Acceptance of the shipped executable and its neighbouring offline text engine.
use super::*;
use std::path::Path;
pub fn run(out: &Path) -> Result<(), String> {
    crate::verification::init_fonts();
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let sample = "À l’école, le chocolat et les familles. Elles couvent leurs œufs. Des ré-entretiens. 123,45.";
    let analysis = language::analyse(&[sample.into()], true, false)?.remove(0);
    if analysis.spans.is_empty() {
        return Err("Aucune syllabe reconnue".into());
    }
    let mut s = Session::new(crate::core::new_document(&Default::default())?);
    s.sel = Selection::caret(crate::core::writing_position(&s.doc));
    s.run("text.insert", &serde_json::json!({"text":sample}))
        .map_err(|e| e.to_string())?;
    let original = s.doc.clone();
    let c = Settings {
        colour: Colour::Syllables,
        silent: true,
        landmarks: true,
        ..Default::default()
    };
    let prepared = prepare(&s.doc, &s.sel, &c, false)?;
    commit(&mut s, prepared, false);
    if s.doc.plain_text(StoryRef::Body) != original.plain_text(StoryRef::Body)
        || s.doc.body[0] != original.body[0]
    {
        return Err("Le texte ou le bandeau a changé".into());
    }
    crate::storage::save(&out.join("lecture.ecr"), &s.doc)?;
    let odt = crate::odt_project::encode(&s.doc)?;
    let reopened = crate::odt_project::open("lecture.odt", &odt)?;
    if reopened.plain_text(StoryRef::Body) != s.doc.plain_text(StoryRef::Body) || !active(&reopened)
    {
        return Err("Réouverture DYS incomplète".into());
    }
    crate::storage::atomic_write(&out.join("lecture.odt"), &odt)?;
    crate::storage::atomic_write(
        &out.join("lecture.pdf"),
        &crate::exporters::bytes("lecture.pdf", &s.doc)?,
    )?;
    let mut no_spacing = c.clone();
    no_spacing.typography = false;
    let prepared = prepare(&s.doc, &s.sel, &no_spacing, false)?;
    commit(&mut s, prepared, false);
    if settings(&s.doc).is_none_or(|s| s.typography) {
        return Err("L’aération n’a pas été retirée".into());
    }
    for (path, p) in paragraphs(&s.doc) {
        let old = original
            .para(StoryRef::Body, &path)
            .ok_or("Paragraphe absent")?;
        if p.props.line_spacing != old.props.line_spacing
            || p.props.space_after != old.props.space_after
        {
            return Err("L’espacement original n’a pas été restauré".into());
        }
    }
    crate::storage::save(&out.join("lecture-sans-aeration.ecr"), &s.doc)?;
    crate::storage::atomic_write(
        &out.join("lecture-sans-aeration.odt"),
        &crate::odt_project::encode(&s.doc)?,
    )?;
    crate::storage::atomic_write(
        &out.join("lecture-sans-aeration.pdf"),
        &crate::exporters::bytes("lecture.pdf", &s.doc)?,
    )?;
    clear(&mut s)?;
    if s.doc != original {
        return Err("La gomme DYS ne restaure pas le document".into());
    }
    let report = serde_json::json!({"engine":analysis.engine,"helper":language::executable(),"recognized_spans":analysis.spans.len(),"unknown_words":analysis.unknown,"text_and_banner_preserved":true,"native_odt_reopened":true,"pdf_exported":true,"removal_restores_original":true,"typography_independent":true});
    crate::storage::atomic_write(
        &out.join("verification.json"),
        &serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?,
    )
}
