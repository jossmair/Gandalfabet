use gandalfabet::{
    core::{self, School},
    exporters,
    geometry::{self, Geometry},
};
use std::io::{Cursor, Read};
use wordcraft_engine::{Selection, Session};
#[test]
fn odt_geometry_keeps_its_full_canvas_instead_of_cropping_and_moving_it() {
    let mut school = School::default();
    school.subject = core::BLANK.into();
    school.show_banner = false;
    let mut s = Session::new(core::new_document(&school).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    geometry::apply(&mut s, &Geometry::default()).unwrap();
    let mut expected = None;
    s.doc.objects_in_reading_order(&mut |o| {
        if let wordcraft_doc::InlineObject::Graphic { w, h, .. } = o {
            expected = Some((*w, *h));
        }
    });
    let (w, h) = expected.unwrap();
    let bytes = exporters::bytes("figure.odt", &s.doc).unwrap();
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    z.by_name("content.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let mut r = quick_xml::Reader::from_str(&xml);
    let mut found = false;
    loop {
        match r.read_event().unwrap() {
            quick_xml::events::Event::Start(e) if e.name().as_ref() == b"draw:frame" => {
                let mut dims = [0f32; 2];
                for a in e.attributes() {
                    let a = a.unwrap();
                    let i = match a.key.as_ref() {
                        b"svg:width" => Some(0),
                        b"svg:height" => Some(1),
                        _ => None,
                    };
                    if let Some(i) = i {
                        dims[i] = std::str::from_utf8(&a.value)
                            .unwrap()
                            .trim_end_matches("pt")
                            .parse()
                            .unwrap();
                    }
                }
                assert!((dims[0] - w).abs() < 1., "width {dims:?}, expected {w}");
                assert!((dims[1] - h).abs() < 1., "height {dims:?}, expected {h}");
                found = true;
            }
            quick_xml::events::Event::Eof => break,
            _ => {}
        }
    }
    assert!(found);
}
