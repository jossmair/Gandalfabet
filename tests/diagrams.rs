use gandalfabet::{
    core,
    diagrams::{self, Diagram},
    verification, visual_objects,
};
use wordcraft_engine::{Selection, Session};
#[test]
fn mind_map_edits_preserve_ids_and_remove_only_incident_links() {
    let mut m = Diagram::default();
    m.edges[0].label="Oui".into();
    let root = m.nodes[0].id;
    let i = m.add(0).unwrap();
    let added = m.nodes[i].id;
    assert!(m.edges.iter().any(|e| e.from == root && e.to == added));
    m.nodes[i].text = "Une idée précise".into();
    m.remove(i).unwrap();
    assert!(!m.edges.iter().any(|e| e.from == added || e.to == added));
    assert_eq!(m.nodes[0].id, root);
    m.validate().unwrap();
    m.nodes[0].x = f32::NAN;
    assert!(m.graphic().is_err());
}
#[test]
fn editable_mind_map_moves_roundtrips_and_exports_without_losing_the_course() {
    verification::init_fonts();
    let mut s = Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s.run(
        "text.insert",
        &serde_json::json!({"text":"Mon cours reste ici."}),
    )
    .unwrap();
    let before = s.doc.clone();
    let mut m = Diagram::default();
    m.nodes[0].text = "Biodiversité".into();
    diagrams::apply(&mut s, &m).unwrap();
    let (at, _) = diagrams::selected(&s).unwrap();
    visual_objects::move_on_page(&mut s, 80., 220., 0).unwrap();
    visual_objects::resize(&mut s, 10.).unwrap();
    let (_, mut edited) = diagrams::selected(&s).unwrap();
    assert!((edited.width_cm - 10.).abs() < 0.01);
    edited.nodes[1].text = "Écosystèmes".into();
    edited.edges[0].label="Oui".into();
    diagrams::apply(&mut s, &edited).unwrap();
    assert!(
        s.doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Mon cours reste ici.")
    );
    let data = gandalfabet::odt_project::encode(&s.doc).unwrap();
    let restored = gandalfabet::odt_project::open("carte.odt",&data).unwrap();
    let mut found = None;
    restored.objects_in_reading_order(&mut |o| {
        if let Some(m) = diagrams::model(o) {
            found = Some(m)
        }
    });
    let found=found.unwrap();assert_eq!(found.nodes[1].text, "Écosystèmes");assert_eq!(found.edges[0].label,"Oui");
    let pdf = gandalfabet::exporters::bytes("carte.pdf", &s.doc).unwrap();
    assert!(pdf.starts_with(b"%PDF-")&&pdf.len()>2000);
    s.undo();
    s.undo();
    s.undo();
    s.undo();
    assert!(
        s.doc == before,
        "Diagram changes must leave the original course recoverable"
    );
    let _ = at;
}
