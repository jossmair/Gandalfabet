//! One mouse canvas and one explicit commit for editable concept diagrams.
use super::*;
use gandalfabet::diagrams::{COLORS, Diagram};
pub(super) struct Draft {
    pub model: Diagram,
    selected: usize,
    link: Option<u32>,
    error: String,
}
impl From<Diagram> for Draft {
    fn from(model: Diagram) -> Self {
        Self {
            model,
            selected: 0,
            link: None,
            error: String::new(),
        }
    }
}
impl App {
    pub(super) fn diagram_dialog(&mut self, ctx: &egui::Context, d: &mut Draft) -> bool {
        let (mut close, mut apply) = (false, false);
        let modal = egui::Modal::new(egui::Id::new("concept-map"))
            .backdrop_color(Color32::from_rgba_unmultiplied(30, 49, 73, 12))
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(16.)
                    .inner_margin(18.),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 80.).clamp(280., 720.));
                ui.horizontal(|ui| {
                    let badge = ui.allocate_space(egui::vec2(34., 34.)).1;
                    glyph::paint(ui, "edu-mind-map", badge);
                    ui.label(RichText::new(if d.model.edges.iter().any(|e|e.arrow){"Mon algorigramme"}else{"Ma carte mentale"}).size(21.).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close = ribbon::control(ui, "close", "", "Fermer sans appliquer", false)
                            .clicked();
                    });
                });
                let scroll = egui::ScrollArea::vertical()
                    .id_salt("diagram-body")
                    .max_height((ctx.content_rect().height() - 165.).max(120.))
                    .show(ui, |ui| {
                        d.selected = d.selected.min(d.model.nodes.len().saturating_sub(1));
                        ui.horizontal_wrapped(|ui| {
                            ui.menu_button("Modèles",|ui|{if ui.button("Recommencer : carte mentale").clicked(){d.model=Diagram::default();d.selected=0;d.link=None;ui.close();}if ui.button("Recommencer : schéma en blocs").clicked(){d.model=Diagram::flow();d.selected=0;d.link=None;ui.close();}});
                            if ribbon::action(
                                ui,
                                "edu-add",
                                if d.model.edges.iter().any(|e|e.arrow){"Étape"}else{"Idée"},
                                "Ajouter une idée reliée à l’idée sélectionnée",
                                d.model.nodes.len() < 32,
                            )
                            .clicked()
                            {
                                match d.model.add(d.selected) {
                                    Ok(i) => d.selected = i,
                                    Err(e) => d.error = e,
                                }
                            }
                            if ribbon::action(
                                ui,
                                "delete",
                                "Retirer",
                                "Retirer l’idée sélectionnée",
                                d.model.nodes.len() > 1,
                            )
                            .clicked()
                            {
                                match d.model.remove(d.selected) {
                                    Ok(()) => d.selected = d.selected.saturating_sub(1),
                                    Err(e) => d.error = e,
                                }
                            }
                            if ribbon::control(
                                ui,
                                "edu-connect",
                                "Relier",
                                "Clique ensuite sur une autre idée",
                                d.link.is_some(),
                            )
                            .clicked()
                            {
                                d.link = if d.link.is_some() {
                                    None
                                } else {
                                    d.model.nodes.get(d.selected).map(|n| n.id)
                                };
                            }
                            ui.label("Largeur");
                            ui.add(
                                egui::DragValue::new(&mut d.model.width_cm)
                                    .range(3. ..=24.)
                                    .speed(0.2)
                                    .suffix(" cm")
                                    .custom_formatter(|n, r| {
                                        egui::emath::format_with_decimals_in_range(n, r)
                                            .replace('.', ",")
                                    })
                                    .custom_parser(|s| s.replace(',', ".").parse().ok()),
                            );
                        });
                        ui.label(if d.link.is_some() {
                            "Clique sur l’idée à relier · Échap pour annuler le lien"
                        } else {
                            "Glisse les éléments · clique pour changer le texte"
                        });
                        let h = (ui.available_width() * 0.6)
                            .min((ctx.content_rect().height() * 0.32).clamp(160.,260.));
                        let r = ui.allocate_space(egui::vec2(ui.available_width(), h)).1;
                        ui.painter()
                            .rect_filled(r, 12., Color32::from_rgb(247, 249, 253));
                        let scale = (r.width() / 600.).min(r.height() / 360.);
                        let scene = egui::Rect::from_center_size(
                            r.center(),
                            egui::vec2(600. * scale, 360. * scale),
                        );
                        if let Ok(g) = d.model.graphic() {
                            super::visual_tools::paint_graphic(ui, &g, scene);
                        }
                        for i in 0..d.model.nodes.len() {
                            let n = &d.model.nodes[i];
                            let id = n.id;
                            let rect = egui::Rect::from_center_size(
                                scene.min + egui::vec2(n.x, n.y) * scale,
                                egui::vec2(160., d.model.node_height()) * scale,
                            );
                            let hit = ui
                                .interact(
                                    rect,
                                    ui.id().with(("diagram-node", id)),
                                    egui::Sense::click_and_drag(),
                                )
                                .on_hover_cursor(if d.link.is_some() {
                                    egui::CursorIcon::Crosshair
                                } else {
                                    egui::CursorIcon::Grab
                                });
                            ctx.data_mut(|v| {
                                v.insert_temp(egui::Id::new(("diagram-node", i)), rect)
                            });
                            if i == d.selected {
                                ui.painter().rect_stroke(
                                    rect.expand(3.),
                                    8.,
                                    egui::Stroke::new(1.5, BLUE),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            if hit.clicked() {
                                if let Some(from) = d.link.take() {
                                    if from != id
                                        && !d
                                            .model
                                            .edges
                                            .iter()
                                            .any(|e| e.from == from && e.to == id)
                                    {
                                        d.model.edges.push(gandalfabet::diagrams::Edge {
                                            from,
                                            to: id,
                                            arrow: false, label: String::new(),
                                        });
                                    }
                                }
                                d.selected = i;
                            }
                            if hit.double_clicked(){ctx.memory_mut(|m|m.request_focus(egui::Id::new("diagram-text-editor")));}
                            let drag = ui.id().with(("diagram-drag", id));
                            if hit.drag_started() {
                                d.selected = i;
                                ctx.data_mut(|v| v.insert_temp(drag, [n.x, n.y]));
                            }
                            if hit.dragged() {
                                if let Some(start) = ctx.data(|v| v.get_temp::<[f32; 2]>(drag)) {
                                    let delta = hit.drag_delta() / scale;
                                    d.model.nodes[i].x = (start[0] + delta.x).clamp(80., 520.);
                                    d.model.nodes[i].y = (start[1] + delta.y).clamp(40., 320.);
                                    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                                }
                            }
                        }
                        if let Some(n) = d.model.nodes.get_mut(d.selected) {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(if d.model.edges.iter().any(|e|e.arrow){"Étape"}else{"Idée"});
                                ui.add(
                                    egui::TextEdit::singleline(&mut n.text)
                                        .id(egui::Id::new("diagram-text-editor"))
                                        .char_limit(32)
                                        .desired_width((ui.available_width() - 260.).clamp(120.,420.)),
                                );
                                egui::ComboBox::from_id_salt("node-shape")
                                    .selected_text(
                                        ["Encadré", "Ovale", "Losange", "Entrée/sortie"][n.shape as usize],
                                    )
                                    .show_ui(ui, |ui| {
                                        for (i, name) in
                                            ["Encadré", "Ovale", "Losange", "Entrée/sortie"].iter().enumerate()
                                        {
                                            ui.selectable_value(&mut n.shape, i as u8, *name);
                                        }
                                    });
                                egui::ComboBox::from_id_salt("node-color")
                                    .selected_text("Couleur")
                                    .show_ui(ui, |ui| {
                                        for (i, c) in COLORS.iter().enumerate() {
                                            let label = [
                                                "Bleu",
                                                "Vert",
                                                "Violet",
                                                "Orange",
                                                "Framboise",
                                                "Turquoise",
                                                "Olive",
                                                "Ardoise",
                                            ][i];
                                            if ui
                                                .selectable_label(
                                                    n.color == i,
                                                    RichText::new(label)
                                                        .color(Color32::from_rgb(c[0], c[1], c[2])),
                                                )
                                                .clicked()
                                            {
                                                n.color = i;
                                                ui.close();
                                            }
                                        }
                                    });
                            });
                        }
                        egui::CollapsingHeader::new("Liens et flèches").show(ui, |ui| {
                            let mut remove = None;
                            for (i, e) in d.model.edges.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    let a = d
                                        .model
                                        .nodes
                                        .iter()
                                        .find(|n| n.id == e.from)
                                        .map(|n| n.text.as_str())
                                        .unwrap_or("?");
                                    let b = d
                                        .model
                                        .nodes
                                        .iter()
                                        .find(|n| n.id == e.to)
                                        .map(|n| n.text.as_str())
                                        .unwrap_or("?");
                                    ui.label(format!("{a} → {b}"));
                                    ui.checkbox(&mut e.arrow, "Flèche");
                                    ui.add(egui::TextEdit::singleline(&mut e.label).hint_text("Oui / Non").char_limit(16).desired_width(90.));
                                    if ribbon::control(ui, "delete", "", "Retirer ce lien", false)
                                        .clicked()
                                    {
                                        remove = Some(i);
                                    }
                                });
                            }
                            if let Some(i) = remove {
                                d.model.edges.remove(i);
                            }
                        });
                        if !d.error.is_empty() {
                            ui.colored_label(Color32::from_rgb(155, 62, 35), &d.error);
                        }
                        if let Err(e)=d.model.validate(){ui.colored_label(Color32::from_rgb(155,62,35),e);}
                    });
                super::scroll_hint::paint(
                    ui,
                    scroll.inner_rect,
                    scroll.content_size.y > scroll.inner_rect.height() + scroll.state.offset.y + 2.,
                );
                ui.separator();
                ui.horizontal(|ui| {
                    close |= ui.button("Annuler").clicked();
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        apply = ribbon::primary(
                            ui,
                            if gandalfabet::diagrams::selected(&self.word.session).is_some() {
                                "Appliquer"
                            } else {
                                "Insérer"
                            },
                            d.model.validate().is_ok(),
                        )
                        .clicked();
                    });
                });
            });
        if d.link.is_some() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            d.link = None;
            return false;
        }
        if apply {
            match gandalfabet::diagrams::apply(&mut self.word.session, &d.model) {
                Ok(()) => return true,
                Err(e) => d.error = e,
            }
        }
        close || modal.should_close()
    }
}
