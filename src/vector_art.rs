//! Small, bounded bridge between the application's SVG artwork and native vectors.
use wordcraft_doc::{
    graphic::{Graphic, GraphicItem, GraphicKind, PathSeg, TextAlign},
    para::ShapeKind,
    props::Rgb,
};
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn colour(c: Option<Rgb>) -> String {
    c.map(|c| format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2))
        .unwrap_or_else(|| "none".into())
}
pub fn svg(g: &Graphic) -> Result<String, String> {
    if !g.w.is_finite() || !g.h.is_finite() || g.w <= 0. || g.h <= 0. || g.items.len() > 50_000 {
        return Err("Dessin vectoriel invalide".into());
    }
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}pt" height="{}pt" viewBox="0 0 {} {}">"#,
        g.w, g.h, g.w, g.h
    );
    for item in &g.items {
        match item {
            GraphicItem::Path {
                segs,
                fill,
                stroke,
                stroke_width,
            } => {
                let mut d = String::new();
                for s in segs {
                    d.push_str(&match s {
                        PathSeg::Move(x, y) => format!("M{x} {y}"),
                        PathSeg::Line(x, y) => format!("L{x} {y}"),
                        PathSeg::Cubic(a, b, c, d, x, y) => format!("C{a} {b} {c} {d} {x} {y}"),
                        PathSeg::Close => "Z".into(),
                    });
                }
                out.push_str(&format!(r#"<path d="{d}" fill="{}" stroke="{}" stroke-width="{stroke_width}" stroke-linejoin="round"/>"#,colour(*fill),colour(*stroke)));
            }
            GraphicItem::Shape {
                rect: [x, y, w, h],
                kind,
                fill,
                stroke,
                stroke_width,
            } => {
                let attrs = format!(
                    r#"fill="{}" stroke="{}" stroke-width="{stroke_width}""#,
                    colour(*fill),
                    colour(*stroke)
                );
                if *kind == ShapeKind::Ellipse {
                    out.push_str(&format!(
                        r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" {attrs}/>"#,
                        x + w / 2.,
                        y + h / 2.,
                        w / 2.,
                        h / 2.
                    ));
                } else {
                    out.push_str(&format!(
                        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{}" {attrs}/>"#,
                        if *kind == ShapeKind::RoundedRectangle {
                            7.
                        } else {
                            0.
                        }
                    ));
                }
            }
            GraphicItem::Text {
                rect: [x, y, w, h],
                text,
                size,
                color,
                bold,
                align,
                font,
            } => {
                let (x, anchor) = match align {
                    TextAlign::Left => (*x, "start"),
                    TextAlign::Center => (x + w / 2., "middle"),
                    TextAlign::Right => (x + w, "end"),
                };
                out.push_str(&format!(r#"<text x="{x}" y="{}" dominant-baseline="central" text-anchor="{anchor}" font-family="{}" font-size="{size}" font-weight="{}" fill="{}">{}</text>"#,y+h/2.,esc(font.as_deref().unwrap_or("Arial")),if *bold{"bold"}else{"normal"},colour(Some(*color)),esc(text)));
            }
            GraphicItem::Image { .. } => {
                return Err("Ce dessin contient une image matricielle.".into());
            }
        }
    }
    out.push_str("</svg>");
    if out.len() > 8_000_000 {
        return Err("Dessin vectoriel trop volumineux".into());
    }
    Ok(out)
}
pub fn from_svg(svg: &str) -> Result<Graphic, String> {
    if svg.len() > 4_000_000 {
        return Err("Illustration SVG trop volumineuse".into());
    }
    let mut opt = resvg::usvg::Options::default();
    let fonts = opt.fontdb_mut();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into());
    for name in ["arial.ttf", "arialbd.ttf"] {
        if let Ok(data) = std::fs::read(std::path::Path::new(&windir).join("Fonts").join(name)) {
            fonts.load_font_data(data);
        }
    }
    let tree = resvg::usvg::Tree::from_str(svg, &opt).map_err(|e| e.to_string())?;
    let mut items = Vec::new();
    fn paint(p: &resvg::usvg::Paint) -> Result<Rgb, String> {
        match p {
            resvg::usvg::Paint::Color(c) => Ok(Rgb(c.red, c.green, c.blue)),
            _ => Err("Dégradé non pris en charge par cette illustration".into()),
        }
    }
    fn walk(
        group: &resvg::usvg::Group,
        parent: resvg::tiny_skia::Transform,
        items: &mut Vec<GraphicItem>,
        depth: usize,
    ) -> Result<(), String> {
        if depth > 32 || items.len() > 50_000 {
            return Err("Illustration trop complexe".into());
        }
        let transform = parent.pre_concat(group.transform());
        for node in group.children() {
            match node {
                resvg::usvg::Node::Group(g) => walk(g, transform, items, depth + 1)?,
                resvg::usvg::Node::Text(t) => walk(t.flattened(), transform, items, depth + 1)?,
                resvg::usvg::Node::Image(_) => {
                    return Err("Image matricielle dans l’illustration SVG".into());
                }
                resvg::usvg::Node::Path(p) => {
                    let tf = transform;
                    let map = |mut point: resvg::tiny_skia::Point| {
                        tf.map_point(&mut point);
                        (point.x, point.y)
                    };
                    let mut segments = Vec::new();
                    let mut current = (0., 0.);
                    for seg in p.data().segments() {
                        use resvg::tiny_skia::PathSegment as S;
                        match seg {
                            S::MoveTo(a) => {
                                let (x, y) = map(a);
                                segments.push(PathSeg::Move(x, y));
                                current = (x, y);
                            }
                            S::LineTo(a) => {
                                let (x, y) = map(a);
                                segments.push(PathSeg::Line(x, y));
                                current = (x, y);
                            }
                            S::CubicTo(a, b, c) => {
                                let (a, b, c) = (map(a), map(b), map(c));
                                segments.push(PathSeg::Cubic(a.0, a.1, b.0, b.1, c.0, c.1));
                                current = c;
                            }
                            S::QuadTo(a, b) => {
                                let (q, end) = (map(a), map(b));
                                segments.push(PathSeg::Cubic(
                                    current.0 + (q.0 - current.0) * 2. / 3.,
                                    current.1 + (q.1 - current.1) * 2. / 3.,
                                    end.0 + (q.0 - end.0) * 2. / 3.,
                                    end.1 + (q.1 - end.1) * 2. / 3.,
                                    end.0,
                                    end.1,
                                ));
                                current = end;
                            }
                            S::Close => segments.push(PathSeg::Close),
                        }
                    }
                    let fill = p.fill().map(|f| paint(f.paint())).transpose()?;
                    let stroke = p.stroke().map(|s| paint(s.paint())).transpose()?;
                    let scale = (tf.sx * tf.sy - tf.kx * tf.ky).abs().sqrt();
                    let stroke_width = p.stroke().map(|s| s.width().get() * scale).unwrap_or(0.);
                    items.push(GraphicItem::Path {
                        segs: segments,
                        fill,
                        stroke,
                        stroke_width,
                    });
                }
            }
        }
        Ok(())
    }
    walk(
        tree.root(),
        resvg::tiny_skia::Transform::identity(),
        &mut items,
        0,
    )?;
    Ok(Graphic {
        kind: GraphicKind::Diagram,
        w: tree.size().width(),
        h: tree.size().height(),
        items,
        ..Default::default()
    })
}
pub fn raster(svg: &str, max_width: u32) -> Result<Vec<u8>, String> {
    let mut opt = resvg::usvg::Options::default();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into());
    for name in ["arial.ttf", "arialbd.ttf"] {
        if let Ok(data) = std::fs::read(std::path::Path::new(&windir).join("Fonts").join(name)) {
            opt.fontdb_mut().load_font_data(data);
        }
    }
    let tree = resvg::usvg::Tree::from_str(svg, &opt).map_err(|e| e.to_string())?;
    let w = max_width.clamp(100, 1600);
    let scale = w as f32 / tree.size().width();
    let h = (tree.size().height() * scale).round().max(1.) as u32;
    if u64::from(w) * u64::from(h) > 8_000_000 {
        return Err("Aperçu trop grand".into());
    }
    let mut pix = resvg::tiny_skia::Pixmap::new(w, h).ok_or("Aperçu invalide")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pix.as_mut(),
    );
    pix.encode_png().map_err(|e| e.to_string())
}
