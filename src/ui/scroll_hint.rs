use super::*;
pub(super) fn paint(ui: &egui::Ui, rect: egui::Rect, remaining: bool) {
    if !remaining || rect.height() < 35. {
        return;
    }
    let r = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.bottom() - 22.),
        rect.right_bottom(),
    );
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(r.left_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(r.right_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(r.right_bottom(), Color32::from_white_alpha(245));
    mesh.colored_vertex(r.left_bottom(), Color32::from_white_alpha(245));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
    ui.painter().text(egui::pos2(rect.center().x,rect.bottom()-10.),egui::Align2::CENTER_CENTER,"↓ Faire défiler",egui::FontId::proportional(12.),Color32::from_rgb(40,66,104));
}
