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
    let sample = "En début de semaine, Proton a prévenu par email qu’il allait ré-interviewer ses salariés sur leur usage de l’IA. « Ces ré-entretiens auront des conséquences », précisait le message, et les employés interrogés par 404 Media y voient une menace de licenciement. Un ingénieur expérimenté a proposé d’accompagner plutôt ceux qui sont à la traîne. Andy Yen lui a répondu que la direction savait déjà « plus ou moins qui est en retard. »";
    let original = core::new_document(&Default::default())?;
    let mut s = Session::new(original);
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s.run("text.insert", &serde_json::json!({"text":sample}))
        .map_err(|e| e.to_string())?;
    for (name, typography, colour) in [
        ("syllabes-seules", false, Colour::Syllables),
        ("aeration-active", true, Colour::Syllables),
        ("aeration-retiree", false, Colour::Syllables),
        ("sons-seuls", false, Colour::Sounds),
        ("tout-retire", false, Colour::None),
    ] {
        let c = Settings {
            typography,
            colour,
            ..Default::default()
        };
        let p = dys::prepare(&s.doc, &s.sel, &c, false)?;
        dys::commit(&mut s, p, false);
        assert!(
            s.doc
                .plain_text(wordcraft_doc::StoryRef::Body)
                .contains(sample)
        );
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
        let png =
            wordcraft_engine::render::render_page(&s.doc, &page, 1.3, &Default::default()).to_png();
        storage::atomic_write(&out.join(format!("{name}.png")), &png)?;
    }
    Ok(())
}
