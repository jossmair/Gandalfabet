use super::*;

// Avoid reading the manifest on every paint. Saving always resolves the path afresh.
pub(super) fn preview(ctx: &egui::Context, root: &std::path::Path, school: &School) -> Result<PathBuf,String> {
    let key = egui::Id::new(("binder-preview",root,&school.subject,school.folder_kind()));
    type Cached = (std::time::Instant, Result<PathBuf,String>);
    if let Some((at,result)) = ctx.data(|d| d.get_temp::<Cached>(key)) {
        if at.elapsed().as_secs() < 3 { return result; }
    }
    let result = gandalfabet::integrations::preview_destination(root,school);
    ctx.data_mut(|d| d.insert_temp(key,(std::time::Instant::now(),result.clone())));
    result
}

impl App {
    pub(super) fn organizer_dialog(&mut self, ctx: &egui::Context, name: &mut String) -> bool {
        let mut close = false;
        let mut create = false;
        let desktop = gandalfabet::organizer_space::desktop();
        let modal=egui::Modal::new(egui::Id::new("organizer-setup"))
            .backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12))
            .frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(18.).inner_margin(20.)).show(ctx,|ui|{
                ui.set_width((ctx.content_rect().width()-80.).clamp(280.,540.));
                ui.horizontal(|ui|{ui.label(RichText::new("Enregistrer dans mon classeur").size(22.).strong());ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer",false).clicked();});});
                ui.label(RichText::new("Chaque matière retrouve ses leçons, exercices et évaluations.").size(12.).color(ribbon::MUTED));
                egui::ScrollArea::vertical().max_height((ctx.content_rect().height()-220.).max(150.)).show(ui,|ui|{
                    if let Some(root)=&self.prefs.space{
                        egui::Frame::new().fill(Color32::from_rgb(237,248,244)).corner_radius(12.).inner_margin(12.).show(ui,|ui|{ui.label(RichText::new("Classeur associé").strong());ui.label(root.display().to_string());});
                        match preview(ctx, root, &self.school) {
                            Ok(path) => {
                                ui.label(RichText::new(path.strip_prefix(root).unwrap_or(&path).display().to_string()).strong());
                                if ribbon::action(ui,"save","Enregistrer","Choisir le nom du fichier",!self.busy).clicked(){close=true;self.begin_binder_recording(ctx);}
                            }
                            Err(error) => { ui.colored_label(Color32::from_rgb(150,55,40),error); }
                        }
                        ui.separator();
                    }
                    egui::Frame::new().fill(Color32::from_rgb(242,247,255)).corner_radius(12.).inner_margin(14.).show(ui,|ui|{
                        ui.label(RichText::new("Créer mon dossier sur le Bureau").strong());
                        ui.label(RichText::new("Tes cours sont rangés par matière et type de travail.").size(11.).color(ribbon::MUTED));
                        ui.add(egui::TextEdit::singleline(name).hint_text("Nom de ton dossier").char_limit(80).desired_width(ui.available_width()).margin(egui::vec2(10.,9.)));
                        match &desktop{Ok(p)=>{ui.add(egui::Label::new(RichText::new(format!("{} › {}",p.display(),name.trim())).size(10.).color(ribbon::MUTED)).truncate()).on_hover_text(p.join(name.trim()).display().to_string());},Err(error)=>{ui.colored_label(Color32::from_rgb(160,45,35),error);}}
                        let valid=desktop.is_ok()&&gandalfabet::organizer_space::valid_name(name)&&!self.busy;
                        let r=ribbon::action(ui,"edu-folder-add","Créer","Créer le classeur sur le Bureau, puis choisir le nom du fichier",valid);
                        ctx.data_mut(|d|{d.insert_temp(egui::Id::new("create-school-space-rect"),r.rect);});create=r.clicked();
                    });
                    ui.add_space(10.);
                    ui.horizontal_wrapped(|ui|{
                        if ribbon::control(ui,"folder","Classeur existant","Associer un classeur Organisator",false).clicked(){self.pick(Pick::Space,ctx);close=true;}
                        if ribbon::control(ui,"save","Enregistrer ailleurs","Choisir un dossier libre",false).clicked(){self.prefs.organize=false;self.remember();self.pick(Pick::Save,ctx);close=true;}
                    });
                    ui.label(RichText::new("Tu choisis le nom du fichier avant l’enregistrement. Le brouillon reste protégé.").size(12.).color(ribbon::MUTED));
                });
            });
        if create {
            self.create_school_space(name.clone(), ctx);
            close = true;
        }
        close || modal.should_close()
    }
}
