use super::*;

#[test]
fn compact_format_menu_exposes_font_size_without_touching_the_course(){let(mut a,ctx)=app();let size=[800.,580.];gandalfabet::blocks::insert(&mut a.word.session,"Définition").unwrap();let before=a.word.session.doc.clone();for _ in 0..8{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("compact-format-menu"))).unwrap();assert!(ctx.content_rect().contains_rect(r));click_at(&mut a,&ctx,r.center(),size);for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("font-size-dropdown-rect"))).unwrap();assert!(ctx.content_rect().contains_rect(r));assert!(a.word.session.doc==before);}

#[test]
fn mind_map_double_click_reopens_its_own_editor_without_touching_the_course(){
 let(mut a,ctx)=app();let size=[1280.,900.];gandalfabet::diagrams::apply(&mut a.word.session,&Default::default()).unwrap();for _ in 0..7{frame(&mut a,&ctx,vec![],size);}let p=a.word.session.sel.anchor.clone();let layout=a.word.session.layout();let rect=layout.pages[0].items.iter().find_map(|i|match i{wordcraft_engine::layout::Placed::Graphic{path,off,rect,..}|wordcraft_engine::layout::Placed::Object{path,off,rect,..}if *path==p.path&&*off==p.off=>Some(*rect),_=>None}).unwrap();let point=a.word.canvas.page_rects[0].min+egui::vec2(rect.x+rect.w/2.,rect.y+rect.h/2.)*a.word.canvas.scale;let before=a.word.session.doc.clone();click_at(&mut a,&ctx,point,size);click_at(&mut a,&ctx,point,size);frame(&mut a,&ctx,vec![],size);assert!(matches!(a.dialog,Some(dialogs::Dialog::Diagram(_))));assert!(a.word.session.doc==before);frame(&mut a,&ctx,vec![key(Key::Escape,Modifiers::default())],size);assert!(a.dialog.is_none());
}

#[test]
fn mind_map_mouse_drag_is_a_draft_and_its_actions_fit_small_screens(){
 for size in [[1280.,900.],[800.,580.]]{
  let(mut a,ctx)=app();let before=a.word.session.doc.clone();a.dialog=Some(dialogs::Dialog::Diagram(gandalfabet::diagrams::Diagram::default().into()));for _ in 0..8{frame(&mut a,&ctx,vec![],size);}
  let footer=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("primary-action","Insérer")))).unwrap();assert!(ctx.content_rect().contains_rect(footer));
  let node=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("diagram-node",0usize)))).unwrap();let start=node.center();frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:Modifiers::default()}],size);frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start+egui::vec2(8.,0.))],size);let end=start+egui::vec2(35.,12.);frame(&mut a,&ctx,vec![egui::Event::PointerMoved(end)],size);frame(&mut a,&ctx,vec![egui::Event::PointerButton{pos:end,button:egui::PointerButton::Primary,pressed:false,modifiers:Modifiers::default()}],size);
  let Some(dialogs::Dialog::Diagram(d))=&a.dialog else{panic!("diagram closed during drag")};assert!(d.model.nodes[0].x>300.);assert!(a.word.session.doc==before,"Dragging a draft must not alter the course");frame(&mut a,&ctx,vec![key(Key::Escape,Modifiers::default())],size);assert!(a.dialog.is_none());assert!(a.word.session.doc==before);
 }
}

#[test]
fn revision_masks_reveal_by_mouse_without_changing_the_course(){
 let(mut a,ctx)=app();let size=[1024.,768.];gandalfabet::blocks::insert(&mut a.word.session,"Définition").unwrap();a.command("text.insert",json!({"text":"Un triangle possède trois côtés."}));let before=a.word.session.doc.clone();a.open_study();
 for _ in 0..8{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("study-cloze-tab"))).unwrap();click_at(&mut a,&ctx,r.center(),size);
 for _ in 0..8{frame(&mut a,&ctx,vec![],size);}let id=egui::Id::new(("study-word",1usize));let(r,_)=ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(id)).unwrap();click_at(&mut a,&ctx,r.center(),size);let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("study-practice"))).unwrap();click_at(&mut a,&ctx,r.center(),size);
 for _ in 0..8{frame(&mut a,&ctx,vec![],size);}let(r,hidden)=ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(id)).unwrap();assert!(hidden);click_at(&mut a,&ctx,r.center(),size);frame(&mut a,&ctx,vec![],size);assert!(!ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(id)).unwrap().1);assert!(a.word.session.doc==before,"Study aids must never modify the document or its exports");
}

#[test]
fn school_proof_spelling_replaces_only_the_chosen_word_and_undo_restores_it(){
 let(mut a,ctx)=app();let size=[1280.,900.];a.command("text.insert",json!({"text":"Une fonxion."}));let original=a.word.session.doc.clone();a.open_proof(&ctx);let id=egui::Id::new(("proof-suggestion-word","fonction".to_string()));let deadline=Instant::now()+Duration::from_secs(60);
 while ctx.data(|d|d.get_temp::<egui::Rect>(id)).is_none()&&Instant::now()<deadline{frame(&mut a,&ctx,vec![],size);std::thread::sleep(Duration::from_millis(20));}
 for _ in 0..6{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(id)).expect("Dictionary must produce the real word fonction");click_at(&mut a,&ctx,r.center(),size);assert!(text(&a).contains("Une fonction."),"Correction click left text: {}",text(&a));a.dialog=None;a.word.session.undo();assert!(a.word.session.doc==original,"Correction undo must preserve the complete course");
}
#[test]
fn school_proof_predictions_are_optional_and_mouse_completion_is_undoable(){
 let(mut a,ctx)=app();let size=[1280.,900.];assert!(!a.proof.enabled);a.command("text.insert",json!({"text":"Une fonc"}));let original=a.word.session.doc.clone();a.proof.enabled=true;let id=egui::Id::new(("prediction-word-text","fonction".to_string()));let deadline=Instant::now()+Duration::from_secs(60);
 while ctx.data(|d|d.get_temp::<egui::Rect>(id)).is_none()&&Instant::now()<deadline{frame(&mut a,&ctx,vec![],size);std::thread::sleep(Duration::from_millis(20));}
 assert!(a.word.session.doc==original,"Predictions must not modify the course before clicking");let r=ctx.data(|d|d.get_temp::<egui::Rect>(id)).expect("Completion must offer fonction");click_at(&mut a,&ctx,r.center(),size);assert!(text(&a).contains("Une fonction"));a.word.session.undo();assert!(a.word.session.doc==original,"Completion must be undoable");
}

#[test]
fn proportion_bubbles_edit_in_place_and_palette_has_eight_choices(){
 let(mut a,ctx)=app();let size=[1280.,900.];let original=a.word.session.doc.clone();let mut p=gandalfabet::math_tables::Proportion::default();p.links.push(gandalfabet::math_tables::ColumnLink::Operation{from:0,to:1,label:"× 3".into()});p.row_operation="× 2".into();a.dialog=Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)));
 for _ in 0..6{frame(&mut a,&ctx,vec![],size);}
 for(editor,rect_id,value)in[("top-0",egui::Id::new(("math-bubble-drag-rect",0usize)),"5"),("lower-0",egui::Id::new(("math-bubble-lower-rect",0usize)),"7"),("row",egui::Id::new("math-row-bubble-rect"),"4")]{
  for _ in 0..35{frame(&mut a,&ctx,vec![],size);}
  let r=ctx.data(|d|d.get_temp::<egui::Rect>(rect_id)).unwrap();click_at(&mut a,&ctx,r.center(),size);click_at(&mut a,&ctx,r.center(),size);frame(&mut a,&ctx,vec![],size);
  assert!(ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("bubble-inline-editor",editor)))).is_some(),"{editor}: old {r:?}, new {:?}",ctx.data(|d|d.get_temp::<egui::Rect>(rect_id)));
  frame(&mut a,&ctx,vec![key(Key::A,Modifiers{ctrl:true,command:true,..Default::default()}),egui::Event::Text(value.into())],size);frame(&mut a,&ctx,vec![key(Key::Enter,Modifiers::default())],size);
 }
 let Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)))=&a.dialog else{panic!()};assert!(matches!(&p.links[0],gandalfabet::math_tables::ColumnLink::Operation{label,..}if label=="× 7"));assert_eq!(p.row_operation,"× 4");
 let drop=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("math-colour-dropdown-rect"))).unwrap();click_at(&mut a,&ctx,drop.center(),size);for _ in 0..3{frame(&mut a,&ctx,vec![],size);}
 for i in 0usize..8{assert!(ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("math-colour-option",i)))).is_some());}
 let green=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("math-colour-option",2usize)))).unwrap();click_at(&mut a,&ctx,green.center(),size);frame(&mut a,&ctx,vec![],size);let Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)))=&a.dialog else{panic!()};assert_eq!(p.row_color,Some(super::math_table_tools::PALETTE[2].1));assert_eq!(a.word.session.doc,original);
}

#[test]
fn text_box_ribbon_adds_an_editable_box_and_double_click_reenters_it(){
 let(mut a,ctx)=app();let size=[1280.,900.];for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let button=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("text-box-button-rect"))).unwrap();assert!(ctx.content_rect().contains_rect(button));click_at(&mut a,&ctx,button.center(),size);let story=a.word.session.sel.focus.story;assert_ne!(story,wordcraft_doc::StoryRef::Body);frame(&mut a,&ctx,vec![egui::Event::Text("Ma note".into())],size);assert_eq!(a.word.session.doc.plain_text(story),"Ma note");let wordcraft_doc::StoryRef::Part(id)=story else{panic!()};let end=a.word.session.doc.text_box_anchor(id).unwrap();let at=wordcraft_doc::Pos{off:end.off-3,..end};gandalfabet::manipulation::select(&mut a.word.session,&gandalfabet::manipulation::Target::Object(at.clone()));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let layout=a.word.session.layout();let rect=layout.pages[0].items.iter().find_map(|v|match v{wordcraft_engine::layout::Placed::Object{story:host,path,off,rect,..}if *host==at.story&&*path==at.path&&*off==at.off=>Some(*rect),_=>None}).unwrap();let point=a.word.canvas.page_rects[0].min+egui::vec2(rect.x+rect.w/2.,rect.y+rect.h/2.)*a.word.canvas.scale;click_at(&mut a,&ctx,point,size);click_at(&mut a,&ctx,point,size);frame(&mut a,&ctx,vec![],size);assert_eq!(a.word.session.sel.focus.story,story);assert!(!a.draw.active);
}

#[test]
fn small_library_keeps_a_full_row_visible_with_a_selected_image(){
 let(mut a,ctx)=app();let size=[800.,580.];a.dialog=Some(dialogs::Dialog::Library{category:"SVT".into(),query:String::new(),selected:Some("cellule-animale".into()),topic:String::new(),page:0});
 for _ in 0..7{frame(&mut a,&ctx,vec![],size);}
 let grid=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("library-grid-visible-rect"))).unwrap();
 let insert=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("library-insert-rect"))).unwrap();
 assert!(grid.height()>=180.,"{grid:?}");assert!(ctx.content_rect().contains_rect(grid));assert!(ctx.content_rect().contains_rect(insert));assert!(grid.bottom()<insert.top());
}

#[test]
fn illustrated_geometry_switches_are_mouse_operated_and_leave_the_course_unchanged(){
 let(mut a,ctx)=app();let size=[1280.,850.];let before=a.word.session.doc.clone();
 a.dialog=Some(dialogs::Dialog::Geometry(Default::default()));
 for _ in 0..5{frame(&mut a,&ctx,vec![],size);}
 for (name,field) in [("Garder les petits carreaux à l’impression",0),("Aligner les points sur les petits carreaux",1),("Afficher les mesures sur la figure",2)]{
  let (rect,old)=ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(egui::Id::new(("tool-toggle",name)))).unwrap();
  let output=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(rect.center())],size);assert_eq!(output.platform_output.cursor_icon,egui::CursorIcon::PointingHand);
  click_at(&mut a,&ctx,rect.center(),size);frame(&mut a,&ctx,vec![],size);
  let Some(dialogs::Dialog::Geometry(g))=&a.dialog else{panic!("editor closed")};
  assert_eq!(match field{0=>g.show_grid,1=>g.snap,_=>g.lengths},!old);assert_eq!(a.word.session.doc,before);
 }
}

#[test]
fn illustrated_tool_primary_actions_fit_and_stay_on_the_right(){
 for size in [[800.,580.],[1024.,768.]]{
  for kind in 0..6{
   let(mut a,ctx)=app();let before=a.word.session.doc.clone();
   a.dialog=Some(match kind{0=>dialogs::Dialog::Scratch(Default::default()),1=>dialogs::Dialog::Geometry(Default::default()),2=>dialogs::Dialog::Timeline(Default::default()),3=>dialogs::Dialog::Calculation(Default::default()),4=>dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Conversion(Default::default())),_=>dialogs::Dialog::Chart{options:Default::default(),line:false,labels:"A;B".into(),values:"1;2".into()}});
   for _ in 0..6{frame(&mut a,&ctx,vec![],size);}
   let key=match kind{0=>"scratch-apply-rect",1=>"geometry-apply-rect",4=>"math-table-apply-rect",_=>"ecr-design-apply-rect"};
   let rect=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(key))).unwrap();
   assert!(ctx.content_rect().contains_rect(rect),"{size:?} tool {kind}: {rect:?}");assert!(rect.center().x>size[0]*0.6,"tool {kind}: {rect:?}");
   frame(&mut a,&ctx,vec![key_event_escape()],size);assert!(a.dialog.is_none());assert_eq!(a.word.session.doc,before);
  }
 }
}
fn key_event_escape()->egui::Event{key(Key::Escape,Modifiers::default())}
#[test]
fn drawing_toolbar_stays_on_one_icon_row(){for size in [[800.,580.],[1280.,900.]]{let(mut a,ctx)=app();a.draw.toggle(&a.word.session,a.active_id);for _ in 0..6{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("drawing-toolbar-rect"))).unwrap();assert!(r.height()<=35.,"{r:?}");let top=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("drawing-tool",0u8)))).unwrap().top();for tool in 1u8..6{let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("drawing-tool",tool)))).unwrap();assert!((r.top()-top).abs()<1.);assert!(ctx.content_rect().contains_rect(r));}}}
#[test]
fn hollow_ellipse_moves_when_dragging_its_middle(){let(mut a,ctx)=app();let size=[1280.,900.];let at=gandalfabet::drawing::draw_on_page(&mut a.word.session,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Ellipse,points:vec![[100.,180.],[250.,270.]],style:Default::default()},0).unwrap();a.draw.toggle(&a.word.session,a.active_id);for _ in 0..8{frame(&mut a,&ctx,vec![],size);}let before=a.word.session.doc.clone();let p=a.word.canvas.page_rects[0].min+egui::vec2(175.,225.)*a.word.canvas.scale;let hovered=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(p)],size);assert_eq!(hovered.platform_output.cursor_icon,egui::CursorIcon::Grab);workshop_drag(&mut a,&ctx,p,p+egui::vec2(48.,36.),size);assert_ne!(a.word.session.doc,before);let o=a.word.session.doc.para_at(&at).unwrap().object_at(at.off).unwrap();assert!(o.frame().unwrap().2.x>100.);a.word.session.undo();assert_eq!(a.word.session.doc,before);}
#[test]
fn worksheet_frame_moves_even_while_drawing_selection_mode_is_open(){let(mut a,ctx)=app();let size=[1280.,900.];let tool=gandalfabet::college_tools::get("comprendre").unwrap_or(gandalfabet::college_tools::get("demarche").unwrap());gandalfabet::college_tools::insert_sheet(&mut a.word.session,tool.id,&gandalfabet::college_tools::Sheet::from_tool(tool)).unwrap();let index=a.word.session.doc.body.iter().position(|b|b.as_table().is_some_and(|t|t.props.description.as_deref()==Some("Écrinator.Fiche.v1"))).unwrap()as u32;a.draw.toggle(&a.word.session,a.active_id);for _ in 0..6{frame(&mut a,&ctx,vec![],size);}let select=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("drawing-tool",0u8)))).unwrap();click_at(&mut a,&ctx,select.center(),size);for _ in 0..6{frame(&mut a,&ctx,vec![],size);}let target=gandalfabet::manipulation::Target::Table(wordcraft_doc::Path(vec![index]));let edge=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("object-handle-rect",format!("{target:?}"),false,0usize)))).unwrap();let before=a.word.session.doc.clone();let start=edge.center();workshop_drag(&mut a,&ctx,start,start+egui::vec2(25.,45.),size);assert!(a.word.session.doc.table(wordcraft_doc::StoryRef::Body,&wordcraft_doc::Path(vec![index])).unwrap().props.float.is_some());a.word.session.undo();assert_eq!(a.word.session.doc,before);}
#[test]
fn geometry_preview_and_point_handles_use_the_same_scale(){
 for size in [[800.,580.],[1280.,720.]]{
  let(mut a,ctx)=app();a.dialog=Some(dialogs::Dialog::Geometry(Default::default()));
  for _ in 0..10{frame(&mut a,&ctx,vec![],size);}
  let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("geometry-canvas-rect"))).unwrap();
  assert!((r.width()/r.height()-520./320.).abs()<0.001,"{r:?}");
  assert!(ctx.content_rect().contains_rect(r));
 }
}
#[test]
fn sheets_tab_is_expanded_and_all_three_sections_fit_the_panel(){
 for size in [[800.,580.],[1024.,768.]]{
  let(mut a,ctx)=app();a.tools=true;
  for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
  let tabs:Vec<_>=(0usize..3).map(|i|ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("subject-section",i)))).unwrap()).collect();
  for r in &tabs{assert!(ctx.content_rect().contains_rect(*r),"{r:?}");}
  assert!(tabs[0].right()<=tabs[1].left() && tabs[1].right()<=tabs[2].left());
  click_at(&mut a,&ctx,tabs[1].center(),size);
  frame(&mut a,&ctx,vec![],size);
  assert_eq!(ctx.data(|d|d.get_temp::<bool>(egui::Id::new("help-sheets-expanded"))),Some(true));
 }
}
#[test]
fn worksheet_steps_are_open_and_mouse_arrows_keep_prompts_with_their_titles(){
 let(mut a,ctx)=app();let size=[1280.,900.];let before=a.word.session.doc.clone();
 a.dialog=Some(dialogs::Dialog::Worksheet("demarche".into()));
 for _ in 0..20{frame(&mut a,&ctx,vec![],size);}
 let original=gandalfabet::college_tools::Sheet::from_tool(gandalfabet::college_tools::get("demarche").unwrap());
 for i in 0..original.fields.len(){assert!(ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("worksheet-prompt",i)))).is_some());}
 let up=ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(egui::Id::new(("worksheet-move",0usize,false)))).unwrap();
 assert!(!up.1);
 let down=ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(egui::Id::new(("worksheet-move",0usize,true)))).unwrap();assert!(down.1);
 let hovered=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(down.0.center())],size);
 assert_eq!(hovered.platform_output.cursor_icon,egui::CursorIcon::PointingHand);
 click_at(&mut a,&ctx,down.0.center(),size);frame(&mut a,&ctx,vec![],size);
 let edited=ctx.data(|d|d.get_temp::<gandalfabet::college_tools::Sheet>(egui::Id::new(("worksheet-draft","demarche")))).unwrap();
 assert_eq!(edited.fields[0],original.fields[1],"{:?}",edited.fields);assert_eq!(edited.fields[1],original.fields[0]);assert_eq!(a.word.session.doc,before);
}
#[test]
fn conversion_edge_buttons_remove_and_restore_each_side_without_touching_the_course(){
 let(mut a,ctx)=app();let size=[1280.,900.];let before=a.word.session.doc.clone();a.dialog=Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Conversion(Default::default())));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
 for(left,plus)in[(true,false),(true,true),(false,false),(false,true)]{let rect=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("conversion-edge",left,plus)))).unwrap();click_at(&mut a,&ctx,rect.center(),size);for _ in 0..2{frame(&mut a,&ctx,vec![],size);}}
 let Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Conversion(c)))=&a.dialog else{panic!()};assert_eq!(c.units.first().unwrap().label,"km");assert_eq!(c.units.last().unwrap().label,"mm");assert_eq!(c.units.len(),7);assert_eq!(a.word.session.doc,before);
}
#[test]
fn table_sizes_are_selected_from_number_menus_without_changing_the_course(){
 let(mut a,ctx)=app();let size=[1000.,800.];let before=a.word.session.doc.clone();a.dialog=Some(dialogs::Dialog::Table{rows:2,cols:2});for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
 for(label,n)in[("Lignes",6u32),("Colonnes",4u32)]{let rect=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("table-size-picker",label)))).unwrap();click_at(&mut a,&ctx,rect.center(),size);frame(&mut a,&ctx,vec![],size);let option=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("table-size-option",label,n)))).unwrap();click_at(&mut a,&ctx,option.center(),size);frame(&mut a,&ctx,vec![],size);}
 assert!(matches!(a.dialog,Some(dialogs::Dialog::Table{rows:6,cols:4})));assert_eq!(a.word.session.doc,before);
}
#[test]
fn block_corner_has_a_resize_cursor_and_mouse_resize_is_one_undo(){
 let(mut a,ctx)=app();let size=[1280.,900.];gandalfabet::scratch::apply(&mut a.word.session,&gandalfabet::scratch::Script{width_cm:8.,..Default::default()}).unwrap();for _ in 0..5{frame(&mut a,&ctx,vec![],size);}
 let corner=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-resize-corner",3usize)))).unwrap().center();
 let hovered=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(corner)],size);assert_eq!(hovered.platform_output.cursor_icon,egui::CursorIcon::ResizeNwSe);
 let before=a.word.session.doc.clone();workshop_drag(&mut a,&ctx,corner,corner+egui::vec2(42.,20.),size);assert!(gandalfabet::scratch::selected(&a.word.session).unwrap().1.width_cm>8.);a.word.session.undo();assert_eq!(a.word.session.doc,before);
 for _ in 0..3{frame(&mut a,&ctx,vec![],size);}let corner=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-resize-corner",3usize)))).unwrap().center();workshop_drag(&mut a,&ctx,corner,corner+egui::vec2(0.,28.),size);assert!(gandalfabet::scratch::selected(&a.word.session).unwrap().1.width_cm>8.);a.word.session.undo();assert_eq!(a.word.session.doc,before);
}
#[test]
fn window_controls_show_hover_and_pressed_feedback() {
    let (mut a, ctx) = app();
    let size = [1280., 720.];
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    for icon in ["minimize", "maximize", "close"] {
        let id = egui::Id::new(("window-button-state", icon));
        let (_, _, rect) = ctx
            .data(|d| d.get_temp::<(bool, bool, egui::Rect)>(id))
            .unwrap();
        let at = rect.center();
        frame(&mut a, &ctx, vec![egui::Event::PointerMoved(at)], size);
        let (hover, pressed, _) = ctx
            .data(|d| d.get_temp::<(bool, bool, egui::Rect)>(id))
            .unwrap();
        assert!(hover, "{icon} must highlight on hover");
        assert!(!pressed);
        frame(
            &mut a,
            &ctx,
            vec![egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            }],
            size,
        );
        assert!(
            ctx.data(|d| d.get_temp::<(bool, bool, egui::Rect)>(id))
                .unwrap()
                .1,
            "{icon} must highlight while pressed"
        );
        // Release away from the control: do not minimize or close the test window.
        frame(
            &mut a,
            &ctx,
            vec![
                egui::Event::PointerMoved(egui::pos2(500., 500.)),
                egui::Event::PointerButton {
                    pos: egui::pos2(500., 500.),
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::default(),
                },
            ],
            size,
        );
    }
}
pub(super) fn frame(
    app: &mut App,
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    size: [f32; 2],
) -> egui::FullOutput {
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(size[0], size[1]),
            )),
            events,
            ..Default::default()
        },
        |ui| app.show(ui),
    );
    output.textures_delta.clear();
    output
}
pub(super) fn click_at(a: &mut App, ctx: &egui::Context, at: egui::Pos2, size: [f32; 2]) {
    frame(
        a,
        ctx,
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(
        a,
        ctx,
        vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
}

#[test]
fn plus_follows_the_last_tab_and_creates_a_separate_document() {
    let (mut a, ctx) = app();
    let size = [1280., 720.];
    a.command("text.insert", json!({"text":"Mon cours à garder"}));
    let original = a.active_id;
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let first = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("new-tab-rect")))
        .unwrap();
    let last = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("last-tab-rect")))
        .unwrap();
    assert!(
        (first.center().y - last.center().y).abs() < 1.5,
        "Plus baseline differs from tabs"
    );
    assert!(first.left() - last.right() >= 4. && first.left() - last.right() < 20.);
    assert_eq!(first.size(), egui::vec2(32., 32.));
    assert!(
        first.left() < 280.,
        "Plus is separated from the last tab: {first:?}"
    );
    click_at(&mut a, &ctx, first.center(), size);
    assert_eq!(a.tab_order.len(), 2);
    assert_ne!(a.active_id, original);
    a.dialog = None;
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let second = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("new-tab-rect")))
        .unwrap();
    assert!(second.left() > first.right() && second.left() < 490.);
    a.activate_tab(original);
    assert!(
        a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Mon cours à garder")
    );
}

#[test]
fn tool_actions_stay_visible_and_equations_insert_with_undo() {
    let (mut a, ctx) = app();
    for size in [[560., 560.], [800., 580.]] {
        for tool in 0..5 {
            a.dialog = Some(match tool {
                0..=2 => dialogs::Dialog::Formula {
                    kind: tool,
                    a: "3".into(),
                    b: "4".into(),
                },
                3 => dialogs::Dialog::Table { rows: 3, cols: 4 },
                _ => dialogs::Dialog::Page {
                    margin: 18.,
                    line: 1.25,
                    spacing: 0.,
                },
            });
            let before = a.word.session.doc.clone();
            for _ in 0..4 {
                frame(&mut a, &ctx, vec![], size);
            }
            assert_eq!(
                a.word.session.doc, before,
                "Preview must not edit the course"
            );
            let rect = ctx
                .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ecr-design-apply-rect")))
                .unwrap();
            assert!(ctx.content_rect().contains_rect(rect));
            frame(
                &mut a,
                &ctx,
                vec![key(Key::Escape, Modifiers::default())],
                size,
            );
            assert!(a.dialog.is_none());
        }
    }
    let before = a.word.session.doc.clone();
    a.dialog = Some(dialogs::Dialog::Formula {
        kind: 0,
        a: "3".into(),
        b: "4".into(),
    });
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], [800., 580.]);
    }
    let rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ecr-design-apply-rect")))
        .unwrap();
    click_at(&mut a, &ctx, rect.center(), [800., 580.]);
    assert!(a.dialog.is_none());
    assert_ne!(a.word.session.doc, before);
    a.word.session.undo();
    assert_eq!(a.word.session.doc, before);
}
fn key(key: Key, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}
pub(super) fn app() -> (App, egui::Context) {
    let ctx = egui::Context::default();
    ctx.data_mut(|d|d.insert_temp(egui::Id::new("test-file-picker"),true));
    let mut a = App::new(&ctx, None, None);
    a.dialog = None;
    a.recoveries.clear();
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], [1448., 1086.]);
    }
    (a, ctx)
}
#[test]
fn design_dialog_actions_remain_visible_in_small_windows() {
    let (mut a, ctx) = app();
    for size in [[800., 580.], [1280., 720.], [560., 560.]] {
        for header in [true, false] {
            if header {
                a.dialog = Some(dialogs::Dialog::Header(a.school.clone()));
            } else {
                a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
                gandalfabet::blocks::insert(&mut a.word.session, "Définition").unwrap();
                a.dialog = Some(dialogs::Dialog::Box(
                    gandalfabet::blocks::appearance(&a.word.session).unwrap(),
                ));
            }
            for _ in 0..4 {
                frame(&mut a, &ctx, vec![], size);
            }
            let button = ctx
                .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ecr-design-apply-rect")))
                .unwrap();
            assert!(
                ctx.content_rect().contains_rect(button),
                "Apply outside {size:?}: {button:?}"
            );
            frame(
                &mut a,
                &ctx,
                vec![key(Key::Escape, Modifiers::default())],
                size,
            );
            assert!(a.dialog.is_none());
        }
    }
}
#[test]
fn typing_keyboard_formatting_undo_redo() {
    let (mut a, ctx) = app();
    a.word.canvas.want_focus = true;
    frame(&mut a, &ctx, vec![], [1448., 1086.]);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::Text("Écrire avec précision".into())],
        [1448., 1086.],
    );
    assert!(
        a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Écrire avec précision")
    );
    let ctrl = Modifiers {
        ctrl: true,
        command: true,
        ..Default::default()
    };
    frame(&mut a, &ctx, vec![key(Key::Z, ctrl)], [1448., 1086.]);
    assert!(
        !a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Écrire avec précision")
    );
    frame(&mut a, &ctx, vec![key(Key::Y, ctrl)], [1448., 1086.]);
    assert!(
        a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Écrire avec précision")
    );
}
#[test]
fn small_screen_keeps_close_control_and_editor() {
    let (mut a, ctx) = app();
    for size in [[800., 580.], [1280., 720.], [1448., 1086.]] {
        for _ in 0..3 {
            frame(&mut a, &ctx, vec![], size);
        }
        assert!(!a.word.canvas.page_rects.is_empty());
        assert!(a.word.canvas.canvas_rect.is_some());
        let close = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ecr-close-rect")))
            .unwrap();
        assert!(
            close.right() <= size[0] + 1.,
            "close button outside {size:?}: {close:?}"
        );
    }
}
#[test]
fn compact_controls_leave_most_of_the_window_for_writing() {
    let (mut a, ctx) = app();
    a.tools = false;
    a.pages.visible = false;
    for size in [[800., 580.], [1280., 720.], [1448., 1086.]] {
        for _ in 0..4 {
            frame(&mut a, &ctx, vec![], size);
        }
        let rect = a.word.canvas.canvas_rect.unwrap();
        assert!(rect.top() <= 140., "toolbar too tall at {size:?}: {rect:?}");
        assert!(
            rect.height() >= size[1] - 184.,
            "writing surface too short: {rect:?}"
        );
        assert!(
            rect.width() >= size[0] * 0.90,
            "writing surface too narrow: {rect:?}"
        );
    }
}

#[test]
fn stale_open_cannot_replace_new_writing() {
    let (mut a, ctx) = app();
    let rev = a.word.session.rev();
    a.command("text.insert", json!({"text":"À conserver"}));
    a.tx.send(Event::Opened {
        path: "autre.ecr".into(),
        result: Ok(wordcraft_doc::Document::new()),
        rev,
    })
    .unwrap();
    a.poll(&ctx);
    assert!(
        a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("À conserver")
    );
}
#[test]
fn dropping_another_document_keeps_its_own_save_destination() {
    let (mut a, ctx) = app();
    let dir = tempfile::tempdir().unwrap();
    let original_path = dir.path().join("original.ecr");
    let incoming_path = dir.path().join("autre.ecr");
    storage::save(&original_path, &a.word.session.doc).unwrap();
    let original_bytes = std::fs::read(&original_path).unwrap();
    let incoming = core::new_document(&School {
        title: "Autre cours".into(),
        ..Default::default()
    })
    .unwrap();
    storage::save(&incoming_path, &incoming).unwrap();
    a.path = Some(original_path.clone());
    a.stamp = storage::stamp(&original_path);
    a.command("text.insert", json!({"text":"Modifications à garder"}));
    let old_id = a.active_id;
    a.dropped_file(incoming_path.clone(), &ctx);
    assert!(a.pending.is_none());
    assert_eq!(a.tab_order.len(), 2);
    let deadline = Instant::now() + Duration::from_secs(5);
    while a.busy && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
        a.poll(&ctx);
    }
    assert!(!a.busy);
    assert_eq!(a.path.as_ref(), Some(&incoming_path));
    assert_eq!(a.word.session.doc, incoming);
    a.activate_tab(old_id);
    assert_eq!(a.path.as_ref(), Some(&original_path));
    assert!(a.word.session.dirty);
    assert!(
        a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Modifications à garder")
    );
    assert_eq!(std::fs::read(&original_path).unwrap(), original_bytes);
}
#[test]
fn save_receipt_does_not_mark_newer_edits_saved() {
    let (mut a, ctx) = app();
    let rev = a.word.session.rev();
    a.command("text.insert", json!({"text":"Encore modifié"}));
    a.tx.send(Event::Saved {
        path: "cours.ecr".into(),
        result: Ok(()),
        rev,
        export: false,
    })
    .unwrap();
    a.poll(&ctx);
    assert!(a.word.session.dirty);
}
#[test]
fn every_subject_and_ribbon_draws() {
    let (mut a, ctx) = app();
    a.tools = true;
    for subject in core::SUBJECTS {
        let s = School {
            subject: (*subject).into(),
            ..Default::default()
        };
        core::update_header(&mut a.word.session, &s).unwrap();
        for tab in 0..3 {
            a.ribbon_tab = tab;
            frame(&mut a, &ctx, vec![], [1448., 1086.]);
        }
    }
}

fn blank_school() -> School {
    School {
        subject: core::BLANK.into(),
        show_banner: false,
        ..Default::default()
    }
}
fn text(a: &App) -> String {
    a.word.session.doc.plain_text(wordcraft_doc::StoryRef::Body)
}
fn finish_workers(a: &mut App, ctx: &egui::Context) {
    // This is a completion bound, not a performance benchmark. CPU-heavy
    // export tests and an optimized build can run concurrently on the host.
    let deadline = Instant::now() + Duration::from_secs(30);
    while (a.busy || a.inactive.iter().any(|s| s.busy)) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
        a.maintain_tabs(ctx);
    }
    assert!(!a.busy && a.inactive.iter().all(|s| !s.busy));
}
#[test]
fn manual_types_choose_the_folder_without_moving_or_autosaving(){
 let(mut a,ctx)=app();let dir=tempfile::tempdir().unwrap();let space=gandalfabet::organizer_space::create(dir.path(),"Classeur",false).unwrap();a.prefs.space=Some(space.root.clone());a.prefs.organize=true;
 a.command("text.insert",json!({"text":"Version manuellement enregistrée"}));
 let original=space.root.join("Français/Cours/original.odt");a.path=Some(original.clone());a.save(false,&ctx);finish_workers(&mut a,&ctx);let bytes=std::fs::read(&original).unwrap();
 for(tag,folder)in[("ecr.lesson","Cours"),("ecr.exercises","Exercices"),("ecr.assessment","Évaluations")]{
  a.command("developer.toggleCheckBox",json!({"control":tag}));a.command("text.insert",json!({"text":" Ajout non enregistré"}));a.sync_routing();a.last_backup=Instant::now()-Duration::from_secs(11);a.autosave(&ctx);finish_workers(&mut a,&ctx);
  assert_eq!(a.path.as_ref(),Some(&original));assert_eq!(std::fs::read(&original).unwrap(),bytes);assert!(a.word.session.dirty);
  a.begin_binder_recording(&ctx);assert_eq!(ctx.data(|d|d.get_temp::<Option<PathBuf>>(egui::Id::new("test-save-directory"))).flatten(),Some(space.root.join("Français").join(folder)));
  assert_eq!(std::fs::read(&original).unwrap(),bytes,"Opening the picker cannot write or move the document");
 }
}

#[test]
fn select_all_replaces_only_the_course_body() {
    let (mut a, ctx) = app();
    let banner = a.word.session.doc.body[0].clone();
    a.command("text.insert", json!({"text":"Ancien texte"}));
    let ctrl = Modifiers {
        ctrl: true,
        command: true,
        ..Default::default()
    };
    frame(&mut a, &ctx, vec![key(Key::A, ctrl)], [1280., 720.]);
    a.command("text.insert", json!({"text":"Nouveau texte"}));
    assert_eq!(a.word.session.doc.body[0], banner);
    assert!(text(&a).contains("Nouveau texte"));
    assert!(!text(&a).contains("Ancien texte"));
}
#[test]
fn tabs_keep_text_history_selection_zoom_and_recovery_independent() {
    let (mut a, ctx) = app();
    a.command("text.insert", json!({"text":"Premier cours"}));
    a.word.session.view.zoom = 1.4;
    let first = a.active_id;
    let caret = a.word.session.sel.clone();
    let recovery = a.recovery.clone();
    a.new_tab(blank_school()).unwrap();
    let second = a.active_id;
    assert_ne!(recovery, a.recovery);
    a.command("text.insert", json!({"text":"Deuxième cours"}));
    a.word.session.view.zoom = 0.8;
    a.activate_tab(first);
    assert!(text(&a).contains("Premier cours"));
    assert!(!text(&a).contains("Deuxième cours"));
    assert_eq!(a.word.session.sel.focus, caret.focus);
    assert_eq!(a.word.session.view.zoom, 1.4);
    a.command("edit.undo", json!({}));
    assert!(!text(&a).contains("Premier cours"));
    a.activate_tab(second);
    assert_eq!(text(&a), "Deuxième cours");
    assert_eq!(a.word.session.view.zoom, 0.8);
    a.next_tab(false);
    assert_eq!(a.active_id, first);
    a.next_tab(true);
    assert_eq!(a.active_id, second);
    a.maintain_tabs(&ctx);
}
#[test]
fn asynchronous_save_stays_with_its_source_tab() {
    let (mut a, ctx) = app();
    let dir = tempfile::tempdir().unwrap();
    a.command("text.insert", json!({"text":"Texte enregistré dans A"}));
    let first = a.active_id;
    let destination = dir.path().join("cours A.ecr");
    a.command(
        "developer.toggleCheckBox",
        json!({"control":"ecr.assessment","value":true}),
    );
    assert!(!a.school.assessment); // metadata cache has not seen a UI frame yet
    a.path = Some(destination.clone());
    a.save(false, &ctx);
    assert!(a.school.assessment);
    a.new_tab(blank_school()).unwrap();
    let second = a.active_id;
    a.command("text.insert", json!({"text":"Travail en cours dans B"}));
    a.write(destination.clone(), false, &ctx);
    assert!(
        !a.busy,
        "the other tab must own its first save path before the receipt arrives"
    );
    assert!(a.status.contains("autre onglet"));
    finish_workers(&mut a, &ctx);
    assert_eq!(a.active_id, second);
    assert!(a.path.is_none());
    assert!(a.word.session.dirty);
    assert_eq!(text(&a), "Travail en cours dans B");
    assert!(
        storage::read(&destination)
            .unwrap()
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Texte enregistré dans A")
    );
    a.activate_tab(first);
    assert_eq!(a.path.as_ref(), Some(&destination));
    assert!(a.file_job.is_none());
    assert!(!a.word.session.dirty);
    assert!(a.already_open(&destination));
    assert_eq!(a.tab_order.len(), 2);
    a.activate_tab(second);
    a.write(destination.clone(), false, &ctx);
    assert!(!a.busy);
    assert!(a.status.contains("autre onglet"));
}
#[test]
fn inactive_document_gets_its_own_crash_recovery() {
    let (mut a, ctx) = app();
    a.command("text.insert", json!({"text":"Cours resté en arrière-plan"}));
    let first = a.active_id;
    let recovery = a.recovery.clone();
    a.last_backup = Instant::now() - Duration::from_secs(11);
    a.new_tab(blank_school()).unwrap();
    a.maintain_tabs(&ctx);
    finish_workers(&mut a, &ctx);
    assert!(
        storage::read(&recovery)
            .unwrap()
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("arrière-plan")
    );
    a.activate_tab(first);
    assert!(a.word.session.dirty);
    let _ = std::fs::remove_file(recovery);
}
#[test]
fn close_prompts_keep_each_modified_tab_and_escape_cancels_quit() {
    let (mut a, ctx) = app();
    a.command("text.insert", json!({"text":"Cours A"}));
    let first = a.active_id;
    a.new_tab(blank_school()).unwrap();
    a.command("text.insert", json!({"text":"Cours B"}));
    a.request(Action::CloseTab, &ctx);
    assert!(matches!(a.pending, Some(Action::CloseTab)));
    assert_eq!(a.tab_order.len(), 2);
    frame(&mut a, &ctx, vec![], [1280., 720.]);
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        [1280., 720.],
    );
    assert!(a.pending.is_none());
    assert_eq!(a.tab_order.len(), 2);
    a.request(Action::Close, &ctx);
    assert!(a.closing_all);
    // Explicitly discard B. A must still be protected by its own prompt.
    let action = a.pending.take().unwrap();
    a.word.session.dirty = false;
    a.perform(action, &ctx);
    assert_eq!(a.active_id, first);
    assert!(matches!(a.pending, Some(Action::Close)));
    assert!(!a.closing);
    assert!(text(&a).contains("Cours A"));
    frame(&mut a, &ctx, vec![], [1280., 720.]);
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        [1280., 720.],
    );
    assert!(!a.closing_all);
    assert!(a.pending.is_none());
    assert!(!a.closing);
    // Closing the last clean tab leaves an immediately usable document.
    a.word.session.dirty = false;
    a.request(Action::CloseTab, &ctx);
    assert_eq!(a.tab_order.len(), 1);
    assert_ne!(a.active_id, first);
    assert!(!a.word.session.dirty);
    assert!(a.path.is_none());
}

#[test]
fn document_shortcuts_switch_tabs_and_keep_independent_scroll() {
    let (mut a, ctx) = app();
    a.tools = false;
    a.pages.visible = false;
    a.command(
        "text.insert",
        json!({"text":"Un long cours à faire défiler.\n".repeat(130)}),
    );
    a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
    a.word.canvas.scroll_to_caret = true;
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], [1280., 720.]);
    }
    let first = a.active_id;
    let origin = a.word.canvas.page_rects[0].min.y;
    let center = a.word.canvas.canvas_rect.unwrap().center();
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(center),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                phase: egui::TouchPhase::Move,
                delta: egui::vec2(0., -600.),
                modifiers: Modifiers::default(),
            },
        ],
        [1280., 720.],
    );
    for _ in 0..6 {
        frame(&mut a, &ctx, vec![], [1280., 720.]);
    }
    let scrolled = a.word.canvas.page_rects[0].min.y;
    assert!(
        scrolled < origin - 100.,
        "scroll was not exercised: {origin}->{scrolled}"
    );
    a.new_tab(blank_school()).unwrap();
    let second = a.active_id;
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], [1280., 720.]);
    }
    let ctrl = Modifiers {
        ctrl: true,
        command: true,
        ..Default::default()
    };
    frame(&mut a, &ctx, vec![key(Key::Tab, ctrl)], [1280., 720.]);
    assert_eq!(a.active_id, first);
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], [1280., 720.]);
    }
    assert!(
        (a.word.canvas.page_rects[0].min.y - scrolled).abs() < 2.,
        "scroll changed on return to the first tab"
    );
    frame(
        &mut a,
        &ctx,
        vec![key(
            Key::Tab,
            Modifiers {
                shift: true,
                ..ctrl
            },
        )],
        [1280., 720.],
    );
    assert_eq!(a.active_id, second);
    frame(&mut a, &ctx, vec![key(Key::W, ctrl)], [1280., 720.]);
    assert_eq!(a.active_id, first);
    assert_eq!(a.tab_order.len(), 1);
}

#[test]
fn chapter_dropdown_opens_on_the_page_and_checkbox_label_is_clickable() {
    let (mut a, ctx) = app();
    a.tools = false;
    a.pages.visible = false;
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], [1280., 720.]);
    }
    let screen_range = |a: &mut App, tag: &str| {
        let range = a
            .word
            .session
            .doc
            .control_ranges(wordcraft_doc::StoryRef::Body)
            .into_iter()
            .find(|r| r.control.tag == tag)
            .unwrap();
        let layout = a.word.session.layout();
        let (page, rect) = layout.selection_rects(
            &a.word.session.doc,
            &range.content_start(),
            &range.end,
            a.word.session.page_hint,
        )[0];
        let paper = a.word.canvas.page_rects[page];
        let scale = paper.width() / 595.276;
        (paper, rect, scale)
    };
    let click = |a: &mut App, at: egui::Pos2| {
        frame(
            a,
            &ctx,
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::default(),
                },
            ],
            [1280., 720.],
        );
        frame(
            a,
            &ctx,
            vec![egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::default(),
            }],
            [1280., 720.],
        );
    };
    let (paper, rect, scale) = screen_range(&mut a, "ecr.chapter");
    let arrow = egui::pos2(
        paper.min.x + (rect.right() + 9.) * scale,
        paper.min.y + (rect.y + rect.h * 0.5) * scale,
    );
    click(&mut a, arrow);
    // The real list is a foreground egui area. Choosing a value updates its native control.
    assert!(
        ctx.memory(|m| m.area_rect(egui::Id::new("content_control_popup")))
            .is_some(),
        "the chapter list did not open"
    );
    a.command(
        "developer.chooseItem",
        json!({"control":"ecr.chapter","value":"9"}),
    );
    assert_eq!(School::read(&a.word.session.doc).chapter, 9);
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        [1280., 720.],
    );
    let (paper, rect, scale) = screen_range(&mut a, "ecr.assessment");
    let label = egui::pos2(
        paper.min.x + (rect.x + 38.) * scale,
        paper.min.y + (rect.y + rect.h * 0.5) * scale,
    );
    assert!(!School::read(&a.word.session.doc).assessment);
    let hovered=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(label)],[1280.,720.]);
    assert_eq!(hovered.platform_output.cursor_icon,egui::CursorIcon::PointingHand);
    click(&mut a, label);
    assert!(
        School::read(&a.word.session.doc).assessment,
        "clicking the choice label must toggle the native checkbox"
    );
}

#[test]
fn opening_claims_its_path_before_delivery_and_prevents_a_second_writer() {
    let (mut a, ctx) = app();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("À ouvrir.ecr");
    let incoming = core::new_document(&School {
        title: "À conserver".into(),
        ..Default::default()
    })
    .unwrap();
    storage::save(&path, &incoming).unwrap();
    a.request(Action::Open(path.clone()), &ctx);
    let opening = a.active_id;
    assert_eq!(a.file_job.as_ref(), Some(&path));
    assert!(a.path.is_none());
    a.new_tab(blank_school()).unwrap();
    let other = a.active_id;
    assert!(a.already_open(&path));
    assert_eq!(a.active_id, opening);
    assert_eq!(a.tab_order.len(), 3);
    a.activate_tab(other);
    a.command("text.insert", json!({"text":"Autre document"}));
    a.write(path.clone(), false, &ctx);
    assert!(!a.busy);
    assert!(a.status.contains("autre onglet"));
    finish_workers(&mut a, &ctx);
    assert_eq!(storage::read(&path).unwrap(), incoming);
    a.activate_tab(opening);
    assert!(a.file_job.is_none());
    assert_eq!(a.path.as_ref(), Some(&path));
}
#[test]
fn selected_card_has_a_visible_delete_button_with_one_step_undo() {
    let (mut a, ctx) = app();
    let size = [1280., 720.];
    gandalfabet::blocks::insert(&mut a.word.session, "Propriété").unwrap();
    a.command(
        "text.insert",
        json!({"text":"Une propriété à conserver après annulation."}),
    );
    let before = a.word.session.doc.clone();
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("selected-box-trash-rect")))
        .expect("Visible trash beside the selected card");
    assert!(rect.top() > 120. && rect.bottom() < 690.);
    click_at(&mut a, &ctx, rect.center(), size);
    assert!(
        !a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Une propriété à conserver")
    );
    a.command("edit.undo", json!({}));
    assert_eq!(a.word.session.doc, before);
}
#[test]
fn odt_open_and_save_keep_the_same_path_and_native_timeline() {
    let (mut a, ctx) = app();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Mon cours.odt");
    gandalfabet::timeline::apply(&mut a.word.session, &Default::default()).unwrap();
    let initial = a.word.session.doc.clone();
    storage::atomic_write(&path, &gandalfabet::odt_project::encode(&initial).unwrap()).unwrap();
    a.request(Action::Open(path.clone()), &ctx);
    finish_workers(&mut a, &ctx);
    assert_eq!(a.path.as_ref(), Some(&path));
    assert_eq!(a.word.session.doc, initial);
    a.command(
        "text.insert",
        json!({"text":"Du texte ajouté sous le bandeau."}),
    );
    a.save(false, &ctx);
    finish_workers(&mut a, &ctx);
    assert!(!a.word.session.dirty);
    assert_eq!(storage::read(&path).unwrap(), a.word.session.doc);
    assert_eq!(
        std::fs::read_dir(dir.path()).unwrap().count(),
        1,
        "A single standard ODT is the saved document"
    );
}
#[test]
fn library_fits_small_windows_and_inserts_the_chosen_image_and_credit() {
    let (mut a, ctx) = app();
    let size = [800., 580.];
    a.dialog = Some(dialogs::Dialog::Library {
        category: "SVT".into(),
        query: String::new(),
        selected: Some("college-fiche-cellule-animale".into()),
        topic: String::new(),
        page: 0,
    });
    for _ in 0..5 {
        frame(&mut a, &ctx, vec![], size);
    }
    let content = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("library-content-rect")))
        .unwrap();
    let insert = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("library-insert-rect")))
        .unwrap();
    assert!(
        ctx.content_rect().contains_rect(content),
        "Library overflow: {content:?}"
    );
    assert!(ctx.content_rect().contains_rect(insert));
    let before = a.word.session.doc.clone();
    click_at(&mut a, &ctx, insert.center(), size);
    assert!(a.dialog.is_none());
    assert!(!text(&a).contains("Écrinator"));
    assert!(
        gandalfabet::image_credits::selected(&a.word.session)
            .unwrap()
            .author
            .contains("Écrinator")
    );
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let layout = a.word.session.layout();
    let (pos, _) = wordcraft_engine::cmd::objects::selected(&a.word.session).unwrap();
    let object = layout
        .object(&pos, a.word.session.page_hint)
        .expect("Library image must have an on-page rectangle");
    let (page, rect) = (object.page, object.rect);
    let at = a.word.canvas.page_rects[page].min
        + egui::vec2(rect.x + rect.w / 2., rect.y + rect.h / 2.) * a.word.canvas.scale;
    for pressed in [true, false] {
        frame(
            &mut a,
            &ctx,
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Secondary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            size,
        );
    }
    frame(&mut a, &ctx, vec![], size);
    assert!(a.word.canvas.context_menu_open);
    let menu = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("image-credit-menu-rect")))
        .expect("Right-click must offer image provenance");
    assert!(ctx.content_rect().contains_rect(menu));
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        size,
    );
    a.command("edit.undo", json!({}));
    assert_eq!(a.word.session.doc, before);
}
#[test]
fn imported_documents_are_recovered_without_automatic_reclassification_or_overwrite() {
    let (mut a, ctx) = app();
    let dir = tempfile::tempdir().unwrap();
    let original = dir.path().join("Document externe.odt");
    a.word.session.set_document(wordcraft_doc::Document::new());
    a.command(
        "text.insert",
        json!({"text":"Un cours externe sans matière confirmée."}),
    );
    let raw = gandalfabet::exporters::bytes("cours.odt", &a.word.session.doc).unwrap();
    storage::atomic_write(&original, &raw).unwrap();
    a.path = Some(original.clone());
    a.stamp = storage::stamp(&original);
    a.prefs.organize = true;
    assert!(!School::present(&a.word.session.doc));
    assert_eq!(School::read(&a.word.session.doc).subject, core::BLANK);
    a.command("text.insert", json!({"text":" Modification en cours."}));
    a.last_backup = Instant::now() - Duration::from_secs(11);
    a.autosave(&ctx);
    finish_workers(&mut a, &ctx);
    assert_eq!(
        std::fs::read(&original).unwrap(),
        raw,
        "An unclassified import must not be automatically overwritten"
    );
    assert!(a.word.session.dirty);
    assert!(a.dialog.is_none());
    assert!(
        storage::read(&a.recovery)
            .unwrap()
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Modification en cours")
    );
}

#[test]
fn missing_organizer_pauses_once_and_keeps_local_recovery_without_popups() {
    let (mut a, ctx) = app();
    let dir = tempfile::tempdir().unwrap();
    a.prefs.space = Some(dir.path().join("Dossier déplacé"));
    a.prefs.organize = true;
    a.command(
        "text.insert",
        json!({"text":"Mon travail doit rester protégé."}),
    );
    a.last_backup = Instant::now() - Duration::from_secs(11);
    a.autosave(&ctx);
    finish_workers(&mut a, &ctx);
    assert!(
        !a.prefs.organize,
        "Missing root must pause automatic routing"
    );
    assert!(
        a.dialog.is_none(),
        "An automatic backup must not interrupt typing"
    );
    assert!(!a.status.contains("Rangement impossible"));
    assert!(a.recovery.is_file());
    assert_eq!(storage::read(&a.recovery).unwrap(), a.word.session.doc);
    let prefs: Preferences = serde_json::from_slice(
        &std::fs::read(storage::data_dir().join("preferences.json")).unwrap(),
    )
    .unwrap();
    assert!(!prefs.organize, "The pause must survive the next launch");
    a.command(
        "text.insert",
        json!({"text":" Je peux continuer à écrire."}),
    );
    a.last_backup = Instant::now() - Duration::from_secs(11);
    a.autosave(&ctx);
    finish_workers(&mut a, &ctx);
    assert!(a.dialog.is_none());
    assert_eq!(storage::read(&a.recovery).unwrap(), a.word.session.doc);
    a.prefs.organize = true;
    a.begin_binder_recording(&ctx);
    assert!(
        matches!(a.dialog, Some(dialogs::Dialog::Organizer { .. })),
        "The binder button offers to repair or create the space"
    );
}

#[test]
fn choosing_existing_organizer_proposes_a_folder_and_waits_for_the_file_choice(){
 let(mut a,ctx)=app();let dir=tempfile::tempdir().unwrap();let space=gandalfabet::organizer_space::create(dir.path(),"Classeur",false).unwrap();a.command("text.insert",json!({"text":"Enregistrement explicite"}));
 a.tx.send(Event::Picked(Pick::Space,Some(space.root.join("Français/Cours")))).unwrap();a.poll(&ctx);
 assert!(!a.prefs.organize);assert!(a.path.is_none());assert!(a.word.session.dirty);
 assert_eq!(ctx.data(|d|d.get_temp::<Option<PathBuf>>(egui::Id::new("test-save-directory"))).flatten(),Some(space.root.join("Français/Cours")));
 let target=space.root.join("Français/Cours/mon-cours.odt");a.tx.send(Event::Picked(Pick::Save,Some(target.clone()))).unwrap();a.poll(&ctx);finish_workers(&mut a,&ctx);
 assert!(!a.word.session.dirty);assert_eq!(a.path.as_ref(),Some(&target));assert_eq!(storage::read(&target).unwrap(),a.word.session.doc);
}

#[test]
fn library_image_button_opens_the_integrated_collection() {
    let (mut a, ctx) = app();
    a.subject_action(10, &ctx);
    assert!(matches!(a.dialog, Some(dialogs::Dialog::Library { .. })));
}

#[test]
fn operation_tool_inserts_editable_empty_cells_without_solving() {
    let (mut a, ctx) = app();
    a.school.subject = "Mathématiques".into();
    a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
    a.subject_action(30, &ctx);
    let Some(dialogs::Dialog::Calculation(c)) = &mut a.dialog else {
        panic!("Operation tool must open");
    };
    c.a = "125,4".into();
    c.b = "37,85".into();
    let size = [1280., 720.];
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("ecr-design-apply-rect")))
        .unwrap();
    assert!(ctx.content_rect().contains_rect(rect));
    click_at(&mut a, &ctx, rect.center(), size);
    assert!(a.dialog.is_none());
    let path = gandalfabet::arithmetic::selected(&a.word.session).unwrap();
    let table = a
        .word
        .session
        .doc
        .table(a.word.session.sel.focus.story, &path)
        .unwrap();
    for row in &table.rows[3..] {
        for cell in &row.cells {
            assert!(cell.blocks[0].as_para().unwrap().plain_text().is_empty());
        }
    }
    let original_col = a.word.session.sel.focus.path.0[2];
    a.word
        .session
        .run("text.insert", &json!({"text":"1"}))
        .unwrap();
    a.word.session.run("text.tab", &json!({})).unwrap();
    assert_eq!(a.word.session.sel.focus.path.0[2], original_col + 1);
    assert!(!text(&a).contains("163,25"));
}
#[test]
fn conversion_plus_adds_empty_row_preserves_values_and_is_undoable() {
    let (mut a, ctx) = app();
    let size = [1280., 900.];
    let mut c = gandalfabet::math_tables::Conversion::default();
    c.values[0][3] = "7".into();
    gandalfabet::math_tables::apply(
        &mut a.word.session,
        &gandalfabet::math_tables::Model::Conversion(c.clone()),
    )
    .unwrap();
    let before = a.word.session.doc.clone();
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("conversion-add-row-rect")))
        .expect("Plus at the table's bottom-right");
    click_at(&mut a, &ctx, rect.center(), size);
    let (_, gandalfabet::math_tables::Model::Conversion(after)) =
        gandalfabet::math_tables::selected(&a.word.session).unwrap()
    else {
        panic!("conversion")
    };
    assert_eq!(after.values.len(), c.values.len() + 1);
    assert_eq!(after.values[0][3], "7");
    assert!(after.values.last().unwrap().iter().all(String::is_empty));
    a.command("edit.undo", json!({}));
    assert_eq!(a.word.session.doc, before);
}
#[test]
fn math_table_dialog_footer_is_visible_and_escape_cancels() {
    let (mut a, ctx) = app();
    for size in [[800., 580.], [1280., 720.]] {
        for action in [31, 32] {
            a.subject_action(action, &ctx);
            for _ in 0..3 {
                frame(&mut a, &ctx, vec![], size);
            }
            let rect = ctx
                .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("math-table-apply-rect")))
                .unwrap();
            assert!(
                ctx.content_rect().contains_rect(rect),
                "Footer outside {size:?}: {rect:?}"
            );
            let Some(dialogs::Dialog::MathTable(model)) = &a.dialog else {
                panic!("Math dialog missing")
            };
            assert!(
                (model.width() - 450.).abs() < 0.1,
                "Displaying centimetres must not resize the document: {}",
                model.width()
            );
            model.validate().unwrap();
            frame(
                &mut a,
                &ctx,
                vec![key(Key::Escape, Modifiers::default())],
                size,
            );
            assert!(a.dialog.is_none());
        }
    }
}
#[test]
fn bubble_mouse_drag_changes_only_dialog_until_apply() {
    let (mut a, ctx) = app();
    let size = [1280., 800.];
    let before = gandalfabet::storage::encode(&a.word.session.doc).unwrap();
    let mut p = gandalfabet::math_tables::Proportion::default();
    p.links.push(gandalfabet::math_tables::ColumnLink::Operation {
        from: 0,
        to: 2,
        label: "× 3".into(),
    });
    p.values[0][0] = "2,5".into();
    a.dialog = Some(dialogs::Dialog::MathTable(
        gandalfabet::math_tables::Model::Proportion(p.clone()),
    ));
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let rect = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("math-bubble-drag-rect", 0usize))))
        .unwrap();
    let start = rect.center();
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerMoved(start + egui::vec2(9., 0.))],
        size,
    );
    let end = start + egui::vec2(95., 0.);
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    let Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(edited))) =
        &a.dialog
    else {
        panic!("Dialog closed during drag")
    };
    assert!(
        !edited.bubble_positions.is_empty(),
        "Mouse drag must persist a manual position"
    );
    assert!(edited.bubble_center(0)[0] > p.bubble_center(0)[0] + 20.);
    assert_eq!(edited.values, p.values);
    assert_eq!(
        gandalfabet::storage::encode(&a.word.session.doc).unwrap(),
        before
    );
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        size,
    );
    assert!(a.dialog.is_none());
    assert_eq!(
        gandalfabet::storage::encode(&a.word.session.doc).unwrap(),
        before
    );
}
#[test]
fn page_bubble_drag_commits_once_and_escape_cancels() {
    let (mut a, ctx) = app();
    let size = [1280., 900.];
    let mut p = gandalfabet::math_tables::Proportion::default();
    p.links.push(gandalfabet::math_tables::ColumnLink::Operation {
        from: 0,
        to: 2,
        label: "× 4".into(),
    });
    p.values[0][0] = "2,5".into();
    gandalfabet::math_tables::apply(
        &mut a.word.session,
        &gandalfabet::math_tables::Model::Proportion(p.clone()),
    )
    .unwrap();
    let before = a.word.session.doc.clone();
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let get = |ctx: &egui::Context| {
        ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("page-bubble-handle-rect", 0usize))))
            .expect("Bubble handle on native graphic")
            .center()
    };
    let start = get(&ctx);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerMoved(start + egui::vec2(9., 0.))],
        size,
    );
    let end = start + egui::vec2(75., 0.);
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    assert_eq!(
        a.word.session.doc, before,
        "A drag must remain a preview until release"
    );
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    let (_, gandalfabet::math_tables::Model::Proportion(after)) =
        gandalfabet::math_tables::selected(&a.word.session).unwrap()
    else {
        panic!("proportion")
    };
    assert!(after.bubble_center(0)[0] > p.bubble_center(0)[0] + 15.);
    assert_eq!(after.values, p.values);
    a.command("edit.undo", json!({}));
    assert_eq!(a.word.session.doc, before);
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let start = get(&ctx);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerMoved(start + egui::vec2(12., 0.))],
        size,
    );
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        size,
    );
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    assert_eq!(a.word.session.doc, before);
    assert!(!super::math_page_drag::dragging(&ctx, a.active_id));
}
#[test]
fn timeline_drag_keeps_date_and_label_together_without_changing_document() {
    let (mut a, ctx) = app();
    let size = [1400., 1000.];
    let before = a.word.session.doc.clone();
    let timeline = gandalfabet::timeline::Timeline::default();
    a.dialog = Some(dialogs::Dialog::Timeline(timeline.clone()));
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let grip = |n| {
        ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("timeline-grip-rect", n))))
            .expect("Event grip")
            .center()
    };
    let start = grip(1usize);
    let end = grip(0usize);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerMoved(start - egui::vec2(0., 9.))],
        size,
    );
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    let Some(dialogs::Dialog::Timeline(edited)) = &a.dialog else {
        panic!("timeline")
    };
    assert_eq!(edited.events[0], timeline.events[1]);
    assert_eq!(edited.events[1], timeline.events[0]);
    assert_eq!(a.word.session.doc, before);
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        size,
    );
    assert!(a.dialog.is_none());
    assert_eq!(a.word.session.doc, before);
}
#[test]
fn geometry_mouse_drag_stays_in_draft_then_apply_is_undoable() {
    let (mut a, ctx) = app();
    let size = [1400., 1000.];
    let before = a.word.session.doc.clone();
    let model = gandalfabet::geometry::Geometry::default();
    a.dialog = Some(dialogs::Dialog::Geometry(model.clone()));
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let start = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("geometry-point-rect", 0usize))))
        .unwrap()
        .center();
    let end = start + egui::vec2(22., -12.);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    let Some(dialogs::Dialog::Geometry(edited)) = &a.dialog else {
        panic!("geometry draft");
    };
    assert_ne!(edited.points, model.points);
    assert_eq!(a.word.session.doc, before);
    edited.validate().unwrap();
    let apply = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("geometry-apply-rect")))
        .unwrap();
    click_at(&mut a, &ctx, apply.center(), size);
    assert!(a.dialog.is_none());
    assert!(gandalfabet::geometry::selected(&a.word.session).is_some());
    a.word.session.undo();
    assert_eq!(a.word.session.doc, before);
}
#[test]
fn geometry_and_worksheet_fit_small_windows_and_escape_discards_drafts() {
    for size in [[800., 580.], [1024., 768.]] {
        for sheet in [false, true] {
            let (mut a, ctx) = app();
            let before = a.word.session.doc.clone();
            a.dialog = Some(if sheet {
                dialogs::Dialog::Worksheet("demarche".into())
            } else {
                dialogs::Dialog::Geometry(Default::default())
            });
            for _ in 0..4 {
                frame(&mut a, &ctx, vec![], size);
            }
            let button = ctx
                .data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new(if sheet {
                        "worksheet-apply-rect"
                    } else {
                        "geometry-apply-rect"
                    }))
                })
                .unwrap();
            assert!(
                button.top() >= 0. && button.bottom() <= size[1],
                "{size:?}: {button:?}"
            );
            frame(
                &mut a,
                &ctx,
                vec![key(Key::Escape, Modifiers::default())],
                size,
            );
            assert!(a.dialog.is_none());
            assert_eq!(a.word.session.doc, before);
        }
    }
}
#[test]
fn worksheet_mouse_reorder_keeps_step_and_prompt_together() {
    let (mut a, ctx) = app();
    let size = [1400., 1100.];
    let before = a.word.session.doc.clone();
    a.dialog = Some(dialogs::Dialog::Worksheet("demarche".into()));
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let grip = |i| {
        ctx.data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("worksheet-grip", i))))
            .unwrap()
            .center()
    };
    let start = grip(1usize);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerMoved(start - egui::vec2(0., 10.))],
        size,
    );
    let end = grip(0usize);
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    let edited = ctx
        .data(|d| {
            d.get_temp::<gandalfabet::college_tools::Sheet>(egui::Id::new((
                "worksheet-draft",
                "demarche",
            )))
        })
        .unwrap();
    let original = gandalfabet::college_tools::Sheet::from_tool(
        gandalfabet::college_tools::get("demarche").unwrap(),
    );
    assert_eq!(edited.fields[0], original.fields[1]);
    assert_eq!(edited.fields[1], original.fields[0]);
    assert_eq!(a.word.session.doc, before);
}
#[test]
fn chart_bar_drag_edits_measure_without_touching_document() {
    let (mut a, ctx) = app();
    let size = [1400., 1000.];
    let before = a.word.session.doc.clone();
    a.dialog = Some(dialogs::Dialog::Chart {
        options: Default::default(), line: false,
                    labels: "A;B;C".into(),
        values: "1;2;3".into(),
    });
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }

    let start = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("chart-bar-rect", 1usize))))
        .unwrap()
        .center();
    let end = start - egui::vec2(0., 22.);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    let Some(dialogs::Dialog::Chart { labels, values, .. }) = &a.dialog else {
        panic!("graph draft");
    };
    assert_eq!(labels, "A;B;C");
    assert_ne!(values, "1;2;3");
    assert_eq!(a.word.session.doc, before);
    frame(
        &mut a,
        &ctx,
        vec![key(Key::Escape, Modifiers::default())],
        size,
    );
    assert!(a.dialog.is_none());
    assert_eq!(a.word.session.doc, before);
}
#[test]
fn dys_button_size_dropdown_and_collapsed_helpers_are_visible() {
    let (mut a, ctx) = app();
    let size = [1024., 768.];
    a.tools = true;
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    assert_eq!(
        ctx.data(|d| d.get_temp::<bool>(egui::Id::new("help-sheets-expanded"))),
        Some(false)
    );
    let button = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("dys-button-rect")))
        .unwrap();
    assert!(ctx.content_rect().contains_rect(button));
    let font = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("font-size-dropdown-rect")))
        .unwrap();
    click_at(&mut a, &ctx, font.center(), size);
    frame(&mut a, &ctx, vec![], size);
    let option = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("font-size-option", 24u32))))
        .unwrap();
    click_at(&mut a, &ctx, option.center(), size);
    assert!(
        (a.size - 24.).abs() < 0.01,
        "size {} rect {:?} status {}",
        a.size,
        option,
        a.status
    );
    click_at(&mut a, &ctx, button.center(), size);
    assert!(a.dys.toolbar);
    assert!(a.dialog.is_none());
}
#[test]
fn dys_dialog_footer_fits_small_screens_and_escape_preserves_course() {
    for size in [[800., 580.], [1280., 720.]] {
        let (mut a, ctx) = app();
        let before = a.word.session.doc.clone();
        a.open_dys();
        for _ in 0..5 {
            frame(&mut a, &ctx, vec![], size);
        }
        let button = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("dys-apply-rect")))
            .unwrap();
        assert!(
            ctx.content_rect().contains_rect(button),
            "{size:?}: {button:?}"
        );
        frame(
            &mut a,
            &ctx,
            vec![key(Key::Escape, Modifiers::default())],
            size,
        );
        assert!(a.dialog.is_none());
        assert_eq!(a.word.session.doc, before);
    }
}
#[test]
fn dys_async_apply_and_live_typing_keep_text_and_can_be_undone() {
    let (mut a, ctx) = app();
    let size = [1280., 900.];
    a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
    a.command("text.insert", json!({"text":"Chocolat à l’école."}));
    let before = a.word.session.doc.clone();
    a.open_dys();
    if let Some(dialogs::Dialog::Dys(d)) = &mut a.dialog {
        d.settings = gandalfabet::dys::Settings {
            colour: gandalfabet::dys::Colour::Syllables,
            ..Default::default()
        };
    }
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let button = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("dys-apply-rect")))
        .unwrap();
    click_at(&mut a, &ctx, button.center(), size);
    assert_eq!(a.word.session.doc, before);
    let end = Instant::now() + Duration::from_secs(20);
    while a.dys.working() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
        frame(&mut a, &ctx, vec![], size);
    }
    assert!(!a.dys.working(), "DYS worker must finish");
    assert!(gandalfabet::dys::active(&a.word.session.doc), "{}", a.status);
    assert!(a.dialog.is_none());
    assert_eq!(
        a.word.session.doc.plain_text(wordcraft_doc::StoryRef::Body),
        before.plain_text(wordcraft_doc::StoryRef::Body)
    );
    a.command("text.insert", json!({"text":" Une famille."}));
    frame(&mut a, &ctx, vec![], size);
    std::thread::sleep(Duration::from_millis(700));
    frame(&mut a, &ctx, vec![], size);
    let end = Instant::now() + Duration::from_secs(20);
    while a.dys.working() && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
        frame(&mut a, &ctx, vec![], size);
    }
    assert!(
        a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Une famille.")
    );
    gandalfabet::dys::clear(&mut a.word.session).unwrap();
    assert!(
        a.word
            .session
            .doc
            .plain_text(wordcraft_doc::StoryRef::Body)
            .contains("Une famille.")
    );
    assert!(!gandalfabet::dys::active(&a.word.session.doc));
}

#[test]
fn dys_visual_ribbon_applies_directly_without_covering_the_page() {
    let (mut a, ctx) = app();
    let size = [1280., 900.];
    a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
    a.command(
        "text.insert",
        json!({"text":"Une école pour lire et écrire."}),
    );
    let before = a.word.session.doc.clone();
    a.dys.toolbar = true;
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let tile = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("dys-tool", 4usize))))
        .unwrap();
    assert!(ctx.content_rect().contains_rect(tile));
    assert!(tile.height() <= 70.);
    click_at(&mut a, &ctx, tile.center(), size);
    assert!(a.dialog.is_none());
    let until = Instant::now() + Duration::from_secs(20);
    while a.dys.working() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
        frame(&mut a, &ctx, vec![], size);
    }
    assert_eq!(
        gandalfabet::dys::settings(&a.word.session.doc)
            .unwrap()
            .colour,
        gandalfabet::dys::Colour::Lines2
    );
    assert_eq!(
        a.word.session.doc.plain_text(wordcraft_doc::StoryRef::Body),
        before.plain_text(wordcraft_doc::StoryRef::Body)
    );
    assert!(a.dys.toolbar && a.dialog.is_none());
    a.word.session.undo();
    assert_eq!(a.word.session.doc, before);
}

#[test]
fn aerer_is_an_independent_mouse_toggle_and_all_aids_can_be_removed() {
    let (mut a, ctx) = app();
    let size = [1280., 900.];
    a.dys.toolbar = true;
    a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
    a.command(
        "text.insert",
        json!({"text":"En début de semaine, les salariés lisent du chocolat."}),
    );
    let original = a.word.session.doc.clone();
    for (kind, typography, enabled) in [
        (1usize, false, true),
        (0, true, true),
        (0, false, true),
        (1, false, false),
    ] {
        for _ in 0..3 {
            frame(&mut a, &ctx, vec![], size);
        }
        let button = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("dys-tool", kind))))
            .unwrap();
        click_at(&mut a, &ctx, button.center(), size);
        let until = Instant::now() + Duration::from_secs(20);
        while a.dys.working() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(10));
            frame(&mut a, &ctx, vec![], size);
        }
        assert!(!a.dys.working());
        assert_eq!(gandalfabet::dys::active(&a.word.session.doc), enabled);
        if enabled {
            assert_eq!(
                gandalfabet::dys::settings(&a.word.session.doc)
                    .unwrap()
                    .typography,
                typography
            );
        } else {
            assert_eq!(a.word.session.doc, original);
        }
    }
    assert!(!gandalfabet::dys::active(&a.word.session.doc));
    assert_eq!(a.word.session.doc, original);
}

#[test]
fn binder_button_opens_the_correct_save_folder_and_never_enables_autosaving(){
 let(mut a,ctx)=app();let size=[1280.,900.];let dir=tempfile::tempdir().unwrap();let space=gandalfabet::organizer_space::create(dir.path(),"Mon classeur",false).unwrap();a.prefs.space=Some(space.root.clone());
 a.command("text.insert",json!({"text":"Mon exercice"}));a.command("developer.toggleCheckBox",json!({"control":"ecr.exercises"}));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
 let button=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("binder-recording-rect"))).unwrap();click_at(&mut a,&ctx,button.center(),size);
 assert!(!a.prefs.organize);assert!(a.path.is_none());assert!(a.word.session.dirty);
 let folder=space.root.join("Français/Exercices");assert_eq!(ctx.data(|d|d.get_temp::<Option<PathBuf>>(egui::Id::new("test-save-directory"))).flatten(),Some(folder.clone()));
 let target=folder.join("mon-exercice.odt");a.tx.send(Event::Picked(Pick::Save,Some(target.clone()))).unwrap();a.poll(&ctx);finish_workers(&mut a,&ctx);let saved=std::fs::read(&target).unwrap();
 a.command("text.insert",json!({"text":" À conserver seulement après Enregistrer"}));a.last_backup=Instant::now()-Duration::from_secs(11);a.autosave(&ctx);finish_workers(&mut a,&ctx);
 assert!(a.word.session.dirty);assert_eq!(std::fs::read(&target).unwrap(),saved);assert!(a.recovery.is_file());
}

#[test]
fn start_binder_without_a_root_opens_setup_without_losing_text() {
    let (mut a, ctx) = app();
    a.prefs.space = None;
    a.prefs.organize = false;
    let before = a.word.session.doc.clone();
    a.begin_binder_recording(&ctx);
    assert!(matches!(a.dialog, Some(dialogs::Dialog::Organizer { .. })));
    assert_eq!(a.word.session.doc, before);
}

#[test]
fn closing_dialog_fits_small_screens_and_cancel_keeps_work() {
    let (mut a, ctx) = app();
    a.command(
        "text.insert",
        json!({"text":"Travail à conserver après fermeture annulée."}),
    );
    let before = a.word.session.doc.clone();
    for size in [[900., 650.], [480., 640.]] {
        a.pending = Some(Action::CloseTab);
        a.closing_all = true;
        for _ in 0..3 {
            frame(&mut a, &ctx, vec![], size);
        }
        for name in ["save", "cancel", "discard"] {
            let rect = ctx
                .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(format!("unsaved-{name}-rect"))))
                .unwrap();
            assert!(
                rect.left() >= 0. && rect.right() <= size[0] && rect.bottom() <= size[1],
                "{name}: {rect:?}"
            );
        }
        let cancel = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("unsaved-cancel-rect")))
            .unwrap();
        click_at(&mut a, &ctx, cancel.center(), size);
        assert!(a.pending.is_none() && !a.closing_all && a.word.session.dirty);
        assert_eq!(a.word.session.doc, before);
    }
}
#[test]
fn closing_dialog_cannot_discard_work_while_save_is_busy() {
    let (mut a, ctx) = app();
    let size = [900., 650.];
    a.command("text.insert", json!({"text":"Ne pas perdre ce travail."}));
    let before = a.word.session.doc.clone();
    a.pending = Some(Action::CloseTab);
    a.busy = true;
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let discard = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("unsaved-discard-rect")))
        .unwrap();
    click_at(&mut a, &ctx, discard.center(), size);
    assert!(a.pending.is_some() && a.word.session.dirty);
    assert_eq!(a.word.session.doc, before);
}

#[test]
fn text_colour_palette_applies_a_swatch_to_the_selection() {
    let (mut a, ctx) = app();
    let size = [1100., 800.];
    a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
    a.command("text.insert", json!({"text":"Couleur"}));
    a.word.session.sel = Selection {
        anchor: wordcraft_doc::Pos::body(1, 0),
        focus: wordcraft_doc::Pos::body(1, 7),
    };
    a.dialog = Some(dialogs::Dialog::Colors);
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    for hex in ["14264B", "5C4B51", "0757ED", "831843"] {
        let r = ctx
            .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("text-colour-swatch", hex))))
            .unwrap();
        assert!(ctx.content_rect().contains_rect(r));
    }
    let r = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("text-colour-swatch", "0757ED"))))
        .unwrap();
    click_at(&mut a, &ctx, r.center(), size);
    assert!(a.dialog.is_none());
    assert_eq!(
        a.word.session.doc.body[1]
            .as_para()
            .unwrap()
            .props_of_char(0)
            .color,
        Some(wordcraft_doc::props::TextColor::Rgb(
            wordcraft_doc::props::Rgb(7, 87, 237)
        ))
    );
}

#[test]
fn geometry_page_handle_moves_the_complete_drawing_once_and_undo_restores_it() {
    let (mut a, ctx) = app();
    let size = [1400., 1000.];
    a.word.session.sel = Selection::caret(core::writing_position(&a.word.session.doc));
    let mut g = gandalfabet::geometry::Geometry::default();
    g.add_figure(gandalfabet::geometry::Kind::Circle).unwrap();
    gandalfabet::geometry::apply(&mut a.word.session, &g).unwrap();
    let before = a.word.session.doc.clone();
    for _ in 0..4 {
        frame(&mut a, &ctx, vec![], size);
    }
    let start = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new("geometry-page-move-rect")))
        .unwrap()
        .center();
    let end = start + egui::vec2(45., 65.);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    assert_eq!(a.word.session.doc, before);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    assert_ne!(a.word.session.doc, before, "{}", a.status);
    assert_eq!(
        gandalfabet::geometry::selected(&a.word.session)
            .unwrap()
            .1
            .figure_count(),
        2
    );
    a.word.session.undo();
    assert_eq!(a.word.session.doc, before);
}

#[test]
fn geometry_composition_drag_moves_only_the_active_figure_in_the_draft() {
    let (mut a, ctx) = app();
    let size = [1400., 1000.];
    let before = a.word.session.doc.clone();
    let mut scene = gandalfabet::geometry::Geometry::default();
    scene.add_figure(gandalfabet::geometry::Kind::Circle).unwrap();
    let original = scene.clone();
    a.dialog = Some(dialogs::Dialog::Geometry(scene));
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("geometry-active-figure"), 1usize));
    for _ in 0..3 {
        frame(&mut a, &ctx, vec![], size);
    }
    let start = ctx
        .data(|d| d.get_temp::<egui::Rect>(egui::Id::new(("geometry-group-drag-rect", 1usize))))
        .unwrap()
        .center();
    let end = start + egui::vec2(18., 6.);
    frame(
        &mut a,
        &ctx,
        vec![
            egui::Event::PointerMoved(start),
            egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::default(),
            },
        ],
        size,
    );
    frame(&mut a, &ctx, vec![egui::Event::PointerMoved(end)], size);
    frame(
        &mut a,
        &ctx,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::default(),
        }],
        size,
    );
    let Some(dialogs::Dialog::Geometry(edited)) = &a.dialog else {
        panic!()
    };
    assert_eq!(edited.points, original.points);
    assert_ne!(edited.extra[0].points, original.extra[0].points);
    let delta = [
        edited.extra[0].points[0][0] - original.extra[0].points[0][0],
        edited.extra[0].points[0][1] - original.extra[0].points[0][1],
    ];
    for i in 0..2 {
        assert!(
            (edited.extra[0].points[i][0] - original.extra[0].points[i][0] - delta[0]).abs() < 0.01
        );
    }
    assert_eq!(a.word.session.doc, before);
}

#[test]
fn empty_title_band_drags_and_double_click_toggles_maximize(){
 let(mut a,ctx)=app();let size=[1600.,1000.];for _ in 0..3{frame(&mut a,&ctx,vec![],size);}let start=egui::pos2(980.,25.);
 frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:Modifiers::default()}],size);
 let output=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start+egui::vec2(30.,10.))],size);
 assert!(output.viewport_output.values().flat_map(|v|v.commands.iter()).any(|c|matches!(c,egui::ViewportCommand::StartDrag)));
 frame(&mut a,&ctx,vec![egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:false,modifiers:Modifiers::default()}],size);
 let mut maximize=false;for _ in 0..2{frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:Modifiers::default()}],size);let out=frame(&mut a,&ctx,vec![egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:false,modifiers:Modifiers::default()}],size);maximize|=out.viewport_output.values().flat_map(|v|v.commands.iter()).any(|c|matches!(c,egui::ViewportCommand::Maximized(true)));}assert!(maximize);
}
#[test]
fn geometry_label_can_be_dragged_without_moving_the_vertex(){
 let(mut a,ctx)=app();let size=[1400.,1000.];let g=gandalfabet::geometry::Geometry::default();let point=g.points[0];a.dialog=Some(dialogs::Dialog::Geometry(g));for _ in 0..3{frame(&mut a,&ctx,vec![],size);}let start=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("geometry-label-rect",0usize)))).unwrap().center();
 frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:Modifiers::default()}],size);frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start+egui::vec2(20.,-10.))],size);
 frame(&mut a,&ctx,vec![egui::Event::PointerButton{pos:start+egui::vec2(20.,-10.),button:egui::PointerButton::Primary,pressed:false,modifiers:Modifiers::default()}],size);
 let Some(dialogs::Dialog::Geometry(g))=&a.dialog else{panic!()};assert_eq!(g.points[0],point);assert_ne!(g.label_offset(0),[0.,0.]);
}

#[test]
fn scratch_library_drag_places_a_block_and_inline_field_edits_its_value(){
 let(mut a,ctx)=app();let size=[1500.,1000.];let before=a.word.session.doc.clone();a.dialog=Some(dialogs::Dialog::Scratch(Default::default()));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
 let start=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-library-rect",1usize)))).unwrap().center();let canvas=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("scratch-workspace-rect"))).unwrap();let end=canvas.min+egui::vec2(270.,210.);
 frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:Modifiers::default()}],size);
 frame(&mut a,&ctx,vec![egui::Event::PointerMoved(end)],size);
 frame(&mut a,&ctx,vec![egui::Event::PointerButton{pos:end,button:egui::PointerButton::Primary,pressed:false,modifiers:Modifiers::default()}],size);
 for _ in 0..2{frame(&mut a,&ctx,vec![],size);}let Some(dialogs::Dialog::Scratch(script))=&a.dialog else{panic!()};assert_eq!(script.pieces.len(),3);assert!(script.positions[2][0]>100.);assert_eq!(a.word.session.doc,before);
 let field=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-field-rect",1usize,0usize)))).unwrap();click_at(&mut a,&ctx,field.center(),size);
 frame(&mut a,&ctx,vec![egui::Event::Key{key:egui::Key::A,physical_key:None,pressed:true,repeat:false,modifiers:Modifiers{ctrl:true,command:true,..Default::default()}}],size);frame(&mut a,&ctx,vec![egui::Event::Text("25".into())],size);
 let Some(dialogs::Dialog::Scratch(script))=&a.dialog else{panic!()};assert_eq!(script.pieces[1].values[0],"25");assert_eq!(a.word.session.doc,before);
 let previous=script.positions[0];let start=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-block-rect",0usize)))).unwrap().center();let end=canvas.min+egui::vec2(350.,310.);
 frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:Modifiers::default()}],size);frame(&mut a,&ctx,vec![egui::Event::PointerMoved(end)],size);frame(&mut a,&ctx,vec![egui::Event::PointerButton{pos:end,button:egui::PointerButton::Primary,pressed:false,modifiers:Modifiers::default()}],size);
 let Some(dialogs::Dialog::Scratch(script))=&a.dialog else{panic!()};assert_eq!(script.pieces.len(),3);assert_ne!(script.positions[0],previous);assert_eq!(a.word.session.doc,before);

}
#[test]
fn operation_canvas_advances_after_each_digit_and_zoom_minus_decreases_zoom(){
 let(mut a,ctx)=app();let size=[1400.,1000.];a.word.session.sel=Selection::caret(core::writing_position(&a.word.session.doc));gandalfabet::arithmetic::apply(&mut a.word.session,&Default::default()).unwrap();a.word.canvas.want_focus=true;
 for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let g=gandalfabet::digit_grid::selected(&a.word.session).unwrap();frame(&mut a,&ctx,vec![egui::Event::Text("454".into())],size);
 let table=a.word.session.doc.table(g.story,&g.path).unwrap();assert_eq!(table.rows[g.row].cells[g.col].blocks[0].as_para().unwrap().plain_text(),"4");assert_eq!(table.rows[g.row].cells[g.col+1].blocks[0].as_para().unwrap().plain_text(),"5");assert_eq!(table.rows[g.row].cells[g.col+2].blocks[0].as_para().unwrap().plain_text(),"4");
 let before=a.word.session.view.zoom;let button=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("zoom-out-rect"))).unwrap();click_at(&mut a,&ctx,button.center(),size);assert!(a.word.session.view.zoom<before);let plus=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("zoom-in-rect"))).unwrap();click_at(&mut a,&ctx,plus.center(),size);assert!((a.word.session.view.zoom-before).abs()<0.01);
}

#[test]
fn scratch_workspace_footer_and_header_fit_a_school_screen(){for size in [[1280.,720.],[900.,600.],[760.,520.]]{let(mut a,ctx)=app();a.dialog=Some(dialogs::Dialog::Scratch(Default::default()));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let footer=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("scratch-apply-rect"))).unwrap();assert!(footer.top()>0.&&footer.bottom()<size[1],"{size:?}: {footer:?}");let palette=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-library-rect",0usize)))).unwrap();assert!(palette.top()>0.&&palette.bottom()<size[1],"{size:?}: {palette:?}");}}


pub(super) fn workshop_drag(a:&mut App,ctx:&egui::Context,start:egui::Pos2,end:egui::Pos2,size:[f32;2]){
 frame(a,ctx,vec![egui::Event::PointerMoved(start),egui::Event::PointerButton{pos:start,button:egui::PointerButton::Primary,pressed:true,modifiers:Modifiers::default()}],size);
 frame(a,ctx,vec![egui::Event::PointerMoved(end)],size);
 frame(a,ctx,vec![egui::Event::PointerButton{pos:end,button:egui::PointerButton::Primary,pressed:false,modifiers:Modifiers::default()}],size);
}
#[test]
fn scratch_mouse_drop_docks_below_an_existing_stack(){
 let(mut a,ctx)=app();let size=[1400.,900.];a.dialog=Some(dialogs::Dialog::Scratch(Default::default()));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
 let source=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-library-rect",2usize)))).unwrap();
 let canvas=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("scratch-workspace-rect"))).unwrap();
 let Some(dialogs::Dialog::Scratch(script))=&a.dialog else{panic!()};let y=script.layout()[1][1]+gandalfabet::scratch::catalogue()[1].height-7.;
 let end=canvas.min+egui::vec2(5.,y+18.)*0.8+source.size()/2.;
 workshop_drag(&mut a,&ctx,source.center(),end,size);
 let Some(dialogs::Dialog::Scratch(script))=&a.dialog else{panic!()};assert_eq!(script.pieces.len(),3);assert_eq!(script.positions[2],[0.,y]);
}
#[test]
fn chart_curve_choice_persists_and_inserts_a_real_line_chart(){
 let(mut a,ctx)=app();let size=[1280.,900.];a.dialog=Some(dialogs::Dialog::Chart{options: Default::default(), labels:"A;B;C".into(),values:"1;3;2".into(),line:false});for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
 let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("chart-kind",true)))).unwrap();click_at(&mut a,&ctx,r.center(),size);
 assert!(matches!(a.dialog,Some(dialogs::Dialog::Chart{line:true,..})));
 let mut s=Session::new(wordcraft_doc::Document::new());super::visual_tools::insert_chart_kind(&mut s,"A;B;C","1;3;2",true).unwrap();
 let mut found=false;s.doc.objects_in_reading_order(&mut |o|{if let wordcraft_doc::InlineObject::Graphic{graphic,..}=o{found|=graphic.chart.as_ref().is_some_and(|c|c.kind==wordcraft_doc::chart::ChartType::Line);}});assert!(found);assert_eq!(gandalfabet::odt_project::open("courbe.odt",&gandalfabet::odt_project::encode(&s.doc).unwrap()).unwrap(),s.doc);
}
#[test]
fn scratch_frame_drag_extracts_a_legacy_cell_image_without_changing_the_table(){
 let(mut a,ctx)=app();let size=[1400.,1000.];a.word.session.sel=Selection::caret(core::writing_position(&a.word.session.doc));
 let mut source=Session::new(wordcraft_doc::Document::new());gandalfabet::scratch::apply(&mut source,&Default::default()).unwrap();let(at,_)=gandalfabet::scratch::selected(&source).unwrap();let object=source.doc.para_at(&at).unwrap().object_at(at.off).unwrap().clone();
 a.command("insert.table",json!({"rows":2,"cols":2}));a.command("text.insert",json!({"text":"Garder ce texte"}));let cell=a.word.session.sel.focus.clone();a.word.session.doc.media.extend(source.doc.media.clone());
 let end=a.word.session.doc.insert_object(&cell,object,&a.word.session.typing_props()).unwrap();a.word.session.sel=Selection{anchor:cell.clone(),focus:end};a.word.session.touch();a.word.session.relayout();let before=a.word.session.doc.clone();
 for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let start=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("scratch-page-move-rect"))).unwrap().center();
 workshop_drag(&mut a,&ctx,start,start+egui::vec2(55.,120.),size);
 assert_eq!(gandalfabet::scratch::selected(&a.word.session).unwrap().0.path.0.len(),1,"{}",a.status);
 assert!(a.word.session.doc.para_at(&cell).unwrap().plain_text().contains("Garder ce texte"));a.word.session.undo();assert_eq!(a.word.session.doc,before);
}
#[test]
fn geometry_mouse_release_fuses_points_without_enabling_grid_snap(){
 let(mut a,ctx)=app();let size=[1400.,1000.];let before=a.word.session.doc.clone();let mut g=gandalfabet::geometry::Geometry::preset(gandalfabet::geometry::Kind::Triangle);
 g.points=vec![[100.,240.],[240.,240.],[160.,100.]];g.add_figure(gandalfabet::geometry::Kind::Segment).unwrap();g.extra[0].points=vec![[210.,110.],[310.,120.]];a.dialog=Some(dialogs::Dialog::Geometry(g));ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-active-figure"),1usize));
 for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let start=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("geometry-point-rect",0usize)))).unwrap().center();let scale=ctx.data(|d|d.get_temp::<f32>(egui::Id::new("geometry-snap-radius"))).unwrap();let pixels_per_unit=14./scale;
 workshop_drag(&mut a,&ctx,start,start+egui::vec2(-47.,-8.)*pixels_per_unit,size);
 let Some(dialogs::Dialog::Geometry(g))=&a.dialog else{panic!()};assert!(!g.snap);assert_eq!(g.joins.len(),1,"points={:?}, message={}",g.extra[0].points,a.status);assert_eq!(g.points[2],g.extra[0].points[0]);assert_eq!(a.word.session.doc,before);
 for _ in 0..2{frame(&mut a,&ctx,vec![],size);}let handle=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("geometry-rotation-rect",1usize)))).unwrap();let old=match &a.dialog{Some(dialogs::Dialog::Geometry(g))=>g.clone(),_=>panic!()};click_at(&mut a,&ctx,handle.center(),size);
 let Some(dialogs::Dialog::Geometry(g))=&a.dialog else{panic!()};assert_ne!(g.extra[0].points[1],old.extra[0].points[1]);assert_eq!(g.points[2],g.extra[0].points[0]);assert_eq!(a.word.session.doc,before);
 let previous=g.extra[0].points.clone();let canvas=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("geometry-canvas-rect"))).unwrap();let center=canvas.min+egui::vec2(g.extra[0].points[0][0],g.extra[0].points[0][1])*pixels_per_unit;let v=handle.center()-center;let angle=0.35f32;let end=center+egui::vec2(v.x*angle.cos()-v.y*angle.sin(),v.x*angle.sin()+v.y*angle.cos());workshop_drag(&mut a,&ctx,handle.center(),end,size);
 let Some(dialogs::Dialog::Geometry(g))=&a.dialog else{panic!()};assert_ne!(g.extra[0].points[1],previous[1]);assert_eq!(g.points[2],g.extra[0].points[0]);assert_eq!(a.word.session.doc,before);
}
#[test]
fn compact_scratch_palette_and_drop_on_existing_block_are_safe(){
 let(mut a,ctx)=app();let size=[1400.,900.];a.dialog=Some(dialogs::Dialog::Scratch(Default::default()));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}
 let thumbnail=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-library-rect",1usize)))).unwrap();assert!(thumbnail.width()<=180.1);
 let block=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-block-rect",0usize)))).unwrap();workshop_drag(&mut a,&ctx,thumbnail.center(),block.center(),size);
 let Some(dialogs::Dialog::Scratch(s))=&a.dialog else{panic!()};assert_eq!(s.pieces.len(),3);assert!(s.positions[2][1]>=s.positions[1][1]+gandalfabet::scratch::catalogue()[1].height-7.-0.01);
}

#[test]
fn tool_tiles_keep_whole_words_and_center_two_line_labels(){let(mut a,ctx)=app();let school=core::School{subject:"Mathématiques".into(),..Default::default()};core::update_header(&mut a.word.session,&school).unwrap();a.school=school;a.tools=true;a.focus=false;for _ in 0..4{frame(&mut a,&ctx,vec![],[1200.,850.]);}for name in ["Opération posée","Proportionnalité","Racine carrée"]{let(rect,text)=ctx.data(|d|d.get_temp::<(egui::Rect,egui::Vec2)>(egui::Id::new(("subject-tile",name)))).unwrap();assert!(rect.width()>=88.);assert!(text.y<=32.&&text.x<=rect.width()-8.,"{name}: {rect:?} {text:?}");let ink=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("subject-tile-text-bounds",name)))).unwrap();assert!(rect.contains_rect(ink),"{name} ink outside tile: {ink:?} / {rect:?}");}}
#[test]
fn a_proportion_bubble_has_a_division_operator_picker(){let(mut a,ctx)=app();let size=[1280.,850.];let before=a.word.session.doc.clone();let mut p=gandalfabet::math_tables::Proportion::default();p.links.push(gandalfabet::math_tables::ColumnLink::Operation{from:0,to:1,label:"× 3".into()});a.dialog=Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let bubble=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("math-bubble-drag-rect",0usize)))).unwrap();click_at(&mut a,&ctx,bubble.center(),size);frame(&mut a,&ctx,vec![],size);let picker=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("proportion-operator-rect"))).unwrap();click_at(&mut a,&ctx,picker.center(),size);frame(&mut a,&ctx,vec![],size);let option=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("proportion-operator-option",true)))).unwrap();click_at(&mut a,&ctx,option.center(),size);let Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)))=&a.dialog else{panic!()};let gandalfabet::math_tables::ColumnLink::Operation{label,..}=&p.links[0]else{panic!()};assert_eq!(label,"÷ 3");assert_eq!(a.word.session.doc,before);}

#[test]
fn geometry_mouse_magnet_can_place_f_on_a_segment_with_b_already_shared(){
 let(mut a,ctx)=app();let size=[1400.,1000.];let before=a.word.session.doc.clone();use gandalfabet::geometry::{Geometry,Kind,project_segment};let mut g=Geometry::preset(Kind::Triangle);g.points=vec![[100.,240.],[300.,240.],[150.,90.]];g.add_figure(Kind::RightTriangle).unwrap();let mut child=Geometry::preset(Kind::RightTriangle);child.points=vec![[300.,240.],[410.,130.],[200.,140.]];child.names=vec!["D".into(),"E".into(),"F".into()];child.right_angles=vec![true,false,false];g.set_figure(1,child);g.fuse_active_nearby(1,2.).unwrap();let pivot=g.extra[0].points[0];g.extra[0].rotate(2.,pivot);a.dialog=Some(dialogs::Dialog::Geometry(g));ctx.data_mut(|d|d.insert_temp(egui::Id::new("geometry-active-figure"),1usize));for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let start=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("geometry-point-rect",2usize)))).unwrap().center();workshop_drag(&mut a,&ctx,start,start+egui::vec2(-8.,-12.),size);let Some(dialogs::Dialog::Geometry(g))=&a.dialog else{panic!()};assert_eq!(g.extra[0].points[0],pivot);assert!(project_segment(g.extra[0].points[2],g.points[1],g.points[2]).2<0.05);assert_eq!(g.extra[0].names[2],"F");assert_eq!(a.word.session.doc,before);
}

#[test]
fn work_kind_radios_remain_exclusive_and_nonoverlapping_at_eighty_percent(){let(mut a,ctx)=app();let size=[1280.,720.];a.word.session.view.zoom=0.8;
 for tag in ["ecr.exercises","ecr.assessment","ecr.lesson","ecr.exercises"]{for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let hit=ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(egui::Id::new(("ecr-kind-hit",tag.to_string())))).unwrap().0;let out=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(hit.center())],size);assert_eq!(out.platform_output.cursor_icon,egui::CursorIcon::PointingHand);click_at(&mut a,&ctx,hit.center(),size);for _ in 0..3{frame(&mut a,&ctx,vec![],size);}let boxes=["ecr.lesson","ecr.exercises","ecr.assessment"].map(|tag|ctx.data(|d|d.get_temp::<(egui::Rect,bool)>(egui::Id::new(("ecr-kind-hit",tag.to_string())))).unwrap());assert_eq!(boxes.iter().filter(|b|b.1).count(),1);assert!(!boxes[0].0.intersects(boxes[1].0));assert!(!boxes[1].0.intersects(boxes[2].0));}
}
#[test]
fn conversion_page_has_two_edge_controls_and_plus_minus_rows(){let(mut a,ctx)=app();let size=[1280.,900.];gandalfabet::math_tables::apply(&mut a.word.session,&gandalfabet::math_tables::Model::Conversion(Default::default())).unwrap();for _ in 0..4{frame(&mut a,&ctx,vec![],size);}for(left,add)in[(true,false),(true,true),(false,false),(false,true)]{let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("conversion-page-edge",left,add)))).unwrap();assert!(ctx.content_rect().contains_rect(r));click_at(&mut a,&ctx,r.center(),size);for _ in 0..3{frame(&mut a,&ctx,vec![],size);}}
 let before=a.word.session.doc.clone();for id in ["conversion-add-row-rect","conversion-remove-row-rect"]{let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(id))).unwrap();click_at(&mut a,&ctx,r.center(),size);for _ in 0..3{frame(&mut a,&ctx,vec![],size);}}let(_,gandalfabet::math_tables::Model::Conversion(c))=gandalfabet::math_tables::selected(&a.word.session).unwrap()else{panic!()};assert_eq!(c.units.len(),7);assert_eq!(c.values.len(),gandalfabet::math_tables::Conversion::default().values.len());let _=before;
}
#[test]
fn timeline_page_handles_resize_and_move_with_mouse(){let(mut a,ctx)=app();let size=[1280.,900.];gandalfabet::timeline::apply(&mut a.word.session,&Default::default()).unwrap();let before=a.word.session.doc.clone();for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let corner=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("scratch-resize-corner",3usize)))).unwrap().center();workshop_drag(&mut a,&ctx,corner,corner-egui::vec2(80.,35.),size);assert!(gandalfabet::visual_objects::selected(&a.word.session).unwrap().1.width_cm<16.);a.word.session.undo();assert_eq!(a.word.session.doc,before);for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let start=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("scratch-page-move-rect"))).unwrap().center();workshop_drag(&mut a,&ctx,start,start+egui::vec2(30.,35.),size);let(pos,_)=gandalfabet::visual_objects::selected(&a.word.session).unwrap();assert!(matches!(a.word.session.doc.para_at(&pos).unwrap().object_at(pos.off),Some(wordcraft_doc::InlineObject::Graphic{float,..})if float.wrap!=wordcraft_doc::para::Wrap::Inline));a.word.session.undo();assert_eq!(a.word.session.doc,before);}

#[test]
fn image_leaves_cell_by_button_or_frame_drag_without_deleting_the_table(){let(mut a,ctx)=app();let size=[1280.,900.];let dir=tempfile::tempdir().unwrap();let file=dir.path().join("carte.png");image::RgbaImage::from_pixel(200,100,image::Rgba([220,235,250,255])).save(&file).unwrap();let index=a.word.session.doc.body.len();a.word.session.doc.body.push(std::sync::Arc::new(wordcraft_doc::Block::Table(wordcraft_doc::Table::new(2,2,400.))));a.word.session.sel=Selection::caret(wordcraft_doc::Pos{story:wordcraft_doc::StoryRef::Body,path:wordcraft_doc::Path(vec![index as u32,0,0,0]),off:0});a.command("insert.picture",json!({"path":file.to_string_lossy(),"width":140.}));let before=a.word.session.doc.clone();for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("image-detach-rect"))).unwrap();click_at(&mut a,&ctx,r.center(),size);assert_eq!(gandalfabet::visual_objects::selected(&a.word.session).unwrap().0.path.0.len(),1);a.word.session.undo();assert_eq!(a.word.session.doc,before);for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("scratch-page-move-rect"))).unwrap();let start=egui::pos2(r.left()+35.,r.center().y);workshop_drag(&mut a,&ctx,start,start+egui::vec2(220.,80.),size);assert_eq!(gandalfabet::visual_objects::selected(&a.word.session).unwrap().0.path.0.len(),1);a.word.session.undo();assert_eq!(a.word.session.doc,before);}

#[test]
fn drawing_button_traces_directly_on_page_without_a_dialog_or_text_replacement(){let(mut a,ctx)=app();let size=[1280.,900.];let before=a.word.session.doc.clone();for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("drawing-button-rect"))).unwrap();click_at(&mut a,&ctx,r.center(),size);for _ in 0..5{frame(&mut a,&ctx,vec![],size);}assert!(a.draw.active&&a.dialog.is_none());assert_eq!(a.word.session.doc,before);let area=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("drawing-page-area",0usize)))).unwrap();let start=area.min+egui::vec2(60.,60.);let end=start+egui::vec2(120.,70.);let output=frame(&mut a,&ctx,vec![egui::Event::PointerMoved(start)],size);assert_eq!(output.platform_output.cursor_icon,egui::CursorIcon::Crosshair);workshop_drag(&mut a,&ctx,start,end,size);let mut count=0;a.word.session.doc.objects_in_reading_order(&mut|o|{if gandalfabet::drawing::model(o).is_some(){count+=1;}});assert_eq!(count,1);assert!(a.dialog.is_none());let drawn=a.word.session.doc.clone();frame(&mut a,&ctx,vec![egui::Event::Text("texte parasite".into())],size);assert_eq!(a.word.session.doc,drawn);a.word.session.undo();assert_eq!(a.word.session.doc,before);}
#[test]
fn direct_drawing_selects_moves_and_undoes_one_gesture(){let(mut a,ctx)=app();let size=[1280.,900.];let pos=gandalfabet::drawing::draw_on_page(&mut a.word.session,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Rectangle,points:vec![[100.,180.],[210.,260.]],style:Default::default()},0).unwrap();a.draw.toggle(&a.word.session,a.active_id);for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let paper=a.word.canvas.page_rects[0];let start=paper.min+egui::vec2(100.,215.)*a.word.canvas.scale;let before=a.word.session.doc.clone();workshop_drag(&mut a,&ctx,start,start+egui::vec2(45.,35.),size);assert_ne!(a.word.session.doc,before);assert!(gandalfabet::drawing::model(a.word.session.doc.para_at(&pos).unwrap().object_at(pos.off).unwrap()).is_some());a.word.session.undo();assert_eq!(a.word.session.doc,before);}
#[test]
fn drawing_thickness_dropdown_and_escape_are_nondestructive(){let(mut a,ctx)=app();let size=[800.,580.];let before=a.word.session.doc.clone();a.draw.toggle(&a.word.session,a.active_id);for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("drawing-thickness-menu"))).unwrap();assert!(ctx.content_rect().contains_rect(r));click_at(&mut a,&ctx,r.center(),size);for _ in 0..3{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("drawing-thickness-option",60u32)))).unwrap();click_at(&mut a,&ctx,r.center(),size);assert_eq!(a.word.session.doc,before);frame(&mut a,&ctx,vec![egui::Event::Key{key:egui::Key::Escape,physical_key:None,pressed:true,repeat:false,modifiers:Default::default()}],size);assert!(!a.draw.active);assert_eq!(a.word.session.doc,before);}

#[test]
fn direct_drawing_corner_resizes_and_undoes_without_replacing_text(){let(mut a,ctx)=app();let size=[1280.,900.];let pos=gandalfabet::drawing::draw_on_page(&mut a.word.session,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Ellipse,points:vec![[100.,180.],[210.,260.]],style:Default::default()},0).unwrap();a.draw.toggle(&a.word.session,a.active_id);for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let handle=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("drawing-resize-handle"))).unwrap();let before=a.word.session.doc.clone();let width=gandalfabet::drawing::model(a.word.session.doc.para_at(&pos).unwrap().object_at(pos.off).unwrap()).unwrap().width_cm;workshop_drag(&mut a,&ctx,handle.center(),handle.center()+egui::vec2(65.,40.),size);let changed=gandalfabet::drawing::model(a.word.session.doc.para_at(&pos).unwrap().object_at(pos.off).unwrap()).unwrap();assert!(changed.width_cm>width);a.word.session.undo();assert_eq!(a.word.session.doc,before);}
#[test]
fn drawing_mode_keeps_mouse_wheel_scrolling_available(){let(mut a,ctx)=app();let size=[1280.,900.];a.word.session.run("text.insert",&json!({"text":"Une ligne de cours avec des mots.\n".repeat(100)})).unwrap();a.draw.toggle(&a.word.session,a.active_id);a.word.canvas.scroll_to_caret=false;for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let viewport=a.word.canvas.canvas_rect.unwrap();let pointer=viewport.center();frame(&mut a,&ctx,vec![egui::Event::PointerMoved(pointer)],size);let old=a.word.canvas.page_rects[0].top();frame(&mut a,&ctx,vec![egui::Event::MouseWheel{unit:egui::MouseWheelUnit::Point,delta:egui::vec2(0.,-90.),modifiers:Default::default(),phase:egui::TouchPhase::Move}],size);for _ in 0..8{frame(&mut a,&ctx,vec![],size);}assert!(a.word.canvas.page_rects[0].top()<old-1.);}

#[test]
fn drawing_click_switches_the_shared_toolbar_to_the_clicked_shape(){
 let(mut a,ctx)=app();let size=[1280.,900.];
 let first=gandalfabet::drawing::draw_on_page(&mut a.word.session,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Ellipse,points:vec![[100.,180.],[230.,260.]],style:Default::default()},0).unwrap();
 gandalfabet::drawing::draw_on_page(&mut a.word.session,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Rectangle,points:vec![[330.,180.],[440.,260.]],style:Default::default()},0).unwrap();
 let first=wordcraft_doc::Pos{off:first.off+3,..first};
 a.draw.toggle(&a.word.session,a.active_id);for _ in 0..6{frame(&mut a,&ctx,vec![],size);}
 let before=a.word.session.doc.clone();let p=a.word.canvas.page_rects[0].min+egui::vec2(165.,220.)*a.word.canvas.scale;click_at(&mut a,&ctx,p,size);for _ in 0..3{frame(&mut a,&ctx,vec![],size);}
 assert_eq!(a.word.session.sel.anchor.path,first.path);assert_eq!(a.word.session.sel.focus.path,first.path);assert_eq!(a.word.session.sel.anchor.off.min(a.word.session.sel.focus.off),first.off);assert_eq!(a.word.session.sel.anchor.off.max(a.word.session.sel.focus.off),first.off+3);assert_eq!(a.word.session.doc,before);
 let trash=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("selected-box-trash-rect"))).unwrap();click_at(&mut a,&ctx,trash.center(),size);
 let mut count=0;a.word.session.doc.objects_in_reading_order(&mut|o|{if gandalfabet::drawing::model(o).is_some(){count+=1;}});assert_eq!(count,1);a.word.session.undo();assert_eq!(a.word.session.doc,before);
}

#[test]
fn double_click_opens_the_editor_of_each_inserted_visual(){
 for family in 0..4{let(mut a,ctx)=app();let size=[1280.,900.];match family{0=>gandalfabet::scratch::apply(&mut a.word.session,&Default::default()).unwrap(),1=>gandalfabet::timeline::apply(&mut a.word.session,&Default::default()).unwrap(),2=>gandalfabet::geometry::apply(&mut a.word.session,&Default::default()).unwrap(),_=>gandalfabet::charts::apply(&mut a.word.session,&gandalfabet::charts::Model{labels:"A;B".into(),values:"1;2".into(),line:false,options:Default::default()}).unwrap()};for _ in 0..7{frame(&mut a,&ctx,vec![],size);}let p=a.word.session.sel.anchor.clone();let layout=a.word.session.layout();let rect=layout.pages[0].items.iter().find_map(|i|match i{wordcraft_engine::layout::Placed::Graphic{path,off,rect,..}|wordcraft_engine::layout::Placed::Object{path,off,rect,..}if *path==p.path&&*off==p.off=>Some(*rect),_=>None}).unwrap();let point=a.word.canvas.page_rects[0].min+egui::vec2(rect.x+rect.w/2.,rect.y+rect.h/2.)*a.word.canvas.scale;let before=a.word.session.doc.clone();click_at(&mut a,&ctx,point,size);click_at(&mut a,&ctx,point,size);frame(&mut a,&ctx,vec![],size);assert!(a.dialog.is_some(),"family {family}");assert_eq!(a.word.session.doc,before);}
}
#[test]
fn line_endpoints_change_the_line_once_and_undo_preserves_text(){
 let(mut a,ctx)=app();let size=[1280.,900.];let at=gandalfabet::drawing::draw_on_page(&mut a.word.session,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Line,points:vec![[100.,190.],[270.,260.]],style:Default::default()},0).unwrap();a.draw.toggle(&a.word.session,a.active_id);for _ in 0..7{frame(&mut a,&ctx,vec![],size);}assert!(a.word.canvas.hide_native_object_frame);let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("path-endpoint-rect",0usize,1usize)))).unwrap();let before=a.word.session.doc.clone();workshop_drag(&mut a,&ctx,r.center(),r.center()+egui::vec2(35.,-25.),size);assert_ne!(a.word.session.doc,before);let m=gandalfabet::drawing::model(a.word.session.doc.para_at(&at).unwrap().object_at(at.off).unwrap()).unwrap();assert_eq!(m.elements[0].shape,gandalfabet::drawing::Shape::Line);a.word.session.undo();assert_eq!(a.word.session.doc,before);
 a.draw.active=false;for _ in 0..3{frame(&mut a,&ctx,vec![],size);}let blank=a.word.canvas.page_rects[0].min+egui::vec2(400.,400.)*a.word.canvas.scale;click_at(&mut a,&ctx,blank,size);frame(&mut a,&ctx,vec![],size);assert!(a.word.session.sel.is_collapsed());assert!(!a.word.canvas.hide_native_object_frame);
}
#[test]
fn proportion_column_separator_changes_width_without_solving_or_applying(){
 let(mut a,ctx)=app();let size=[1280.,900.];a.dialog=Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(Default::default())));for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("proportion-width-handle",0usize)))).unwrap();let before=a.word.session.doc.clone();workshop_drag(&mut a,&ctx,r.center(),r.center()+egui::vec2(25.,0.),size);let Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)))=&a.dialog else{panic!()};let w=p.column_widths();assert!(w[0]>w[1]);assert!(p.values.iter().flatten().all(|v|v.is_empty()));assert_eq!(a.word.session.doc,before);
}

#[test]
fn dys_next_arrow_reaches_hidden_tools_without_changing_course(){
 let(mut a,ctx)=app();let size=[800.,580.];a.dys.toolbar=true;let before=a.word.session.doc.clone();for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("dys-scroll-next"))).unwrap();assert!(ctx.content_rect().contains_rect(r));for _ in 0..3{click_at(&mut a,&ctx,r.center(),size);for _ in 0..3{frame(&mut a,&ctx,vec![],size);}}let offset=ctx.data(|d|d.get_temp::<f32>(egui::Id::new("dys-quick-scroll-position"))).unwrap();assert!(offset>300.);let last=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new(("dys-tool",11usize)))).unwrap();assert!(ctx.content_rect().contains_rect(last));assert!(a.word.session.doc==before);
}

#[test]
fn school_fraction_mouse_changes_draft_and_escape_keeps_the_course(){let(mut a,ctx)=app();let size=[800.,580.];let before=a.word.session.doc.clone();a.dialog=Some(dialogs::Dialog::SchoolFigure(gandalfabet::school_figures::Model::new(gandalfabet::school_figures::Kind::FractionBar)));for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("school-preview"))).unwrap();click_at(&mut a,&ctx,r.min+egui::vec2(r.width()*0.7,r.height()*0.45),size);let Some(dialogs::Dialog::SchoolFigure(m))=&a.dialog else{panic!("atelier fermé")};assert!(m.filled>3);assert!(a.word.session.doc==before);frame(&mut a,&ctx,vec![key(Key::Escape,Modifiers::default())],size);assert!(a.dialog.is_none());assert!(a.word.session.doc==before);}
#[test]
fn page_paper_selection_is_cancelled_without_editing(){let(mut a,ctx)=app();let size=[800.,580.];let before=a.word.session.doc.clone();a.dialog=Some(dialogs::Dialog::Page{margin:18.,line:1.,spacing:0.});ctx.data_mut(|d|d.insert_temp(egui::Id::new("page-paper-choice"),1usize));for _ in 0..3{frame(&mut a,&ctx,vec![],size);}frame(&mut a,&ctx,vec![key(Key::Escape,Modifiers::default())],size);assert!(a.dialog.is_none());assert!(a.word.session.doc==before);assert!(ctx.data(|d|d.get_temp::<usize>(egui::Id::new("page-paper-choice"))).is_none());}

#[test]
fn interface_contrast_and_scale_never_reformat_the_document(){let(mut a,ctx)=app();let before=a.word.session.doc.clone();a.prefs.high_contrast=true;a.prefs.interface_scale=125;for _ in 0..4{frame(&mut a,&ctx,vec![],[1280.,900.]);}assert!((ctx.zoom_factor()-1.25).abs()<0.001);assert!(a.word.session.doc==before);assert_eq!(ctx.style_of(egui::Theme::Light).visuals.override_text_color,Some(Color32::BLACK));}

#[test]
fn medium_ribbon_uses_a_menu_instead_of_scrolling_and_science_formats_work(){let(mut a,ctx)=app();let before=a.word.session.doc.clone();let size=[1280.,720.];for _ in 0..5{frame(&mut a,&ctx,vec![],size);}let r=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("paragraph-overflow-menu"))).unwrap();assert!(ctx.content_rect().contains_rect(r));assert!(a.word.session.doc==before);a.subject_action(52,&ctx);let state=a.word.session.run("format.state",&json!({})).unwrap();assert_eq!(state.get("superscript").and_then(|v|v.as_bool()),Some(true));a.subject_action(53,&ctx);let state=a.word.session.run("format.state",&json!({})).unwrap();assert_eq!(state.get("subscript").and_then(|v|v.as_bool()),Some(true));}

#[test]
fn adaptive_overflow_keeps_every_control_that_fits_visible(){
 let(mut a,ctx)=app();let before=a.word.session.doc.clone();let mut previous=0usize;
 for width in [1050.,1280.,1600.,1920.] {
  for _ in 0..5 {frame(&mut a,&ctx,vec![],[width,900.]);}
  let count=ctx.data(|d|d.get_temp::<usize>(egui::Id::new("paragraph-visible-count"))).unwrap();
  assert!(count>=previous,"{width}: {count} < {previous}");
  if width==1280. {assert!(count>=2,"The unused space must contain visible paragraph controls: {count}");}
  previous=count;
 }
 assert_eq!(previous,8);assert!(a.word.session.doc==before);
}

#[test]
fn graphic_rotation_preserves_the_object_and_can_be_undone() {
    let (mut app, _) = app();
    let session = &mut app.word.session;
    gandalfabet::scratch::apply(session, &gandalfabet::scratch::Script::default()).unwrap();
    let (pos, _) = gandalfabet::scratch::selected(session).unwrap();
    let original = session.doc.clone();
    let target = gandalfabet::manipulation::Target::Object(pos.clone());

    gandalfabet::manipulation::rotate(session, &target, -15.).unwrap();

    let object = session.doc.para_at(&pos).unwrap().object_at(pos.off).unwrap();
    assert_eq!(object.frame().unwrap().2.spin().deg, 345.);
    assert!(gandalfabet::scratch::selected(session).is_some());
    session.undo();
    assert_eq!(session.doc, original);
}

#[test]
fn graphic_rotation_handle_drags_and_keeps_a_single_frame() {
    let (mut app, ctx) = app();
    let size = [1280., 900.];
    gandalfabet::scratch::apply(&mut app.word.session, &gandalfabet::scratch::Script::default()).unwrap();
    let (pos, _) = gandalfabet::scratch::selected(&app.word.session).unwrap();
    for _ in 0..6 { frame(&mut app, &ctx, vec![], size); }
    assert!(app.word.canvas.hide_native_object_frame);
    let handle = ctx.data(|data| data.get_temp::<egui::Rect>(egui::Id::new("object-rotate-rect"))).unwrap();
    let before = app.word.session.doc.clone();
    workshop_drag(&mut app, &ctx, handle.center(), handle.center() + egui::vec2(35., 80.), size);
    let spin = app.word.session.doc.para_at(&pos).unwrap().object_at(pos.off).unwrap().frame().unwrap().2.spin();
    assert!(spin.deg > 5. && spin.deg < 90., "{spin:?}");
    app.word.session.undo();
    assert_eq!(app.word.session.doc, before);
}
