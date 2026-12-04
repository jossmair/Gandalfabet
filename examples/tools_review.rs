use gandalfabet::{
    college_tools, core, exporters,
    geometry::{self, Geometry, Kind},
    odt_project, storage,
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
        &wordcraft_engine::render::render_page(&s.doc, &page, 1.3, &Default::default()).to_png(),
    )?;
    Ok(())
}
fn main() -> Result<(), String> {
    gandalfabet::verification::init_fonts();
    let out = std::path::PathBuf::from(std::env::args().nth(1).ok_or("Dossier manquant")?);
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let mut s = Session::new(core::new_document(&Default::default())?);
    s.sel = Selection::caret(core::writing_position(&s.doc));
    college_tools::insert(&mut s, "recit")?;
    save(&mut s, &out, "fiche-recit")?;
    let mut s = Session::new(core::new_document(&core::School {
        subject: "Mathématiques".into(),
        title: "Construire et composer une figure".into(),
        ..Default::default()
    })?);
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s.run(
        "text.insert",
        &json!({"text":"Un dessin composé, à l’échelle : 2 petits carreaux = 1 cm.\n"}),
    )
    .map_err(|e| e.to_string())?;
    let mut g = Geometry::preset(Kind::Triangle);
    g.points = vec![[130., 156.], [390., 156.], [260., 26.]];
    g.right_angles[2] = true;
    g.ticks = vec![0, 1, 1];
    g.show_grid = true;
    g.lengths = true;
    g.add_figure(Kind::Circle)?;
    g.extra[0].points = vec![[260., 156.], [390., 156.]];
    g.extra[0].names = vec!["O".into(), "B".into()];
    geometry::apply(&mut s, &g)?;
    save(&mut s, &out, "geometrie-composee")?;
    geometry::move_on_page(&mut s, 160., 260., 0)?;
    save(&mut s, &out, "geometrie-deplacee")?;
    Ok(())
}
