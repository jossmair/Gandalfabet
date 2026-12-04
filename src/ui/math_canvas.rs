//! Direct, reversible mouse editing of the same bubble geometry used in exports.
use super::*;
use gandalfabet::math_tables::{ColumnLink, Proportion};

fn light(c:Color32)->Color32{Color32::from_rgb(220+c.r()/8,220+c.g()/8,220+c.b()/8)}
fn inline_bubble(ui:&mut egui::Ui,key:&str,rect:egui::Rect,response:&egui::Response,label:&str,ink:Color32,scale:f32)->Option<String>{
 let active=ui.id().with("bubble-inline-active");let buffer=ui.id().with(("bubble-inline-buffer",key));
 let fresh=response.double_clicked();
 if fresh{ui.ctx().data_mut(|d|{d.insert_temp(active,key.to_string());d.insert_temp(buffer,(label.to_string(),label.to_string()));});}
 if ui.ctx().data(|d|d.get_temp::<String>(active)).as_deref()!=Some(key){return None;}
 let(mut text,original)=ui.ctx().data(|d|d.get_temp::<(String,String)>(buffer)).unwrap_or((label.into(),label.into()));
 let edit=ui.put(rect.shrink2(egui::vec2(4.,1.)),egui::TextEdit::singleline(&mut text).id(buffer).char_limit(10).horizontal_align(egui::Align::Center).vertical_align(egui::Align::Center).font(egui::FontId::proportional(11.*scale)).text_color(ink).margin(egui::Vec2::ZERO).frame(egui::Frame::new().fill(light(ink)).corner_radius(9.)));
 ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("bubble-inline-editor",key)),edit.rect));
 if fresh{edit.request_focus();if let Some(mut state)=egui::TextEdit::load_state(ui.ctx(),edit.id){state.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0),egui::text::CCursor::new(text.chars().count()))));state.store(ui.ctx(),edit.id);}}
 let escape=ui.input(|i|i.key_pressed(egui::Key::Escape));let done=escape||ui.input(|i|i.key_pressed(egui::Key::Enter))||(!fresh&&edit.lost_focus());
 ui.ctx().data_mut(|d|{d.insert_temp(buffer,(text.clone(),original.clone()));if done{d.remove::<String>(active);}});
 if escape{Some(original)}else if !text.trim().is_empty()&&(edit.changed()||done){Some(text)}else{None}
}
fn set_bubble_label(p:&mut Proportion,i:usize,text:String){
 let text=text.trim().replace('*',"×").replace('/',"÷");
 match p.links[i].clone(){ColumnLink::Operation{label:old,..}=>{let label=if text.chars().all(|c|c.is_ascii_digit()||matches!(c,','|'.'|' ')){format!("{} {}",if old.starts_with('÷'){"÷"}else{"×"},text)}else{text};if label.chars().count()<=10{if let ColumnLink::Operation{label:v,..}=&mut p.links[i]{*v=label;}}},ColumnLink::Sum{first,second,to}|ColumnLink::Difference{first,second,to}=>{if matches!(text.as_str(),"-"|"−"){p.links[i]=ColumnLink::Difference{first,second,to};}else if text=="+"{p.links[i]=ColumnLink::Sum{first,second,to};}}}
}
fn curve(painter: &egui::Painter, ink:Color32, points: [egui::Pos2; 4]) {
    painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
        points,
        false,
        Color32::TRANSPARENT,
        egui::Stroke::new(1.5, ink),
    ));
}
pub(super) fn proportion(ui: &mut egui::Ui, p: &mut Proportion) {
    ui.label(
        RichText::new("Double-clic dans une bulle pour écrire · glisser pour déplacer")
            .size(12.)
            .color(ribbon::MUTED),
    );
    let ink=Color32::from_rgb(40,99,206);
    let mut scale = (ui.available_width() / p.width.max(1.)).clamp(0.45, 1.4);
    let height = p.annotation_height();
    let top = 26.;
    let rows = p.row_height * 2.;
    if ui.ctx().content_rect().height() <= 700. { scale = scale.min(220. / (height * 2. + rows + top + 8.)); }
    let (canvas, _) = ui.allocate_exact_size(
        egui::vec2(p.width * scale, (height * 2. + rows + top + 8.) * scale),
        egui::Sense::hover(),
    );
    let origin = canvas.min + egui::vec2(0., top * scale);
    let point = |x: f32, y: f32| origin + egui::vec2(x * scale, y * scale);
    let width = p.data_width();
    let columns = p.values[0].len();
    let widths=p.column_widths();
    let painter = ui.painter_at(canvas);
    painter.rect_filled(canvas, 12., Color32::from_rgb(248, 250, 254));
    for c in 0..columns {
        for r in 0..2 {
            let rect = egui::Rect::from_min_size(
                point(widths.iter().take(c).sum(), height + r as f32 * p.row_height),
                egui::vec2(widths[c] * scale, p.row_height * scale),
            );
            painter.rect(
                rect,
                3.,
                Color32::WHITE,
                egui::Stroke::new(1., Color32::from_rgb(183, 204, 232)),
                egui::StrokeKind::Inside,
            );
            ui.push_id(("math-canvas-cell", r, c), |ui| {
                ui.put(
                    rect.shrink(3.),
                    egui::TextEdit::singleline(&mut p.values[r][c])
                        .desired_width(rect.width())
                        .horizontal_align(egui::Align::Center)
                        .vertical_align(egui::Align::Center)
                        .margin(egui::vec2(3.,0.))
                        .font(egui::FontId::proportional(p.font_size * scale))
                        .frame(egui::Frame::NONE)
                        .char_limit(24),
                );
            });
        }
    }
    let selected_id = ui.id().with("selected-bubble");
    let mut selected = ui.ctx().data(|d| d.get_temp::<usize>(selected_id));
    for i in 0..p.links.len() {
        let color=p.link_color(i);let ink=Color32::from_rgb(color[0],color[1],color[2]);
        let [x, y] = p.bubble_center(i);
        let (sources, target, label) = match &p.links[i] {
            ColumnLink::Operation { from, to, label } => (vec![*from], *to, label.clone()),
            ColumnLink::Sum { first, second, to } | ColumnLink::Difference { first, second, to } => (
                vec![*first, *second],
                *to,
                if matches!(p.links[i],ColumnLink::Difference{..}){"−".into()}else{"+".into()},
            ),
        };
        for &source in &sources {
            let a = point(p.column_center(source), height - 3.);
            let b = point(x, y);
            curve(
                &painter,ink,
                [
                    a,
                    egui::pos2(a.x, b.y - 10. * scale),
                    egui::pos2(b.x, b.y - 10. * scale),
                    b,
                ],
            );
        }
        let a = point(x, y);
        let b = point(p.column_center(target), height - 3.);
        curve(
            &painter,ink,
            [
                a,
                egui::pos2(b.x, a.y - 10. * scale),
                egui::pos2(b.x, a.y + 6. * scale),
                b,
            ],
        );
        painter.line_segment(
            [b - egui::vec2(4., 6.) * scale, b],
            egui::Stroke::new(1.5, ink),
        );
        painter.line_segment(
            [b + egui::vec2(4., -6.) * scale, b],
            egui::Stroke::new(1.5, ink),
        );
        let rect = egui::Rect::from_center_size(a, egui::vec2(66., 24.) * scale);
        let mirror=|v:egui::Pos2|egui::pos2(v.x,point(0.,height*2.+rows).y-(v.y-origin.y));
        let lower=mirror(a);
        for &source in &sources {let from=point(p.column_center(source),height+rows+3.);curve(&painter,ink,[from,egui::pos2(from.x,lower.y+10.*scale),egui::pos2(lower.x,lower.y+10.*scale),lower]);}
        let target_point=point(p.column_center(target),height+rows+3.);curve(&painter,ink,[lower,egui::pos2(target_point.x,lower.y+10.*scale),egui::pos2(target_point.x,lower.y-6.*scale),target_point]);
        painter.line_segment([target_point+egui::vec2(-4.,5.)*scale,target_point],egui::Stroke::new(1.5,ink));painter.line_segment([target_point,target_point+egui::vec2(4.,5.)*scale],egui::Stroke::new(1.5,ink));
        let lower_rect=egui::Rect::from_center_size(lower,egui::vec2(64.,23.)*scale);painter.rect(lower_rect,9.,light(ink),egui::Stroke::new(1.,ink),egui::StrokeKind::Inside);painter.text(lower,egui::Align2::CENTER_CENTER,&label,egui::FontId::proportional(11.*scale),ink);
        let lower_response=ui.interact(lower_rect,ui.id().with(("bubble-lower-drag",i)),egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Grab);
        ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("math-bubble-lower-rect",i)),lower_rect));
        if lower_response.clicked()||lower_response.drag_started(){selected=Some(i);}
        let lower_grab=lower_response.id.with("grab-offset");
        if lower_response.drag_started(){if let Some(pos)=lower_response.interact_pointer_pos(){ui.ctx().data_mut(|d|d.insert_temp(lower_grab,lower-pos));}}
        if lower_response.dragged(){if let Some(pos)=lower_response.interact_pointer_pos(){let offset=ui.ctx().data(|d|d.get_temp::<egui::Vec2>(lower_grab)).unwrap_or_default();let p0=(pos+offset-origin)/scale;p.move_bubble(i,p0.x,height*2.+rows-p0.y);}}
        let response = ui
            .interact(
                rect,
                ui.id().with(("bubble-drag", i)),
                egui::Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab)
            .on_hover_text("Double-clic pour écrire · glisser pour déplacer");
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new(("math-bubble-drag-rect", i)), rect));
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                format!(
                    "Bulle {} : {}. Déplacer à la souris ou régler au clavier.",
                    i + 1,
                    label
                ),
            )
        });
        painter.rect(
            rect,
            12. * scale,
            if response.hovered() || selected == Some(i) {
                light(ink)
            } else {
                light(ink)
            },
            egui::Stroke::new(if selected == Some(i) { 2. } else { 1. }, ink),
            egui::StrokeKind::Inside,
        );
        painter.text(
            a,
            egui::Align2::CENTER_CENTER,
            &label,
            egui::FontId::proportional(11. * scale),
            ink,
        );
        if response.clicked() || response.drag_started() {
            selected = Some(i);
        }
        let grab_id = response.id.with("grab-offset");
        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                ui.ctx().data_mut(|d| d.insert_temp(grab_id, a - pos));
            }
        }
        if response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let offset = ui
                    .ctx()
                    .data(|d| d.get_temp::<egui::Vec2>(grab_id))
                    .unwrap_or_default();
                let pos = (pos + offset - origin) / scale;
                p.move_bubble(i, pos.x, pos.y);
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
        }
        if selected == Some(i) {
            let endpoints = sources
                .iter()
                .copied()
                .enumerate()
                .map(|(n, c)| (n, c))
                .chain(std::iter::once((2, target)))
                .collect::<Vec<_>>();
            for (kind, col) in endpoints {
                let center = point(p.column_center(col), height - 3.);
                
        let rect = egui::Rect::from_center_size(center, egui::vec2(32., 32.));
                let handle = ui
                    .interact(
                        rect,
                        ui.id().with(("bubble-endpoint", i, kind)),
                        egui::Sense::drag(),
                    )
                    .on_hover_cursor(egui::CursorIcon::Grab)
                    .on_hover_text(if kind == 2 {
                        "Arrivée : glisser vers une colonne"
                    } else {
                        if kind==1&&matches!(p.links[i],ColumnLink::Difference{..}){"Colonne à soustraire : glisser"}else{"Première colonne : glisser"}
                    });
                if kind!=2{painter.circle_filled(center,6.,Color32::WHITE);}
                painter.circle_stroke(center,if kind==2{9.}else{6.},egui::Stroke::new(1.2,ink));
                if handle.dragged() {
                    if let Some(pos) = handle.interact_pointer_pos() {
                        let to = p.column_at((pos.x-origin.x)/scale);
                        match &mut p.links[i] {
                            ColumnLink::Operation { from, to: dest, .. } => {
                                if kind == 2 && to != *from {
                                    *dest = to;
                                } else if kind == 0 && to != *dest {
                                    *from = to;
                                }
                            }
                            ColumnLink::Sum { first, second, to: dest } | ColumnLink::Difference { first, second, to: dest } => {
                                if kind == 2 && to != *first && to != *second {
                                    *dest = to;
                                } else if kind == 0 && to != *second && to != *dest {
                                    *first = to;
                                } else if kind == 1 && to != *first && to != *dest {
                                    *second = to;
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(text)=inline_bubble(ui,&format!("top-{i}"),rect,&response,&label,ink,scale){set_bubble_label(p,i,text);}
        if let Some(text)=inline_bubble(ui,&format!("lower-{i}"),lower_rect,&lower_response,&label,ink,scale){set_bubble_label(p,i,text);}
    }
    for c in 0..columns-1{let x=widths.iter().take(c+1).sum();let rect=egui::Rect::from_min_max(point(x,height)-egui::vec2(5.,0.),point(x,height+rows)+egui::vec2(5.,0.));let r=ui.interact(rect,ui.id().with(("proportion-column-width",c)),egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal).on_hover_text("Glisser pour régler la largeur des deux colonnes");ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("proportion-width-handle",c)),rect));if r.hovered()||r.dragged(){painter.line_segment([point(x,height),point(x,height+rows)],egui::Stroke::new(2.,ink));}if r.dragged(){if let Some(pos)=r.interact_pointer_pos(){p.resize_boundary(c,(pos.x-origin.x)/scale);}}}
    if !p.row_operation.trim().is_empty() {
        let c=p.row_color.unwrap_or([40,99,206]);let ink=Color32::from_rgb(c[0],c[1],c[2]);
        let [x, y] = p.row_bubble_center();
        let center = point(x, y);
        let from = point(
            width,
            height
                + if p.row_reverse {
                    p.row_height * 1.5
                } else {
                    p.row_height / 2.
                },
        );
        let to = point(
            width,
            height
                + if p.row_reverse {
                    p.row_height / 2.
                } else {
                    p.row_height * 1.5
                },
        );
        curve(
            &painter,ink,
            [
                from,
                egui::pos2(center.x, from.y),
                egui::pos2(center.x, center.y),
                center,
            ],
        );
        curve(
            &painter,ink,
            [
                center,
                egui::pos2(center.x, to.y),
                egui::pos2(to.x + 25. * scale, to.y),
                to,
            ],
        );
        painter.line_segment([to+egui::vec2(6.,-4.)*scale,to],egui::Stroke::new(1.5,ink));painter.line_segment([to,to+egui::vec2(6.,4.)*scale],egui::Stroke::new(1.5,ink));
        let rect = egui::Rect::from_center_size(center, egui::vec2(66., 24.) * scale);
        let response = ui
            .interact(
                rect,
                ui.id().with("row-bubble-drag"),
                egui::Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab)
            .on_hover_text("Double-clic pour écrire · glisser pour déplacer");
        ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("math-row-bubble-rect"),rect));
        painter.rect(
            rect,
            12. * scale,
            light(ink),
            egui::Stroke::new(if response.hovered() { 2. } else { 1. }, ink),
            egui::StrokeKind::Inside,
        );
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            &p.row_operation,
            egui::FontId::proportional(11. * scale),
            ink,
        );
        let grab = response.id.with("grab-offset");
        if response.drag_started() {
            if let Some(pos) = response.interact_pointer_pos() {
                ui.ctx().data_mut(|d| d.insert_temp(grab, center - pos));
            }
        }
        if response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let offset = ui
                    .ctx()
                    .data(|d| d.get_temp::<egui::Vec2>(grab))
                    .unwrap_or_default();
                let pnt = (pos + offset - origin) / scale;
                p.move_row_bubble(pnt.x, pnt.y);
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            }
        }
        let current=p.row_operation.clone();if let Some(text)=inline_bubble(ui,"row",rect,&response,&current,ink,scale){let text=text.trim().replace('*',"×").replace('/',"÷");if !text.is_empty(){p.row_operation=if text.chars().all(|c|c.is_ascii_digit()||matches!(c,','|'.'|' ')){format!("{} {}",if current.starts_with('÷'){"÷"}else{"×"},text)}else{text};}}
    }
    ui.ctx().data_mut(|d| {
        if let Some(i) = selected {
            d.insert_temp(selected_id, i);
        }
    });
    if let Some(i) = selected.filter(|i| *i < p.links.len()) {
        ui.horizontal(|ui| {
            let mut color=p.link_color(i);if super::math_table_tools::colour_palette(ui,("link-colour",i),&mut color){p.link_colors.resize(p.links.len(),[40,99,206]);p.link_colors[i]=color;}
            if let ColumnLink::Operation{label,..}=&mut p.links[i]{super::math_table_tools::operation_editor(ui,("bubble-operation",i),label);}else{let mut minus=matches!(p.links[i],ColumnLink::Difference{..});let before=minus;egui::ComboBox::from_id_salt(("column-combine",i)).selected_text(if minus{"−"}else{"+"}).width(44.).show_ui(ui,|ui|{ui.selectable_value(&mut minus,false,"+");ui.selectable_value(&mut minus,true,"−");});if minus!=before{if let ColumnLink::Sum{first,second,to}|ColumnLink::Difference{first,second,to}=p.links[i]{p.links[i]=if minus{ColumnLink::Difference{first,second,to}}else{ColumnLink::Sum{first,second,to}};}}}
            if ribbon::control(
                ui,
                "delete",
                "",
                "Supprimer la bulle sélectionnée",
                false,
            )
            .clicked()
            {
                p.remove_bubble(i);
                ui.ctx().data_mut(|d| {
                    d.remove::<usize>(selected_id);
                });
            }
            if ribbon::control(ui,"undo","","Replacer automatiquement les bulles",false).clicked() {
                p.bubble_positions.clear();
            }
        });
    } else {
        // Keep the canvas stationary when a first click selects a bubble;
        // otherwise recentering the modal makes the second click miss it.
        ui.allocate_space(egui::vec2(ui.available_width(),32.));
    }
}
