use gandalfabet::{core,verification,manipulation::{self,Target},college_tools,math_tables,exporters,odt_project};
use wordcraft_doc::{Path,StoryRef};use wordcraft_engine::{Session,Selection};
fn main()->Result<(),String>{
 verification::init_fonts();let out=std::path::Path::new("test-output/manipulation-v0290");std::fs::create_dir_all(out).map_err(|e|e.to_string())?;
 for kind in ["fiche","conversion","proportion"]{
 let mut school=core::School::default();school.subject="Mathématiques".into();let mut s=Session::new(core::new_document(&school)?);s.sel=Selection::caret(core::writing_position(&s.doc));
 if kind=="fiche"{let t=college_tools::get("conjugaison").ok_or("Fiche absente")?;college_tools::insert_sheet(&mut s,t.id,&college_tools::Sheet::from_tool(t))?;}else{math_tables::apply(&mut s,&if kind=="conversion"{math_tables::Model::Conversion(Default::default())}else{math_tables::Model::Proportion(Default::default())})?;}
 let index=s.doc.body.iter().enumerate().filter(|(i,b)|*i>0&&b.as_table().is_some()).map(|(i,_)|i).last().ok_or("Tableau absent")?;
 let target=Target::Table(Path(vec![index as u32]));manipulation::move_to(&mut s,&target,0,70.,230.)?;manipulation::resize(&mut s,&target,360.)?;
 std::fs::write(out.join(format!("{kind}.odt")),odt_project::encode(&s.doc)?).map_err(|e|e.to_string())?;
 std::fs::write(out.join(format!("{kind}.pdf")),exporters::bytes("cours.pdf",&s.doc)?).map_err(|e|e.to_string())?;
 let text=s.doc.plain_text(StoryRef::Body);assert!(!text.is_empty());
 }
 Ok(())
}
