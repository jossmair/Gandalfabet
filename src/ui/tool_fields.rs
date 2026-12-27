//! Small, readable tool editors. Equation previews use the document renderer.
use super::*;
/// Crop only the preview's empty paper margins; the inserted document is unchanged.
pub(super) fn trim_preview(bytes:Vec<u8>)->Vec<u8>{
    let Ok(image)=image::load_from_memory(&bytes)else{return bytes;};let image=image.to_rgba8();let(w,h)=image.dimensions();
    let(mut left,mut top,mut right,mut bottom)=(w,h,0,0);
    for(x,y,p)in image.enumerate_pixels(){if p[3]>0 && p[0].min(p[1]).min(p[2])<250{left=left.min(x);top=top.min(y);right=right.max(x);bottom=bottom.max(y);}}
    if left>right||top>bottom{return bytes;}
    let left=left.saturating_sub(8);let top=top.saturating_sub(8);let right=(right+9).min(w);let bottom=(bottom+9).min(h);
    let cropped=image::DynamicImage::ImageRgba8(image).crop_imm(left,top,right-left,bottom-top);let mut out=std::io::Cursor::new(Vec::new());
    if cropped.write_to(&mut out,image::ImageFormat::Png).is_ok(){out.into_inner()}else{bytes}
}
use dialogs::Dialog;

pub(super) fn linear(kind: usize, a: &str, b: &str) -> String {
    match kind {
        0 => format!("({a})/({b})"),
        1 => format!("√({a})"),
        _ => format!("({a})^({b})"),
    }
}
pub(super) fn ready(dialog: &Dialog) -> bool {
    match dialog {
        Dialog::Calculation(c) => c.validate().is_ok(),
        Dialog::Timeline(t) => t.validate().is_ok(),
        Dialog::Chart { labels, values, line, options } => gandalfabet::charts::graphic(&gandalfabet::charts::Model{labels:labels.clone(),values:values.clone(),line:*line,options:options.clone()},&[],468.).is_ok(),
        Dialog::Formula { kind, a, b } => {
            !a.trim().is_empty() && (*kind == 1 || !b.trim().is_empty())
        }
        _ => true,
    }
}
fn input(ui: &mut egui::Ui, label: &str, text: &mut String) {
    ui.label(RichText::new(label).size(12.).strong().color(INK));
    let r = ui.add(
        egui::TextEdit::singleline(text)
            .font(egui::FontId::proportional(18.))
            .desired_width(ui.available_width())
            .margin(egui::vec2(12., 10.))
            .char_limit(120),
    );
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, label));
}
pub(super) fn formula(ui: &mut egui::Ui, kind: &mut usize, a: &mut String, b: &mut String,font:&str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(243, 246, 251))
        .corner_radius(12.)
        .inner_margin(5.)
        .show(ui, |ui| {
            let w = (ui.available_width() - 12.) / 3.;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                for (i, (icon, label)) in [
                    ("fraction", "Fraction"),
                    ("root", "Racine"),
                    ("power", "Puissance"),
                ]
                .into_iter()
                .enumerate()
                {
                    let r = ui.add_sized(
                        [w, 64.],
                        egui::Button::new("")
                            .fill(if *kind == i {
                                Color32::WHITE
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(if *kind == i {
                                egui::Stroke::new(1., Color32::from_rgb(190, 210, 250))
                            } else {
                                egui::Stroke::NONE
                            })
                            .corner_radius(9.),
                    );
                    glyph::paint(
                        ui,
                        icon,
                        egui::Rect::from_center_size(
                            r.rect.center_top() + egui::vec2(0., 22.),
                            egui::vec2(24., 24.),
                        ),
                    );
                    ui.painter().text(
                        r.rect.center_bottom() - egui::vec2(0., 14.),
                        egui::Align2::CENTER_CENTER,
                        label,
                        egui::FontId::proportional(11.5),
                        if *kind == i { BLUE } else { INK },
                    );
                    glyph::focus(ui, &r);
                    r.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                    });
                    if r.clicked() {
                        *kind = i;
                    }
                }
            });
        });
    ui.add_space(8.);
    if *kind == 1 {
        input(ui, "Sous la racine", a);
    } else {
        ui.columns(2, |cols| {
            input(
                &mut cols[0],
                if *kind == 0 { "Numérateur" } else { "Base" },
                a,
            );
            input(
                &mut cols[1],
                if *kind == 0 {
                    "Dénominateur"
                } else {
                    "Exposant"
                },
                b,
            );
        });
    }
    ui.add_space(10.);
    ui.label(
        RichText::new("Dans votre cours")
            .size(11.5)
            .color(ribbon::MUTED),
    );
    egui::Frame::new()
        .fill(Color32::WHITE)
        .stroke(egui::Stroke::new(1., Color32::from_rgb(230, 235, 244)))
        .corner_radius(12.)
        .inner_margin(10.)
        .show(ui, |ui| {
            equation_preview(ui, &linear(*kind, a, b),font);
        });
}
fn equation_preview(ui: &mut egui::Ui, linear: &str,font:&str) {
    let signature=format!("{font}:{linear}");
    let key = egui::Id::new("equation-preview-cache");
    let cached = ui
        .ctx()
        .data(|d| d.get_temp::<(String, egui::TextureHandle)>(key));
    let texture = cached
        .filter(|(s, _)| s == &signature)
        .map(|(_, t)| t)
        .or_else(|| {
            let mut doc = wordcraft_doc::Document::new();
            doc.last_section.page_w = 420.;
            doc.last_section.page_h = 100.;
            doc.last_section.margin_left = 12.;
            doc.last_section.margin_right = 12.;
            doc.last_section.margin_top = 14.;
            doc.last_section.margin_bottom = 4.;
            doc.styles.default_chr.size = Some(26.);
            doc.styles.default_chr.font=Some(font.into());
            let mut session = Session::new(doc);
            session.run("para.alignCenter", &json!({})).ok()?;
            gandalfabet::core::insert_equation(&mut session,linear).ok()?;
            let layout = session.layout();
            let page = layout.pages.first()?;
            let rendered =
                wordcraft_engine::render::render_page(&session.doc, page, 2., &Default::default());
            let img = egui::ColorImage::from_rgba_premultiplied(
                [rendered.width as usize, rendered.height as usize],
                &rendered.pixels,
            );
            let tex =
                ui.ctx()
                    .load_texture("native-equation-preview", img, egui::TextureOptions::LINEAR);
            ui.ctx()
                .data_mut(|d| d.insert_temp(key, (signature.clone(), tex.clone())));
            Some(tex)
        });
    if let Some(tex) = texture {
        let width = ui.available_width();
        ui.add(egui::Image::new(&tex).fit_to_exact_size(egui::vec2(width, width * 100. / 420.)));
    } else {
        ui.label("Complétez la formule pour voir son aperçu.");
    }
}
fn number(ui: &mut egui::Ui, label: &str, value: &mut u32, max: u32) {
    ui.label(RichText::new(label).size(12.).strong().color(INK));
    let response=egui::ComboBox::from_id_salt(label).width(ui.available_width()-12.).selected_text(value.to_string()).show_ui(ui,|ui|{
        for n in 1..=max { let r=ui.selectable_value(value,n,n.to_string());ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("table-size-option",label,n)),r.rect)); }
    }).response;
    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("table-size-picker",label)),response.rect));
}
pub(super) fn table(ui: &mut egui::Ui, rows: &mut u32, cols: &mut u32) {
    ui.spacing_mut().interact_size.y = 36.;
    ui.columns(2, |c| {
        number(&mut c[0], "Lignes", rows, 40);
        number(&mut c[1], "Colonnes", cols, 12);
    });
    ui.add_space(12.);
    let w = ui.available_width();
    let r = ui.allocate_space(egui::vec2(w, 130.)).1;
    let nr = (*rows).min(6);
    let nc = (*cols).min(8);
    for row in 0..nr {
        for col in 0..nc {
            let cell = egui::Rect::from_min_size(
                r.min + egui::vec2(col as f32 * w / nc as f32, row as f32 * 130. / nr as f32),
                egui::vec2(w / nc as f32, 130. / nr as f32),
            )
            .shrink(2.);
            ui.painter().rect_filled(
                cell,
                4.,
                if row == 0 {
                    Color32::from_rgb(223, 234, 255)
                } else {
                    Color32::from_rgb(243, 246, 251)
                },
            );
        }
    }
    ui.label(
        RichText::new(format!(
            "{rows} lignes × {cols} colonnes{}",
            if *rows > 6 || *cols > 8 {
                " · aperçu réduit"
            } else {
                ""
            }
        ))
        .size(11.)
        .color(ribbon::MUTED),
    );
}
pub(super) fn page(ui: &mut egui::Ui, margin: &mut f32, line: &mut f32, spacing: &mut f32) {
    for (label, value, range, step, suffix) in [
        ("Marges de la page", margin, 10. ..=35., 1., " mm"),
        ("Interligne", line, 1. ..=3., 0.1, ""),
        ("Espace entre les lettres", spacing, 0. ..=5., 0.25, " pt"),
    ] {
        egui::Frame::new()
            .fill(Color32::from_rgb(247, 249, 253))
            .corner_radius(10.)
            .inner_margin(12.)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(label).size(13.).strong().color(INK));
                ui.add(egui::Slider::new(value, range).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).step_by(step).suffix(suffix));
            });
    }
    ui.label(
        RichText::new("Interligne et lettres : appliqués à tout le cours avec DYS · Aérer.")
            .size(11.)
            .color(ribbon::MUTED),
    );
}

pub(super) fn calculation(ui: &mut egui::Ui, c: &mut gandalfabet::arithmetic::Calculation, apply: &mut bool) {
    use gandalfabet::arithmetic::Operation;
    ui.columns(4, |cols| {
        for (col, op) in cols.iter_mut().zip(Operation::ALL) {
            let button = egui::Button::new(RichText::new(op.symbol()).size(22.).strong())
                .selected(c.operation == op).corner_radius(9.);
            if col.add_sized([col.available_width(), 38.],button).on_hover_text(op.label()).clicked() {
                c.operation = op;
            }
        }
    });
    ui.label(RichText::new("Tape ou colle 125 + 38 dans la première case. Entrée pour poser.").size(12.).color(ribbon::MUTED));
    let mut enter = false;
    ui.columns(2, |cols| {
        let divide = c.operation == Operation::Divide;
        let mut next = false;
        for (i,col) in cols.iter_mut().enumerate() {
            col.strong(match (divide,i) {
                (true,0) => "Dividende", (true,_) => "Diviseur",
                (_,0) => "Premier nombre", _ => "Deuxième nombre",
            });
            let value = if i==0 { &mut c.a } else { &mut c.b };
            let r = col.add(egui::TextEdit::singleline(value)
                .font(egui::FontId::proportional(21.)).desired_width(col.available_width())
                .char_limit(64).margin(egui::vec2(9.,8.)));
            if i==0 && r.changed() { next = c.split_input(); }
            if i==1 && next { r.request_focus(); }
            if r.lost_focus() && col.input(|input|input.key_pressed(egui::Key::Enter)) {
                if i==0 && c.b.is_empty() { next=true; }
                else { enter = true; }
            }
        }
    });
    if enter && c.validate().is_ok() { *apply = true; }
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut c.dys,false,"Classique");
        ui.selectable_value(&mut c.dys,true,"Couleurs DYS");
        ribbon::toggle(ui,"edu-carry","Retenues",&mut c.carries);
    });

    let signature=(c.a.clone(),c.b.clone(),c.operation.symbol().to_string());let key=egui::Id::new("calculation-input-size");
    if ui.ctx().data(|d|d.get_temp::<(String,String,String)>(key)).as_ref()!=Some(&signature){if !c.a.is_empty()||!c.b.is_empty(){c.columns=c.a.chars().count().max(c.b.chars().count()).clamp(3,18)as u8;}if c.operation==Operation::Divide{c.blank_rows=c.blank_rows.max(6);}ui.ctx().data_mut(|d|d.insert_temp(key,signature));}

    
    ui.collapsing("Réglages des cases", |ui| {
      ui.horizontal_wrapped(|ui| {
        ui.label("Cases par nombre");
        ui.add(egui::DragValue::new(&mut c.columns).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(3..=18));
        ui.label("Lignes à remplir");
        ui.add(egui::DragValue::new(&mut c.blank_rows).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(2..=12));
        ui.checkbox(&mut c.grid, "Quadrillage");
      });
    });
    if let Err(error) = c.validate() {
        ui.colored_label(Color32::from_rgb(165, 55, 40), error);
        return;
    }
    // Preview the actual editable table through the document renderer.
    let key = egui::Id::new("operation-scaffold-preview");
    let signature = serde_json::to_string(c).unwrap_or_default();
    let cached = ui
        .ctx()
        .data(|d| d.get_temp::<(String, std::sync::Arc<[u8]>)>(key));
    let bytes = cached
        .filter(|(s, _)| s == &signature)
        .map(|(_, b)| b)
        .or_else(|| {
            let table = c.table().ok()?;
            let mut doc = wordcraft_doc::Document::new();
            doc.last_section.page_w = table.grid.iter().sum::<f32>() + 24.;
            doc.last_section.page_h = table.rows.len() as f32 * 42. + 60.;
            doc.last_section.margin_left = 12.;
            doc.last_section.margin_right = 12.;
            doc.last_section.margin_top = 12.;
            doc.last_section.margin_bottom = 12.;
            doc.body = vec![std::sync::Arc::new(wordcraft_doc::Block::Table(table))];
            let mut session = Session::new(doc);
            let layout = session.layout();
            let png = wordcraft_engine::render::render_page(
                &session.doc,
                layout.pages.first()?,
                1.5,
                &Default::default(),
            )
            .to_png();
            let data: std::sync::Arc<[u8]> = trim_preview(png).into();
            ui.ctx()
                .data_mut(|d| d.insert_temp(key, (signature.clone(), data.clone())));
            Some(data)
        });
    if let Some(bytes)=bytes {
        let id=ui.id().with("operation-preview-zoom");let mut zoom=ui.ctx().data(|d|d.get_temp::<f32>(id)).unwrap_or(1.);
        ui.horizontal(|ui|{ui.label("Aperçu");if ribbon::control(ui,"edu-zoom-out","","Réduire l’aperçu",false).clicked(){zoom=(zoom/1.2).max(0.5);}ui.label(format!("{:.0} %",zoom*100.));if ribbon::control(ui,"edu-zoom-in","","Agrandir les retenues et les virgules",false).clicked(){zoom=(zoom*1.2).min(3.);} });
        ui.ctx().data_mut(|d|d.insert_temp(id,zoom));
        let size=image::load_from_memory(&bytes).map(|i|egui::vec2(i.width()as f32,i.height()as f32)).unwrap_or(egui::vec2(200.,200.))*zoom;
        let size=size*(ui.available_width()/size.x).min(1.);
        egui::ScrollArea::both().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).id_salt("operation-preview-pan").max_height((ui.ctx().content_rect().height()*0.30).clamp(150.,280.)).show(ui,|ui|{
            ui.add(egui::Image::from_bytes(format!("bytes://operation/{}",signature),bytes).fit_to_exact_size(size));
        });
    }
    ui.collapsing("Comment remplir ?", |ui| {ui.label("Un chiffre par case. Tab change de case. Aucun résultat n’est calculé."); if c.dys{ui.label("Unité bleue · dizaines et dixièmes rouges · centaines et centièmes verts");}});
}
