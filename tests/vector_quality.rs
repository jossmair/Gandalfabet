use gandalfabet::{
    core, exporters,
    scratch::{self, Piece, Script},
    vector_art, verification,
};
use wordcraft_doc::{InlineObject, graphic::GraphicItem};
use wordcraft_engine::{Selection, Session};
#[test]
fn all_block_templates_have_native_vectors_and_svg_without_bitmaps() {
    verification::init_fonts();
    for i in 0..scratch::catalogue().len() {
        let s = Script {
            pieces: vec![Piece::new(i)],
            width_cm: 8.,
            positions: vec![],
        };
        let (svg, _, _) = s.svg().unwrap();
        let g =
            vector_art::from_svg(&svg).unwrap_or_else(|e| panic!("{}: {e}", s.pieces[0].title()));
        assert!(!g.items.is_empty());
        assert!(
            g.items
                .iter()
                .all(|i| matches!(i, GraphicItem::Path { .. }))
        );
        let output = vector_art::svg(&g).unwrap();
        assert!(!output.contains("<image"));
    }
}
#[test]
fn svg_conversion_keeps_text_positions_and_block_shapes() {
    for i in [0, 1, 9, 17, 26] {
        let s = Script {
            pieces: vec![Piece::new(i)],
            width_cm: 8.,
            positions: vec![],
        };
        let (svg, _, _) = s.svg().unwrap();
        let g = vector_art::from_svg(&svg).unwrap();
        let reference = image::load_from_memory(&vector_art::raster(&svg, 480).unwrap())
            .unwrap()
            .to_rgba8();
        let actual = image::load_from_memory(
            &vector_art::raster(&vector_art::svg(&g).unwrap(), 480).unwrap(),
        )
        .unwrap()
        .to_rgba8();
        assert_eq!(reference.dimensions(), actual.dimensions());
        let error = reference
            .as_raw()
            .iter()
            .zip(actual.as_raw())
            .map(|(a, b)| (*a as f64 - *b as f64).abs())
            .sum::<f64>()
            / reference.as_raw().len() as f64;
        assert!(error < 3., "Template {i}: mean RGBA error {error}");
    }
}
#[test]
fn inserted_blocks_keep_their_model_and_odt_contains_a_standard_svg() {
    use std::io::Read;
    verification::init_fonts();
    let mut s = Session::new(
        core::new_document(&core::School {
            subject: core::BLANK.into(),
            show_banner: false,
            ..Default::default()
        })
        .unwrap(),
    );
    s.sel = Selection::caret(core::writing_position(&s.doc));
    scratch::apply(&mut s, &Script::default()).unwrap();
    let (at, model) = scratch::selected(&s).unwrap();
    assert_eq!(model, Script::default());
    assert!(matches!(
        s.doc.para_at(&at).unwrap().object_at(at.off),
        Some(InlineObject::Graphic { .. })
    ));
    let raw = exporters::bytes("cours.odt", &s.doc).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(raw)).unwrap();
    assert!(z.file_names().any(|p| p.ends_with(".svg")));
    let mut xml = String::new();
    z.by_name("content.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    assert!(xml.contains("image/svg+xml"));
    assert!(!xml.contains("Écrinator.SVG."));
}
