//! Customisable school worksheets with drag ordering and editable step cards.
use super::*;
use gandalfabet::college_tools as college;
impl App {
    pub(super) fn sheet_designer(&mut self, ctx: &egui::Context, id: &str) -> bool {
        let Some(tool) = college::get(id) else {
            return true;
        };
        let key = egui::Id::new(("worksheet-draft", id));
        let mut sheet = ctx
            .data(|d| d.get_temp::<college::Sheet>(key))
            .unwrap_or_else(|| college::Sheet::from_tool(tool));
        let mut close = false;
        let mut insert = false;
        let mut remove = None;
        let mut reorder = None;
        let drag_key = key.with("drag");
        let mut dragged = ctx.data(|d| d.get_temp::<usize>(drag_key));
        let mut rows = Vec::new();
        // Egui may render a second layout pass with the same click. Consume
        // structural edits once per frame so arrows cannot swap twice.
        let action_key=key.with("last-structural-frame");
        let frame=ctx.cumulative_frame_nr();
        let may_change=ctx.data(|d|d.get_temp::<u64>(action_key))!=Some(frame);
        let mut button_edit=false;

        let response=egui::Modal::new(egui::Id::new("college-sheet")).backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(18.).inner_margin(20.)).show(ctx,|ui|{
   ui.set_width((ctx.content_rect().width()-80.).clamp(260.,660.));
   ui.horizontal(|ui|{let badge=ui.allocate_space(egui::vec2(40.,40.)).1;ui.painter().rect_filled(badge,12.,Color32::from_rgb(236,243,255));glyph::paint(ui,tool.icon,badge.shrink(8.));ui.vertical(|ui|{ui.label(RichText::new("Ma fiche, à ma façon").size(22.).strong());ui.label(RichText::new(tool.help).size(12.).color(ribbon::MUTED));});ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer",false).clicked();});});
   egui::ScrollArea::vertical().id_salt("worksheet-fields").auto_shrink([false,false]).max_height((ctx.content_rect().height()-230.).max(100.)).show(ui,|ui|{
    ui.add(egui::TextEdit::singleline(&mut sheet.title).hint_text("Titre de ma fiche").desired_width(ui.available_width()).font(egui::FontId::proportional(18.)).margin(egui::vec2(12.,10.)).char_limit(100));
    ui.label(RichText::new("Glisse les étapes pour les ranger. Clique dans les champs pour les modifier.").size(12.).color(ribbon::MUTED));
    if id=="verbes-anglais"{egui::CollapsingHeader::new("Les 18 verbes de la liste").default_open(true).show(ui,|ui|{egui::Grid::new("irregular-preview").striped(true).spacing(egui::vec2(15.,5.)).show(ui,|ui|{for row in college::IRREGULAR{for value in row{ui.label(value);}ui.end_row();}});});}
    let field_count=sheet.fields.len();
    for (i,(title,hint)) in sheet.fields.iter_mut().enumerate(){
     let row=egui::Frame::new().fill(if dragged==Some(i){Color32::from_rgb(233,241,255)}else{Color32::from_rgb(247,249,253)}).stroke(egui::Stroke::new(1.,Color32::from_rgb(226,233,245))).corner_radius(12.).inner_margin(12.).show(ui,|ui|{
      ui.horizontal(|ui|{
       let grip=ribbon::drag_handle(ui,"Glisser pour déplacer cette étape");
       ctx.data_mut(|d|d.insert_temp(egui::Id::new(("worksheet-grip",i)),grip.rect));grip.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,format!("Déplacer l’étape {}",i+1)));
       if grip.drag_started(){dragged=Some(i);ctx.data_mut(|d|d.insert_temp(drag_key,i));}
       ui.label(RichText::new(format!("{:02}",i+1)).size(18.).strong().color(BLUE));
       let title_response=ui.add(egui::TextEdit::singleline(title).desired_width((ui.available_width()-144.).max(60.)).char_limit(120).hint_text("Titre de l’étape"));
       ctx.data_mut(|d|d.insert_temp(egui::Id::new(("worksheet-title",i)),title_response.rect));
       if ribbon::control(ui,"delete","","Enlever cette étape",false).clicked(){remove=Some(i);}
       let up=ribbon::action(ui,"edu-up","","Monter cette étape",i>0);
       ctx.data_mut(|d|d.insert_temp(egui::Id::new(("worksheet-move",i,false)),(up.rect,i>0)));
       if up.clicked(){reorder=Some((i,i-1));}
       let down=ribbon::action(ui,"edu-down","","Descendre cette étape",i+1<field_count);
       ctx.data_mut(|d|d.insert_temp(egui::Id::new(("worksheet-move",i,true)),(down.rect,i+1<field_count)));
       if down.clicked(){reorder=Some((i,i+1));}
      });
      let prompt=ui.add(egui::TextEdit::singleline(hint).hint_text("Consigne pour cette étape").desired_width(ui.available_width()).char_limit(250).margin(egui::vec2(10.,7.)));
      ctx.data_mut(|d|d.insert_temp(egui::Id::new(("worksheet-prompt",i)),prompt.rect));
     });rows.push(row.response.rect);
    }
    if let Some(from)=dragged {ctx.set_cursor_icon(egui::CursorIcon::Grabbing);if let Some(p)=ctx.pointer_hover_pos(){if let Some(to)=rows.iter().position(|r|r.contains(p)){let r=rows[to];ui.painter().line_segment([r.left_top(),r.right_top()],egui::Stroke::new(3.,BLUE));if ctx.input(|i|i.pointer.any_released()){reorder=Some((from,to));}}}if ctx.input(|i|!i.pointer.any_down()){ctx.data_mut(|d|d.remove::<usize>(drag_key));}}
    if !sheet.columns.is_empty(){egui::Frame::new().fill(Color32::from_rgb(239,245,255)).corner_radius(12.).inner_margin(12.).show(ui,|ui|{
     ui.horizontal(|ui|{ui.label(RichText::new("Mon tableau").strong());ui.label("Lignes");ui.add(egui::DragValue::new(&mut sheet.rows).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(2..=20));if ribbon::control(ui,"delete","","Enlever le tableau",false).clicked(){sheet.columns.clear();}});
     let mut delete=None;for(i,col)in sheet.columns.iter_mut().enumerate(){ui.horizontal(|ui|{ui.label(format!("{}.",i+1));ui.add(egui::TextEdit::singleline(col).char_limit(50).desired_width((ui.available_width()-50.).max(70.)));if ribbon::control(ui,"delete","","Retirer cette colonne",false).clicked(){delete=Some(i);}});}if let Some(i)=delete{sheet.columns.remove(i);}if sheet.columns.len()<8&&ribbon::control(ui,"edu-column-right-add","Colonne","Ajouter une colonne à droite",false).clicked(){sheet.columns.push("Nouvelle colonne".into());}
    });}
    if let Err(e)=sheet.validate(){ui.colored_label(Color32::from_rgb(170,50,35),e);}
   });
   ui.separator();ui.horizontal_wrapped(|ui|{if ribbon::action(ui,"edu-step-add","Étape","Ajouter une étape",sheet.fields.len()<12).clicked()&&may_change{button_edit=true;sheet.fields.push(("Nouvelle étape".into(),String::new()));}if sheet.columns.is_empty()&&ribbon::control(ui,"table","Tableau","Ajouter un tableau à la fiche",false).clicked()&&may_change{button_edit=true;sheet.columns=vec!["Élément".into(),"Réponse".into()];}if ribbon::control(ui,"edu-cancel","Annuler","Fermer sans appliquer",false).clicked(){close=true;}ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{let r=ribbon::primary(ui,"Insérer la fiche",sheet.validate().is_ok());ctx.data_mut(|d|d.insert_temp(egui::Id::new("worksheet-apply-rect"),r.rect));insert=r.clicked();});});
  });
        if !may_change {remove=None;reorder=None;}
        if button_edit||remove.is_some()||reorder.is_some(){ctx.data_mut(|d|d.insert_temp(action_key,frame));}
        if let Some(i) = remove {
            sheet.fields.remove(i);
        }
        if let Some((from, to)) = reorder {
            if from < sheet.fields.len() && to < sheet.fields.len() && from != to {
                let item = sheet.fields.remove(from);
                sheet.fields.insert(to, item);
            }
        }
        if insert {
            let result = college::insert_sheet(&mut self.word.session, id, &sheet);
            close = result.is_ok();
            self.message(
                result,
                "Fiche ajoutée · clique dans les espaces pour écrire",
            );
        }
        let done = close || response.should_close();
        ctx.data_mut(|d| {
            if done {
                d.remove::<college::Sheet>(key);
                d.remove::<usize>(drag_key);
            } else {
                d.insert_temp(key, sheet);
            }
        });
        done
    }
}
