//! Shared mouse/keyboard workshop for the structured figures.
use super::*;
use gandalfabet::school_figures::{self, Kind, Model};
fn number(ui: &mut egui::Ui, label: &str, v: &mut f32, min: f32, max: f32) {
    ui.label(label);
    ui.add(
        egui::DragValue::new(v)
            .range(min..=max)
            .speed(0.1)
            .custom_formatter(|v, _| school_figures::num(v as f32))
            .custom_parser(|s| s.trim().replace(',', ".").parse().ok()),
    );
}
impl App {
    pub(super) fn school_workshop(&mut self, ctx: &egui::Context, m: &mut Model) -> bool {
        let mut close = false;
        let mut apply = false;
        let modal = egui::Modal::new(egui::Id::new("school-workshop"))
            .area(
                egui::Modal::default_area(egui::Id::new("school-workshop"))
                    .anchor(egui::Align2::CENTER_TOP, egui::vec2(0., 60.)),
            )
            .backdrop_color(Color32::from_rgba_unmultiplied(20, 40, 70, 12))
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(16.)
                    .inner_margin(18.),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 80.).clamp(260., 650.));
                ui.horizontal(|ui| {
                    let r = ui.allocate_space(egui::vec2(30., 30.)).1;
                    glyph::paint(ui, m.kind.icon(), r);
                    ui.heading(m.kind.title());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close = ribbon::control(ui, "close", "", "Fermer", false).clicked();
                    });
                });
                let out = egui::ScrollArea::vertical()
                    .id_salt("school-workshop-body")
                    .max_height((ctx.content_rect().height() - 235.).clamp(130., 610.))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            number(
                                ui,
                                "Largeur (cm)",
                                &mut m.width_cm,
                                3.,
                                (self.word.session.doc.last_section.text_width() * 2.54 / 72.)
                                    .clamp(3., 24.),
                            );
                            match m.kind {
                                Kind::NumberLine => {
                                    number(ui, "Départ", &mut m.start, -1000., 1000.);
                                    number(ui, "Pas", &mut m.step, 0.01, 1000.);
                                }
                                Kind::Protractor => number(ui, "Angle (°)", &mut m.angle, 0., 180.),
                                _ => {}
                            }
                        });
                        if matches!(
                            m.kind,
                            Kind::FractionBar | Kind::FractionDisk | Kind::NumberLine
                        ) {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(if m.kind == Kind::NumberLine {
                                    "Intervalles"
                                } else {
                                    "Parts égales"
                                });
                                egui::ComboBox::from_id_salt("school-parts")
                                    .selected_text(m.count.to_string())
                                    .show_ui(ui, |ui| {
                                        for n in 1..=20 {
                                            ui.selectable_value(&mut m.count, n, n.to_string());
                                        }
                                    });
                                m.filled = m.filled.min(m.count);
                                ui.label(if m.kind == Kind::NumberLine {
                                    "Position"
                                } else {
                                    "Parts colorées"
                                });
                                egui::ComboBox::from_id_salt("school-filled")
                                    .selected_text(m.filled.to_string())
                                    .show_ui(ui, |ui| {
                                        for n in 0..=m.count {
                                            ui.selectable_value(&mut m.filled, n, n.to_string());
                                        }
                                    });
                            });
                        }
                        if m.kind == Kind::Net {
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut m.variant, 0, "Cube");
                                ui.selectable_value(&mut m.variant, 1, "Pavé droit");
                            });
                            ui.label("Patron schématique · sans languettes de collage");
                        }
                        if m.kind == Kind::Transform {
                            let mut n = m.points.len();
                            egui::ComboBox::from_id_salt("transform-shape")
                                .selected_text(if n == 3 { "Triangle" } else { "Quadrilatère" })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut n, 3, "Triangle");
                                    ui.selectable_value(&mut n, 4, "Quadrilatère");
                                });
                            if n != m.points.len() {
                                m.points.truncate(3);
                                if n == 4 {
                                    m.points.push([130., 140.]);
                                    if m.labels.len() < 4 {
                                        m.labels.push("D".into());
                                    }
                                }
                            }
                            ui.horizontal_wrapped(|ui| {
                                for (i, name) in [
                                    "Symétrie axiale",
                                    "Symétrie centrale",
                                    "Translation",
                                    "Rotation",
                                ]
                                .iter()
                                .enumerate()
                                {
                                    if ui
                                        .selectable_value(&mut m.variant, i as u8, *name)
                                        .clicked()
                                        && i == 2
                                    {
                                        m.start = 80.;
                                        m.step = 25.;
                                    }
                                }
                            });
                            if m.variant == 2 {
                                ui.horizontal(|ui| {
                                    let factor = m.width_cm / 600.;
                                    let mut dx = m.start * factor;
                                    let mut dy = m.step * factor;
                                    number(ui, "Droite (+), cm", &mut dx, -5., 5.);
                                    number(ui, "Haut (+), cm", &mut dy, -5., 5.);
                                    m.start = dx / factor;
                                    m.step = dy / factor;
                                });
                            }
                            if m.variant == 3 {
                                ui.horizontal(|ui| {
                                    number(ui, "Angle (°)", &mut m.angle, -180., 180.)
                                });
                            }
                        }
                        if m.kind == Kind::Circuit {
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut m.variant, 0, "En série");
                                ui.selectable_value(&mut m.variant, 1, "En dérivation");
                            });
                            ui.menu_button("+ Composant", |ui| {
                                for (c, label) in [
                                    "Lampe",
                                    "Résistance",
                                    "Moteur",
                                    "Interrupteur ouvert",
                                    "Interrupteur fermé",
                                ]
                                .iter()
                                .enumerate()
                                {
                                    let icon = [
                                        "lab-lamp",
                                        "lab-resistor",
                                        "lab-motor",
                                        "lab-switch-open",
                                        "lab-switch-closed",
                                    ][c];
                                    if ui
                                        .add_enabled_ui(
                                            m.components.len() < if m.variant == 1 { 3 } else { 8 },
                                            |ui| ribbon::control(ui, icon, label, label, false),
                                        )
                                        .inner
                                        .clicked()
                                    {
                                        m.components.push(c as u8);
                                        ui.close();
                                    }
                                }
                            });
                            ui.label("Schéma modifiable · sans simulation électrique");
                        }
                        ui.label(match m.kind {
                            Kind::Transform => "Glisse les sommets pour ajuster la figure.",
                            Kind::NumberLine => {
                                "Clique ou glisse sur la droite pour placer le point."
                            }
                            Kind::FractionBar | Kind::FractionDisk => {
                                "Clique sur les parts à colorer."
                            }
                            Kind::Protractor => "Clique ou glisse pour régler le côté rouge.",
                            _ => "Double-clic dans le cours pour rouvrir ces réglages.",
                        });
                        let graphic = m.preview();
                        if let Ok(g) = graphic {
                            let width =
                                ui.available_width()
                                    .min(if ctx.content_rect().height() <= 700. {
                                        340.
                                    } else {
                                        600.
                                    });
                            let scale = width / 600.;
                            let (rect, response) = ui.allocate_exact_size(
                                egui::vec2(width, width * 320. / 600.),
                                egui::Sense::click_and_drag(),
                            );
                            ctx.data_mut(|d| d.insert_temp(egui::Id::new("school-preview"), rect));
                            ui.painter()
                                .rect_filled(rect, 10., Color32::from_rgb(247, 250, 254));
                            super::visual_tools::paint_graphic(ui, &g, rect);
                            if matches!(
                                m.kind,
                                Kind::FractionBar
                                    | Kind::FractionDisk
                                    | Kind::NumberLine
                                    | Kind::Protractor
                            ) {
                                let r = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                                if r.clicked() || r.dragged() {
                                    if let Some(pos) = r.interact_pointer_pos() {
                                        let p = (pos - rect.min) / scale;
                                        match m.kind {
                                            Kind::FractionBar => {
                                                m.filled = (((p.x - 40.) / 520. * m.count as f32)
                                                    .floor()
                                                    + 1.)
                                                    .clamp(0., m.count as f32)
                                                    as u8
                                            }
                                            Kind::NumberLine => {
                                                m.filled = ((p.x - 50.) / 480. * m.count as f32)
                                                    .round()
                                                    .clamp(0., m.count as f32)
                                                    as u8
                                            }
                                            Kind::FractionDisk => {
                                                let a = (p.y - 155.).atan2(p.x - 300.)
                                                    + std::f32::consts::FRAC_PI_2;
                                                let a = a.rem_euclid(std::f32::consts::TAU);
                                                m.filled = (a / std::f32::consts::TAU
                                                    * m.count as f32)
                                                    .floor()
                                                    as u8
                                                    + 1;
                                            }
                                            Kind::Protractor => {
                                                m.angle =
                                                    ((265. - p.y).atan2(p.x - 300.).to_degrees())
                                                        .clamp(0., 180.)
                                            }
                                            _ => {}
                                        }
                                    }
                                }
                            }
                            if m.kind == Kind::Transform {
                                for (i, p) in m.points.iter_mut().enumerate() {
                                    let point = rect.min + egui::vec2(p[0], p[1]) * scale;
                                    ui.painter().circle_filled(point, 4., BLUE);
                                    let hit = ui
                                        .interact(
                                            egui::Rect::from_center_size(
                                                point,
                                                egui::vec2(22., 22.),
                                            ),
                                            ui.id().with(("lab-point", i)),
                                            egui::Sense::drag(),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::Grab);
                                    if hit.dragged() {
                                        if let Some(pos) = hit.interact_pointer_pos() {
                                            let q = (pos - rect.min) / scale;
                                            *p = [q.x.clamp(30., 570.), q.y.clamp(35., 285.)];
                                        }
                                    }
                                }
                            }
                        } else if let Err(e) = graphic {
                            ui.colored_label(Color32::DARK_RED, e);
                        }
                        if m.kind == Kind::Transform {
                            if let Err(e) = m.graphic() {
                                ui.colored_label(Color32::DARK_RED, e);
                            }
                        }
                        match m.kind {
                            Kind::Probability => {
                                let (issues, probs) = m.labels.split_at_mut(6);
                                for (i, (issue, prob)) in
                                    issues.iter_mut().zip(probs.iter_mut()).enumerate()
                                {
                                    ui.horizontal(|ui| {
                                        ui.label(format!("{}.", i + 1));
                                        ui.add(
                                            egui::TextEdit::singleline(issue)
                                                .hint_text("Issue")
                                                .desired_width(160.)
                                                .char_limit(20),
                                        );
                                        ui.label("Probabilité");
                                        ui.add(
                                            egui::TextEdit::singleline(prob)
                                                .hint_text("À compléter")
                                                .desired_width(120.)
                                                .char_limit(20),
                                        );
                                    });
                                }
                            }
                            Kind::Circuit => {
                                let mut remove = None;
                                for (i, c) in m.components.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(format!(
                                            "{} · {}",
                                            i + 1,
                                            [
                                                "Lampe",
                                                "Résistance",
                                                "Moteur",
                                                "Interrupteur ouvert",
                                                "Interrupteur fermé"
                                            ][*c as usize]
                                        ));
                                        if ribbon::control(
                                            ui,
                                            "delete",
                                            "Retirer",
                                            "Retirer ce composant",
                                            false,
                                        )
                                        .clicked()
                                        {
                                            remove = Some(i);
                                        }
                                    });
                                }
                                if let Some(i) = remove {
                                    m.components.remove(i);
                                }
                            }
                            Kind::NumberLine => {
                                ui.horizontal(|ui| {
                                    ui.label("Nom du point");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut m.labels[0]).char_limit(12),
                                    );
                                });
                            }
                            _ => {}
                        }
                    });
                super::scroll_hint::paint(
                    ui,
                    out.inner_rect,
                    out.content_size.y > out.inner_rect.height() + out.state.offset.y + 2.,
                );
                ui.separator();
                ui.horizontal(|ui| {
                    if ribbon::control(ui, "edu-cancel", "Annuler", "Fermer sans insérer", false)
                        .clicked()
                    {
                        close = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        apply = ribbon::primary(
                            ui,
                            if school_figures::selected(&self.word.session).is_some() {
                                "Appliquer"
                            } else {
                                "Insérer"
                            },
                            m.graphic().is_ok(),
                        )
                        .clicked();
                    });
                });
            });
        close |= modal.should_close();
        if apply {
            let result = school_figures::apply(&mut self.word.session, m);
            let ok = result.is_ok();
            self.message(result, "Schéma ajouté · double-clic pour modifier");
            close |= ok;
        }
        close
    }
}

impl App {
    pub(super) fn statistics_workshop(&mut self, ctx: &egui::Context, series: &mut String) -> bool {
        let mut close = false;
        let modal=egui::Modal::new(egui::Id::new("statistics-workshop")).area(egui::Modal::default_area(egui::Id::new("statistics-workshop")).anchor(egui::Align2::CENTER_TOP,egui::vec2(0.,60.))).backdrop_color(Color32::from_rgba_unmultiplied(20,40,70,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(16.).inner_margin(18.)).show(ctx,|ui|{ui.set_width((ctx.content_rect().width()-90.).clamp(250.,550.));ui.horizontal(|ui|{let r=ui.allocate_space(egui::vec2(28.,28.)).1;glyph::paint(ui,"graph",r);ui.heading("Statistiques · ma série");});ui.label("Sépare les valeurs par ; · utilise la virgule pour les décimaux.");ui.add(egui::TextEdit::multiline(series).char_limit(10000).desired_width(ui.available_width()).desired_rows(3));let values=series.split(';').map(|s|s.trim().replace(',',".").parse::<f64>()).collect::<Result<Vec<_>,_>>();let result=values.ok().and_then(|v|gandalfabet::statistics::summarize(&v).ok());if let Some(s)=result{let text=format!("Série : {}\nEffectif : {}\nMoyenne : {:.4}\nMédiane : {:.4}\nÉtendue : {:.4}",series,s.count,s.mean,s.median,s.range).replace('.',",");for line in text.lines().skip(1){ui.label(line);}ui.label("Chaque valeur compte une fois · résultats arrondis à quatre décimales.");if ribbon::primary(ui,"Insérer le bilan",true).clicked(){self.command("text.insert",json!({"text":text}));close=true;}}else{ui.colored_label(Color32::DARK_RED,"Vérifie ta série de nombres.");}if ribbon::control(ui,"edu-cancel","Fermer","Fermer sans insérer",false).clicked(){close=true;}});
        close || modal.should_close()
    }
}
