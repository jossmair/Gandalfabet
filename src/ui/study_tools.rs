use super::*;
pub(super) struct Draft {
    cards: Vec<gandalfabet::study::Card>,
    index: usize,
    revealed: bool,
    known: std::collections::BTreeSet<usize>,
    all: bool,
    cloze: bool,
    practice: bool,
    words: Vec<String>,
    hidden: std::collections::BTreeSet<usize>,
    shown: std::collections::BTreeSet<usize>,
}
impl App {
    pub(super) fn open_study(&mut self) {
        let course = format!("{} · Chapitre {}", self.school.subject, self.school.chapter);
        let cards = gandalfabet::study::cards(&self.word.session.doc, &course);
        let selected = self.word.session.selected_text();
        let source = if selected.trim().is_empty() {
            cards
                .iter()
                .map(|c| c.answer.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        } else {
            selected
        };
        let words = source
            .split_whitespace()
            .take(300)
            .map(String::from)
            .collect();
        self.dialog = Some(dialogs::Dialog::Study(Draft {
            cards,
            index: 0,
            revealed: false,
            known: Default::default(),
            all: false,
            cloze: false,
            practice: false,
            words,
            hidden: Default::default(),
            shown: Default::default(),
        }));
    }
    pub(super) fn study_dialog(&mut self, ctx: &egui::Context, d: &mut Draft) -> bool {
        let mut close = false;
        let mut refresh = false;
        let mut copy = false;
        let modal=egui::Modal::new(egui::Id::new("study-course")).backdrop_color(Color32::from_rgba_unmultiplied(30,49,73,12)).frame(egui::Frame::new().fill(Color32::WHITE).corner_radius(16.).inner_margin(20.)).show(ctx,|ui|{
   ui.set_width((ctx.content_rect().width()-80.).clamp(260.,600.));
   ui.horizontal(|ui|{let badge=ui.allocate_space(egui::vec2(34.,34.)).1;glyph::paint(ui,"edu-cards",badge);ui.label(RichText::new("Réviser mon cours").size(20.).strong());ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close=ribbon::control(ui,"close","","Fermer",false).clicked();});});
   ui.horizontal(|ui|{ui.selectable_value(&mut d.cloze,false,"Cartes mémoire");let r=ui.selectable_value(&mut d.cloze,true,"Texte à trous");ctx.data_mut(|v|v.insert_temp(egui::Id::new("study-cloze-tab"),r.rect));});
   if d.cloze{
    ui.label(if d.practice{"Clique sur un trou pour révéler son mot."}else{"Clique sur les mots à masquer. Texte issu de ta sélection, sinon des encadrés."});
    ui.horizontal(|ui|{if ui.selectable_value(&mut d.practice,false,"Préparer").changed(){d.shown.clear();}let r=ui.selectable_value(&mut d.practice,true,"M’entraîner");ctx.data_mut(|v|v.insert_temp(egui::Id::new("study-practice"),r.rect));if r.changed(){d.shown.clear();}if ui.button("Tout révéler").clicked(){d.shown=d.hidden.clone();}});
    egui::ScrollArea::vertical().id_salt("study-cloze").max_height((ctx.content_rect().height()-330.).max(100.)).show(ui,|ui|{ui.horizontal_wrapped(|ui|{for(i,w)in d.words.iter().enumerate(){let masked=d.practice&&d.hidden.contains(&i)&&!d.shown.contains(&i);let label=if masked{"______"}else{w.as_str()};let r=ui.selectable_label(!d.practice&&d.hidden.contains(&i),RichText::new(label).size(18.)).on_hover_text(if d.practice{"Révéler ce mot"}else{"Masquer ou conserver ce mot"});ctx.data_mut(|v|v.insert_temp(egui::Id::new(("study-word",i)),(r.rect,masked)));if r.clicked(){if d.practice{d.shown.insert(i);}else if !d.hidden.remove(&i){d.hidden.insert(i);}}}});});
    if d.words.is_empty(){ui.label("Sélectionne un passage de ton cours, puis ouvre Réviser mon cours.");}
    if d.words.len()==300{ui.label("300 premiers mots affichés · sélectionne un passage plus court pour la suite.");}
    ui.label("Vue de révision seulement · le cours et ses exports restent intacts.");
    close|=ui.button("Terminer").clicked();return;
   }
   ui.horizontal_wrapped(|ui|{if ui.selectable_value(&mut d.all,false,"Ce chapitre").changed(){refresh=true;}if ui.selectable_value(&mut d.all,true,"Chapitres ouverts").changed(){refresh=true;}ui.label(format!("{} carte{} · {} apprise{}",d.cards.len(),if d.cards.len()==1{""}else{"s"},d.known.len(),if d.known.len()==1{""}else{"s"}));});
   if d.cards.is_empty(){ui.label("Ajoute un encadré À retenir, Définition ou Vocabulaire et écris son contenu.");}
   else{d.index=d.index.min(d.cards.len()-1);let card=&d.cards[d.index];ui.label(RichText::new(&card.course).color(ribbon::MUTED));ui.label(&card.kind);
    egui::ScrollArea::vertical().id_salt("study-card").max_height((ctx.content_rect().height()-330.).max(100.)).show(ui,|ui|{ui.label(RichText::new(&card.question).size(22.).strong());ui.add_space(12.);if d.revealed{ui.label(RichText::new(&card.answer).size(19.));}else if ui.add_sized([ui.available_width(),75.],egui::Button::new("Révéler la réponse").corner_radius(12.)).clicked(){d.revealed=true;}});
    ui.horizontal(|ui|{if ui.add_enabled(d.index>0,egui::Button::new("← Précédente")).clicked(){d.index-=1;d.revealed=false;}ui.label(format!("{} / {}",d.index+1,d.cards.len()));if ui.add_enabled(d.index+1<d.cards.len(),egui::Button::new("Suivante →")).clicked(){d.index+=1;d.revealed=false;}});
    ui.horizontal_wrapped(|ui|{if ui.add_enabled(d.revealed,egui::Button::new(if d.known.contains(&d.index){"✓ Apprise"}else{"Je sais"})).clicked(){d.known.insert(d.index);}if ui.button("À revoir").clicked(){d.known.remove(&d.index);d.revealed=false;}if ui.button("Cacher la réponse").clicked(){d.revealed=false;}});
   }
   ui.separator();ui.horizontal(|ui|{copy=ui.add_enabled(!d.cards.is_empty(),egui::Button::new("Copier la fiche de révision")).clicked();ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{close|=ui.button("Terminer").clicked();});});
  });
        if refresh {
            d.cards = gandalfabet::study::cards(
                &self.word.session.doc,
                &format!("{} · Chapitre {}", self.school.subject, self.school.chapter),
            );
            if d.all {
                for tab in &self.inactive {
                    d.cards.extend(gandalfabet::study::cards(
                        &tab.word.session.doc,
                        &format!("{} · Chapitre {}", tab.school.subject, tab.school.chapter),
                    ));
                }
            }
            d.index = 0;
            d.revealed = false;
            d.known.clear();
        }
        if copy {
            ctx.copy_text(gandalfabet::study::sheet(&d.cards));
            self.status = "Fiche de révision copiée · cours conservé".into();
        }
        close || modal.should_close()
    }
}
