use gandalfabet::{core,verification,odt_project,exporters,charts,diagrams,geometry,timeline};
use wordcraft_engine::{Session,Selection};
fn main()->Result<(),String>{verification::init_fonts();let out=std::path::Path::new("test-output/workspace-v0360");std::fs::create_dir_all(out).map_err(|e|e.to_string())?;
for name in ["circulaire","frise","algorigramme","decision","geometrie"]{let school=core::School{subject:if name=="frise"{"Histoire-géographie"}else if matches!(name,"algorigramme"|"decision"){"Technologie"}else{"Mathématiques"}.into(),..Default::default()};let mut s=Session::new(core::new_document(&school)?);s.sel=Selection::caret(core::writing_position(&s.doc));match name{
"circulaire"=>charts::apply(&mut s,&charts::Model{labels:"A;B;C".into(),values:"1;2;3".into(),line:false,options:charts::Options{kind:3,..Default::default()}})?,
"frise"=>timeline::apply(&mut s,&timeline::Timeline{proportional:true,..Default::default()})?,
"algorigramme"=>diagrams::apply(&mut s,&diagrams::Diagram::flow())?,
"decision"=>{let mut m=diagrams::Diagram::default();m.remove(3)?;m.nodes[0].text="Une question ?".into();m.nodes[0].shape=2;m.edges[0].label="Oui".into();m.edges[1].label="Non".into();diagrams::apply(&mut s,&m)?;},
_=>{let mut g=geometry::Geometry::default();g.lengths=true;geometry::apply(&mut s,&g)?;}}
for ext in ["odt","pdf"]{let bytes=if ext=="odt"{odt_project::encode(&s.doc)?}else{exporters::bytes("cours.pdf",&s.doc)?};std::fs::write(out.join(format!("{name}.{ext}")),bytes).map_err(|e|e.to_string())?;}}
Ok(())}
