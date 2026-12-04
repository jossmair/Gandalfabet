use gandalfabet::{
    blocks, college_tools, content_metrics, core,
    dys::{self, Colour, Settings},
    exporters, verification,
};
use wordcraft_engine::{Selection, Session};
fn session(text: &str) -> Session {
    verification::init_fonts();
    let mut s = Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    if !text.is_empty() {
        s.run("text.insert", &serde_json::json!({"text":text}))
            .unwrap();
    }
    s
}
#[test]
fn screen_adaptations_preserve_canonical_runs_and_clipboard() {
    let mut s = session("Une école pour lire.");
    let before = s.doc.clone();
    let config = Settings {
        colour: Colour::Syllables,
        whole: true,
        ..Default::default()
    };
    let prepared = dys::prepare(&s.doc, &s.sel, &config, false).unwrap();
    dys::commit_display(&mut s, prepared, false).unwrap();
    assert_eq!(s.doc.body, before.body);
    assert_eq!(s.doc.styles, before.styles);
    assert_ne!(s.display_doc().body, s.doc.body);
    assert_eq!(content_metrics::words(&s.doc), 4);
    let at = core::writing_position(&s.doc);
    s.sel = Selection {
        anchor: at,
        focus: s.sel.focus.clone(),
    };
    s.run("edit.copy", &serde_json::json!({})).unwrap();
    assert!(!s.clipboard_html.contains("EcrDys"));
    assert_eq!(s.clipboard_text, "Une école pour lire.");
    let native = exporters::bytes("cours.pdf", &s.doc).unwrap();
    let adapted = exporters::bytes_with_aids("cours.pdf", &s.doc).unwrap();
    assert_ne!(native, adapted);
    assert_eq!(s.doc.body, before.body);
}
#[test]
fn typing_and_refresh_edit_only_the_canonical_document() {
    let mut s = session("École.");
    let c = Settings {
        colour: Colour::Syllables,
        ..Default::default()
    };
    let p = dys::prepare(&s.doc, &s.sel, &c, false).unwrap();
    dys::commit_display(&mut s, p, false).unwrap();
    s.run("text.insert", &serde_json::json!({"text":" Une famille."}))
        .unwrap();
    assert_eq!(s.display_doc().body, s.doc.body);
    let p = dys::prepare(&s.doc, &s.sel, &c, true).unwrap();
    dys::commit_display(&mut s, p, true).unwrap();
    assert_eq!(
        s.doc.plain_text(wordcraft_doc::StoryRef::Body),
        s.display_doc().plain_text(wordcraft_doc::StoryRef::Body)
    );
    assert_eq!(s.doc.para_at(&s.sel.focus).unwrap().mark.size, Some(12.));
    dys::clear(&mut s).unwrap();
    assert!(
        s.doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Une famille.")
    );
    assert!(!dys::active(&s.doc));
}
#[test]
fn blank_page_and_unanswered_scaffolds_do_not_count_as_writing() {
    let mut s = session("");
    assert_eq!(content_metrics::words(&s.doc), 0);
    college_tools::insert(&mut s, "recit").unwrap();
    assert_eq!(content_metrics::words(&s.doc), 0);
    let mut s = session("");
    blocks::insert(&mut s, "Définition").unwrap();
    assert_eq!(content_metrics::words(&s.doc), 0);
    s.run(
        "text.insert",
        &serde_json::json!({"text":"Une vraie réponse."}),
    )
    .unwrap();
    assert_eq!(content_metrics::words(&s.doc), 3);
    let before = s.doc.clone();
    assert!(blocks::insert(&mut s, "À retenir").is_err());
    assert_eq!(before, s.doc);
}
#[test]
fn college_words_keep_their_letters_and_expected_oral_groups() {
    for (word, groups) in [
        ("triangle", 2),
        ("hypoténuse", 4),
        ("théorème", 3),
        ("parallèle", 3),
        ("périmètre", 3),
        ("diagonale", 3),
        ("géométrie", 4),
        ("oiseau", 2),
        ("examen", 3),
        ("Définition", 4),
        ("Propriété", 4),
    ] {
        let s = session(word);
        let c = Settings {
            typography: false,
            colour: Colour::Syllables,
            whole: true,
            ..Default::default()
        };
        let p = dys::prepare(&s.doc, &s.sel, &c, false).unwrap();
        let para = p.doc.para_at(&s.sel.focus).unwrap();
        assert_eq!(para.text, word);
        let runs: Vec<_> = para
            .run_ranges()
            .filter(|(_, p)| p.color.is_some())
            .collect();
        let expected=match word {
            "triangle"=>"tri/angle", "hypoténuse"=>"hy/po/té/nuse", "théorème"=>"thé/o/rème",
            "parallèle"=>"pa/ral/lèle", "périmètre"=>"pé/ri/mètre", "diagonale"=>"dia/go/nale",
            "géométrie"=>"gé/o/mé/trie", "oiseau"=>"oi/seau", "examen"=>"e/xa/men",
            "Définition"=>"Dé/fi/ni/tion", "Propriété"=>"Pro/pri/é/té", _=>unreachable!(),
        };
        assert_eq!(runs.iter().map(|(r,_)|&para.text[r.clone()]).collect::<Vec<_>>(),expected.split('/').collect::<Vec<_>>(),"{word}");
        assert_eq!(
            runs.len(),
            groups,
            "{word}: {:?}",
            runs.iter()
                .map(|(r, _)| &para.text[r.clone()])
                .collect::<Vec<_>>()
        );
    }
}
#[test]
fn presentation_rejects_changed_text_without_changing_the_document() {
    let mut s = session("À conserver");
    let before = s.doc.clone();
    assert!(!s.set_presentation(Some(wordcraft_doc::Document::new())));
    assert_eq!(s.doc, before);
}
