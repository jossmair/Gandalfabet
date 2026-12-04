//! DYS controls, preview workers and live refresh; no speech (handled by Lector).
use super::*;
use gandalfabet::dys::{self, Colour, Prepared, Settings, Stats};
use std::sync::Arc;
#[derive(Clone)]
pub(super) struct Draft {
    pub settings: Settings,
    pub tab: usize,
}
struct Job {
    rx: Receiver<Result<Prepared, String>>,
    id: u64,
    rev: u64,
    automatic: bool,
}
pub(super) struct State {
    pub toolbar: bool,
    pub whole: bool,
    job: Option<Job>,
    preview_job: Option<(String, Receiver<Result<Arc<[u8]>, String>>)>,
    preview: Option<(String, Arc<[u8]>)>,
    preview_error: String,
    pub ruler: bool,
    ruler_index: usize,
    last_caret: Option<wordcraft_doc::Pos>,
    last_rev: u64,
    last_id: u64,
    changed: Instant,
    processed: Option<(u64, u64)>,
    pub stats: Stats,
}
impl State {
    pub(super) fn working(&self) -> bool {
        self.job.is_some()
    }
}
impl Default for State {
    fn default() -> Self {
        Self {
            toolbar: false,
            whole: true,
            job: None,
            preview_job: None,
            preview: None,
            preview_error: String::new(),
            ruler: false,
            ruler_index: 0,
            last_caret: None,
            last_rev: 0,
            last_id: 0,
            changed: Instant::now(),
            processed: None,
            stats: Stats::default(),
        }
    }
}
fn section(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgb(247, 249, 253))
        .stroke(egui::Stroke::new(1., Color32::from_rgb(227, 234, 245)))
        .corner_radius(12.)
        .inner_margin(12.)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new(title).strong().color(INK));
            ui.add_space(5.);
            body(ui);
        });
    ui.add_space(8.);
}
fn sizes(ui: &mut egui::Ui, size: &mut f32) {
    egui::ComboBox::from_id_salt("dys-size")
        .selected_text(format!("{size} pt"))
        .show_ui(ui, |ui| {
            for n in [12., 14., 16., 18., 20., 22., 24., 28., 32., 36., 40., 48.] {
                ui.selectable_value(size, n, format!("{n} pt"));
            }
        });
}
impl App {
    pub(super) fn open_dys(&mut self) {
        let mut settings =
            dys::settings(&self.word.session.doc).unwrap_or_else(|| self.prefs.dys.clone());
        if !dys::active(&self.word.session.doc) {
            settings.whole = self.word.session.sel.is_collapsed();
        }
        self.dialog = Some(dialogs::Dialog::Dys(Draft { settings, tab: 0 }));
    }
    pub(super) fn start_dys(&mut self, settings: Settings, automatic: bool, ctx: &egui::Context) {
        if self.dys.job.is_some() {
            return;
        }
        let doc = self.word.session.doc.clone();
        let selection = self.word.session.sel.clone();
        let id = self.active_id;
        let rev = self.word.session.rev();
        let (tx, rx) = mpsc::channel();
        let context = ctx.clone();
        std::thread::spawn(move || {
            let result =
                std::panic::catch_unwind(|| dys::prepare(&doc, &selection, &settings, automatic))
                    .unwrap_or_else(|_| {
                        Err("L’adaptation a été interrompue. Ton cours est conservé.".into())
                    });
            let _ = tx.send(result);
            context.request_repaint();
        });
        self.dys.job = Some(Job {
            rx,
            id,
            rev,
            automatic,
        });
        if !automatic {
            self.status = "Préparation des aides DYS…".into();
        }
    }
    pub(super) fn dys_poll(&mut self, ctx: &egui::Context) {
        if let Some(job) = self.dys.job.take() {
            match job.rx.try_recv() {
                Ok(result) => {
                    if job.id == self.active_id && job.rev == self.word.session.rev() {
                        match result {
                            Ok(prepared) => {
                                self.dys.stats = prepared.stats.clone();
                                if let Err(error)=dys::commit_display(&mut self.word.session,prepared,job.automatic){self.status=error;return;}
                                self.dys.processed =
                                    Some((self.active_id, self.word.session.rev()));
                                if !job.automatic {
                                    self.status = format!(
                                        "Aides DYS appliquées · {} mots · Ctrl+Z pour annuler",
                                        self.dys.stats.words
                                    );
                                    if !dys::active(&self.word.session.doc) {
                                        self.status =
                                            "Aides DYS retirées · Ctrl+Z pour annuler".into();
                                    }
                                    if self.dys.stats.unknown > 0 {
                                        self.status = format!(
                                            "Aides DYS appliquées · {} mots non reconnus laissés sans découpage",
                                            self.dys.stats.unknown
                                        );
                                    }
                                    if matches!(self.dialog, Some(dialogs::Dialog::Dys(_))) {
                                        self.dialog = None;
                                    }
                                }
                            }
                            Err(error) => {
                                self.dys.processed =
                                    Some((self.active_id, self.word.session.rev()));
                                self.status = error;
                            }
                        }
                    } else if !job.automatic {
                        self.status="Le cours a changé pendant la préparation. Relance l’application des aides.".into();
                    }
                }
                Err(mpsc::TryRecvError::Empty) => self.dys.job = Some(job),
                Err(_) => {
                    self.status =
                        "L’adaptation DYS a été interrompue ; le cours est conservé.".into()
                }
            }
        }
        let signature = (self.active_id, self.word.session.rev());
        if signature != (self.dys.last_id, self.dys.last_rev) {
            self.dys.last_id = signature.0;
            self.dys.last_rev = signature.1;
            self.dys.changed = Instant::now();
            if std::ptr::eq(self.word.session.display_doc(),&self.word.session.doc){if let Some(s)=dys::settings(&self.word.session.doc){if s.typography&&s.whole{let view=dys::fast_display(&self.word.session.doc,&s);self.word.session.set_presentation(Some(view));}}}
        }
        if self.dys.job.is_none()
            && self.dialog.is_none()
            && self.pending.is_none()
            && self.dys.processed != Some(signature)
            && self.dys.changed.elapsed() > Duration::from_millis(650)
        {
            if let Some(settings) = dys::settings(&self.word.session.doc).filter(|s| s.live) {
                self.start_dys(settings, true, ctx);
            }
        }
    }
    fn dys_preview(&mut self, ctx: &egui::Context, settings: &Settings) {
        let key = serde_json::to_string(settings).unwrap_or_default();
        if let Some((signature, rx)) = self.dys.preview_job.take() {
            match rx.try_recv() {
                Ok(Ok(bytes)) => {
                    self.dys.preview = Some((signature, bytes));
                    self.dys.preview_error.clear();
                }
                Ok(Err(error)) => self.dys.preview_error = error,
                Err(mpsc::TryRecvError::Empty) => self.dys.preview_job = Some((signature, rx)),
                Err(_) => {}
            }
        }
        if self.dys.preview_job.is_none()
            && self.dys.preview.as_ref().is_none_or(|(s, _)| s != &key)
            && self.dys.preview_error.is_empty()
        {
            let (tx, rx) = mpsc::channel();
            let mut config = settings.clone();
            config.whole = true;
            let context = ctx.clone();
            std::thread::spawn(move || {
                let result = (|| -> Result<Arc<[u8]>, String> {
                    let mut doc = wordcraft_doc::Document::new();
                    doc.last_section.page_w = 480.;
                    doc.last_section.page_h = 128.;
                    doc.last_section.margin_left = 16.;
                    doc.last_section.margin_right = 16.;
                    doc.last_section.margin_top = 16.;
                    doc.last_section.margin_bottom = 16.;
                    doc.body = vec![wordcraft_doc::para_block(core::text(
                        "Le chat découvre le chocolat. À l’école, nous lisons 123,45.",
                        12.,
                        false,
                        wordcraft_doc::props::Rgb(30, 49, 73),
                    ))];
                    let p = dys::prepare(
                        &doc,
                        &Selection::caret(wordcraft_doc::Pos::body(0, 0)),
                        &config,
                        false,
                    )?;
                    let mut session = Session::new(p.doc);
                    session.view.proofing = false;
                    let layout = session.layout().clone();
                    let page = layout.pages.first().ok_or("Aperçu indisponible")?;
                    Ok(wordcraft_engine::render::render_page(
                        &session.doc,
                        page,
                        1.5,
                        &Default::default(),
                    )
                    .to_png()
                    .into())
                })();
                let _ = tx.send(result);
                context.request_repaint();
            });
            self.dys.preview_job = Some((key, rx));
        }
    }
    pub(super) fn dys_dialog(&mut self, ctx: &egui::Context, draft: &mut Draft) -> bool {
        let mut close = false;
        let mut apply = false;
        let mut remove = false;
        let old = serde_json::to_string(&draft.settings).unwrap_or_default();
        self.dys_preview(ctx, &draft.settings);
        let response=egui::Modal::new(egui::Id::new("dys-panel")).area(egui::Modal::default_area(egui::Id::new("dys-panel")).anchor(egui::Align2::CENTER_TOP,egui::vec2(0.,60.))).backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(18.).inner_margin(20.)).show(ctx,|ui|{
   ui.set_width((ctx.content_rect().width()-80.).clamp(260.,940.));
   ui.horizontal(|ui|{let badge=ui.allocate_space(egui::vec2(42.,42.)).1;ui.painter().rect_filled(badge,12.,Color32::from_rgb(231,244,240));glyph::paint(ui,"book",badge.shrink(9.));ui.vertical(|ui|{ui.label(RichText::new("DYS · mes aides pour lire et écrire").size(22.).strong());ui.label(RichText::new("Choisis les repères qui te conviennent. Le texte reste entièrement modifiable.").size(12.).color(ribbon::MUTED));});ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer sans appliquer",false).clicked();});});
   ui.horizontal_wrapped(|ui|{ui.label("Appliquer à");ui.selectable_value(&mut draft.settings.whole,true,"Tout le cours");ui.add_enabled_ui(!self.word.session.sel.is_collapsed(),|ui|{ui.selectable_value(&mut draft.settings.whole,false,"Ma sélection");});ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{if ribbon::control(ui,"edu-reset","Départ","Rétablir les réglages de départ",false).clicked(){let whole=draft.settings.whole;draft.settings=Settings{whole,..Default::default()};}});});
   ui.horizontal_wrapped(|ui|{let mut changed=ui.checkbox(&mut self.prefs.high_contrast,"Interface · contraste élevé").changed();ui.label("Taille de l’interface");let before=self.prefs.interface_scale;let current=if before==0{100}else{before};egui::ComboBox::from_id_salt("interface-scale").selected_text(format!("{current} %")).show_ui(ui,|ui|{for scale in [80,90,100,110,125,150]{ui.selectable_value(&mut self.prefs.interface_scale,scale,format!("{scale} %"));}});changed|=before!=self.prefs.interface_scale;if changed{self.remember();}});
   ui.horizontal_wrapped(|ui|{for(i,label)in["Police et espaces","Couleurs et syllabes","Repères de lecture"].iter().enumerate(){ui.selectable_value(&mut draft.tab,i,*label);}});
   egui::ScrollArea::vertical().id_salt("dys-options").scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible).max_height((ctx.content_rect().height()-405.).max(100.)).show(ui,|ui|{
    if let Some((signature,png))=&self.dys.preview{ui.label(RichText::new("APERÇU DES RÉGLAGES").size(10.).strong().color(ribbon::MUTED));ui.add(egui::Image::from_bytes(format!("bytes://dys-preview/{signature}"),png.clone()).fit_to_exact_size({let w=ui.available_width().min(420.);egui::vec2(w,w*128./480.)}));}
    if !self.dys.preview_error.is_empty(){ui.colored_label(Color32::from_rgb(153,62,41),&self.dys.preview_error);}
    ui.add_space(8.);
    if draft.tab==0 {section(ui,"1 · Aérer mon texte",|ui|{
     ui.checkbox(&mut draft.settings.typography,"Activer l’aération");
     ui.add_enabled_ui(draft.settings.typography,|ui|{
     ui.horizontal_wrapped(|ui|{ui.label("Police");egui::ComboBox::from_id_salt("dys-font").selected_text(if draft.settings.font=="Borel"{"Cursive"}else{&draft.settings.font}).show_ui(ui,|ui|{for (value,label)in[("Arial","Arial"),("OpenDyslexic","OpenDyslexic"),("Borel","Cursive")]{ui.selectable_value(&mut draft.settings.font,value.into(),label);}});ui.label("Taille");sizes(ui,&mut draft.settings.size);ui.label("Interligne");egui::ComboBox::from_id_salt("dys-line").selected_text(format!("× {}",draft.settings.line).replace('.',",")).show_ui(ui,|ui|{for n in [1.,1.25,1.5,1.75,2.,2.5,3.]{ui.selectable_value(&mut draft.settings.line,n,format!("× {n}").replace('.',","));}});});
     ui.horizontal_wrapped(|ui|{ui.label("Entre lettres");ui.add(egui::Slider::new(&mut draft.settings.letters,0. ..=4.).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).step_by(0.25).suffix(" pt").show_value(true));ui.label("Entre mots");ui.add(egui::Slider::new(&mut draft.settings.words,0. ..=12.).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).step_by(0.5).suffix(" pt"));});
     ui.horizontal_wrapped(|ui|{ui.label("Après un paragraphe");ui.add(egui::Slider::new(&mut draft.settings.paragraphs,0. ..=24.).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).step_by(2.).suffix(" pt"));});
     ui.label(RichText::new("L’espacement des mots est visuel : aucun espace supplémentaire n’est ajouté au texte.").size(11.).color(ribbon::MUTED));
     });
     ui.checkbox(&mut draft.settings.keep_titles,"Conserver les titres");
    });
    }
    if draft.tab==1 {section(ui,"2 · Décoder les mots · français",|ui|{
     ui.horizontal_wrapped(|ui|{ui.label("Palette");for(i,name)in ["Prune / vert","Ocre / violet · daltonisme","Encre / bordeaux"].iter().enumerate(){ui.selectable_value(&mut draft.settings.palette,i as u8,*name);}});

     ui.horizontal_wrapped(|ui|{for(mode,label)in[(Colour::None,"Sans coloriage"),(Colour::Syllables,"Syllabes"),(Colour::Sounds,"Sons"),(Colour::Words,"Mots"),(Colour::Vowels,"Voyelles / consonnes"),(Colour::Confusions,"b · d · p · q"),(Colour::Lines2,"Lignes · 2 couleurs"),(Colour::Lines3,"Lignes · 3 couleurs")]{ui.selectable_value(&mut draft.settings.colour,mode,label);}});
     ui.horizontal_wrapped(|ui|{ui.selectable_value(&mut draft.settings.oral,true,"Syllabes orales · é/cole");ui.selectable_value(&mut draft.settings.oral,false,"Syllabes écrites · é/co/le");});
     ui.horizontal_wrapped(|ui|{ui.checkbox(&mut draft.settings.syllable_underline,"Souligner les syllabes");ui.checkbox(&mut draft.settings.silent,"Griser les lettres muettes");ui.checkbox(&mut draft.settings.digits,"Colorer unités, dizaines, centaines");});
     ui.collapsing("Précision du découpage",|ui|{ui.label("Découpages personnalisés · un mot par ligne");ui.add(egui::TextEdit::multiline(&mut draft.settings.corrections).hint_text("école = é/cole\nfamille = fa/mille").desired_rows(3).desired_width(ui.available_width()).char_limit(6000));ui.checkbox(&mut draft.settings.group_doubles,"Garder les consonnes doubles ensemble · ho/mme");ui.label(RichText::new("Une analyse automatique peut demander une correction pour un nom propre ou un mot inhabituel. Les mots non reconnus restent intacts.").size(11.).color(ribbon::MUTED));});
     if draft.settings.colour == Colour::Sounds {
       ui.checkbox(&mut draft.settings.sounds_detailed,"Palette détaillée · davantage de couleurs");
       ui.label(RichText::new("Tous les sons sont colorés. Palette simple : consonnes bleues, voyelles rouges, voyelles nasales vertes. Les groupes de lettres restent unis ; les lettres muettes se règlent séparément.").size(11.).color(ribbon::MUTED));
     }
     ui.label(RichText::new("Les lettres muettes sont repérées au niveau du mot. Les liaisons et certains homographes dépendent du contexte et peuvent demander une vérification.").size(11.).color(ribbon::MUTED));
    });
    }
    if draft.tab==2 {section(ui,"3 · Suivre les lignes et retrouver ma place",|ui|{
     ui.horizontal_wrapped(|ui|{ui.label("Surlignage des lignes");egui::ComboBox::from_id_salt("dys-bands").selected_text(["Aucun","Jaune / blanc","Jaune / gris"][draft.settings.bands as usize]).show_ui(ui,|ui|{for(i,label)in["Aucun","Jaune / blanc","Jaune / gris"].iter().enumerate(){ui.selectable_value(&mut draft.settings.bands,i as u8,*label);}});ui.checkbox(&mut draft.settings.landmarks,"Repères autour de la page");});
     ui.horizontal_wrapped(|ui|{ui.label("Fond de page");for(value,label)in[(None,"Blanc"),(Some(wordcraft_doc::props::Rgb(255,248,224)),"Crème"),(Some(wordcraft_doc::props::Rgb(234,244,251)),"Bleu doux"),(Some(wordcraft_doc::props::Rgb(235,246,235)),"Vert doux")]{ui.selectable_value(&mut draft.settings.background,value,label);}});
     ui.checkbox(&mut self.dys.ruler,"Règle de lecture · uniquement à l’écran");ui.label(RichText::new("La règle se déplace à la souris ou avec Alt + ↑ / ↓. Les autres aides sont conservées dans les exports.").size(11.).color(ribbon::MUTED));
    });
    }
    ui.horizontal_wrapped(|ui|{ui.checkbox(&mut draft.settings.live,"Actualiser les couleurs pendant l’écriture");if ribbon::control(ui,"focus","Concentration","Masquer les outils pour écrire",self.focus).clicked(){self.focus=!self.focus;}ui.label("Zoom");for(z,label)in[(1.,"100 %"),(1.25,"125 %"),(1.5,"150 %"),(2.,"200 %")]{if ui.selectable_label((self.word.session.view.zoom-z).abs()<0.01,label).clicked(){self.word.session.view.fit=String::new();self.word.session.view.zoom=z;}}});
    if let Err(error)=draft.settings.validate(){ui.colored_label(Color32::from_rgb(170,50,35),error);}
   });
   ui.separator();ui.horizontal_wrapped(|ui|{
    if ribbon::action(ui,"clear-format","Retirer","Retirer les aides d’affichage du texte",dys::active(&self.word.session.doc)&&self.dys.job.is_none()).clicked(){remove=true;}
    if ribbon::control(ui,"close","Fermer","Fermer cette fenêtre",false).clicked(){close=true;}
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{let button=ribbon::primary(ui,if self.dys.job.is_some(){"Préparation…"}else{"Appliquer"},self.dys.job.is_none()&&draft.settings.validate().is_ok()&&(draft.settings.whole||!self.word.session.sel.is_collapsed()));ctx.data_mut(|d|d.insert_temp(egui::Id::new("dys-apply-rect"),button.rect));apply=button.clicked();});
   });
  });
        if serde_json::to_string(&draft.settings).unwrap_or_default() != old {
            self.dys.preview_error.clear();
            self.prefs.dys = draft.settings.clone();
            self.remember();
        }
        if apply {
            self.prefs.dys = draft.settings.clone();
            self.remember();
            self.start_dys(draft.settings.clone(), false, ctx);
        }
        if remove {
            let result = dys::clear(&mut self.word.session);
            self.dys.processed = Some((self.active_id, self.word.session.rev()));
            self.message(
                result,
                "Aides retirées · le texte et les ajouts sont conservés",
            );
            close = true;
        }
        let done = close || response.should_close();
        if done && self.dys.job.as_ref().is_some_and(|j| !j.automatic) {
            self.dys.job = None;
            self.status = "Adaptation annulée · le cours est conservé".into();
        }
        done
    }
    pub(super) fn dys_ruler(&mut self, ctx: &egui::Context) {
        if !self.dys.ruler || self.dialog.is_some() {
            return;
        }
        let mut lines = Vec::new();
        let min = core::writing_position(&self.word.session.doc)
            .path
            .0
            .first()
            .copied()
            .unwrap_or(0);
        for (i, page) in self.word.session.layout().pages.iter().enumerate() {
            let Some(screen) = self.word.canvas.page_rects.get(i) else {
                continue;
            };
            for item in &page.items {
                if let wordcraft_engine::layout::Placed::Lines {
                    story: wordcraft_doc::StoryRef::Body,
                    path,
                    para,
                    l0,
                    l1,
                    x,
                    y,
                    ..
                } = item
                {
                    if path.0.first().copied().unwrap_or(0) < min {
                        continue;
                    }
                    let offset = para.lines.get(*l0).map(|l| l.top).unwrap_or(0.);
                    for line in para.lines.get(*l0..*l1).unwrap_or(&[]) {
                        let rect = egui::Rect::from_min_size(
                            screen.min
                                + egui::vec2(*x + line.left, *y + line.top - offset)
                                    * self.word.canvas.scale,
                            egui::vec2((line.right - line.left).max(30.), line.height.max(12.))
                                * self.word.canvas.scale,
                        );
                        lines.push((rect, path.clone(), line.start, line.stop));
                    }
                }
            }
        }
        if lines.is_empty() {
            return;
        }
        if self.dys.last_caret.as_ref() != Some(&self.word.session.sel.focus) {
            let pos = &self.word.session.sel.focus;
            if let Some(i) = lines
                .iter()
                .position(|(_, p, a, b)| *p == pos.path && pos.off >= *a && pos.off <= *b)
            {
                self.dys.ruler_index = i;
            }
            self.dys.last_caret = Some(pos.clone());
        }
        let up = ctx.input(|i| i.modifiers.alt && i.key_pressed(Key::ArrowUp));
        let down = ctx.input(|i| i.modifiers.alt && i.key_pressed(Key::ArrowDown));
        if up {
            self.dys.ruler_index = self.dys.ruler_index.saturating_sub(1);
        }
        if down {
            self.dys.ruler_index += 1;
        }
        self.dys.ruler_index = self.dys.ruler_index.min(lines.len() - 1);
        let rect = lines[self.dys.ruler_index].0;
        if rect.bottom() < 160. || rect.top() > ctx.content_rect().bottom() - 35. {
            return;
        }
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("reading-ruler"),
        ));
        painter.rect_stroke(
            rect.expand2(egui::vec2(3., 1.)),
            4.,
            egui::Stroke::new(2., Color32::from_rgb(23, 136, 111)),
            egui::StrokeKind::Outside,
        );
        let pos = egui::pos2((rect.left() - 142.).max(8.), rect.top());
        egui::Area::new(egui::Id::new("reading-ruler-handle"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .corner_radius(9.)
                    .inner_margin(3.)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .small_button("↑")
                                .on_hover_text("Ligne précédente · Alt+↑")
                                .clicked()
                            {
                                self.dys.ruler_index = self.dys.ruler_index.saturating_sub(1);
                            }
                            if ui
                                .small_button("↓")
                                .on_hover_text("Ligne suivante · Alt+↓")
                                .clicked()
                            {
                                self.dys.ruler_index =
                                    (self.dys.ruler_index + 1).min(lines.len() - 1);
                            }
                            let grip = ribbon::drag_handle(ui, "Déplacer la règle");
                            if grip.dragged() {
                                if let Some(p) = grip.interact_pointer_pos() {
                                    if let Some((index, _)) =
                                        lines.iter().enumerate().min_by(|(_, a), (_, b)| {
                                            (a.0.center().y - p.y)
                                                .abs()
                                                .total_cmp(&(b.0.center().y - p.y).abs())
                                        })
                                    {
                                        self.dys.ruler_index = index;
                                    }
                                }
                            }
                            if ui
                                .small_button("×")
                                .on_hover_text("Masquer la règle")
                                .clicked()
                            {
                                self.dys.ruler = false;
                            }
                        });
                    });
            });
    }
}
