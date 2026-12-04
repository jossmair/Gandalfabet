use gandalfabet::{
    core, exporters, odt_project, paper,
    school_figures::{self, Kind, Model},
    verification,
};
use wordcraft_engine::{Selection, Session};
fn main() -> Result<(), String> {
    verification::init_fonts();
    let out = std::path::Path::new("test-output/workspace-v0370");
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let only = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<usize>().ok());
    for i in 0..13 {
        if only.is_some_and(|n| n != i) {
            continue;
        }
        let name = format!("reference-{i:02}");
        let school = core::School {
            subject: if i == 4 {
                "Physique-chimie"
            } else if i == 12 {
                "Anglais"
            } else {
                "Mathématiques"
            }
            .into(),
            ..Default::default()
        };
        let mut s = Session::new(core::new_document(&school)?);
        s.sel = Selection::caret(core::writing_position(&s.doc));
        if i < 9 {
            school_figures::apply(&mut s, &Model::new(Kind::ALL[i]))?;
        } else if i < 12 {
            paper::apply(&mut s, i - 8)?;
            s.run("text.insert",&serde_json::json!({"text":"Mon cours sur un fond de page. Le texte reste modifiable."})).map_err(|e|e.to_string())?;
        } else {
            gandalfabet::college_tools::insert(&mut s, "verbes-anglais")?;
        }
        for ext in ["odt", "pdf"] {
            let bytes = if ext == "odt" {
                odt_project::encode(&s.doc)?
            } else {
                exporters::bytes("cours.pdf", &s.doc)?
            };
            std::fs::write(out.join(format!("{name}.{ext}")), bytes).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
