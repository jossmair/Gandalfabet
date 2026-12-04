//! Small editors for editable teaching tables, with a document-rendered preview.
use super::*;
use gandalfabet::math_tables::{self, ColumnLink, Conversion, Model};

pub(super) const PALETTE:[(&str,[u8;3]);8]=[("Bleu",[40,99,206]),("Rouge",[185,47,76]),("Vert",[0,130,90]),("Violet",[144,44,176]),("Orange",[200,102,15]),("Turquoise",[0,116,140]),("Brun",[135,91,62]),("Encre",[30,49,73])];
pub(super) fn colour_palette(ui:&mut egui::Ui,id:impl std::hash::Hash+std::fmt::Debug,value:&mut [u8;3])->bool{
 let before=*value;let name=PALETTE.iter().find(|(_,c)|c==value).map(|(n,_)|*n).unwrap_or("Autre");
 let response=egui::ComboBox::from_id_salt(id).width(100.).selected_text(format!("     {name}")).show_ui(ui,|ui|{
  for(i,(name,c))in PALETTE.iter().enumerate(){let r=ui.selectable_label(*value==*c,format!("     {name}"));let swatch=egui::Rect::from_center_size(r.rect.left_center()+egui::vec2(10.,0.),egui::vec2(14.,14.));ui.painter().rect_filled(swatch,3.,Color32::from_rgb(c[0],c[1],c[2]));ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("math-colour-option",i)),r.rect));if r.clicked(){*value=*c;ui.close();}}
 }).response;
 ui.painter().rect_filled(egui::Rect::from_center_size(response.rect.left_center()+egui::vec2(12.,0.),egui::vec2(15.,15.)),3.,Color32::from_rgb(value[0],value[1],value[2]));
 ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("math-colour-dropdown-rect"),response.rect));
 response.on_hover_text("Huit couleurs pour la bulle et ses flèches");*value!=before
}

fn number(ui: &mut egui::Ui, label: &str, value: &mut usize, min: usize, max: usize) {
    ui.label(label);
    ui.add(egui::DragValue::new(value).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(min..=max));
}
fn dimensions(ui: &mut egui::Ui, width: &mut f32, height: &mut f32, font: &mut f32) {
    let mut cm = *width * 2.54 / 72.;
    ui.horizontal_wrapped(|ui| {
        let badge=ui.allocate_space(egui::vec2(20.,20.)).1;glyph::paint(ui,"edu-ruler",badge);
        ui.label("Largeur");
        if ui
            .add(
                egui::DragValue::new(&mut cm).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok())
                    .range(4. ..=38.)
                    .speed(0.1)
                    .suffix(" cm"),
            )
            .changed()
        {
            *width = cm * 72. / 2.54;
        }
        ui.label("Hauteur des cases");
        ui.add(egui::DragValue::new(height).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(24. ..=90.).suffix(" pt"));
        ui.label("Texte");
        ui.add(egui::DragValue::new(font).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(10. ..=26.).suffix(" pt"));
    });
}
pub(super) fn operation_editor(ui:&mut egui::Ui,id:impl std::hash::Hash+std::fmt::Debug,label:&mut String){
    ui.push_id(id,|ui|{
        let mut divide=label.trim_start().starts_with(['÷','/',':']);
        let mut value=label.trim().trim_start_matches(['×','÷','x','/',':',' ']).trim().replace('…',"");
        let before=divide;
        let response=egui::ComboBox::from_id_salt("operator").width(42.).selected_text(if divide{"÷"}else{"×"}).show_ui(ui,|ui|{for(d,text)in [(false,"×"),(true,"÷")]{let r=ui.selectable_value(&mut divide,d,text);ui.ctx().data_mut(|v|v.insert_temp(egui::Id::new(("proportion-operator-option",d)),r.rect));}}).response;
        ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("proportion-operator-rect"),response.rect));
        let input=ui.add(egui::TextEdit::singleline(&mut value).hint_text("nombre").desired_width(62.).char_limit(8));
        if input.changed()||before!=divide{*label=format!("{} {}",if divide{"÷"}else{"×"},if value.is_empty(){"…"}else{&value});}
    });
}
fn proportion(ui:&mut egui::Ui,p:&mut math_tables::Proportion){
    ui.response().on_hover_text("Remplis le tableau, puis relie les colonnes avec une bulle.");
    let old=p.values[0].len();let mut cols=old;
    ui.horizontal_wrapped(|ui|{
        ui.label("Colonnes");
        if ribbon::action(ui,"edu-column-right-remove","","Retirer la dernière colonne vide",old>2).on_hover_text("Retirer la dernière colonne vide").clicked(){cols-=1;}
        ui.label(old.to_string());
        if ribbon::action(ui,"edu-column-right-add","","Ajouter une colonne",old<12).on_hover_text("Ajouter une colonne").clicked(){cols+=1;}
        ui.separator();ui.menu_button("Bulle",|ui|{
        for divide in [false,true]{let symbol=if divide{"÷"}else{"×"};if ribbon::action(ui,if divide{"edu-divide"}else{"edu-multiply"},if divide{"Diviser"}else{"Multiplier"},if divide{"Diviser entre deux colonnes"}else{"Multiplier entre deux colonnes"},p.links.len()<6).on_hover_text(if divide{"Diviser entre deux colonnes"}else{"Multiplier entre deux colonnes"}).clicked(){p.links.push(ColumnLink::Operation{from:0,to:1,label:format!("{symbol} …")});ui.ctx().data_mut(|d|d.insert_temp(ui.id().with("selected-bubble"),p.links.len()-1));}}
        if ribbon::action(ui,"edu-sum","Somme","Additionner deux colonnes",p.links.len()<6&&old>=3).on_hover_text("Additionner deux colonnes pour en trouver une autre").clicked(){p.links.push(ColumnLink::Sum{first:0,second:1,to:2});}
        if ribbon::action(ui,"edu-subtract","Différence","Soustraire deux colonnes",p.links.len()<6&&old>=3).clicked(){p.links.push(ColumnLink::Difference{first:0,second:1,to:2});}
        let mut right=!p.row_operation.is_empty();if ribbon::control(ui,"edu-link-rows","Lignes","Relier la ligne du haut à celle du bas",right).clicked(){right=!right;p.row_operation=if right{"× …".into()}else{String::new()};}
        });
    });
    if cols!=old{
        let used=p.links.iter().any(|l|match l{ColumnLink::Operation{from,to,..}=>*from>=cols||*to>=cols,ColumnLink::Sum{first,second,to}|ColumnLink::Difference{first,second,to}=>*first>=cols||*second>=cols||*to>=cols});
        if cols<old&&(used||p.values.iter().any(|r|r[cols..].iter().any(|v|!v.is_empty()))){ui.colored_label(Color32::DARK_RED,"Vide cette colonne et retire ses bulles avant de l’enlever.");}else{for row in &mut p.values{row.resize(cols,String::new());}p.column_weights.clear();}
    }
    super::math_canvas::proportion(ui,p);
    if !p.row_operation.is_empty(){ui.horizontal(|ui|{ui.label("Entre les lignes");operation_editor(ui,"row-operation",&mut p.row_operation);let mut c=p.row_color.unwrap_or([40,99,206]);if colour_palette(ui,"row-colour",&mut c){p.row_color=Some(c);}if ribbon::control(ui,if p.row_reverse{"edu-up"}else{"edu-down"},"","Inverser le sens",false).on_hover_text("Inverser le sens").clicked(){p.row_reverse=!p.row_reverse;}});}
    ui.collapsing("Réglages",|ui|{
        let count=p.values[0].len();for(i,link)in p.links.iter_mut().enumerate(){let subtract=matches!(link,ColumnLink::Difference{..});ui.push_id(i,|ui|{ui.horizontal_wrapped(|ui|{match link{
            ColumnLink::Operation{from,to,label}=>{let(mut a,mut b)=(*from+1,*to+1);number(ui,"Départ",&mut a,1,count);number(ui,"Arrivée",&mut b,1,count);*from=a-1;*to=b-1;operation_editor(ui,"operation",label);},
            ColumnLink::Sum{first,second,to}|ColumnLink::Difference{first,second,to}=>{let(mut a,mut b,mut c)=(*first+1,*second+1,*to+1);number(ui,"Colonne",&mut a,1,count);number(ui,if subtract{"−"}else{"+"},&mut b,1,count);number(ui,"→",&mut c,1,count);*first=a-1;*second=b-1;*to=c-1;}
        }});});}dimensions(ui,&mut p.width,&mut p.row_height,&mut p.font_size);
    });
}

fn conversion(ui: &mut egui::Ui,c:&mut Conversion){
    let mut family=c.family.clone();let filled=c.values.iter().flatten().any(|v|!v.trim().is_empty());
    ui.horizontal_wrapped(|ui|{ui.label("Grandeur");ui.add_enabled_ui(!filled,|ui|{egui::ComboBox::from_id_salt("conversion-family").selected_text(&family).show_ui(ui,|ui|{for name in math_tables::FAMILIES{ui.selectable_value(&mut family,(*name).into(),*name);}});});});
    if family!=c.family{let rows=c.values.len();*c=Conversion::preset(&family);c.resize_rows(rows);}
    ui.label(RichText::new("Un chiffre par case · passage automatique à droite").size(12.).color(ribbon::MUTED));
    let mut error=None;
    ui.horizontal_wrapped(|ui|{
        if ribbon::action(ui,"edu-row-remove","","Retirer la dernière ligne vide",c.values.len()>1).clicked(){if c.values.last().is_some_and(|r|r.iter().all(|v|v.trim().is_empty())){c.resize_rows(c.values.len()-1);}else{error=Some("Vide la dernière ligne avant de l’enlever.".into());}}
        ui.label(format!("{} lignes à remplir",c.values.len()));if ribbon::action(ui,"edu-row-add","","Ajouter une ligne",c.values.len()<64).clicked(){c.resize_rows(c.values.len()+1);}
    });
    ui.horizontal(|ui|{
        for(left,label)in[(true,"À gauche"),(false,"À droite")]{
            egui::Frame::new().fill(Color32::from_rgb(246,249,255)).stroke(egui::Stroke::new(1.,Color32::from_rgb(224,233,247))).corner_radius(10.).inner_margin(6.).show(ui,|ui|{ui.horizontal(|ui|{ui.label(label);
                let plus=ribbon::action(ui,if left{"edu-column-left-add"}else{"edu-column-right-add"},"+",if left{"Ajouter une unité à gauche"}else{"Ajouter une unité à droite"},c.next_edge_unit(left).is_some()||c.family=="Personnalisé").on_hover_text(if left{"Ajouter une unité à gauche"}else{"Ajouter une unité à droite"});
                ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("conversion-edge",left,true)),plus.rect));
                if plus.clicked(){if let Err(e)=c.extend_edge(left){error=Some(e);}}
                let minus=ribbon::action(ui,if left{"edu-column-left-remove"}else{"edu-column-right-remove"},"−",if left{"Retirer une unité vide à gauche"}else{"Retirer une unité vide à droite"},c.can_remove_edge(left)).on_hover_text(if left{"Retirer l’unité vide de gauche"}else{"Retirer l’unité vide de droite"});
                ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("conversion-edge",left,false)),minus.rect));
                if minus.clicked(){let at=if left{0}else{c.units.len()-1};if let Err(e)=c.remove_unit(at){error=Some(e);}}
            });});
            if left{ui.add_space(12.);}
        }
    });
    if let Some(e)=error{ui.colored_label(Color32::DARK_RED,e);}
    if c.family=="Personnalisé"{ui.collapsing("Nommer les unités",|ui|{for unit in &mut c.units{ui.add(egui::TextEdit::singleline(&mut unit.label).char_limit(12).desired_width(100.));}});}
    ui.collapsing("Taille et présentation",|ui|dimensions(ui,&mut c.width,&mut c.row_height,&mut c.font_size));
}
fn preview(ui: &mut egui::Ui, model: &Model) {
    let mut small = model.clone();

    let signature = serde_json::to_string(&small).unwrap_or_default();
    let key = egui::Id::new("math-table-preview");
    let cached = ui
        .ctx()
        .data(|d| d.get_temp::<(String, std::sync::Arc<[u8]>)>(key));
    let bytes = cached
        .filter(|(s, _)| s == &signature)
        .map(|(_, b)| b)
        .or_else(|| {
            let table = small.table().ok()?;
            let mut doc = wordcraft_doc::Document::new();
            doc.styles.default_chr.no_proof=Some(true);
            doc.last_section.page_w = small.width() + 24.;
            doc.last_section.page_h = match &small {
                Model::Proportion(p) => p.row_height * 2. + p.links.len() as f32 * 92. + 60.,
                Model::Conversion(c) => {
                    (c.values.len() + c.header_rows()) as f32 * c.row_height + 60.
                }
            };
            doc.last_section.margin_left = 12.;
            doc.last_section.margin_right = 12.;
            doc.last_section.margin_top = 12.;
            doc.last_section.margin_bottom = 12.;
            doc.body = vec![std::sync::Arc::new(wordcraft_doc::Block::Table(table))];
            let mut session = Session::new(doc);
            let layout = session.layout();
            let png = wordcraft_engine::render::render_page(
                &session.doc,
                layout.pages.first()?,
                1.25,
                &Default::default(),
            )
            .to_png();
            let data: std::sync::Arc<[u8]> = super::tool_fields::trim_preview(png).into();
            ui.ctx()
                .data_mut(|d| d.insert_temp(key, (signature.clone(), data.clone())));
            Some(data)
        });
    if let Some(bytes) = bytes {
        ui.add(
            egui::Image::from_bytes(format!("bytes://math-table/{}", signature), bytes)
                .max_size(egui::vec2(ui.available_width(), 230.))
                .maintain_aspect_ratio(true),
        );
    }
}
impl App {
    pub(super) fn math_table_dialog(&mut self, ctx: &egui::Context, model: &mut Model) -> bool {
        let (mut close, mut apply) = (false, false);
        let title = match model {
            Model::Proportion(_) => "Tableau de proportionnalité",
            Model::Conversion(_) => "Tableau de conversion",
        };
        let response=egui::Modal::new(egui::Id::new("math-table-dialog")).area(egui::Modal::default_area(egui::Id::new("math-table-dialog")).anchor(egui::Align2::CENTER_TOP,egui::vec2(0.,60.))).backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(16.).inner_margin(20.)).show(ctx,|ui|{
            ui.set_width((ctx.content_rect().width()-80.).clamp(260.,if matches!(model,Model::Conversion(_)){560.}else{640.}));
            ui.horizontal(|ui|{let badge=ui.allocate_space(egui::vec2(34.,34.)).1;ui.painter().rect_filled(badge,10.,Color32::from_rgb(237,243,255));glyph::paint(ui,if matches!(model,Model::Conversion(_)){"edu-ruler"}else{"table"},badge.shrink(7.));ui.label(RichText::new(title).size(19.).strong());ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer",false).clicked();});});
            let scroll=egui::ScrollArea::vertical().id_salt("math-table-fields").max_height((ctx.content_rect().height()-270.).max(90.)).show(ui,|ui|{
                match model{Model::Proportion(p)=>proportion(ui,p),Model::Conversion(c)=>conversion(ui,c)}
                if let Err(error)=model.validate(){ui.colored_label(Color32::from_rgb(163,56,35),error);}else{match model { Model::Proportion(_)=>{ui.collapsing("Voir le rendu imprimé",|ui|preview(ui,model));}, Model::Conversion(_)=>preview(ui,model)}}
            });
            super::scroll_hint::paint(ui,scroll.inner_rect,scroll.content_size.y>scroll.inner_rect.height()+scroll.state.offset.y+2.);
            let sections=self.word.session.doc.sections();let available=sections.get(self.word.session.doc.section_index_of(self.word.session.sel.focus.path.0.first().copied().unwrap_or(0)as usize)).map(|(_,p)|p.text_width()).unwrap_or(468.);
            let fits=model.width()<=available+1.;
            if !fits{
                ui.label("Le tableau est trop large pour cette page ; sa police ne sera pas réduite.");
                if ribbon::control(ui,"edu-landscape","","Mettre la page en paysage",false).clicked(){let result=gandalfabet::page_setup::set_orientation(&mut self.word.session,true);self.message(result,"Page en paysage · taille du texte conservée");}
            }
            ui.separator();ui.horizontal(|ui|{
                if ribbon::control(ui,"edu-cancel","Annuler","Fermer sans modifier le tableau",false).clicked(){close=true;}
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{let button=ribbon::primary(ui,if math_tables::selected(&self.word.session).is_some(){"Appliquer"}else{"Insérer"},fits&&model.validate().is_ok());ctx.data_mut(|d|d.insert_temp(egui::Id::new("math-table-apply-rect"),button.rect));apply=button.clicked();});
            });
        });
        if apply {
            let result = math_tables::apply(&mut self.word.session, model);
            close = result.is_ok();
            self.message(
                result,
                "Tableau modifiable ajouté · clique dans les cases pour écrire",
            );
        }
        close || response.should_close()
    }
}
