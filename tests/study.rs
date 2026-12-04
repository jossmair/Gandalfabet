use gandalfabet::{blocks, core, study, verification};
use wordcraft_engine::{Selection, Session};

#[test]
fn contents_never_replaces_the_selected_pupils_text_or_the_banner(){
 verification::init_fonts();let mut s=Session::new(core::new_document(&Default::default()).unwrap());let at=core::writing_position(&s.doc);s.sel=Selection::caret(at.clone());s.run("text.insert",&serde_json::json!({"text":"Mon texte à conserver"})).unwrap();let end=s.sel.focus.clone();let before=s.doc.clone();let header=s.doc.body[0].clone();s.sel=Selection{anchor:at,focus:end};
 core::insert_contents(&mut s).unwrap();assert!(s.doc.plain_text(wordcraft_doc::StoryRef::Body).contains("Mon texte à conserver"));assert!(s.doc.body[0]==header);core::insert_contents(&mut s).unwrap();assert_eq!(s.doc.plain_text(wordcraft_doc::StoryRef::Body).matches("Sommaire").count(),1);s.undo();s.undo();assert!(s.doc==before,"Both contents operations must be independently undoable");
}
#[test]
fn revision_ignores_empty_guides_and_preserves_the_course() {
    verification::init_fonts();
    let mut s = Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    blocks::insert(&mut s, "Définition").unwrap();
    assert!(
        study::cards(&s.doc, "Maths").is_empty(),
        "A guide is not a learned answer"
    );
    s.run(
        "text.insert",
        &serde_json::json!({"text":"Un triangle possède trois côtés."}),
    )
    .unwrap();
    let before = s.doc.clone();
    let cards = study::cards(&s.doc, "Maths · Chapitre 2");
    assert_eq!(cards.len(), 1);
    assert!(cards[0].answer.contains("trois côtés"));
    assert!(!cards[0].answer.contains("Écris ici"));
    assert!(study::sheet(&cards).contains("Chapitre 2"));
    assert!(s.doc == before);
}
#[test]
fn vocabulary_pairs_become_separate_cards_without_invented_answers() {
    verification::init_fonts();
    let mut s = Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    blocks::insert(&mut s, "Vocabulaire").unwrap();
    s.run("text.insert", &serde_json::json!({"text":"cat : chat"}))
        .unwrap();
    let cards = study::cards(&s.doc, "Anglais");
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].question, "cat");
    assert_eq!(cards[0].answer, "chat");
}
