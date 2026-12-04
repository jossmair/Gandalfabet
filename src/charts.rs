//! School charts share one vector model for editing, PDF and ODT/SVG.
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use wordcraft_doc::{
    InlineObject, Pos,
    chart::{ChartSeries, ChartSpec, ChartType},
    graphic::{Graphic, GraphicItem, PathSeg, TextAlign},
    props::Rgb,
};
use wordcraft_engine::{Selection, Session};
const PREFIX: &str = "Écrinator.Graphique.v1:";
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Options {
    pub kind: u8,
    pub title: String,
    pub x_unit: String,
    pub y_unit: String,
    pub connect: bool,
    pub text_size: f32,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            kind: 0,
            title: "Résultats".into(),
            x_unit: String::new(),
            y_unit: String::new(),
            connect: false,
            text_size: 12.,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Model {
    pub labels: String,
    pub values: String,
    pub line: bool,
    pub options: Options,
}
pub fn data(labels: &str, values: &str) -> Result<(Vec<String>, Vec<f64>), String> {
    let cats = labels
        .split(';')
        .map(|s| s.trim().to_string())
        .collect::<Vec<_>>();
    let nums = values
        .split(';')
        .map(|s| {
            s.trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| "Écris une mesure dans chaque ligne.".to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    if cats.len() != nums.len()
        || cats.is_empty()
        || cats.len() > 12
        || cats.iter().any(|s| s.is_empty() || s.chars().count() > 40)
        || nums.iter().any(|v| !v.is_finite())
    {
        return Err("De 1 à 12 lignes, chacune avec une catégorie et une mesure.".into());
    }
    Ok((cats, nums))
}
pub fn graphic(model: &Model, theme: &[Rgb], w: f32) -> Result<Graphic, String> {
    let (cats, nums) = data(&model.labels, &model.values)?;
    let o = &model.options;
    if o.kind > 3
        || o.title.chars().count() > 80
        || o.x_unit.chars().count() > 30
        || o.y_unit.chars().count() > 30
        || !o.text_size.is_finite()
        || !(10. ..=24.).contains(&o.text_size)
    {
        return Err("Réglages du graphique invalides.".into());
    }
    let kind = match o.kind {
        2 => ChartType::Scatter,
        3 => ChartType::Pie,
        1 => ChartType::Line,
        _ if model.line => ChartType::Line,
        _ => ChartType::Column,
    };
    if kind == ChartType::Scatter
        && cats.iter().any(|v| {
            v.replace(',', ".")
                .parse::<f64>()
                .ok()
                .is_none_or(|v| !v.is_finite())
        })
    {
        return Err("En cartésien, les abscisses X doivent être des nombres.".into());
    }
    if kind == ChartType::Pie
        && (nums.iter().any(|v| *v < 0.)
            || nums.iter().sum::<f64>() <= 0.
            || !nums.iter().sum::<f64>().is_finite())
    {
        return Err("Le circulaire demande des valeurs positives et un total non nul.".into());
    }
    let pie_data=(cats.clone(),nums.clone());
    let cats = if kind == ChartType::Scatter {
        cats.iter().map(|s| s.replace(',', ".")).collect()
    } else {
        cats
    };
    let spec = ChartSpec {
        kind,
        categories: cats,
        series: vec![ChartSeries {
            name: if o.y_unit.is_empty() {
                "Mesures".into()
            } else {
                o.y_unit.clone()
            },
            values: nums.into_iter().map(Some).collect(),
        }],
        title: (!o.title.trim().is_empty()).then_some(o.title.clone()),
        legend: if kind == ChartType::Pie {
            Some(wordcraft_doc::chart::LegendPos::Bottom)
        } else {
            None
        },
        data_labels: kind == ChartType::Pie,
    };
    // Tick labels extend past the last axis coordinate. Reserve canvas space
    // so SVG readers do not clip the final label at the right edge.
    let mut g = wordcraft_engine::cmd::chart::chart_graphic(spec, theme, (w-20.).max(120.), 250.);
    g.w=w;
    g.h=274.;
    if kind==ChartType::Pie{school_pie(&mut g,&pie_data.0,&pie_data.1,o,w);g.app_data=Some(format!("{PREFIX}{}",serde_json::to_string(model).map_err(|e|e.to_string())?));return Ok(g);}
    if kind == ChartType::Scatter {
        let markers:Vec<_>=g.items.iter().filter_map(|item|match item {
            GraphicItem::Shape{rect,kind:wordcraft_doc::para::ShapeKind::Ellipse,fill:Some(c),..}
                if (rect[2]-6.).abs()<0.01 => Some((rect[0]+3.,rect[1]+3.,*c)),
            _=>None,
        }).collect();
        if o.connect && markers.len()>1 {
            let segs=markers.iter().enumerate().map(|(i,(x,y,_))|if i==0{PathSeg::Move(*x,*y)}else{PathSeg::Line(*x,*y)}).collect();
            g.items.push(GraphicItem::Path{segs,fill:None,stroke:Some(markers[0].2),stroke_width:1.5});
        }
        let accent = theme.get(4).copied().unwrap_or(Rgb(68, 114, 196));
        let mut points = Vec::new();
        for item in &g.items {
            if let GraphicItem::Path {
                segs,
                stroke: Some(c),
                ..
            } = item
            {
                if *c == accent {
                    for seg in segs {
                        if let PathSeg::Move(x, y) | PathSeg::Line(x, y) = seg {
                            points.push((*x, *y));
                        }
                    }
                }
            }
        }
        if !o.connect {
            g.items
                .retain(|item| !matches!(item,GraphicItem::Path{stroke:Some(c),..}if *c==accent));
        }
        for (x, y) in points {
            g.items.push(GraphicItem::Shape {
                rect: [x - 3., y - 3., 6., 6.],
                kind: wordcraft_doc::para::ShapeKind::Ellipse,
                fill: Some(accent),
                stroke: Some(Rgb(255, 255, 255)),
                stroke_width: 0.8,
            });
        }
    }
    if kind==ChartType::Pie && !o.y_unit.is_empty() {
        for item in &mut g.items {
            if let GraphicItem::Text{text,..}=item {
                if *text==o.title { *text=format!("{} · {}",o.title,o.y_unit);break; }
            }
        }
    }
    for item in &mut g.items {
        if let GraphicItem::Text { size,text, .. } = item {
            if text.parse::<f64>().is_ok(){*text=text.replace('.',",");}
            *size = size.max(o.text_size);
        }
    }
    if kind != ChartType::Pie {
        for (text, rect, align) in [
            (&o.x_unit, [w - 154., 254., 150., 18.], TextAlign::Right),
            (&o.y_unit, [4., 20., 140., 14.], TextAlign::Left),
        ] {
            if !text.is_empty() {
                g.items.push(GraphicItem::Text {
                    rect,
                    text: text.clone(),
                    size: o.text_size,
                    color: Rgb(30, 49, 73),
                    bold: false,
                    align,
                    font: Some("Arial".into()),
                });
            }
        }
    }
    g.app_data = Some(format!(
        "{PREFIX}{}",
        serde_json::to_string(model).map_err(|e| e.to_string())?
    ));
    Ok(g)
}
pub fn selected(s: &Session) -> Option<(Pos, Model)> {
    for p in [&s.sel.anchor, &s.sel.focus] {
        for off in [Some(p.off), p.off.checked_sub('\u{fffc}'.len_utf8())]
            .into_iter()
            .flatten()
        {
            let at = Pos { off, ..p.clone() };
            if let Some(InlineObject::Graphic { graphic, .. }) =
                s.doc.para_at(&at).and_then(|p| p.object_at(off))
            {
                if let Some(json) = graphic
                    .app_data
                    .as_deref()
                    .and_then(|s| s.strip_prefix(PREFIX))
                {
                    if let Ok(m) = serde_json::from_str(json) {
                        return Some((at, m));
                    }
                }
            }
        }
    }
    None
}
pub fn model(object: &InlineObject) -> Option<Model> {
    if let InlineObject::Graphic { graphic, .. } = object {
        graphic
            .app_data
            .as_deref()
            .and_then(|s| s.strip_prefix(PREFIX))
            .and_then(|s| serde_json::from_str(s).ok())
    } else {
        None
    }
}
pub fn apply(s: &mut Session, model: &Model) -> Result<(), String> {
    crate::core::ensure_writing_selection(s)?;
    let w = s
        .doc
        .sections()
        .first()
        .map(|(_, p)| p.text_width())
        .unwrap_or(468.)
        .min(500.);
    let g = graphic(model, &s.doc.settings.theme_colors, w)?;
    let snapshot = s.edit_snapshot();
    s.checkpoint("Insérer le graphique");
    let result = (|| {
        let mut object = InlineObject::Graphic {
            w: g.w,
            h: g.h,
            alt: model.options.title.clone(),
            float: Default::default(),
            graphic: Arc::new(g),
        };
        if let Some((at, _)) = selected(s) {
            let p = s
                .doc
                .para_mut(at.story, &at.path)
                .map_err(|e| e.to_string())?;
            let slot = p.object_at_mut(at.off).ok_or("Graphique introuvable")?;
            if let (
                InlineObject::Graphic { float: old, .. },
                InlineObject::Graphic { float: new, .. },
            ) = (&*slot, &mut object)
            {
                *new = old.clone();
            }
            *slot = object;
            p.touch();
        } else {
            let (a, b) = s.sel.ordered();
            let (a, b) = (a.clone(), b.clone());
            let at = if a == b {
                a
            } else {
                s.doc.delete_range(&a, &b).map_err(|e| e.to_string())?
            };
            let end = s
                .doc
                .insert_object(&at, object, &s.typing_props())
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
        s.restore(snapshot);
    }
    result
}

fn school_pie(g:&mut Graphic,cats:&[String],nums:&[f64],o:&Options,w:f32){
 let colors=[Rgb(40,99,206),Rgb(185,47,76),Rgb(0,130,90),Rgb(144,44,176),Rgb(200,102,15),Rgb(0,116,140),Rgb(135,91,62),Rgb(30,49,73)];
 g.items.clear();g.h=290f32.max(48.+cats.len()as f32*20.);let size=o.text_size.max(14.);let total: f64=nums.iter().sum();let radius=(w*0.22).min(100.);let(cx,cy)=(radius+12.,150.);let mut angle=-std::f64::consts::FRAC_PI_2;
 let text=|rect,text:String,size,color,bold|GraphicItem::Text{rect,text,size,color,bold,align:TextAlign::Left,font:Some("Arial".into())};
 g.items.push(text([10.,2.,w-20.,24.],if o.y_unit.is_empty(){o.title.clone()}else{format!("{} · {}",o.title,o.y_unit)},size+2.,Rgb(30,49,73),true));
 for(i,(cat,n))in cats.iter().zip(nums).enumerate(){let fraction=n/total;let end=angle+fraction*std::f64::consts::TAU;let mut segs=vec![PathSeg::Move(cx,cy)];let steps=(fraction*120.).ceil().max(2.)as usize;for j in 0..=steps{let a=angle+(end-angle)*j as f64/steps as f64;segs.push(PathSeg::Line(cx+radius*a.cos()as f32,cy+radius*a.sin()as f32));}segs.push(PathSeg::Line(cx,cy));let color=colors[i%colors.len()];g.items.push(GraphicItem::Path{segs,fill:Some(color),stroke:Some(Rgb(255,255,255)),stroke_width:1.});let middle=(angle+end)/2.;let bx=cx+radius*0.63*middle.cos()as f32;let by=cy+radius*0.63*middle.sin()as f32;if fraction>0.035{g.items.push(GraphicItem::Shape{rect:[bx-11.,by-11.,22.,22.],kind:wordcraft_doc::para::ShapeKind::Ellipse,fill:Some(Rgb(255,255,255)),stroke:None,stroke_width:0.});g.items.push(text([bx-5.,by-10.,20.,20.],(i+1).to_string(),14.,Rgb(30,49,73),true));}let x=radius*2.+30.;let y=40.+i as f32*20.;g.items.push(text([x,y,16.,18.],format!("{}",i+1),size,color,true));g.items.push(text([x+20.,y,(w-x-24.).max(20.),20.],format!("{} : {} · {} %",cat,n.to_string().replace('.',","),format!("{:.1}",fraction*100.).replace('.',",")),size,Rgb(30,49,73),false));angle=end;}
}
