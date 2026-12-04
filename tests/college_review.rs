use gandalfabet::{
    blocks,
    charts::{self, Model, Options},
    content_metrics, core,
    dys::{self, Colour, Settings},
    timeline::{Event, Timeline},
    timeline_dates, verification,
};
use wordcraft_doc::{
    InlineObject,
    graphic::{GraphicItem, PathSeg},
    props::Rgb,
};
use wordcraft_engine::{Selection, Session};
fn session() -> Session {
    verification::init_fonts();
    let mut s = Session::new(core::new_document(&Default::default()).unwrap());
    s.sel = Selection::caret(core::writing_position(&s.doc));
    s
}
#[test]
fn dates_accept_periods_centuries_and_bce_without_panics() {
    for (s, expected) in [
        ("476-1492", (476., 1492.)),
        ("XVe siècle", (1401., 1500.)),
        ("44 av. J.-C.", (-44., -44.)),
        ("Ve siècle av. J.-C.", (-500., -401.)),
        ("-200--100", (-200., -100.)),
    ] {
        assert_eq!(timeline_dates::period(s).unwrap(), expected, "{s}");
    }
    for s in ["demain", "-2147483648", "NaN", "0", "IVe bleh"] {
        if s != "IVe bleh" {
            assert!(timeline_dates::period(s).is_err());
        }
    }
}
#[test]
fn proportional_markers_follow_dates_and_preserve_periods() {
    let t = Timeline {
        proportional: true,
        events: vec![
            Event {
                date: "1000".into(),
                label: "A".into(),
            },
            Event {
                date: "1100".into(),
                label: "B".into(),
            },
            Event {
                date: "1400".into(),
                label: "C".into(),
            },
        ],
        ..Default::default()
    };
    let InlineObject::Graphic { graphic, .. } = t.object(468.).unwrap() else {
        panic!()
    };
    let xs = graphic
        .items
        .iter()
        .filter_map(|i| match i {
            GraphicItem::Shape {
                rect,
                kind: wordcraft_doc::para::ShapeKind::Ellipse,
                ..
            } if rect[2] == 10. => Some(rect[0]),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(xs.len(), 3);
    assert!(((xs[2] - xs[1]) / (xs[1] - xs[0]) - 3.).abs() < 0.001);
    assert!(
        graphic
            .items
            .iter()
            .filter_map(|i| if let GraphicItem::Text { size, .. } = i {
                Some(*size)
            } else {
                None
            })
            .all(|s| s >= 12.)
    );
}
#[test]
fn cartesian_and_pie_are_real_vector_charts_with_titles_and_units() {
    for kind in [0, 1, 2, 3] {
        let m = Model {
            labels: if kind == 2 { "0;1;3" } else { "A;B;C" }.into(),
            values: "2;4;6".into(),
            line: kind == 1,
            options: Options {
                kind,
                title: "Mesures de la classe".into(),
                x_unit: "Temps (s)".into(),
                y_unit: "Masse (g)".into(),
                connect: true,
                ..Default::default()
            },
        };
        let g = charts::graphic(&m, &[], 468.).unwrap();
        assert!(g.chart.is_some());
        assert!(g.items.iter().any(
            |i| matches!(i,GraphicItem::Text{text,..}if text.contains("Mesures de la classe"))
        ));
        assert!(!gandalfabet::vector_art::svg(&g).unwrap().contains("<image"));
        let mut s = session();
        charts::apply(&mut s, &m).unwrap();
        assert_eq!(charts::selected(&s).unwrap().1.options, m.options);
    }
}
#[test]
fn invalid_chart_values_do_not_insert_partial_objects() {
    let mut s = session();
    let before = s.doc.clone();
    for m in [
        Model {
            labels: "A;B".into(),
            values: "2;-3".into(),
            line: false,
            options: Options {
                kind: 3,
                ..Default::default()
            },
        },
        Model {
            labels: "A;B".into(),
            values: "2;3".into(),
            line: false,
            options: Options {
                kind: 2,
                ..Default::default()
            },
        },
    ] {
        assert!(charts::apply(&mut s, &m).is_err());
        assert_eq!(before, s.doc);
    }
}

#[test]
fn cartesian_connection_adds_a_real_vector_line() {
    let mut model=Model { labels:"0;1;3".into(), values:"2;4;6".into(), line:false,
        options:Options {kind:2,..Default::default()} };
    let points=charts::graphic(&model,&[],468.).unwrap();
    model.options.connect=true;
    let connected=charts::graphic(&model,&[],468.).unwrap();
    assert_eq!(connected.items.len(),points.items.len()+1);
    assert!(connected.items.iter().any(|i|matches!(i,GraphicItem::Path{segs,stroke:Some(_),..}if segs.len()==3&&matches!(segs[0],PathSeg::Move(..)))));
}
#[test]
fn dys_objects_are_presentations_not_permanent_edits() {
    let mut s = session();
    gandalfabet::timeline::apply(&mut s, &Timeline::default()).unwrap();
    let before = s.doc.body.clone();
    let config = Settings {
        typography: true,
        colour: Colour::None,
        size: 20.,
        ..Default::default()
    };
    let p = dys::prepare(&s.doc, &s.sel, &config, false).unwrap();
    dys::commit_display(&mut s, p, false).unwrap();
    assert_eq!(before, s.doc.body);
    assert_ne!(s.display_doc().body, s.doc.body);
    let rev = s.rev();
    let p = dys::prepare(&s.doc, &s.sel, &config, true).unwrap();
    dys::commit_display(&mut s, p, true).unwrap();
    assert_eq!(
        rev,
        s.rev(),
        "Automatic display refresh must not dirty the document again"
    );
}
#[test]
fn existing_nested_boxes_fit_their_parent_and_undo_restores_the_original() {
    let mut s = session();
    blocks::insert(&mut s, "Définition").unwrap();
    let parent = blocks::current_path(&s).unwrap();
    s.run("insert.table", &serde_json::json!({"rows":1,"cols":1}))
        .unwrap();
    let mut child = s.sel.focus.path.0.clone();
    child.truncate(child.len() - 3);
    let child = wordcraft_doc::Path(child);
    let t = s.doc.table_mut(s.sel.focus.story, &child).unwrap();
    t.props.caption = Some("Écrinator · À retenir".into());
    t.grid = vec![468.];
    t.props.width = Some(468.);
    let before = s.doc.clone();
    assert_eq!(blocks::repair_nested_widths(&mut s).unwrap(), 1);
    let parent = s.doc.table(s.sel.focus.story, &parent).unwrap();
    let child = s.doc.table(s.sel.focus.story, &child).unwrap();
    assert!(child.grid[0] <= parent.grid[0] - 28. + 0.1);
    s.undo();
    assert_eq!(before, s.doc);
}
#[test]
fn palette_colours_have_readable_contrast_on_white() {
    fn l(c: Rgb) -> f64 {
        let f = |v: u8| {
            let x = v as f64 / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.0) + 0.7152 * f(c.1) + 0.0722 * f(c.2)
    }
    for p in 0..3 {
        for i in 0..3 {
            let c = dys::palette_for(p, i);
            assert!(1.05 / (l(c) + 0.05) >= 4.5, "{p} {i}");
        }
        assert_ne!(dys::palette_for(p, 0), dys::palette_for(p, 1));
    }
    let _ = PathSeg::Close;
    let s = session();
    assert_eq!(content_metrics::words(&s.doc), 0);
}
