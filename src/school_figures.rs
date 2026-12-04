//! Structured, editable school figures. Coordinates stay vectorial in PDF/ODT.
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use wordcraft_doc::{
    InlineObject, Pos,
    graphic::{Graphic, GraphicItem, GraphicKind, PathSeg, TextAlign},
    para::ShapeKind,
    props::Rgb,
};
use wordcraft_engine::{Selection, Session};
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Kind {
    NumberLine,
    FractionBar,
    FractionDisk,
    Probability,
    Circuit,
    Protractor,
    Square,
    Net,
    Transform,
}
impl Kind {
    pub const ALL: [Kind; 9] = [
        Self::NumberLine,
        Self::FractionBar,
        Self::FractionDisk,
        Self::Probability,
        Self::Circuit,
        Self::Protractor,
        Self::Square,
        Self::Net,
        Self::Transform,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Self::NumberLine => "Droite graduée",
            Self::FractionBar => "Fraction en barres",
            Self::FractionDisk => "Fraction en disque",
            Self::Probability => "Arbre de probabilités",
            Self::Circuit => "Circuit électrique",
            Self::Protractor => "Rapporteur",
            Self::Square => "Équerre",
            Self::Net => "Patron de solide",
            Self::Transform => "Transformations",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::NumberLine => "lab-number-line",
            Self::FractionBar | Self::FractionDisk => "lab-fractions",
            Self::Probability => "lab-tree",
            Self::Circuit => "lab-circuit",
            Self::Protractor | Self::Square => "lab-instruments",
            Self::Net => "lab-net",
            Self::Transform => "lab-transform",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Model {
    pub version: u8,
    pub kind: Kind,
    pub width_cm: f32,
    pub count: u8,
    pub filled: u8,
    pub start: f32,
    pub step: f32,
    pub angle: f32,
    pub variant: u8,
    pub labels: Vec<String>,
    pub points: Vec<[f32; 2]>,
    pub components: Vec<u8>,
}
impl Default for Model {
    fn default() -> Self {
        Self::new(Kind::NumberLine)
    }
}
impl Model {
    pub fn new(kind: Kind) -> Self {
        Self {
            version: 1,
            kind,
            width_cm: 14.,
            count: 8,
            filled: 3,
            start: 0.,
            step: 1.,
            angle: 45.,
            variant: 0,
            labels: match kind {
                Kind::Probability => [
                    "A", "Non A", "B", "Non B", "B", "Non B", "p(A)", "p(non A)", "…", "…", "…",
                    "…",
                ]
                .map(String::from)
                .to_vec(),
                _ => vec!["A".into(), "B".into(), "C".into()],
            },
            points: vec![[170., 215.], [285., 215.], [210., 120.]],
            components: vec![0, 3],
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        let minimum = if self.kind == Kind::Probability {
            12
        } else if self.kind == Kind::Transform {
            self.points.len()
        } else {
            1
        };
        if self.labels.len() < minimum
            || self.version != 1
            || !(1..=20).contains(&self.count)
            || self.filled > self.count
            || !(3. ..=24.).contains(&self.width_cm)
            || ![self.start, self.step, self.angle]
                .iter()
                .all(|n| n.is_finite() && n.abs() <= 10000.)
            || (self.kind == Kind::NumberLine && self.step <= 0.)
            || self.variant > 3
            || self.labels.len() > 20
            || self.labels.iter().any(|s| s.chars().count() > 45)
            || !(3..=6).contains(&self.points.len())
            || self
                .points
                .iter()
                .flatten()
                .any(|v| !v.is_finite() || *v < 0. || *v > 600.)
            || self.components.len() > 8
            || self.components.iter().any(|c| *c > 4)
        {
            return Err("Vérifie les nombres et les libellés du schéma.".into());
        }
        Ok(())
    }
    pub fn graphic(&self) -> Result<Graphic, String> {
        self.render(false)
    }
    /// Editing keeps the source handles available while an invalid transform is corrected.
    pub fn preview(&self) -> Result<Graphic, String> {
        self.render(true)
    }
    fn render(&self, editing: bool) -> Result<Graphic, String> {
        self.validate()?;
        let mut b = Builder(Vec::new());
        let blue = Rgb(35, 93, 180);
        let ink = Rgb(31, 49, 75);
        let light = Rgb(222, 234, 250);
        let label = |i: usize| self.labels.get(i).cloned().unwrap_or_default();
        match self.kind {
            Kind::NumberLine => {
                b.line([45., 160.], [555., 160.], ink, 1.5);
                b.line([555., 160.], [546., 155.], ink, 1.5);
                b.line([555., 160.], [546., 165.], ink, 1.5);
                for i in 0..=self.count {
                    let x = 50. + i as f32 * 480. / self.count as f32;
                    b.line([x, 153.], [x, 167.], ink, 1.);
                    if i % self.count.div_ceil(8) == 0 || i == self.count {
                        b.text(
                            [x - 28., 177., 56., 22.],
                            &num(self.start + i as f32 * self.step),
                            12.,
                            ink,
                        );
                    }
                }
                let x = 50. + self.filled as f32 * 480. / self.count as f32;
                b.ellipse([x - 5., 155., 10., 10.], Some(blue), blue);
                b.text([x - 24., 122., 48., 25.], &label(0), 15., blue);
            }
            Kind::FractionBar => {
                for i in 0..self.count {
                    b.rect(
                        [
                            40. + i as f32 * 520. / self.count as f32,
                            115.,
                            520. / self.count as f32,
                            76.,
                        ],
                        if i < self.filled { Some(light) } else { None },
                        blue,
                    );
                }
                b.text(
                    [180., 220., 240., 32.],
                    &format!("{} / {}", self.filled, self.count),
                    20.,
                    ink,
                );
            }
            Kind::FractionDisk => {
                for i in 0..self.count {
                    let a = i as f32 * std::f32::consts::TAU / self.count as f32
                        - std::f32::consts::FRAC_PI_2;
                    let z = (i + 1) as f32 * std::f32::consts::TAU / self.count as f32
                        - std::f32::consts::FRAC_PI_2;
                    let mut pts = vec![[300., 155.]];
                    for j in 0..=32 {
                        let t = a + (z - a) * j as f32 / 32.;
                        pts.push([300. + 100. * t.cos(), 155. + 100. * t.sin()]);
                    }
                    b.poly(&pts, if i < self.filled { Some(light) } else { None }, blue);
                }
                b.text(
                    [210., 270., 180., 24.],
                    &format!("{} / {}", self.filled, self.count),
                    18.,
                    ink,
                );
            }
            Kind::Probability => {
                let nodes = [
                    [60., 160.],
                    [230., 85.],
                    [230., 235.],
                    [470., 42.],
                    [470., 118.],
                    [470., 202.],
                    [470., 278.],
                ];
                for (i, (from, to)) in [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)]
                    .iter()
                    .enumerate()
                {
                    let a = nodes[*from];
                    let z = nodes[*to];
                    b.line(a, z, blue, 1.5);
                    b.text(
                        [
                            (a[0] + z[0]) / 2. - 58.,
                            (a[1] + z[1]) / 2. + if z[1] < a[1] { -40. } else { 7. },
                            116.,
                            21.,
                        ],
                        &label(i + 6),
                        11.,
                        ink,
                    );
                    let rect = if *to < 3 {
                        [
                            z[0] - 50.,
                            z[1] + if z[1] < a[1] { -48. } else { 9. },
                            60.,
                            22.,
                        ]
                    } else {
                        [z[0] + 10., z[1] - 15., 100., 22.]
                    };
                    b.text(rect, &label(i), 12., ink);
                }
            }
            Kind::Circuit => {
                if self.variant == 1 && self.components.len() > 3 {
                    return Err("En dérivation : conserve au plus trois branches.".into());
                }
                b.line([70., 75.], [70., 240.], ink, 1.8);
                b.line([530., 75.], [530., 240.], ink, 1.8);
                b.line([70., 240.], [288., 240.], ink, 1.8);
                b.line([312., 240.], [530., 240.], ink, 1.8);
                b.line([288., 222.], [288., 258.], ink, 2.);
                b.line([310., 230.], [310., 250.], ink, 2.);
                b.text([245., 263., 110., 22.], "Générateur", 11., ink);
                if self.components.is_empty() {
                    b.line([70., 75.], [530., 75.], ink, 1.8);
                }
                for (i, c) in self.components.iter().enumerate() {
                    let (x, y, left, right) = if self.variant == 1 {
                        (
                            300.,
                            75. + i as f32 * 130.
                                / (self.components.len().saturating_sub(1)).max(1) as f32,
                            70.,
                            530.,
                        )
                    } else {
                        (
                            70. + (i as f32 + 0.5) * 460. / self.components.len() as f32,
                            75.,
                            70. + i as f32 * 460. / self.components.len() as f32,
                            70. + (i + 1) as f32 * 460. / self.components.len() as f32,
                        )
                    };
                    b.line([left, y], [x - 23., y], ink, 1.8);
                    b.line([x + 23., y], [right, y], ink, 1.8);
                    match c {
                        0 => {
                            b.ellipse([x - 22., y - 22., 44., 44.], None, ink);
                            b.line([x - 15., y - 15.], [x + 15., y + 15.], ink, 1.);
                            b.line([x - 15., y + 15.], [x + 15., y - 15.], ink, 1.);
                        }
                        1 => b.rect([x - 22., y - 13., 44., 26.], None, ink),
                        2 => {
                            b.ellipse([x - 22., y - 22., 44., 44.], None, ink);
                            b.text([x - 17., y - 13., 34., 24.], "M", 18., ink);
                        }
                        3 => b.line([x - 23., y], [x + 15., y - 23.], ink, 1.8),
                        _ => b.line([x - 23., y], [x + 23., y], ink, 1.8),
                    }
                }
            }
            Kind::Protractor => {
                let center = [300., 265.];
                let pts = (0..=180)
                    .map(|i| {
                        let a = (i as f32).to_radians();
                        [center[0] + 215. * a.cos(), center[1] - 215. * a.sin()]
                    })
                    .collect::<Vec<_>>();
                b.poly(&pts, Some(Rgb(243, 248, 254)), blue);
                for d in (0..=180).step_by(5) {
                    let a = (d as f32).to_radians();
                    let inner = if d % 10 == 0 { 198. } else { 206. };
                    b.line(
                        [300. + inner * a.cos(), 265. - inner * a.sin()],
                        [300. + 215. * a.cos(), 265. - 215. * a.sin()],
                        blue,
                        0.8,
                    );
                    if d % 10 == 0 {
                        b.text(
                            [
                                300. + 179. * a.cos() - 15.,
                                265. - 179. * a.sin() - 7.,
                                30.,
                                18.,
                            ],
                            &d.to_string(),
                            9.,
                            ink,
                        );
                    }
                }
                let a = self.angle.to_radians();
                b.line(center, [515., 265.], Rgb(189, 52, 80), 2.);
                b.line(
                    center,
                    [300. + 190. * a.cos(), 265. - 190. * a.sin()],
                    Rgb(189, 52, 80),
                    2.,
                );
                b.text(
                    [240., 280., 120., 24.],
                    &format!("{}°", num(self.angle)),
                    15.,
                    ink,
                );
            }
            Kind::Square => {
                b.poly(
                    &[[115., 260.], [115., 55.], [485., 260.]],
                    Some(Rgb(239, 247, 252)),
                    blue,
                );
                b.line([115., 245.], [130., 245.], ink, 1.);
                b.line([130., 245.], [130., 260.], ink, 1.);
                for i in 0..=35 {
                    let x = 120. + i as f32 * 10.;
                    b.line(
                        [x, 260.],
                        [x, if i % 5 == 0 { 247. } else { 253. }],
                        blue,
                        0.8,
                    );
                }
                b.text([180., 282., 240., 22.], "Équerre · angle droit", 13., ink);
            }
            Kind::Net => {
                let (w, h, z) = if self.variant == 0 {
                    (65., 65., 65.)
                } else {
                    (80., 45., 90.)
                };
                let xs = [60., 60. + w, 60. + w + h, 60. + 2. * w + h];
                let widths = [w, h, w, h];
                for i in 0..4 {
                    b.rect([xs[i], 110., widths[i], z], Some(light), blue);
                }
                b.rect([60., 110. - h, w, h], None, blue);
                b.rect([60., 110. + z, w, h], None, blue);
                b.text(
                    [270., 38., 260., 26.],
                    if self.variant == 0 {
                        "Cube · six faces carrées"
                    } else {
                        "Pavé droit · six faces"
                    },
                    14.,
                    ink,
                );
                b.text(
                    [240., 270., 290., 22.],
                    "Plier le long des arêtes communes",
                    12.,
                    ink,
                );
            }
            Kind::Transform => {
                let src = self.points.clone();
                let dst = src
                    .iter()
                    .map(|p| match self.variant {
                        0 => [600. - p[0], p[1]],
                        1 => [600. - p[0], 320. - p[1]],
                        2 => [p[0] + self.start, p[1] - self.step],
                        _ => {
                            let a = self.angle.to_radians();
                            let (x, y) = (p[0] - 300., p[1] - 160.);
                            [
                                300. + x * a.cos() + y * a.sin(),
                                160. - x * a.sin() + y * a.cos(),
                            ]
                        }
                    })
                    .collect::<Vec<_>>();
                if !editing
                    && (dst.iter().flatten().any(|v| !v.is_finite())
                        || dst
                            .iter()
                            .any(|p| p[0] < 20. || p[0] > 580. || p[1] < 30. || p[1] > 290.))
                {
                    return Err("La figure transformée dépasse : rapproche les points du centre ou réduis le déplacement.".into());
                }
                if self.variant == 1 || self.variant == 3 {
                    b.ellipse([297., 157., 6., 6.], Some(ink), ink);
                    b.text([305., 158., 30., 20.], "O", 12., ink);
                }
                if self.variant == 0 {
                    b.line([300., 20.], [300., 300.], Rgb(160, 160, 160), 1.);
                }
                b.poly(&src, None, Rgb(106, 117, 133));
                b.poly(&dst, Some(light), blue);
                let label_rect = |points: &[[f32; 2]], i: usize| {
                    let c = points.iter().fold([0., 0.], |c, p| {
                        [
                            c[0] + p[0] / points.len() as f32,
                            c[1] + p[1] / points.len() as f32,
                        ]
                    });
                    let p = points[i];
                    let dx = p[0] - c[0];
                    let dy = p[1] - c[1];
                    let factor = 600. / (self.width_cm * 72. / 2.54);
                    let (ox, oy) = if dy.abs() > dx.abs() * 0.4 {
                        (0., dy.signum() * 14. * factor)
                    } else {
                        (dx.signum() * 14. * factor, 0.)
                    };
                    [p[0] + ox - 20., p[1] + oy - 10. * factor, 40., 20.]
                };
                for (i, _) in src.iter().enumerate() {
                    b.text(label_rect(&src, i), &label(i), 12., ink);
                }
                for (i, _) in dst.iter().enumerate() {
                    b.text(label_rect(&dst, i), &format!("{}′", label(i)), 12., blue);
                }
            }
        }
        // Preserve school-readable point sizes when the vector canvas is fitted to the page.
        let factor = 600. / (self.width_cm * 72. / 2.54);
        for item in &mut b.0 {
            if let GraphicItem::Text { size, rect, .. } = item {
                let center = rect[0] + rect[2] / 2.;
                let height = rect[3];
                *size *= factor;
                rect[2] = (rect[2] * factor).min(584.);
                rect[0] = (center - rect[2] / 2.).clamp(8., 592. - rect[2]);
                rect[3] = height * factor;
                rect[1] = rect[1].clamp(8., (312. - rect[3]).max(8.));
            }
        }
        if self.kind == Kind::Probability {
            let mut texts = Vec::new();
            b.0.retain(|item| {
                if matches!(item, GraphicItem::Text { .. }) {
                    texts.push(item.clone());
                    false
                } else {
                    true
                }
            });
            b.0.extend(texts);
        }
        Ok(Graphic {
            kind: GraphicKind::Diagram,
            w: 600.,
            h: 320.,
            items: b.0,
            app_data: Some(format!(
                "Ecrinator.SchoolFigure.v1:{}",
                serde_json::to_string(self).map_err(|e| e.to_string())?
            )),
            ..Default::default()
        })
    }
}
pub fn num(v: f32) -> String {
    format!("{v:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .replace('.', ",")
}
struct Builder(Vec<GraphicItem>);
impl Builder {
    fn line(&mut self, a: [f32; 2], b: [f32; 2], c: Rgb, w: f32) {
        self.0.push(GraphicItem::Path {
            segs: vec![PathSeg::Move(a[0], a[1]), PathSeg::Line(b[0], b[1])],
            fill: None,
            stroke: Some(c),
            stroke_width: w,
        });
    }
    fn poly(&mut self, p: &[[f32; 2]], fill: Option<Rgb>, c: Rgb) {
        let mut segs = vec![PathSeg::Move(p[0][0], p[0][1])];
        segs.extend(p[1..].iter().map(|p| PathSeg::Line(p[0], p[1])));
        segs.push(PathSeg::Close);
        self.0.push(GraphicItem::Path {
            segs,
            fill,
            stroke: Some(c),
            stroke_width: 1.2,
        });
    }
    fn rect(&mut self, rect: [f32; 4], fill: Option<Rgb>, c: Rgb) {
        self.0.push(GraphicItem::Shape {
            rect,
            kind: ShapeKind::Rectangle,
            fill,
            stroke: Some(c),
            stroke_width: 1.,
        });
    }
    fn ellipse(&mut self, rect: [f32; 4], fill: Option<Rgb>, c: Rgb) {
        self.0.push(GraphicItem::Shape {
            rect,
            kind: ShapeKind::Ellipse,
            fill,
            stroke: Some(c),
            stroke_width: 1.2,
        });
    }
    fn text(&mut self, rect: [f32; 4], text: &str, size: f32, color: Rgb) {
        self.0.push(GraphicItem::Text {
            rect,
            text: text.into(),
            size,
            color,
            bold: false,
            align: TextAlign::Center,
            font: Some("Arial".into()),
        });
    }
}
pub fn model(o: &InlineObject) -> Option<Model> {
    let InlineObject::Graphic { graphic, .. } = o else {
        return None;
    };
    let data = graphic
        .app_data
        .as_deref()?
        .strip_prefix("Ecrinator.SchoolFigure.v1:")?;
    if data.len() > 64000 {
        return None;
    }
    let m: Model = serde_json::from_str(data).ok()?;
    m.validate().ok()?;
    Some(m)
}
pub fn selected(s: &Session) -> Option<(Pos, Model)> {
    for at in [&s.sel.anchor, &s.sel.focus] {
        for off in [Some(at.off), at.off.checked_sub(3)].into_iter().flatten() {
            let p = Pos { off, ..at.clone() };
            if let Some(o) = s.doc.para_at(&p).and_then(|p| p.object_at(off)) {
                if let Some(mut m) = model(o) {
                    if let InlineObject::Graphic { w, .. } = o {
                        m.width_cm = (*w * 2.54 / 72.).clamp(3., 24.);
                    }
                    return Some((p, m));
                }
            }
        }
    }
    None
}
pub fn apply(s: &mut Session, m: &Model) -> Result<(), String> {
    m.validate()?;
    let mut actual = m.clone();
    actual.width_cm = actual
        .width_cm
        .min(s.doc.last_section.text_width() * 2.54 / 72.);
    let m = &actual;
    let graphic = m.graphic()?;
    crate::core::ensure_writing_selection(s)?;
    let width = (m.width_cm * 72. / 2.54).min(s.doc.last_section.text_width());
    let old = selected(s);
    let float = old
        .as_ref()
        .and_then(|(at, _)| s.doc.para_at(at)?.object_at(at.off))
        .and_then(|o| {
            if let InlineObject::Graphic { float, .. } = o {
                Some(float.clone())
            } else {
                None
            }
        })
        .unwrap_or_default();
    let obj = InlineObject::Graphic {
        w: width,
        h: width * 320. / 600.,
        graphic: Arc::new(graphic),
        alt: m.kind.title().into(),
        float,
    };
    let before = s.edit_snapshot();
    s.checkpoint(m.kind.title());
    let result = (|| {
        if let Some((at, _)) = old {
            let p = s
                .doc
                .para_mut(at.story, &at.path)
                .map_err(|e| e.to_string())?;
            *p.object_at_mut(at.off).ok_or("Schéma introuvable")? = obj;
            p.touch();
            s.sel = Selection {
                anchor: at.clone(),
                focus: Pos {
                    off: at.off + 3,
                    ..at
                },
            };
        } else {
            let at = s.sel.focus.clone();
            let end = s
                .doc
                .insert_object(&at, obj, &s.typing_props())
                .map_err(|e| e.to_string())?;
            s.sel = Selection {
                anchor: at,
                focus: end,
            };
        }
        s.touch();
        s.relayout();
        Ok(())
    })();
    if result.is_err() {
        s.restore(before);
    }
    result
}
