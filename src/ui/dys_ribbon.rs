//! Immediate, illustrated reading tools; detailed settings remain optional.
use super::*;
use gandalfabet::dys::{self, Colour, Settings};

const NAMES: [&str; 14] = [
    "Aérer",
    "Syllabes",
    "Sons",
    "Muettes",
    "2 couleurs",
    "3 couleurs",
    "Jaune / blanc",
    "Jaune / gris",
    "Chiffres",
    "Cadre",
    "Règle",
    "Effacer",
    "Réglages",
    "Mots",
];
fn swatch(ui: &mut egui::Ui, rect: egui::Rect, kind: usize) {
    let p = ui.painter();
    let r = egui::Rect::from_center_size(
        rect.center_top() + egui::vec2(0., 21.),
        egui::vec2(43., 28.),
    );
    let colours = [
        Color32::from_rgb(25, 82, 174),
        Color32::from_rgb(0, 128, 84),
        Color32::from_rgb(185, 47, 76),
    ];
    match kind {
        0 => {
            p.text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                "A ↔ a",
                egui::FontId::proportional(17.),
                INK,
            );
        }
        1 | 2 | 3 | 8 | 13 => {
            let chunks: &[(&str, Color32)] = match kind {
                1 => &[("cho", colours[0]), ("co", colours[2]), ("lat", colours[0])],
                2 => &[("ch", colours[0]), ("ou", colours[2])],
                13 => &[("un ", colours[0]), ("mot", colours[2])],
                3 => &[("chat", INK), ("s", Color32::from_rgb(155, 163, 175))],
                _ => &[("1", colours[1]), ("2", colours[2]), ("3", colours[0])],
            };
            let mut job = egui::text::LayoutJob::default();
            for (text, color) in chunks {
                job.append(
                    text,
                    0.,
                    egui::TextFormat {
                        font_id: egui::FontId::proportional(16.),
                        color: *color,
                        ..Default::default()
                    },
                );
            }
            let galley = p.layout_job(job);
            let pos = r.center() - galley.size() / 2.;
            p.galley(pos, galley, INK);
        }
        4..=7 => {
            for n in 0..3 {
                let y = r.top() + 5. + n as f32 * 9.;
                if kind >= 6 {
                    p.rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(r.left() - 2., y - 3.),
                            egui::vec2(46., 7.),
                        ),
                        1.,
                        if n % 2 == 0 {
                            Color32::from_rgb(255, 229, 89)
                        } else if kind == 7 {
                            Color32::from_gray(218)
                        } else {
                            Color32::WHITE
                        },
                    );
                }
                p.line_segment(
                    [
                        egui::pos2(r.left(), y),
                        egui::pos2(r.right() - n as f32 * 4., y),
                    ],
                    egui::Stroke::new(
                        2.,
                        if kind < 6 {
                            colours[n % if kind == 4 { 2 } else { 3 }]
                        } else {
                            INK
                        },
                    ),
                );
            }
        }
        9 => {
            let lines = [
                (r.left_top(), r.right_top(), colours[0]),
                (r.right_top(), r.right_bottom(), colours[2]),
                (
                    r.right_bottom(),
                    r.left_bottom(),
                    Color32::from_rgb(139, 83, 46),
                ),
                (r.left_bottom(), r.left_top(), colours[1]),
            ];
            for (a, b, c) in lines {
                p.line_segment([a, b], egui::Stroke::new(3., c));
            }
        }
        10 => {
            p.rect_filled(r, 4., Color32::from_rgb(230, 238, 248));
            p.rect_filled(
                r.shrink2(egui::vec2(0., 9.)),
                1.,
                Color32::from_rgb(255, 226, 111),
            );
            p.line_segment(
                [
                    r.left_center() + egui::vec2(4., 0.),
                    r.right_center() - egui::vec2(4., 0.),
                ],
                egui::Stroke::new(2., INK),
            );
        }
        11 => glyph::paint(ui, "clear-format", r),
        _ => glyph::paint(ui, "edu-settings", r),
    }
}
fn tile(ui: &mut egui::Ui, kind: usize, selected: bool) -> egui::Response {
    let response = ui.add_sized(
        [82., 65.],
        egui::Button::new(
            egui::RichText::new(format!("\n\n{}", NAMES[kind]))
                .size(11.)
                .color(INK),
        )
        .fill(if selected {
            Color32::from_rgb(229, 239, 255)
        } else {
            Color32::WHITE
        })
        .stroke(egui::Stroke::new(
            if selected { 1.5 } else { 1. },
            if selected {
                BLUE
            } else {
                Color32::from_rgb(223, 231, 242)
            },
        ))
        .corner_radius(9.)
        .selected(selected),
    );
    swatch(ui, response.rect, kind);
    if selected{let p=response.rect.right_top()+egui::vec2(-9.,9.);ui.painter().circle_filled(p,6.,BLUE);ui.painter().text(p,egui::Align2::CENTER_CENTER,"✓",egui::FontId::proportional(10.),Color32::WHITE);}

    ui.ctx()
        .data_mut(|d| d.insert_temp(egui::Id::new(("dys-tool", kind)), response.rect));
    response.on_hover_text(match kind {
        0 => "Activer ou retirer l’aération : police, taille et espaces",
        1 => "Alterner les couleurs des syllabes",
        2 => "Colorer tous les sons avec une palette simple : consonnes bleues, voyelles rouges, voyelles nasales vertes. Les groupes ch, ou, on… restent unis.",
        3 => "Griser ou rétablir les lettres muettes, dont le e final, en syllabes orales ou écrites",
        4 => "Alterner les lignes en bleu et vert",
        5 => "Alterner les lignes en bleu, rouge et vert",
        6 => "Surligner une ligne sur deux en jaune",
        7 => "Alterner des lignes jaunes et grises",
        8 => "Unités bleues, dizaines rouges, centaines vertes",
        9 => "Afficher ou retirer les repères autour de la page",
        10 => "Afficher ou masquer la règle de lecture déplaçable",
        11 => "Retirer les aides DYS en conservant le texte et les modifications",
        13 => "Alterner deux couleurs entre les mots ; garder les apostrophes et traits d’union dans le même mot",
        _ => "Personnaliser les aides et les découpages",
    })
}
impl App {
    pub(super) fn dys_bar(&mut self, root: &mut egui::Ui) {
        let ctx = root.ctx().clone();
        let settings =
            dys::settings(&self.word.session.doc).unwrap_or_else(|| self.prefs.dys.clone());
        let active = dys::active(&self.word.session.doc);
        let mut action = None;
        egui::Panel::left("dys-quick-ribbon")
            .exact_size(98.)
            .resizable(false)
            .frame(egui::Frame::new().fill(Color32::from_rgb(247,248,253))
                .inner_margin(egui::Margin::symmetric(8, 6)))
            .show(root, |ui| {
                ui.spacing_mut().item_spacing.y = 4.;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.;
                    let options = egui::Image::new(egui::include_image!("../../assets/school-icons/overflow-format.svg"))
                        .fit_to_exact_size(egui::vec2(28., 24.));
                    ui.menu_button(options, |ui| {
                        ui.label(RichText::new("Appliquer à").strong());
                        if ui.selectable_value(&mut self.dys.whole, true, "Tout le cours").clicked() {
                            ui.close();
                        }
                        ui.add_enabled_ui(!self.word.session.sel.is_collapsed(), |ui| {
                            if ui.selectable_value(&mut self.dys.whole, false, "Ma sélection").clicked() {
                                ui.close();
                            }
                        });
                        ui.separator();
                        if ribbon::control(ui, "edu-settings", "Réglages DYS", "Personnaliser mes aides", false).clicked() {
                            action = Some(12);
                            ui.close();
                        }
                    }).response.on_hover_text("Portée et réglages DYS");
                    if self.dys.working() {
                        ui.spinner().on_hover_text("Préparation des aides DYS");
                    } else if ribbon::control(ui, "close", "", "Masquer les outils DYS", false).clicked() {
                        self.dys.toolbar = false;
                    }
                });
                let quick = ui.add_sized([82.,36.], egui::Button::new(
                    RichText::new("Calcul posé").size(12.).strong().color(Color32::WHITE))
                    .fill(Color32::from_rgb(89,53,146)).corner_radius(9.))
                    .on_hover_text("Poser une addition, une soustraction, une multiplication ou une division");
                if quick.clicked() { action = Some(14); }
                let scroll_key = egui::Id::new("dys-quick-scroll-position");
                let mut offset = ctx.data(|d| d.get_temp::<f32>(scroll_key)).unwrap_or_default();
                if ui.add_sized([82.,24.],egui::Button::new("▲")).on_hover_text("Aides précédentes").clicked() {
                    offset = (offset - 290.).max(0.);
                }
                let height = (ui.available_height()-29.).max(60.);
                let scroll = egui::ScrollArea::vertical()
                    .max_height(height)
                    .vertical_scroll_offset(offset)
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .id_salt("dys-quick-scroll")
                    .auto_shrink([false,false])
                    .show(ui, |ui| {
                        ui.set_width(82.);
                            for kind in [0, 1, 2, 3, 13, 4, 5, 6, 7, 8, 9, 10, 11] {
                                if [1, 4, 8, 11].contains(&kind) {
                                    ui.add_space(4.);
                                }
                                let selected = match kind {
                                    0 => active && settings.typography,
                                    1 => settings.colour == Colour::Syllables,
                                    2 => settings.colour == Colour::Sounds,
                                    3 => settings.silent,
                                    13 => settings.colour == Colour::Words,
                                    4 => settings.colour == Colour::Lines2,
                                    5 => settings.colour == Colour::Lines3,
                                    6 => settings.bands == 1,
                                    7 => settings.bands == 2,
                                    8 => settings.digits,
                                    9 => settings.landmarks,
                                    10 => self.dys.ruler,
                                    _ => false,
                                } && (active || kind == 10);
                                let enabled = (!self.dys.working() || matches!(kind, 10 | 11))
                                    && (kind != 11 || active);
                                if ui
                                    .add_enabled_ui(enabled, |ui| tile(ui, kind, selected))
                                    .inner
                                    .clicked()
                                {
                                    action = Some(kind);
                                }
                            }
                    });
                offset = scroll.state.offset.y;
                let next = ui.add_sized([82.,24.],egui::Button::new("▼")).on_hover_text("Aides suivantes");
                ctx.data_mut(|d| d.insert_temp(egui::Id::new("dys-scroll-next"), next.rect));
                if next.clicked() { offset += 290.; }
                ctx.data_mut(|d| d.insert_temp(scroll_key, offset));
            });
        if let Some(kind) = action {
            match kind {
                10 => self.dys.ruler = !self.dys.ruler,
                11 => {
                    let result = dys::clear(&mut self.word.session);
                    self.message(
                        result,
                        "Aides retirées · texte conservé · Ctrl+Z pour annuler",
                    );
                }
                12 => self.open_dys(),
                14 => self.subject_action(30, &ctx),
                _ => {
                    let mut s = if active {
                        settings
                    } else {
                        Settings {
                            typography: false,
                            size: self.size.clamp(10., 48.),
                            font: self.font.clone(),
                            line: 1.,
                            letters: 0.,
                            words: 0.,
                            paragraphs: 0.,
                            ..Default::default()
                        }
                    };
                    match kind {
                        0 => {
                            s.typography = !s.typography;
                            let c = self.prefs.dys.clone();
                            s.font = c.font;
                            s.size = c.size;
                            s.line = c.line;
                            s.letters = c.letters;
                            s.words = c.words;
                            s.paragraphs = c.paragraphs;
                        }
                        1 | 2 | 4 | 5 | 13 => {
                            let mode = match kind {
                                1 => Colour::Syllables,
                                2 => Colour::Sounds,
                                4 => Colour::Lines2,
                                13 => Colour::Words,
                                _ => Colour::Lines3,
                            };
                            s.colour = if s.colour == mode { Colour::None } else { mode };
                        }
                        3 => s.silent = !s.silent,
                        6 | 7 => {
                            let n = if kind == 6 { 1 } else { 2 };
                            s.bands = if s.bands == n { 0 } else { n };
                        }
                        8 => s.digits = !s.digits,
                        9 => s.landmarks = !s.landmarks,
                        _ => {}
                    }
                    s.whole = self.dys.whole;
                    self.start_dys(s, false, &ctx);
                }
            }
        }
    }
}
