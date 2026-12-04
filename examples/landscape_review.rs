use gandalfabet::{
    core::{self, School},
    exporters, odt_project, page_setup, storage,
};
use serde_json::json;
use wordcraft_engine::{Selection, Session};
fn save(s: &mut Session, out: &std::path::Path, name: &str) -> Result<(), String> {
    storage::save(&out.join(format!("{name}.ecr")), &s.doc)?;
    storage::atomic_write(
        &out.join(format!("{name}.odt")),
        &odt_project::encode(&s.doc)?,
    )?;
    storage::atomic_write(
        &out.join(format!("{name}.pdf")),
        &exporters::bytes("cours.pdf", &s.doc)?,
    )?;
    s.view.proofing = false;
    let page = s.layout().pages[0].clone();
    storage::atomic_write(
        &out.join(format!("{name}.png")),
        &wordcraft_engine::render::render_page(&s.doc, &page, 1.2, &Default::default()).to_png(),
    )?;
    Ok(())
}
fn main() -> Result<(), String> {
    gandalfabet::verification::init_fonts();
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("Dossier manquant")?);
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for subject in core::SUBJECTS.iter().filter(|s| **s != core::BLANK) {
        let school = School {
            subject: (*subject).into(),
            chapter: 3,
            title: "Un chapitre bien lisible".into(),
            ..Default::default()
        };
        let mut s = Session::new(core::new_document(&school)?);
        s.sel = Selection::caret(core::writing_position(&s.doc));
        s.run(
            "text.insert",
            &json!({"text":"Une fraction commence ici, au début de la ligne suivante :\n"}),
        )
        .map_err(|e| e.to_string())?;
        core::insert_equation(&mut s, "(3)/(4)")?;
        s.run(
            "text.insert",
            &json!({"text":" + 1 = …\nPuis la même fraction dans une phrase : "}),
        )
        .map_err(|e| e.to_string())?;
        core::insert_equation(&mut s, "(1)/(2)")?;
        s.run(
            "text.insert",
            &json!({"text":" et la suite reste à côté.\nUne racine : "}),
        )
        .map_err(|e| e.to_string())?;
        core::insert_equation(&mut s, "√(9)")?;
        s.run("text.insert", &json!({"text":" ; une puissance : "}))
            .map_err(|e| e.to_string())?;
        core::insert_equation(&mut s, "(2)^(3)")?;
        if *subject == "Mathématiques" {
            save(&mut s, &out, "mathematics-portrait")?;
        }
        page_setup::set_orientation(&mut s, true)?;
        save(&mut s, &out, gandalfabet::subjects::for_subject(subject).slug)?;
    }
    Ok(())
}
