//! Native editable text boxes, using the common object handles.
use wordcraft_doc::{InlineObject,Pos,StoryRef,para::ShapeKind,props::Rgb};
use wordcraft_engine::{Session,Selection};
pub fn insert(s:&mut Session)->Result<u32,String>{
 crate::core::ensure_writing_selection(s)?;
 if s.sel.focus.story!=StoryRef::Body{return Err("Clique dans la page pour ajouter un bloc de texte.".into());}
 let before=s.edit_snapshot();
 let result=(||{
  let(_,end)=s.sel.ordered();s.sel=Selection::caret(end);
  let value=s.run("insert.textBox",&serde_json::json!({"width":240.,"height":90.})).map_err(|e|e.to_string())?;
  let id=value["story"].as_u64().ok_or("Bloc de texte absent")? as u32;
  let end=s.doc.text_box_anchor(id).ok_or("Ancre du bloc absente")?;let at=Pos{off:end.off.saturating_sub(3),..end};
  if let Some(InlineObject::Shape{stroke,stroke_width,..})=s.doc.para_mut(at.story,&at.path).map_err(|e|e.to_string())?.object_at_mut(at.off){*stroke=Some(Rgb(150,170,197));*stroke_width=0.8;}
  s.touch();s.relayout();Ok(id)
 })();if result.is_err(){s.restore(before);}result
}
pub fn story(s:&Session,at:&Pos)->Option<u32>{match s.doc.para_at(at)?.object_at(at.off)?{InlineObject::Shape{kind:ShapeKind::TextBox,story:Some(id),..}=>Some(*id),_=>None}}
