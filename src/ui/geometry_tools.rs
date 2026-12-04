//! Direct-manipulation geometry editor; changes reach the document only on Apply.
use super::*;
use gandalfabet::geometry::{self, Geometry};
#[derive(Clone)]
struct PageDrag {
    selection: Selection,
    revision: u64,
    start: egui::Pos2,
    page: usize,
    origin: [f32; 2],
    size: [f32; 2],
}
fn edge_distance(p: egui::Pos2, a: egui::Pos2, b: egui::Pos2) -> f32 {
    let v = b - a;
    let t = ((p - a).dot(v) / v.length_sq().max(1.)).clamp(0., 1.);
    p.distance(a + v * t)
}
impl App {
    pub(super) fn geometry_dialog(&mut self, ctx: &egui::Context, scene: &mut Geometry) -> bool {
        let active_id = egui::Id::new("geometry-active-figure");
        let active = ctx
            .data(|d| d.get_temp::<usize>(active_id))
            .unwrap_or(0)
            .min(scene.figure_count() - 1);
        let mut edited = scene.figure(active).clone();
        edited.extra.clear();
        edited.joins.clear();
        edited.width_cm = scene.width_cm;
        edited.square_cm = scene.square_cm;
        edited.snap = scene.snap;
        let g = &mut edited;
        let mut next_active = None;
        let mut add = None;
        let mut remove = false;
        let mut fuse = false;
        let mut release=false;
        let magnet_key=egui::Id::new("geometry-point-magnet");
        let mut magnet=ctx.data(|d|d.get_temp::<bool>(magnet_key)).unwrap_or(true);
        let mut close = false;
        let mut apply = false;
        let selected_id = egui::Id::new("geometry-selected-edge");
        let mut edge = ctx
            .data(|d| d.get_temp::<usize>(selected_id))
            .unwrap_or(0)
            .min(if g.points.len() == 2 {
                0
            } else {
                g.points.len() - 1
            });
        let response = egui::Modal::new(egui::Id::new("geometry-dialog"))
            .area(egui::Modal::default_area(egui::Id::new("geometry-dialog")).anchor(egui::Align2::CENTER_TOP,egui::vec2(0.,((ctx.content_rect().height()-830.)/2.).max(12.))))
            .backdrop_color(Color32::from_rgba_unmultiplied(30, 49, 73, 12))
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(18.)
                    .inner_margin(20.),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 80.).clamp(260., 830.));
                ui.horizontal(|ui| {
                    let badge = ui.allocate_space(egui::vec2(38., 38.)).1;
                    ui.painter()
                        .rect_filled(badge, 12., Color32::from_rgb(236, 243, 255));
                    glyph::paint(ui, "figure", badge.shrink(7.));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Mon atelier de géométrie").size(22.).strong());
                        ui.label(
                            RichText::new(
                                "Glisse les points et leurs noms.",
                            )
                            .size(12.)
                            .color(ribbon::MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close = ribbon::control(ui, "close", "", "Fermer sans appliquer", false)
                            .clicked();
                    });
                });
                let scroll=egui::ScrollArea::vertical()
                    .id_salt("geometry-body")
                    .max_height((ctx.content_rect().height() - 210.).max(110.))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Mes figures").strong());
                            for i in 0..scene.figure_count(){
                                if ui.selectable_label(i==active,format!("Figure {}",i+1)).clicked(){next_active=Some(i);}
                            }
                            let menu=ui.menu_button("     Figure",|ui|{for(kind,label)in geometry::KINDS{if ui.button(*label).clicked(){add=Some(*kind);ui.close();}}});glyph::paint(ui,"edu-add",egui::Rect::from_center_size(menu.response.rect.left_center()+egui::vec2(12.,0.),egui::vec2(18.,18.)));
                            if ribbon::action(ui,"edu-remove","","Retirer la figure sélectionnée",scene.figure_count()>1).clicked(){remove=true;}
                        });
                        ui.horizontal_wrapped(|ui| {
                            let badge=ui.allocate_space(egui::vec2(20.,20.)).1;glyph::paint(ui,"edu-width",badge);ui.response().on_hover_text("Largeur de la figure sur la feuille");
                            let maximum=self.word.session.doc.sections().first().map(|(_,p)|p.text_width()*2.54/72.).unwrap_or(17.).min(26.);
                            ui.add(egui::DragValue::new(&mut scene.width_cm).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(3. ..=maximum).speed(0.1).custom_parser(|s|s.trim().trim_end_matches("cm").trim().replace(',',".").parse::<f64>().ok()).suffix(" cm"));
                            egui::ComboBox::from_id_salt("geometry-scale").selected_text(format!("1 carreau = {} cm",scene.square_cm.to_string().replace('.',","))).show_ui(ui,|ui|{
                                for(value,label)in[(0.2,"5 carreaux = 1 cm"),(0.25,"4 carreaux = 1 cm"),(0.5,"2 carreaux = 1 cm"),(1.,"1 carreau = 1 cm"),(2.,"1 carreau = 2 cm")]{ui.selectable_value(&mut scene.square_cm,value,label);}
                            });
                            ribbon::toggle(ui,"edu-grid","Garder les petits carreaux à l’impression",&mut scene.show_grid);ribbon::toggle(ui,"edu-grid-snap","Aligner les points sur les petits carreaux",&mut scene.snap);
                            let toggle=ribbon::control(ui,"magnet","Points aimantés","Au relâchement, réunir les sommets proches en un point commun",magnet);if toggle.clicked(){magnet=!magnet;}
                            fuse=ribbon::control(ui,"edu-merge","Réunir","Réunir les points très proches",false).clicked();
                            if !scene.joins.is_empty(){ui.label(RichText::new(format!("{} point(s) commun(s)",scene.joins.len())).color(BLUE));}
                        });
                        ui.horizontal_wrapped(|ui| {
                            egui::ComboBox::from_id_salt("geometry-kind")
                                .selected_text(
                                    geometry::KINDS
                                        .iter()
                                        .find(|(k, _)| *k == g.kind)
                                        .unwrap()
                                        .1,
                                )
                                .show_ui(ui, |ui| {
                                    for (kind, label) in geometry::KINDS {
                                        if ui.selectable_label(g.kind == *kind, *label).clicked() {
                                            *g = Geometry::preset(*kind);
                                            edge = 0;
                                        }
                                    }
                                });
                            if ribbon::control(
                                ui,
                                "edu-reset",
                                "Recommencer",
                                "Repartir du modèle choisi",
                                false,
                            )
                            .clicked()
                            {
                                *g = Geometry::preset(g.kind);
                            }
                        });
                        g.width_cm=scene.width_cm;g.square_cm=scene.square_cm;g.snap=scene.snap;
                        ui.response().on_hover_text("Pour conserver les centimètres à l’impression : choisir taille réelle / 100 %.");
                        let available = ui.available_width();
                        if available >= 620. {
                            let canvas_width = (available - 265.).min(540.);
                            ui.horizontal_top(|ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(canvas_width);
                                    release|=drawing(ui, g, &mut edge, canvas_width, scene, active,magnet);
                                });
                                ui.add_space(10.);
                                ui.vertical(|ui| {
                                    ui.set_width(240.);
                                    controls(ui, g, &mut edge);
                                });
                            });
                        } else {
                            let width = available.min(390.);
                            release|=drawing(ui, g, &mut edge, width, scene, active,magnet);
                            controls(ui, g, &mut edge);
                        }
                        let labels=ui.collapsing(
                            "     Noms et positions · clavier",
                            |ui| {
                                for i in 0..g.points.len() {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut g.names[i])
                                                .desired_width(45.)
                                                .char_limit(6),
                                        );
                                        let mut p = g.points[i];
                                        let x = ui.add(
                                            egui::DragValue::new(&mut p[0]).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok())
                                                .range(25. ..=495.)
                                                .prefix("x "),
                                        );
                                        let y = ui.add(
                                            egui::DragValue::new(&mut p[1]).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok())
                                                .range(25. ..=295.)
                                                .prefix("y "),
                                        );
                                        if x.changed() || y.changed() {
                                            g.move_point(i, p[0], p[1]);
                                        }
                                        let right = g.is_right(i);
                                        ui.add_enabled(
                                            right,
                                            egui::Checkbox::new(
                                                &mut g.right_angles[i],
                                                "Coder l’angle droit",
                                            ),
                                        );
                                    });
                                }
                            },
                        );
                        glyph::paint(ui,"edu-point-label",egui::Rect::from_center_size(labels.header_response.rect.left_center()+egui::vec2(27.,0.),egui::vec2(18.,18.)));
                        if let Some(message)=ctx.data(|d|d.get_temp::<String>(egui::Id::new("geometry-interaction-message"))){ui.label(RichText::new(message).size(12.).color(BLUE));}
                        if let Err(error) = scene_validation(scene,active,g) {
                            ui.colored_label(Color32::from_rgb(170, 50, 35), error);
                        }
                    });
                super::scroll_hint::paint(ui,scroll.inner_rect,scroll.content_size.y>scroll.inner_rect.height()+scroll.state.offset.y+2.);
                ui.separator();
                ui.horizontal(|ui| {
                    if ribbon::control(ui,"edu-cancel","Annuler","Fermer sans appliquer",false).clicked() {
                        close = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let r = ribbon::primary(ui,"Appliquer",scene_validation(scene,active,g).is_ok());
                        ctx.data_mut(|d| {
                            d.insert_temp(egui::Id::new("geometry-apply-rect"), r.rect)
                        });
                        apply = r.clicked();
                    });
                });
            });
        ctx.data_mut(|d| d.insert_temp(selected_id, edge));
        let original_scene=scene.clone();
        scene.set_figure(active, edited);
        if !scene.sync_joins(active){*scene=original_scene;self.status="Ce déplacement déformerait une figure liée.".into();}
        ctx.data_mut(|d|d.insert_temp(magnet_key,magnet));
        if release&&magnet{let radius=ctx.data(|d|d.get_temp::<f32>(egui::Id::new("geometry-snap-radius"))).unwrap_or(16.);if let Ok(n)=scene.fuse_active_nearby(active,radius){if n>0{self.status="Point commun créé · les figures restent liées".into();}else if scene.snap_active_to_segment(active,radius*6./14.).unwrap_or(false){self.status="Point placé sur le segment".into();}ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-interaction-message"),self.status.clone()));}}
        if fuse {match scene.fuse_nearby(){Ok(n)=>self.status=format!("{n} point(s) commun(s) créé(s)"),Err(e)=>self.status=e}}

        if remove {
            scene.remove_figure(active);
            next_active = Some(active.saturating_sub(1));
        }
        if let Some(kind) = add {
            match scene.add_figure(kind) {
                Ok(i) => next_active = Some(i),
                Err(e) => self.status = e,
            }
        }
        if let Some(i) = next_active {
            ctx.data_mut(|d| d.remove::<String>(egui::Id::new("geometry-measure-error")));
            ctx.data_mut(|d| d.insert_temp(active_id, i));
            ctx.data_mut(|d| d.insert_temp(selected_id, 0usize));
        }
        if apply {
            let result = geometry::apply(&mut self.word.session, scene);
            close = result.is_ok();
            self.message(result, "Figure ajoutée · sélectionne-la pour la modifier");
        }
        close || response.should_close()
    }
}
impl App {
    pub(super) fn geometry_context(&mut self, ctx: &egui::Context) {
        let drag_key = egui::Id::new(("geometry-page-drag", self.active_id));
        if self.dialog.is_some()
            || self.pending.is_some()
            || ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            ctx.data_mut(|d| d.remove::<PageDrag>(drag_key));
            return;
        }
        let Some((pos, model)) = gandalfabet::geometry::selected(&self.word.session) else {
            return;
        };
        let mut anchor = None;
        let mut placement = None;
        for (i, page) in self.word.session.layout().pages.iter().enumerate() {
            let Some(screen) = self.word.canvas.page_rects.get(i) else {
                continue;
            };
            for item in &page.items {
                if let wordcraft_engine::layout::Placed::Graphic {
                    story,
                    path,
                    off,
                    rect,
                    ..
                }
                | wordcraft_engine::layout::Placed::Object {
                    story,
                    path,
                    off,
                    rect,
                    ..
                } = item
                {
                    if *story == pos.story && *path == pos.path && *off == pos.off {
                        placement = Some((i, *rect, screen.min));
                        anchor = Some(
                            screen.min
                                + egui::vec2(rect.x + rect.w, rect.y) * self.word.canvas.scale,
                        );
                    }
                }
            }
        }
        let Some(anchor) = anchor else {
            return;
        };
        let mut edit = false;
        let mut delete = false;
        let mut move_to = None;
        let location = egui::pos2(
            (anchor.x - 132.).clamp(8., (ctx.content_rect().right() - 145.).max(8.)),
            (anchor.y-42.).max(148.),
        );
        let Some((_, bounds, screen))=placement else{return;};
        let bounds=egui::Rect::from_min_size(screen+egui::vec2(bounds.x,bounds.y)*self.word.canvas.scale,egui::vec2(bounds.w,bounds.h)*self.word.canvas.scale);
        let strips=[egui::Rect::from_min_max(bounds.min-egui::vec2(5.,5.),egui::pos2(bounds.right()+5.,bounds.top()+5.)),egui::Rect::from_min_max(egui::pos2(bounds.left()-5.,bounds.bottom()-5.),bounds.max+egui::vec2(5.,5.)),egui::Rect::from_min_max(bounds.min-egui::vec2(5.,0.),egui::pos2(bounds.left()+5.,bounds.bottom())),egui::Rect::from_min_max(egui::pos2(bounds.right()-5.,bounds.top()),bounds.max+egui::vec2(5.,0.))];
        let mut responses=Vec::new();
        for (i,strip) in strips.into_iter().enumerate(){
            let r=egui::Area::new(egui::Id::new(("geometry-frame-drag",i))).order(egui::Order::Foreground).movable(false).fixed_pos(strip.min).show(ctx,|ui|{ui.allocate_exact_size(strip.size(),egui::Sense::drag()).1.on_hover_cursor(egui::CursorIcon::Grab)}).inner;
            responses.push(r);
        }
        ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-page-move-rect"),strips[0]));
        let frame_drag=responses.iter().find(|r|r.drag_started()||r.dragged()||r.drag_stopped()).cloned().unwrap_or_else(||responses[0].clone());
        egui::Area::new(egui::Id::new("geometry-context"))
            .order(egui::Order::Foreground)
            .fixed_pos(location)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(10.)
                    .stroke(egui::Stroke::new(1., Color32::from_rgb(215, 227, 247)))
                    .inner_margin(4.)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let drag = frame_drag.clone();
                            if let Some((page, rect, screen)) = placement {
                                if drag.drag_started() {
                                    if let Some(start) = ctx.input(|i| i.pointer.press_origin()) {
                                        ctx.data_mut(|d| {
                                            d.insert_temp(
                                                drag_key,
                                                PageDrag {
                                                    selection: self.word.session.sel.clone(),
                                                    revision: self.word.session.rev(),
                                                    start,
                                                    page,
                                                    origin: [rect.x, rect.y],
                                                    size: [rect.w, rect.h],
                                                },
                                            )
                                        });
                                    }
                                }
                                if let Some(state) = ctx.data(|d| d.get_temp::<PageDrag>(drag_key))
                                {
                                    if state.revision == self.word.session.rev() {
                                        let pointer =
                                            ctx.pointer_latest_pos().unwrap_or(state.start);
                                        let delta =
                                            (pointer - state.start) / self.word.canvas.scale;
                                        let (pw, ph) = {
                                            let pg = &self.word.session.layout().pages[state.page];
                                            (pg.w, pg.h)
                                        };
                                        let floor =
                                            if state.page == 0 && self.school.banner_visible() {
                                                self.word
                                                    .session
                                                    .doc
                                                    .body
                                                    .first()
                                                    .and_then(|b| b.as_table())
                                                    .map(core::banner_height)
                                                    .unwrap_or(0.)
                                                    + 8.
                                            } else {
                                                0.
                                            };
                                        let x = (state.origin[0] + delta.x)
                                            .clamp(0., (pw - state.size[0]).max(0.));
                                        let y = (state.origin[1] + delta.y)
                                            .clamp(floor, (ph - state.size[1]).max(floor));
                                        let ghost = egui::Rect::from_min_size(
                                            screen + egui::vec2(x, y) * self.word.canvas.scale,
                                            egui::vec2(state.size[0], state.size[1])
                                                * self.word.canvas.scale,
                                        );
                                        if drag.dragged() {
                                            ui.painter().rect_stroke(
                                                ghost,
                                                3.,
                                                egui::Stroke::new(2., BLUE),
                                                egui::StrokeKind::Outside,
                                            );
                                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                                        }
                                        if drag.drag_stopped() {
                                            move_to = Some((state.selection, x, y, state.page));
                                            ctx.data_mut(|d| d.remove::<PageDrag>(drag_key));
                                        }
                                    } else {
                                        ctx.data_mut(|d| d.remove::<PageDrag>(drag_key));
                                    }
                                }
                                let _ = page;
                            }
                            edit = ribbon::control(
                                ui,
                                "edit",
                                "Modifier",
                                "Modifier cette figure",
                                false,
                            )
                            .clicked();
                            delete = ribbon::control(
                                ui,
                                "delete",
                                "",
                                "Supprimer la figure · Ctrl+Z pour annuler",
                                false,
                            )
                            .clicked();
                        });
                    });
            });
        if let Some((selection, x, y, page)) = move_to {
            self.word.session.sel = selection;
            let result = geometry::move_on_page(&mut self.word.session, x, y, page);
            self.message(result, "Dessin déplacé · Ctrl+Z pour annuler");
        }
        if edit {
            self.dialog = Some(dialogs::Dialog::Geometry(model));
        }
        if delete {
            let result = gandalfabet::geometry::delete(&mut self.word.session);
            self.message(result, "Figure supprimée · Ctrl+Z pour annuler");
        }
    }
}

fn drawing(
    ui: &mut egui::Ui,
    g: &mut Geometry,
    selection: &mut usize,
    width: f32,
    scene: &Geometry,
    active: usize,
    magnet:bool,
) -> bool {
    let ctx = ui.ctx().clone();
    let mut edge = *selection;
    let mut released=false;
    let scale = (width / 520.).min((ui.ctx().content_rect().height()*0.38/320.).max(0.35));
    ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-snap-radius"),14./scale));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(520. * scale, 320. * scale), egui::Sense::hover());
    ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-canvas-rect"),rect));
    ui.painter()
        .rect_filled(rect, 12., Color32::from_rgb(248, 250, 254));
    let step = scene.grid_step();
    for (vertical, limit) in [(true, 520.), (false, 320.)] {
        let mut at = step;
        while at < limit {
            let (a, b) = if vertical {
                (egui::vec2(at, 0.), egui::vec2(at, 320.))
            } else {
                (egui::vec2(0., at), egui::vec2(520., at))
            };
            ui.painter().line_segment(
                [rect.min + a * scale, rect.min + b * scale],
                egui::Stroke::new(0.5, Color32::from_rgb(228, 234, 245)),
            );
            at += step;
        }
    }
    let mut preview = scene.clone();
    preview.set_figure(active, g.clone());
    preview.show_grid = false;
    if let Ok(graphic) = preview.graphic() {
        super::visual_tools::paint_graphic(ui, &graphic, rect);
    }
    let handle = egui::Rect::from_min_size(rect.min + egui::vec2(8., 7.), egui::vec2(30., 28.));
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(("geometry-group-drag-rect", active)), handle));
    let drag = ui
        .interact(
            handle,
            ui.id().with("geometry-figure-drag"),
            egui::Sense::drag(),
        )
        .on_hover_cursor(egui::CursorIcon::Grab);
    ui.painter()
        .rect_filled(handle, 7., Color32::from_white_alpha(235));
    glyph::paint(ui,"draw-move",handle.shrink(5.));
    drag.clone().on_hover_text(format!("Glisser toute la figure {}",active+1));
    let key = egui::Id::new("geometry-figure-start");
    if drag.drag_started() {
        if let Some(start) = ctx.input(|i| i.pointer.press_origin()) {
            ctx.data_mut(|d| d.insert_temp(key, (g.clone(), start)));
        }
    }
    if drag.dragged() {
        if let Some((mut original, start)) = ctx.data(|d| d.get_temp::<(Geometry, egui::Pos2)>(key))
        {
            let mut delta = (drag.interact_pointer_pos().unwrap_or(start) - start) / scale;
            if scene.snap {
                delta.x = (delta.x / step).round() * step;
                delta.y = (delta.y / step).round() * step;
            }
            if original.translate(delta.x, delta.y) {
                *g = original;
            }
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        }
    }
    released|=drag.drag_stopped();
    // One rotation handle for the active figure; all presets share rigid geometry.
    let rotation=egui::Rect::from_min_size(handle.right_top()+egui::vec2(7.,0.),egui::vec2(28.,28.));
    let turn=ui.interact(rotation,ui.id().with("geometry-rotate"),egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Crosshair).on_hover_text("Glisse pour tourner la figure · clic : +15°");
    ui.painter().rect_filled(rotation,8.,Color32::WHITE);glyph::paint(ui,"edu-rotate",rotation.shrink(5.));
    ctx.data_mut(|d|d.insert_temp(egui::Id::new(("geometry-rotation-rect",active)),rotation));
    let pivot=scene.joins.iter().find_map(|&[a,i,b,j]|if a==active{Some(g.points[i])}else if b==active{Some(g.points[j])}else{None}).unwrap_or_else(||g.rotation_center());
    let rotation_key=egui::Id::new(("geometry-rotation-start",active));
    if turn.drag_started(){if let Some(start)=ctx.input(|v|v.pointer.press_origin()){ctx.data_mut(|d|d.insert_temp(rotation_key,(g.clone(),start,pivot)));}}
    if turn.clicked(){if !g.rotate(15.,pivot){ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-interaction-message"),"Rapproche la figure du centre ou réduis ses dimensions pour tourner.".to_owned()));}}
    if turn.dragged(){if let Some((mut original,start,pivot))=ctx.data(|d|d.get_temp::<(Geometry,egui::Pos2,[f32;2])>(rotation_key)){
        let center=rect.min+egui::vec2(pivot[0],pivot[1])*scale;let a=start-center;let b=turn.interact_pointer_pos().unwrap_or(start)-center;
        let mut degrees=(b.angle()-a.angle()).to_degrees();if ctx.input(|v|v.modifiers.shift){degrees=(degrees/15.).round()*15.;}
        if original.rotate(degrees,pivot){*g=original;ctx.data_mut(|d|d.remove::<String>(egui::Id::new("geometry-interaction-message")));}else{ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-interaction-message"),"La figure atteint le bord : déplace-la vers le centre ou réduis-la.".to_owned()));}ui.painter().circle_stroke(center,5.,egui::Stroke::new(1.5,BLUE));
        ui.painter().text(rotation.right_top()+egui::vec2(6.,4.),egui::Align2::LEFT_TOP,format!("{degrees:.0}°"),egui::FontId::proportional(12.),BLUE);
    }}
    let point = |p: [f32; 2]| rect.min + egui::vec2(p[0], p[1]) * scale;
    let a = point(g.points[edge]);
    let b = point(g.points[(edge + 1) % g.points.len()]);
    ui.painter().line_segment(
        [a, b],
        egui::Stroke::new(4., Color32::from_rgba_unmultiplied(55, 113, 249, 75)),
    );
    if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
        if rect.contains(pos)
            && ui.input(|i| i.pointer.primary_clicked())
            && !g.points.iter().any(|p| point(*p).distance(pos) < 18.)
        {
            if let Some(i) = (0..g.points.len()).min_by(|&i, &j| {
                edge_distance(
                    pos,
                    point(g.points[i]),
                    point(g.points[(i + 1) % g.points.len()]),
                )
                .total_cmp(&edge_distance(
                    pos,
                    point(g.points[j]),
                    point(g.points[(j + 1) % g.points.len()]),
                ))
            }) {
                if edge_distance(
                    pos,
                    point(g.points[i]),
                    point(g.points[(i + 1) % g.points.len()]),
                ) < 15.
                {
                    edge = i;
                }
            }
        }
    }
    for i in 0..g.points.len() {
        let pos = point(g.points[i]);
        let hit = egui::Rect::from_center_size(pos, egui::vec2(32., 32.));
        let r = ui
            .interact(
                hit,
                ui.id().with(("geometry-point", i)),
                egui::Sense::drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab)
            .on_hover_text(format!("Déplacer le point {}", g.names[i]));
        ctx.data_mut(|d| d.insert_temp(egui::Id::new(("geometry-point-rect", i)), hit));
        r.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Button,
                true,
                format!("Déplacer {}", g.names[i]),
            )
        });
        if r.hovered() || r.dragged() {
            ui.painter()
                .circle_stroke(pos, 9., egui::Stroke::new(2., BLUE));
        }
        let point_key=egui::Id::new(("geometry-point-start",active,i));
        if r.drag_started(){if let Some(start)=ctx.input(|v|v.pointer.press_origin()){ctx.data_mut(|d|d.insert_temp(point_key,(g.clone(),start)));}}
        released|=r.drag_stopped();
        if r.dragged() {
            if let Some(p) = r.interact_pointer_pos() {
                let (original,start)=ctx.data(|d|d.get_temp::<(Geometry,egui::Pos2)>(point_key)).unwrap_or((g.clone(),p));
                let delta=(p-start)/scale;let mut v=egui::vec2(original.points[i][0],original.points[i][1])+delta;
                *g=original;
                if scene.snap {
                    v.x = (v.x / step).round() * step;
                    v.y = (v.y / step).round() * step;
                }
                if magnet {
                    for j in 0..scene.figure_count() {
                        if j != active {
                            for p in &scene.figure(j).points {
                                if egui::vec2(p[0] - v.x, p[1] - v.y).length() < 10. / scale {
                                    v = egui::vec2(p[0], p[1]);
                                    ui.painter().circle_stroke(point(*p),10.,egui::Stroke::new(2.,Color32::from_rgb(30,157,148)));
                                }
                            }
                        }
                    }
                }
                if magnet{for other in 0..scene.figure_count(){if other==active||scene.figure(other).kind==geometry::Kind::Circle{continue;}let target=scene.figure(other);let count=if target.points.len()==2{1}else{target.points.len()};for edge in 0..count{let(q,t,d)=geometry::project_segment([v.x,v.y],target.points[edge],target.points[(edge+1)%target.points.len()]);if t>0.02&&t<0.98&&d<6./scale{v=egui::vec2(q[0],q[1]);ui.painter().circle_stroke(point(q),7.,egui::Stroke::new(2.,Color32::from_rgb(30,157,148)));}}}}
                let before=g.clone();g.move_point(i, v.x, v.y);
                if magnet&&!scene.joins.iter().any(|v|v[0]==active||v[2]==active)&&(egui::vec2(g.points[i][0]-v.x,g.points[i][1]-v.y)).length()>0.01{
                    let mut rigid=before.clone();if rigid.translate(v.x-before.points[i][0],v.y-before.points[i][1]){*g=rigid;}
                }
                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            }
        }
    }

    for i in 0..g.points.len(){
        let offset=g.label_offset(i);let center=point(g.points[i])+egui::vec2(offset[0],offset[1]-15.)*scale;
        let hit=egui::Rect::from_center_size(center,egui::vec2(38.*scale,18.*scale));
        let label=ui.interact(hit,ui.id().with(("geometry-label",i)),egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Glisse le nom · double-clic pour le modifier");
        ctx.data_mut(|d|d.insert_temp(egui::Id::new(("geometry-label-rect",i)),hit));
        let key=egui::Id::new(("geometry-label-start",active,i));
        if label.drag_started(){if let Some(start)=ctx.input(|v|v.pointer.press_origin()){ctx.data_mut(|d|d.insert_temp(key,(offset,start)));}}
        if label.dragged(){if let Some((offset,start))=ctx.data(|d|d.get_temp::<([f32;2],egui::Pos2)>(key)){let delta=(label.interact_pointer_pos().unwrap_or(start)-start)/scale;g.set_label_offset(i,[offset[0]+delta.x,offset[1]+delta.y]);}}
        if label.double_clicked(){ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-edit-label"),Some((active,i))));}
        if ctx.data(|d|d.get_temp::<Option<(usize,usize)>>(egui::Id::new("geometry-edit-label"))).flatten()==Some((active,i)){
            let mut done=false;egui::Area::new(egui::Id::new("geometry-label-editor")).order(egui::Order::Tooltip).fixed_pos(hit.right_top()).show(&ctx,|ui|{egui::Frame::popup(ui.style()).show(ui,|ui|{ui.horizontal(|ui|{let edit=ui.add(egui::TextEdit::singleline(&mut g.names[i]).desired_width(65.).char_limit(6));if label.double_clicked(){edit.request_focus();}done=ribbon::control(ui,"check","","✓",false).clicked() || ui.input(|i|i.key_pressed(egui::Key::Enter)||i.key_pressed(egui::Key::Escape));});});});
            if done{ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-edit-label"),None::<(usize,usize)>));}
        }
    }
    *selection = edge;
    released
}
fn controls(ui: &mut egui::Ui, g: &mut Geometry, selection: &mut usize) {
    let mut edge = *selection;
    ui.add_space(8.);
    ui.horizontal_wrapped(|ui| {
        ui.label(if g.kind == geometry::Kind::Circle {
            "Rayon"
        } else {
            "Longueur du côté"
        });
        let mut cm = g.edge_cm(edge);
        if ui
            .add(
                egui::DragValue::new(&mut cm).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok())
                    .speed(0.1)
                    .range(0.2..=20.)
                    .custom_parser(|s| {
                        s.trim()
                            .trim_end_matches("cm")
                            .trim()
                            .replace(',', ".")
                            .parse::<f64>()
                            .ok()
                    })
                    .suffix(" cm"),
            )
            .changed()
        {
            let key = egui::Id::new("geometry-measure-error");
            if g.set_edge_cm(edge, cm) {
                ui.ctx().data_mut(|d| d.remove::<String>(key));
            } else {
                ui.ctx().data_mut(|d| {
                    d.insert_temp(
                        key,
                        "Cette longueur ne convient pas au modèle ou dépasse la zone de tracé."
                            .to_owned(),
                    )
                });
            }
        }
        ribbon::toggle(ui,"edu-ruler","Afficher les mesures sur la figure",&mut g.lengths);
    });
    if let Some(error) = ui
        .ctx()
        .data(|d| d.get_temp::<String>(egui::Id::new("geometry-measure-error")))
    {
        ui.colored_label(Color32::from_rgb(170, 50, 35), error);
    }
    egui::Frame::new().fill(Color32::from_rgb(239,245,255)).corner_radius(12.).inner_margin(12.).show(ui,|ui|{
     ui.horizontal_wrapped(|ui|{ui.label(RichText::new("Côté sélectionné").strong());egui::ComboBox::from_id_salt("geometry-edge").selected_text(format!("[{}{}]",g.names[edge],g.names[(edge+1)%g.names.len()])).show_ui(ui,|ui|{for i in 0..if g.names.len()==2{1}else{g.names.len()}{ui.selectable_value(&mut edge,i,format!("[{}{}]",g.names[i],g.names[(i+1)%g.names.len()]));}});});
     ui.horizontal_wrapped(|ui|{for n in 0..=3 {let r=ui.add_sized([32.,32.],egui::Button::new("").selected(g.ticks[edge]==n));{let center=r.rect.center();ui.painter().line_segment([center-egui::vec2(11.,0.),center+egui::vec2(11.,0.)],egui::Stroke::new(1.,INK));for j in 0..n{let x=center.x+(j as f32-(n as f32-1.)/2.)*5.;ui.painter().line_segment([egui::pos2(x-2.,center.y+5.),egui::pos2(x+2.,center.y-5.)],egui::Stroke::new(1.6,BLUE));}}r.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,format!("Codage : {n} traits")));if r.clicked(){g.ticks[edge]=n;}r.on_hover_text("Même nombre de traits : longueurs égales données ou démontrées");}if ribbon::control(ui,"delete","","Retirer le codage et les constructions de ce côté",false).clicked(){g.ticks[edge]=0;g.bisectors[edge]=false;g.midpoints[edge]=false;}});
     ui.horizontal_wrapped(|ui|{if ribbon::control(ui,"edu-midpoint","Milieu","Afficher le milieu du côté",g.midpoints[edge]).clicked(){g.midpoints[edge]=!g.midpoints[edge];}if ribbon::control(ui,"edu-bisector","Médiatrice","Afficher la médiatrice du côté",g.bisectors[edge]).clicked(){g.bisectors[edge]=!g.bisectors[edge];}if g.points.len()==4&&ribbon::control(ui,"edu-diagonals","Diagonales","Afficher les diagonales",g.diagonals).clicked(){g.diagonals=!g.diagonals;}});
     ui.response().on_hover_text("Un même codage indique des longueurs égales ; ce n’est pas une mesure.");
    });

    *selection = edge;
}

fn scene_validation(scene: &Geometry, active: usize, figure: &Geometry) -> Result<(), String> {
    let mut scene = scene.clone();
    scene.set_figure(active, figure.clone());
    scene.validate()
}

pub(super) fn dragging(ctx: &egui::Context, id: u64) -> bool {
    ctx.data(|d| {
        d.get_temp::<PageDrag>(egui::Id::new(("geometry-page-drag", id)))
            .is_some()
    })
}
