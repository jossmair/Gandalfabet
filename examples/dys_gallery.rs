//! Real DYS native/ODF/PDF fixtures, for visual acceptance.
use gandalfabet::{
    core,
    dys::{self, Colour, Settings},
    exporters, odt_project, storage,
};
use wordcraft_engine::{Selection, Session};
fn main() -> Result<(), String> {
    gandalfabet::verification::init_fonts();
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("Dossier manquant")?);
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for (name, colour, bands) in [
        ("syllabes", Colour::Syllables, 0),
        ("lignes", Colour::Lines3, 1),
        ("sons", Colour::Sounds, 0),
    ] {
        let school = core::School {
            subject: "Français".into(),
            ..Default::default()
        };
        let mut s = Session::new(core::new_document(&school)?);
        s.sel = Selection::caret(core::writing_position(&s.doc));
        s.run("text.insert",&serde_json::json!({"text":"À l’école, nous observons la nature. Le chocolat, les oiseaux et les familles nous donnent des mots à lire. Les élèves prennent leur cahier et écrivent : 123,45.\nUne abeille rejoint les fleurs du jardin. Elle transporte le pollen et participe à la reproduction des plantes.\nLe couvent se trouve près du village. Elles couvent leurs œufs. Les petits grandissent doucement."})).map_err(|e|e.to_string())?;
        let settings = Settings {
            colour,
            bands,
            silent: colour == Colour::Syllables,
            digits: true,
            landmarks: true,
            ..Default::default()
        };
        let p = dys::prepare(&s.doc, &s.sel, &settings, false)?;
        dys::commit(&mut s, p, false);
        storage::save(&out.join(format!("{name}.ecr")), &s.doc)?;
        storage::atomic_write(
            &out.join(format!("{name}.odt")),
            &odt_project::encode(&s.doc)?,
        )?;
        storage::atomic_write(
            &out.join(format!("{name}.pdf")),
            &exporters::bytes("dys.pdf", &s.doc)?,
        )?;
        let page = s.layout().pages[0].clone();
        let png =
            wordcraft_engine::render::render_page(&s.doc, &page, 1.3, &Default::default()).to_png();
        storage::atomic_write(&out.join(format!("{name}.png")), &png)?;
    }
    Ok(())
}
