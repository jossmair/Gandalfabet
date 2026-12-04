use gandalfabet::{charts,core,math_tables::{Model,Conversion},verification,odt_project};
use wordcraft_doc::graphic::GraphicItem;
#[test]
fn pie_has_values_percentages_and_readable_legend(){let m=charts::Model{labels:"A;B".into(),values:"1;3".into(),line:false,options:charts::Options{kind:3,..Default::default()}};let g=charts::graphic(&m,&[],468.).unwrap();let texts=g.items.iter().filter_map(|i|if let GraphicItem::Text{text,size,..}=i{assert!(*size>=12.);Some(text.as_str())}else{None}).collect::<Vec<_>>();assert!(texts.iter().any(|s|s.contains("25,0 %")));assert!(texts.iter().any(|s|s.contains("75,0 %")));}
#[test]
fn conversion_keeps_all_four_data_rows(){let c=Conversion::preset("Longueur");let t=Model::Conversion(c.clone()).table().unwrap();assert_eq!(c.values.len(),4);assert_eq!(t.rows.len(),c.values.len()+c.header_rows());}
#[test]
fn structured_fraction_uses_course_font_and_survives_odt(){verification::init_fonts();let mut s=wordcraft_engine::Session::new(core::new_document(&Default::default()).unwrap());s.sel=wordcraft_engine::Selection::caret(core::writing_position(&s.doc));core::insert_equation_with_font(&mut s,"(3)/(4)","Arial").unwrap();let mut count=0;s.doc.objects_in_reading_order(&mut |o|{if let wordcraft_doc::InlineObject::Equation{math,..}=o{let j=serde_json::to_string(math).unwrap();assert!(j.contains("Arial"));assert!(j.contains("\"nor\":true"));count+=1;}});assert_eq!(count,1);let bytes=odt_project::encode(&s.doc).unwrap();assert_eq!(odt_project::open("fraction.odt",&bytes).unwrap(),s.doc);}
