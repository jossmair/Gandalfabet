//! Focused, responsive editors with a live preview and a fixed action row.
use super::*;
use dialogs::Dialog;
use gandalfabet::{blocks, pedagogy};
use wordcraft_doc::props::Rgb;
fn rgb(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}
fn label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).strong().color(INK));
}
fn field(ui: &mut egui::Ui, value: &mut String, hint: &str) {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(ui.available_width())
            .margin(egui::vec2(9., 8.)),
    );
}
fn checkbox(ui: &mut egui::Ui, value: &mut bool, text: &str) {
    ui.scope(|ui| {
        let v = ui.visuals_mut();
        v.widgets.inactive.corner_radius = 3.into();
        v.widgets.hovered.corner_radius = 3.into();
        v.widgets.active.corner_radius = 3.into();
        ui.checkbox(value, text);
    });
}
fn input_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(Color32::from_rgb(247, 249, 252))
        .corner_radius(10.)
        .inner_margin(10.)
}
impl App {
    pub(super) fn design_dialog(&mut self, ctx: &egui::Context, dialog: &mut Dialog) -> bool {
        let mut close = ctx.input(|i|i.key_pressed(egui::Key::Escape));
        let mut apply = false;
        let (title, subtitle, icon, action) = match dialog {
            Dialog::Header(_) => (
                "Bandeau et classement",
                "Les repères de votre page.",
                "header",
                "Appliquer",
            ),
            Dialog::Box(_) => (
                "Mon encadré",
                "Un repère clair dans votre cours.",
                "frame",
                "Appliquer",
            ),
            Dialog::Formula { .. } => (
                "Une formule",
                "Choisissez une forme, puis complétez-la.",
                "formula",
                "Insérer",
            ),
            Dialog::Calculation(_) => (
                "Poser une opération",
                "Des cases pour écrire ton raisonnement.",
                "calculation",
                "Poser sur la feuille",
            ),
            Dialog::Table { .. } => (
                "Un tableau",
                "Choisissez le nombre de lignes et de colonnes.",
                "table",
                "Insérer",
            ),
            Dialog::Page { .. } => (
                "Ma page",
                "L’espace pour écrire, à votre rythme.",
                "layout",
                "Appliquer",
            ),
            Dialog::Timeline(_) => (
                "Une frise chronologique",
                "Des dates, des repères, une histoire.",
                "timeline",
                if gandalfabet::timeline::selected(&self.word.session).is_some(){"Appliquer"}else{"Insérer"},
            ),
            Dialog::Chart { .. } => (
                "Un graphique",
                "Comparez vos mesures en un regard.",
                "graph",
                "Insérer",
            ),
            _ => return true,
        };
        let response = egui::Modal::new(egui::Id::new("ecr-design-dialog"))
            .area(egui::Modal::default_area(egui::Id::new("ecr-design-dialog")).anchor(egui::Align2::CENTER_TOP,egui::vec2(0.,60.)))
            .backdrop_color(Color32::from_rgba_unmultiplied(30, 49, 73, 12))
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(egui::Stroke::new(0.8, Color32::from_rgb(227, 232, 240)))
                    .corner_radius(16.)
                    .inner_margin(20.),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 88.).clamp(260., 500.));
                ui.spacing_mut().item_spacing = egui::vec2(10., 9.);
                ui.horizontal(|ui| {
                    let badge = ui.allocate_space(egui::vec2(34., 34.)).1;
                    ui.painter()
                        .rect_filled(badge, 12., Color32::from_rgb(237, 243, 255));
                    glyph::paint(ui, icon, badge.shrink(9.));
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).size(19.).strong());
                        ui.response().on_hover_text(subtitle);
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        if ribbon::control(ui, "close", "", "Fermer", false).clicked() {
                            close = true;
                        }
                    });
                });
                ui.add_space(6.);
                let scroll=egui::ScrollArea::vertical()
                    .id_salt("design-dialog-scroll")
                    .max_height((ctx.content_rect().height() - 270.).clamp(100., 480.))
                    .show(ui, |ui| match dialog {
                        Dialog::Header(s) => header_fields(ui, s, self.prefs.space.as_deref()),
                        Dialog::Box(style) => box_fields(ui, style),
                        Dialog::Formula { kind, a, b } => {
                            super::tool_fields::formula(ui, kind, a, b,&self.font)
                        }
                        Dialog::Calculation(c) => super::tool_fields::calculation(ui, c, &mut apply),
                        Dialog::Table { rows, cols } => super::tool_fields::table(ui, rows, cols),
                        Dialog::Timeline(t) => super::visual_tools::timeline_fields(ui, t),
                        Dialog::Chart { labels, values, line, options } => {
                            super::visual_tools::chart_fields(ui, labels, values, line, options)
                        }
                        Dialog::Page {
                            margin,
                            line,
                            spacing,
                        } => {super::tool_fields::page(ui, margin, line, spacing);let mut kind=ui.ctx().data(|d|d.get_temp::<usize>(egui::Id::new("page-paper-choice"))).unwrap_or_else(||gandalfabet::paper::current(&self.word.session.doc));ui.label("Fond de page · imprimable");egui::ComboBox::from_id_salt("paper-kind").selected_text(gandalfabet::paper::NAMES[kind.min(3)]).show_ui(ui,|ui|{for(i,name)in gandalfabet::paper::NAMES.iter().enumerate(){ui.selectable_value(&mut kind,i,*name);}});ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("page-paper-choice"),kind));},
                        _ => {}
                    });
                super::scroll_hint::paint(ui,scroll.inner_rect,scroll.content_size.y>scroll.inner_rect.height()+scroll.state.offset.y+2.);
                ui.add_space(8.);
                ui.separator();
                ui.add_space(5.);
                ui.horizontal(|ui| {
                    if ribbon::control(ui,"edu-cancel","Annuler","Fermer sans appliquer",false).clicked() {
                        close = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ready = super::tool_fields::ready(dialog);
                        let r = ribbon::primary(ui,action,ready);
                        ctx.data_mut(|d| {
                            d.insert_temp(egui::Id::new("ecr-design-apply-rect"), r.rect)
                        });
                        apply |= r.clicked();
                    });
                });
            });
        if close{ctx.data_mut(|d|d.remove::<usize>(egui::Id::new("page-paper-choice")));}
        if apply {
            let result = match dialog {
                Dialog::Header(s) => core::update_header(&mut self.word.session, s),
                Dialog::Box(style) => blocks::change(&mut self.word.session, style),
                Dialog::Formula { kind, a, b } => core::insert_equation_with_font(
                    &mut self.word.session,
                    &super::tool_fields::linear(*kind, a, b),
                    &self.font,
                ),
                Dialog::Table { rows, cols } => self
                    .word
                    .session
                    .run("insert.table", &json!({"rows":rows,"cols":cols}))
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
                Dialog::Calculation(c) => gandalfabet::arithmetic::apply(&mut self.word.session, c),
                Dialog::Timeline(t) => gandalfabet::timeline::apply(&mut self.word.session, t),
                Dialog::Chart { labels, values, line, options } => {
                    gandalfabet::charts::apply(&mut self.word.session,&gandalfabet::charts::Model{labels:labels.clone(),values:values.clone(),line:*line,options:options.clone()})
                }
                Dialog::Page {
                    margin,
                    line,
                    spacing,
                } => {
                    let kind=ctx.data_mut(|d|d.remove_temp::<usize>(egui::Id::new("page-paper-choice"))).unwrap_or_else(||gandalfabet::paper::current(&self.word.session.doc));
                    let paper=gandalfabet::paper::apply(&mut self.word.session,kind);
                    if let Err(e)=paper{Err(e)}else{
                    let pt = *margin * 72. / 25.4;
                    self.command(
                        "layout.margins",
                        json!({"top":pt,"bottom":pt,"left":pt,"right":pt}),
                    );
                    let mut settings=gandalfabet::dys::settings(&self.word.session.doc).unwrap_or_else(||self.prefs.dys.clone());settings.font=self.font.clone();settings.size=self.size;settings.line=*line;settings.letters=*spacing;settings.typography=true;settings.whole=true;self.prefs.dys=settings.clone();self.remember();self.start_dys(settings,false,ctx);
                    Ok(())
                    }
                }
                _ => Ok(()),
            };
            close = result.is_ok();
            self.message(result, "Modification appliquée");
        }
        if close||response.should_close(){ctx.data_mut(|d|d.remove::<usize>(egui::Id::new("page-paper-choice")));}
        close || response.should_close()
    }
}
fn header_fields(ui: &mut egui::Ui, s: &mut School, root: Option<&std::path::Path>) {
    if ui.ctx().content_rect().height() <= 700. { ui.collapsing("Aperçu du bandeau", |ui| banner_preview(ui,s)); } else { banner_preview(ui,s); }
    ui.add_space(4.);
    label(ui, "Matière");
    let previous = s.subject.clone();
    egui::ComboBox::from_id_salt("design-subject")
        .width(ui.available_width() - 12.)
        .height(300.)
        .selected_text(&s.subject)
        .show_ui(ui, |ui| {
            for name in core::SUBJECTS {
                ui.selectable_value(&mut s.subject, (*name).into(), *name);
            }
        });
    if previous != s.subject {
        if s.subject == core::BLANK {
            s.show_banner = false;
        } else if previous == core::BLANK {
            s.show_banner = true;
        }
    }
    if s.subject == core::BLANK {
        ui.add_space(8.);
        ui.label(
            RichText::new("Une feuille libre, sans illustration ni titre imposé.")
                .size(12.)
                .color(ribbon::MUTED),
        );
        return;
    }
    if s.subject == "Autre matière" || !core::SUBJECTS.contains(&s.subject.as_str()) {
        label(ui, "Nom de la matière");
        field(ui, &mut s.subject, "Ma matière");
    }
    ui.add_space(3.);
    label(ui, "Classement du cours");
    work_picker(ui, s, root);
    label(ui, "Chapitre");
    egui::ComboBox::from_id_salt("chapter-number")
        .width(90.)
        .height(240.)
        .selected_text(s.chapter.to_string())
        .show_ui(ui, |ui| {
            if s.chapter > 99 {
                let current = s.chapter;
                ui.selectable_value(&mut s.chapter, current, current.to_string());
            }
            for n in 1..=99 {
                ui.selectable_value(&mut s.chapter, n, n.to_string());
            }
        });
    ui.add_space(6.);
    label(ui, "Titre du cours · facultatif");
    field(ui, &mut s.title, "Ex. Le récit d’aventure");
    ui.add_space(4.);
    s.show_time=false;
    checkbox(ui, &mut s.show_date, "Date du cours");
    super::course_date::field(ui,&mut s.date);
    ui.add_space(5.);
    checkbox(
        ui,
        &mut s.show_banner,
        "Afficher le bandeau sur la première page",
    );
}
fn work_picker(ui: &mut egui::Ui, school: &mut School, root: Option<&std::path::Path>) {
    let mut kind = school.work_kind();
    let wide = ui.available_width() >= 360.;
    let width = if wide { (ui.available_width() - 12.) / 3. } else { ui.available_width() };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6., 6.);
        for (option, icon) in core::WorkKind::ALL.into_iter().zip(["book", "list", "edu-sheets"]) {
            let active = kind == option;
            let accent = Color32::from_rgb(89, 53, 146);
            let fill = if active { Color32::from_rgb(242, 236, 255) } else { Color32::WHITE };
            let border = if active { egui::Stroke::new(1.6, accent) } else { egui::Stroke::new(1., Color32::from_rgb(216, 222, 233)) };
            let r = ui.add_sized([width, if wide { 64. } else { 40. }],
                egui::Button::new("").fill(fill).stroke(border).corner_radius(10.));
            #[cfg(test)]
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("work-picker", option.label())), r.rect));
            r.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, ui.is_enabled(), active, option.label()));
            if r.hovered() && !active { ui.painter().rect_filled(r.rect.shrink(1.), 9., Color32::from_rgb(247,245,253)); }
            let center = r.rect.center();
            let at = if wide { center - egui::vec2(0., 11.) } else { r.rect.left_center() + egui::vec2(22., 0.) };
            glyph::paint(ui, icon, egui::Rect::from_center_size(at, egui::vec2(21.,21.)));
            ui.painter().text(center + egui::vec2(0., if wide { 14. } else { 0. }), egui::Align2::CENTER_CENTER,
                option.label(), egui::FontId::proportional(13.), if active { accent } else { INK });
            if active {
                let c = egui::pos2(r.rect.right()-15., if wide { r.rect.top()+15. } else { center.y });
                ui.painter().circle_filled(c, 8., accent);
                ui.painter().line(vec![c+egui::vec2(-4.,0.),c+egui::vec2(-1.,3.),c+egui::vec2(4.,-3.)],egui::Stroke::new(1.8,Color32::WHITE));
            }
            glyph::focus(ui, &r);
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { kind = option; }
        }
    });
    school.set_work_kind(kind);
    ui.horizontal_wrapped(|ui| {
        let rect = ui.allocate_space(egui::vec2(18.,18.)).1;
        glyph::paint(ui, "folder", rect);
        let category = match root {
            Some(root) => super::organizer_panel::preview(ui.ctx(), root, school)
                .ok().and_then(|path| path.parent()?.file_name()?.to_str().map(str::to_owned)),
            None => Some(gandalfabet::integrations::default_category(&school.subject).to_owned()),
        };
        if let Some(name) = category {
            ui.label(RichText::new(format!("{}   ›   {}", name, kind.folder())).size(13.).strong().color(INK));
        } else {
            ui.colored_label(Color32::from_rgb(146,72,23),"Dossier indisponible dans ce classeur");
        }
    });
}
fn banner_preview(ui: &mut egui::Ui, s: &School) {
    if !s.banner_visible() {
        input_frame().show(ui, |ui| {
            ui.label("Une page blanche, sans bandeau");
        });
        return;
    }
    let art = gandalfabet::subjects::for_subject(&s.subject);
    let w = ui.available_width();
    let h = w * core::BANNER_HEIGHT / 595.276;
    let r = ui.allocate_space(egui::vec2(w, h)).1;
    let crop = gandalfabet::subjects::background_crop(art.background, w, h);
    egui::Image::from_bytes(format!("bytes://background/{}", art.slug), art.background)
        .uv(egui::Rect::from_min_max(
            egui::pos2(crop[0], crop[1]),
            egui::pos2(1. - crop[2], 1. - crop[3]),
        ))
        .paint_at(ui, r);
    let boundary = r.left() + w * 224. / 595.276;
    let fade = w * 32. / 595.276;
    let mut previous: f32 = 0.;
    for n in 0..=16 {
        let target = 0.88 * ((n as f32 + 0.5) / 16.).min(1.);
        let alpha = ((target - previous) / (1. - previous).max(0.001)).clamp(0., 1.);
        let x = boundary - fade + n as f32 * fade / 16.;
        ui.painter().rect_filled(
            egui::Rect::from_min_max(egui::pos2(x, r.top()), r.right_bottom()),
            0.,
            Color32::from_white_alpha((alpha * 255.).round() as u8),
        );
        previous = target;
    }
    let x = r.left() + w * 0.4;
    ui.painter().text(
        egui::pos2(x, r.top() + h * 0.21),
        egui::Align2::LEFT_CENTER,
        &s.subject,
        egui::FontId::proportional(13.),
        rgb(s.color()),
    );
    let title = if s.title.trim().is_empty() {
        "Votre titre · facultatif"
    } else {
        &s.title
    };
    let galley = ui
        .painter()
        .layout(title.into(), egui::FontId::proportional(11.), INK, w * 0.54);
    ui.painter()
        .galley(egui::pos2(x, r.top() + h * 0.38), galley, INK);
    ui.painter().text(
        egui::pos2(x, r.top() + h * 0.75),
        egui::Align2::LEFT_CENTER,
        format!("Chapitre : {}", s.chapter),
        egui::FontId::proportional(10.),
        INK,
    );
}
fn box_fields(ui: &mut egui::Ui, style: &mut blocks::Appearance) {
    let t = pedagogy::theme(&style.model);
    egui::Frame::new()
        .fill(Color32::from_rgb(
            style.background[0],
            style.background[1],
            style.background[2],
        ))
        .stroke(egui::Stroke::new(
            0.7,
            rgb(pedagogy::outline(Rgb(
                style.border[0],
                style.border[1],
                style.border[2],
            ))),
        ))
        .corner_radius(style.radius)
        .inner_margin(14.)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes(
                        format!("bytes://box-preview/{}", t.icon),
                        pedagogy::icon_png(&style.model),
                    )
                    .fit_to_exact_size(egui::vec2(28., 28.)),
                );
                ui.label(
                    RichText::new(&style.title)
                        .size(16.)
                        .strong()
                        .color(Color32::from_rgb(
                            style.border[0],
                            style.border[1],
                            style.border[2],
                        )),
                );
            });
            ui.label(RichText::new("Votre texte reste entièrement modifiable.").size(12.));
        });
    ui.add_space(3.);
    label(ui, "Modèle");
    let previous = style.model.clone();
    egui::ComboBox::from_id_salt("design-box-model")
        .width(ui.available_width() - 12.)
        .selected_text(&style.model)
        .show_ui(ui, |ui| {
            for model in blocks::TEMPLATES {
                ui.selectable_value(&mut style.model, (*model).into(), *model);
            }
        });
    if style.model != previous {
        if style.title == previous {
            style.title = style.model.clone();
        }
        style.use_model_colors();
    }
    label(ui, "Titre de l’encadré");
    field(ui, &mut style.title, "Mon titre");
    ui.add_space(5.);
    egui::CollapsingHeader::new("Couleurs et bordure").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("Fond");
            ui.color_edit_button_srgb(&mut style.background);
            ui.label("Accent");
            ui.color_edit_button_srgb(&mut style.border);
        });
        ui.horizontal(|ui| {
            ui.label("Arrondi");
            ui.add(egui::Slider::new(&mut style.radius, 0. ..=16.).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).suffix(" pt"));
        });
        ui.horizontal(|ui| {
            ui.label("Bordure");
            ui.add(egui::Slider::new(&mut style.width, 0.5..=3.).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).suffix(" pt"));
        });
        if ribbon::control(ui,"edu-reset","","Rétablir les couleurs du modèle",false).clicked() {
            style.use_model_colors();
        }
    });
}
