//! Shared, reversible placement for editable tables and page illustrations.
use wordcraft_doc::{Block, Path, Pos, StoryRef, Paragraph, para_block, para::{Anchor,Wrap}};
use wordcraft_engine::{Session,Selection};
use std::sync::Arc;
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Target{Object(Pos),Table(Path)}
pub fn protected(s:&Session,t:&Target)->bool{match t{Target::Table(p)=>p.0.len()!=1||s.doc.table(StoryRef::Body,p).is_none_or(|t|t.props.geometry_locked||t.props.content_locked||t.props.caption.as_deref()==Some(crate::core::HEADER)),Target::Object(p)=>p.story!=StoryRef::Body||p.path.0.first()==Some(&0)&&s.doc.body.first().and_then(|b|b.as_table()).is_some_and(|t|t.props.caption.as_deref()==Some(crate::core::HEADER))}}
pub fn select(s:&mut Session,t:&Target){match t{Target::Object(p)=>s.sel=Selection{anchor:p.clone(),focus:Pos{off:p.off+3,..p.clone()}},Target::Table(p)=>{let mut path=p.0.clone();path.extend([0,0,0]);s.sel=Selection::caret(Pos{story:StoryRef::Body,path:Path(path),off:0});}}}
fn detach(s:&mut Session,p:&Pos)->Result<Pos,String>{
 if p.path.0.len()==1{return Ok(p.clone());}
 let object=s.doc.para_at(p).and_then(|v|v.object_at(p.off)).cloned().ok_or("Élément introuvable")?;
 s.doc.delete_range(p,&Pos{off:p.off+3,..p.clone()}).map_err(|e|e.to_string())?;
 let index=p.path.0[0] as usize+1;s.doc.body.insert(index,para_block(Paragraph::new()));
 let at=Pos{story:StoryRef::Body,path:Path(vec![index as u32]),off:0};s.doc.insert_object(&at,object,&s.typing_props()).map_err(|e|e.to_string())?;Ok(at)
}
pub fn move_to(s:&mut Session,t:&Target,page:usize,x:f32,y:f32)->Result<Target,String>{
 if protected(s,t)||!x.is_finite()||!y.is_finite(){return Err("Cet élément est protégé ou sa position est invalide.".into());}
 let layout=s.layout();let pg=layout.pages.get(page).ok_or("Page introuvable")?;let(pw,ph)=(pg.w,pg.h);
 let table_height=if let Target::Table(path)=t{let mut top=f32::INFINITY;let mut bottom=0f32;for item in &pg.items{if let wordcraft_engine::layout::Placed::Cell{table,rect,..}=item{if table==path{top=top.min(rect.y);bottom=bottom.max(rect.y+rect.h);}}}(bottom-top).max(24.)}else{24.};
 let floor=if page==0&&crate::core::School::read(&s.doc).banner_visible(){s.doc.body.first().and_then(|b|b.as_table()).map(crate::core::banner_height).unwrap_or(0.)+6.}else{6.};
 let before=s.edit_snapshot();s.checkpoint("Déplacer l’élément");
 let result=(||{let target=match t{
 Target::Object(p)=>{let p=detach(s,p)?;let para=s.doc.para_mut(p.story,&p.path).map_err(|e|e.to_string())?;let o=para.object_at_mut(p.off).ok_or("Élément introuvable")?;let(w,h,_)=o.frame().ok_or("Ce type d’élément ne possède pas de cadre")?;let f=o.float_mut().ok_or("Cadre introuvable")?;
 f.wrap=Wrap::InFrontOfText;f.h_rel=Anchor::Page;f.v_rel=Anchor::Page;f.h_align=None;f.v_align=None;f.x=x.clamp(4.,(pw-w-4.).max(4.));f.y=y.clamp(floor,(ph-h-4.).max(floor));f.outside_cell=true;f.pinned_page=Some(page);para.touch();Target::Object(p)}
 Target::Table(p)=>{let table=s.doc.table_mut(StoryRef::Body,p).map_err(|e|e.to_string())?;let width=table.grid.iter().sum::<f32>();let mut f=table.props.float.unwrap_or_default();f.h_rel=Anchor::Page;f.v_rel=Anchor::Page;f.h_align=None;f.v_align=None;f.x=x.clamp(4.,(pw-width-4.).max(4.));f.y=y.clamp(floor,(ph-table_height-6.).max(floor));f.dist=[6.,4.,6.,4.];f.overlap=true;table.props.float=Some(f);Target::Table(p.clone())}
 };select(s,&target);s.touch();s.relayout();Ok(target)})();if result.is_err(){s.restore(before);}result
}
fn scale_table(t:&mut wordcraft_doc::Table,ratio:f32){
 for w in &mut t.grid{*w*=ratio;}if let Some(w)=&mut t.props.width{*w*=ratio;}
 for row in &mut t.rows{for cell in &mut row.cells{if let Some(w)=&mut cell.props.width{*w*=ratio;}for block in &mut cell.blocks{if let Block::Table(child)=Arc::make_mut(block){scale_table(child,ratio);}}}}
}
/// Keep editable models inside the dimensions their editors can reopen.
pub fn width_limits(s:&Session,t:&Target)->(f32,f32){
 let cm=72./2.54;
 match t{
  Target::Object(p)=>{let object=s.doc.para_at(p).and_then(|v|v.object_at(p.off));
   if matches!(object,Some(wordcraft_doc::InlineObject::Image{alt,..}|wordcraft_doc::InlineObject::Graphic{alt,..})if alt.starts_with("Écrinator.Scratch.v1:")){(3.*cm,16.*cm)}
   else if object.and_then(crate::geometry::model).is_some(){(3.*cm,26.*cm)}
   else{(12.,900.)}
  }
  Target::Table(_)=>(100.,1100.),
 }
}
pub fn resize(s:&mut Session,t:&Target,width:f32)->Result<(),String>{
 let (min,max)=width_limits(s,t);
 if protected(s,t)||!width.is_finite()||!(min..=max).contains(&width){return Err("Taille invalide ou élément protégé".into());}
 select(s,t);if matches!(t,Target::Object(_))&&crate::scratch::selected(s).is_some(){return crate::scratch::resize(s,width*2.54/72.);}
 let before=s.edit_snapshot();s.checkpoint("Redimensionner l’élément");
 let result=(||{match t{
 Target::Object(p)=>{let para=s.doc.para_mut(p.story,&p.path).map_err(|e|e.to_string())?;let o=para.object_at_mut(p.off).ok_or("Élément introuvable")?;let(w,h,_)=o.frame().ok_or("Cadre introuvable")?;o.set_size(width,h*width/w.max(1.));para.touch();}
 Target::Table(p)=>{select(s,t);let model=crate::math_tables::selected(s).map(|(_,m)|m);let float=s.doc.table(StoryRef::Body,p).and_then(|t|t.props.float);if let Some(mut m)=model{match &mut m{crate::math_tables::Model::Conversion(v)=>v.width=width,crate::math_tables::Model::Proportion(v)=>v.width=width};let mut replacement=m.table()?;replacement.props.float=float;*s.doc.table_mut(StoryRef::Body,p).map_err(|e|e.to_string())?=replacement;}else{let table=s.doc.table_mut(StoryRef::Body,p).map_err(|e|e.to_string())?;let old=table.grid.iter().sum::<f32>().max(1.);scale_table(table,width/old);}}
 }select(s,t);s.touch();s.relayout();Ok(())})();if result.is_err(){s.restore(before);}result
}
pub fn rotate(s: &mut Session, target: &Target, degrees: f32) -> Result<(), String> {
    let Target::Object(pos) = target else {
        return Err("Seuls les objets graphiques peuvent pivoter".into());
    };
    if protected(s, target) || !degrees.is_finite() {
        return Err("Angle invalide ou élément protégé".into());
    }
    let before = s.edit_snapshot();
    s.checkpoint("Pivoter l’élément");
    let result = (|| {
        let paragraph = s.doc.para_mut(pos.story, &pos.path).map_err(|error| error.to_string())?;
        let frame = paragraph.object_at_mut(pos.off)
            .and_then(|object| object.float_mut())
            .ok_or("Cadre introuvable")?;
        let mut spin = frame.spin();
        spin.deg = degrees.rem_euclid(360.);
        frame.set_spin(spin);
        paragraph.touch();
        select(s, target);
        s.touch();
        s.relayout();
        Ok(())
    })();
    if result.is_err() {
        s.restore(before);
    }
    result
}

pub fn delete(s:&mut Session,t:&Target)->Result<(),String>{
 if protected(s,t){return Err("Cet élément est protégé".into());}
 let before=s.edit_snapshot();s.checkpoint("Supprimer l’élément");let result=(||{match t{Target::Object(p)=>{let at=s.doc.delete_range(p,&Pos{off:p.off+3,..p.clone()}).map_err(|e|e.to_string())?;s.sel=Selection::caret(at);},Target::Table(p)=>{s.doc.body.remove(p.0[0]as usize);s.doc.ensure_nonempty();s.sel=Selection::caret(crate::core::writing_position(&s.doc));}}s.touch();s.relayout();Ok(())})();if result.is_err(){s.restore(before);}result
}
