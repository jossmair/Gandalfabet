use super::*;
use chrono::{Datelike, NaiveDate};
pub(super) fn field(ui: &mut egui::Ui, value: &mut String) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(value)
                .hint_text("jj/mm/aaaa")
                .desired_width(140.)
                .margin(egui::vec2(9., 8.)),
        );
        let calendar=ui.menu_button("     Calendrier", |ui| {
            let selected = NaiveDate::parse_from_str(value, "%d/%m/%Y")
                .unwrap_or_else(|_| chrono::Local::now().date_naive());
            let id = ui.id().with("course-calendar-month");
            let (mut year, mut month) = ui
                .ctx()
                .data(|d| d.get_temp::<(i32, u32)>(id))
                .unwrap_or((selected.year(), selected.month()));
            ui.horizontal(|ui| {
                if ui.button("‹").on_hover_text("Mois précédent").clicked() {
                    if month == 1 {
                        year -= 1;
                        month = 12;
                    } else {
                        month -= 1;
                    }
                }
                ui.label(format!(
                    "{} {year}",
                    [
                        "Janvier",
                        "Février",
                        "Mars",
                        "Avril",
                        "Mai",
                        "Juin",
                        "Juillet",
                        "Août",
                        "Septembre",
                        "Octobre",
                        "Novembre",
                        "Décembre"
                    ][(month - 1) as usize]
                ));
                if ui.button("›").on_hover_text("Mois suivant").clicked() {
                    if month == 12 {
                        year += 1;
                        month = 1;
                    } else {
                        month += 1;
                    }
                }
            });
            year = year.clamp(1900, 2200);
            ui.ctx().data_mut(|d| d.insert_temp(id, (year, month)));
            if let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) {
                let offset = first.weekday().num_days_from_monday();
                egui::Grid::new(id.with("days"))
                    .spacing([3., 3.])
                    .show(ui, |ui| {
                        for name in ["L", "M", "M", "J", "V", "S", "D"] {
                            ui.label(name);
                        }
                        ui.end_row();
                        for i in 0..42 {
                            let day = (i as i32 - offset as i32 + 1) as u32;
                            if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
                                if ui
                                    .add_sized(
                                        [28., 27.],
                                        egui::Button::new(day.to_string())
                                            .selected(date == selected),
                                    )
                                    .clicked()
                                {
                                    *value = date.format("%d/%m/%Y").to_string();
                                    ui.close();
                                }
                            } else {
                                ui.allocate_space(egui::vec2(28., 27.));
                            }
                            if i % 7 == 6 {
                                ui.end_row();
                            }
                        }
                    });
            }
        })
        .response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Choisir la date du cours dans le calendrier");
        glyph::paint(ui,"edu-calendar",egui::Rect::from_center_size(calendar.rect.left_center()+egui::vec2(13.,0.),egui::vec2(18.,18.)));
    });
}
