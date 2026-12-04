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
    let sample = "Un équilibre, des équilibres, une violence, des violences. Le président, un excellent résultat. Ils président et ils excellent.\n\nLa députée Agnès Firmin Le Bodo (Horizons) a démissionné vendredi de son poste de co-rapporteure de la commission d’enquête sur les violences du 17 octobre, dénonçant une répartition des postes qui ne respecte pas les équilibres de l’Assemblée nationale, selon un communiqué. La députée et ancienne ministre s’était déjà mise en retrait la semaine dernière, inquiète de la crédibilité des travaux.\n\nLe Rassemblement national avait annoncé qu’il boycottait cette commission, faute d’avoir obtenu l’un des postes de rapporteurs qui, selon lui, aurait dû lui revenir, au nom d’un équilibre politique et de son poids de premier groupe à l’Assemblée nationale. Plusieurs initiatives, notamment de la présidente de l’Assemblée nationale, Yaël Braun-Pivet, ont échoué cette semaine à sortir de l’impasse. La gauche s’est notamment opposée à la création d’un quatrième poste de rapporteur réservé au RN.";
    let mut base = Session::new(core::new_document(&Default::default())?);
    base.sel = Selection::caret(core::writing_position(&base.doc));
    base.run("text.insert", &serde_json::json!({"text":sample}))
        .map_err(|e| e.to_string())?;
    for (name, colour, oral, all) in [
        ("muettes-orales", Colour::None, true, false),
        ("muettes-ecrites", Colour::None, false, false),
        ("sons-palette-simple", Colour::Sounds, true, false),
        ("sons-palette-detaillee", Colour::Sounds, true, true),
        ("mots", Colour::Words, true, false),
        ("syllabes", Colour::Syllables, true, false),
    ] {
        let mut session = Session::new(base.doc.clone());
        session.sel = base.sel.clone();
        let prepared = dys::prepare(
            &session.doc,
            &session.sel,
            &Settings {
                typography: false,
                colour,
                oral,
                silent: colour != Colour::Words,
                sounds_detailed: all,
                ..Default::default()
            },
            false,
        )?;
        dys::commit(&mut session, prepared, false);
        assert!(
            session
                .doc
                .plain_text(wordcraft_doc::StoryRef::Body)
                .contains(sample)
        );
        storage::save(&out.join(format!("{name}.ecr")), &session.doc)?;
        storage::atomic_write(
            &out.join(format!("{name}.odt")),
            &odt_project::encode(&session.doc)?,
        )?;
        storage::atomic_write(
            &out.join(format!("{name}.pdf")),
            &exporters::bytes("lecture.pdf", &session.doc)?,
        )?;
        session.view.proofing = false;
        let page = session.layout().pages[0].clone();
        storage::atomic_write(
            &out.join(format!("{name}.png")),
            &wordcraft_engine::render::render_page(&session.doc, &page, 1.3, &Default::default())
                .to_png(),
        )?;
    }
    Ok(())
}
