//! Editable local mind maps and block diagrams, rendered as native vectors.
use serde::{Deserialize, Serialize};
use wordcraft_doc::{
    InlineObject, Pos,
    graphic::{Graphic, GraphicItem, GraphicKind, PathSeg, TextAlign},
    para::ShapeKind,
    props::Rgb,
};
use wordcraft_engine::{Selection, Session};
pub const COLORS: [[u8; 3]; 8] = [
    [40, 99, 206],
    [0, 130, 100],
    [147, 65, 184],
    [195, 89, 24],
    [186, 45, 81],
    [18, 124, 147],
    [91, 105, 53],
    [68, 83, 110],
];
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: u32,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub color: usize,
    pub shape: u8,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    pub from: u32,
    pub to: u32,
    pub arrow: bool,
    #[serde(default)] pub label:String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Diagram {
    pub version: u32,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub width_cm: f32,
}
impl Default for Diagram {
    fn default() -> Self {
        Self {
            version: 1,
            width_cm: 14.,
            nodes: vec![
                Node {
                    id: 1,
                    text: "Mon idée centrale".into(),
                    x: 300.,
                    y: 180.,
                    color: 0,
                    shape: 0,
                },
                Node {
                    id: 2,
                    text: "Première idée".into(),
                    x: 100.,
                    y: 75.,
                    color: 1,
                    shape: 0,
                },
                Node {
                    id: 3,
                    text: "Deuxième idée".into(),
                    x: 500.,
                    y: 75.,
                    color: 2,
                    shape: 0,
                },
                Node {
                    id: 4,
                    text: "Un exemple".into(),
                    x: 100.,
                    y: 285.,
                    color: 3,
                    shape: 0,
                },
            ],
            edges: vec![
                Edge {
                    from: 1,
                    to: 2,
                    arrow: false, label: String::new(),
                },
                Edge {
                    from: 1,
                    to: 3,
                    arrow: false, label: String::new(),
                },
                Edge {
                    from: 1,
                    to: 4,
                    arrow: false, label: String::new(),
                },
            ],
        }
    }
}
impl Diagram {
    pub fn node_height(&self)->f32{if self.edges.iter().any(|e|e.arrow){60.}else{80.}}
    pub fn flow() -> Self {
        Self {
            version: 1,
            width_cm: 12.,
            nodes: vec![
                Node {
                    id: 1,
                    text: "Début".into(),
                    x: 300.,
                    y: 40.,
                    color: 1,
                    shape: 1,
                },
                Node {
                    id: 2,
                    text: "Lire A".into(),
                    x: 300.,
                    y: 125.,
                    color: 0,
                    shape: 3,
                },
                Node {
                    id: 3,
                    text: "Afficher A".into(),
                    x: 300.,
                    y: 220.,
                    color: 0,
                    shape: 3,
                },
                Node {
                    id: 4,
                    text: "Fin".into(),
                    x: 300.,
                    y: 320.,
                    color: 1,
                    shape: 1,
                },
            ],
            edges: vec![
                Edge {
                    from: 1,
                    to: 2,
                    arrow: true, label: String::new(),
                },
                Edge {
                    from: 2,
                    to: 3,
                    arrow: true, label: String::new(),
                },
                Edge {
                    from: 3,
                    to: 4,
                    arrow: true, label: String::new(),
                },
            ],
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || self.nodes.is_empty()
            || self.nodes.len() > 32
            || self.edges.len() > 64
            || !self.width_cm.is_finite()
            || !(3. ..=24.).contains(&self.width_cm)
        {
            return Err("Schéma invalide ou trop grand (32 idées maximum).".into());
        }
        let mut ids = std::collections::BTreeSet::new();
        for n in &self.nodes {
            if !ids.insert(n.id)
                || n.text.chars().count() > 32
                || n.color >= 8
                || n.shape > 3
                || !n.x.is_finite()
                || !n.y.is_finite()
                || !(80. ..=520.).contains(&n.x)
                || !(40. ..=320.).contains(&n.y)
            {
                return Err("Une idée est invalide ou hors de la zone de dessin.".into());
            }
        }
        let mut edges = std::collections::BTreeSet::new();
        for e in &self.edges {
            if e.from == e.to
                || !ids.contains(&e.from)
                || !ids.contains(&e.to)
                || !edges.insert((e.from, e.to))
            {
                return Err("Lien de schéma invalide.".into());
            }
        }
        Ok(())
    }
    pub fn add(&mut self, parent: usize) -> Result<usize, String> {
        if self.nodes.len() >= 32 {
            return Err("32 idées maximum".into());
        }
        let p = self.nodes.get(parent).ok_or("Choisis une idée")?.clone();
        let id = self
            .nodes
            .iter()
            .map(|n| n.id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("Identifiant invalide")?;
        self.nodes.push(Node {
            id,
            text: "Nouvelle idée".into(),
            x: (p.x + 150.).clamp(80., 520.),
            y: (p.y + 75.).clamp(40., 320.),
            color: (p.color + 1) % 8,
            shape: 0,
        });
        self.edges.push(Edge {
            from: p.id,
            to: id,
            arrow: false, label: String::new(),
        });
        Ok(self.nodes.len() - 1)
    }
    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if self.nodes.len() <= 1 {
            return Err("Garde au moins une idée".into());
        }
        let id = self.nodes.get(index).ok_or("Idée introuvable")?.id;
        self.nodes.remove(index);
        self.edges.retain(|e| e.from != id && e.to != id);
        Ok(())
    }
    pub fn graphic(&self) -> Result<Graphic, String> {
        self.validate()?;
        let mut items = vec![];
        for e in &self.edges {
            let a = self
                .nodes
                .iter()
                .find(|n| n.id == e.from)
                .ok_or("Lien invalide")?;
            let b = self
                .nodes
                .iter()
                .find(|n| n.id == e.to)
                .ok_or("Lien invalide")?;
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let factor = (dx.abs() / 80.).max(dy.abs() / (self.node_height()/2.)).max(1.);
            let (ex, ey) = (b.x - dx / factor, b.y - dy / factor);
            let rgb = COLORS[b.color];
            let color = Rgb(rgb[0], rgb[1], rgb[2]);
            if !e.label.trim().is_empty(){let x=(a.x+ex)/2.;let y=(a.y+ey)/2.;items.push(GraphicItem::Text{rect:[x-40.,y-24.,80.,20.],text:e.label.chars().take(16).collect(),size:16.,color,bold:true,align:TextAlign::Center,font:Some("Arial".into())});}
            items.push(GraphicItem::Path {
                segs: vec![
                    PathSeg::Move(a.x, a.y),
                    PathSeg::Cubic((a.x + ex) / 2., a.y, (a.x + ex) / 2., ey, ex, ey),
                ],
                fill: None,
                stroke: Some(color),
                stroke_width: 2.,
            });
            if e.arrow {
                let len = (dx * dx + dy * dy).sqrt().max(1.);
                let (ux, uy) = (dx / len, dy / len);
                items.push(GraphicItem::Path {
                    segs: vec![
                        PathSeg::Move(ex - ux * 9. - uy * 4., ey - uy * 9. + ux * 4.),
                        PathSeg::Line(ex, ey),
                        PathSeg::Line(ex - ux * 9. + uy * 4., ey - uy * 9. - ux * 4.),
                    ],
                    fill: None,
                    stroke: Some(color),
                    stroke_width: 2.,
                });
            }
        }
        for n in &self.nodes {
            let c = COLORS[n.color];
            let ink = Rgb(c[0], c[1], c[2]);
            let pale = Rgb(235 + c[0] / 16, 235 + c[1] / 16, 235 + c[2] / 16);
            let half=self.node_height()/2.;
            let rect = [n.x - 80., n.y - half, 160., half*2.];
            if n.shape==3{items.push(GraphicItem::Path{segs:vec![PathSeg::Move(n.x-60.,n.y-half),PathSeg::Line(n.x+80.,n.y-half),PathSeg::Line(n.x+60.,n.y+half),PathSeg::Line(n.x-80.,n.y+half),PathSeg::Close],fill:Some(pale),stroke:Some(ink),stroke_width:1.5});}
            else
            if n.shape == 2 {
                items.push(GraphicItem::Path {
                    segs: vec![
                        PathSeg::Move(n.x, n.y - 40.),
                        PathSeg::Line(n.x + 80., n.y),
                        PathSeg::Line(n.x, n.y + 40.),
                        PathSeg::Line(n.x - 80., n.y),
                        PathSeg::Close,
                    ],
                    fill: Some(pale),
                    stroke: Some(ink),
                    stroke_width: 1.5,
                });
            } else {
                items.push(GraphicItem::Shape {
                    rect,
                    kind: if n.shape == 1 {
                        ShapeKind::Ellipse
                    } else {
                        ShapeKind::RoundedRectangle
                    },
                    fill: Some(pale),
                    stroke: Some(ink),
                    stroke_width: 1.5,
                });
            }
            let mut lines = vec![];
            let mut line = String::new();
            let max=if n.shape==2{8}else{17};
            for word in n.text.split_whitespace() {
                let punctuation=word.chars().all(|c|"?!.:;,".contains(c));
                if !punctuation && !line.is_empty() && line.chars().count() + 1 + word.chars().count() > max {
                    lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                for ch in word.chars() {
                    if !punctuation && line.chars().count() >= max {
                        lines.push(std::mem::take(&mut line));
                    }
                    line.push(ch);
                }
            }
            if !line.is_empty() {
                lines.push(line);
            }
            let font_size=if n.shape==2&&n.text.chars().count()>16{12.}else{18.};
            let pitch = font_size+4.;
            let top = n.y - lines.len() as f32 * pitch / 2.;
            for (i, line) in lines.iter().enumerate() {
                items.push(GraphicItem::Text {
                    rect: [n.x - 72., top + i as f32 * pitch, 144., pitch],
                    text: line.clone(),
                    size: font_size,
                    color: Rgb(30, 49, 73),
                    bold: true,
                    align: TextAlign::Center,
                    font: Some("Arial".into()),
                });
            }
        }
        Ok(Graphic {
            kind: GraphicKind::Diagram,
            w: 600.,
            h: 360.,
            items,
            app_data: Some(format!(
                "Ecrinator.Diagram.v1:{}",
                serde_json::to_string(self).map_err(|e| e.to_string())?
            )),
            ..Default::default()
        })
    }
}
pub fn model(object: &InlineObject) -> Option<Diagram> {
    let InlineObject::Graphic { graphic, .. } = object else {
        return None;
    };
    let data = graphic
        .app_data
        .as_deref()?
        .strip_prefix("Ecrinator.Diagram.v1:")?;
    if data.len() > 64 * 1024 {
        return None;
    }
    let m: Diagram = serde_json::from_str(data).ok()?;
    m.validate().ok()?;
    Some(m)
}
pub fn selected(s: &Session) -> Option<(Pos, Diagram)> {
    for at in [&s.sel.anchor, &s.sel.focus] {
        for off in [Some(at.off), at.off.checked_sub(3)].into_iter().flatten() {
            let p = Pos { off, ..at.clone() };
            if let Some(object) = s.doc.para_at(&p).and_then(|p| p.object_at(off)) {
                if let Some(mut m) = model(object) {
                    if let InlineObject::Graphic { w, .. } = object {
                        m.width_cm = (*w * 2.54 / 72.).clamp(3., 24.);
                    }
                    return Some((p, m));
                }
            }
        }
    }
    None
}
pub fn apply(s: &mut Session, m: &Diagram) -> Result<(), String> {
    crate::core::ensure_writing_selection(s)?;
    let graphic = m.graphic()?;
    let width = (m.width_cm * 72. / 2.54).min(
        s.doc
            .sections()
            .first()
            .map(|(_, p)| p.text_width())
            .unwrap_or(468.),
    );
    let mut obj = InlineObject::Graphic {
        w: width,
        h: width * 0.6,
        graphic: std::sync::Arc::new(graphic),
        alt: format!(
            "Carte mentale : {}",
            m.nodes
                .iter()
                .map(|n| n.text.as_str())
                .collect::<Vec<_>>()
                .join(" ; ")
        ),
        float: Default::default(),
    };
    let old = selected(s);
    if let Some((at, _)) = &old {
        if let Some(InlineObject::Graphic { float, .. }) =
            s.doc.para_at(at).and_then(|p| p.object_at(at.off))
        {
            if let InlineObject::Graphic { float: f, .. } = &mut obj {
                *f = float.clone();
            }
        }
    }
    let before = s.edit_snapshot();
    s.checkpoint("Carte mentale");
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
