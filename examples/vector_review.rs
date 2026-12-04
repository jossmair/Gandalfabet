use gandalfabet::{core, exporters, odt_project, scratch, storage, verification};
use wordcraft_engine::{Selection, Session};
fn main() -> Result<(), String> {
    verification::init_fonts();
    let out = std::path::Path::new("test-output/vector-v0230");
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let script = scratch::Script {
        width_cm: 8.,
        ..Default::default()
    };
    let (svg, _, _) = script.svg()?;
    std::fs::write(out.join("source.svg"), svg).map_err(|e| e.to_string())?;
    std::fs::write(out.join("source.png"), script.png()?.0).map_err(|e| e.to_string())?;
    let mut s = Session::new(core::new_document(&core::School {
        subject: core::BLANK.into(),
        show_banner: false,
        ..Default::default()
    })?);
    s.sel = Selection::caret(core::writing_position(&s.doc));
    scratch::apply(&mut s, &script)?;
    for (ext, data) in [
        ("pdf", exporters::bytes("cours.pdf", &s.doc)?),
        ("odt", odt_project::encode(&s.doc)?),
        ("ecr", storage::encode(&s.doc)?),
    ] {
        std::fs::write(out.join(format!("blocs.{ext}")), data).map_err(|e| e.to_string())?;
    }
    let layout = s.layout();
    let page = layout.pages.first().ok_or("Page")?;
    let image =
        wordcraft_engine::render::render_page(s.display_doc(), page, 2., &Default::default());
    std::fs::write(out.join("native.png"), image.to_png()).map_err(|e| e.to_string())?;
    Ok(())
}
