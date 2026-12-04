use gandalfabet::{
    core, exporters,
    math_tables::{self, ColumnLink, Conversion, FAMILIES, Model, Proportion},
    odt_project, page_setup, storage, verification,
};
use wordcraft_doc::{Path, Pos};
use wordcraft_engine::{Selection, Session};
fn session(banner: bool) -> Session {
    let mut school = core::School::default();
    if !banner {
        school.subject = core::BLANK.into();
        school.show_banner = false;
    }
    let mut s = Session::new(core::new_document(&school).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s
}
#[test]
fn proportion_manual_values_bubbles_and_native_edits_survive_roundtrip() {
    verification::init_fonts();
    let mut s = session(false);
    let mut p = Proportion::default();
    p.values[0][0] = "1,5".into();
    p.values[1][0] = "3".into();
    p.links = vec![
        ColumnLink::Operation {
            from: 0,
            to: 1,
            label: "× 3".into(),
        },
        ColumnLink::Sum {
            first: 0,
            second: 1,
            to: 2,
        },
    ];
    p.row_operation = "× 2".into();
    let before = storage::encode(&s.doc).unwrap();
    math_tables::apply(&mut s, &Model::Proportion(p.clone())).unwrap();
    assert_eq!(
        math_tables::selected(&s).unwrap().1,
        Model::Proportion(p.clone())
    );
    let at = s.sel.focus.path.0[0];
    s.sel = Selection::caret(Pos {
        story: s.sel.focus.story,
        path: Path(vec![at, 0, 0, 1, 1, 2, 0]),
        off: 0,
    });
    s.run("text.insert", &serde_json::json!({"text":"9,5"}))
        .unwrap();
    p.values[1][2] = "9,5".into();
    assert_eq!(
        math_tables::selected(&s).unwrap().1,
        Model::Proportion(p.clone())
    );
    math_tables::apply(&mut s, &Model::Proportion(p.clone())).unwrap();
    assert_eq!(math_tables::selected(&s).unwrap().1, Model::Proportion(p));
    let native = storage::encode(&s.doc).unwrap();
    assert_eq!(
        storage::encode(&storage::decode(&native).unwrap()).unwrap(),
        native
    );
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test-output/math-tables");
    std::fs::create_dir_all(&out).unwrap();
    let odt = odt_project::encode(&s.doc).unwrap();
    std::fs::write(out.join("proportion.odt"), &odt).unwrap();
    let reopened = odt_project::open("proportion.odt", &odt).unwrap();
    assert_eq!(reopened, s.doc);
    let public = wordcraft_engine::io::open_bytes("proportion.odt", &odt).unwrap();
    assert!(public.body.iter().filter_map(|b| b.as_table()).any(|t| {
        t.rows[0].cells[0]
            .blocks
            .iter()
            .any(|b| b.as_table().is_some())
    }));
    std::fs::write(
        out.join("proportion.pdf"),
        exporters::bytes("proportion.pdf", &s.doc).unwrap(),
    )
    .unwrap();
    for _ in 0..4 {
        s.undo();
    }
    assert_eq!(storage::encode(&s.doc).unwrap(), before);
}
#[test]
fn all_conversion_families_have_blank_editable_cells_and_safe_dimensions() {
    for name in FAMILIES {
        let c = Conversion::preset(name);
        let m = Model::Conversion(c.clone());
        m.validate().unwrap();
        let t = m.table().unwrap();
        assert_eq!(t.rows.len(), c.values.len() + c.header_rows());
        assert!(c.values.iter().flatten().all(String::is_empty));
        assert_eq!(
            t.rows[0]
                .cells
                .iter()
                .map(|cell| cell.props.span as usize)
                .sum::<usize>(),
            c.columns()
        );
    }
    assert_eq!(Conversion::preset("Longueur").header_rows(), 1);
    assert_eq!(Conversion::preset("Aire").columns(), 14);
    assert_eq!(Conversion::preset("Volume").columns(), 21);
    let c = Conversion::preset("Volume et contenance");
    let t = Model::Conversion(c).table().unwrap();
    assert_eq!(
        t.rows[1].cells[5].blocks[0].as_para().unwrap().plain_text(),
        "L"
    );
    assert_eq!(
        t.rows[1].cells[8].blocks[0].as_para().unwrap().plain_text(),
        "mL"
    );
    assert!(Conversion::preset("Durée").hint().contains("60"));
    let mut c = Conversion::default();
    c.values[0][0] = "12".into();
    assert!(Model::Conversion(c).validate().is_err());
}
#[test]
fn landscape_preserves_text_zoom_banner_and_undo_and_exports_wide_table() {
    verification::init_fonts();
    let mut s = session(true);
    s.run(
        "text.insert",
        &serde_json::json!({"text":"Mon cours : 12,5 cm"}),
    )
    .unwrap();
    let before = storage::encode(&s.doc).unwrap();
    let zoom = s.view.zoom;
    page_setup::set_orientation(&mut s, true).unwrap();
    assert!(page_setup::landscape(&s));
    assert_eq!(s.view.zoom, zoom);
    assert!(
        s.doc
            .body
            .iter()
            .filter_map(|b| b.as_para())
            .any(|p| p.plain_text().contains("12,5 cm"))
    );
    let w = s.doc.last_section.page_w;
    let banner = s
        .doc
        .body
        .iter()
        .filter_map(|b| b.as_table())
        .find(|t| t.props.caption.as_deref() == Some(core::HEADER))
        .unwrap();
    assert_eq!(banner.props.width, Some(w));
    s.undo();
    assert_eq!(storage::encode(&s.doc).unwrap(), before);
    s.redo();
    let mut c = Conversion::preset("Volume");
    c.width = 700.;
    c.values[0][9] = "2".into();
    let m = Model::Conversion(c);
    math_tables::apply(&mut s, &m).unwrap();
    assert_eq!(math_tables::selected(&s).unwrap().1, m);
    let wide_snapshot = s.doc.clone();
    assert!(page_setup::set_orientation(&mut s, false).is_err());
    assert_eq!(s.doc, wide_snapshot);
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test-output/math-tables");
    std::fs::create_dir_all(&out).unwrap();
    std::fs::write(
        out.join("conversion-paysage.odt"),
        odt_project::encode(&s.doc).unwrap(),
    )
    .unwrap();
    std::fs::write(
        out.join("conversion-paysage.pdf"),
        exporters::bytes("conversion.pdf", &s.doc).unwrap(),
    )
    .unwrap();
}
#[test]
fn rejected_math_models_do_not_modify_documents() {
    let mut s = session(false);
    let before = storage::encode(&s.doc).unwrap();
    let mut p = Proportion::default();
    p.links.push(ColumnLink::Sum {
        first: 0,
        second: 0,
        to: 1,
    });
    assert!(math_tables::apply(&mut s, &Model::Proportion(p)).is_err());
    let mut c = Conversion::default();
    c.width = 700.;
    assert!(math_tables::apply(&mut s, &Model::Conversion(c)).is_err());
    assert_eq!(storage::encode(&s.doc).unwrap(), before);
}
#[test]
fn manual_bubble_placement_is_bounded_persistent_and_undoable() {
    let mut p = Proportion::default();
    p.links.push(ColumnLink::Operation {
        from: 0,
        to: 2,
        label: "× 4".into(),
    });
    p.values[0][0] = "2,5".into();
    let original = p.values.clone();
    assert!(p.move_bubble(0, 400., 30.));
    let placed = p.bubble_center(0);
    assert!(placed[0] > 300.);
    assert_eq!(
        p.values, original,
        "Moving an annotation must never solve or alter a cell"
    );
    assert!(!p.move_bubble(9, 10., 20.));
    assert!(!p.move_bubble(0, f32::NAN, 20.));
    let mut s = session(false);
    math_tables::apply(&mut s, &Model::Proportion(p.clone())).unwrap();
    let before = storage::encode(&s.doc).unwrap();
    let mut changed = p.clone();
    assert!(changed.move_bubble(0, -500., 900.));
    let position = changed.bubble_center(0);
    assert!(position[0] >= 33. && position[1] <= changed.annotation_height() - 13.);
    math_tables::apply(&mut s, &Model::Proportion(changed.clone())).unwrap();
    let reopened = storage::decode(&storage::encode(&s.doc).unwrap()).unwrap();
    let mut reloaded = Session::new(reopened);
    reloaded.sel = s.sel.clone();
    assert_eq!(
        math_tables::selected(&reloaded).unwrap().1,
        Model::Proportion(changed)
    );
    s.run("edit.undo", &serde_json::json!({})).unwrap();
    assert_eq!(storage::encode(&s.doc).unwrap(), before);
    let mut old = serde_json::to_value(&p).unwrap();
    old.as_object_mut().unwrap().remove("bubble_positions");
    assert!(
        serde_json::from_value::<Proportion>(old)
            .unwrap()
            .bubble_positions
            .is_empty()
    );
    p.bubble_positions = vec![Some([f32::INFINITY, 0.])];
    assert!(Model::Proportion(p).validate().is_err());
}
#[test]
fn right_row_bubble_uses_safe_coordinates_and_old_documents_still_load() {
    let mut p = Proportion::default();
    p.row_operation = "÷ 2".into();
    let old = serde_json::to_value(&p).unwrap();
    let mut old = old.as_object().unwrap().clone();
    old.remove("bubble_positions");
    old.remove("row_bubble_position");
    let mut p: Proportion = serde_json::from_value(serde_json::Value::Object(old)).unwrap();
    assert!(p.row_bubble_position.is_none());
    let values = p.values.clone();
    assert!(p.move_row_bubble(99999., -50.));
    let [x, y] = p.row_bubble_center();
    assert!(x >= p.data_width() + 34. && x <= p.width - 33.);
    assert!(y >= p.annotation_height() + 13.);
    assert!(!p.move_row_bubble(f32::NAN, 20.));
    assert_eq!(p.values, values);
    Model::Proportion(p.clone()).validate().unwrap();
    let serialized = serde_json::to_string(&p).unwrap();
    assert_eq!(serde_json::from_str::<Proportion>(&serialized).unwrap(), p);
    let table = Model::Proportion(p).table().unwrap();
    assert_eq!(table.rows[0].cells.len(), 2);
}
