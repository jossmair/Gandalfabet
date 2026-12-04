//! A visible action beside the selected pedagogical card, independent of the side pane.
use super::*;
pub(super) fn image_credit_menu(session: &Session, ui: &mut egui::Ui) {
    let Some(c) = gandalfabet::image_credits::selected(session) else {
        return;
    };
    let response = ui.menu_button("Source et licence de l’image", |ui| {
        ui.set_width(330.);
        ui.label(RichText::new(&c.title).strong());
        ui.label(&c.author);
        ui.label(format!("Licence : {}", c.license));
        ui.label(RichText::new(&c.changes).size(11.).color(ribbon::MUTED));
        for (label, url) in [
            ("Ouvrir la source", &c.source_url),
            ("Lire la licence", &c.license_url),
            ("Licence de cette édition", &c.proof_url),
        ] {
            if url.starts_with("https://") {
                ui.hyperlink_to(label, url);
            }
        }
        ui.label(
            RichText::new(format!("Version : {}", c.version))
                .size(10.)
                .color(ribbon::MUTED),
        );
        if ribbon::control(ui,"edu-copy","","Copier le crédit",false).clicked() {
            ui.ctx().copy_text(format!(
                "{} — {} · {} · {}",
                c.title, c.author, c.license, c.source_url
            ));
        }
    });
    ui.ctx().data_mut(|d| {
        d.insert_temp(
            egui::Id::new("image-credit-menu-rect"),
            response.response.rect,
        );
    });
    ui.separator();
}
impl App {
    pub(super) fn box_context(&mut self,ctx:&egui::Context){
        self.calculation_context(ctx);
        self.proportion_context(ctx);
        self.conversion_context(ctx);
    }

}

impl App {
    fn conversion_context(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() || self.pending.is_some() {
            return;
        }
        let Some((path, gandalfabet::math_tables::Model::Conversion(model))) =
            gandalfabet::math_tables::selected(&self.word.session)
        else {
            return;
        };
        let layout = self.word.session.layout();
        let mut anchor = None;
        for (i, page) in layout.pages.iter().enumerate() {
            let Some(screen) = self.word.canvas.page_rects.get(i) else {
                continue;
            };
            let mut bottom = None::<egui::Pos2>;
            for item in &page.items {
                if let wordcraft_engine::layout::Placed::Cell { table, rect, .. } = item {
                    if *table == path {
                        let point = screen.min
                            + egui::vec2(
                                (rect.x + rect.w) * self.word.canvas.scale,
                                (rect.y + rect.h) * self.word.canvas.scale,
                            );
                        bottom = Some(bottom.map_or(point, |old| {
                            egui::pos2(old.x.max(point.x), old.y.max(point.y))
                        }));
                    }
                }
            }
            if let Some(point) = bottom {
                anchor = Some(point);
            }
        }
        let Some(point) = anchor else {
            return;
        };
        let position = point - egui::vec2(31., -3.);
        if !ctx.content_rect().shrink(38.).contains(position) {
            return;
        }
        let mut units=model.clone();let mut changed=false;let mut add=false;let mut remove=false;
        let mut left=point.x;
        for(i,pg)in layout.pages.iter().enumerate(){if let Some(screen)=self.word.canvas.page_rects.get(i){for item in &pg.items{if let wordcraft_engine::layout::Placed::Cell{table,rect,..}=item{if *table==path{left=left.min(screen.left()+rect.x*self.word.canvas.scale);}}}}}
        for (is_left,x) in [(true,left),(false,point.x-78.)]{
            egui::Area::new(egui::Id::new(("conversion-page-edge",is_left))).order(egui::Order::Foreground).fixed_pos(egui::pos2(x.max(8.),position.y)).show(ctx,|ui|{
                egui::Frame::new().fill(Color32::WHITE).corner_radius(9.).inner_margin(3.).show(ui,|ui|{ui.horizontal(|ui|{
                    let minus=ui.add_enabled(units.can_remove_edge(is_left),egui::Button::new("−").min_size(egui::vec2(32.,28.))).on_hover_text(if is_left{"Retirer l’unité vide à gauche"}else{"Retirer l’unité vide à droite"});
                    ctx.data_mut(|d|d.insert_temp(egui::Id::new(("conversion-page-edge",is_left,false)),minus.rect));
                    if minus.clicked(){let index=if is_left{0}else{units.units.len()-1};match units.remove_unit(index){Ok(())=>changed=true,Err(e)=>self.status=e}}
                    let plus=ui.add_enabled(units.next_edge_unit(is_left).is_some()||units.family=="Personnalisé",egui::Button::new("+").min_size(egui::vec2(32.,28.))).on_hover_text(if is_left{"Ajouter l’unité à gauche"}else{"Ajouter l’unité à droite"});
                    ctx.data_mut(|d|d.insert_temp(egui::Id::new(("conversion-page-edge",is_left,true)),plus.rect));
                    if plus.clicked(){match units.extend_edge(is_left){Ok(())=>changed=true,Err(e)=>self.status=e}}
                });});
            });
        }
        egui::Area::new(egui::Id::new("conversion-add-row")).order(egui::Order::Foreground).fixed_pos(egui::pos2((point.x-130.).max(8.),position.y+38.)).show(ctx,|ui|{
            egui::Frame::new().fill(Color32::WHITE).corner_radius(9.).inner_margin(3.).show(ui,|ui|{ui.horizontal(|ui|{
                ui.label("Lignes");let r=ui.add_enabled(model.values.len()>1&&model.values.last().is_some_and(|r|r.iter().all(|v|v.trim().is_empty())),egui::Button::new("−").min_size(egui::vec2(32.,28.))).on_hover_text("Retirer la dernière ligne vide");remove=r.clicked();ctx.data_mut(|d|d.insert_temp(egui::Id::new("conversion-remove-row-rect"),r.rect));
                let r=ui.add_enabled(model.values.len()<64,egui::Button::new("+").min_size(egui::vec2(32.,28.))).on_hover_text("Ajouter une ligne vide");add=r.clicked();ctx.data_mut(|d|d.insert_temp(egui::Id::new("conversion-add-row-rect"),r.rect));
            });});
        });
        if changed{let r=gandalfabet::math_tables::apply(&mut self.word.session,&gandalfabet::math_tables::Model::Conversion(units));self.message(r,"Unités modifiées · Ctrl+Z pour annuler");}
        else if add{let r=gandalfabet::math_tables::add_conversion_row(&mut self.word.session);self.message(r,"Ligne ajoutée · Ctrl+Z pour annuler");}
        else if remove{let r=gandalfabet::math_tables::remove_conversion_row(&mut self.word.session);self.message(r,"Ligne vide retirée · Ctrl+Z pour annuler");}

    }
}
