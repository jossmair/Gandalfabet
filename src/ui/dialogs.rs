use super::*;
pub(super) enum Dialog {
    SchoolFigure(gandalfabet::school_figures::Model),
    Statistics(String),
    Diagram(super::diagram_tools::Draft),
    Study(super::study_tools::Draft),
    Proof(super::proof_tools::Draft),
    PdfExport { aids: bool },
    ReportImage { id:String, title:String, note:String },
    Box(gandalfabet::blocks::Appearance),
    Overwrite {
        path: PathBuf,
        export: bool,
        stamp: Option<storage::Stamp>,
    },
    Calculation(gandalfabet::arithmetic::Calculation),
    MathTable(gandalfabet::math_tables::Model),
    Symbols,
    Scratch(gandalfabet::scratch::Script),
    Geometry(gandalfabet::geometry::Geometry),
    Colors,
    Chart {
        options: gandalfabet::charts::Options,
        line: bool,
        labels: String,
        values: String,
    },
    Header(School),
    Organizer {
        name: String,
    },
    Worksheet(String),
    Units(gandalfabet::college_tools::Units),
    Accessibility,
    Dys(super::dys_tools::Draft),
    Search,
    Updates,
    Help,
    Recovery,
    Table {
        rows: u32,
        cols: u32,
    },
    Formula {
        kind: usize,
        a: String,
        b: String,
    },
    Timeline(gandalfabet::timeline::Timeline),
    Library {
        category: String,
        query: String,
        selected: Option<String>,
        topic: String,
        page: usize,
    },
    Page {
        margin: f32,
        line: f32,
        spacing: f32,
    },
    Ocr(String),
    OcrImage(super::ocr_tools::Draft),
    Print {
        printers: Vec<craft_print::Printer>,
        index: usize,
        copies: u32,
        duplex: bool,
        gray: bool,
    },
}
impl Dialog {
    pub(super) fn organizer() -> Self {
        Self::Organizer {
            name: "Mes cours - Collège".into(),
        }
    }
}
impl App {
    pub(super) fn show_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        if matches!(dialog, Dialog::Updates) {
            if !self.update_window(ctx) { self.dialog = Some(dialog); }
            return;
        }
        if let Dialog::Statistics(series)=&mut dialog{if !self.statistics_workshop(ctx,series){self.dialog=Some(dialog);}return;}
        if let Dialog::SchoolFigure(model)=&mut dialog{if !self.school_workshop(ctx,model){self.dialog=Some(dialog);}return;}
        if let Dialog::Proof(draft)=&mut dialog{if !self.proof_dialog(ctx,draft){self.dialog=Some(dialog);}return;}
        if let Dialog::Study(draft)=&mut dialog{if !self.study_dialog(ctx,draft){self.dialog=Some(dialog);}return;}
        if let Dialog::Diagram(draft)=&mut dialog{if !self.diagram_dialog(ctx,draft){self.dialog=Some(dialog);}return;}
        if let Dialog::OcrImage(draft)=&mut dialog{if !self.ocr_dialog(ctx,draft){self.dialog=Some(dialog);}return;}
        if let Dialog::Dys(draft) = &mut dialog {
            if !self.dys_dialog(ctx, draft) {
                self.dialog = Some(dialog);
            }
            return;
        }
        if matches!(dialog, Dialog::Accessibility) {
            self.open_dys();
            return;
        }
        if let Dialog::Scratch(model)=&mut dialog {if !self.scratch_dialog(ctx,model){self.dialog=Some(dialog);}return;}
        if let Dialog::Geometry(model) = &mut dialog {
            if !self.geometry_dialog(ctx, model) {
                self.dialog = Some(dialog);
            }
            return;
        }
        if let Dialog::MathTable(model) = &mut dialog {
            if !self.math_table_dialog(ctx, model) {
                self.dialog = Some(dialog);
            }
            return;
        }
        if let Dialog::Organizer { name } = &mut dialog {
            if !self.organizer_dialog(ctx, name) {
                self.dialog = Some(dialog);
            }
            return;
        }
        if let Dialog::Worksheet(id) = &dialog {
            if !self.worksheet_dialog(ctx, id) {
                self.dialog = Some(dialog);
            }
            return;
        }
        if let Dialog::Units(value) = &mut dialog {
            if !self.units_dialog(ctx, value) {
                self.dialog = Some(dialog);
            }
            return;
        }
        if let Dialog::Library {
            category,
            query,
            selected,
            topic,
            page,
        } = &mut dialog
        {
            if !self.library_dialog(ctx, category, query, selected, topic, page) {
                self.dialog = Some(dialog);
            }
            return;
        }
        if matches!(
            &dialog,
            Dialog::Header(_)
                | Dialog::Box(_)
                | Dialog::Formula { .. }
                | Dialog::Table { .. }
                | Dialog::Page { .. }
                | Dialog::Calculation(_)
                | Dialog::Timeline(_)
                | Dialog::Chart { .. }
        ) {
            if !self.design_dialog(ctx, &mut dialog) {
                self.dialog = Some(dialog);
            } else {
                self.word.canvas.want_focus = true;
            }
            return;
        }
        let mut open = true;
        let mut done = false;
        let title = match &dialog {
            Dialog::PdfExport { .. } => "Exporter le cours en PDF",
            Dialog::ReportImage { .. } => "Signaler une erreur",
            Dialog::Box(_) => "Personnaliser l’encadré",
            Dialog::Overwrite { .. } => "Remplacer ce fichier ?",
            Dialog::Calculation(_) => "Calcul posé",
            Dialog::MathTable(_) => "Tableau de mathématiques",
            Dialog::Symbols => "Symboles et unités",
            Dialog::Scratch(_) => "Blocs Scratch",
            Dialog::Geometry(_) => "Atelier de géométrie",
            Dialog::Colors => "Couleur du texte",
            Dialog::Chart { .. } => "Créer un graphique",
            Dialog::Header(_) => "En-tête du cours",
            Dialog::Organizer { .. } => "Enregistrer dans mon classeur",
            Dialog::Worksheet(_) | Dialog::Units(_) => "Aide au cours",
            Dialog::Dys(_) => "Aides DYS",
            Dialog::Accessibility => "Mon confort d’écriture",
            Dialog::Search => "Rechercher et remplacer",
            Dialog::Proof(_) => "Orthographe et mots",
            Dialog::Study(_) => "Réviser mon cours",
            Dialog::Statistics(_)=>"Statistiques",
            Dialog::SchoolFigure(m)=>m.kind.title(),
            Dialog::Diagram(_) => "Carte mentale",
            Dialog::Updates => "Mises à jour",
            Dialog::Help => "Gandalfabet · mode d’emploi",
            Dialog::Recovery => "Reprendre un cours",
            Dialog::Table { .. } => "Insérer un tableau",
            Dialog::Formula { .. } => "Formule mathématique",
            Dialog::Timeline(_) => "Frise chronologique",
            Dialog::Library { .. } => "Bibliothèque d’illustrations",
            Dialog::Page { .. } => "Mise en page",
            Dialog::Ocr(_) | Dialog::OcrImage(_) => "Texte reconnu · à relire",
            Dialog::Print { .. } => "Imprimer le cours",
        };
        let response = egui::Modal::new(egui::Id::new("ecr-dialog"))
            .backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12))
            .frame(super::dialog_frame().corner_radius(16.).inner_margin(20.))
            .show(ctx,|ui|{
            ui.set_width((ctx.content_rect().width()-88.).clamp(260.,if matches!(dialog,Dialog::Colors){300.}else{470.}));
            ui.spacing_mut().item_spacing=egui::vec2(10.,12.);
            ui.spacing_mut().interact_size.y=34.;
            ui.spacing_mut().text_edit_width=ui.available_width()-20.;
            ui.horizontal(|ui|{
                if matches!(dialog, Dialog::Recovery) {
                    let (icon, _) = ui.allocate_exact_size(egui::vec2(40., 40.), egui::Sense::hover());
                    ui.painter().rect_filled(icon, 11., Color32::from_rgb(232, 240, 255));
                    glyph::paint(ui, "open", icon.shrink(8.));
                }
                ui.label(RichText::new(title).size(20.).strong().color(INK));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if ribbon::control(ui,"close","","Fermer",false).clicked(){open=false;}
                });
            });
            ui.add_space(6.);
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height()-180.).clamp(140.,500.)).show(ui,|ui|{
            match &mut dialog {
                Dialog::PdfExport{aids}=>{ui.radio_value(aids,false,"Sans les aides DYS · document de contenu");ui.radio_value(aids,true,"Avec les aides DYS · présentation de lecture");ui.label(RichText::new("Les réglages d’affichage et le cours restent conservés.").size(12.).color(ribbon::MUTED));if primary(ui,"Exporter le PDF").clicked(){self.prefs.pdf_aids=*aids;self.pick(Pick::Export("pdf".into()),ctx);done=true;}},
                Dialog::ReportImage{id,title,note}=>{ui.label(RichText::new(title.as_str()).strong());ui.label("Décris l’erreur de contenu, de classement ou de légende.");ui.add(egui::TextEdit::multiline(note).desired_rows(4).desired_width(ui.available_width()).char_limit(3000));ui.label("Le signalement est enregistré sur cet ordinateur. Aucun envoi automatique.");if ui.add_enabled(!note.trim().is_empty(),egui::Button::new("Enregistrer le signalement")).clicked(){let result=(||->Result<(),String>{let dir=storage::data_dir().join("signalements");std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;let path=dir.join(format!("image-{}.json",chrono::Local::now().timestamp_millis()));let data=serde_json::to_vec_pretty(&json!({"image_id":id,"titre":title,"description":note,"date":chrono::Local::now().to_rfc3339()})).map_err(|e|e.to_string())?;storage::atomic_write(&path,&data)})();self.message(result,"Signalement enregistré localement");done=true;}},
                Dialog::Header(_) | Dialog::Box(_) | Dialog::Formula { .. } | Dialog::Table { .. } | Dialog::Page { .. } => {},
                Dialog::Overwrite{path,export,stamp}=>{ui.label("Un fichier porte déjà ce nom :");ui.label(path.display().to_string());ui.label("Le remplacer supprimera sa version actuelle. Vous pouvez revenir choisir un autre nom.");if primary(ui,"Remplacer le fichier").clicked(){if storage::stamp(path)!=*stamp{self.status="Le fichier a changé depuis votre choix. Choisissez à nouveau le nom de destination.".into();}else{self.write(path.clone(),*export,ctx);}done=true;}},
                Dialog::Symbols=>{
                    let key=egui::Id::new(("symbol-family",&self.school.subject));let mut family=ctx.data(|d|d.get_temp::<usize>(key)).unwrap_or(match self.school.subject.as_str(){"Anglais"=>3,"Espagnol"=>1,"Allemand"=>2,_=>0});
                    egui::ComboBox::from_id_salt("symbol-family-list").selected_text(["Maths et sciences","Espagnol","Allemand","Phonétique anglaise","Français"][family.min(4)]).show_ui(ui,|ui|{for(i,label)in["Maths et sciences","Espagnol","Allemand","Phonétique anglaise","Français"].iter().enumerate(){ui.selectable_value(&mut family,i,*label);}});ctx.data_mut(|d|d.insert_temp(key,family));
                    let symbols:&[&str]=match family{1=>&["ñ","Ñ","¿","¡","á","é","í","ó","ú","ü"],2=>&["ä","ö","ü","Ä","Ö","Ü","ß"],3=>&["iː","ɪ","e","æ","ɑː","ɒ","ɔː","ʊ","uː","ʌ","ɜː","ə","eɪ","aɪ","ɔɪ","əʊ","aʊ","ɪə","eə","ʊə","θ","ð","ʃ","ʒ","ŋ","tʃ","dʒ","ˈ","ˌ","ː"],4=>&["À","É","È","Ê","Ë","Ç","Œ","œ","«","»","—","…"],_=>&["×","÷","≤","≥","≠","π","α","β","Δ","µ","Ω","∠","∥","⊥","°","°C","kg","m²","m³","→"]};
                    ui.horizontal_wrapped(|ui|{for symbol in symbols{if ui.add_sized([54.,45.],egui::Button::new(RichText::new(*symbol).size(23.))).on_hover_text(format!("Insérer {symbol}")).clicked(){self.command("text.insert",json!({"text":symbol}));done=true;}}});
                },
                Dialog::Colors=>{
                    ui.label("Choisis une couleur pour le texte sélectionné ou les prochaines lettres.");
                    ui.add_space(8.);
                    let mut chosen=None;
                    if ui.button("Automatique · encre").clicked(){chosen=Some("auto".into());}
                    let colours=[["14264B","334155","475569","505F73","53657A","5C4B51"],["0757ED","2563EB","155E75","0F766E","15803D","3F6212"],["B73131","DC2626","9A3412","92400E","854D0E","A46600"],["713AAE","9333EA","C026D3","DB2777","E11D48","831843"]];
                    egui::Grid::new("text-colour-palette").spacing([8.,8.]).show(ui,|ui|{
                        for row in colours {for hex in row {
                            let value=u32::from_str_radix(hex,16).unwrap();let colour=Color32::from_rgb((value>>16)as u8,(value>>8)as u8,value as u8);
                            let r=ui.add_sized([64.,48.],egui::Button::new("").fill(colour).stroke(egui::Stroke::new(1.,Color32::from_rgb(215,223,236))).corner_radius(7.));
                            ctx.data_mut(|d|d.insert_temp(egui::Id::new(("text-colour-swatch",hex)),r.rect));
                            if r.hovered()||r.has_focus(){ui.painter().rect_stroke(r.rect.expand(2.),9.,egui::Stroke::new(2.,BLUE),egui::StrokeKind::Outside);}
                            let name=match hex{"14264B"=>"Encre","334155"=>"Ardoise","475569"=>"Acier","505F73"=>"Anthracite","53657A"=>"Gris bleu","5C4B51"=>"Taupe","0757ED"=>"Azur","2563EB"=>"Royal","155E75"=>"Pétrole","0F766E"=>"Sapin","15803D"=>"Prairie","3F6212"=>"Olive","B73131"=>"Brique","DC2626"=>"Vermillon","9A3412"=>"Rouille","92400E"=>"Brun","854D0E"=>"Sépia","A46600"=>"Moutarde","713AAE"=>"Prune","9333EA"=>"Violet","C026D3"=>"Orchidée","DB2777"=>"Framboise","E11D48"=>"Carmin",_=>"Bordeaux"};ui.painter().rect_filled(egui::Rect::from_min_max(r.rect.left_bottom()-egui::vec2(0.,17.),r.rect.right_bottom()),2.,Color32::WHITE);ui.painter().text(r.rect.center_bottom()-egui::vec2(0.,9.),egui::Align2::CENTER_CENTER,name,egui::FontId::proportional(10.),INK);let r=r.on_hover_text(format!("{name} · #{hex}"));r.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,name));
                            if r.clicked(){chosen=Some(hex.to_owned());}
                        }ui.end_row();}
                    });
                    ui.add_space(10.);ui.separator();
                    ui.label("Couleurs foncées lisibles sur une page blanche");ui.collapsing("Couleur personnalisée",|ui|{
                        let id=egui::Id::new("custom-text-colour");let mut c=ctx.data(|d|d.get_temp::<Color32>(id)).unwrap_or(BLUE);
                        ui.horizontal(|ui|{egui::color_picker::color_edit_button_srgba(ui,&mut c,egui::color_picker::Alpha::Opaque);ui.label(format!("#{:02X}{:02X}{:02X}",c.r(),c.g(),c.b()));if ribbon::control(ui,"check","","Utiliser cette couleur",false).clicked(){chosen=Some(format!("{:02X}{:02X}{:02X}",c.r(),c.g(),c.b()));}});ctx.data_mut(|d|d.insert_temp(id,c));
                    });
                    if let Some(hex)=chosen {self.command("format.color",json!({"color":hex}));done=true;}
                },
                Dialog::Calculation(_) | Dialog::MathTable(_)=>{},
                Dialog::Chart{..}=>{},
                Dialog::Statistics(_)|Dialog::SchoolFigure(_)|Dialog::Organizer{..}|Dialog::Worksheet(_)|Dialog::Units(_)|Dialog::Proof(_)|Dialog::Study(_)|Dialog::Diagram(_)=>{},
                Dialog::Accessibility=>{
                    ui.label("Choisissez un point de départ, puis ajustez selon vos préférences.");
                    for(i,name)in["Standard","Lecture facilitée","Écriture facilitée","Concentration"].iter().enumerate(){if ui.selectable_value(&mut self.prefs.profile,i,*name).clicked(){
                        self.focus=i==3;self.word.session.view.zoom=if i==0{1.0}else{1.2};self.word.session.view.fit=String::new();
                        self.font=if i==1{"OpenDyslexic"}else{"Arial"}.into();self.size=if i==0{12.}else{18.};
                        self.command("format.font",json!({"name":self.font}));self.command("format.size",json!({"size":self.size}));self.command("para.lineSpacing",json!({"value":if i==1{1.5}else{1.25}}));self.remember();
                    }}
                    ui.label("La police et l’interligne s’appliquent à la sélection ou aux prochaines lettres. Le zoom concerne l’affichage.");
                    if ui.checkbox(&mut self.prefs.cream,"Fond de travail crème").changed(){self.remember();}
                    if ribbon::control(ui,"layout","","Ajuster interligne et caractères",false).clicked(){done=true;self.dialog=Some(Dialog::Page{margin:18.,line:1.5,spacing:1.});}
                },
                Dialog::Search=>{
                    ui.label("Rechercher");ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(380.));
                    ui.label("Remplacer par");ui.add(egui::TextEdit::singleline(&mut self.replace).desired_width(380.));
                    ui.horizontal(|ui|{if ribbon::control(ui,"redo","","Suivant",false).clicked(){self.command("edit.find",json!({"text":self.search,"special":false}));self.command("edit.findNext",json!({}));}if ribbon::control(ui,"edit","","Remplacer",false).clicked(){self.command("edit.replace",json!({"text":self.search,"with":self.replace,"special":false}));}if ribbon::control(ui,"check","","Tout remplacer",false).clicked(){self.command("edit.replaceAll",json!({"text":self.search,"with":self.replace,"special":false}));}});
                },
                Dialog::Scratch(_) | Dialog::Dys(_) | Dialog::Geometry(_) | Dialog::Timeline(_) | Dialog::Library{..}=>{},
                Dialog::OcrImage(_)=>{},
                Dialog::Ocr(text)=>{
                    ui.label("Relisez et corrigez le texte. L’image originale reste dans le cours.");
                    ui.add(egui::TextEdit::multiline(text).desired_rows(14).desired_width(450.));
                    ui.horizontal(|ui|{if ribbon::control(ui,"edu-copy","Copier","Copier dans le presse-papiers",false).clicked(){ctx.copy_text(text.clone());}if primary(ui,"Insérer après l’image").clicked(){self.command("caret.right",json!({}));self.command("text.insert",json!({"text":format!("\n{text}\n")}));done=true;}});
                    ui.label(RichText::new("Les formules et les schémas complexes demandent une correction manuelle.").size(12.));
                },
                Dialog::Print{printers,index,copies,duplex,gray}=>{
                    if printers.is_empty(){ui.label("Aucune imprimante disponible. Ajoutez une imprimante Windows ou exportez le cours en PDF.");}
                    else {
                        egui::ComboBox::from_id_salt("printer").width(400.).selected_text(printers.get(*index).map(|p|p.name.as_str()).unwrap_or("Choisir")).show_ui(ui,|ui|{for(i,p)in printers.iter().enumerate(){ui.selectable_value(index,i,&p.name);}});
                        ui.horizontal(|ui|{ui.label("Exemplaires");ui.add(egui::DragValue::new(copies).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(1..=99));});ui.checkbox(duplex,"Recto verso · bord long");ui.checkbox(gray,"Niveaux de gris");
                        ui.label("Toutes les pages A4 sont imprimées, en ajustant à la zone imprimable.");
                        if primary(ui,"Imprimer").clicked(){if let Some(p)=printers.get(*index){let job=craft_print::Job{printer:Some(p.name.clone()),copies:*copies,grayscale:*gray,duplex:Some(if *duplex{craft_print::Duplex::LongEdge}else{craft_print::Duplex::Off}),scaling:craft_print::Scaling::ShrinkToFit,title:self.school.title.clone(),..Default::default()};self.submit_print(job,ctx);done=true;}}
                    }
                },
                Dialog::Recovery => {
                    ui.label(RichText::new("Ces brouillons ont été enregistrés automatiquement. Choisis un cours à reprendre.")
                        .size(13.).color(ribbon::MUTED));
                    if self.recoveries.is_empty() {
                        ui.label("Aucun brouillon disponible.");
                    }
                    for (index, path) in self.recoveries.clone().into_iter().enumerate() {
                        let key = egui::Id::new(("recovery-preview", &path));
                        let preview = ctx.data(|data| data.get_temp::<(String, String)>(key))
                            .unwrap_or_else(|| {
                                let title = storage::read(&path).ok().map(|document| {
                                    let school = School::read(&document);
                                    if school.banner_visible() {
                                        Self::tab_label(None, &school, 0)
                                    } else {
                                        "Page blanche".to_owned()
                                    }
                                }).unwrap_or_else(|| format!("Brouillon {}", index + 1));
                                let date = std::fs::metadata(&path).and_then(|m| m.modified())
                                    .map(|time| chrono::DateTime::<chrono::Local>::from(time)
                                        .format("%d/%m/%Y à %H:%M").to_string())
                                    .unwrap_or_else(|_| "Date inconnue".to_owned());
                                let preview = (title, date);
                                ctx.data_mut(|data| data.insert_temp(key, preview.clone()));
                                preview
                            });
                        egui::Frame::new().fill(Color32::from_rgb(246, 249, 255))
                            .stroke(egui::Stroke::new(1., Color32::from_rgb(227, 235, 249)))
                            .corner_radius(10.).inner_margin(10.)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let title_width = (ui.available_width() - 118.).max(80.);
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(title_width, 38.),
                                        egui::Layout::top_down(egui::Align::Min),
                                        |ui| {
                                            ui.set_min_width(title_width);
                                            ui.add(egui::Label::new(RichText::new(&preview.0).strong()).truncate())
                                                .on_hover_text(&preview.0);
                                            ui.label(RichText::new(&preview.1).size(12.).color(ribbon::MUTED));
                                        },
                                    );
                                    if primary(ui, "Reprendre").clicked() {
                                        self.request(Action::Open(path.clone()), ctx);
                                        done = true;
                                    }
                                });
                            });
                    }
                },
                Dialog::Updates=>{},
                Dialog::Help=>{
                    ui.label(format!("{} · v{}", gandalfabet::APP_TITLE, env!("CARGO_PKG_VERSION")));ui.label("1. Choisissez une matière ou Page blanche.\n2. Le bouton Bandeau permet de compléter le chapitre et la date.\n3. Cliquez sur la feuille pour écrire. Normal ou la gomme retire la mise en forme d’un titre.\n4. Outils affiche les outils de matière.\n5. Enregistrez en ODT ; exportez une copie en PDF ou DOCX.");
                    ui.label("Ctrl+S enregistrer · Ctrl+Z annuler · Ctrl+Y rétablir\nCtrl+F rechercher · Ctrl+P imprimer · F11 concentration\nTab navigue dans les contrôles et les cellules.");
                    ui.label("Organisator est facultatif. L’OCR français utilise la langue installée dans Windows. La récupération automatique protège un brouillon toutes les 10 secondes après une modification.");
                    ui.label("Moteur : Wordcraft 0.9.0 (MIT / Apache-2.0). Polices libres : Cursive et OpenDyslexic. Sans télémétrie. La recherche facultative de mises à jour contacte GitHub.");
                    if ribbon::control(ui,"open","","Reprendre un brouillon automatique",false).clicked(){done=true;self.dialog=Some(Dialog::Recovery);}
                }
            }
            });
            ui.add_space(8.);
            let label = if matches!(dialog, Dialog::Recovery) { "Plus tard" } else { "Fermer" };
            if ribbon::control(ui,"close",label,"Fermer cette fenêtre",false).clicked(){done=true;}
        });
        if response.should_close() {
            open = false;
        }
        if open && !done && self.dialog.is_none() {
            self.dialog = Some(dialog);
        } else {
            self.word.canvas.want_focus = true;
        }
    }
    pub(super) fn unsaved_dialog(&mut self, ctx: &egui::Context) {
        if self.pending.is_none() {
            return;
        }
        let width = (ctx.content_rect().width() - 80.).clamp(240., 360.);
        let response = egui::Modal::new(egui::Id::new("unsaved"))
            .backdrop_color(Color32::from_rgba_unmultiplied(30, 49, 73, 6))
            .frame(
                super::dialog_frame()
                    .corner_radius(16.)
                    .inner_margin(22.)
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_black_alpha(24),
                    }),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = egui::vec2(10., 8.);
                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(40., 44.), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, 12., Color32::from_rgb(237, 243, 255));
                    glyph::paint(ui, "page", rect.shrink(10.));
                    ui.add_space(4.);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("Enregistrer ce document ?")
                                .size(19.)
                                .strong()
                                .color(INK),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.active_title())
                                    .size(12.)
                                    .color(ribbon::MUTED),
                            )
                            .truncate(),
                        )
                        .on_hover_text(self.active_title());
                    });
                });
                ui.add_space(8.);
                ui.label(
                    RichText::new("Tes dernières modifications ne sont pas encore enregistrées.")
                        .size(13.)
                        .color(ribbon::MUTED),
                );
                ui.add_space(12.);
                let button_width = (width - 10.) / 2.;
                ui.horizontal(|ui| {
                    let cancel = ui.add_sized(
                        [button_width, 42.],
                        egui::Button::new("Revenir au document").corner_radius(9.),
                    );
                    ctx.data_mut(|d| {
                        d.insert_temp(egui::Id::new("unsaved-cancel-rect"), cancel.rect)
                    });
                    if cancel.clicked() {
                        self.pending = None;
                        self.closing_all = false;
                        self.word.canvas.want_focus = true;
                    }
                    let save = ui
                        .scope(|ui| {
                            let visuals = &mut ui.style_mut().visuals.widgets;
                            for (state, fill) in [
                                (&mut visuals.inactive, BLUE),
                                (&mut visuals.hovered, Color32::from_rgb(30, 83, 214)),
                                (&mut visuals.active, Color32::from_rgb(21, 65, 178)),
                            ] {
                                state.bg_fill = fill;
                                state.weak_bg_fill = fill;
                                state.fg_stroke.color = Color32::WHITE;
                                state.bg_stroke = egui::Stroke::NONE;
                            }
                            ui.add_enabled_ui(!self.busy, |ui| {
                                ui.add_sized(
                                    [button_width, 42.],
                                    egui::Button::new(
                                        RichText::new("Enregistrer").size(13.).strong(),
                                    )
                                    .corner_radius(9.),
                                )
                            })
                            .inner
                        })
                        .inner;
                    ctx.data_mut(|d| d.insert_temp(egui::Id::new("unsaved-save-rect"), save.rect));
                    if save.clicked() {
                        self.save(false, ctx);
                    }
                });
                ui.add_space(6.);
                let label = if matches!(self.pending, Some(Action::Close | Action::CloseTab)) {
                    "Fermer sans enregistrer"
                } else {
                    "Continuer sans enregistrer"
                };
                let discard = ui
                    .add_enabled_ui(!self.busy, |ui| {
                        ui.add_sized(
                            [width, 40.],
                            egui::Button::new(
                                RichText::new(label)
                                    .size(13.).strong()
                                    .color(Color32::from_rgb(151, 69, 77)),
                            )
                            .fill(Color32::from_rgb(255, 242, 242))
                            .stroke(egui::Stroke::new(1., Color32::from_rgb(239, 203, 207)))
                            .corner_radius(9.),
                        )
                    })
                    .inner;
                ctx.data_mut(|d| {
                    d.insert_temp(egui::Id::new("unsaved-discard-rect"), discard.rect)
                });
                if discard.clicked() {
                    if let Some(action) = self.pending.take() {
                        self.word.session.dirty = false;
                        self.perform(action, ctx);
                    }
                }
            });
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("unsaved-panel-rect"), response.response.rect)
        });
        if response.should_close() && !self.busy {
            self.pending = None;
            self.closing_all = false;
            self.word.canvas.want_focus = true;
        }
    }
}
fn primary(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ribbon::primary(ui,label,true)
}
