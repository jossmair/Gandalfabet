use gandalfabet::{core,verification,arithmetic::{self,Calculation},text_box,odt_project,exporters};
use wordcraft_engine::{Session,Selection};
fn main()->Result<(),String>{verification::init_fonts();let out=std::path::Path::new("test-output/workspace-v0320");std::fs::create_dir_all(out).map_err(|e|e.to_string())?;
 for name in ["decimal","texte"]{let school=core::School{subject:"Mathématiques".into(),..Default::default()};let mut s=Session::new(core::new_document(&school)?);s.sel=Selection::caret(core::writing_position(&s.doc));if name=="decimal"{arithmetic::apply(&mut s,&Calculation{a:"3,44".into(),b:"2,5".into(),dys:true,..Default::default()})?;}else{text_box::insert(&mut s)?;s.run("text.insert",&serde_json::json!({"text":"Ma légende\nUn bloc de texte modifiable."})).map_err(|e|e.to_string())?;}
 for ext in ["odt","pdf"]{let data=if ext=="odt"{odt_project::encode(&s.doc)?}else{exporters::bytes("cours.pdf",&s.doc)?};std::fs::write(out.join(format!("{name}.{ext}")),data).map_err(|e|e.to_string())?;}}
 Ok(())}
