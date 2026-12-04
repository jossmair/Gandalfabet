//! Local image selection and recognition. Drafts never mutate the image/document.
use super::*;
use std::sync::{Arc,mpsc::{self,Receiver,Sender}};
use gandalfabet::ocr;
enum Output{Preview(Result<(Arc<[u8]>,[u32;2]),String>),Text(Result<ocr::Recognition,String>)}
pub(super) struct Draft{
 id:u64,bytes:Arc<Vec<u8>>,preview:Option<Arc<[u8]>>,dimensions:[u32;2],pub crop:Option<[u32;4]>,
 rx:Receiver<Output>,tx:Sender<Output>,busy:bool,error:String,pub text:String,
 lines:Vec<ocr::Line>,selected:Option<usize>,at:wordcraft_doc::Pos,
}
#[cfg(test)]
mod tests{
 use super::*;use super::super::tests::{app,frame,click_at,workshop_drag};
 use super::super::dialogs::Dialog;
 fn prepared()->(App,egui::Context,tempfile::TempDir){
  let(mut a,ctx)=app();let dir=tempfile::tempdir().unwrap();let path=dir.path().join("image.png");image::RgbaImage::from_pixel(800,400,image::Rgba([255,255,255,255])).save(&path).unwrap();
  a.command("insert.picture",json!({"path":path.to_string_lossy(),"width":300.}));a.recognize(&ctx);
  for _ in 0..300{frame(&mut a,&ctx,vec![],[1280.,900.]);if matches!(&a.dialog,Some(Dialog::OcrImage(d))if !d.busy){break;}std::thread::sleep(Duration::from_millis(10));}
  assert!(matches!(&a.dialog,Some(Dialog::OcrImage(d))if d.preview.is_some()));for _ in 0..5{frame(&mut a,&ctx,vec![],[1280.,900.]);}(a,ctx,dir)
 }
 #[test]
 fn crop_drag_selects_original_pixels_and_escape_leaves_the_image_unchanged(){let(mut a,ctx,_dir)=prepared();let before=a.word.session.doc.clone();let rect=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("ocr-image-rect"))).unwrap();workshop_drag(&mut a,&ctx,rect.min+rect.size()*0.25,rect.min+rect.size()*0.75,[1280.,900.]);let Some(Dialog::OcrImage(d))=&a.dialog else{panic!()};let crop=d.crop.unwrap();for(value,expected)in crop.into_iter().zip([200i32,100,400,200]){assert!((value as i32-expected).abs()<=2,"{crop:?} expected {expected}");}
  frame(&mut a,&ctx,vec![egui::Event::Key{key:egui::Key::Escape,physical_key:None,pressed:true,repeat:false,modifiers:Default::default()}],[1280.,900.]);assert!(a.dialog.is_none());assert_eq!(a.word.session.doc,before);
 }
 #[test]
 fn corrected_text_inserts_after_the_image_and_undo_restores_the_document(){let(mut a,ctx,_dir)=prepared();let before=a.word.session.doc.clone();if let Some(Dialog::OcrImage(d))=&mut a.dialog{d.text="Texte relu et corrigé".into();d.lines=vec![ocr::Line{text:"Texte brut".into(),rect:[100.,80.,400.,140.]}];}
  for _ in 0..3{frame(&mut a,&ctx,vec![],[1280.,900.]);}let image=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("ocr-image-rect"))).unwrap();click_at(&mut a,&ctx,image.min+egui::vec2(image.width()*0.3,image.height()*0.275),[1280.,900.]);assert!(matches!(&a.dialog,Some(Dialog::OcrImage(d))if d.selected==Some(0)));
  let button=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("ocr-insert-rect"))).unwrap();click_at(&mut a,&ctx,button.center(),[1280.,900.]);assert!(a.dialog.is_none());assert!(a.word.session.doc.plain_text(wordcraft_doc::StoryRef::Body).contains("Texte relu et corrigé"));assert_eq!(a.word.session.doc.media,before.media);a.word.session.undo();assert_eq!(a.word.session.doc,before);
 }
 #[test]
 fn ocr_window_footer_fits_school_screens(){let(mut a,ctx,_dir)=prepared();for size in [[800.,580.],[560.,560.]]{for _ in 0..4{frame(&mut a,&ctx,vec![],size);}let button=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("ocr-recognize-rect"))).unwrap();assert!(ctx.content_rect().contains_rect(button),"{size:?} {button:?}");}}
 #[test]
 fn preview_and_correction_stay_in_separate_columns(){let(mut a,ctx,_dir)=prepared();for _ in 0..5{frame(&mut a,&ctx,vec![],[1280.,900.]);}let image=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("ocr-image-rect"))).unwrap();let text=ctx.data(|d|d.get_temp::<egui::Rect>(egui::Id::new("ocr-text-rect"))).unwrap();assert!(image.right()<=text.left());assert!(ctx.content_rect().contains_rect(text));}
 #[test]
 fn original_boxes_include_crop_origin_and_resize_scale(){assert_eq!(ocr::original_rect([10.,20.,30.,40.],[100.,200.],[2.,3.]),[120.,260.,160.,320.]);}
}
fn preview(bytes:&[u8])->Result<(Arc<[u8]>,[u32;2]),String>{
 if bytes.len()>20*1024*1024{return Err("Image trop volumineuse (20 Mo maximum).".into());}
 let mut reader=image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|e|e.to_string())?;
 let mut limits=image::Limits::default();limits.max_image_width=Some(16000);limits.max_image_height=Some(16000);limits.max_alloc=Some(128*1024*1024);reader.limits(limits);
 let img=reader.decode().map_err(|e|e.to_string())?;let dim=[img.width(),img.height()];
 let mut out=std::io::Cursor::new(Vec::new());img.thumbnail(1600,1600).write_to(&mut out,image::ImageFormat::Png).map_err(|e|e.to_string())?;Ok((out.into_inner().into(),dim))
}
impl Draft{
 pub fn new(bytes:Arc<Vec<u8>>,at:wordcraft_doc::Pos,ctx:&egui::Context)->Self{
  let(tx,rx)=mpsc::channel();let job=bytes.clone();let send=tx.clone();let context=ctx.clone();
  std::thread::spawn(move||{let result=std::panic::catch_unwind(||preview(&job)).unwrap_or_else(|_|Err("Impossible de préparer cette image.".into()));let _=send.send(Output::Preview(result));context.request_repaint();});
  static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
  Self{id:NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed),bytes,preview:None,dimensions:[1,1],crop:None,rx,tx,busy:true,error:String::new(),text:String::new(),lines:Vec::new(),selected:None,at}
 }
 pub(super) fn qa_ready(&self)->bool{!self.busy&&(!self.text.is_empty()||!self.error.is_empty())}
 fn poll(&mut self){while let Ok(event)=self.rx.try_recv(){self.busy=false;match event{
  Output::Preview(Ok((data,dim)))=>{self.preview=Some(data);self.dimensions=dim;},Output::Text(Ok(r))=>{self.text=r.text;self.lines=r.lines;self.selected=None;self.error=if self.lines.is_empty(){"Aucun texte reconnu dans cette zone. Essaie une autre zone ou une image plus nette.".into()}else{String::new()};},Output::Preview(Err(e))|Output::Text(Err(e))=>self.error=e,
 }}}
 fn start(&mut self,ctx:&egui::Context){if self.busy||self.preview.is_none(){return;}self.busy=true;self.error.clear();let data=self.bytes.clone();let crop=self.crop;let tx=self.tx.clone();let ctx=ctx.clone();std::thread::spawn(move||{let result=std::panic::catch_unwind(||ocr::recognize(&data,crop)).unwrap_or_else(|_|Err("La reconnaissance s’est interrompue. L’image reste intacte.".into()));let _=tx.send(Output::Text(result));ctx.request_repaint();});}
 fn image(&mut self,ui:&mut egui::Ui,height:f32){
  let Some(bytes)=&self.preview else{ui.label("Préparation de l’image…");return;};
  let size=egui::vec2(self.dimensions[0]as f32,self.dimensions[1]as f32);let factor=(ui.available_width()/size.x).min(height/size.y).max(0.001);let size=size*factor;
  let(rect,hit)=ui.allocate_exact_size(size,egui::Sense::click_and_drag());
  egui::Image::from_bytes(format!("bytes://ocr-selected-image/{}",self.id),bytes.clone()).paint_at(ui,rect);
  ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("ocr-image-rect"),rect));
  if hit.hovered(){ui.ctx().set_cursor_icon(if self.busy{egui::CursorIcon::Wait}else{egui::CursorIcon::Crosshair});}
  for(i,line)in self.lines.iter().enumerate(){let r=egui::Rect::from_min_max(rect.min+egui::vec2(line.rect[0],line.rect[1])*factor,rect.min+egui::vec2(line.rect[2],line.rect[3])*factor).intersect(rect);if r.is_positive(){ui.painter().rect_stroke(r,2.,egui::Stroke::new(if self.selected==Some(i){2.5}else{1.},BLUE),egui::StrokeKind::Inside);if hit.clicked()&&hit.interact_pointer_pos().is_some_and(|p|r.contains(p)){self.selected=Some(i);}}}
  let key=ui.id().with("ocr-drag-start");if !self.busy&&hit.drag_started(){if let Some(pos)=ui.input(|i|i.pointer.press_origin()){ui.ctx().data_mut(|d|d.insert_temp(key,pos));}}
  if !self.busy&&(hit.dragged()||hit.drag_stopped()){if let(Some(start),Some(end))=(ui.ctx().data(|d|d.get_temp::<egui::Pos2>(key)),hit.interact_pointer_pos()){
    let selection=egui::Rect::from_two_pos(start,end).intersect(rect);ui.painter().rect_filled(selection,0.,BLUE.gamma_multiply(0.12));ui.painter().rect_stroke(selection,0.,egui::Stroke::new(2.,BLUE),egui::StrokeKind::Inside);
    if hit.drag_stopped(){if selection.width()>=4.&&selection.height()>=4.{self.crop=Some(crop_rect(selection,rect,self.dimensions));self.lines.clear();self.selected=None;}ui.ctx().data_mut(|d|d.remove::<egui::Pos2>(key));}
  }}
  if let Some([x,y,w,h])=self.crop{let r=egui::Rect::from_min_size(rect.min+egui::vec2(x as f32,y as f32)*factor,egui::vec2(w as f32,h as f32)*factor);ui.painter().rect_stroke(r,0.,egui::Stroke::new(2.,Color32::from_rgb(0,118,93)),egui::StrokeKind::Inside);}
 }
 fn result(&mut self,ui:&mut egui::Ui){
  ui.label(RichText::new("Texte reconnu · à relire").strong());
  let editor=ui.add_enabled(!self.busy,egui::TextEdit::multiline(&mut self.text).desired_width(ui.available_width()).desired_rows(7).hint_text("Le texte reconnu apparaîtra ici. Tu pourras le corriger."));
  ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("ocr-text-rect"),editor.rect));
  ui.collapsing(format!("{} zones reconnues",self.lines.len()),|ui|{for(i,line)in self.lines.iter().enumerate(){if ui.selectable_label(self.selected==Some(i),&line.text).clicked(){self.selected=Some(i);}}});
  if ui.add_enabled(!self.text.is_empty(),egui::Button::new("Copier le texte")).clicked(){ui.ctx().copy_text(self.text.clone());}
 }
}
pub(super) fn crop_rect(selection:egui::Rect,image:egui::Rect,dimensions:[u32;2])->[u32;4]{
 let r=selection.intersect(image);let scale=egui::vec2(dimensions[0]as f32/image.width(),dimensions[1]as f32/image.height());
 let x=((r.left()-image.left())*scale.x).floor().clamp(0.,dimensions[0].saturating_sub(1)as f32)as u32;let y=((r.top()-image.top())*scale.y).floor().clamp(0.,dimensions[1].saturating_sub(1)as f32)as u32;
 let right=((r.right()-image.left())*scale.x).ceil().clamp(x as f32+1.,dimensions[0]as f32)as u32;let bottom=((r.bottom()-image.top())*scale.y).ceil().clamp(y as f32+1.,dimensions[1]as f32)as u32;[x,y,right-x,bottom-y]
}
impl App{
 pub(super) fn ocr_dialog(&mut self,ctx:&egui::Context,draft:&mut Draft)->bool{
  draft.poll();let mut close=false;let mut insert=false;let mut recognize=false;
  if std::env::var("GANDALFABET_QA_DIALOG").as_deref()==Ok("ocr-result")&&!draft.busy&&draft.preview.is_some()&&draft.text.is_empty()&&draft.error.is_empty(){draft.start(ctx);}
  let response=egui::Modal::new(egui::Id::new("ocr-image-dialog")).backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(16.).inner_margin(18.)).show(ctx,|ui|{
    ui.set_width((ctx.content_rect().width()-80.).clamp(260.,940.));
    ui.horizontal(|ui|{ui.label(RichText::new("Reconnaître le texte").size(19.).strong());ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer",false).clicked();});});
    ui.label(RichText::new("Glisse sur l’image pour choisir une zone. Les cadres bleus montrent le texte reconnu.").size(12.).color(ribbon::MUTED));
    ui.horizontal_wrapped(|ui|{if ui.add_enabled(!draft.busy,egui::Button::new("Toute l’image").selected(draft.crop.is_none())).clicked(){draft.crop=None;draft.lines.clear();}if draft.crop.is_some(){ui.label("Zone sélectionnée");}if draft.busy{ui.label("Analyse en cours…");}});
    let body=egui::ScrollArea::vertical().id_salt("ocr-body").max_height((ctx.content_rect().height()-235.).max(100.)).show(ui,|ui|{
      if ui.available_width()>740.{let width=ui.available_width();ui.horizontal_top(|ui|{ui.allocate_ui_with_layout(egui::vec2(width*0.54,0.),egui::Layout::top_down(egui::Align::Min),|ui|draft.image(ui,(ctx.content_rect().height()-310.).clamp(140.,420.)));ui.allocate_ui_with_layout(egui::vec2(width*0.43,0.),egui::Layout::top_down(egui::Align::Min),|ui|draft.result(ui));});}
      else{draft.image(ui,(ctx.content_rect().height()*0.28).clamp(100.,230.));ui.separator();draft.result(ui);}
      if !draft.error.is_empty(){ui.colored_label(Color32::from_rgb(160,45,35),&draft.error);}
    });scroll_hint::paint(ui,body.inner_rect,body.content_size.y>body.inner_rect.height()+body.state.offset.y+1.);
    ui.separator();ui.horizontal_wrapped(|ui|{if ribbon::control(ui,"close","Fermer","Fermer cette fenêtre",false).clicked(){close=true;}let r=ribbon::action(ui,"ocr","Reconnaître",if draft.crop.is_some(){"Reconnaître le texte de la zone sélectionnée"}else{"Reconnaître le texte de toute l’image"},!draft.busy&&draft.preview.is_some());recognize=r.clicked();ctx.data_mut(|d|d.insert_temp(egui::Id::new("ocr-recognize-rect"),r.rect));let r=ribbon::primary(ui,"Insérer le texte",!draft.busy&&!draft.text.trim().is_empty());insert=r.clicked();ctx.data_mut(|d|d.insert_temp(egui::Id::new("ocr-insert-rect"),r.rect));});
  });
  if recognize{draft.start(ctx);}
  if insert{let valid=self.word.session.doc.para_at(&draft.at).and_then(|p|p.object_at(draft.at.off)).is_some_and(|o|matches!(o,wordcraft_doc::InlineObject::Image{media,..}if self.word.session.doc.media.get(media).is_some_and(|data|data.as_ref()==draft.bytes.as_ref())));
    if valid{self.word.session.sel=Selection::caret(wordcraft_doc::Pos{off:draft.at.off+'\u{fffc}'.len_utf8(),..draft.at.clone()});let result=self.word.session.run("text.insert",&json!({"text":format!("\n{}\n",draft.text)})).map(|_|()).map_err(|e|e.to_string());close=result.is_ok();self.message(result,"Texte inséré · Ctrl+Z pour annuler");}else{draft.error="L’image a changé. Ferme cette fenêtre et sélectionne à nouveau l’image.".into();}
  }close||response.should_close()
 }
}
