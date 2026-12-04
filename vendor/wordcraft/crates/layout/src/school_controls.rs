//! School check boxes remain native content controls. Only their on-page symbol
//! uses a clear vector surface; PDF, print and the editor share these draws.
use crate::display::Draw;
use wordcraft_doc::{Document, InlineObject, Path, Pos, StoryRef, para::ShapeKind, props::Rgb};
use wordcraft_geom::Rect;

pub(crate) fn is_choice(doc: &Document, story: StoryRef, path: &Path) -> bool {
    doc.para_at(&Pos::new(story,path.clone(),0)).is_some_and(|p| p.objects.iter().any(|o| matches!(o, InlineObject::ControlStart{control} if control.tag.starts_with("ecr.") && matches!(control.kind,wordcraft_doc::ControlKind::CheckBox{..}))))
}
pub(crate) fn decorate(draws: Vec<Draw>) -> Vec<Draw> {
    let mut out = Vec::new();
    for d in draws {
        if let Draw::Glyphs { text, glyphs, size, color, .. } = &d {
            if matches!(text.as_str(), "☑" | "☐") {
                if let Some((_, x, y)) = glyphs.first() {
                    let side = size * 0.86;
                    let rect = Rect::new(*x, *y - size * 0.81, side, side);
                    let checked = text == "☑";
                    out.push(Draw::Shape {
                        rect,
                        kind: ShapeKind::RoundedRectangle,
                        fill: Some(if checked { *color } else { Rgb(255, 255, 255) }),
                        stroke: Some(*color),
                        stroke_width: 0.8,
                        dash: Vec::new(),
                        effects: Default::default(),
                        corner: Some(22_000),
                    });
                    if checked {
                        out.push(Draw::Ink {
                            pts: vec![
                                (rect.x + side * 0.22, rect.y + side * 0.5),
                                (rect.x + side * 0.43, rect.y + side * 0.7),
                                (rect.x + side * 0.79, rect.y + side * 0.28),
                            ],
                            color: Rgb(255, 255, 255),
                            width: 1.25,
                            alpha: 1.,
                        });
                    }
                    continue;
                }
            }
        }
        out.push(d);
    }
    out
}
