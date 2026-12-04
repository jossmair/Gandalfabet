//! One set of mouse handles for cards, tables and all page drawings.
use super::*;
use gandalfabet::manipulation::{self,Target};
use wordcraft_doc::{Pos,Path,StoryRef};
#[derive(Clone)]struct Item{target:Target,page:usize,rect:egui::Rect}
#[derive(Clone)]struct Drag{item:Item,start:egui::Pos2,revision:u64,resize:bool,corner:usize}
#[derive(Clone)]
struct Turn {
    target: Target,
    revision: u64,
    rect: egui::Rect,
    start: f32,
    angle: f32,
}
fn turn_key(id: u64) -> egui::Id { egui::Id::new(("page-object-turn", id)) }
fn turned(rect: egui::Rect, point: egui::Pos2, degrees: f32) -> egui::Pos2 {
    rect.center() + egui::emath::Rot2::from_angle(degrees.to_radians()) * (point - rect.center())
}
fn paint_frame(painter: &egui::Painter, rect: egui::Rect, angle: f32, width: f32) {
    let corners = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    painter.add(egui::Shape::closed_line(
        corners.into_iter().map(|p| turned(rect, p, angle)).collect(),
        egui::Stroke::new(width, BLUE),
    ));
}
fn bearing(rect: egui::Rect, pointer: egui::Pos2) -> f32 {
    let offset = pointer - rect.center();
    offset.y.atan2(offset.x).to_degrees()
}
pub(super) fn hide_native_frame(s: &mut Session) -> bool {
    if wordcraft_engine::cmd::objects::object_selection(s).is_none() { return false; }
    let all = items(s);
    matches!(native_selected(s, &all), Some(Target::Object(_)))
}
pub(super) fn dragging(ctx:&egui::Context,id:u64)->bool{super::path_handles::dragging(ctx,id)||ctx.data(|d|d.get_temp::<Turn>(turn_key(id)).is_some())||ctx.data(|d|d.get_temp::<Drag>(egui::Id::new(("page-object-gesture",id))).is_some())}
fn items(s:&mut Session)->Vec<Item>{
 let layout=s.layout();let mut all:Vec<Item>=Vec::new();
 for(page,pg)in layout.pages.iter().enumerate(){for placed in &pg.items{match placed{
 wordcraft_engine::layout::Placed::Shape{rect,kind:wordcraft_doc::para::ShapeKind::TextBox,object:Some(p),..}=>{let target=Target::Object(p.clone());if !manipulation::protected(s,&target)&&!all.iter().any(|i|i.target==target){all.push(Item{target,page,rect:egui::Rect::from_min_size(egui::pos2(rect.x,rect.y),egui::vec2(rect.w,rect.h))});}}
 wordcraft_engine::layout::Placed::Graphic{story,path,off,rect,..}|wordcraft_engine::layout::Placed::Object{story,path,off,rect,..}=>{
 let p=Pos{story:*story,path:path.clone(),off:*off};let target=Target::Object(p.clone());if manipulation::protected(s,&target){continue;}
 let Some(o)=s.doc.para_at(&p).and_then(|v|v.object_at(*off))else{continue;};if o.frame().is_none(){continue;}
 if path.0.len()>1&&matches!(o,wordcraft_doc::InlineObject::Graphic{graphic,..}if graphic.app_data.is_none())&&s.doc.body.get(path.0[0]as usize).and_then(|b|b.as_table()).is_some_and(|t|t.props.description.as_deref().is_some_and(|d|d.starts_with("ecrinator-math-"))){continue;}
 all.push(Item{target,page,rect:egui::Rect::from_min_size(egui::pos2(rect.x,rect.y),egui::vec2(rect.w,rect.h))});}
 wordcraft_engine::layout::Placed::Cell{story,table,rect,..}if *story==StoryRef::Body&&table.0.len()==1=>{
 let target=Target::Table(table.clone());if manipulation::protected(s,&target){continue;}let rect=egui::Rect::from_min_size(egui::pos2(rect.x,rect.y),egui::vec2(rect.w,rect.h));
 if let Some(old)=all.iter_mut().find(|i|i.page==page&&i.target==target){old.rect=old.rect.union(rect);}else{all.push(Item{target,page,rect});}}
 _=>{}
 }}}
 all
}
fn native_selected(s:&Session,all:&[Item])->Option<Target>{
 all.iter().find(|i|matches!(&i.target,Target::Object(p)if s.sel.anchor.story==p.story&&s.sel.focus.story==p.story&&s.sel.anchor.path==p.path&&s.sel.focus.path==p.path&&s.sel.anchor.off.min(s.sel.focus.off)==p.off&&s.sel.anchor.off.max(s.sel.focus.off)==p.off+3)).map(|i|i.target.clone()).or_else(||{
 let at=&s.sel.focus;(at.story==StoryRef::Body&&at.path.0.len()>1).then(||Target::Table(Path(vec![at.path.0[0]]))).filter(|t|all.iter().any(|i|&i.target==t))
 })
}
impl App{
 pub(super) fn page_objects(&mut self,ctx:&egui::Context){
 let key=egui::Id::new(("page-object-gesture",self.active_id));
 let turning_key = turn_key(self.active_id);
 if egui::Popup::is_any_open(ctx)||self.dialog.is_some()||self.pending.is_some()||wordcraft_ui_egui::crop::active(&self.word).is_some()||!self.draw.selection_mode(){super::path_handles::cancel(ctx,self.active_id);ctx.data_mut(|d|{d.remove::<Drag>(key);d.remove::<Turn>(turning_key);});return;}
 let mut active=ctx.data(|d|d.get_temp::<Drag>(key));
 if ctx.input(|i|i.key_pressed(egui::Key::Escape))||active.as_ref().is_some_and(|g|g.revision!=self.word.session.rev()){ctx.data_mut(|d|d.remove::<Drag>(key));active=None;}
 let mut all=items(&mut self.word.session);let selected=native_selected(&self.word.session,&all);all.sort_by_key(|i|selected.as_ref()==Some(&i.target));let scale=self.word.canvas.scale;let Some(view)=self.word.canvas.canvas_rect else{return;};
 let mut commit=None;let mut edit=None;let mut edit_at=None;let mut delete=None;let mut detach=None;
 let mut rotate = None;
 let mut turning = ctx.data(|d| d.get_temp::<Turn>(turning_key));
 if ctx.input(|i| i.key_pressed(egui::Key::Escape)) ||
     turning.as_ref().is_some_and(|g| g.revision != self.word.session.rev() || selected.as_ref() != Some(&g.target)) {
     turning = None;
 }
 for item in &all{
 let Some(paper)=self.word.canvas.page_rects.get(item.page).copied()else{continue;};
 let r=egui::Rect::from_min_size(paper.min+item.rect.min.to_vec2()*scale,item.rect.size()*scale);if !r.intersects(view){continue;}
 let chosen=selected.as_ref()==Some(&item.target);
 let rotation = match &item.target {
     Target::Object(pos) => self.word.session.doc.para_at(pos)
         .and_then(|p| p.object_at(pos.off))
         .and_then(|object| object.frame()).map(|(_, _, frame)| frame.spin().deg),
     Target::Table(_) => None,
 };
 let angle = rotation.unwrap_or(0.);
 if let Some(angle) = rotation.filter(|_| chosen) {
     let id = key.with(("rotate", format!("{:?}", item.target)));
     let handle_rect = turning.as_ref().filter(|g| g.target == item.target).map_or(r, |g| g.rect);
     let corner = turned(handle_rect, handle_rect.right_top() + egui::vec2(24., -18.), angle);
     let center = egui::pos2(
         corner.x.clamp(view.left() + 16., (view.right() - 16.).max(view.left() + 16.)),
         corner.y.clamp(view.top() + 16., (view.bottom() - 16.).max(view.top() + 16.)),
     );
     let handle = egui::Area::new(id).order(egui::Order::Tooltip).movable(false)
         .fixed_pos(center - egui::vec2(16., 16.)).show(ctx, |ui| {
             let (rect, response) = ui.allocate_exact_size(egui::vec2(32., 32.), egui::Sense::drag());
             ui.painter().rect(rect, 8., Color32::WHITE, egui::Stroke::new(1., BLUE), egui::StrokeKind::Inside);
             glyph::paint(ui, "edu-rotate", rect.shrink(7.));
             response.on_hover_cursor(egui::CursorIcon::Grab)
                 .on_hover_text("Glisser pour pivoter · Maj : pas de 15°")
         }).inner;
     ctx.data_mut(|d| d.insert_temp(egui::Id::new("object-rotate-rect"), handle.rect));
     if handle.drag_started() {
         if let Some(start) = ctx.input(|i| i.pointer.press_origin()) {
             turning = Some(Turn { target: item.target.clone(), revision: self.word.session.rev(), rect: r,
                 start: bearing(r, start), angle });
         }
     }
     if let Some(turn) = turning.as_ref().filter(|g| g.target == item.target) {
         if let Some(pointer) = ctx.pointer_latest_pos() {
             let mut degrees = turn.angle + bearing(turn.rect, pointer) - turn.start;
             if ctx.input(|i| i.modifiers.shift) { degrees = (degrees / 15.).round() * 15.; }
             if handle.drag_stopped() {
                 rotate = Some((turn.target.clone(), degrees));
             } else {
                 paint_frame(&ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, key.with("turn-preview"))),
                     turn.rect, degrees, 1.8);
                 ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
             }
         }
         if handle.drag_stopped() { turning = None; }
         continue;
     }
 }
 if let Target::Object(pos)=&item.target{if let Some(model)=self.word.session.doc.para_at(pos).and_then(|p|p.object_at(pos.off)).filter(|object|object.frame().is_some_and(|(_,_,frame)|frame.spin().deg == 0.)).and_then(gandalfabet::drawing::model){if model.elements.iter().all(|e|!e.shape.closed()){self.path_object(ctx,pos,&model,r,paper,scale,view,item.page,chosen,&mut edit,&mut delete);continue;}}}
 if ctx.input(|i|i.pointer.button_double_clicked(egui::PointerButton::Primary))&&ctx.pointer_latest_pos().is_some_and(|p|r.contains(p)){edit=Some(item.target.clone());if let Some(pointer)=ctx.pointer_latest_pos(){let at=(pointer-paper.min)/scale;edit_at=self.word.session.layout().hit(item.page,at.x,at.y,StoryRef::Body);}}

 if chosen{ctx.data_mut(|d|{d.insert_temp(egui::Id::new("scratch-page-move-rect"),egui::Rect::from_min_max(r.min-egui::vec2(5.,5.),egui::pos2(r.right()+5.,r.top()+5.)));d.insert_temp(egui::Id::new("geometry-page-move-rect"),egui::Rect::from_min_max(r.min-egui::vec2(5.,5.),egui::pos2(r.right()+5.,r.top()+5.)));});}let hover=ctx.pointer_latest_pos().is_some_and(|p|r.expand(10.).contains(p));
 if chosen || (hover && angle == 0.) { paint_frame(&ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip,key.with("outline"))),r,angle,if chosen{1.6}else{1.}); }
 let strips=[egui::Rect::from_min_max(r.min-egui::vec2(5.,5.),egui::pos2(r.right()+5.,r.top()+5.)),egui::Rect::from_min_max(egui::pos2(r.left()-5.,r.bottom()-5.),r.max+egui::vec2(5.,5.)),egui::Rect::from_min_max(r.min-egui::vec2(5.,0.),egui::pos2(r.left()+5.,r.bottom())),egui::Rect::from_min_max(egui::pos2(r.right()-5.,r.top()),r.max+egui::vec2(5.,0.))];
 let mut zones:Vec<(egui::Rect,bool,usize)>=strips.into_iter().enumerate().filter(|_| angle == 0.).map(|(i,r)|(r,false,i)).collect();
 if chosen||hover{zones.push((egui::Rect::from_min_size(egui::pos2((r.left()-32.).max(view.left()+2.),r.top()+4.),egui::vec2(28.,28.)).translate(turned(r,r.left_top(),angle)-r.left_top()),false,4));}
 if chosen{for(i,p)in[r.left_top(),r.right_top(),r.left_bottom(),r.right_bottom()].into_iter().enumerate(){zones.push((egui::Rect::from_center_size(turned(r,p,angle),egui::vec2(18.,18.)),true,i));}}
 for(zone,resize,index)in zones{
 let zone=zone.intersect(view);if !zone.is_positive(){continue;}
 let response=egui::Area::new(egui::Id::new(("object-handle",self.active_id,format!("{:?}",item.target),item.page,resize,index))).order(egui::Order::Tooltip).movable(false).fixed_pos(zone.min).show(ctx,|ui|{
 let(rect,hit)=ui.allocate_exact_size(zone.size(),egui::Sense::click_and_drag());
 if resize{ui.painter().rect_filled(rect.shrink(4.),2.,Color32::WHITE);ui.painter().rect_stroke(rect.shrink(4.),2.,egui::Stroke::new(1.5,BLUE),egui::StrokeKind::Inside);}else if index==4{ui.painter().rect_filled(rect,6.,Color32::WHITE);glyph::paint(ui,"draw-move",rect.shrink(4.));}
 hit.on_hover_cursor(if resize{if index==0||index==3{egui::CursorIcon::ResizeNwSe}else{egui::CursorIcon::ResizeNeSw}}else{egui::CursorIcon::Grab}).on_hover_text(if resize{"Glisser pour changer la taille"}else{"Glisser pour déplacer cet élément"})
 }).inner;
 ctx.data_mut(|d|{d.insert_temp(egui::Id::new(("object-handle-rect",format!("{:?}",item.target),resize,index)),zone);if resize&&chosen{d.insert_temp(egui::Id::new(("scratch-resize-corner",index)),zone);if index==3{d.insert_temp(egui::Id::new("drawing-resize-handle"),zone);}}});
 if response.clicked()||response.drag_started(){manipulation::select(&mut self.word.session,&item.target);if let Target::Object(p)=&item.target{self.draw.select_object(&self.word.session,p);}else{self.draw.clear_selection();}}
 if response.drag_started(){if let Some(start)=ctx.input(|i|i.pointer.press_origin()){active=Some(Drag{item:item.clone(),start,revision:self.word.session.rev(),resize,corner:index});}}
 if response.dragged()||response.drag_stopped(){if let Some(g)=active.as_ref().filter(|g|g.item.target==item.target){if let Some(p)=ctx.pointer_latest_pos(){let delta=(p-g.start)/scale;let delta=if g.resize{egui::emath::Rot2::from_angle(-angle.to_radians())*delta}else{delta};let mut ghost=g.item.rect;
 if g.resize{let dx=delta.x*if g.corner==0||g.corner==2{-1.}else{1.};let dy=delta.y*if g.corner<2{-1.}else{1.};let change=if dx.abs()>dy.abs(){dx}else{dy*g.item.rect.width()/g.item.rect.height().max(1.)};let(min,max)=manipulation::width_limits(&self.word.session,&g.item.target);let available=(paper.width()/scale-g.item.rect.left()-6.).min(max).max(min);let width=(g.item.rect.width()+change).clamp(min,available);ghost.max=ghost.min+g.item.rect.size()*width/g.item.rect.width().max(1.);}else{ghost=ghost.translate(delta);let floor=if item.page==0&&self.school.banner_visible(){self.word.session.doc.body.first().and_then(|b|b.as_table()).map(core::banner_height).unwrap_or(0.)+6.}else{6.};let at=egui::pos2(ghost.left().clamp(4.,(paper.width()/scale-ghost.width()-4.).max(4.)),ghost.top().clamp(floor,(paper.height()/scale-ghost.height()-6.).max(floor)));ghost=egui::Rect::from_min_size(at,ghost.size());}
 ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip,key.with("ghost"))).rect_stroke(egui::Rect::from_min_size(paper.min+ghost.min.to_vec2()*scale,ghost.size()*scale),3.,egui::Stroke::new(2.,BLUE),egui::StrokeKind::Outside);ctx.set_cursor_icon(if g.resize{egui::CursorIcon::ResizeNwSe}else{egui::CursorIcon::Grabbing});
 if response.drag_stopped(){commit=Some((g.clone(),ghost));}
 }}}
 }
 if chosen{
 let floor=if item.page==0{paper.top()+self.word.session.doc.body.first().and_then(|b|b.as_table()).map(core::banner_height).unwrap_or(0.)*scale}else{view.top()};
 let origin=egui::pos2((r.right()-110.).clamp(view.left()+4.,(view.right()-114.).max(view.left()+4.)),(r.top()-38.).max(floor+4.).max(view.top()+4.));
 egui::Area::new(key.with("actions")).order(egui::Order::Tooltip).movable(false).fixed_pos(origin).show(ctx,|ui|{egui::Frame::new().fill(Color32::WHITE).corner_radius(9.).stroke(egui::Stroke::new(1.,Color32::from_rgb(210,225,247))).inner_margin(3.).show(ui,|ui|{ui.horizontal(|ui|{
 if ribbon::control(ui,"edit","","Modifier cet élément",false).clicked(){edit=Some(item.target.clone());}
 if matches!(&item.target,Target::Object(p)if p.path.0.len()>1){let r=ribbon::control(ui,"unlink","","Sortir l’image du tableau",false);ctx.data_mut(|d|d.insert_temp(egui::Id::new("image-detach-rect"),r.rect));if r.clicked(){detach=Some(item.clone());}}
 let r=ribbon::control(ui,"delete","","Supprimer cet élément",false);ctx.data_mut(|d|d.insert_temp(egui::Id::new("selected-box-trash-rect"),r.rect));if r.clicked(){delete=Some(item.target.clone());}
 });});});
 }
 }
 ctx.data_mut(|d| { if let Some(turn) = turning { d.insert_temp(turning_key, turn); } else { d.remove::<Turn>(turning_key); } });
 if let Some((target, degrees)) = rotate {
     let result = manipulation::rotate(&mut self.word.session, &target, degrees);
     self.message(result, "Élément pivoté · Ctrl+Z pour annuler");
     active = None;
 }
 if let Some((g,rect))=commit{if g.revision==self.word.session.rev(){let result=if g.resize{manipulation::resize(&mut self.word.session,&g.item.target,rect.width()).map(|_|())}else{manipulation::move_to(&mut self.word.session,&g.item.target,g.item.page,rect.left(),rect.top()).map(|t|{if let Target::Object(p)=t{self.draw.select_object(&self.word.session,&p);}})};self.message(result,"Élément déplacé ou redimensionné · Ctrl+Z pour annuler");}active=None;}
 if let Some(item)=detach{let r=manipulation::move_to(&mut self.word.session,&item.target,item.page,item.rect.left(),item.rect.top());self.message(r.map(|_|()),"Image sortie du tableau");}
 if let Some(target)=delete{let r=manipulation::delete(&mut self.word.session,&target);self.message(r,"Élément supprimé · Ctrl+Z pour annuler");active=None;}
 if let Some(target)=edit{manipulation::select(&mut self.word.session,&target);if let Some((_,model))=gandalfabet::school_figures::selected(&self.word.session){self.dialog=Some(dialogs::Dialog::SchoolFigure(model));}else if let Some((_,model))=gandalfabet::diagrams::selected(&self.word.session){self.dialog=Some(dialogs::Dialog::Diagram(model.into()));}else{match &target{
 Target::Object(p)=>{if let Some(id)=gandalfabet::text_box::story(&self.word.session,p){self.word.session.sel=Selection::caret(self.word.session.doc.start_of(StoryRef::Part(id)));self.draw.active=false;self.word.canvas.want_focus=true;}else if let Some((_,g))=gandalfabet::geometry::selected(&self.word.session){self.dialog=Some(dialogs::Dialog::Geometry(g));}else if let Some((_,v))=gandalfabet::visual_objects::selected(&self.word.session){self.dialog=match v.kind{gandalfabet::visual_objects::Kind::Blocs(m)=>Some(dialogs::Dialog::Scratch(m)),gandalfabet::visual_objects::Kind::Timeline(m)=>Some(dialogs::Dialog::Timeline(m)),gandalfabet::visual_objects::Kind::Chart(m)=>Some(dialogs::Dialog::Chart{labels:m.labels,values:m.values,line:m.line,options:m.options}),gandalfabet::visual_objects::Kind::Image=>{self.draw.active=false;let r=self.word.run("ui.crop",json!({}));self.message(r.map(|_|()),"Rogner l’image : glisse les poignées");None}};}else{self.draw.active=true;self.draw.select_object(&self.word.session,p);}}
 Target::Table(_)=>{if gandalfabet::blocks::selected(&self.word.session){if let Ok(style)=gandalfabet::blocks::appearance(&self.word.session){self.dialog=Some(dialogs::Dialog::Box(style));}}else if let Some((_,m))=gandalfabet::math_tables::selected(&self.word.session){self.dialog=Some(dialogs::Dialog::MathTable(m));}else{if let Some(at)=edit_at{self.word.session.sel=Selection::caret(at);}self.draw.active=false;self.word.canvas.want_focus=true;}}
 }}}
 ctx.data_mut(|d|{if let Some(g)=active{d.insert_temp(key,g);}else{d.remove::<Drag>(key);}});
 }
}
