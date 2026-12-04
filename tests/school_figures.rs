use gandalfabet::{
    core, exporters, odt_project, paper,
    school_figures::{self, Kind, Model},
    verification, visual_objects,
};
use wordcraft_engine::{Selection, Session};
fn session() -> Session {
    verification::init_fonts();
    let mut s = Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s
}
#[test]
fn school_figures_are_editable_vectors_and_roundtrip_after_moving() {
    for kind in Kind::ALL {
        let mut s = session();
        s.run(
            "text.insert",
            &serde_json::json!({"text":"Cours à conserver."}),
        )
        .unwrap();
        let m = Model::new(kind);
        let g = m.graphic().unwrap();
        assert!(!g.items.is_empty());
        school_figures::apply(&mut s, &m).unwrap();
        visual_objects::move_on_page(&mut s, 80., 220., 0).unwrap();
        visual_objects::resize(&mut s, 10.).unwrap();
        let (_, mut model) = school_figures::selected(&s).unwrap();
        assert!((model.width_cm - 10.).abs() < 0.01);
        model.labels[0] = "Test".into();
        school_figures::apply(&mut s, &model).unwrap();
        let bytes = odt_project::encode(&s.doc).unwrap();
        let reopened = odt_project::open("cours.odt", &bytes).unwrap();
        let mut found = None;
        reopened.objects_in_reading_order(&mut |o| {
            if let Some(m) = school_figures::model(o) {
                found = Some(m);
            }
        });
        assert_eq!(found.unwrap().labels[0], "Test");
        assert!(
            exporters::bytes("cours.pdf", &s.doc)
                .unwrap()
                .starts_with(b"%PDF-")
        );
        s.undo();
        assert_eq!(
            school_figures::selected(&s).unwrap().1.labels[0],
            m.labels[0]
        );
    }
}
#[test]
fn invalid_figures_are_rejected_without_document_edits() {
    let mut s = session();
    let before = s.doc.clone();
    for kind in Kind::ALL {
        let mut m = Model::new(kind);
        m.labels.clear();
        assert!(school_figures::apply(&mut s, &m).is_err());
        assert!(s.doc == before);
    }
    let mut m = Model::new(Kind::FractionDisk);
    m.filled = 21;
    assert!(m.graphic().is_err());
    let mut m = Model::new(Kind::Transform);
    m.variant = 2;
    m.start = 1000.;
    assert!(m.graphic().is_err());
    assert!(m.preview().is_ok());
}
#[test]
fn paper_is_printable_removable_and_preserves_text() {
    use std::io::Read;
    let mut s = session();
    s.run(
        "text.insert",
        &serde_json::json!({"text":"Une page avec du texte."}),
    )
    .unwrap();
    for kind in 1..=3 {
        let before = s.doc.clone();
        paper::apply(&mut s, kind).unwrap();
        assert_eq!(paper::current(&s.doc), kind);
        let bytes = odt_project::encode(&s.doc).unwrap();
        assert_eq!(
            paper::current(&odt_project::open("cours.odt", &bytes).unwrap()),
            kind
        );
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        assert!(zip.by_name("Pictures/ecr-paper.png").is_ok());
        let mut xml = String::new();
        zip.by_name("styles.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert!(xml.contains("Pictures/ecr-paper.png"));
        let mut reader = quick_xml::Reader::from_str(&xml);
        loop {
            match reader.read_event().unwrap() {
                quick_xml::events::Event::Eof => break,
                _ => {}
            }
        }
        assert!(
            exporters::bytes("papier.pdf", &s.doc)
                .unwrap()
                .starts_with(b"%PDF-")
        );
        s.undo();
        assert!(s.doc == before);
    }
    paper::apply(&mut s, 1).unwrap();
    gandalfabet::page_setup::set_orientation(&mut s, true).unwrap();
    let p = s.doc.settings.page_picture.as_ref().unwrap();
    let img = image::load_from_memory(s.doc.media.get(&p.media).unwrap()).unwrap();
    assert!(img.width() > img.height());
    paper::apply(&mut s, 0).unwrap();
    assert!(s.doc.settings.page_picture.is_none());
}
#[test]
fn languages_have_specific_pronouns_and_real_irregular_forms() {
    for (subject, pronoun) in [("Anglais", "I"), ("Espagnol", "yo"), ("Allemand", "ich")] {
        let mut s = session();
        let mut school = core::School::read(&s.doc);
        school.subject = subject.into();
        core::update_header(&mut s, &school).unwrap();
        gandalfabet::college_tools::insert(&mut s, "conjugaison-langues").unwrap();
        assert!(
            s.doc
                .plain_text(wordcraft_doc::StoryRef::Body)
                .contains(pronoun)
        );
    }
    let mut s = session();
    gandalfabet::college_tools::insert(&mut s, "verbes-anglais").unwrap();
    let text = s.doc.plain_text(wordcraft_doc::StoryRef::Body);
    for form in ["was / were", "written", "bought", "être"] {
        assert!(text.contains(form));
    }
}

#[test]
fn circuit_branches_and_rigid_transformations_are_explicit() {
    use wordcraft_doc::graphic::GraphicItem;
    let mut m = Model::new(Kind::Circuit);
    m.variant = 1;
    m.components = vec![0, 1, 2];
    let g = m.graphic().unwrap();
    assert!(
        g.items
            .iter()
            .filter(|i| matches!(i, GraphicItem::Shape { .. }))
            .count()
            >= 3
    );
    m.components.push(0);
    assert!(m.graphic().is_err());
    let mut t = Model::new(Kind::Transform);
    t.variant = 3;
    t.angle = 90.;
    let g = t.graphic().unwrap();
    assert!(!g.items.is_empty());
    t.variant = 2;
    t.start = 50.;
    t.step = -20.;
    assert!(t.graphic().is_ok());
}
