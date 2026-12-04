//! Mouse-first spelling review and optional live completion. All dictionary work
//! is off the UI thread; a result belongs to its document, revision and position.
use super::*;
use gandalfabet::proofreading::{self as proof, Candidate, Issue, Lexicon, Target};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
};

#[derive(Clone, PartialEq)]
struct Query {
    document: u64,
    revision: u64,
    target: Target,
    prefix: String,
}
pub(super) struct State {
    pub enabled: bool,
    query: Option<Query>,
    done: Option<Query>,
    changed: Instant,
    job: Option<Receiver<(Query, Result<Vec<Candidate>, String>)>>,
    words: Vec<Candidate>,
    error: String,
}
impl Default for State {
    fn default() -> Self {
        Self::new(false)
    }
}
impl State {
    pub(super) fn qa_ready(&self) -> bool {
        self.query.is_some() && self.done == self.query && self.job.is_none()
    }
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            query: None,
            done: None,
            changed: Instant::now(),
            job: None,
            words: vec![],
            error: String::new(),
        }
    }
}
pub(super) struct Draft {
    document: u64,
    revision: u64,
    selection: Selection,
    whole: bool,
    job: Option<Receiver<Result<Vec<Issue>, String>>>,
    cancel: Arc<AtomicBool>,
    issues: Vec<Issue>,
    selected: usize,
    error: String,
    changes: usize,
    history: Vec<Selection>,
}
impl Drop for Draft {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}
impl Draft {
    pub(super) fn qa_ready(&self) -> bool {
        self.job.is_none()
    }
    fn start(&mut self, app: &App, ctx: &egui::Context) {
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::new(AtomicBool::new(false));
        self.document = app.active_id;
        self.revision = app.word.session.rev();
        self.error.clear();
        self.issues.clear();
        self.selected = 0;
        let doc = app.word.session.doc.clone();
        let selection = (!self.whole).then(|| self.selection.clone());
        let cancel = self.cancel.clone();
        let context = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.job = Some(rx);
        std::thread::spawn(move || {
            let result = Lexicon::local().map(|l| {
                if cancel.load(Ordering::Relaxed) {
                    vec![]
                } else {
                    proof::scan(&doc, selection.as_ref(), &l)
                }
            });
            if !cancel.load(Ordering::Relaxed) {
                let _ = tx.send(result);
                context.request_repaint();
            }
        });
    }
}
impl App {
    pub(super) fn open_proof(&mut self, ctx: &egui::Context) {
        let mut draft = Draft {
            document: self.active_id,
            revision: self.word.session.rev(),
            selection: self.word.session.sel.clone(),
            whole: self.word.session.sel.is_collapsed(),
            job: None,
            cancel: Arc::new(AtomicBool::new(false)),
            issues: vec![],
            selected: 0,
            error: String::new(),
            changes: 0,
            history: vec![],
        };
        draft.start(self, ctx);
        self.dialog = Some(dialogs::Dialog::Proof(draft));
    }
    pub(super) fn proof_dialog(&mut self, ctx: &egui::Context, d: &mut Draft) -> bool {
        if let Some(rx) = d.job.take() {
            match rx.try_recv() {
                Ok(Ok(issues)) => {
                    d.issues = issues;
                }
                Ok(Err(e)) => d.error = e,
                Err(mpsc::TryRecvError::Empty) => d.job = Some(rx),
                Err(_) => {
                    d.error = "La vérification a été interrompue. Ton texte est conservé.".into()
                }
            }
        }
        let stale = d.document != self.active_id || d.revision != self.word.session.rev();
        let (mut close, mut refresh, mut ignore, mut add, mut undo) =
            (false, false, false, false, false);
        let mut chosen = None;
        let response=egui::Modal::new(egui::Id::new("school-proofreader")).backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(16.).inner_margin(20.)).show(ctx,|ui|{
   ui.set_width((ctx.content_rect().width()-80.).clamp(280.,650.));
   ui.horizontal(|ui|{let badge=ui.allocate_space(egui::vec2(34.,34.)).1;ui.painter().rect_filled(badge,10.,Color32::from_rgb(237,243,255));glyph::paint(ui,"edu-spelling",badge.shrink(6.));ui.label(RichText::new("Orthographe et mots").size(20.).strong());ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer",false).clicked();});});
   ui.horizontal_wrapped(|ui|{ui.label(RichText::new("Français · hors ligne").color(ribbon::MUTED));if ui.selectable_label(self.proof.enabled,if self.proof.enabled{"✓ Prédiction activée"}else{"Prédiction désactivée"}).on_hover_text("Afficher les propositions pendant l’écriture").clicked(){self.proof.enabled=!self.proof.enabled;self.prefs.prediction=self.proof.enabled;self.remember();}});
   ui.horizontal(|ui|{if ui.selectable_value(&mut d.whole,true,"Tout le cours").changed(){refresh=true;}ui.add_enabled_ui(!d.selection.is_collapsed(),|ui|{if ui.selectable_value(&mut d.whole,false,"Ma sélection").changed(){refresh=true;}});if ribbon::control(ui,"redo","","Actualiser les propositions",false).clicked(){refresh=true;}});
   ui.label("Un clic sur une proposition remplace uniquement ce mot.");
   let scroll=egui::ScrollArea::vertical().id_salt("proofreader-body").max_height((ctx.content_rect().height()-260.).max(130.)).show(ui,|ui|{
    if stale{ui.colored_label(Color32::from_rgb(155,62,35),"Le cours a changé : actualise les propositions.");}
    if !d.error.is_empty(){ui.colored_label(Color32::from_rgb(155,62,35),&d.error);}
    if d.job.is_some(){ui.horizontal(|ui|{ui.spinner();ui.label("Préparation du dictionnaire et vérification…");});}
    else if !stale&&d.error.is_empty()&&d.issues.is_empty(){ui.label("Aucun mot à vérifier dans cette portion. Relis aussi les accords et le sens.");}
    if !d.issues.is_empty(){d.selected=d.selected.min(d.issues.len()-1);ui.label(format!("{} mots à vérifier",d.issues.len()));
     egui::ScrollArea::horizontal().id_salt("proofreader-words").show(ui,|ui|{ui.horizontal(|ui|{for(i,issue)in d.issues.iter().enumerate(){if ui.selectable_label(i==d.selected,&issue.target.original).clicked(){d.selected=i;}}});});
     let issue=&d.issues[d.selected];ui.separator();ui.label(RichText::new(&issue.target.original).size(23.).strong());
     if let Some(p)=self.word.session.doc.para_at(&issue.target.at){let start=issue.target.at.off;let end=issue.target.end;if let(Some(before),Some(word),Some(after))=(p.text.get(..start),p.text.get(start..end),p.text.get(end..)){let mut left=before.chars().rev().take(80).collect::<Vec<_>>();left.reverse();let before=left.into_iter().collect::<String>();let after=after.chars().take(80).collect::<String>();let mut job=egui::text::LayoutJob::default();let normal=egui::TextFormat{font_id:egui::FontId::proportional(15.),color:Color32::from_rgb(30,49,73),..Default::default()};job.append(&before,0.,normal.clone());job.append(word,0.,egui::TextFormat{background:Color32::from_rgb(255,232,165),..normal.clone()});job.append(&after,0.,normal);ui.label(job);}}
     ui.add_enabled_ui(!stale&&d.job.is_none(),|ui|{
      if issue.suggestions.is_empty(){ui.label("Pas de proposition sûre. Tu peux garder ce mot ou l’ajouter à tes mots.");}
      ui.horizontal_wrapped(|ui|{for(i,c)in issue.suggestions.iter().enumerate(){let r=ui.add(egui::Button::new(RichText::new(&c.word).size(17.)).min_size(egui::vec2(90.,38.)).corner_radius(9.)).on_hover_text(if c.phonetic{"Proposition par rapprochement phonétique : vérifie le sens."}else{"Remplacer uniquement le mot sélectionné"});ctx.data_mut(|v|{v.insert_temp(egui::Id::new(("proof-suggestion",i)),r.rect);v.insert_temp(egui::Id::new(("proof-suggestion-word",c.word.clone())),r.rect);});if r.clicked(){chosen=Some(c.word.clone());}}});
     });
    }
    ui.collapsing("À propos du dictionnaire",|ui|{ui.label("Les rapprochements phonétiques proposent des mots ; ils ne garantissent ni le sens ni les accords. Aucune correction n’est appliquée sans ton clic.");ui.label(include_str!("../../assets/lexicon/ATTRIBUTION.md"));});
   });super::scroll_hint::paint(ui,scroll.inner_rect,scroll.content_size.y>scroll.inner_rect.height()+scroll.state.offset.y+2.);
   ui.separator();ui.add_enabled_ui(!stale&&d.job.is_none()&&!d.issues.is_empty(),|ui|{ui.horizontal_wrapped(|ui|{ignore=ui.button("Ignorer").clicked();add=ui.button("Ajouter à mes mots").on_hover_text("Enregistrer ce mot dans ton dictionnaire personnel local").clicked();});});ui.horizontal(|ui|{undo=ui.add_enabled(d.changes>0&&!stale&&d.job.is_none(),egui::Button::new("Annuler la correction")).clicked();ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close|=ribbon::primary(ui,"Terminer",true).clicked();});});
  });
        if let Some(word) = chosen {
            if !stale {
                let target = d.issues[d.selected].target.clone();
                match proof::replace(&mut self.word.session, &target, &word) {
                    Ok(()) => {
                        d.history.push(d.selection.clone());
                        let delta = word.len() as isize - target.original.len() as isize;
                        for pos in [&mut d.selection.anchor, &mut d.selection.focus] {
                            if pos.story == target.at.story
                                && pos.path == target.at.path
                                && pos.off >= target.end
                            {
                                pos.off = pos.off.saturating_add_signed(delta);
                            }
                        }
                        d.changes += 1;
                        refresh = true;
                        self.status = "Mot remplacé · Ctrl+Z pour annuler".into();
                    }
                    Err(e) => d.error = e,
                }
            }
        }
        if ignore && !d.issues.is_empty() {
            d.issues.remove(d.selected);
        }
        if add && !d.issues.is_empty() {
            match Lexicon::local()
                .and_then(|l| l.add_personal(&d.issues[d.selected].target.original))
            {
                Ok(()) => refresh = true,
                Err(e) => d.error = e,
            }
        }
        if undo {
            self.word.session.undo();
            if let Some(sel) = d.history.pop() {
                d.selection = sel;
            }
            d.changes = d.changes.saturating_sub(1);
            refresh = true;
        }
        if refresh {
            if stale {
                d.changes = 0;
                d.history.clear();
                d.selection = self.word.session.sel.clone();
                d.whole = true;
            }
            d.start(self, ctx);
        }
        if close || response.should_close() {
            self.word.canvas.want_focus = true;
            return true;
        }
        false
    }
    pub(super) fn prediction_bar(&mut self, root: &mut egui::Ui) {
        let mut state = std::mem::take(&mut self.proof);
        if !state.enabled {
            self.proof = state;
            return;
        }
        let ctx = root.ctx().clone();
        let current = proof::word_at_caret(&self.word.session).and_then(|target| {
            let prefix = self
                .word
                .session
                .doc
                .para_at(&target.at)?
                .text
                .get(target.at.off..self.word.session.sel.focus.off)?
                .to_string();
            (prefix.chars().count() >= 2).then_some(Query {
                document: self.active_id,
                revision: self.word.session.rev(),
                target,
                prefix,
            })
        });
        if state.query != current {
            state.query = current.clone();
            state.words.clear();
            state.error.clear();
            state.changed = Instant::now();
        }
        if let Some(rx) = state.job.take() {
            match rx.try_recv() {
                Ok((q, result)) => {
                    if current.as_ref() == Some(&q) {
                        match result {
                            Ok(words) => state.words = words,
                            Err(e) => state.error = e,
                        }
                        state.done = Some(q);
                    }
                }
                Err(mpsc::TryRecvError::Empty) => state.job = Some(rx),
                Err(_) => state.error = "Prédiction indisponible".into(),
            }
        }
        if state.job.is_none()
            && current.is_some()
            && state.done != current
            && state.changed.elapsed() >= Duration::from_millis(180)
        {
            let q = current.clone().unwrap();
            let (tx, rx) = mpsc::channel();
            let context = ctx.clone();
            state.job = Some(rx);
            std::thread::spawn(move || {
                let result = Lexicon::local().map(|l| l.predict(&q.prefix, 3));
                let _ = tx.send((q, result));
                context.request_repaint();
            });
        }
        if state.done != current {
            ctx.request_repaint_after(Duration::from_millis(180));
        }
        let mut chosen = None;
        egui::Panel::top("word-predictions")
            .exact_size(40.)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(246, 249, 255))
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(root, |ui| {
                ui.horizontal(|ui| {
                    let badge = ui.allocate_space(egui::vec2(24., 24.)).1;
                    glyph::paint(ui, "edu-spelling", badge);
                    ui.label("Mots");
                    if state.words.is_empty() {
                        ui.label(if state.job.is_some() {
                            "Préparation…"
                        } else if state.error.is_empty() {
                            "Commence un mot…"
                        } else {
                            &state.error
                        });
                    }
                    for (i, c) in state.words.iter().enumerate() {
                        let r = ui
                            .button(format!("{} · Alt+{}",c.word,i+1))
                            .on_hover_text(format!("Compléter ce mot · Alt+{}", i + 1));
                        ctx.data_mut(|d| {
                            d.insert_temp(egui::Id::new(("prediction-word", i)), r.rect);
                            d.insert_temp(
                                egui::Id::new(("prediction-word-text", c.word.clone())),
                                r.rect,
                            );
                        });
                        if r.clicked()
                            || ctx.input_mut(|input| {
                                input.consume_key(
                                    egui::Modifiers::ALT,
                                    [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3][i],
                                )
                            })
                        {
                            chosen = Some(c.word.clone());
                        }
                    }
                    if ribbon::control(ui, "close", "", "Masquer les propositions de mots", false)
                        .clicked()
                    {
                        state.enabled = false;
                        self.prefs.prediction = false;
                        self.remember();
                    }
                });
            });
        if let (Some(word), Some(q)) = (chosen, current) {
            if q.document == self.active_id && q.revision == self.word.session.rev() {
                let r = proof::replace(&mut self.word.session, &q.target, &word);
                self.message(r, "Mot complété · Ctrl+Z pour annuler");
            }
        }
        self.proof = state;
    }
}

