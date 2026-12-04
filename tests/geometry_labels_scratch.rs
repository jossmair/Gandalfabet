use gandalfabet::{
    core,
    geometry::{Geometry, Kind},
    odt_project,
    scratch::{Piece, Script},
};
use wordcraft_engine::{Selection, Session};
fn session() -> Session {
    gandalfabet::verification::init_fonts();
    let mut s = Session::new(core::new_document(&core::School::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s
}
#[test]
fn a_blank_page_is_appended_without_duplicating_the_banner_and_can_be_undone() {
    let mut s = session();
    let before = s.doc.clone();
    core::append_blank_page(&mut s).unwrap();
    assert_eq!(s.layout().pages.len(), 2);
    assert_eq!(
        s.doc.body.iter().filter(|b| b.as_table().is_some()).count(),
        1
    );
    s.undo();
    assert_eq!(s.doc, before);
}
#[test]
fn fused_vertices_move_together_and_label_offsets_survive_odt() {
    let mut g = Geometry::preset(Kind::Triangle);
    g.add_figure(Kind::Triangle).unwrap();
    g.extra[0].points[0] = [g.points[0][0] + 1., g.points[0][1] + 1.];
    assert!(g.fuse_nearby().unwrap() > 0);
    let name = g.names[0].clone();
    assert_eq!(g.extra[0].names[0], name);
    let mut child = g.extra[0].clone();
    let p = child.points[0];
    child.move_point(0, p[0] + 10., p[1] - 10.);
    child.set_label_offset(0, [25., 10.]);
    g.set_figure(1, child);
    assert!(g.sync_joins(1));
    assert_eq!(g.points[0], g.extra[0].points[0]);
    let mut s = session();
    gandalfabet::geometry::apply(&mut s, &g).unwrap();
    let copy = odt_project::open("test.odt", &odt_project::encode(&s.doc).unwrap()).unwrap();
    assert_eq!(copy, s.doc);
    assert_eq!(g.extra[0].label_offset(0), [25., 10.]);
    g.remove_figure(1);
    assert!(g.joins.is_empty());
}
#[test]
fn scratch_assets_render_with_text_and_are_editable_after_save() {
    assert_eq!(gandalfabet::scratch::catalogue().len(), 27);
    for i in 0..27 {
        let script = Script {
            pieces: vec![Piece::new(i)],
            width_cm: 8.,
            positions:vec![],
        };
        let (png, _, _) = script.png().unwrap();
        assert!(png.len() > 500);
        assert!(png.starts_with(b"\x89PNG"));
    }
    let mut s = session();
    let before = s.doc.clone();
    let mut script = Script::default();
    script.pieces[1].values[0] = "25".into();
    gandalfabet::scratch::apply(&mut s, &script).unwrap();
    assert_eq!(gandalfabet::scratch::selected(&s).unwrap().1, script);
    let bytes = odt_project::encode(&s.doc).unwrap();
    assert_eq!(odt_project::open("scratch.odt", &bytes).unwrap(), s.doc);
    s.undo();
    assert_eq!(s.doc, before);
}
