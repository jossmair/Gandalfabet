//! Generate real editable fixtures for visual and export checks.
use gandalfabet::{
    college_tools,
    core::{self, School},
    exporters,
    geometry::{self, Geometry},
    odt_project, storage,
};
use serde_json::json;
use std::path::PathBuf;
use wordcraft_engine::{Selection, Session};
fn main() -> Result<(), String> {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("Dossier de sortie manquant")?,
    );
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    for (kind, label) in geometry::KINDS {
        let mut school = School::default();
        school.subject = core::BLANK.into();
        school.show_banner = false;
        let mut s = Session::new(core::new_document(&school)?);
        s.sel = Selection::caret(core::writing_position(&s.doc));
        s.run("text.insert", &json!({"text":format!("{label}\n")}))
            .map_err(|e| e.to_string())?;
        let mut g = Geometry::preset(*kind);
        g.bisectors[0] = true;
        g.midpoints[0] = true;
        if g.points.len() == 4 {
            g.diagonals = true;
        }
        geometry::apply(&mut s, &g)?;
        let name = format!("geometry-{kind:?}");
        storage::save(&out.join(format!("{name}.ecr")), &s.doc)?;
        storage::atomic_write(
            &out.join(format!("{name}.odt")),
            &odt_project::encode(&s.doc)?,
        )?;
        storage::atomic_write(
            &out.join(format!("{name}.pdf")),
            &exporters::bytes("fixture.pdf", &s.doc)?,
        )?;
        let page = s.layout().pages[0].clone();
        let png =
            wordcraft_engine::render::render_page(&s.doc, &page, 1.4, &Default::default()).to_png();
        storage::atomic_write(&out.join(format!("{name}.png")), &png)?;
    }
    for id in ["demarche", "probleme", "recit"] {
        let mut s = Session::new(core::new_document(&Default::default())?);
        s.sel = Selection::caret(core::writing_position(&s.doc));
        college_tools::insert(&mut s, id)?;
        storage::save(&out.join(format!("worksheet-{id}.ecr")), &s.doc)?;
        storage::atomic_write(
            &out.join(format!("worksheet-{id}.odt")),
            &odt_project::encode(&s.doc)?,
        )?;
        storage::atomic_write(
            &out.join(format!("worksheet-{id}.pdf")),
            &exporters::bytes("fixture.pdf", &s.doc)?,
        )?;
        let page = s.layout().pages[0].clone();
        let png =
            wordcraft_engine::render::render_page(&s.doc, &page, 1.4, &Default::default()).to_png();
        storage::atomic_write(&out.join(format!("worksheet-{id}.png")), &png)?;
    }
    println!("11 modèles géométriques et 3 fiches : documents natifs, ODT, PDF et rendus réels.");
    Ok(())
}
