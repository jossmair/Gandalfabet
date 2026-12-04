use gandalfabet::{
    college_tools, core, exporters,
    geometry::{self, Geometry, Kind},
    odt_project, storage, verification,
};
use serde_json::json;
use wordcraft_doc::{InlineObject, StoryRef, graphic::GraphicItem};
use wordcraft_engine::{Selection, Session};
fn session() -> Session {
    verification::init_fonts();
    let mut s = Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s
}
#[test]
fn grid_scale_is_physical_at_every_chosen_width() {
    for width in [6., 10., 14.] {
        let mut g = Geometry::default();
        g.width_cm = width;
        g.square_cm = 0.5;
        g.show_grid = true;
        g.lengths = true;
        let object = g.object(500.).unwrap();
        let InlineObject::Graphic { w, h, graphic, .. } = &object else {
            panic!()
        };
        assert!((*w - width * 72. / 2.54).abs() < 0.001);
        assert!((*h - *w * 320. / 520.).abs() < 0.001);
        assert!((g.grid_step() * w / 520. * 2. * 2.54 / 72. - 1.).abs() < 0.0001);
        assert!(graphic.items.iter().any(|i|matches!(i,GraphicItem::Path{stroke:Some(c),..}if *c==wordcraft_doc::props::Rgb(218,228,241))));
        assert!(
            graphic
                .items
                .iter()
                .any(|i| matches!(i,GraphicItem::Text{text,..}if text.ends_with(" cm")))
        );
        assert_eq!(geometry::model(&object).unwrap(), g);
    }
}
#[test]
fn exact_lengths_respect_every_supported_shape() {
    for (kind, _) in geometry::KINDS {
        let base = Geometry::preset(*kind);
        let count = if base.points.len() == 2 {
            1
        } else {
            base.points.len()
        };
        for edge in 0..count {
            let mut g = base.clone();
            let target = g.edge_cm(edge) * 0.9;
            assert!(g.set_edge_cm(edge, target), "{kind:?} {edge}");
            g.validate().unwrap();
            assert!(
                (g.edge_cm(edge) - target).abs() < 0.002,
                "{kind:?} {edge}: {} != {target}",
                g.edge_cm(edge)
            );
        }
    }
}
#[test]
fn composed_drawing_is_one_compact_editable_object_and_roundtrips() {
    let mut g = Geometry::default();
    g.show_grid = true;
    g.add_figure(Kind::Circle).unwrap();
    g.add_figure(Kind::Square).unwrap();
    assert_eq!(g.figure_count(), 3);
    let names: std::collections::HashSet<_> = (0..g.figure_count())
        .flat_map(|i| g.figure(i).names.clone())
        .collect();
    assert_eq!(names.len(), 9);
    let mut s = session();
    let before = s.doc.clone();
    geometry::apply(&mut s, &g).unwrap();
    assert_eq!(geometry::selected(&s).unwrap().1, g);
    assert!(storage::decode(&storage::encode(&s.doc).unwrap()).unwrap() == s.doc);
    assert_eq!(
        odt_project::open("dessin.odt", &odt_project::encode(&s.doc).unwrap()).unwrap(),
        s.doc
    );
    assert!(
        exporters::bytes("dessin.pdf", &s.doc)
            .unwrap()
            .starts_with(b"%PDF")
    );
    s.undo();
    assert_eq!(s.doc, before);
}
#[test]
fn moving_in_the_page_is_undoable_and_editing_keeps_the_position() {
    let mut s = session();
    let mut g = Geometry::default();
    g.add_figure(Kind::Circle).unwrap();
    geometry::apply(&mut s, &g).unwrap();
    let inserted = s.doc.clone();
    geometry::move_on_page(&mut s, 95., 210., 0).unwrap();
    let moved = s.doc.clone();
    let layout = s.layout().clone();
    let rect = layout.pages[0]
        .items
        .iter()
        .find_map(|p| {
            if let wordcraft_engine::layout::Placed::Graphic { rect, .. }
            | wordcraft_engine::layout::Placed::Object { rect, .. } = p
            {
                Some(rect)
            } else {
                None
            }
        })
        .unwrap();
    assert!(
        (rect.x - 95.).abs() < 0.1 && (rect.y - 210.).abs() < 0.1,
        "{rect:?}"
    );
    assert_eq!(
        odt_project::open("moved.odt", &odt_project::encode(&s.doc).unwrap()).unwrap(),
        s.doc
    );
    let odt = odt_project::encode(&s.doc).unwrap();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(odt)).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut archive.by_name("content.xml").unwrap(), &mut xml).unwrap();
    assert!(xml.contains("EcrGeometry0"));
    assert!(xml.contains("svg:x=\"95pt\"") && xml.contains("svg:y=\"210pt\""));
    assert!(xml.contains("style:horizontal-rel=\"page\"") && xml.contains("text:anchor-type=\"paragraph\""));
    let (pos, _) = geometry::selected(&s).unwrap();
    let old = s
        .doc
        .para_at(&pos)
        .unwrap()
        .object_at(pos.off)
        .unwrap()
        .clone();
    g.set_edge_cm(0, 3.);
    geometry::apply(&mut s, &g).unwrap();
    let (pos, _) = geometry::selected(&s).unwrap();
    let new = s.doc.para_at(&pos).unwrap().object_at(pos.off).unwrap();
    if let (InlineObject::Graphic { float: a, .. }, InlineObject::Graphic { float: b, .. }) =
        (&old, new)
    {
        assert_eq!(a, b);
    } else {
        panic!()
    }
    s.undo();
    assert_eq!(s.doc, moved);
    s.undo();
    assert_eq!(s.doc, inserted);
}
#[test]
fn old_single_figures_still_open_and_invalid_scenes_are_rejected() {
    let g = Geometry::default();
    let mut object = g.object(500.).unwrap();
    if let InlineObject::Graphic { graphic, .. } = &mut object {
        let graph = std::sync::Arc::make_mut(graphic);
        let mut raw: serde_json::Value =
            serde_json::from_str(graph.app_data.as_ref().unwrap()).unwrap();
        raw["version"] = json!(1);
        for key in ["extra", "show_grid", "snap", "width_cm", "square_cm"] {
            raw["geometry"].as_object_mut().unwrap().remove(key);
        }
        graph.app_data = Some(raw.to_string());
    }
    assert_eq!(geometry::model(&object).unwrap(), g);
    let mut bad = g.clone();
    bad.width_cm = f32::NAN;
    assert!(bad.validate().is_err());
    let mut bad = g.clone();
    let mut child = g.clone();
    child.extra.push(g.clone());
    bad.extra.push(child);
    assert!(bad.validate().is_err());
}
#[test]
fn a_writing_helper_is_one_editable_sheet_instead_of_many_cards() {
    let mut s = session();
    let before = s.doc.clone();
    college_tools::insert(&mut s, "recit").unwrap();
    let sheets: Vec<_> = s
        .doc
        .body
        .iter()
        .filter_map(|b| b.as_table())
        .filter(|t| t.props.caption.as_deref() == Some("Écrinator · fiche recit"))
        .collect();
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0].rows.len(), 1);
    assert_eq!(sheets[0].rows[0].cells.len(), 1);
    assert!(
        sheets[0].rows[0].cells[0]
            .blocks
            .iter()
            .all(|b| b.as_table().is_none())
    );
    for word in [
        "Personnages",
        "Lieu et époque",
        "Problème",
        "Actions et fin",
    ] {
        assert!(s.doc.plain_text(StoryRef::Body).contains(word));
    }
    assert_eq!(
        odt_project::open("fiche.odt", &odt_project::encode(&s.doc).unwrap()).unwrap(),
        s.doc
    );
    s.undo();
    assert_eq!(s.doc, before);
}

#[test]
fn returning_to_portrait_never_silently_shrinks_a_measured_drawing(){
 let mut s=session();gandalfabet::page_setup::set_orientation(&mut s,true).unwrap();let mut g=Geometry::default();g.width_cm=20.;geometry::apply(&mut s,&g).unwrap();
 let before=s.doc.clone();assert!(gandalfabet::page_setup::set_orientation(&mut s,false).is_err());assert_eq!(s.doc,before);
 g.width_cm=10.;geometry::apply(&mut s,&g).unwrap();gandalfabet::page_setup::set_orientation(&mut s,false).unwrap();assert!(!gandalfabet::page_setup::landscape(&s));
}
