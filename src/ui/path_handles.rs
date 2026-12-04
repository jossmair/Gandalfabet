//! Open drawings are selected on their stroke and edited by their endpoints.
use super::*;
use gandalfabet::{drawing::{self,Drawing},manipulation::{self,Target}};
use wordcraft_doc::Pos;
#[derive(Clone)]struct Drag{pos:Pos,points:Vec<Vec<[f32;2]>>,model:Drawing,start:egui::Pos2,end:Option<(usize,usize)>,revision:u64}
fn key(id:u64)->egui::Id{egui::Id::new(("open-path-drag",id))}
pub(super) fn selected(s:&Session)->bool{wordcraft_engine::cmd::objects::object_selection(s).and_then(|(_,o)|drawing::model(o)).is_some_and(|m|m.elements.iter().all(|e|!e.shape.closed()))}
pub(super) fn cancel(ctx:&egui::Context,id:u64){ctx.data_mut(|d|d.remove::<Drag>(key(id)));}
pub(super) fn dragging(ctx:&egui::Context,id:u64)->bool{ctx.data(|d|d.get_temp::<Drag>(key(id))).is_some()}
fn distance(p:egui::Pos2,a:egui::Pos2,b:egui::Pos2)->f32{let v=b-a;let t=((p-a).dot(v)/v.length_sq().max(0.01)).clamp(0.,1.);p.distance(a+v*t)}
impl App{
 pub(super) fn path_object(&mut self,ctx:&egui::Context,pos:&Pos,model:&Drawing,r:egui::Rect,paper:egui::Rect,scale:f32,view:egui::Rect,page:usize,chosen:bool,edit:&mut Option<Target>,delete:&mut Option<Target>){
 let k=key(self.active_id);let mut active=ctx.data(|d|d.get_temp::<Drag>(k));
 if ctx.input(|i|i.key_pressed(egui::Key::Escape))||active.as_ref().is_some_and(|g|g.revision!=self.word.session.rev()){active=None;}
 let ratio=r.width()/model.canvas[0]/scale;
 let mut points=model.elements.iter().map(|e|e.points.iter().map(|p|[(r.left()-paper.left())/scale+p[0]*ratio,(r.top()-paper.top())/scale+p[1]*ratio]).collect::<Vec<_>>()).collect::<Vec<_>>();
 let screen=|p:[f32;2]|paper.min+egui::vec2(p[0],p[1])*scale;
 let pointer=ctx.pointer_latest_pos();let hit=pointer.is_some_and(|p|view.contains(p)&&points.iter().any(|path|path.windows(2).any(|w|distance(p,screen(w[0]),screen(w[1]))<8.)));
 if active.is_some()&&!ctx.input(|i|i.pointer.primary_down()||i.pointer.any_released()){active=None;}
 let owns=active.as_ref().is_some_and(|g|g.pos==*pos);
 if chosen&&!hit&&!owns&&ctx.input(|i|i.pointer.button_pressed(egui::PointerButton::Primary)){if let Some(pointer)=pointer.filter(|p|paper.contains(*p)&&view.contains(*p)){let p=(pointer-paper.min)/scale;if let Some(at)=self.word.session.layout().hit(page,p.x,p.y,wordcraft_doc::StoryRef::Body){self.word.session.sel=Selection::caret(at);self.word.canvas.want_focus=true;self.draw.clear_selection();}}}

 let mut zones=Vec::new();if hit||owns{if let Some(p)=pointer{zones.push((egui::Rect::from_center_size(p,egui::vec2(20.,20.)),None));}}
 if chosen{for(i,path)in points.iter().enumerate(){for j in [0,path.len()-1]{zones.push((egui::Rect::from_center_size(screen(path[j]),egui::vec2(20.,20.)),Some((i,j))));}}}
 for(zone,end)in zones{if let Some((i,j))=end{ctx.data_mut(|d|d.insert_temp(egui::Id::new(("path-endpoint-rect",i,j)),zone));}let response=egui::Area::new(egui::Id::new(("path-handle",self.active_id,format!("{pos:?}"),end))).order(egui::Order::Tooltip).fixed_pos(zone.min).movable(false).show(ctx,|ui|{
 let(rect,r)=ui.allocate_exact_size(zone.size(),egui::Sense::click_and_drag());if end.is_some(){ui.painter().circle_filled(rect.center(),5.,Color32::WHITE);ui.painter().circle_stroke(rect.center(),5.,egui::Stroke::new(1.5,BLUE));}r.on_hover_cursor(if end.is_some(){egui::CursorIcon::Crosshair}else{egui::CursorIcon::Grab}).on_hover_text(if end.is_some(){"Glisser pour modifier cette extrémité"}else{"Glisser le trait · double-clic pour modifier"})
 }).inner;
 if response.clicked()||response.drag_started(){manipulation::select(&mut self.word.session,&Target::Object(pos.clone()));self.draw.select_object(&self.word.session,pos);}
 if response.double_clicked(){*edit=Some(Target::Object(pos.clone()));}
 if response.drag_started(){if let Some(start)=ctx.input(|i|i.pointer.press_origin()){active=Some(Drag{pos:pos.clone(),points:points.clone(),model:model.clone(),start,end,revision:self.word.session.rev()});}}
 }
 if let Some(g)=active.as_ref().filter(|g|g.pos==*pos){if let Some(pointer)=pointer{
 points=g.points.clone();let delta=(pointer-g.start)/scale;let floor=if page==0&&self.school.banner_visible(){self.word.session.doc.body.first().and_then(|b|b.as_table()).map(core::banner_height).unwrap_or(0.)+8.}else{8.};
 if let Some((i,j))=g.end{points[i][j]=[(g.points[i][j][0]+delta.x).clamp(8.,paper.width()/scale-8.),(g.points[i][j][1]+delta.y).clamp(floor,paper.height()/scale-8.)];}else{let minx=g.points.iter().flatten().map(|p|p[0]).fold(f32::INFINITY,f32::min);let maxx=g.points.iter().flatten().map(|p|p[0]).fold(0f32,f32::max);let miny=g.points.iter().flatten().map(|p|p[1]).fold(f32::INFINITY,f32::min);let maxy=g.points.iter().flatten().map(|p|p[1]).fold(0f32,f32::max);let dx=delta.x.clamp(8.-minx,paper.width()/scale-8.-maxx);let dy=delta.y.clamp(floor-miny,(paper.height()/scale-8.-maxy).max(floor-miny));for p in points.iter_mut().flatten(){p[0]+=dx;p[1]+=dy;}}
 ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
 if ctx.input(|i|i.pointer.any_released()){
 let minx=points.iter().flatten().map(|p|p[0]).fold(f32::INFINITY,f32::min).max(12.)-12.;let miny=points.iter().flatten().map(|p|p[1]).fold(f32::INFINITY,f32::min).max(12.)-12.;let maxx=points.iter().flatten().map(|p|p[0]).fold(0f32,f32::max)+12.;let maxy=points.iter().flatten().map(|p|p[1]).fold(0f32,f32::max)+12.;let mut changed=g.model.clone();changed.canvas=[(maxx-minx).max(24.),(maxy-miny).max(24.)];changed.width_cm=changed.canvas[0]*2.54/72.;for(e,path)in changed.elements.iter_mut().zip(&points){e.points=path.iter().map(|p|[p[0]-minx,p[1]-miny]).collect();}let result=drawing::update(&mut self.word.session,pos,&changed,[minx,miny]);self.message(result,"Trait modifié · Ctrl+Z pour annuler");active=None;
 }
 }}
 if chosen||hit||owns{let painter=ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip,k.with("stroke")));for path in &points{painter.add(egui::Shape::line(path.iter().map(|p|screen(*p)).collect(),egui::Stroke::new(2.5,BLUE)));}}
 if chosen{let at=egui::pos2((r.right()-76.).clamp(view.left()+4.,(view.right()-80.).max(view.left()+4.)),(r.top()-38.).max(view.top()+4.));egui::Area::new(k.with("actions")).order(egui::Order::Tooltip).fixed_pos(at).movable(false).show(ctx,|ui|{egui::Frame::new().fill(Color32::WHITE).corner_radius(8.).inner_margin(3.).show(ui,|ui|{ui.horizontal(|ui|{if ribbon::control(ui,"edit","","Modifier le trait",false).clicked(){*edit=Some(Target::Object(pos.clone()));}if pos.path.0.len()>1&&ribbon::control(ui,"unlink","","Sortir le trait du tableau",false).clicked(){let result=manipulation::move_to(&mut self.word.session,&Target::Object(pos.clone()),page,(r.left()-paper.left())/scale,(r.top()-paper.top())/scale);match result{Ok(Target::Object(at))=>{self.draw.select_object(&self.word.session,&at);self.status="Trait détaché du tableau · Ctrl+Z pour annuler".into();},Ok(_)=>{},Err(e)=>self.status=e};}
 if ribbon::control(ui,"delete","","Supprimer le trait",false).clicked(){*delete=Some(Target::Object(pos.clone()));}});});});}
 ctx.data_mut(|d|{if let Some(g)=active{d.insert_temp(k,g);}else{d.remove::<Drag>(k);}});
 }
}
