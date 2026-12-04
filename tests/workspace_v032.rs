use gandalfabet::{arithmetic::{self,Calculation,Operation},core,digit_grid,odt_project,text_box,manipulation::{self,Target},verification};
use wordcraft_engine::{Session,Selection,layout::Placed};
use wordcraft_doc::{Pos,StoryRef};
fn session()->Session{verification::init_fonts();let mut s=Session::new(core::new_document(&Default::default()).unwrap());s.sel=Selection::caret(core::writing_position(&s.doc));s}
#[test]
fn decimal_comma_has_ink_and_stays_on_the_digit_line(){
 for dys in [false,true]{for op in [Operation::Add,Operation::Divide]{let mut s=session();arithmetic::apply(&mut s,&Calculation{operation:op,a:"3,44".into(),b:"2,5".into(),dys,..Default::default()}).unwrap();let layout=s.layout();let mut found=0;
 for page in &layout.pages{for item in &page.items{if let Placed::Lines{story,path,para,l0,l1,..}=item{let at=Pos{story:*story,path:path.clone(),off:0};if let Some(p)=s.doc.para_at(&at){if let Some(off)=p.text.find(','){let cluster=para.clusters.iter().find(|c|c.start==off).unwrap();assert!(cluster.g1>cluster.g0,"comma has no glyph");let line=para.lines.iter().find(|l|l.start<=off&&l.stop>off).unwrap();assert_eq!(line.start,0,"comma wrapped to another line");assert_eq!(l1-l0,1,"split decimal cell");let index=para.clusters.iter().position(|c|c.start==off).unwrap()-line.c0;let right=line.xs[index]+cluster.adv;assert!(right<=26.1,"comma outside cell: {right}");found+=1;}}}}}
 assert!(found>=2);let bytes=odt_project::encode(&s.doc).unwrap();assert_eq!(odt_project::open("decimaux.odt",&bytes).unwrap(),s.doc);
 }}
}
#[test]
fn old_decimal_tabs_are_repaired_once_and_undo_preserves_the_original(){let mut s=session();arithmetic::apply(&mut s,&Calculation{a:"3,44".into(),..Default::default()}).unwrap();let grid=digit_grid::selected(&s).unwrap();let t=s.doc.table_mut(grid.story,&grid.path).unwrap();for row in &mut t.rows{for(c,cell)in row.cells.iter_mut().enumerate(){if let wordcraft_doc::Block::Para(p)=std::sync::Arc::make_mut(&mut cell.blocks[0]){if p.text.contains(','){p.props.tabs.as_mut().unwrap().last_mut().unwrap().pos=t.grid[c];}}}}let old=s.doc.clone();assert!(digit_grid::repair_commas(&mut s)>0);assert_eq!(digit_grid::repair_commas(&mut s),0);s.undo();assert_eq!(s.doc,old);}
#[test]
fn native_text_box_is_editable_movable_counted_and_roundtrips(){let mut s=session();s.run("text.insert",&serde_json::json!({"text":"Cours conservé"})).unwrap();let before=s.doc.clone();let id=text_box::insert(&mut s).unwrap();assert_eq!(s.sel.focus.story,StoryRef::Part(id));s.run("text.insert",&serde_json::json!({"text":"Ma légende"})).unwrap();assert_eq!(s.doc.plain_text(StoryRef::Part(id)),"Ma légende");assert_eq!(gandalfabet::content_metrics::words(&s.doc),4);let end=s.doc.text_box_anchor(id).unwrap();let at=Pos{off:end.off-3,..end};let content=s.doc.clone();manipulation::move_to(&mut s,&Target::Object(at.clone()),0,90.,230.).unwrap();manipulation::resize(&mut s,&Target::Object(at),200.).unwrap();let odt=odt_project::encode(&s.doc).unwrap();assert_eq!(odt_project::open("texte.odt",&odt).unwrap(),s.doc);s.undo();s.undo();assert_eq!(s.doc,content);s.undo();s.undo();assert_eq!(s.doc,before);}

#[test]
fn public_odt_contains_an_editable_text_frame_and_its_content(){
 use std::io::{Cursor,Read};
 let mut s=session();text_box::insert(&mut s).unwrap();s.run("format.bold",&serde_json::json!({})).unwrap();s.run("text.insert",&serde_json::json!({"text":"Ma légende"})).unwrap();
 let original=s.doc.clone();let bytes=gandalfabet::exporters::bytes("cours.odt",&s.doc).unwrap();
 let mut zip=zip::ZipArchive::new(Cursor::new(bytes)).unwrap();let mut xml=String::new();zip.by_name("content.xml").unwrap().read_to_string(&mut xml).unwrap();
 assert!(xml.contains("<draw:text-box>"));assert!(xml.contains("Ma légende"));assert!(xml.contains("EcrTextBox"));assert_eq!(s.doc,original);
}
