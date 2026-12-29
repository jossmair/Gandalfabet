//! Compact controls keep the writing surface in the foreground.
use super::*;
use gandalfabet::blocks;
pub(super) const MUTED: Color32 = Color32::from_rgb(71, 86, 108);
const LINE: Color32 = Color32::from_rgb(223, 230, 239);
impl App {
    fn interface_modes(&mut self, ui: &mut egui::Ui) {
        for (mode, icon, help) in [
            (InterfaceMode::Simplified, "mode-simple", "Mode simplifié : écriture et commandes essentielles"),
            (InterfaceMode::Intermediate, "mode-intermediate", "Mode intermédiaire : mise en forme, insertion et outils de matière"),
            (InterfaceMode::Expert, "mode-expert", "Mode expert : interface complète"),
        ] {
            let selected = self.prefs.interface_mode == mode;
            if control(ui, icon, "", help, selected).clicked() && !selected {
                if self.draw.active {
                    self.draw.toggle(&self.word.session, self.active_id);
                }
                self.prefs.interface_mode = mode;
                self.remember();
            }
        }
    }

    pub(super) fn learning_ribbon(&mut self, root: &mut egui::Ui) {
        let ctx = root.ctx().clone();
        let simple = self.prefs.interface_mode == InterfaceMode::Simplified;
        egui::Panel::top("learning-ribbon").exact_size(44.)
            .frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(6.))
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    let reserved = if simple { 76. } else { 240. };
                    let width = (ui.available_width() - reserved).max(390.);
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, 32.),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(width);
                            ui.spacing_mut().item_spacing.x = 3.;
                            self.writing_tools(ui);
                        },
                    );
                    if !simple {
                        ui.menu_button("Insérer", |ui| {
                            ui.horizontal_wrapped(|ui| self.insertion_tools(ui, &ctx));
                        });
                        if control(ui, "edu-tools", "Outils", "Outils de la matière", self.tools).clicked() {
                            self.tools = !self.tools;
                            self.prefs.tools = self.tools;
                            self.remember();
                        }
                    }
                    if control(ui, "book", "DYS", "Aides à la lecture et à l’écriture", self.dys.toolbar).clicked() {
                        self.dys.toolbar = !self.dys.toolbar;
                        self.dys.whole = self.word.session.sel.is_collapsed();
                    }
                });
            });
        self.fit_compact_page(&ctx);
    }

    pub(super) fn header_bar(&mut self, root: &mut egui::Ui) {
        let ctx = root.ctx().clone();
        let compact = ctx.content_rect().width() < 1120.;
        let bg = if self.school.banner_visible() {
            self.school.banner_background()
        } else {
            wordcraft_doc::props::Rgb(248, 250, 254)
        };
        egui::Panel::top("identity")
            .exact_size(54.)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(bg.0, bg.1, bg.2))
                    .inner_margin(egui::Margin::symmetric(12, 6)),
            )
            .show(root, |ui| {
                egui::Image::from_bytes("bytes://workspace-banner", gandalfabet::subjects::BANNER_BG)
                    .tint(Color32::from_white_alpha(140))
                    .paint_at(ui, ui.max_rect().expand2(egui::vec2(12., 6.)));
                let title_drag = ui.interact(ui.max_rect(), ui.id().with("window-title-drag"), egui::Sense::click_and_drag());
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("window-title-drag-rect"), title_drag.rect));
                if title_drag.drag_started_by(egui::PointerButton::Primary) { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
                if title_drag.double_clicked() { let max=ctx.input(|i|i.viewport().maximized.unwrap_or(false));ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max)); }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.;
                    let brand_width = if compact { 104. } else { 174. };
                    let brand_height = if compact { 28. } else { 42. };
                    let identity = ui
                        .allocate_ui_with_layout(
                            egui::vec2(brand_width, 40.),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add(
                                    egui::Image::new(egui::include_image!(
                                        "../../assets/gandalfabet-logo.png"
                                    ))
                                    .fit_to_exact_size(egui::vec2(brand_width - 5., brand_height))
                                    .alt_text(gandalfabet::APP_NAME),
                                );
                            },
                        )
                        .response
                        .on_hover_text(gandalfabet::APP_TITLE);
                    let drag = identity.interact(egui::Sense::click_and_drag());
                    if drag.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if drag.double_clicked() {
                        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                    }
                    let subject_width = if compact { 132. } else { 209. };
                    let right = subject_width + 103. + 111.;
                    let actions = (ui.available_width() - right - 8.).max(150.);
                    ui.allocate_ui_with_layout(
                        egui::vec2(actions, 36.),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(actions);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x=3.;
                                let simple = self.prefs.interface_mode == InterfaceMode::Simplified;
                                let labels=actions>=650.;
                                if action(ui,"new",if labels{"Nouveau"}else{""},"Nouveau document · Ctrl+N",!self.busy).clicked(){self.request(Action::New,&ctx);}
                                if action(ui,"open",if labels{"Ouvrir"}else{""},"Ouvrir · Ctrl+O",!self.busy).clicked(){self.pick(Pick::Open,&ctx);}
                                if action(ui,"save",if labels{"Enregistrer"}else{""},"Enregistrer · Ctrl+S",!self.busy).clicked(){self.save(false,&ctx);}
                                if control(ui,"undo","","Annuler · Ctrl+Z",false).clicked(){self.command("edit.undo",json!({}));}
                                if control(ui,"redo","","Rétablir · Ctrl+Y",false).clicked(){self.command("edit.redo",json!({}));}
                                if !simple && control(ui,"edu-spelling",if actions>=850.{"Orthographe"}else{""},"Orthographe et mots · F7",false).clicked(){self.open_proof(&ctx);}
                                if action(ui,"pdf","","Exporter en PDF",!self.busy).clicked(){self.dialog=Some(dialogs::Dialog::PdfExport{aids:self.prefs.pdf_aids});}
                                if !simple && action(ui,"print","","Imprimer · Ctrl+P",!self.busy).clicked(){self.print_dialog(&ctx);}
                                if !simple && control(ui,"focus","","Concentration · F11",false).clicked(){self.focus=true;}
                                let menu = ui.menu_button("…", |ui| {
                                    if ui.button("Mises à jour…").clicked() {
                                        self.dialog = Some(dialogs::Dialog::Updates);
                                        ui.close();
                                    }
                                    if !simple { ui.separator(); self.more_menu(ui,&ctx); }
                                });
                                if self.updates.notice() {
                                    ui.painter().circle_filled(menu.response.rect.right_top(), 4., Color32::from_rgb(116,75,169));
                                    menu.response.on_hover_text("Mise à jour disponible");
                                }
                            });
                        },
                    );
                    ui.allocate_ui_with_layout(
                        egui::vec2(right, 36.),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            self.interface_modes(ui);
                            let mut subject = self.school.subject.clone();
                            egui::ComboBox::from_id_salt("subject")
                                .width(subject_width)
                                .height(420.)
                                .selected_text(RichText::new(&subject).size(13.))
                                .show_ui(ui, |ui| {
                                    for name in core::SUBJECTS {
                                        ui.selectable_value(&mut subject, (*name).into(), *name);
                                    }
                                });
                            if subject != self.school.subject {
                                let mut school = self.school.clone();
                                if subject == core::BLANK {
                                    school.show_banner = false;
                                } else if school.subject == core::BLANK {
                                    school.show_banner = true;
                                }
                                school.subject = subject;
                                let r = core::update_header(&mut self.word.session, &school);
                                self.message(r, "Matière actualisée");
                            }
                            if window_button(ui, "minimize", "Réduire").clicked() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                            }
                            if window_button(ui, "maximize", "Agrandir ou restaurer").clicked() {
                                let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                            }
                            if window_button(ui, "close", "Fermer").clicked() {
                                self.request(Action::Close, &ctx);
                            }
                        },
                    );
                });
            });
    }
    pub(super) fn editing_bar(&mut self, root: &mut egui::Ui) {
        if root.ctx().content_rect().width()<950.{self.compact_editing_bar(root);return;}
        root.ctx().data_mut(|d|{d.remove::<f32>(egui::Id::new(("compact-auto-width",self.active_id)));});
        let ctx = root.ctx().clone();
        egui::Panel::top("editing")
            .exact_size(44.)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(12, 5)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.;
                    for (i, label) in ["Écrire", "Insérer", "Page"].iter().enumerate() {
                        let selected = self.ribbon_tab == i;
                        let tab = ui.add_sized(
                            [if i == 1 { 61. } else { 55. }, 32.],
                            egui::Button::new(RichText::new(*label).size(12.).color(if selected {
                                BLUE
                            } else {
                                MUTED
                            }))
                            .fill(Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(6.),
                        );
                        if selected {
                            ui.painter().line_segment(
                                [
                                    tab.rect.left_bottom() + egui::vec2(10., -1.),
                                    tab.rect.right_bottom() + egui::vec2(-10., -1.),
                                ],
                                egui::Stroke::new(2., BLUE),
                            );
                        }
                        if tab.clicked() {
                            self.ribbon_tab = i;
                        }
                    }
                    ui.separator();
                    let selected_box = blocks::selected(&self.word.session);
                    let tool_tab = self.ribbon_tab != 0;
                    let reserve = if tool_tab { 236. } else { 383. };
                    let available = (ui.available_width() - reserve
                        - if selected_box { 40. } else { 0. }).max(100.);
                    ui.allocate_ui_with_layout(
                        egui::vec2(available, 32.),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.set_min_width(available);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x=3.;
                                match self.ribbon_tab {
                                    0=>self.writing_tools(ui),
                                    1 => self.insertion_tools(ui, &ctx),
                                    _ => self.page_tools(ui, &ctx),
                                }
                            });
                        },
                    );
                    if selected_box
                        && control(
                            ui,
                            "delete",
                            "",
                            "Supprimer l’encadré et son contenu · Annuler avec Ctrl+Z",
                            false,
                        )
                        .clicked()
                    {
                        let r = blocks::delete(&mut self.word.session);
                        self.message(r, "Encadré supprimé · Ctrl+Z pour annuler");
                    }
                    let text_box=control(ui,"edu-text-box","","Insérer un bloc de texte · déplaçable et redimensionnable",false);ctx.data_mut(|d|d.insert_temp(egui::Id::new("text-box-button-rect"),text_box.rect));if text_box.clicked(){let r=gandalfabet::text_box::insert(&mut self.word.session);self.message(r.map(|_|()),"Bloc de texte ajouté · écris à l’intérieur");self.draw.active=false;self.word.canvas.want_focus=true;}
                    let library=control(ui,"edu-library","","Bibliothèque de cartes et illustrations",false);ctx.data_mut(|d|d.insert_temp(egui::Id::new("library-ribbon-rect"),library.rect));if library.clicked(){self.subject_action(29,&ctx);}
                    let draw=control(ui,"drawing",if tool_tab { "" } else { "Dessin" },"Dessiner directement sur la feuille",self.draw.active);
                    ctx.data_mut(|d|d.insert_temp(egui::Id::new("drawing-button-rect"),draw.rect));
                    if draw.clicked(){self.draw.toggle(&self.word.session,self.active_id);self.word.canvas.want_focus=false;draw.request_focus();}
                    let dys = control(
                        ui,
                        "book",
                        if tool_tab { "" } else { "DYS" },
                        "Aides à la lecture et à l’écriture",
                        self.dys.toolbar,
                    );
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(egui::Id::new("dys-button-rect"), dys.rect));
                    if dys.clicked() {
                        self.dys.toolbar = !self.dys.toolbar;
                        self.dys.whole = self.word.session.sel.is_collapsed();
                    }
                    if control(
                        ui,
                        "header",
                        if tool_tab { "" } else { "Bandeau" },
                        "Matière, chapitre, date et cases du bandeau",
                        false,
                    )
                    .clicked()
                    {
                        self.dialog = Some(dialogs::Dialog::Header(self.school.clone()));
                    }
                    if control(
                        ui,
                        "panel",
                        if tool_tab { "" } else { "Outils" },
                        "Afficher ou masquer les outils de matière",
                        self.tools,
                    )
                    .clicked()
                    {
                        self.tools = !self.tools;
                        self.prefs.tools = self.tools;
                        self.remember();
                    }
                });
            });
    }
    fn compact_editing_bar(&mut self,root:&mut egui::Ui){
        let ctx=root.ctx().clone();
        egui::Panel::top("compact-editing").exact_size(44.).frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(6.)).show(root,|ui|{ui.horizontal(|ui|{
            let format=ui.menu_button("Mise en forme",|ui|{ui.set_max_width(620.);ui.horizontal_wrapped(|ui|self.writing_tools(ui));});ctx.data_mut(|d|d.insert_temp(egui::Id::new("compact-format-menu"),format.response.rect));
            ui.menu_button("Insérer",|ui|{ui.set_max_width(620.);ui.horizontal_wrapped(|ui|self.insertion_tools(ui,&ctx));});
            ui.menu_button("Page",|ui|{ui.set_max_width(620.);ui.horizontal_wrapped(|ui|self.page_tools(ui,&ctx));});
            if control(ui,"drawing","Dessin","Dessiner sur la page",self.draw.active).clicked(){self.draw.toggle(&self.word.session,self.active_id);}
            if control(ui,"book","DYS","Aides DYS",self.dys.toolbar).clicked(){self.dys.toolbar=!self.dys.toolbar;}
            if control(ui,"layout","Bandeau","Modifier le bandeau",false).clicked(){self.dialog=Some(dialogs::Dialog::Header(self.school.clone()));}
            if control(ui,"edu-tools","Outils","Outils de la matière",self.tools).clicked(){self.tools=!self.tools;}
        });});
        self.fit_compact_page(&ctx);
    }

    fn fit_compact_page(&mut self, ctx: &egui::Context) {
        let width = ctx.content_rect().width();
        let key = egui::Id::new(("compact-auto-width", self.active_id));
        if width >= 950. {
            ctx.data_mut(|data| { data.remove::<f32>(key); });
        } else if ctx.data(|data| data.get_temp::<f32>(key)) != Some(width) {
            self.command("view.pageWidth", json!({}));
            ctx.data_mut(|data| data.insert_temp(key, width));
        }
    }
    fn writing_tools(&mut self, ui: &mut egui::Ui) {
        let state = self
            .word
            .session
            .run("format.state", &json!({}))
            .unwrap_or_default();
        if let Some(name) = state.get("font").and_then(|v| v.as_str()) {
            if ["Arial", "Borel", "OpenDyslexic"].contains(&name) {
                self.font = name.into();
            }
        }
        if let Some(size) = state.get("size").and_then(|v| v.as_f64()) {
            self.size = size as f32;
        }
        let mut font = self.font.clone();
        egui::ComboBox::from_id_salt("font")
            .width(116.)
            .selected_text(if font == "Borel" { "Cursive" } else { &font })
            .show_ui(ui, |ui| {
                for name in ["Arial", "OpenDyslexic", "Borel"] {
                    ui.selectable_value(
                        &mut font,
                        name.into(),
                        if name == "Borel" { "Cursive" } else { name },
                    );
                }
            });
        if font != self.font {
            self.font = font.clone();
            self.command("format.font", json!({"name":font}));
        }
        let old = self.size;
        let combo = egui::ComboBox::from_id_salt("font-size-dropdown")
            .height(320.)
            .width(68.)
            .selected_text(format!("{} pt", self.size))
            .show_ui(ui, |ui| {
                for value in [
                    10., 11., 12., 14., 16., 18., 20., 22., 24., 28., 32., 36., 40., 48., 60., 72.,
                ] {
                    let option = ui.selectable_value(&mut self.size, value, format!("{value} pt"));
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(
                            egui::Id::new(("font-size-option", value as u32)),
                            option.rect,
                        )
                    });
                }
                ui.separator();
                ui.label("Taille personnalisée");
                ui.add(
                    egui::DragValue::new(&mut self.size).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok())
                        .range(8. ..=72.)
                        .suffix(" pt"),
                );
            });
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                egui::Id::new("font-size-dropdown-rect"),
                combo.response.rect,
            )
        });
        if self.size != old {
            self.command("format.size", json!({"size":self.size}));
        }
        ui.separator();
        for (icon, id, label, key) in [
            ("bold", "format.bold", "Gras", "bold"),
            ("italic", "format.italic", "Italique", "italic"),
            ("underline", "format.underline", "Souligné", "underline"),
        ] {
            let active = state.get(key).is_some_and(|v| {
                v.as_bool() == Some(true) || v.as_str().is_some_and(|s| s != "none")
            });
            if control(ui, icon, "", label, active).clicked() {
                self.command(id, json!({}));
            }
        }
        if control(ui, "textcolor", "", "Couleur du texte", false).clicked() {
            self.dialog = Some(dialogs::Dialog::Colors);
        }
        ui.menu_button(egui::Image::new(egui::include_image!("../../assets/learning-icons/highlight.svg")).fit_to_exact_size(egui::vec2(22.,22.)),|ui|{
            ui.label("Surlignage");

            for(name,color)in[("Jaune","yellow"),("Vert","brightGreen"),("Turquoise","turquoise"),("Rose","pink"),("Enlever le surlignage","none")]{
                if control(ui,"edu-highlight",name,name,false).clicked(){self.command("format.highlight",json!({"color":color}));ui.close();}
            }
        }).response.on_hover_text("Surligner le texte");
        ui.separator();
        let widths=[100.,35.,35.,35.,35.,35.,35.,35.];
        let budget=ui.available_width();
        let total: f32=widths.iter().sum();
        let mut visible=0;
        let mut used=0.;
        for width in widths {if total<=budget || used+width+46.<=budget {visible+=1;used+=width;}else{break;}}
        ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("paragraph-visible-count"),visible));
        for i in 0..visible {self.paragraph_control(ui,i);}
        if visible<8 {
            let menu=ui.menu_button(egui::Image::new(egui::include_image!("../../assets/school-icons/overflow-format.svg")).fit_to_exact_size(egui::vec2(28.,24.)),|ui|{
                ui.horizontal(|ui|{for i in visible..8 {self.paragraph_control(ui,i);}});
            });
            ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("paragraph-overflow-menu"),menu.response.rect));
            menu.response.on_hover_text("Autres commandes de mise en forme");
        }
    }
    fn paragraph_control(&mut self,ui:&mut egui::Ui,index:usize){
        if index==0 {
        let current = self
            .word
            .session
            .doc
            .para_at(&self.word.session.sel.focus)
            .and_then(|p| p.props.style.as_deref())
            .unwrap_or("Normal")
            .to_string();
        let label = match current.as_str() {
            "Heading1" => "Titre 1",
            "Heading2" => "Titre 2",
            "Quote" => "Citation",
            core::CHAPTER => "Titre",
            _ => "Normal",
        };
        egui::ComboBox::from_id_salt("paragraph-style")
            .width(94.)
            .selected_text(label)
            .show_ui(ui, |ui| {
                for (name, style) in [
                    ("Normal", "Normal"),
                    ("Titre 1", "Heading1"),
                    ("Titre 2", "Heading2"),
                    ("Citation", "Quote"),
                ] {
                    if ui.selectable_label(current == style, name).clicked() {
                        if style == "Normal" {
                            self.normal_text();
                        } else {
                            self.command("para.style", json!({"style":style}));
                        }
                        ui.close();
                    }
                }
            });
            return;
        }
        if index==1 {
            if control(ui,"clear-format","","Effacer la mise en forme du texte ou du titre",false).clicked(){self.normal_text();}
            return;
        }
        let (icon,id,label)=[
            ("alignleft","para.alignLeft","Aligner à gauche"),
            ("aligncenter","para.alignCenter","Centrer"),
            ("alignright","para.alignRight","Aligner à droite"),
            ("alignjustify","para.justify","Justifier"),
            ("list","para.bullets","Liste à puces"),
            ("numbered","para.numbering","Liste numérotée"),
        ][index-2];
        if control(ui,icon,"",label,false).clicked(){self.command(id,json!({}));}
    }

    fn normal_text(&mut self) {
        let r = core::clear_formatting(&mut self.word.session);
        self.message(r, "Texte normal · mise en forme retirée");
    }
    fn insertion_tools(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let labels = ui.available_width() >= 900.;
        ui.menu_button("Encadré ▾", |ui| self.box_menu(ui));
        for (icon, label, action) in [
            ("image", "Images", 29),
            ("table", "Tableau", 6),
            ("formula", "Formule", 8),
            ("symbol", "Symbole", 3),
            ("figure", "Géométrie", 5),
                            ("blocks", "Blocs", 33),
            ("graph", "Graphique", 7),
            ("timeline", "Frise", 9),
        ] {
            if control(ui, icon, if labels { label } else { "" }, label, false).clicked() {
                self.subject_action(action, ctx);
            }
        }
        if control(ui, "ocr", if labels { "OCR" } else { "" }, "Reconnaître le texte d’une image", false).clicked() {
            self.recognize(ctx);
        }
        if control(ui, "page", if labels { "Saut" } else { "" }, "Insérer un saut de page", false).clicked() {
            self.command("insert.pageBreak", json!({}));
        }
    }
    fn page_tools(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let labels = ui.available_width() >= 880.;
        let current = gandalfabet::paper::current(&self.word.session.doc);
        let mut chosen = current;
        let name = gandalfabet::paper::NAMES.get(current).copied().unwrap_or("Blanc");
        egui::ComboBox::from_id_salt("page-background")
            .selected_text(format!("Fond de page · {name}"))
            .show_ui(ui, |ui| {
                for (index, name) in gandalfabet::paper::NAMES.iter().enumerate() {
                    ui.selectable_value(&mut chosen, index, *name);
                }
            });
        if chosen != current {
            let result = gandalfabet::paper::apply(&mut self.word.session, chosen);
            self.message(result, "Fond de page modifié · Ctrl+Z pour annuler");
        }
        let wide = gandalfabet::page_setup::landscape(&self.word.session);
        for (value, label) in [(false, "Portrait"), (true, "Paysage")] {
            if control(
                ui,
                "layout",
                label,
                if value { "Passer en paysage" } else { "Passer en portrait" },
                wide == value,
            )
            .clicked()
            {
                let result = gandalfabet::page_setup::set_orientation(&mut self.word.session, value);
                self.message(result, "Orientation modifiée · taille du texte conservée");
            }
        }
        if control(
            ui,
            "layout",
            if labels { "Marges et espacement" } else { "" },
            "Marges, interligne et caractères",
            false,
        )
        .clicked()
        {
            self.subject_action(20, ctx);
        }
        if control(
            ui,
            "pages",
            if labels { "Pages" } else { "" },
            "Vignettes des pages",
            self.pages.visible,
        )
        .clicked()
        {
            self.pages.visible = !self.pages.visible;
            self.prefs.pages = self.pages.visible;
            self.remember();
        }
        if control(ui, "zoom", if labels { "Largeur" } else { "" }, "Ajuster la page à la largeur", false).clicked() {
            self.command("view.pageWidth", json!({}));
        }
        if control(
            ui,
            "settings",
            if labels { "Confort" } else { "" },
            "Profils et préférences de lecture",
            false,
        )
        .clicked()
        {
            self.dialog = Some(dialogs::Dialog::Accessibility);
        }
        if control(
            ui,
            "focus",
            if labels { "Concentration" } else { "" },
            "Mode concentration · F11",
            false,
        )
        .clicked()
        {
            self.focus = true;
        }
    }
    fn more_menu(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if control(ui,"search","Rechercher / remplacer","Chercher un mot dans ce cours · Ctrl+F",false).clicked(){self.dialog=Some(dialogs::Dialog::Search);ui.close();}
        if control(ui,"edu-mind-map","Carte mentale","Créer ou modifier une carte d’idées",false).clicked(){let m=gandalfabet::diagrams::selected(&self.word.session).map(|(_,m)|m).unwrap_or_default();self.dialog=Some(dialogs::Dialog::Diagram(m.into()));ui.close();}
        if control(ui,"edu-cards","Réviser mon cours","Cartes à révéler depuis les encadrés",false).clicked(){self.open_study();ui.close();}
        if ui.button("Insérer ou actualiser le sommaire").on_hover_text("Construit depuis les styles Titre 1 et Titre 2").clicked(){let result=core::insert_contents(&mut self.word.session);self.message(result,"Sommaire actualisé");ui.close();}
        ui.label(RichText::new("DOCUMENT").size(10.).color(MUTED));
        if ui.button("Enregistrer sous…   Ctrl+Maj+S").clicked() {
            self.save(true, ctx);
            ui.close();
        }
        for ext in ["odt", "docx"] {
            if ui
                .button(format!("Exporter une copie {}…", ext.to_uppercase()))
                .clicked()
            {
                self.pick(Pick::Export(ext.into()), ctx);
                ui.close();
            }
        }
        ui.separator();
        if ui.button("Orthographe et prédiction…   F7").clicked(){self.open_proof(ctx);ui.close();}
        if ui.button("Mon confort d’écriture…").clicked() {
            self.dialog = Some(dialogs::Dialog::Accessibility);
            ui.close();
        }
        if ui.button("Ranger avec Organisator…").clicked() {
            self.dialog = Some(dialogs::Dialog::organizer());
            ui.close();
        }
        if ui.button("Mode d’emploi…").clicked() {
            self.dialog = Some(dialogs::Dialog::Help);
            ui.close();
        }
    }
    fn box_menu(&mut self, ui: &mut egui::Ui) {
        if blocks::selected(&self.word.session)
            && quick(ui, "delete", "Supprimer cet encadré").clicked()
        {
            let r = blocks::delete(&mut self.word.session);
            self.message(r, "Encadré supprimé · Ctrl+Z pour annuler");
            ui.close();
        }
        for title in blocks::TEMPLATES {
            if box_card(ui, title).clicked() {
                let r = blocks::insert(&mut self.word.session, title);
                self.message(r, "Encadré ajouté");
                ui.close();
            }
        }
        ui.separator();
        if ui.button("Personnaliser l’encadré…").clicked() {
            match blocks::appearance(&self.word.session) {
                Ok(s) => self.dialog = Some(dialogs::Dialog::Box(s)),
                Err(e) => self.status = format!("Action impossible : {e}"),
            };
            ui.close();
        }
        for (down, label) in [(false, "Monter l’encadré"), (true, "Descendre l’encadré")] {
            if ui.button(label).clicked() {
                let r = blocks::move_box(&mut self.word.session, down);
                self.message(r, "Encadré déplacé");
                ui.close();
            }
        }
        if ui.button("Retirer le cadre, garder le texte").clicked() {
            let r = blocks::remove_frame(&mut self.word.session);
            self.message(r, "Cadre retiré");
            ui.close();
        }
    }
    pub(super) fn subject_tools(&mut self, root: &mut egui::Ui) {
        let ctx = root.ctx().clone();
        egui::Panel::right("subject-tools")
            .exact_size(248.)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(248, 250, 253))
                    .inner_margin(12.),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Outils du cours").size(16.).strong());
                        let c = self.school.color();
                        ui.label(
                            RichText::new(&self.school.subject)
                                .size(11.)
                                .color(Color32::from_rgb(c.0, c.1, c.2)),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if control(ui, "close", "", "Fermer les outils", false).clicked() {
                            self.tools = false;
                            self.prefs.tools = false;
                            self.remember();
                        }
                    });
                });
                ui.add_space(8.);
                let browse_id = ui.id().with(("tool-subject", &self.school.subject));
                let mut subject = ctx.data(|d| d.get_temp::<String>(browse_id))
                    .unwrap_or_else(|| self.school.subject.clone());
                let previous = subject.clone();
                egui::ComboBox::from_id_salt("browse-tools")
                    .width(ui.available_width()-8.)
                    .selected_text(&subject)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut subject, self.school.subject.clone(), format!("Cours · {}", self.school.subject));
                        ui.separator();
                        for &name in core::SUBJECTS {
                            if name != self.school.subject && name != core::BLANK && name != "Autre matière" {
                                ui.selectable_value(&mut subject, name.to_owned(), name);
                            }
                        }
                    }).response.on_hover_text("Explorer les outils sans modifier la matière du document");
                if previous != subject { ctx.data_mut(|d| d.insert_temp(browse_id, subject.clone())); }
                if subject != self.school.subject && ui.link("Revenir aux outils du cours").clicked() {
                    subject = self.school.subject.clone();
                    ctx.data_mut(|d| d.remove::<String>(browse_id));
                }
                let section_id=egui::Id::new("subject-section");let mut section=ctx.data(|d|d.get_temp::<usize>(section_id)).unwrap_or(if std::env::var("GANDALFABET_QA_DIALOG").as_deref()==Ok("helpers"){1}else{0});
                let old_section = section;
                ui.horizontal(|ui|{for(i,(icon,label))in [("edu-tools","Outils"),("edu-sheets","Fiches"),("edu-cards","Encadrés")].iter().enumerate(){let response=section_tab(ui,icon,label,section==i);if response.clicked(){section=i;}ctx.data_mut(|d|d.insert_temp(egui::Id::new(("subject-section",i)),response.rect));}});ctx.data_mut(|d|{d.insert_temp(section_id,section);d.insert_temp(egui::Id::new("help-sheets-expanded"),false);});
                ui.separator();
                let filter_id = browse_id.with("filter");
                let mut filter = ctx.data(|d| d.get_temp::<String>(filter_id)).unwrap_or_default();
                if previous != subject || section != old_section { filter.clear(); }
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut filter).hint_text("Rechercher dans la matière").desired_width(ui.available_width()-40.).char_limit(64));
                    if !filter.is_empty() && control(ui,"close","","Effacer la recherche",false).clicked() { filter.clear(); }
                });
                ctx.data_mut(|d| d.insert_temp(filter_id,filter.clone()));
                let query = search_key(&filter);
                let searching = !query.is_empty();
                let mut found = false;
                let scroll=egui::ScrollArea::vertical().id_salt((&subject,section,searching)).auto_shrink([false,false]).show(ui, |ui| {
                    if section==0 || searching {
                    let mut tools: Vec<(&str, &str, u8)> = match subject.as_str() {
                        "Français" => vec![("book","Lecture",54), ("chapter","Récit",55), ("table","Conjugaison",56), ("quote","Citation",28), ("vocabulary","Vocabulaire",23), ("source","Source",12)],
                        "Mathématiques" => vec![("edu-superscript","Exposant",52),("edu-subscript","Indice",53),
                            ("calculation", "Opération posée", 30),
                            ("table", "Proportionnalité", 31),
                            ("units", "Conversions", 32),
                            ("fraction", "Fraction", 0),
                            ("root", "Racine carrée", 1),
                            ("power", "Puissance", 2),
                            ("symbol", "Symboles", 3),
                            ("figure", "Géométrie", 5),
                            ("blocks", "Blocs", 33),
                            ("table", "Tableau", 6),
                            ("graph", "Graphique", 7),
                            ("lab-number-line","Droite graduée",41),("lab-fractions","Fractions visuelles",42),("lab-fractions","Disque de fraction",43),("lab-tree","Probabilités",44),("lab-instruments","Rapporteur",47),("lab-instruments","Équerre",48),("graph","Statistiques",51),("lab-net","Patrons",49),("lab-transform","Transformations",50),
                        ],
                        "EMC" => vec![("quote","Débat argumenté",34),("source","Droits et devoirs",35),("vocabulary","Vocabulaire",23),("image","Document",10)],
                        "Anglais" => vec![("table","Conjugaison",38),("table","Verbes irréguliers",36),("symbol","Phonétique",3),("vocabulary","Vocabulaire",23),("quote","Dialogue",37),("image","Image",10)],
                        "Espagnol" | "Allemand" => vec![("table","Conjugaison",38),("symbol","Caractères",3),("vocabulary","Vocabulaire",23),("quote","Dialogue",37),("image","Image",10)],
                        "Histoire-géographie" => vec![
                            ("timeline", "Frise", 9),
                            ("map", "Carte", 29),
                            ("legend", "Légende", 11),
                            ("source", "Source", 12),
                            ("image", "Image", 10),
                            ("book", "Notion clé", 13),
                        ],
                        "SVT" => vec![("edu-superscript","Exposant",52),("edu-subscript","Indice",53),
                            ("diagram", "Schéma", 29),
                            ("legend", "Légende", 11),
                            ("image", "Image", 10),
                            ("observation", "Observer", 14),
                            ("hypothesis", "Hypothèse", 15),
                            ("results", "Résultats", 16),
                            ("conclusion", "Conclusion", 17),
                            ("table", "Tableau", 6),
                        ],
                        "Technologie" => vec![("lab-circuit","Circuit électrique",45),("edu-mind-map","Algorigramme",39),("source","Cahier des charges",40),("blocks","Blocs",33),("table","Tableau",6),("image","Schéma",29)],
                        "Physique-chimie" => vec![("edu-superscript","Exposant",52),("edu-subscript","Indice",53),("lab-circuit","Circuit électrique",45),
                            ("units", "Convertir", 19),
                            ("table", "Tableau d’unités", 32),
                            ("formula", "Formule", 8),
                            ("diagram", "Schéma", 29),
                            ("table", "Tableau", 6),
                            ("hypothesis", "Hypothèse", 15),
                            ("results", "Résultats", 16),
                            ("conclusion", "Conclusion", 17),
                            ("graph", "Graphique", 7),
                        ],
                        "Arts plastiques" => vec![
                            ("image", "Image", 10),
                            ("legend", "Légende", 11),
                            ("layout", "Mise en page", 20),
                            ("frame", "Encadré", 13),
                            ("palette", "Couleur", 21),
                            ("search", "Observer", 14),
                        ],
                        "Éducation musicale" => vec![
                            ("headphones", "Fiche d’écoute", 22),
                            ("music", "Image de partition", 10),
                            ("vocabulary", "Vocabulaire", 23),
                            ("frame", "Encadré", 13),
                            ("list", "Liste", 24),
                            ("note", "Note", 25),
                        ],
                        _ => vec![
                            ("chapter", "Titre", 26),
                            ("source", "Texte normal", 27),
                            ("quote", "Citation", 28),
                            ("vocabulary", "Vocabulaire", 23),
                            ("image", "Image", 10),
                            ("list", "Liste", 24),
                        ],
                    };
                    for item in [("chapter","Titre",26),("source","Texte normal",27),("list","Liste",24),("table","Tableau",6),("image","Illustrations",10),("symbol","Symboles",3),("note","Note",25),("layout","Mise en page",20)] {
                        if !tools.iter().any(|t| t.2 == item.2) { tools.push(item); }
                    }
                    if searching { tools.retain(|t| search_key(t.1).contains(&query)); }
                    if !tools.is_empty() {
                        found = true;
                        if searching { ui.strong("Outils"); }
                    }
                    let columns=if ui.available_width()>=300.{3}else{2};
                    let tile_width=((ui.available_width()-6.*(columns-1)as f32)/columns as f32).max(88.);
                    egui::Grid::new("subject-grid")
                        .spacing([6., 6.])
                        .show(ui, |ui| {
                            for (i, (icon, label, action)) in tools.iter().enumerate() {
                                if tool_tile(ui, icon, label,tile_width).clicked() {
                                    self.browsed_action(*action, &subject, &ctx);
                                }
                                if i % columns == columns-1 {
                                    ui.end_row();
                                }
                            }
                        });
                    ui.add_space(12.);
                    
                    }
                    if section==1 || searching {
                            let mut sheets = gandalfabet::college_tools::for_subject(&subject)
                                .filter(|t| !searching || search_key(t.title).contains(&query)).peekable();
                            if sheets.peek().is_some() {
                                found = true;
                                if searching { ui.strong("Fiches"); }
                            } else if !searching { ui.label("Choisis une autre matière pour consulter ses fiches."); }
                            for tool in sheets {
                                let available = (ui.available_width() - 90.).max(70.);
                                let title = ui.painter().layout(tool.title.into(), egui::FontId::proportional(12.5), INK, available);
                                let height = (title.size().y + 22.).max(48.);
                                let r=ui.add_sized([ui.available_width(),height],egui::Button::new("").fill(Color32::WHITE).stroke(egui::Stroke::new(1.,LINE)).corner_radius(10.));
                                if r.hovered() || r.has_focus(){ui.painter().rect_filled(r.rect,10.,Color32::from_rgb(237,244,255));}
                                let badge=egui::Rect::from_center_size(egui::pos2(r.rect.left()+23.,r.rect.center().y),egui::vec2(28.,28.));
                                ui.painter().rect_filled(badge,8.,Color32::from_rgb(237,242,253));glyph::paint(ui,tool.icon,badge.shrink(5.));
                                ui.painter().galley(egui::pos2(r.rect.left()+45.,r.rect.center().y-title.size().y/2.),title,INK);
                                glyph::paint(ui,"edu-add",egui::Rect::from_center_size(r.rect.right_center()-egui::vec2(13.,0.),egui::vec2(20.,20.)));
                                let r=r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tool.help);
                                r.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        true,
                                        format!("Préparer la fiche : {}", tool.title),
                                    )
                                });
                                if r.clicked() {
                                    if tool.id == "proportion" {
                                        self.subject_action(31, &ctx);
                                    } else {
                                        self.dialog =
                                            Some(dialogs::Dialog::Worksheet(tool.id.into()));
                                    }
                                }
                            }
                    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("help-sheets-expanded"),true));
                    }
                    if section==0 && self.word.session.sel.focus.path.cell().is_some()
                        && !gandalfabet::blocks::selected(&self.word.session)
                        && gandalfabet::math_tables::selected(&self.word.session).is_none()
                    {
                        ui.horizontal_wrapped(|ui| {
                            if control(ui,"edu-row-add","Ligne","Ajouter une ligne",false).clicked() {
                                self.command("table.insertRowBelow", json!({}));
                            }
                            if control(ui,"edu-column-right-add","Colonne","Ajouter une colonne",false).clicked() {
                                self.command("table.insertColumnRight", json!({}));
                            }
                        });
                    }
                    if section==2 || searching {
                    if !searching {
                    ui.add_space(10.);
                    ui.label(
                        RichText::new("Encadrés du cours")
                            .size(13.)
                            .strong()
                            .color(INK),
                    );
                    ui.add_space(6.);
                    }
                    let titles: &[&str] = match subject.as_str() {
                        "Mathématiques" => &[
                            "Définition",
                            "Propriété",
                            "Théorème",
                            "Méthode",
                            "Remarque",
                            "Exercice",
                        ],
                        "SVT" => &[
                            "Observation",
                            "Hypothèse",
                            "Résultat",
                            "Conclusion",
                            "À retenir",
                            "Exercice",
                        ],
                        "Physique-chimie" | "Technologie" => &[
                            "Observation",
                            "Méthode",
                            "À retenir",
                            "Attention",
                            "Exemple",
                            "Exercice",
                        ],
                        _ => &[
                            "À retenir",
                            "Définition",
                            "Vocabulaire",
                            "Méthode",
                            "Exemple",
                            "Exercice",
                        ],
                    };
                    let mut cards = titles.iter().filter(|t| !searching || search_key(t).contains(&query)).peekable();
                    if cards.peek().is_some() {
                        found = true;
                        if searching { ui.strong("Encadrés"); }
                    }
                    for title in cards {
                        if box_card(ui, title).clicked() {
                            let r = blocks::insert(&mut self.word.session, title);
                            self.message(r, "Encadré ajouté");
                        }
                    }
                    }
                    if searching && !found { ui.label("Aucun résultat dans cette matière. Essaie un autre mot ou change de matière."); }
                    let fixed_banner = self
                        .word
                        .session
                        .sel
                        .focus
                        .path
                        .0
                        .first()
                        .and_then(|n| self.word.session.doc.body.get(*n as usize))
                        .and_then(|b| b.as_table())
                        .is_some_and(|t| t.props.geometry_locked);
                    if self.word.session.sel.focus.path.0.len() >= 4 && !fixed_banner {
                        if blocks::selected(&self.word.session) {
                            ui.add_space(10.);
                            if quick(ui, "delete", "Supprimer cet encadré").clicked() {
                                let r = blocks::delete(&mut self.word.session);
                                self.message(r, "Encadré supprimé · Ctrl+Z pour annuler");
                            }
                        }
                        ui.add_space(12.);
                        ui.separator();
                        ui.label(RichText::new("TABLEAU SÉLECTIONNÉ").size(10.).color(MUTED));
                        for (icon, label, id) in [
                            ("row", "Ajouter une ligne", "table.insertRowBelow"),
                            ("column", "Ajouter une colonne", "table.insertColumnRight"),
                            ("delete", "Supprimer la ligne", "table.deleteRow"),
                            ("delete", "Supprimer la colonne", "table.deleteColumn"),
                        ] {
                            if quick(ui, icon, label).clicked() {
                                self.command(id, json!({}));
                            }
                        }
                    }
                });
                super::scroll_hint::paint(ui,scroll.inner_rect,scroll.content_size.y>scroll.inner_rect.height()+scroll.state.offset.y+2.);
            });
    }
}
pub(super) fn control(
    ui: &mut egui::Ui,
    icon: &str,
    label: &str,
    help: &str,
    selected: bool,
) -> egui::Response {
    let label=if icon=="edu-cancel"{"Annuler"}else{label};
    let icon=if icon=="folder-save"{"folder"}else{icon};
    let text = ui
        .painter()
        .layout_no_wrap(label.into(), egui::FontId::proportional(12.), INK);
    let width = if label.is_empty() {
        32.
    } else {
        text.size().x + 38.
    };
    let r = ui.add_sized(
        [width, 32.],
        egui::Button::new("")
            .fill(if selected {
                Color32::from_rgb(232, 240, 255)
            } else {
                Color32::TRANSPARENT
            })
            .stroke(egui::Stroke::NONE)
            .corner_radius(6.),
    );
    if r.hovered() || r.is_pointer_button_down_on() {
        ui.painter()
            .rect_filled(r.rect, 6., if r.is_pointer_button_down_on(){Color32::from_rgb(206,224,255)}else{Color32::from_rgb(232,240,250)});
    }
    if selected{ui.painter().rect_stroke(r.rect.shrink(0.5),6.,egui::Stroke::new(1.2,BLUE),egui::StrokeKind::Inside);}
    glyph::paint(
        ui,
        icon,
        egui::Rect::from_center_size(
            egui::pos2(r.rect.left() + 16., r.rect.center().y),
            egui::vec2(19., 19.),
        ),
    );
    if !label.is_empty() {
        ui.painter().galley(
            egui::pos2(r.rect.left() + 32., r.rect.center().y - text.size().y / 2.),
            text,
            INK,
        );
    }
    glyph::focus(ui, &r);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), help));
    r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(help)
}
fn window_button(ui: &mut egui::Ui, icon: &str, label: &str) -> egui::Response {
    let r = ui.add_sized(
        [28., 32.],
        egui::Button::new("")
            .fill(Color32::TRANSPARENT)
            .stroke(egui::Stroke::NONE),
    );
    let down = r.is_pointer_button_down_on();
    let over = r.hovered() || r.has_focus();
    let bg = if icon == "close" {
        if down {
            Color32::from_rgb(184, 35, 45)
        } else {
            Color32::from_rgb(222, 51, 64)
        }
    } else if down {
        Color32::from_rgb(174, 202, 241)
    } else {
        Color32::from_rgb(213, 229, 251)
    };
    if over || down {
        ui.painter().rect_filled(r.rect, 5., bg);
    }
    let ink = if icon == "close" && (over || down) {
        Color32::WHITE
    } else {
        INK
    };
    let p = ui.painter();
    let c = r.rect.center();
    let stroke = egui::Stroke::new(1.2, ink);
    match icon {
        "close" => {
            p.line_segment([c + egui::vec2(-4., -4.), c + egui::vec2(4., 4.)], stroke);
            p.line_segment([c + egui::vec2(-4., 4.), c + egui::vec2(4., -4.)], stroke);
        }
        "minimize" => {
            p.line_segment([c + egui::vec2(-4.5, 3.), c + egui::vec2(4.5, 3.)], stroke);
        }
        _ => {
            if ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false)) {
                p.rect_stroke(
                    egui::Rect::from_center_size(c + egui::vec2(1.5, -1.5), egui::vec2(7., 7.)),
                    1.,
                    stroke,
                    egui::StrokeKind::Inside,
                );
                p.rect_filled(
                    egui::Rect::from_center_size(c + egui::vec2(-1., 1.), egui::vec2(7., 7.)),
                    1.,
                    if over || down {
                        bg
                    } else {
                        Color32::from_rgb(245, 248, 252)
                    },
                );
                p.rect_stroke(
                    egui::Rect::from_center_size(c + egui::vec2(-1., 1.), egui::vec2(7., 7.)),
                    1.,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            } else {
                p.rect_stroke(
                    egui::Rect::from_center_size(c, egui::vec2(9., 9.)),
                    1.,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
        }
    }
    ui.ctx().data_mut(|d| {
        d.insert_temp(
            egui::Id::new(("window-button-state", icon)),
            (over, down, r.rect),
        );
    });
    glyph::focus(ui, &r);
    if icon == "close" {
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new("ecr-close-rect"), r.rect));
    }
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(label)
}
fn tool_tile(ui: &mut egui::Ui, icon: &str, label: &str,width:f32) -> egui::Response {
    let r = ui.add_sized(
        [width, 76.],
        egui::Button::new("")
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(0.6, Color32::from_rgb(231, 235, 242)))
            .corner_radius(10.),
    );
    if r.hovered() {
        ui.painter()
            .rect_filled(r.rect, 10., Color32::from_rgb(236, 242, 253));
    }
    let badge = egui::Rect::from_center_size(
        egui::pos2(r.rect.center().x, r.rect.top() + 23.),
        egui::vec2(28., 28.),
    );
    glyph::paint(ui, icon, badge.shrink(3.));
    let mut job=egui::text::LayoutJob::simple(label.into(),egui::FontId::proportional(11.),INK,width-10.);
    job.halign=egui::Align::Center;job.wrap.break_anywhere=false;
    let text=ui.painter().layout_job(job);
    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("subject-tile",label)),(r.rect,text.size())));
    let text_at=egui::pos2(r.rect.center().x,r.rect.top()+43.);
    ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("subject-tile-text-bounds",label)),text.rect.translate(text_at.to_vec2())));
    ui.painter().galley(
        text_at,
        text,
        INK,
    );
    glyph::focus(ui, &r);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn quick(ui: &mut egui::Ui, icon: &str, label: &str) -> egui::Response {
    let r = ui.add_sized(
        [ui.available_width().min(224.), 31.],
        egui::Button::new("")
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(0.7, LINE))
            .corner_radius(6.),
    );
    if r.hovered() {
        ui.painter()
            .rect_filled(r.rect, 6., Color32::from_rgb(233, 241, 255));
    }
    glyph::paint(
        ui,
        icon,
        egui::Rect::from_center_size(
            egui::pos2(r.rect.left() + 17., r.rect.center().y),
            egui::vec2(18., 18.),
        ),
    );
    ui.painter().text(
        egui::pos2(r.rect.left() + 34., r.rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.),
        INK,
    );
    glyph::focus(ui, &r);
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label));
    r
}
pub(super) fn box_card(ui: &mut egui::Ui, title: &str) -> egui::Response {
    let theme = gandalfabet::pedagogy::theme(title);
    let rgb = |c: wordcraft_doc::props::Rgb| Color32::from_rgb(c.0, c.1, c.2);
    let r = ui.add_sized(
        [ui.available_width().min(224.), 36.],
        egui::Button::new("")
            .fill(rgb(theme.background))
            .stroke(egui::Stroke::NONE)
            .corner_radius(9.),
    );
    if r.hovered() {
        ui.painter().rect_stroke(
            r.rect.shrink(0.5),
            9.,
            egui::Stroke::new(1., rgb(gandalfabet::pedagogy::outline(theme.ink))),
            egui::StrokeKind::Inside,
        );
    }
    let accent =
        egui::Rect::from_min_size(r.rect.left_top() + egui::vec2(0., 9.), egui::vec2(2.5, 18.));
    ui.painter().rect_filled(accent, 2., rgb(theme.ink));
    glyph::paint(
        ui,
        theme.icon,
        egui::Rect::from_center_size(
            egui::pos2(r.rect.left() + 21., r.rect.center().y),
            egui::vec2(23., 23.),
        ),
    );
    ui.painter().text(
        egui::pos2(r.rect.left() + 42., r.rect.center().y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(12.),
        rgb(theme.ink),
    );
    glyph::focus(ui, &r);
    r.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            ui.is_enabled(),
            format!("Insérer un encadré {title}"),
        )
    });
    r.on_hover_text(format!("Encadrer la sélection ou créer un bloc {title}"))
}
/// Visible mouse handle drawn as six dots; independent of font glyph coverage.
pub(super) fn drag_handle(ui: &mut egui::Ui, label: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(28., 32.), egui::Sense::drag());
    if response.hovered() || response.dragged() {
        ui.painter()
            .rect_filled(rect, 8., Color32::from_rgb(224, 235, 255));
    }
    glyph::paint(ui,"edu-drag",rect.shrink(4.));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
        .on_hover_cursor(egui::CursorIcon::Grab)
        .on_hover_text(label)
}

/// Pictogram + short label, with an accessible name also on disabled controls.
pub(super) fn action(ui:&mut egui::Ui,icon:&str,label:&str,help:&str,enabled:bool)->egui::Response{
    ui.add_enabled_ui(enabled,|ui|{if !enabled{ui.set_opacity(0.45);}control(ui,icon,label,help,false)}).inner
}

fn section_tab(ui:&mut egui::Ui,icon:&str,label:&str,selected:bool)->egui::Response{
 let r=ui.add_sized([68.,48.],egui::Button::new("").selected(selected).corner_radius(9.));
 glyph::paint(ui,icon,egui::Rect::from_center_size(r.rect.center_top()+egui::vec2(0.,15.),egui::vec2(20.,20.)));
 ui.painter().text(r.rect.center_bottom()-egui::vec2(0.,10.),egui::Align2::CENTER_CENTER,label,egui::FontId::proportional(11.),INK);
 r.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,label));glyph::focus(ui,&r);
 r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(label)
}

/// A single primary action, retained in the same place across tool windows.
pub(super) fn primary(ui:&mut egui::Ui,label:&str,enabled:bool)->egui::Response{
 let r=ui.add_enabled(enabled,egui::Button::new(egui::RichText::new(format!("      {label}")).color(Color32::WHITE)).fill(if enabled{BLUE}else{Color32::from_rgb(163,180,210)}).corner_radius(10.).min_size(egui::vec2(42.,36.)));
 let badge=egui::Rect::from_center_size(egui::pos2(r.rect.left()+18.,r.rect.center().y),egui::vec2(23.,23.));
 ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("primary-action",label)),r.rect));
 let icon=if label=="Rechercher une mise à jour"{"edu-confirm"}else if label.starts_with("Télécharger"){"edu-save-confirm"}else if label.starts_with("Fermer et lancer")||label.starts_with("Copier les données"){"edu-confirm"}else if label.starts_with("Appliquer")||label=="Terminer"{"edu-confirm"}else if label.starts_with("Exporter"){"edu-export-confirm"}else if label.starts_with("Imprimer"){"edu-print-confirm"}else if label.starts_with("Remplacer")||label.starts_with("Enregistrer"){"edu-save-confirm"}else{"edu-insert-confirm"};glyph::paint(ui,icon,badge);
 r.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,enabled,label));glyph::focus(ui,&r);r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(label)
}

/// Shared icon toggle: visible active outline and a real accessible checked state.
pub(super) fn toggle(ui:&mut egui::Ui,icon:&str,label:&str,value:&mut bool)->egui::Response{
 let r=control(ui,icon,"",label,*value);
 ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new(("tool-toggle",label)),(r.rect,*value)));
 r.widget_info(||egui::WidgetInfo::selected(egui::WidgetType::Checkbox,ui.is_enabled(),*value,label));
 if r.clicked(){*value=!*value;}
 r
}

fn search_key(text: &str) -> String {
    text.trim().to_lowercase().chars().map(|c| match c {
        'é'|'è'|'ê'|'ë' => 'e', 'â'|'à' => 'a', 'ç' => 'c', 'î'|'ï' => 'i',
        'ô' => 'o', 'ù'|'û' => 'u', _ => c
    }).collect()
}

#[test]
fn search_accepts_unaccented_names() {
    assert_eq!(search_key("  GÉOMÉTRIE "), "geometrie");
    assert_eq!(search_key("Français"), "francais");
}
