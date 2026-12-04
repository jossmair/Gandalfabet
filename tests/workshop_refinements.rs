use gandalfabet::{core,math_tables::{self,Conversion,Model},scratch::{self,Script,Piece,catalogue},verification,odt_project};
use wordcraft_doc::{Path,Pos,StoryRef,InlineObject};
use wordcraft_engine::{Session,Selection};
fn session()->Session{verification::init_fonts();let mut s=Session::new(core::new_document(&Default::default()).unwrap());s.sel=Selection::caret(core::writing_position(&s.doc));s}
#[test]
fn conversion_plus_repairs_missing_cm_and_then_extends_in_scale_order(){
 let mut c=Conversion::preset("Longueur");c.values[0][0]="4".into();c.remove_unit(5).unwrap();assert_eq!(c.next_unit().as_deref(),Some("cm"));c.add_next_unit().unwrap();assert_eq!(c.units.iter().map(|u|u.label.as_str()).collect::<Vec<_>>(),vec!["km","hm","dam","m","dm","cm","mm"]);assert_eq!(c.values[0][0],"4");assert!(c.next_unit().is_none());assert!(c.add_next_unit().is_err());c.remove_unit(6).unwrap();assert_eq!(c.next_unit().as_deref(),Some("mm"));c.add_next_unit().unwrap();Model::Conversion(c).validate().unwrap();
}
#[test]
fn conversion_is_recognized_from_its_table_handle(){let mut s=session();math_tables::apply(&mut s,&Model::Conversion(Default::default())).unwrap();let(path,_)=math_tables::selected(&s).unwrap();s.sel=Selection::caret(Pos{story:StoryRef::Body,path:path.clone(),off:0});assert_eq!(math_tables::selected(&s).unwrap().0,path);}
#[test]
fn conversion_minus_never_erases_a_written_last_unit(){let mut c=Conversion::preset("Longueur");assert!(c.can_remove_last());c.values[0][6]="9".into();assert!(!c.can_remove_last());let before=c.clone();assert!(c.remove_unit(6).is_err());assert_eq!(c,before);}
#[test]
fn scratch_docks_across_a_small_gap_and_does_not_capture_distant_blocks(){let mut s=Script::default();s.ensure_layout();let y=s.positions[1][1]+catalogue()[1].height-7.;s.place(None,2,[5.,y+22.]).unwrap();assert_eq!(s.positions[2],[0.,y]);let far=s.landing(Some(2),2,[200.,y+22.]).unwrap();assert_eq!(far,[200.,y+22.]);}
#[test]
fn scratch_export_trims_workspace_whitespace_without_changing_positions(){let mut s=Script{pieces:vec![Piece::new(1)],width_cm:8.,positions:vec![[300.,200.]]};let(_,w,h)=s.svg().unwrap();assert_eq!(w,catalogue()[1].width);assert_eq!(h,catalogue()[1].height+7.);let positions=s.positions.clone();let(mut data,_,_)=s.png().unwrap();assert!(!data.is_empty());data.clear();assert_eq!(s.positions,positions);s.positions[0]=[0.,0.];assert_eq!(s.svg().unwrap().1,w);}
#[test]
fn moving_legacy_scratch_out_of_a_table_preserves_cells_and_is_undoable(){
 let mut s=session();s.run("insert.table",&serde_json::json!({"rows":2,"cols":2})).unwrap();let cell=s.sel.focus.clone();s.run("text.insert",&serde_json::json!({"text":"À conserver"})).unwrap();
 // A legacy document can still contain an image anchored inside the cell.
 let mut source=session();scratch::apply(&mut source,&Script::default()).unwrap();let(at,_)=scratch::selected(&source).unwrap();let object=source.doc.para_at(&at).unwrap().object_at(at.off).unwrap().clone();s.doc.media=source.doc.media.clone();let at=s.sel.focus.clone();let end=s.doc.insert_object(&at,object,&s.typing_props()).unwrap();s.sel=Selection{anchor:at,focus:end};s.touch();s.relayout();let before=s.doc.clone();
 scratch::move_on_page(&mut s,200.,350.,0).unwrap();let(pos,_)=scratch::selected(&s).unwrap();assert_eq!(pos.path.0.len(),1);assert!(s.doc.para_at(&cell).unwrap().plain_text().contains("À conserver"));let (InlineObject::Image{float,..}|InlineObject::Graphic{float,..})=s.doc.para_at(&pos).unwrap().object_at(pos.off).unwrap()else{panic!()};assert_eq!(float.x,200.);assert_eq!(float.y,350.);assert_eq!(odt_project::open("scratch.odt",&odt_project::encode(&s.doc).unwrap()).unwrap().body,s.doc.body);s.undo();assert_eq!(s.doc,before);
}
#[test]
fn scratch_inserted_at_a_cell_starts_outside_the_table(){let mut s=session();s.run("insert.table",&serde_json::json!({"rows":2,"cols":2})).unwrap();let root=s.sel.focus.path.0[0];scratch::apply(&mut s,&Script::default()).unwrap();assert_eq!(scratch::selected(&s).unwrap().0.path,Path(vec![root+1]));assert!(s.doc.body[root as usize].as_table().is_some());}
#[test]
fn moved_scratch_odt_preserves_the_page_coordinates_in_standard_odf(){
 use std::io::Read;let mut s=session();scratch::apply(&mut s,&Default::default()).unwrap();scratch::move_on_page(&mut s,200.,260.,0).unwrap();let bytes=odt_project::encode(&s.doc).unwrap();let mut zip=zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();let mut xml=String::new();zip.by_name("content.xml").unwrap().read_to_string(&mut xml).unwrap();
 assert!(xml.contains("svg:x=\"200pt\" svg:y=\"260pt\""));assert!(xml.contains("style:horizontal-rel=\"page\""));assert!(xml.contains("text:anchor-type=\"paragraph\""));
}
