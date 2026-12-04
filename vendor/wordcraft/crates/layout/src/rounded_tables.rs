//! Optional rounded table decoration. Cell layout, text and hit areas stay unchanged.
//! The same draw list feeds the editor, PDF, printing and thumbnails, including
//! each fragment of a row continued onto another page.
use crate::{Placed, display::Draw};
use wordcraft_doc::{Document, Table, para::ShapeKind};
use wordcraft_geom::Rect;

struct Card<'a> {
    table: &'a Table,
    rect: Rect,
    cells: Vec<Rect>,
    painted: bool,
}
pub(crate) struct Cards<'a>(Vec<Card<'a>>);
fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.03
}
fn same(a: Rect, b: Rect) -> bool {
    near(a.x, b.x) && near(a.y, b.y) && near(a.w, b.w) && near(a.h, b.h)
}
impl<'a> Cards<'a> {
    pub(crate) fn new(doc: &'a Document, items: &[Placed]) -> Self {
        let mut cards: Vec<Card<'a>> = Vec::new();
        for item in items {
            let Placed::Cell { rect, table: path, story, .. } = item else { continue };
            let Some(table) = doc.table(*story, path) else { continue };
            if table.rows.len() != 1
                || table.props.shading.is_none()
                || !table.props.corner_radius.is_some_and(|r| r.is_finite() && r > 0.)
                || table.rows.iter().flat_map(|r| &r.cells).any(|c| c.props.shading.is_some_and(|c| Some(c) != table.props.shading))
                || ![rect.x, rect.y, rect.w, rect.h].iter().all(|v| v.is_finite())
            {
                continue;
            }
            if let Some(card) = cards.iter_mut().find(|c| std::ptr::eq(c.table, table)) {
                let x = card.rect.x.min(rect.x);
                let y = card.rect.y.min(rect.y);
                card.rect = Rect::new(x, y, card.rect.right().max(rect.right()) - x, card.rect.bottom().max(rect.bottom()) - y);
                card.cells.push(*rect);
            } else {
                cards.push(Card { table, rect: *rect, cells: vec![*rect], painted: false });
            }
        }
        Self(cards)
    }
    pub(crate) fn replace(&mut self, item: &Placed, out: &mut Vec<Draw>) -> bool {
        for card in &mut self.0 {
            match item {
                Placed::Fill { rect, color } if Some(*color) == card.table.props.shading && card.cells.iter().any(|r| same(*r, *rect)) => {
                    // PDF also asks for one placed item at a time, with cells as
                    // context. Only the first cell paints the shared surface.
                    if !card.painted && card.cells.first().is_some_and(|r| same(*r, *rect)) {
                        card.paint(out);
                        card.painted = true;
                    }
                    return true;
                }
                Placed::Rule { x0, y0, x1, y1, .. } => {
                    let r = card.rect;
                    let horizontal =
                        near(*y0, *y1) && (near(*y0, r.y) || near(*y0, r.bottom())) && x0.min(*x1) >= r.x - 6. && x0.max(*x1) <= r.right() + 6.;
                    let vertical =
                        near(*x0, *x1) && (near(*x0, r.x) || near(*x0, r.right())) && y0.min(*y1) >= r.y - 0.03 && y0.max(*y1) <= r.bottom() + 0.03;
                    if horizontal || vertical {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }
}
impl Card<'_> {
    fn paint(&self, out: &mut Vec<Draw>) {
        let bounds = self.rect;
        let [top, left, bottom, right] = self.table.props.surface_inset.filter(|a| a.iter().all(|v| v.is_finite() && *v >= 0.)).unwrap_or([0.; 4]);
        let r = Rect::new(
            bounds.x + left.min(bounds.w * 0.4),
            bounds.y + top.min(bounds.h * 0.4),
            (bounds.w - left - right).max(bounds.w * 0.2),
            (bounds.h - top - bottom).max(bounds.h * 0.2),
        );
        let radius = self.table.props.corner_radius.unwrap_or(0.).clamp(0., 24.).min(r.w.min(r.h) / 2.);
        let corner = Some((radius / r.w.min(r.h).max(0.01) * 100_000.).round() as u32);
        let borders = self.table.props.borders.unwrap_or_default();
        let border = borders.top.filter(|b| b.is_visible());
        out.push(Draw::Shape {
            rect: r,
            kind: ShapeKind::RoundedRectangle,
            fill: self.table.props.shading,
            stroke: border.and_then(|b| b.color),
            stroke_width: border.map_or(0., |b| b.width.clamp(0., 6.)),
            dash: Vec::new(),
            effects: Default::default(),
            corner,
        });
        if let Some(media) = &self.table.props.background_media {
            let alpha = self.table.props.background_alpha.filter(|v| v.is_finite()).unwrap_or(1.).clamp(0., 1.);
            out.push(Draw::Image {
                rect: r,
                media: media.clone(),
                crop: self.table.props.background_crop.unwrap_or([0.; 4]),
                alpha,
                alt: String::new(),
            });
        }
        // Keep the illustration vivid at the left while guaranteeing quiet,
        // bright paper beneath the editable information. Vector fills share the
        // same alpha in the editor, PDF and print renderers.
        if let Some(alpha) = self.table.props.background_wash.filter(|a| a.is_finite() && *a > 0.) {
            if let Some(cell) = self.cells.get(1) {
                let end = (cell.x + 2.).clamp(r.x, r.right());
                let start = (end - 32.).max(r.x);
                // Nested translucent fills avoid anti-aliased seams between strips.
                let limit = alpha.clamp(0., 1.);
                let mut previous = 0.;
                for band in 0..=16 {
                    let target = limit * ((band as f32 + 0.5) / 16.).min(1.);
                    let step = ((target - previous) / (1. - previous).max(0.001)).clamp(0., 1.);
                    let x = start + band as f32 * (end - start) / 16.;
                    out.push(Draw::Fill {
                        rect: Rect::new(x, r.y, (r.right() - x).max(0.), r.h),
                        color: wordcraft_doc::props::Rgb::WHITE,
                        alpha: step,
                        text_bg: false,
                    });
                    previous = target;
                }
            }
        }
        if let Some(accent) = borders.left.filter(|b| b.is_visible() && b.width > border.map_or(0., |b| b.width) + 0.5) {
            let inset = radius.max(8.).min(r.h / 3.);
            out.push(Draw::Shape {
                rect: Rect::new(r.x + 0.7, r.y + inset, accent.width.clamp(1., 4.), (r.h - 2. * inset).max(0.)),
                kind: ShapeKind::RoundedRectangle,
                fill: accent.color,
                stroke: None,
                stroke_width: 0.,
                dash: Vec::new(),
                effects: Default::default(),
                corner: Some(50_000),
            });
        }
    }
}
