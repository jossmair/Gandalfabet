use super::*;
use gandalfabet::digit_grid;
impl App{
 pub(super) fn digit_keys(&mut self,ctx:&egui::Context){
  if self.dialog.is_some()||self.pending.is_some()||!ctx.memory(|m|m.has_focus(egui::Id::new("wordcraft_canvas")))||digit_grid::selected(&self.word.session).is_none(){return;}
  let events=ctx.input_mut(|i|std::mem::take(&mut i.events));let mut keep=Vec::new();
  for event in events{let result=match &event{
   egui::Event::Text(t)|egui::Event::Paste(t)=>Some(digit_grid::enter(&mut self.word.session,t)),
   egui::Event::Key{key,pressed:true,modifiers,..}if !modifiers.command&&!modifiers.ctrl&&!modifiers.alt&&!modifiers.shift=>match key{
    egui::Key::ArrowRight=>{digit_grid::navigate(&mut self.word.session,1,0);Some(Ok(()))},egui::Key::ArrowLeft=>{digit_grid::navigate(&mut self.word.session,-1,0);Some(Ok(()))},egui::Key::ArrowUp=>{digit_grid::navigate(&mut self.word.session,0,-1);Some(Ok(()))},egui::Key::ArrowDown=>{digit_grid::navigate(&mut self.word.session,0,1);Some(Ok(()))},egui::Key::Backspace=>Some(digit_grid::erase(&mut self.word.session,true)),egui::Key::Delete=>Some(digit_grid::erase(&mut self.word.session,false)),egui::Key::Enter=>{digit_grid::navigate(&mut self.word.session,0,1);Some(Ok(()))},_=>None},_=>None};
   if let Some(result)=result{match result{Err(e)=>self.status=format!("Action impossible : {e}"),Ok(())=>self.status="Écriture case par case".into()}}else{keep.push(event);}
  }ctx.input_mut(|i|i.events=keep);
 }
 pub(super) fn calculation_context(&mut self,ctx:&egui::Context){
  if self.dialog.is_some()||self.pending.is_some()||gandalfabet::arithmetic::selected(&self.word.session).is_none(){return;}
  let Some(grid)=digit_grid::selected(&self.word.session)else{return;};
  let mut anchor=None;for(i,page)in self.word.session.layout().pages.iter().enumerate(){let Some(screen)=self.word.canvas.page_rects.get(i)else{continue;};for item in &page.items{if let wordcraft_engine::layout::Placed::Cell{table,rect,..}=item{if *table==grid.path{let point=screen.min+egui::vec2(rect.x,rect.y)*self.word.canvas.scale;anchor=Some(anchor.map_or(point,|old:egui::Pos2|egui::pos2(old.x.min(point.x),old.y.min(point.y))));}}}}
  let Some(anchor)=anchor else{return;};let mut lower=false;let mut rule=false;let mut add=false;let mut spread=false;let mut carry=false;
  egui::Area::new(egui::Id::new("operation-actions")).order(egui::Order::Foreground).fixed_pos(egui::pos2(anchor.x.max(8.),(anchor.y-38.).max(145.))).show(ctx,|ui|{egui::Frame::new().fill(Color32::WHITE).corner_radius(10.).inner_margin(5.).show(ui,|ui|{ui.horizontal(|ui|{if digit_grid::needs_spread(&self.word.session){spread=ribbon::control(ui,"edu-grid","Répartir","Répartir les chiffres dans les cases",false).clicked();}if grid.divider.is_some(){let r=ribbon::control(ui,"edu-down","Abaisser","Recopier le chiffre à abaisser, sans effectuer le calcul",false).on_hover_text("Choisis la case vide du reste : recopier le chiffre de la même colonne, sans calculer.");ctx.data_mut(|d|d.insert_temp(egui::Id::new("operation-lower-rect"),r.rect));lower=r.clicked();}rule=ribbon::control(ui,"edu-rule","Trait","Ajouter un trait de soustraction",false).on_hover_text("Tracer sous la ligne sélectionnée, du côté choisi de la division").clicked();add=ribbon::control(ui,"edu-row-add","Ligne","Ajouter une ligne",false).clicked();let r=ribbon::control(ui,"edu-carry","Retenues","Ajouter des petites cases de retenues",false).on_hover_text("Ajouter des petites cases de retenues au-dessus de la ligne choisie");ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("operation-carry-rect"),r.rect));carry=r.clicked();});});});
  if lower||rule||add||spread||carry{let r=if carry{gandalfabet::arithmetic::add_carry(&mut self.word.session)}else if spread{digit_grid::spread(&mut self.word.session)}else if add{digit_grid::add_row(&mut self.word.session)}else if lower{digit_grid::lower(&mut self.word.session)}else{digit_grid::rule(&mut self.word.session)};self.message(r,if carry{"Ligne de retenues ajoutée"}else if spread{"Chiffres répartis"}else if add{"Ligne ajoutée"}else if lower{"Chiffre abaissé"}else{"Trait ajouté"});self.word.canvas.want_focus=true;}
 }
}
