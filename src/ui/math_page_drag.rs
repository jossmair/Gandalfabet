//! Bubble handles on the actual page. Commit once on release; Escape discards the ghost.
use super::*;
use gandalfabet::math_tables::{self, Model, Proportion};
#[derive(Clone)]
struct Drag {
    model: Proportion,
    selection: wordcraft_engine::Selection,
    revision: u64,
    index: usize,
    start: egui::Pos2,
    center: [f32; 2],
}
pub(super) fn dragging(ctx: &egui::Context, id: u64) -> bool {
    ctx.data(|d| {
        d.get_temp::<Drag>(egui::Id::new(("page-bubble-drag", id)))
            .is_some()
    })
}
impl App {
    pub(super) fn proportion_context(&mut self, ctx: &egui::Context) {
        let key = egui::Id::new(("page-bubble-drag", self.active_id));
        let mut active = ctx.data(|d| d.get_temp::<Drag>(key));
        if self.dialog.is_some()
            || self.pending.is_some()
            || ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            ctx.data_mut(|d| {
                d.remove::<Drag>(key);
            });
            return;
        }
        if active
            .as_ref()
            .is_some_and(|d| d.revision != self.word.session.rev())
        {
            ctx.data_mut(|d| {
                d.remove::<Drag>(key);
            });
            return;
        }
        if let Some(drag) = &active {
            if !ctx.input(|i| i.pointer.primary_down() || i.pointer.any_released()) {
                ctx.data_mut(|d| {
                    d.remove::<Drag>(key);
                });
                return;
            }
            self.word.session.sel = drag.selection.clone();
        }
        let selected = math_tables::selected(&self.word.session);
        let Some((path, Model::Proportion(mut model))) = selected else {
            ctx.data_mut(|d| {
                d.remove::<Drag>(key);
            });
            return;
        };
        if model.links.is_empty() {
            return;
        }
        let mut object_path = path.0.clone();
        object_path.extend([0, 0, 0]);
        let layout = self.word.session.layout();
        let scale = self.word.canvas.scale;
        let mut origin = None;
        for (page_index, page) in layout.pages.iter().enumerate() {
            let Some(screen) = self.word.canvas.page_rects.get(page_index) else {
                continue;
            };
            for item in &page.items {
                if let wordcraft_engine::layout::Placed::Graphic {
                    path: object, rect, ..
                }
                | wordcraft_engine::layout::Placed::Object {
                    path: object, rect, ..
                } = item
                {
                    if object.0 == object_path {
                        origin = Some(screen.min + egui::vec2(rect.x, rect.y) * scale);
                        break;
                    }
                }
            }
            if origin.is_some() {
                break;
            }
        }
        let Some(origin) = origin else {
            ctx.data_mut(|d| {
                d.remove::<Drag>(key);
            });
            return;
        };
        let clip = self.word.canvas.canvas_rect.unwrap_or(ctx.content_rect());
        if let Some(drag) = &mut active {
            if let Some(pos) = ctx.pointer_latest_pos() {
                let delta = (pos - drag.start) / scale;
                drag.model.move_bubble(
                    drag.index,
                    drag.center[0] + delta.x,
                    drag.center[1] + delta.y,
                );
            }
            if ctx.input(|i| i.pointer.any_released()) {
                self.word.session.sel = drag.selection.clone();
                let result = math_tables::apply(
                    &mut self.word.session,
                    &Model::Proportion(drag.model.clone()),
                );
                self.message(result, "Bulle déplacée · Ctrl+Z pour annuler");
                ctx.data_mut(|d| {
                    d.remove::<Drag>(key);
                });
                return;
            }
            model = drag.model.clone();
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        let mut start = None;
        let mut edit = false;
        egui::Area::new(egui::Id::new(("page-bubble-handles", self.active_id)))
            .order(egui::Order::Foreground)
            .fixed_pos(origin)
            .sense(egui::Sense::hover())
            .show(ctx, |ui| {
                ui.set_clip_rect(clip);
                ui.allocate_space(
                    egui::vec2(model.data_width(), model.annotation_height()) * scale,
                );
                for index in 0..model.links.len() {
                    let center = model.bubble_center(index);
                    let point = origin + egui::vec2(center[0], center[1]) * scale;
                    let rect = egui::Rect::from_center_size(
                        point,
                        egui::vec2(66. * scale, (24. * scale).max(32.)),
                    );
                    if !clip.contains_rect(rect) {
                        continue;
                    }
                    let response = ui
                        .interact(rect, ui.id().with(index), egui::Sense::click_and_drag())
                        .on_hover_cursor(egui::CursorIcon::Grab)
                        .on_hover_text(
                            "Glisser la bulle · double-clic pour modifier ses flèches et son texte",
                        );
                    ctx.data_mut(|d| {
                        d.insert_temp(egui::Id::new(("page-bubble-handle-rect", index)), rect)
                    });
                    if response.hovered() || active.as_ref().is_some_and(|d| d.index == index) {
                        ui.painter().rect_stroke(
                            rect.expand(2.),
                            12.,
                            egui::Stroke::new(2., BLUE),
                            egui::StrokeKind::Outside,
                        );
                    }
                    if active.as_ref().is_some_and(|d| d.index == index) {
                        let label = match &model.links[index] {
                            math_tables::ColumnLink::Operation { label, .. } => label.clone(),
                            math_tables::ColumnLink::Difference{first,second,..}=>format!("C{} − C{}",first+1,second+1),
                            math_tables::ColumnLink::Sum { first, second, .. } => {
                                format!("C{} + C{}", first + 1, second + 1)
                            }
                        };
                        ui.painter()
                            .rect_filled(rect, 10., Color32::from_rgb(221, 237, 255));
                        ui.painter().text(
                            point,
                            egui::Align2::CENTER_CENTER,
                            label,
                            egui::FontId::proportional(11. * scale),
                            BLUE,
                        );
                    }
                    if response.drag_started() && active.is_none() {
                        if let Some(pos) = response.interact_pointer_pos() {
                            start = Some(Drag {
                                model: model.clone(),
                                selection: self.word.session.sel.clone(),
                                revision: self.word.session.rev(),
                                index,
                                start: pos,
                                center,
                            });
                        }
                    }
                    if response.double_clicked() {
                        edit = true;
                    }
                }
            });
        if let Some(drag) = start.or(active) {
            ctx.data_mut(|d| d.insert_temp(key, drag));
        }
        if edit {
            self.dialog = Some(dialogs::Dialog::MathTable(Model::Proportion(model)));
        }
    }
}
