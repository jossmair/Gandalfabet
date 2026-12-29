//! Accessible school workspace over Wordcraft; see vendor/wordcraft/ECRINATOR-PATCHES.md.

mod proof_tools;
mod study_tools;
mod diagram_tools;
mod school_workshop;

mod chart_canvas;
mod drawing_tools;
mod page_objects;
mod path_handles;
mod course_date;
mod ocr_tools;
mod scroll_hint;
mod college_panel;

mod contextual;

mod design_dialogs;
mod dys_ribbon;
mod dys_tools;

mod dialogs;
mod updates;

mod hourglass;

mod geometry_tools;
mod scratch_tools;
mod worksheet_tools;

mod library_picker;

mod math_canvas;
mod digit_tools;

mod math_page_drag;

mod math_table_tools;

mod organizer_panel;

mod pages;

mod ribbon;

mod subject_actions;

mod tabs;

mod tasks;

mod tool_fields;

mod visual_tools;

use crate::school_icons as glyph;

use gandalfabet::{
    core::{self, School},
    storage,
};

use eframe::egui::{self, Color32, Key, Modifiers, RichText};

use serde::{Deserialize, Serialize};

use serde_json::json;

use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};

use tasks::{Action, Event, Pick};

use wordcraft_engine::{Selection, Session};

use wordcraft_ui_egui::{Services, WordApp};

fn popup_stroke() -> egui::Stroke {
    egui::Stroke::new(1., Color32::from_rgb(116, 75, 169))
}

fn dialog_frame() -> egui::Frame {
    egui::Frame::new().fill(Color32::WHITE).stroke(popup_stroke())
}

const INK: Color32 = Color32::from_rgb(30, 49, 73);

const BLUE: Color32 = Color32::from_rgb(55, 113, 249);

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
enum InterfaceMode {
    Simplified,
    Intermediate,
    #[default]
    Expert,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]

struct Preferences {
    interface_mode: InterfaceMode,
    pages: bool,

    space: Option<PathBuf>,

    organize: bool,

    cream: bool,

    profile: usize,
    dys: gandalfabet::dys::Settings,

    tools: bool,
    pdf_aids: bool,
    prediction: bool,
    high_contrast: bool,
    interface_scale: u8,
}

pub struct App {
    proof:proof_tools::State,
    draw:drawing_tools::State,
    active_id: u64,

    tab_order: Vec<u64>,

    inactive: Vec<tabs::DocumentState>,

    closing_all: bool,

    word: WordApp,

    prefs: Preferences,

    school: School,

    path: Option<PathBuf>,

    file_job: Option<PathBuf>,

    stamp: Option<storage::Stamp>,

    last_routing: Option<(String, core::WorkKind)>,

    tx: Sender<Event>,

    rx: Receiver<Event>,

    busy: bool,

    status: String,

    focus: bool,

    tools: bool,

    updates: updates::Updater,
    dialog: Option<dialogs::Dialog>,

    pending: Option<Action>,

    recovery: PathBuf,

    recoveries: Vec<PathBuf>,

    last_backup: Instant,

    backup_rev: u64,

    font: String,

    size: f32,

    search: String,

    replace: String,

    printed: Vec<std::thread::JoinHandle<()>>,

    qa: Option<PathBuf>,

    frames: u32,

    closing: bool,

    ribbon_tab: usize,

    pages: pages::PagePane,
    dys: dys_tools::State,
}

impl App {
    pub fn new(ctx: &egui::Context, path: Option<PathBuf>, qa: Option<PathBuf>) -> Self {
        egui_extras::install_image_loaders(ctx);

        let data_error = std::fs::create_dir_all(storage::data_dir()).err();

        let mut prefs:Preferences = std::fs::read(storage::data_dir().join("preferences.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.organize=false;

        gandalfabet::verification::init_fonts();

        let school = School::default();

        let last_routing = Some((school.subject.clone(), school.work_kind()));

        let active_id = tabs::next_id();

        let doc = core::new_document(&school).unwrap_or_default();

        let word = tabs::editor(doc);

        let (tx, rx) = mpsc::channel();

        let recovery = storage::data_dir().join(format!(
            "recovery-{}-{}-{active_id}.ecr",
            std::process::id(),
            chrono::Local::now().timestamp_millis()
        ));

        let mut recoveries: Vec<PathBuf> = std::fs::read_dir(storage::data_dir())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|d| d.path())
            .filter(|p| {
                p.file_name()
                    .is_some_and(|s| s.to_string_lossy().starts_with("recovery-"))
                    && p.extension().is_some_and(|s| s == "ecr")
            })
            .collect();
        recoveries.sort_by_cached_key(|path| {
            std::cmp::Reverse(std::fs::metadata(path).and_then(|m| m.modified()).ok())
        });

        let prediction_enabled=prefs.prediction;
        let mut app = Self {
            active_id,

            tab_order: vec![active_id],

            inactive: Vec::new(),

            closing_all: false,

            word,

            prefs,

            school,

            path: None,

            file_job: None,

            stamp: None,

            last_routing,

            tx,

            rx,

            busy: false,
            proof:proof_tools::State::new(prediction_enabled),
            draw:Default::default(),

            status: "Prêt à écrire · travail local".into(),

            focus: false,

            tools: false,

            updates: Default::default(),
            dialog: None,

            pending: None,

            recovery,

            recoveries,

            last_backup: Instant::now(),

            backup_rev: 0,

            font: "Arial".into(),

            size: 12.,

            search: String::new(),

            replace: String::new(),

            printed: Vec::new(),

            qa,

            frames: 0,

            closing: false,

            ribbon_tab: 0,

            pages: Default::default(),
            dys: Default::default(),
        };

        if let Some(p) = path {
            app.open(p, ctx);
        }

        app.check_organizer();

        app.pages.visible = app.prefs.pages;

        app.tools = app.prefs.tools;

        if let Some(e) = data_error {
            app.status = format!(
                "Sauvegarde automatique impossible : dossier de données inaccessible ({e}). Enregistrez votre cours dans un dossier disponible."
            );
        }

        app
    }

    fn command(&mut self, id: &str, params: serde_json::Value) {
        match self.word.run(id, params) {
            Ok(_) => {
                self.word.canvas.want_focus = true;
            }

            Err(e) => {
                gandalfabet::diagnostics::record(&format!("Commande {id} : {e}"));

                self.status = format!("Action impossible : {e}");
            }
        }
    }

    fn message(&mut self, result: Result<(), String>, success: &str) {
        self.status =
            result.map_or_else(|e| format!("Action impossible : {e}"), |_| success.into());

        self.word.canvas.want_focus = true;
    }

    fn remember(&mut self) {
        if let Ok(bytes) = serde_json::to_vec(&self.prefs) {
            if let Err(e) =
                storage::atomic_write(&storage::data_dir().join("preferences.json"), &bytes)
            {
                self.status = format!("Préférences non enregistrées : {e}");
            }
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() || self.pending.is_some() {
            return;
        }

        let ctrl = Modifiers {
            ctrl: true,

            command: true,

            ..Default::default()
        };

        if core::School::present(&self.word.session.doc)
            && self.school.show_banner
            && self.word.session.sel.focus.story==wordcraft_doc::StoryRef::Body
            && ctx.input_mut(|i| i.consume_key(ctrl, Key::A))
        {
            self.word.session.sel = Selection {
                anchor: core::writing_position(&self.word.session.doc),

                focus: self.word.session.doc.end_of(wordcraft_doc::StoryRef::Body),
            };
        }

        if ctx.input_mut(|i| i.consume_key(ctrl, Key::W)) {
            self.request(Action::CloseTab, ctx);

            return;
        }

        if ctx.input_mut(|i| i.consume_key(ctrl, Key::Tab)) {
            self.next_tab(false);
        }

        if ctx.input_mut(|i| {
            i.consume_key(
                Modifiers {
                    shift: true,

                    ..ctrl
                },
                Key::Tab,
            )
        }) {
            self.next_tab(true);
        }

        for (key, shift, action) in [
            (Key::N, false, 0),
            (Key::O, false, 1),
            (Key::S, false, 2),
            (Key::S, true, 3),
            (Key::P, false, 4),
            (Key::F, false, 5),
            (Key::H, false, 5),
        ] {
            let m = Modifiers {
                ctrl: true,

                command: true,

                shift,

                ..Default::default()
            };

            if ctx.input_mut(|i| i.consume_key(m, key)) {
                match action {
                    0 => self.request(Action::New, ctx),

                    1 => self.pick(Pick::Open, ctx),

                    2 => self.save(false, ctx),

                    3 => self.save(true, ctx),

                    4 => self.print_dialog(ctx),

                    _ => self.dialog = Some(dialogs::Dialog::Search),
                }
            }
        }

        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
            self.focus = !self.focus;
        }

        if self.focus && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.focus = false;
        }
    }

    fn style(&self, ctx: &egui::Context) {
        let zoom=if self.prefs.interface_scale==0{100}else{self.prefs.interface_scale.clamp(80,150)};
        if (ctx.zoom_factor()-zoom as f32/100.).abs()>0.01 {ctx.set_zoom_factor(zoom as f32/100.);}
        ctx.style_mut_of(egui::Theme::Light, |s| {
            s.animation_time = 0.;

            s.spacing.interact_size = egui::vec2(32., 30.);

            s.spacing.button_padding = egui::vec2(8., 5.);

            s.visuals.override_text_color = Some(if self.prefs.high_contrast{Color32::BLACK}else{INK});
            if self.prefs.high_contrast{ s.visuals.weak_text_color=Some(Color32::from_rgb(35,35,35));s.visuals.widgets.noninteractive.fg_stroke.color=Color32::BLACK; }

            s.visuals.window_fill = Color32::WHITE;
            s.visuals.window_stroke = popup_stroke();

            s.visuals.panel_fill = Color32::from_rgb(246, 249, 253);

            s.visuals.widgets.inactive.bg_fill = Color32::from_rgb(195,210,232);
            s.visuals.slider_trailing_fill = true;

            s.visuals.widgets.inactive.bg_stroke =
                egui::Stroke::new(0.8, Color32::from_rgb(225, 230, 238));

            s.visuals.widgets.inactive.corner_radius = 8.into();

            s.visuals.widgets.hovered.bg_fill = Color32::from_rgb(244, 247, 253);

            s.visuals.widgets.hovered.bg_stroke =
                egui::Stroke::new(1., Color32::from_rgb(159, 183, 227));

            s.visuals.widgets.hovered.corner_radius = 8.into();

            s.visuals.widgets.active.bg_fill = Color32::from_rgb(235, 242, 255);

            s.visuals.widgets.active.bg_stroke = egui::Stroke::new(1.2, BLUE);

            s.visuals.widgets.active.corner_radius = 8.into();

            s.visuals.selection.bg_fill = Color32::from_rgb(198, 222, 255);

            s.visuals.selection.stroke = egui::Stroke::new(1., BLUE);

            if self.prefs.high_contrast {
                s.visuals.selection.bg_fill=Color32::from_rgb(255,230,100);
                s.visuals.selection.stroke=egui::Stroke::new(2.,Color32::BLACK);
                for widget in [&mut s.visuals.widgets.inactive,&mut s.visuals.widgets.hovered,&mut s.visuals.widgets.active]{widget.fg_stroke=egui::Stroke::new(2.,Color32::BLACK);widget.bg_stroke=egui::Stroke::new(1.5,Color32::BLACK);}
            }
            s.text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(13.));

            s.text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(13.));
        });
    }

    fn show(&mut self, root: &mut egui::Ui) {
        let ctx = &root.ctx().clone();

        self.maintain_tabs(ctx);
        self.dys_poll(ctx);
        if self.dialog.is_none()&&self.pending.is_none()&&ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,egui::Key::F7)){self.open_proof(ctx);}

        // File drops must use the same document identity and unsaved-work guard

        // as Open, before Wordcraft can consume them through its own file menu.

        let dropped = ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files));

        if let Some(file) = dropped.first() {
            self.dropped_file(file.path().to_path_buf(), ctx);
        }

        self.word.logic(ctx);

        self.style(ctx);

        self.shortcuts(ctx);

        self.school = School::read(&self.word.session.doc);

        if self.dialog.is_some() || self.pending.is_some() {
            // Input is disabled; the workspace must keep its normal colours.

            root.visuals_mut().disabled_alpha = 1.;

            root.disable();
        }

        let pages = self.word.session.layout().pages.len();

        self.header_bar(root);

        self.document_tabs(root);

        if !self.focus {
            if self.prefs.interface_mode == InterfaceMode::Expert {
                self.editing_bar(root);
                self.drawing_bar(root);
            } else {
                self.learning_ribbon(root);
            }
            if self.dys.toolbar {
                self.dys_bar(root);
            }
        }

        if self.dialog.is_none()&&self.pending.is_none(){self.prediction_bar(root);}

        egui::Panel::bottom("status")
            .exact_size(34.)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(249, 251, 254))
                    .inner_margin(egui::Margin::symmetric(12, 1)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.;

                    ui.label(
                        RichText::new(format!(
                            "Page {} / {}",
                            self.word
                                .session
                                .page_hint
                                .saturating_add(1)
                                .min(pages.max(1)),
                            pages
                        ))
                        .size(12.),
                    );

                    if self.word.word_count.0 != self.word.session.rev() {
                        self.word.word_count = (
                            self.word.session.rev(),
                            gandalfabet::content_metrics::words(&self.word.session.doc),
                        );
                    }

                    if ctx.content_rect().width() > 950. {
                        ui.separator();

                        ui.label(
                            RichText::new(format!("{} mots", self.word.word_count.1))
                                .size(11.)
                                .color(Color32::from_rgb(105, 119, 139)),
                        );
                    }

                    ui.separator();

                    let state = if self.busy {
                        if self.file_job.is_some(){"Enregistrement…"}else{"En cours…"}
                    } else if self.word.session.dirty {
                        "Manuel · à enregistrer"
                    } else if self.path.is_none() {
                        "Nouveau"
                    } else {
                        "Manuel · enregistré"
                    };

                    ui.label(
                        RichText::new(state)
                            .size(11.)
                            .color(Color32::from_rgb(84, 104, 125)),
                    )
                    .on_hover_text(&self.status);

                    ui.separator();

                    let blank = self.school.subject == core::BLANK;
                    let organize = ui.add_enabled_ui(!self.busy, |ui| {
                        ribbon::control(ui, "folder-save", if blank { "Choisir une matière" } else { "Enregistrer dans le classeur" },
                            "Choisir le nom du fichier avant de l’enregistrer", false)
                    }).inner;
                    ctx.data_mut(|d|d.insert_temp(egui::Id::new("binder-recording-rect"),organize.rect));
                    if organize.clicked() {
                        if blank { self.dialog = Some(dialogs::Dialog::Header(self.school.clone())); }
                        else { self.begin_binder_recording(&ctx); }
                    }
                    if !blank {
                        let label = if ui.available_width() > 400. { self.school.work_kind().label() } else { "" };
                        let edit = ribbon::control(ui, "layout", label, "Modifier la matière et le classement", false);
                        if edit.clicked() { self.dialog = Some(dialogs::Dialog::Header(self.school.clone())); }
                    }
                    let create=ribbon::control(ui,"edu-folder-add","","Créer un classeur",false);if create.clicked(){self.dialog=Some(dialogs::Dialog::organizer());}

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.prefs.interface_mode != InterfaceMode::Simplified && ribbon::control(
                            ui,
                            "pages",
                            "",
                            "Afficher les vignettes",
                            self.pages.visible,
                        )
                        .clicked()
                        {
                            self.pages.visible = !self.pages.visible;

                            self.prefs.pages = self.pages.visible;

                            self.remember();
                        }

                        let zoom_in=ribbon::control(ui,"zoom","","Agrandir",false);ctx.data_mut(|d|d.insert_temp(egui::Id::new("zoom-in-rect"),zoom_in.rect));if zoom_in.clicked(){let z=(self.word.session.view.zoom*100.+10.).min(200.);self.command("view.zoom",json!({"value":z}));}

                        let zoom_out=ribbon::control(ui,"zoom-out","","Dézoomer",false);ctx.data_mut(|d|d.insert_temp(egui::Id::new("zoom-out-rect"),zoom_out.rect));if zoom_out.clicked(){let z=(self.word.session.view.zoom*100.-10.).max(40.);self.command("view.zoom",json!({"value":z}));}
                        let mut zoom = self.word.session.view.zoom * 100.;

                        if ui
                            .add(
                                egui::DragValue::new(&mut zoom)
                                    .custom_formatter(|v,_|format!("{v:.1}").replace('.',","))
                                    .custom_parser(|s|s.trim().replace(',',".").parse().ok())
                                    .range(40. ..=200.)
                                    .suffix(" %")
                                    .speed(1.),
                            )
                            .changed()
                        {
                            self.command("view.zoom", json!({"value":zoom}));
                        }
                    });
                });
            });

        if !self.focus && self.prefs.interface_mode != InterfaceMode::Simplified && self.tools && ctx.content_rect().width() >= 760. {
            self.subject_tools(root);
        }

        if !self.focus && self.prefs.interface_mode != InterfaceMode::Simplified {
            self.pages.sync(&mut self.word, ctx);

            if let Some(page) = self.pages.show(root, pages, self.word.session.page_hint) {
                if page == usize::MAX { let r=core::append_blank_page(&mut self.word.session);self.message(r,"Page blanche ajoutée"); }
                let page=if page==usize::MAX { self.word.session.layout().pages.len().saturating_sub(1) } else {page};
                let layout = self.word.session.layout();

                if let Some(p) = layout.pages.get(page) {
                    if let Some(pos) = layout.hit(
                        page,
                        p.body.x + 2.,
                        p.body.y + 2.,
                        wordcraft_doc::StoryRef::Body,
                    ) {
                        self.word.session.sel = Selection::caret(pos);

                        self.word.session.page_hint = page;

                        self.word.canvas.scroll_to_caret = true;

                        self.word.canvas.want_focus = true;
                    }
                }
            }
        }

        if self.status.to_lowercase().contains("impossible")
            || self.status.to_lowercase().contains("indisponible")
            || self.status.to_lowercase().contains("échoué")
            || self.status.to_lowercase().contains("a changé")
        {
            egui::Panel::bottom("error-notice")
                .frame(
                    egui::Frame::new()
                        .fill(Color32::from_rgb(255, 241, 234))
                        .inner_margin(8.),
                )
                .show(root, |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&self.status).color(Color32::from_rgb(137, 41, 25)),
                        )
                        .wrap(),
                    );
                });
        }

        if !self.draw.active{self.digit_keys(ctx);}
        let hide_path_frame=path_handles::selected(&self.word.session);
        self.word.canvas.hide_native_object_frame = hide_path_frame
            || page_objects::hide_native_frame(&mut self.word.session);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(if self.prefs.cream {
                Color32::from_rgb(239, 236, 220)
            } else {
                Color32::from_rgb(216, 224, 233)
            }))
            .show(root, |ui| {
                // Block edits while a dialog owns focus, but keep paper and colours intact.

                ui.visuals_mut().disabled_alpha = 1.;

                ui.add_enabled_ui(
                    self.pending.is_none()
                        && self.dialog.is_none()
                        && !self.draw.active
                        && !page_objects::dragging(ctx,self.active_id)
                        && !math_page_drag::dragging(ctx, self.active_id)
                        && !geometry_tools::dragging(ctx, self.active_id),
                    |ui| {
                        // egui also stores scroll/focus state outside WordApp. Give

                        // every document its own namespace for that persistent state.

                        ui.push_id(("document-canvas", self.active_id), |ui| {
                            wordcraft_ui_egui::canvas::show(&mut self.word, ui);

                        });
                    },
                );
            });

        wordcraft_ui_egui::dialogs::show(&mut self.word, ctx);

        wordcraft_ui_egui::colors::show(&mut self.word, ctx);

        wordcraft_ui_egui::content_controls::popup(&mut self.word, ctx);

        self.dys_ruler(ctx);
        if !self.draw.active{self.box_context(ctx);}
        self.drawing_page(ctx);
        self.page_objects(ctx);

        self.show_dialog(ctx);

        self.unsaved_dialog(ctx);

        if self.dialog.is_none() && self.pending.is_none() && !self.draw.active {
            wordcraft_ui_egui::keys::global_shortcuts(&mut self.word, ctx);
        }

        if !self.closing && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);

            if !self.updates.starting() { self.request(Action::Close, ctx); }
        }

        self.sync_routing();

        self.autosave(ctx);

        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &root.ctx().clone();

        self.poll_updates(ctx);
        self.show(root);

        if self.busy {
            hourglass::show(ctx, gandalfabet::APP_NAME, Color32::from_rgb(11, 87, 237), true);
        }

        self.frames += 1;

        if self.qa.is_some() && self.frames == 4 {
            if let Ok(subject)=std::env::var("GANDALFABET_QA_SUBJECT") {if core::SUBJECTS.contains(&subject.as_str()){let school=School{subject,..Default::default()};let _=core::update_header(&mut self.word.session,&school);self.school=school;}}
            if std::env::var("GANDALFABET_QA_TABS").as_deref() == Ok("1") {
                let original = self.active_id;

                for subject in ["SVT", "Français"] {
                    let _ = self.new_tab(School {
                        subject: subject.into(),

                        ..Default::default()
                    });
                }

                self.activate_tab(original);

                if let Some(i) = self.word.session.doc.body.iter().position(|b| {
                    b.as_table().is_some_and(|t| {
                        t.props.description.as_deref() == Some(gandalfabet::blocks::DESIGN)
                    })
                }) {
                    self.word.session.sel = Selection::caret(wordcraft_doc::Pos::new(
                        wordcraft_doc::StoryRef::Body,
                        wordcraft_doc::Path(vec![i as u32, 0, 0, 1]),
                        0,
                    ));
                }

                self.tools = true;
            }

            match std::env::var("GANDALFABET_QA_DIALOG").as_deref() {
                Ok("updates") => self.dialog=Some(dialogs::Dialog::Updates),
                Ok("recovery") => self.dialog = Some(dialogs::Dialog::Recovery),
                Ok("ribbon-page")=>self.ribbon_tab=2,
                Ok("ribbon-insert")=>self.ribbon_tab=1,
                Ok("mode-simple")=>self.prefs.interface_mode=InterfaceMode::Simplified,
                Ok("mode-intermediate")=>self.prefs.interface_mode=InterfaceMode::Intermediate,
                Ok("contrast")=>{self.prefs.high_contrast=true;self.open_dys();},
                Ok("verbs")=>self.dialog=Some(dialogs::Dialog::Worksheet("verbes-anglais".into())),
                Ok("statistics")=>self.subject_action(51,ctx),
                Ok(mode)if mode.starts_with("lab-")=>{let names=["lab-line","lab-bar","lab-disk","lab-tree","lab-circuit","lab-protractor","lab-square","lab-net","lab-transform"];if let Some(i)=names.iter().position(|s|*s==mode){self.subject_action(if i>=5{42+i as u8}else{41+i as u8},ctx);}},
                Ok("paper-seyes")=>{let _=gandalfabet::paper::apply(&mut self.word.session,1);},
                Ok("proof")=>{self.command("text.insert",json!({"text":"Une fonxion relie deux grandeurs. La géométrie étudie les figures. Une ipotenuse est un côté."}));self.open_proof(ctx);},
                Ok("prediction")=>{self.command("text.insert",json!({"text":"Une fonc"}));self.proof.enabled=true;},
                Ok("study")=>{let _=gandalfabet::blocks::insert(&mut self.word.session,"Définition");self.command("text.insert",json!({"text":"Un triangle possède trois côtés et trois sommets."}));self.open_study();},
                Ok("mind-map")=>self.dialog=Some(dialogs::Dialog::Diagram(gandalfabet::diagrams::Diagram::default().into())),
                Ok("mind-map-page")=>{let _=gandalfabet::diagrams::apply(&mut self.word.session,&Default::default());},
                Ok("flow")=>self.dialog=Some(dialogs::Dialog::Diagram(gandalfabet::diagrams::Diagram::flow().into())),
                Ok("flow-page")=>{let _=gandalfabet::diagrams::apply(&mut self.word.session,&gandalfabet::diagrams::Diagram::flow());},
                Ok("diagram-diamond")=>{let mut m=gandalfabet::diagrams::Diagram::default();m.nodes[0].text="Une question ?".into();m.nodes[0].shape=2;self.dialog=Some(dialogs::Dialog::Diagram(m.into()));},
                Ok("text-box")=>{let _=gandalfabet::text_box::insert(&mut self.word.session);self.command("text.insert",json!({"text":"Mon bloc de texte\nJe peux le déplacer et changer sa taille."}));},
                Ok("proportion-entry")=>{let mut p=gandalfabet::math_tables::Proportion::default();p.values[0][2]="4".into();p.values[1][1]="3".into();p.links.push(gandalfabet::math_tables::ColumnLink::Operation{from:0,to:2,label:"× 3".into()});p.row_operation="÷ 2".into();self.dialog=Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)));},
                Ok("decimal-add")=>{let _=gandalfabet::arithmetic::apply(&mut self.word.session,&gandalfabet::arithmetic::Calculation{a:"3,44".into(),b:"2,5".into(),dys:true,..Default::default()});},
                Ok("tools")=>self.tools=true,
                Ok("page-settings")=>self.dialog=Some(dialogs::Dialog::Page{margin:20.,line:1.3,spacing:0.}),
                Ok("organizer")=>self.dialog=Some(dialogs::Dialog::organizer()),
                Ok("units")=>self.dialog=Some(dialogs::Dialog::Units(Default::default())),
                Ok("cards")=>{self.word.session.sel=Selection::caret(core::writing_position(&self.word.session.doc));for name in ["Définition","Propriété","À retenir"]{let _=gandalfabet::blocks::insert(&mut self.word.session,name);}},
                Ok("line-selected")=>{let _=gandalfabet::drawing::draw_on_page(&mut self.word.session,gandalfabet::drawing::Element{shape:gandalfabet::drawing::Shape::Line,points:vec![[100.,190.],[320.,280.]],style:Default::default()},0);self.draw.toggle(&self.word.session,self.active_id);},
                Ok("proportion-rich")=>{let mut p=gandalfabet::math_tables::Proportion::default();p.links.push(gandalfabet::math_tables::ColumnLink::Difference{first:0,second:1,to:2});p.link_colors.push([144,44,176]);p.row_operation="÷ 4".into();p.row_color=Some([0,130,90]);p.resize_boundary(0,115.);self.dialog=Some(dialogs::Dialog::MathTable(gandalfabet::math_tables::Model::Proportion(p)));},
                Ok("proportion") => {
                    let mut p = gandalfabet::math_tables::Proportion::default();

                    p.links.push(gandalfabet::math_tables::ColumnLink::Operation {
                        from: 0,

                        to: 1,

                        label: "× 3".into(),
                    });

                    p.row_operation = "× 2".into();

                    self.dialog = Some(dialogs::Dialog::MathTable(
                        gandalfabet::math_tables::Model::Proportion(p),
                    ));
                }

                Ok("conversion") => {
                    self.dialog = Some(dialogs::Dialog::MathTable(
                        gandalfabet::math_tables::Model::Conversion(Default::default()),
                    ))
                }

                Ok("decimal-grid")=>{let c=gandalfabet::arithmetic::Calculation{operation:gandalfabet::arithmetic::Operation::Divide,a:"357".into(),b:"8".into(),columns:5,blank_rows:6,..Default::default()};let _=gandalfabet::arithmetic::apply(&mut self.word.session,&c);let _=gandalfabet::digit_grid::enter(&mut self.word.session,"3,58");}
                Ok("division-grid")=>{
                    let c=gandalfabet::arithmetic::Calculation{operation:gandalfabet::arithmetic::Operation::Divide,a:"454".into(),b:"2".into(),columns:3,blank_rows:6,..Default::default()};
                    let _=gandalfabet::arithmetic::apply(&mut self.word.session,&c);
                    if let Some(g)=gandalfabet::digit_grid::selected(&self.word.session){let mut p=g.path.0.clone();p.extend([1,0,0]);self.word.session.sel=Selection::caret(wordcraft_doc::Pos{story:g.story,path:wordcraft_doc::Path(p),off:0});let _=gandalfabet::digit_grid::enter(&mut self.word.session,"−4");let mut p=g.path.0.clone();p.extend([2,2,0]);self.word.session.sel=Selection::caret(wordcraft_doc::Pos{story:g.story,path:wordcraft_doc::Path(p),off:0});let _=gandalfabet::digit_grid::lower(&mut self.word.session);}
                }
                Ok("conversion-grid")=>{let _=gandalfabet::math_tables::apply(&mut self.word.session,&gandalfabet::math_tables::Model::Conversion(Default::default()));let _=gandalfabet::digit_grid::enter(&mut self.word.session,"123");}
                Ok("carry-grid")=>{let c=gandalfabet::arithmetic::Calculation{operation:gandalfabet::arithmetic::Operation::Divide,a:"454".into(),b:"2".into(),columns:3,..gandalfabet::arithmetic::Calculation::school(true)};let _=gandalfabet::arithmetic::apply(&mut self.word.session,&c);}
                Ok("classic-grid")=>{let c=gandalfabet::arithmetic::Calculation{operation:gandalfabet::arithmetic::Operation::Subtract,a:"436".into(),b:"78".into(),columns:4,..gandalfabet::arithmetic::Calculation::school(false)};let _=gandalfabet::arithmetic::apply(&mut self.word.session,&c);}
                Ok("rotated-block") => {
                    let _ = gandalfabet::scratch::apply(&mut self.word.session, &Default::default());
                    if let Some((pos, _)) = gandalfabet::scratch::selected(&self.word.session) {
                        let _ = gandalfabet::manipulation::rotate(&mut self.word.session, &gandalfabet::manipulation::Target::Object(pos), 30.);
                    }
                }
                Ok("block-resize")=>{let model=gandalfabet::scratch::Script{width_cm:8.,..Default::default()};let _=gandalfabet::scratch::apply(&mut self.word.session,&model);}
                Ok("calculation") => {
                    self.dialog = Some(dialogs::Dialog::Calculation(
                        gandalfabet::arithmetic::Calculation {
                            operation: gandalfabet::arithmetic::Operation::Multiply,

                            a: "12,3".into(),

                            b: "4,5".into(),

                            ..gandalfabet::arithmetic::Calculation::school(true)
                        },
                    ))
                }
                Ok("ocr") | Ok("ocr-result")=>{let path=std::path::Path::new("test-output/ocr-v0250/source.png");self.command("insert.picture",json!({"path":path.to_string_lossy(),"width":300.}));self.recognize(ctx);}

                Ok("unsaved") => {
                    self.pending = Some(Action::CloseTab);
                    self.word.session.dirty = true;
                }
                Ok("dys") => {
                    self.dys.toolbar = true;
                }
                Ok("dys-settings") => self.open_dys(),
                Ok("scratch") => self.dialog=Some(dialogs::Dialog::Scratch(Default::default())),
                Ok("pages") => self.pages.visible=true,
                Ok("palette") => self.dialog = Some(dialogs::Dialog::Colors),
                Ok("helpers") => self.tools = true,
                Ok("geometry-scene") => {
                    let mut g =
                        gandalfabet::geometry::Geometry::preset(gandalfabet::geometry::Kind::Triangle);
                    g.points = vec![[130., 156.], [390., 156.], [260., 26.]];
                    g.right_angles[2] = true;
                    g.ticks = vec![0, 1, 1];
                    g.show_grid = true;
                    g.snap = true;
                    g.lengths = true;
                    g.add_figure(gandalfabet::geometry::Kind::Circle).ok();
                    g.extra[0].points = vec![[260., 156.], [390., 156.]];
                    g.extra[0].names = vec!["O".into(), "B".into()];
                    self.dialog = Some(dialogs::Dialog::Geometry(g));
                }
                Ok("geometry") => {
                    let mut g = gandalfabet::geometry::Geometry::default();
                    g.bisectors[0] = true;
                    self.dialog = Some(dialogs::Dialog::Geometry(g));
                }

                Ok("worksheet") => {
                    self.dialog = Some(dialogs::Dialog::Worksheet(gandalfabet::college_tools::for_subject(&self.school.subject).next().map(|t|t.id).unwrap_or("notes").into()))
                }

                Ok("move-worksheet")=>{if let Some(tool)=gandalfabet::college_tools::get("conjugaison"){let _=gandalfabet::college_tools::insert_sheet(&mut self.word.session,tool.id,&gandalfabet::college_tools::Sheet::from_tool(tool));if let Some(index)=self.word.session.doc.body.iter().position(|b|b.as_table().is_some_and(|t|t.props.description.as_deref()==Some("Écrinator.Fiche.v1"))){let target=gandalfabet::manipulation::Target::Table(wordcraft_doc::Path(vec![index as u32]));let _=gandalfabet::manipulation::move_to(&mut self.word.session,&target,0,60.,200.);}}}
                Ok("object-chart")=>{let _=gandalfabet::charts::apply(&mut self.word.session,&gandalfabet::charts::Model{labels:"Lundi;Mardi;Mercredi".into(),values:"2;4;6".into(),line:false,options:Default::default()});}
                Ok("drawing")=>{for(shape,a,b,c)in[(gandalfabet::drawing::Shape::Pen,[80.,160.],[220.,210.],[30,62,108]),(gandalfabet::drawing::Shape::Arrow,[90.,290.],[280.,270.],[25,93,210]),(gandalfabet::drawing::Shape::Ellipse,[330.,170.],[460.,260.],[205,45,68]),(gandalfabet::drawing::Shape::Rectangle,[100.,360.],[290.,450.],[0,137,112])]{let _=gandalfabet::drawing::draw_on_page(&mut self.word.session,gandalfabet::drawing::Element{shape,points:vec![a,b],style:gandalfabet::drawing::Style{color:c,fill:if shape.closed(){Some([218,233,255])}else{None},..Default::default()}},0);}self.draw.toggle(&self.word.session,self.active_id);}
                Ok("worksheet-page")=>{if let Some(tool)=gandalfabet::college_tools::get("conjugaison"){let _=gandalfabet::college_tools::insert_sheet(&mut self.word.session,"conjugaison",&gandalfabet::college_tools::Sheet::from_tool(tool));}}
                Ok("timeline-page")=>{let _=gandalfabet::timeline::apply(&mut self.word.session,&Default::default());}
                Ok("radios")=>{self.word.session.view.zoom=0.8;for tag in ["ecr.exercises","ecr.assessment","ecr.lesson","ecr.exercises"]{if let Some(r)=self.word.session.doc.control_ranges(wordcraft_doc::StoryRef::Body).into_iter().find(|r|r.control.tag==tag){let _=self.word.session.run("developer.toggleCheckBox",&json!({"at":r.content_start()}));}}}
                Ok("image-cell")=>{let path=std::path::Path::new("test-output/ocr-v0250/source.png");let mut t=wordcraft_doc::Table::new(2,2,400.);t.rows[0].cells[0].blocks=vec![wordcraft_doc::para_block(wordcraft_doc::Paragraph::new())];let index=self.word.session.doc.body.len();self.word.session.doc.body.push(std::sync::Arc::new(wordcraft_doc::Block::Table(t)));self.word.session.sel=Selection::caret(wordcraft_doc::Pos{story:wordcraft_doc::StoryRef::Body,path:wordcraft_doc::Path(vec![index as u32,0,0,0]),off:0});self.command("insert.picture",json!({"path":path.to_string_lossy(),"width":150.}));}
                Ok("timeline") => self.dialog = Some(dialogs::Dialog::Timeline(Default::default())),
                Ok("timeline-scale") => self.dialog = Some(dialogs::Dialog::Timeline(gandalfabet::timeline::Timeline { proportional:true, ..Default::default() })),
                Ok("header") => self.dialog=Some(dialogs::Dialog::Header(self.school.clone())),
                Ok("pdf-aids") => self.dialog=Some(dialogs::Dialog::PdfExport { aids:false }),
                Ok("chart-cartesian") | Ok("chart-pie") => {
                    let cart=std::env::var("GANDALFABET_QA_DIALOG").as_deref()==Ok("chart-cartesian");
                    self.dialog=Some(dialogs::Dialog::Chart {
                        options:gandalfabet::charts::Options { kind:if cart{2}else{3},title:"Mesures de la classe".into(),x_unit:if cart{"Temps (s)".into()}else{String::new()},y_unit:"Masse (g)".into(),..Default::default() },
                        line:false,labels:if cart{"0;1;3"}else{"A;B;C"}.into(),values:"2;4;6".into()
                    });
                }

                Ok("chart") | Ok("chart-line") => {
                    self.dialog = Some(dialogs::Dialog::Chart {
                        options: Default::default(), line: std::env::var("GANDALFABET_QA_DIALOG").as_deref()==Ok("chart-line"),
                    labels: "Janvier;Février;Mars".into(),

                        values: "12;18;15".into(),
                    })
                }

                Ok("library") => {
                    self.dialog = Some(dialogs::Dialog::Library {
                        category: self.school.subject.clone(),

                        query: String::new(),

                        selected: Some("cellule-animale".into()),

                        topic: String::new(),

                        page: 0,
                    })
                }

                Ok("formula") => {
                    self.dialog = Some(dialogs::Dialog::Formula {
                        kind: 0,

                        a: "3".into(),

                        b: "4".into(),
                    })
                }

                Ok("table") => self.dialog = Some(dialogs::Dialog::Table { rows: 3, cols: 4 }),

                Ok("header") => self.dialog = Some(dialogs::Dialog::Header(self.school.clone())),

                Ok("box") => {
                    if !gandalfabet::blocks::selected(&self.word.session){self.word.session.sel=Selection::caret(core::writing_position(&self.word.session.doc));let _=gandalfabet::blocks::insert(&mut self.word.session,"Définition");}
                    if let Some(i) = self.word.session.doc.body.iter().position(|b| {
                        b.as_table().is_some_and(|t| {
                            t.props.description.as_deref() == Some(gandalfabet::blocks::DESIGN)
                        })
                    }) {
                        self.word.session.sel = Selection::caret(wordcraft_doc::Pos::new(
                            wordcraft_doc::StoryRef::Body,
                            wordcraft_doc::Path(vec![i as u32, 0, 0, 1]),
                            0,
                        ));

                        if let Ok(style) = gandalfabet::blocks::appearance(&self.word.session) {
                            self.dialog = Some(dialogs::Dialog::Box(style));
                        }
                    }
                }

                _ => {}
            }
        }

        if self.qa.is_some() && self.frames >= 30 && !self.busy && (std::env::var("GANDALFABET_QA_DIALOG").as_deref()!=Ok("proof")||matches!(&self.dialog,Some(dialogs::Dialog::Proof(d))if d.qa_ready())) && (std::env::var("GANDALFABET_QA_DIALOG").as_deref()!=Ok("prediction")||self.proof.qa_ready()) && (std::env::var("GANDALFABET_QA_DIALOG").as_deref()!=Ok("ocr-result") || matches!(&self.dialog,Some(dialogs::Dialog::OcrImage(d)) if d.qa_ready())) {
            let since=ctx.data_mut(|d|*d.get_temp_mut_or_insert_with(egui::Id::new("qa-ready-since"),Instant::now));
            if since.elapsed()>=Duration::from_millis(400){ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));}else{ctx.request_repaint_after(Duration::from_millis(40));}
        }

        for e in ctx.input(|i| i.events.clone()) {
            if let egui::Event::Screenshot { image, .. } = e {
                if let Some(path) = self.qa.take() {
                    let rgba: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();

                    let result = image::save_buffer(
                        &path,
                        &rgba,
                        image.size[0] as u32,
                        image.size[1] as u32,
                        image::ColorType::Rgba8,
                    );

                    if let Err(e) = result {
                        self.status = e.to_string();
                    }

                    self.closing = true;

                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.word.raw_input_hook(raw);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        for worker in self.printed.drain(..) {
            let _ = worker.join();
        }
    }
}
