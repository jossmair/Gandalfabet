use super::*;
use gandalfabet::scratch::{self,Script};
#[derive(Clone)]
struct ScratchDrag{template:usize,index:Option<usize>,offset:egui::Vec2}
fn category(index:usize)->usize{match index{0=>1,1..=7=>2,9..=13|22=>3,17..=21=>4,15..=16=>5,23..=25=>6,26=>8,_=>7}}
fn picture(index:usize)->egui::Image<'static>{egui::Image::from_bytes(format!("bytes://scratch-library-{index}.png"),scratch::png_asset(index))}
fn library(ui:&mut egui::Ui,selected:usize)->Option<ScratchDrag>{
 let mut clicked=None;
 let scroll=egui::ScrollArea::both().id_salt("scratch-library").max_width(ui.available_width()).auto_shrink([false,false]).max_height((ui.ctx().content_rect().height()-300.).clamp(140.,360.)).show(ui,|ui|{
 for(i,t)in scratch::catalogue().iter().enumerate(){if selected!=0&&category(i)!=selected{continue;}
 ui.push_id(("scratch-library",i),|ui|{ui.label(RichText::new(&t.title).size(11.5).color(INK));let scale=0.70;let response=ui.add(picture(i).fit_to_exact_size(egui::vec2(t.width,t.height)*scale).sense(egui::Sense::click_and_drag())).on_hover_cursor(egui::CursorIcon::Grab).on_hover_text("Glisse ce bloc dans la zone de travail · ou clique pour l’ajouter");
 let offset=ui.ctx().input(|v|v.pointer.press_origin()).map(|p|(p-response.rect.min)/scale).unwrap_or(egui::vec2(20.,10.));
 response.dnd_set_drag_payload(ScratchDrag{template:i,index:None,offset});
 ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("scratch-library-rect",i)),response.rect));
 if response.clicked(){clicked=Some(ScratchDrag{template:i,index:None,offset:egui::Vec2::ZERO});}ui.add_space(7.);
 });
 }
 });super::scroll_hint::paint(ui,scroll.inner_rect,scroll.content_size.y>scroll.inner_rect.height()+scroll.state.offset.y+2.);clicked
}
fn workspace(ui:&mut egui::Ui,script:&mut Script,scale:f32){
 script.ensure_layout();let height=script.pieces.iter().zip(&script.positions).map(|(p,pos)|pos[1]+scratch::catalogue()[p.template].height+90.).fold(900f32,f32::max).min(4100.);
 let mut drop=None;let mut remove=None;let selected_key=egui::Id::new("scratch-selected-piece");let mut selected=ui.ctx().data(|d|d.get_temp::<usize>(selected_key));
 egui::ScrollArea::both().id_salt("scratch-workspace-scroll").max_height((ui.ctx().content_rect().height()-300.).clamp(140.,360.)).auto_shrink([false,false]).show(ui,|ui|{
 let(rect,canvas)=ui.allocate_exact_size(egui::vec2(720.,height)*scale,egui::Sense::hover());let ctx=ui.ctx().clone();
 ctx.data_mut(|d|d.insert_temp(egui::Id::new("scratch-workspace-rect"),rect));ui.painter().rect_filled(rect,12.,Color32::from_rgb(246,248,252));
 for i in 0..script.pieces.len(){let t=&scratch::catalogue()[script.pieces[i].template];let[x,y]=script.positions[i];let block=egui::Rect::from_min_size(rect.min+egui::vec2(x,y)*scale,egui::vec2(t.width,t.height)*scale);
 picture(script.pieces[i].template).paint_at(ui,block);let r=ui.interact(block,ui.id().with(("scratch-block",i)),egui::Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Grab);
 ctx.data_mut(|d|d.insert_temp(egui::Id::new(("scratch-block-rect",i)),block));let offset=ctx.input(|v|v.pointer.press_origin()).map(|p|(p-block.min)/scale).unwrap_or_default();r.dnd_set_drag_payload(ScratchDrag{template:script.pieces[i].template,index:Some(i),offset});
 if r.clicked()||r.drag_started(){selected=Some(i);}
 if selected==Some(i){ui.painter().rect_stroke(block.expand(3.),6.,egui::Stroke::new(1.5,BLUE),egui::StrokeKind::Outside);let close=ui.put(egui::Rect::from_min_size(block.right_top()+egui::vec2(3.,0.),egui::vec2(25.,25.)),egui::Button::new(RichText::new("×").size(20.).color(Color32::from_rgb(220,58,69))).fill(Color32::WHITE).corner_radius(7.));if close.clicked(){remove=Some(i);}}
 for j in 0..script.pieces[i].values.len(){let Some(field)=t.fields.get(j)else{continue;};let field_rect=egui::Rect::from_min_size(block.min+egui::vec2(field[0],field[1])*scale,egui::vec2(field[2],field[3])*scale);let limit=script.pieces[i].value_limit(j);let font=15f32.min((field[2]-10.)/(script.pieces[i].values[j].chars().count().max(1)as f32*0.6)).max(10.)*scale;
 let r=ui.put(field_rect,egui::TextEdit::singleline(&mut script.pieces[i].values[j]).id(egui::Id::new(("scratch-value",i,j))).char_limit(limit).font(egui::FontId::proportional(font)).text_color(Color32::from_rgb(82,94,115)).horizontal_align(egui::Align::Center).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(16.*scale)).vertical_align(egui::Align::Center).margin(egui::vec2(4.,0.)*scale));
 ctx.data_mut(|d|d.insert_temp(egui::Id::new(("scratch-field-rect",i,j)),r.rect));if r.has_focus(){selected=Some(i);}
 }
 }
 if let Some(payload)=canvas.dnd_hover_payload::<ScratchDrag>(){if let Some(pointer)=ctx.pointer_latest_pos(){let t=&scratch::catalogue()[payload.template];let position=(pointer-rect.min)/scale-payload.offset;let requested=[position.x.clamp(0.,(720.-t.width).max(0.)),position.y.clamp(0.,3800.)];let placed=script.landing(payload.index,payload.template,requested).unwrap_or(requested);let pos=egui::vec2(placed[0],placed[1]);let ghost=egui::Rect::from_min_size(rect.min+pos*scale,egui::vec2(t.width,t.height)*scale);ui.painter().rect_stroke(ghost,5.,egui::Stroke::new(2.,BLUE),egui::StrokeKind::Outside);}}
 if let Some(payload)=canvas.dnd_release_payload::<ScratchDrag>(){if let Some(pointer)=ctx.pointer_latest_pos(){let t=&scratch::catalogue()[payload.template];let v=(pointer-rect.min)/scale-payload.offset;let pos=[v.x.clamp(0.,(720.-t.width).max(0.)),v.y.clamp(0.,3800.)];

 drop=Some((payload.index,payload.template,pos));}}
 });
 if let Some((i,t,pos))=drop{match script.place(i,t,pos){Ok(())=>{selected=Some(i.unwrap_or(script.pieces.len()-1));ui.ctx().data_mut(|d|d.remove::<String>(egui::Id::new("scratch-error")));},Err(e)=>{ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("scratch-error"),e));}}}
 if let Some(i)=remove{script.remove(i);selected=None;}
 ui.ctx().data_mut(|d|{if let Some(i)=selected{d.insert_temp(selected_key,i);}else{d.remove::<usize>(selected_key);}});
}
impl App{
 pub(super) fn scratch_dialog(&mut self,ctx:&egui::Context,draft:&mut Script)->bool{
 let mut close=false;let mut apply=false;let mut filter=ctx.data(|d|d.get_temp::<usize>(egui::Id::new("scratch-category"))).unwrap_or(0);let mut zoom=ctx.data(|d|d.get_temp::<f32>(egui::Id::new("scratch-canvas-zoom"))).unwrap_or(0.8);
 let modal=egui::Modal::new(egui::Id::new("scratch-workshop")).backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(18.).inner_margin(20.)).show(ctx,|ui|{
 ui.set_width((ctx.content_rect().width()-70.).clamp(300.,800.));ui.horizontal(|ui|{ui.heading("Programmation par blocs");ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer",false).clicked();});});ui.label(RichText::new("Glisse les blocs · clique sur les nombres pour les modifier.").size(12.).color(ribbon::MUTED));
 ui.horizontal_wrapped(|ui|{let badge=ui.allocate_space(egui::vec2(20.,20.)).1;glyph::paint(ui,"edu-width",badge);ui.response().on_hover_text("Largeur des blocs sur la feuille");ui.add(egui::DragValue::new(&mut draft.width_cm).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(3. ..=16.).speed(0.1).suffix(" cm"));ui.separator();ui.label(format!("Vue {:.0} %",zoom*100.));if ribbon::control(ui,"edu-zoom-out","","Réduire la vue des blocs",false).clicked(){zoom=(zoom-0.1).max(0.5);}if ribbon::control(ui,"edu-zoom-in","","Agrandir la vue des blocs",false).clicked(){zoom=(zoom+0.1).min(1.2);}ui.label("Illustration · blocs non exécutés");});ui.add_space(8.);
 let palette_width=(ui.available_width()*0.25).clamp(140.,190.);
 ui.horizontal_top(|ui|{ui.vertical(|ui|{ui.set_width(palette_width);ui.label(RichText::new("Bibliothèque").strong());let categories=["Tous les blocs","Événements","Mouvement","Contrôle","Calculs","Variables","Stylo","Autres","Modèles"];
 egui::ComboBox::from_id_salt("scratch-categories").width(palette_width-10.).selected_text(categories[filter.min(8)]).show_ui(ui,|ui|{for(i,name)in categories.iter().enumerate(){ui.selectable_value(&mut filter,i,*name);}});
 if let Some(add)=library(ui,filter){let y=draft.layout().iter().zip(&draft.pieces).map(|(pos,p)|pos[1]+scratch::catalogue()[p.template].height-7.).fold(0f32,f32::max);if let Err(e)=draft.place(None,add.template,[0.,y]){ctx.data_mut(|d|d.insert_temp(egui::Id::new("scratch-error"),e));}}
 });ui.add_space(12.);ui.vertical(|ui|{ui.set_width(ui.available_width().max(180.));ui.label(RichText::new("Zone de travail").strong());workspace(ui,draft,zoom);});});
 if let Some(error)=ctx.data(|d|d.get_temp::<String>(egui::Id::new("scratch-error"))){ui.colored_label(Color32::DARK_RED,error);}
 ui.separator();ui.horizontal(|ui|{if ribbon::control(ui,"edu-cancel","Annuler","Fermer sans appliquer",false).clicked(){close=true;}ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{let response=ribbon::primary(ui,"Insérer les blocs",draft.svg().is_ok());ctx.data_mut(|d|d.insert_temp(egui::Id::new("scratch-apply-rect"),response.rect));apply=response.clicked();});});
 });ctx.data_mut(|d|{d.insert_temp(egui::Id::new("scratch-category"),filter);d.insert_temp(egui::Id::new("scratch-canvas-zoom"),zoom);});
 if apply{let r=scratch::apply(&mut self.word.session,draft);close=r.is_ok();self.message(r,"Blocs Scratch insérés");}close||modal.should_close()
 }
}

#[derive(Clone)]
struct PageDrag {
    selection: Selection,
    revision: u64,
    start: egui::Pos2,
    page: usize,
    origin: [f32; 2],
    size: [f32; 2],
}
#[derive(Clone)]
struct PageResize { selection:Selection, revision:u64, start:egui::Pos2, width_cm:f32, corner:usize }
pub(super) fn toolbar_position(object:egui::Rect,viewport:egui::Rect,floor:f32)->egui::Pos2{
    let size=egui::vec2(150.,40.);let safe=viewport.shrink(8.);let top=floor.max(safe.top()).min(safe.bottom()-size.y);
    for p in [egui::pos2(object.right()+8.,object.top()),egui::pos2(object.left()-size.x-8.,object.top()),egui::pos2(object.right()-size.x,object.top()-size.y-8.),egui::pos2(object.right()-size.x,object.bottom()+8.)]{
        let r=egui::Rect::from_min_size(p,size);if safe.contains_rect(r)&&r.top()>=top&&!r.intersects(object.expand(5.)){return p;}
    }
    egui::pos2(object.right().clamp(safe.left(),(safe.right()-size.x).max(safe.left())),object.bottom().clamp(top,(safe.bottom()-size.y).max(top)))
}
impl App {
    pub(super) fn scratch_context(&mut self, ctx: &egui::Context) {
        let drag_key = egui::Id::new(("scratch-page-drag", self.active_id));
        if self.dialog.is_some()
            || self.pending.is_some()
            || ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            ctx.data_mut(|d| d.remove::<PageDrag>(drag_key));
            ctx.data_mut(|d|d.remove::<PageResize>(egui::Id::new(("scratch-resize",self.active_id))));
            return;
        }
        let Some((pos, model)) = gandalfabet::visual_objects::selected(&self.word.session) else {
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
        let Some(_anchor) = anchor else {
            return;
        };
        let mut edit = false;
        let mut detach = false;
        let mut delete = false;
        let mut move_to = None;
        let Some((page_index, bounds, screen))=placement else{return;};
        let bounds=egui::Rect::from_min_size(screen+egui::vec2(bounds.x,bounds.y)*self.word.canvas.scale,egui::vec2(bounds.w,bounds.h)*self.word.canvas.scale);
        if !bounds.intersects(ctx.content_rect()){return;}
        let floor=if page_index==0{screen.y+self.word.session.doc.body.first().and_then(|b|b.as_table()).filter(|t|t.props.caption.as_deref()==Some(core::HEADER)).map(core::banner_height).unwrap_or(0.)*self.word.canvas.scale}else{148.};
        let location=toolbar_position(bounds,ctx.content_rect(),floor.max(148.));
        let strips=[egui::Rect::from_min_max(bounds.min-egui::vec2(5.,5.),egui::pos2(bounds.right()+5.,bounds.top()+5.)),egui::Rect::from_min_max(egui::pos2(bounds.left()-5.,bounds.bottom()-5.),bounds.max+egui::vec2(5.,5.)),egui::Rect::from_min_max(bounds.min-egui::vec2(5.,0.),egui::pos2(bounds.left()+5.,bounds.bottom())),egui::Rect::from_min_max(egui::pos2(bounds.right()-5.,bounds.top()),bounds.max+egui::vec2(5.,0.))];
        let mut responses=Vec::new();
        for (i,strip) in strips.into_iter().enumerate(){
            let r=egui::Area::new(egui::Id::new(("scratch-frame-drag",i))).order(egui::Order::Foreground).movable(false).fixed_pos(strip.min).show(ctx,|ui|{ui.allocate_exact_size(strip.size(),egui::Sense::drag()).1.on_hover_cursor(egui::CursorIcon::Grab)}).inner;
            responses.push(r);
        }
        ctx.data_mut(|d|d.insert_temp(egui::Id::new("scratch-page-move-rect"),strips[0]));
        let frame_drag=responses.iter().find(|r|r.drag_started()||r.dragged()||r.drag_stopped()).cloned().unwrap_or_else(||responses[0].clone());
        let resize_key=egui::Id::new(("scratch-resize",self.active_id));let mut resize_to=None;
        for(i,corner)in [bounds.left_top(),bounds.right_top(),bounds.left_bottom(),bounds.right_bottom()].into_iter().enumerate().filter(|_|!matches!(model.kind,gandalfabet::visual_objects::Kind::Image)){
            let zone=egui::Rect::from_center_size(corner,egui::vec2(18.,18.));
            let response=egui::Area::new(egui::Id::new(("scratch-size-corner",i))).order(egui::Order::Foreground).movable(false).fixed_pos(zone.min).show(ctx,|ui|{
                let(r,hit)=ui.allocate_exact_size(zone.size(),egui::Sense::drag());
                ui.painter().rect_filled(r.shrink(5.),2.,Color32::WHITE);ui.painter().rect_stroke(r.shrink(5.),2.,egui::Stroke::new(1.5,BLUE),egui::StrokeKind::Inside);
                hit.on_hover_cursor(if i==0||i==3{egui::CursorIcon::ResizeNwSe}else{egui::CursorIcon::ResizeNeSw})
            }).inner;
            ctx.data_mut(|d|d.insert_temp(egui::Id::new(("scratch-resize-corner",i)),zone));
            if response.drag_started(){if let Some(start)=ctx.input(|i|i.pointer.press_origin()){ctx.data_mut(|d|d.insert_temp(resize_key,PageResize{selection:self.word.session.sel.clone(),revision:self.word.session.rev(),start,width_cm:model.width_cm,corner:i}));}}
            if response.dragged()||response.drag_stopped(){if let Some(state)=ctx.data(|d|d.get_temp::<PageResize>(resize_key)){
                if state.revision==self.word.session.rev(){if let Some(now)=ctx.pointer_latest_pos(){let sign=if state.corner==0||state.corner==2{-1.}else{1.};let sy=if state.corner<2{-1.}else{1.};let dx=(now.x-state.start.x)*sign;let dy=(now.y-state.start.y)*sy*bounds.width()/bounds.height().max(1.);let delta=if dx.abs()>dy.abs(){dx}else{dy};let width=(state.width_cm+delta/self.word.canvas.scale*2.54/72.).clamp(3.,16.);let factor=width/state.width_cm;
                    let ghost=egui::Rect::from_min_size(bounds.min,bounds.size()*factor);ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground,resize_key)).rect_stroke(ghost,2.,egui::Stroke::new(2.,BLUE),egui::StrokeKind::Outside);
                    if response.drag_stopped(){resize_to=Some((state.selection,width));}
                }}
                if response.drag_stopped(){ctx.data_mut(|d|d.remove::<PageResize>(resize_key));}
            }}
        }
        egui::Area::new(egui::Id::new("scratch-context"))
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
                            if pos.path.0.len()>1{let r=ribbon::control(ui,"unlink","Sortir","Sortir l’image du tableau",false);ctx.data_mut(|d|d.insert_temp(egui::Id::new("image-detach-rect"),r.rect));detach=r.clicked();}
                            edit = !matches!(model.kind,gandalfabet::visual_objects::Kind::Image) && ribbon::control(
                                ui,
                                "edit",
                                "Modifier",
                                "Modifier cette illustration",
                                false,
                            )
                            .clicked();
                            delete = ribbon::control(
                                ui,
                                "delete",
                                "",
                                "Supprimer la illustration · Ctrl+Z pour annuler",
                                false,
                            )
                            .clicked();
                        });
                    });
            });
        if let Some((selection, x, y, page)) = move_to {
            self.word.session.sel = selection;
            let result = gandalfabet::visual_objects::move_on_page(&mut self.word.session, x, y, page);
            self.message(result, "Blocs déplacés · Ctrl+Z pour annuler");
        }
        if let Some((selection,width))=resize_to{self.word.session.sel=selection;let result=gandalfabet::visual_objects::resize(&mut self.word.session,width);self.message(result,"Taille modifiée · Ctrl+Z pour annuler");}
        if edit {
            self.dialog = Some(match model.kind {
 gandalfabet::visual_objects::Kind::Blocs(m)=>dialogs::Dialog::Scratch(m),
 gandalfabet::visual_objects::Kind::Timeline(t)=>dialogs::Dialog::Timeline(t),
 gandalfabet::visual_objects::Kind::Chart(m)=>dialogs::Dialog::Chart{labels:m.labels,values:m.values,line:m.line,options:m.options},
 gandalfabet::visual_objects::Kind::Image=>return,
 });
        }
        if detach{let result=gandalfabet::visual_objects::detach_from_table(&mut self.word.session);self.message(result,"Image sortie du tableau · Ctrl+Z pour annuler");}
        if delete {
            let result = gandalfabet::visual_objects::delete(&mut self.word.session);
            self.message(result, "Illustration supprimée · Ctrl+Z pour annuler");
        }
    }
}

#[cfg(test)]
mod toolbar_tests {
 use super::*;
 #[test]
 fn object_toolbar_stays_below_header_and_inside_viewport(){
  for (w,h) in [(800.,580.),(1280.,800.),(1920.,1080.)]{
   let viewport=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(w,h));
   let object=egui::Rect::from_min_size(egui::pos2(w*0.3,280.),egui::vec2(w*0.4,180.));
   let p=toolbar_position(object,viewport,275.);
   let toolbar=egui::Rect::from_min_size(p,egui::vec2(150.,40.));
   assert!(viewport.contains_rect(toolbar));assert!(toolbar.top()>=275.);
   assert!(!toolbar.intersects(object));
  }
 }
}
