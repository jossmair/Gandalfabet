use super::*;
use gandalfabet::blocks;
impl App {
    pub(super) fn subject_action(&mut self, action: u8, ctx: &egui::Context) {
        self.browsed_action(action, &self.school.subject.clone(), ctx);
    }
    pub(super) fn browsed_action(&mut self, action: u8, subject: &str, _ctx: &egui::Context) {
        match action {
            54..=56 => {
                let id = ["lecture", "recit", "conjugaison"][(action-54) as usize];
                self.dialog = Some(dialogs::Dialog::Worksheet(id.into()));
            }
            52=>self.command("format.superscript",json!({})),
            53=>self.command("format.subscript",json!({})),
            51=>self.dialog=Some(dialogs::Dialog::Statistics("2 ; 4 ; 4 ; 6".into())),
            41..=45|47..=50=>{let index=if action>46{action-42}else{action-41};let kind=gandalfabet::school_figures::Kind::ALL[index as usize];let m=gandalfabet::school_figures::selected(&self.word.session).filter(|(_,m)|m.kind==kind).map(|(_,m)|m).unwrap_or_else(||gandalfabet::school_figures::Model::new(kind));self.dialog=Some(dialogs::Dialog::SchoolFigure(m));},
            34=>self.dialog=Some(dialogs::Dialog::Worksheet("debat-emc".into())),
            35=>self.dialog=Some(dialogs::Dialog::Worksheet("droits-emc".into())),
            36=>self.dialog=Some(dialogs::Dialog::Worksheet("verbes-anglais".into())),
            37=>self.dialog=Some(dialogs::Dialog::Worksheet("dialogue-langues".into())),
            38=>self.dialog=Some(dialogs::Dialog::Worksheet("conjugaison-langues".into())),
            39=>self.dialog=Some(dialogs::Dialog::Diagram(gandalfabet::diagrams::Diagram::flow().into())),
            40=>self.dialog=Some(dialogs::Dialog::Worksheet("besoin-techno".into())),
            33 => self.dialog=Some(dialogs::Dialog::Scratch(gandalfabet::scratch::selected(&self.word.session).map(|(_,s)|s).unwrap_or_default())),
            0..=2 => {
                self.dialog = Some(dialogs::Dialog::Formula {
                    kind: action as usize,
                    a: "3".into(),
                    b: "4".into(),
                })
            }
            30 => self.dialog = Some(dialogs::Dialog::Calculation(gandalfabet::arithmetic::Calculation::school(self.dys.toolbar||gandalfabet::dys::active(&self.word.session.doc)))),
            31 | 32 => {
                use gandalfabet::math_tables::{self, Model};
                let selected = math_tables::selected(&self.word.session).map(|(_, model)| model);
                let model = match (action, selected) {
                    (31, Some(model @ Model::Proportion(_)))
                    | (32, Some(model @ Model::Conversion(_))) => model,
                    (31, _) => Model::Proportion(Default::default()),
                    _ => Model::Conversion(Default::default()),
                };
                self.dialog = Some(dialogs::Dialog::MathTable(model));
            }
            3 => self.dialog = Some(dialogs::Dialog::Symbols),
            19 => self.dialog = Some(dialogs::Dialog::Units(Default::default())),
            4 => self.dialog = Some(dialogs::Dialog::Geometry(Default::default())),
            5 => {
                self.dialog = Some(dialogs::Dialog::Geometry(
                    gandalfabet::geometry::selected(&self.word.session)
                        .map(|(_, g)| g)
                        .unwrap_or_default(),
                ))
            }
            6 => self.dialog = Some(dialogs::Dialog::Table { rows: 3, cols: 3 }),
            7 => {
                let model = gandalfabet::charts::selected(&self.word.session).map(|(_, m)|m);
                self.dialog = Some(dialogs::Dialog::Chart {
                    options: model.as_ref().map(|m|m.options.clone()).unwrap_or_default(),
                    line: model.as_ref().is_some_and(|m|m.line),
                    labels: model.as_ref().map(|m|m.labels.clone()).unwrap_or_else(||"A;B;C".into()),
                    values: model.map(|m|m.values).unwrap_or_else(||"1;2;3".into()),
                })
            }
            8 => {
                self.dialog = Some(dialogs::Dialog::Formula {
                    kind: 0,
                    a: "a".into(),
                    b: "b".into(),
                })
            }
            9 => {
                self.dialog = Some(dialogs::Dialog::Timeline(
                    gandalfabet::timeline::selected(&self.word.session)
                        .map(|(_, t)| t)
                        .unwrap_or_default(),
                ))
            }
            10 | 29 => {
                self.dialog = Some(dialogs::Dialog::Library {
                    category: match subject {
                        "Histoire-géographie" => "Histoire-géographie",
                        "EMC" => "EMC",
                        "SVT" => "SVT",
                        "Physique-chimie" => "Physique-chimie",
                        "Anglais" | "Espagnol" | "Allemand" => "Langues",
                        v if core::SUBJECTS.contains(&v) && v != core::BLANK => v,
                        _ => "",
                    }
                    .into(),
                    query: String::new(),
                    selected: None,
                    topic: String::new(),
                    page: 0,
                });
            }
            11 => self.command("text.insert", json!({"text":"Légende : "})),
            12 | 13 | 14 | 15 | 16 | 17 | 18 | 23 => {
                let title = match action {
                    12 => "Document source",
                    13 => "Définition",
                    14 => "Observation",
                    15 => "Hypothèse",
                    16 => "Résultat",
                    17 => "Conclusion",
                    18 => "Exercice",
                    _ => "Vocabulaire",
                };
                let r = blocks::insert(&mut self.word.session, title);
                self.message(r, "Encadré ajouté");
            }
            20 => {
                self.dialog = Some(dialogs::Dialog::Page {
                    margin: 18.,
                    line: gandalfabet::dys::settings(&self.word.session.doc).unwrap_or_else(||self.prefs.dys.clone()).line,
                    spacing: gandalfabet::dys::settings(&self.word.session.doc).unwrap_or_else(||self.prefs.dys.clone()).letters,
                })
            }
            21 => self.dialog = Some(dialogs::Dialog::Colors),
            22 => {
                let r = blocks::insert(&mut self.word.session, "Activité d’écoute");
                self.message(r, "Activité d’écoute ajoutée");
            }
            24 => self.command("para.bullets", json!({})),
            25 => {
                let r = blocks::insert(&mut self.word.session, "Note");
                self.message(r, "Note ajoutée");
            }
            26 => self.command("para.style", json!({"style":"Heading1"})),
            27 => {
                let r = core::clear_formatting(&mut self.word.session);
                self.message(r, "Texte normal · mise en forme retirée");
            }
            _ => self.command("para.style", json!({"style":"Quote"})),
        }
    }
}
