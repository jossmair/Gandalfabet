use gandalfabet::{
    core,
    proofreading::{self, Lexicon},
    verification,
};
#[test]
fn phonetic_candidates_and_prediction_use_the_real_local_dictionary() {
    let l = Lexicon::local().unwrap();
    assert!(l.len() > 1_000_000);
    for (wrong, right) in [("fonxion", "fonction"), ("ipotenuse", "hypoténuse")] {
        let s = l.suggest(wrong, 5);
        assert!(s.iter().any(|c| c.word == right), "{wrong}: {:?}", s);
    }
    assert!(l.contains("équilibre"));
    assert!(l.contains("violences"));
    assert!(
        l.predict("géom", 5)
            .iter()
            .any(|c| c.word.starts_with("géom"))
    );
}
#[test]
fn replacing_a_suggestion_is_local_verified_and_undoable() {
    verification::init_fonts();
    let mut s = wordcraft_engine::Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = wordcraft_engine::Selection::caret(core::writing_position(&s.doc));
    s.run("text.insert", &serde_json::json!({"text":"Une fonxion"}))
        .unwrap();
    let before = s.doc.clone();
    let target = proofreading::word_at_caret(&s).unwrap();
    assert_eq!(target.original, "fonxion");
    proofreading::replace(&mut s, &target, "fonction").unwrap();
    assert!(
        s.doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Une fonction")
    );
    assert!(proofreading::replace(&mut s, &target, "autre").is_err());
    s.undo();
    assert!(s.doc == before, "Undo must restore the previous document");
}

#[test]
fn french_apostrophes_and_elisions_do_not_create_false_words() {
    verification::init_fonts();
    let lex = Lexicon::local().unwrap();
    assert!(lex.contains("aujourd’hui"));
    let mut s = wordcraft_engine::Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = wordcraft_engine::Selection::caret(core::writing_position(&s.doc));
    s.run(
        "text.insert",
        &serde_json::json!({"text":"Aujourd’hui, l’ipotenuse"}),
    )
    .unwrap();
    let issues = proofreading::scan(&s.doc, None, &lex);
    assert!(issues.iter().any(|i| i.target.original == "ipotenuse"));
    assert!(!issues.iter().any(|i| i.target.original == "Aujourd"));
    let target = proofreading::word_at_caret(&s).unwrap();
    assert_eq!(target.original, "ipotenuse");
}
