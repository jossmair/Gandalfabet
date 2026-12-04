use gandalfabet::{core,verification,math_tables::{self,Model,Proportion,ColumnLink},scratch,odt_project,exporters};
use wordcraft_engine::{Session,Selection};
fn main()->Result<(),String>{
 verification::init_fonts();let out=std::path::Path::new("test-output/workspace-v0300");std::fs::create_dir_all(out).map_err(|e|e.to_string())?;
 for name in ["proportion","blocs"]{let mut school=core::School::default();school.subject="Mathématiques".into();let mut s=Session::new(core::new_document(&school)?);s.sel=Selection::caret(core::writing_position(&s.doc));
 if name=="proportion"{let mut p=Proportion::default();p.links.push(ColumnLink::Difference{first:0,second:1,to:2});p.link_colors.push([144,44,176]);p.row_color=Some([0,130,90]);p.row_operation="÷ 4".into();p.values[0][0]="24".into();p.values[0][1]="8".into();p.resize_boundary(0,115.);math_tables::apply(&mut s,&Model::Proportion(p))?;}else{let mut script=scratch::Script::default();script.pieces.push(scratch::Piece::new(8));scratch::apply(&mut s,&script)?;}
 std::fs::write(out.join(format!("{name}.odt")),odt_project::encode(&s.doc)?).map_err(|e|e.to_string())?;std::fs::write(out.join(format!("{name}.pdf")),exporters::bytes("cours.pdf",&s.doc)?).map_err(|e|e.to_string())?;
 }
 Ok(())
}
