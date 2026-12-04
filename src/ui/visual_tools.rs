//! Compact data editors and previews drawn from the same vector model as the page.
use super::*;
use gandalfabet::timeline::{Event, Timeline};
use wordcraft_doc::{
    InlineObject,
    graphic::{Graphic, GraphicItem, PathSeg, TextAlign},
    para::ShapeKind,
};
fn input(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32, limit: usize) {
    ui.add(
        egui::TextEdit::singleline(text)
            .hint_text(hint)
            .desired_width(width)
            .margin(egui::vec2(8., 8.))
            .char_limit(limit),
    );
}
pub(super) fn timeline_fields(ui: &mut egui::Ui, t: &mut Timeline) {
    ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut t.proportional,false,"Repères réguliers");ui.selectable_value(&mut t.proportional,true,"À l’échelle");let badge=ui.allocate_space(egui::vec2(18.,18.)).1;glyph::paint(ui,"draw-write",badge);ui.label("Texte");ui.add(egui::DragValue::new(&mut t.text_size).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(10. ..=24.).suffix(" pt"));});
    ui.label(RichText::new("Titre de la frise").strong());
    input(
        ui,
        &mut t.title,
        "Les grandes étapes",
        ui.available_width(),
        70,
    );
    ui.add_space(6.);
    ui.label(
        RichText::new(if t.proportional{"Échelle proportionnelle aux années · années, périodes et siècles acceptés"}else{"Espacement régulier : les distances ne représentent pas les durées."})
            .size(11.)
            .color(ribbon::MUTED),
    );
    ui.add_space(8.);
    if let Ok(InlineObject::Graphic { graphic, .. }) = t.object(493.) {
        egui::CollapsingHeader::new("Aperçu de la frise").default_open(ui.ctx().content_rect().height()>700.).show(ui,|ui|preview(ui, &graphic));
    }
    let mut remove = None;
    let mut swap = None;
    let drag_id = ui.id().with("timeline-drag-event");
    let mut dragged = ui.ctx().data(|d| d.get_temp::<usize>(drag_id));
    let mut row_rects = Vec::new();

    for (i, event) in t.events.iter_mut().enumerate() {
        let row = egui::Frame::new()
            .fill(if dragged == Some(i) {
                Color32::from_rgb(226, 237, 255)
            } else {
                Color32::from_rgb(246, 248, 252)
            })
            .corner_radius(10.)
            .inner_margin(8.)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let grip = ribbon::drag_handle(ui, "Déplacer cet événement avec sa date");
                    grip.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            true,
                            format!("Déplacer l’événement {}", i + 1),
                        )
                    });
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(egui::Id::new(("timeline-grip-rect", i)), grip.rect)
                    });
                    if grip.drag_started() {
                        dragged = Some(i);
                        ui.ctx().data_mut(|d| d.insert_temp(drag_id, i));
                    }
                    if grip.dragged() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    }
                    ui.label(RichText::new(format!("{:02}", i + 1)).strong().color(BLUE));
                    input(ui, &mut event.date, "Date ou période", 112., 48);
                    let width = (ui.available_width() - 74.).max(70.);
                    input(ui, &mut event.label, "Événement", width, 100);
                    if ribbon::action(ui,"edu-up","","Monter cet événement",i>0)
                        .on_hover_text("Monter cet événement")
                        .clicked()
                    {
                        swap = Some(i);
                    }
                    if ribbon::control(ui, "delete", "", "Retirer cet événement", false).clicked()
                    {
                        remove = Some(i);
                    }
                });
            });
        row_rects.push(row.response.rect);
        if dragged.is_some()
            && ui
                .ctx()
                .pointer_hover_pos()
                .is_some_and(|p| row.response.rect.contains(p))
        {
            ui.painter().hline(
                row.response.rect.x_range(),
                row.response.rect.top(),
                egui::Stroke::new(3., BLUE),
            );
        }
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui.ctx().data_mut(|d| {
            d.remove::<usize>(drag_id);
        });
    } else if ui.input(|i| i.pointer.any_released()) {
        if let (Some(from), Some(pos)) = (dragged, ui.ctx().pointer_hover_pos()) {
            if let Some(to) = row_rects.iter().position(|r| r.contains(pos)) {
                if from < t.events.len() && from != to {
                    let event = t.events.remove(from);
                    t.events.insert(to, event);
                }
            }
        }
        ui.ctx().data_mut(|d| {
            d.remove::<usize>(drag_id);
        });
    }
    if let Some(i) = remove {
        t.events.remove(i);
    }
    if let Some(i) = swap.filter(|i| *i < t.events.len() && *i > 0) {
        t.events.swap(i, i - 1);
    }
    if ribbon::action(ui,"edu-event-add","Date","Ajouter un événement à la frise",t.events.len()<8)
        .clicked()
    {
        t.events.push(Event {
            date: String::new(),
            label: String::new(),
        });
    }
    ui.collapsing("Aide",|ui|{ui.label("2 à 8 repères. Glisse la poignée pour changer leur ordre. Le mode À l’échelle utilise les années.");});
    if let Err(e) = t.validate() {
        ui.colored_label(Color32::from_rgb(164, 69, 38), e);
    }
}
pub(super) fn chart_data(labels: &str, values: &str) -> Result<(Vec<String>, Vec<f64>), String> {
    let cats: Vec<String> = labels.split(';').map(|s| s.trim().to_owned()).collect();
    let nums = values
        .split(';')
        .map(|s| s.trim().replace(',', ".").parse::<f64>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "Complétez chaque mesure avec un nombre.".to_string())?;
    if !(1..=12).contains(&cats.len())
        || cats.len() != nums.len()
        || cats.iter().any(|s| s.is_empty() || s.chars().count() > 40)
        || nums.iter().any(|n| !n.is_finite())
    {
        return Err("Prévoyez 1 à 12 catégories et une mesure par catégorie.".into());
    }
    Ok((cats, nums))
}
pub(super) fn insert_chart(s: &mut Session, labels: &str, values: &str) -> Result<(), String> {
    insert_chart_kind(s,labels,values,false)
}
pub(super) fn insert_chart_kind(s: &mut Session, labels: &str, values: &str,line:bool)->Result<(),String>{
    let (cats, nums) = chart_data(labels, values)?;
    s.run("insert.chart",&json!({"type":if line {"line"} else {"column"},"title":"Résultats","data":{"categories":cats,"series":[{"name":"Mesures","values":nums}]}})).map(|_|()).map_err(|e|e.to_string())
}
fn fold_chart_preview(ui:&mut egui::Ui,label:&str,body:impl FnOnce(&mut egui::Ui)){
    let response=egui::CollapsingHeader::new(format!("     {label}")).default_open(ui.ctx().content_rect().height()>700.).show(ui,body);glyph::paint(ui,"edu-eye",egui::Rect::from_center_size(response.header_response.rect.left_center()+egui::vec2(27.,0.),egui::vec2(18.,18.)));ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("chart-preview-toggle"),response.header_response.rect));
}
pub(super) fn chart_fields(ui: &mut egui::Ui, labels: &mut String, values: &mut String, line: &mut bool, options: &mut gandalfabet::charts::Options) {
    if *line && options.kind==0{options.kind=1;}
    ui.horizontal_wrapped(|ui|{for(kind,name)in [(0,"Barres"),(1,"Courbe"),(2,"Cartésien"),(3,"Circulaire")]{
        let r=ui.add_sized([108.,38.],egui::Button::new("").fill(if options.kind==kind{Color32::from_rgb(230,239,255)}else{Color32::from_rgb(246,248,252)}).corner_radius(10.));
        let rect=egui::Rect::from_min_size(r.rect.min+egui::vec2(9.,9.),egui::vec2(22.,20.));
        glyph::paint(ui,["edu-bars","edu-curve","edu-scatter","edu-pie"][kind as usize],rect);
        ui.painter().text(r.rect.min+egui::vec2(38.,19.),egui::Align2::LEFT_CENTER,name,egui::FontId::proportional(12.),INK);r.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,name));
        if kind<2{ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("chart-kind",kind==1)),r.rect));}
        if r.clicked(){options.kind=kind;*line=kind==1;if kind==2 && labels.split(';').any(|v|v.trim().replace(',',".").parse::<f64>().is_err()){*labels=(0..labels.split(';').count()).map(|i|i.to_string()).collect::<Vec<_>>().join(";");}}
    }});
    ui.add(egui::TextEdit::singleline(&mut options.title).hint_text("Titre du graphique").desired_width(ui.available_width()).char_limit(80).margin(egui::vec2(9.,7.)));
    ui.collapsing("Unités et texte",|ui|{ui.horizontal_wrapped(|ui|{ui.label("X");input(ui,&mut options.x_unit,"Ex. : temps (s)",140.,30);ui.label("Y");input(ui,&mut options.y_unit,"Ex. : masse (g)",140.,30);});ui.add(egui::DragValue::new(&mut options.text_size).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(10. ..=24.).suffix(" pt"));});
    if options.kind==2{ui.checkbox(&mut options.connect,"Relier les points");}
    let mut cats: Vec<String> = labels.split(';').map(str::to_owned).collect();
    let mut nums: Vec<String> = values.split(';').map(str::to_owned).collect();
    nums.resize(cats.len(), String::new());
    if chart_data(labels, values).is_ok() {
        if options.kind<2{fold_chart_preview(ui,"Aperçu interactif · déplacer les points",|ui|super::chart_canvas::plot(ui,&cats,&mut nums,*line));}else if options.kind==2{fold_chart_preview(ui,"Aperçu interactif · déplacer les points",|ui|super::chart_canvas::cartesian(ui,&mut cats,&mut nums,options.connect));}else{
            let model=gandalfabet::charts::Model{labels:cats.join(";"),values:nums.join(";"),line:*line,options:options.clone()};
            if let Ok(g)=gandalfabet::charts::graphic(&model,&[],468.){fold_chart_preview(ui,"Aperçu du graphique",|ui|native_preview(ui,&g));}
            ui.label("Parts du cercle · glisse une réglette ou saisis la valeur ci-dessous");
            for(i,n)in nums.iter_mut().enumerate(){if let Ok(mut value)=n.replace(',',".").parse::<f64>(){let max=(value*2.).max(10.);ui.horizontal(|ui|{ui.label(&cats[i]);if ui.add(egui::Slider::new(&mut value,0. ..=max).custom_formatter(|v,r|egui::emath::format_with_decimals_in_range(v,r).replace('.',",")).custom_parser(|s|s.replace(',',".").parse().ok())).changed(){*n=format!("{value:.1}").replace('.',",");}});}}

        }
    }
    let mut remove = None;
    egui::CollapsingHeader::new("Noms et valeurs · saisie au clavier").default_open(true).show(ui,|ui|{
    ui.add_space(8.);
    ui.horizontal(|ui| {
        ui.add_sized([ui.available_width()-160.,22.],egui::Label::new(RichText::new(if options.kind==2{"Abscisse X"}else{"Catégorie"}).strong()));
        ui.label(RichText::new(if options.kind==2{"Ordonnée Y"}else{"Mesure"}).strong());
    });
    for i in 0..cats.len() {
        ui.horizontal(|ui| {
            input(
                ui,
                &mut cats[i],
                "Ex. : Janvier",
                ui.available_width() - 160.,
                40,
            );
            input(ui, &mut nums[i], "12,5", 90., 24);
            if ribbon::control(ui, "delete", "", "Retirer cette mesure", false).clicked() {
                remove = Some(i);
            }
        });
    }
    });
    if let Some(i) = remove {
        cats.remove(i);
        nums.remove(i);
    }
    if ribbon::action(ui,"edu-value-add","Mesure","Ajouter une mesure au graphique",cats.len()<12)
        .clicked()
    {
        cats.push(String::new());
        nums.push(String::new());
    }
    *labels = cats.join(";");
    *values = nums.join(";");
    if let Ok((_,numbers))=chart_data(labels,values){if let Ok(summary)=gandalfabet::statistics::summarize(&numbers){
        ui.collapsing("Moyenne · médiane · étendue",|ui|{
            ui.label("Chaque mesure compte une fois ; ce ne sont pas des effectifs.");
            for(name,value)in[("Moyenne",summary.mean),("Médiane",summary.median),("Étendue",summary.range)]{ui.label(format!("{name} ≈ {value:.4}").replace('.',","));}
            ui.label("Affichage arrondi à quatre décimales. L’étendue est le maximum moins le minimum.");
        });
    }}
    if let Err(e) = chart_data(labels, values) {
        ui.colored_label(Color32::from_rgb(164, 69, 38), e);
        return;
    }
    let mut s = Session::new(wordcraft_doc::Document::new());
    if gandalfabet::charts::apply(&mut s,&gandalfabet::charts::Model{labels:labels.clone(),values:values.clone(),line:*line,options:options.clone()}).is_ok() {
        let mut graphic = None;
        s.doc.objects_in_reading_order(&mut |o| {
            if let InlineObject::Graphic { graphic: g, .. } = o {
                graphic = Some(g.clone());
            }
        });
        if let Some(g) = graphic {
            ui.collapsing("Voir le rendu imprimé", |ui| native_preview(ui, &g));
        }
    }
}
fn color(c: wordcraft_doc::props::Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}
pub(super) fn preview(ui:&mut egui::Ui,g:&Graphic){native_preview(ui,g);}
pub(super) fn paint_graphic(ui: &egui::Ui, g: &Graphic, r: egui::Rect) {
    let scale = r.width() / g.w.max(1.);
    let p = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
    let point = |x, y| r.min + egui::vec2(x * scale, y * scale);
    for item in &g.items {
        match item {
            GraphicItem::Shape {
                rect,
                kind,
                fill,
                stroke,
                stroke_width,
            } => {
                let rr = egui::Rect::from_min_size(
                    point(rect[0], rect[1]),
                    egui::vec2(rect[2], rect[3]) * scale,
                );
                let f = fill.map(color).unwrap_or(Color32::TRANSPARENT);
                let st = stroke
                    .map(|c| egui::Stroke::new(stroke_width * scale, color(c)))
                    .unwrap_or(egui::Stroke::NONE);
                if *kind == ShapeKind::Ellipse {
                    let points=(0..192).map(|i|{let a=i as f32*std::f32::consts::TAU/192.;rr.center()+egui::vec2(a.cos()*rr.width()/2.,a.sin()*rr.height()/2.)}).collect();p.add(egui::Shape::convex_polygon(points,f,st));
                } else {
                    p.rect(
                        rr,
                        if *kind == ShapeKind::RoundedRectangle {
                            7.
                        } else {
                            0.
                        },
                        f,
                        st,
                        egui::StrokeKind::Inside,
                    );
                }
            }
            GraphicItem::Path {
                segs,
                stroke,
                stroke_width,
                fill,
            } => {
                let mut points=Vec::new();
                for seg in segs{match seg{
                    PathSeg::Move(x,y)|PathSeg::Line(x,y)=>points.push(point(*x,*y)),
                    PathSeg::Cubic(a,b,c,d,x,y)=>{if let Some(start)=points.last().copied(){let p1=point(*a,*b);let p2=point(*c,*d);let end=point(*x,*y);for step in 1..=24{let t=step as f32/24.;let u=1.-t;points.push(egui::pos2(u*u*u*start.x+3.*u*u*t*p1.x+3.*u*t*t*p2.x+t*t*t*end.x,u*u*u*start.y+3.*u*u*t*p1.y+3.*u*t*t*p2.y+t*t*t*end.y));}}},
                    PathSeg::Close=>{if let Some(first)=points.first().copied(){points.push(first);}}
                }}
                if let Some(c) = fill {
                    p.add(egui::Shape::convex_polygon(
                        points,
                        color(*c),
                        stroke.map(|c|egui::Stroke::new(stroke_width*scale,color(c))).unwrap_or(egui::Stroke::NONE),
                    ));
                } else if let Some(c) = stroke {
                    p.add(egui::Shape::line(
                        points,
                        egui::Stroke::new(stroke_width * scale, color(*c)),
                    ));
                }
            }
            GraphicItem::Text {
                rect,
                text,
                size,
                color: c,
                align,
                ..
            } => {
                let (x, anchor) = match align {
                    TextAlign::Left => (rect[0], egui::Align2::LEFT_CENTER),
                    TextAlign::Center => (rect[0] + rect[2] / 2., egui::Align2::CENTER_CENTER),
                    TextAlign::Right => (rect[0] + rect[2], egui::Align2::RIGHT_CENTER),
                };
                p.text(
                    point(x, rect[1] + rect[3] / 2.),
                    anchor,
                    text,
                    egui::FontId::proportional(size * scale),
                    color(*c),
                );
            }
            _ => {}
        }
    }
}

fn native_preview(ui:&mut egui::Ui,g:&Graphic){
    let signature=serde_json::to_string(g).unwrap_or_default();let key=ui.id().with("native-chart-preview");
    let cached=ui.ctx().data(|d|d.get_temp::<(String,std::sync::Arc<[u8]>)>(key));
    let data=cached.filter(|(s,_)|s==&signature).map(|(_,b)|b).or_else(||{let svg=gandalfabet::vector_art::svg(g).ok()?;let bytes=gandalfabet::vector_art::raster(&svg,960).ok()?;let data:std::sync::Arc<[u8]>=bytes.into();ui.ctx().data_mut(|d|d.insert_temp(key,(signature.clone(),data.clone())));Some(data)});
    if let Some(data)=data{let mut hash=std::collections::hash_map::DefaultHasher::new();std::hash::Hash::hash(&signature,&mut hash);let id=std::hash::Hasher::finish(&hash);ui.add(egui::Image::from_bytes(format!("bytes://chart/{id}.png"),data).fit_to_exact_size({let height=if g.chart.is_some(){240.}else{170.};let scale=(ui.available_width()/g.w.max(1.)).min(height/g.h.max(1.));egui::vec2(g.w*scale,g.h*scale)}));}
}
