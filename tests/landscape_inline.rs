use gandalfabet::{
    core::{self, School},
    odt_project, page_setup, storage, verification,
};
use serde_json::json;
use wordcraft_doc::{InlineObject, Pos, StoryRef};
use wordcraft_engine::{Selection, Session};
fn session() -> Session {
    verification::init_fonts();
    let mut s = Session::new(
        core::new_document(&School {
            subject: "Mathématiques".into(),
            title: "Fractions et proportions".into(),
            ..Default::default()
        })
        .unwrap(),
    );
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s
}
#[test]
fn landscape_has_a_low_banner_for_every_subject_without_changing_the_course() {
    use wordcraft_engine::layout::Placed;
    let mut images = std::collections::HashSet::new();
    for subject in core::SUBJECTS.iter().filter(|s| **s != core::BLANK) {
        let mut s = session();
        let school = School {
            subject: (*subject).into(),
            title: "Le chapitre de mon cours".into(),
            ..Default::default()
        };
        core::update_header(&mut s, &school).unwrap();
        s.run(
            "text.insert",
            &json!({"text":"Un cours qui reste lisible."}),
        )
        .unwrap();
        let before = s.doc.clone();
        let selection = s.sel.clone();
        let zoom = s.view.zoom;
        page_setup::set_orientation(&mut s, true).unwrap();
        let t = s.doc.body[0].as_table().unwrap();
        assert_eq!(core::banner_height(t), 64.);
        assert!(t.props.geometry_locked && t.props.content_locked);
        let media = s
            .doc
            .media
            .get(t.props.background_media.as_ref().unwrap())
            .unwrap();
        assert!(images.insert(media.to_vec()));
        let image = image::load_from_memory(media).unwrap();
        assert_eq!((image.width(), image.height()), (1800, 137));
        let layout = s.layout().clone();
        let max = layout.pages[0]
            .items
            .iter()
            .filter_map(|p| match p {
                Placed::Cell { table, rect, .. } if table.0 == vec![0] => Some(rect.bottom()),
                _ => None,
            })
            .fold(0_f32, f32::max);
        // Cell bounds include both 0.35pt outer borders.
        assert!(
            max <= core::LANDSCAPE_BANNER_HEIGHT + 1.,
            "{subject}: banner bottom {max}"
        );
        assert_eq!(s.sel, selection);
        assert_eq!(s.view.zoom, zoom);
        assert_eq!(School::read(&s.doc), school.normalized());
        assert_eq!(s.doc.body[1], before.body[1]);
        s.undo();
        assert_eq!(s.doc, before);
        s.redo();
        assert!(page_setup::landscape(&s));
    }
    assert_eq!(images.len(), 13);
}
#[test]
fn fractions_roots_and_powers_insert_inline_at_the_caret_and_typing_continues() {
    for linear in ["(3)/(4)", "√(5)", "(2)^(3)"] {
        for prefix in ["", "Voici : "] {
            let mut s = session();
            s.run("text.insert", &json!({"text":prefix})).unwrap();
            let before = s.doc.clone();
            let caret = s.sel.focus.clone();
            core::insert_equation(&mut s, linear).unwrap();
            let p = s.doc.para_at(&caret).unwrap();
            assert!(matches!(
                p.object_at(caret.off),
                Some(InlineObject::Equation { display: false, .. })
            ));
            assert_eq!(s.sel.focus.off, caret.off + '\u{fffc}'.len_utf8());
            let inserted = s.doc.clone();
            s.undo();
            assert_eq!(s.doc, before);
            s.redo();
            assert_eq!(s.doc, inserted);
            s.run("text.insert", &json!({"text":" + la suite"}))
                .unwrap();
            assert_eq!(
                s.doc.para_at(&caret).unwrap().text,
                format!("{prefix}\u{fffc} + la suite")
            );
            let reopened =
                odt_project::open("cours.odt", &odt_project::encode(&s.doc).unwrap()).unwrap();
            assert_eq!(reopened, s.doc);
        }
    }
}
#[test]
fn inline_insertion_respects_a_caret_inside_existing_text_and_rejects_the_banner() {
    let mut s = session();
    s.run("text.insert", &json!({"text":"Avant après"}))
        .unwrap();
    s.sel = Selection::caret(Pos::body(1, 6));
    core::insert_equation(&mut s, "(1)/(2)").unwrap();
    assert_eq!(s.doc.body[1].as_para().unwrap().text, "Avant \u{fffc}après");
    s.sel = Selection::caret(Pos::new(
        StoryRef::Body,
        wordcraft_doc::Path(vec![0, 0, 1, 0]),
        0,
    ));
    let before = storage::encode(&s.doc).unwrap();
    assert!(core::insert_equation(&mut s, "(2)/(3)").is_err());
    assert_eq!(storage::encode(&s.doc).unwrap(), before);
}
