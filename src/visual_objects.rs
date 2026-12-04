//! Reversible page placement for illustrations, including images initially in cells.
use wordcraft_doc::{InlineObject,Pos,StoryRef,Path,Paragraph,para_block,para::{Wrap,Anchor}};
use wordcraft_engine::{Session,Selection};
#[derive(Clone)]
pub enum Kind{Blocs(crate::scratch::Script),Timeline(crate::timeline::Timeline),Chart(crate::charts::Model),Image}
#[derive(Clone)]
pub struct Visual{pub width_cm:f32,pub kind:Kind}
pub fn selected(s:&Session)->Option<(Pos,Visual)>{
 for at in [&s.sel.anchor,&s.sel.focus]{for off in [Some(at.off),at.off.checked_sub('\u{fffc}'.len_utf8())].into_iter().flatten(){
  let pos=Pos{off,..at.clone()};if pos.story!=StoryRef::Body{continue;}
  if pos.path.0.first()==Some(&0)&&s.doc.body.first().and_then(|b|b.as_table()).is_some_and(|t|t.props.caption.as_deref()==Some(crate::core::HEADER)){continue;}
  let obj=s.doc.para_at(&pos)?.object_at(off);let Some(obj)=obj else{continue;};
  let width=match obj{InlineObject::Image{w,..}|InlineObject::Graphic{w,..}=>*w,_=>continue};
  if crate::geometry::selected(s).is_some()||crate::drawing::model(obj).is_some(){return None;}
  let kind=if let Some((_,m))=crate::scratch::selected(s){Kind::Blocs(m)}else if let Some(m)=crate::timeline::model(obj){Kind::Timeline(m)}else if let Some(m)=crate::charts::model(obj){Kind::Chart(m)}else{Kind::Image};
  return Some((pos,Visual{width_cm:width*2.54/72.,kind}));
 }}None
}
fn detach(s:&mut Session,pos:Pos)->Result<Pos,String>{
 if pos.path.0.len()==1{return Ok(pos);}
 let object=s.doc.para_at(&pos).and_then(|p|p.object_at(pos.off)).cloned().ok_or("Illustration introuvable")?;
 let end=Pos{off:pos.off+'\u{fffc}'.len_utf8(),..pos.clone()};s.doc.delete_range(&pos,&end).map_err(|e|e.to_string())?;
 let index=pos.path.0[0]as usize+1;s.doc.body.insert(index,para_block(Paragraph::new()));
 let at=Pos{story:StoryRef::Body,path:Path(vec![index as u32]),off:0};let end=s.doc.insert_object(&at,object,&s.typing_props()).map_err(|e|e.to_string())?;s.sel=Selection{anchor:at.clone(),focus:end};Ok(at)
}
pub fn detach_from_table(s:&mut Session)->Result<(),String>{
 let(pos,_)=selected(s).ok_or("Sélectionne une illustration")?;if pos.path.0.len()==1{return Ok(());}
 let before=s.edit_snapshot();s.checkpoint("Sortir l’illustration du tableau");let r=detach(s,pos).map(|_|{s.touch();s.relayout();});if r.is_err(){s.restore(before);}r
}
pub fn resize(s:&mut Session,width_cm:f32)->Result<(),String>{
 let(pos,m)=selected(s).ok_or("Sélectionne une illustration")?;if matches!(m.kind,Kind::Blocs(_)){return crate::scratch::resize(s,width_cm);}
 if !width_cm.is_finite()||!(3. ..=16.).contains(&width_cm){return Err("Largeur : 3 à 16 cm".into());}
 let before=s.edit_snapshot();s.checkpoint("Redimensionner l’illustration");let r=(||{let p=s.doc.para_mut(pos.story,&pos.path).map_err(|e|e.to_string())?;
  if let Some(InlineObject::Image{w,h,..}|InlineObject::Graphic{w,h,..})=p.object_at_mut(pos.off){let width=width_cm*72./2.54;*h*=width/(*w).max(1.);*w=width;p.touch();}else{return Err("Illustration introuvable".into());}s.touch();s.relayout();Ok(())})();if r.is_err(){s.restore(before);}r
}
pub fn move_on_page(s:&mut Session,x:f32,y:f32,page:usize)->Result<(),String>{
 if !x.is_finite()||!y.is_finite(){return Err("Position invalide".into());}
 let(pos,_)=selected(s).ok_or("Sélectionne une illustration")?;let layout=s.layout();let pg=layout.pages.get(page).ok_or("Page introuvable")?;let(pw,ph)=(pg.w,pg.h);
 let floor=if page==0&&crate::core::School::read(&s.doc).banner_visible(){s.doc.body.first().and_then(|b|b.as_table()).map(crate::core::banner_height).unwrap_or(0.)+8.}else{0.};
 let before=s.edit_snapshot();s.checkpoint("Déplacer l’illustration");let r=(||{let pos=detach(s,pos)?;let p=s.doc.para_mut(pos.story,&pos.path).map_err(|e|e.to_string())?;
 if let Some(InlineObject::Image{float,w,h,..}|InlineObject::Graphic{float,w,h,..})=p.object_at_mut(pos.off){float.wrap=Wrap::Square;float.h_rel=Anchor::Page;float.v_rel=Anchor::Page;float.h_align=None;float.v_align=None;float.x=x.clamp(0.,(pw-*w).max(0.));float.y=y.clamp(floor,(ph-*h).max(floor));float.dist=8.;float.dist_top=4.;float.dist_bottom=4.;p.touch();}else{return Err("Illustration introuvable".into());}s.touch();s.relayout();Ok(())})();if r.is_err(){s.restore(before);}r
}
pub fn delete(s:&mut Session)->Result<(),String>{let(pos,_)=selected(s).ok_or("Sélectionne une illustration")?;let end=Pos{off:pos.off+'\u{fffc}'.len_utf8(),..pos.clone()};let before=s.edit_snapshot();s.checkpoint("Supprimer l’illustration");match s.doc.delete_range(&pos,&end){Ok(at)=>{s.sel=Selection::caret(at);s.touch();s.relayout();Ok(())},Err(e)=>{s.restore(before);Err(e.to_string())}}}
