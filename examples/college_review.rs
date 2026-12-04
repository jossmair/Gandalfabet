//! Real export fixtures for visual and Writer interoperability checks.
use gandalfabet::{charts, core, dys, exporters, odt_project, timeline, verification};
use wordcraft_engine::{Selection, Session};
fn save(name: &str, s: &mut Session) -> Result<(), String> {
    let dir = std::path::Path::new("test-output/college-v0230");
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for (ext, data) in [
        ("pdf", exporters::bytes("cours.pdf", &s.doc)?),
        ("odt", odt_project::encode(&s.doc)?),
    ] {
        std::fs::write(dir.join(format!("{name}.{ext}")), data).map_err(|e| e.to_string())?;
    }
    let layout = s.layout();
    for (i, page) in layout.pages.iter().enumerate() {
        let image =
            wordcraft_engine::render::render_page(s.display_doc(), page, 1.5, &Default::default());
        std::fs::write(dir.join(format!("{name}-{}.png", i + 1)), image.to_png())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
fn session() -> Result<Session, String> {
    let mut s = Session::new(core::new_document(&core::School {
        subject: "Mathématiques".into(),
        chapter: 6,
        title: "Mesures et graphiques".into(),
        ..Default::default()
    })?);
    s.sel = Selection::caret(core::writing_position(&s.doc));
    Ok(s)
}
fn main() -> Result<(), String> {
    verification::init_fonts();
    let mut worksheet=session()?;
    gandalfabet::college_tools::insert(&mut worksheet,"recit")?;
    if gandalfabet::content_metrics::words(&worksheet.doc)!=0{return Err("Les consignes sont comptées comme réponses".into());}
    save("worksheet",&mut worksheet)?;
    let mut definition=session()?;
    gandalfabet::blocks::insert(&mut definition,"Définition")?;
    save("definition",&mut definition)?;
    for kind in 0..4 {
        let mut s = session()?;
        let model = charts::Model {
            labels: if kind == 2 { "0;1;3" } else { "A;B;C" }.into(),
            values: "2;4;6".into(),
            line: kind == 1,
            options: charts::Options {
                kind,
                title: "Mesures de la classe".into(),
                x_unit: if kind == 3 {
                    String::new()
                } else {
                    "Temps (s)".into()
                },
                y_unit: "Masse (g)".into(),
                connect: true,
                ..Default::default()
            },
        };
        charts::apply(&mut s, &model)?;
        save(&format!("chart-{kind}"), &mut s)?;
    }
    let mut s = session()?;
    let t = timeline::Timeline {
        proportional: true,
        events: vec![
            timeline::Event {
                date: "476".into(),
                label: "Fin de l’Empire romain d’Occident".into(),
            },
            timeline::Event {
                date: "800".into(),
                label: "Couronnement de Charlemagne".into(),
            },
            timeline::Event {
                date: "1492".into(),
                label: "Voyage de Christophe Colomb".into(),
            },
        ],
        ..Default::default()
    };
    timeline::apply(&mut s, &t)?;
    save("timeline-scale", &mut s)?;
    let settings = dys::Settings {
        typography: true,
        size: 18.,
        colour: dys::Colour::Syllables,
        ..Default::default()
    };
    let prepared = dys::prepare(&s.doc, &s.sel, &settings, false)?;
    dys::commit_display(&mut s, prepared, false)?;
    save("dys-without", &mut s)?;
    std::fs::write(
        "test-output/college-v0230/dys-with.pdf",
        exporters::bytes_with_aids("cours.pdf", &s.doc)?,
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
