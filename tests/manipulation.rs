use gandalfabet::{core,verification,manipulation::{self,Target},college_tools,math_tables,blocks};
use wordcraft_doc::{Block,Table,Path,StoryRef};use wordcraft_engine::{Session,Selection};use std::sync::Arc;
fn session()->Session{verification::init_fonts();let mut s=Session::new(core::new_document(&Default::default()).unwrap());s.sel=Selection::caret(core::writing_position(&s.doc));s}
fn root(s:&Session)->Target{Target::Table(Path(vec![s.doc.body.iter().enumerate().filter(|(i,b)|*i>0&&b.as_table().is_some()).map(|(i,_)|i).last().unwrap()as u32]))}
#[test]
fn every_editable_table_family_moves_resizes_and_undoes_without_losing_content(){
 for family in 0..5{let mut s=session();match family{0=>s.doc.body.push(Arc::new(Block::Table(Table::new(3,3,400.)))),1=>{let t=college_tools::get("conjugaison").unwrap();college_tools::insert_sheet(&mut s,"conjugaison",&college_tools::Sheet::from_tool(t)).unwrap();},2=>math_tables::apply(&mut s,&math_tables::Model::Conversion(Default::default())).unwrap(),3=>math_tables::apply(&mut s,&math_tables::Model::Proportion(Default::default())).unwrap(),_=>blocks::insert(&mut s,"Définition").unwrap()};
 let target=root(&s);let before=s.doc.clone();let text=s.doc.plain_text(StoryRef::Body);manipulation::move_to(&mut s,&target,0,60.,240.).unwrap();
 let Target::Table(path)=&target else{panic!()};let f=s.doc.table(StoryRef::Body,path).unwrap().props.float.unwrap();assert_eq!(f.x,60.);assert_eq!(f.y,240.);assert_eq!(s.doc.plain_text(StoryRef::Body),text);
 let layout=s.layout();assert!(layout.pages[0].items.iter().any(|i|matches!(i,wordcraft_engine::layout::Placed::Cell{table,rect,..}if table==path&&(rect.x-60.).abs()<1.&&(rect.y-240.).abs()<1.)),"family {family}");
 let saved=gandalfabet::odt_project::encode(&s.doc).unwrap();let loaded=gandalfabet::odt_project::open("test.odt",&saved).unwrap();let mut expected=s.doc.clone();expected.ensure_nonempty();assert!(loaded==expected,"Native ODT mismatch for family {family}");
 let mut archive=zip::ZipArchive::new(std::io::Cursor::new(saved)).unwrap();let mut xml=String::new();std::io::Read::read_to_string(&mut archive.by_name("content.xml").unwrap(),&mut xml).unwrap();assert!(xml.contains("<draw:text-box fo:min-height="));let mut reader=quick_xml::Reader::from_str(&xml);loop{match reader.read_event(){Ok(quick_xml::events::Event::Eof)=>break,Err(e)=>panic!("{e}"),_=>{}}}
 manipulation::resize(&mut s,&target,360.).unwrap();assert!((s.doc.table(StoryRef::Body,path).unwrap().grid.iter().sum::<f32>()-360.).abs()<0.1);assert_eq!(s.doc.plain_text(StoryRef::Body),text);s.undo();s.undo();assert_eq!(s.doc,before);
 }
}
#[test]
fn moved_drawings_charts_and_geometry_share_the_same_page_frame(){
 for family in 0..5{let mut s=session();match family{0=>{gandalfabet::timeline::apply(&mut s,&Default::default()).unwrap();},1=>{gandalfabet::scratch::apply(&mut s,&Default::default()).unwrap();},2=>{gandalfabet::geometry::apply(&mut s,&Default::default()).unwrap();},4=>{gandalfabet::charts::apply(&mut s,&gandalfabet::charts::Model{labels:"A;B;C".into(),values:"2;4;6".into(),line:false,options:Default::default()}).unwrap();},_=>{gandalfabet::drawing::draw_on_page(&mut s,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Ellipse,points:vec![[80.,180.],[180.,250.]],style:Default::default()},0).unwrap();}}
 let p=s.sel.anchor.clone();let target=Target::Object(p.clone());let before=s.doc.clone();manipulation::move_to(&mut s,&target,0,70.,280.).unwrap();let obj=s.doc.para_at(&p).unwrap().object_at(p.off).unwrap();let(_,_,f)=obj.frame().unwrap();assert_eq!(f.pinned_page,Some(0));assert_eq!(f.wrap,wordcraft_doc::para::Wrap::InFrontOfText);assert_eq!(f.x,70.);assert_eq!(f.y,280.);s.undo();assert_eq!(s.doc,before);
 }
}
#[test]
fn header_cannot_be_moved_resized_or_deleted(){let mut s=session();let before=s.doc.clone();let h=Target::Table(Path(vec![0]));assert!(manipulation::move_to(&mut s,&h,0,40.,200.).is_err());assert!(manipulation::resize(&mut s,&h,300.).is_err());assert!(manipulation::delete(&mut s,&h).is_err());assert_eq!(s.doc,before);}
#[test]
fn hollow_shapes_are_selectable_from_their_interior(){let e=gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Ellipse,points:vec![[10.,10.],[110.,70.]],style:Default::default()};assert!(e.hit([60.,40.],3.));assert!(!e.hit([200.,200.],3.));}

#[test]
fn geometry_resize_keeps_its_editor_available_and_rejects_unusable_sizes(){
 let mut s=session();gandalfabet::geometry::apply(&mut s,&Default::default()).unwrap();let t=Target::Object(s.sel.anchor.clone());let before=s.doc.clone();assert!(manipulation::resize(&mut s,&t,20.).is_err());assert_eq!(s.doc,before);
 manipulation::resize(&mut s,&t,200.).unwrap();assert!(gandalfabet::geometry::selected(&s).is_some());s.undo();assert_eq!(s.doc,before);
}
