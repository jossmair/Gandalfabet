//! Optional real page previews, rasterised off the UI thread after typing settles.
use super::*;
pub(super) struct PagePane {
    pub visible: bool,
    key: (u64, u64),
    changed: Instant,
    rx: Option<Receiver<((u64, u64), Vec<egui::ColorImage>)>>,
    textures: Vec<egui::TextureHandle>,
}
impl Default for PagePane {
    fn default() -> Self {
        Self {
            visible: false,
            key: (0, 0),
            changed: Instant::now(),
            rx: None,
            textures: Vec::new(),
        }
    }
}
impl PagePane {
    pub fn sync(&mut self, word: &mut WordApp, ctx: &egui::Context) {
        if !self.visible {
            return;
        }
        let key = (word.session.document_id(), word.session.rev().wrapping_mul(2)+u64::from(!std::ptr::eq(word.session.display_doc(),&word.session.doc)));
        if key != self.key {
            self.key = key;
            self.changed = Instant::now();
        }
        if let Some((done, images)) = self.rx.as_ref().and_then(|r| r.try_recv().ok()) {
            self.rx = None;
            if done == self.key {
                self.textures = images
                    .into_iter()
                    .enumerate()
                    .map(|(i, img)| {
                        ctx.load_texture(
                            format!("page-preview-{i}"),
                            img,
                            egui::TextureOptions::LINEAR,
                        )
                    })
                    .collect();
            }
        }
        if self.rx.is_none() && self.changed.elapsed() > Duration::from_millis(400) {
            self.changed = Instant::now() + Duration::from_secs(86400);
            let doc = word.session.display_doc().clone();
            let layout = word.session.layout();
            let (tx, rx) = mpsc::channel();
            self.rx = Some(rx);
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let images = layout
                    .pages
                    .iter()
                    .take(50)
                    .map(|page| {
                        let rendered = wordcraft_engine::render::render_page(
                            &doc,
                            page,
                            0.17,
                            &Default::default(),
                        );
                        egui::ColorImage::from_rgba_premultiplied(
                            [rendered.width as usize, rendered.height as usize],
                            &rendered.pixels,
                        )
                    })
                    .collect();
                let _ = tx.send((key, images));
                ctx.request_repaint();
            });
        }
    }
    pub fn show(&self, root: &mut egui::Ui, count: usize, current: usize) -> Option<usize> {
        if !self.visible {
            return None;
        }
        let mut jump = None;
        egui::Panel::left("page-previews").exact_size(140.).resizable(false).frame(egui::Frame::new().fill(Color32::from_rgb(242,247,252)).inner_margin(12.)).show(root,|ui|{
            ui.label(RichText::new("Pages").strong().size(18.).color(INK));
            let mut n=current+1;ui.horizontal(|ui|{if ui.add(egui::DragValue::new(&mut n).custom_formatter(|v,r| egui::emath::format_with_decimals_in_range(v,r).replace('.',"," )).custom_parser(|s|s.trim().replace(',',".").parse().ok()).range(1..=count.max(1))).changed(){jump=Some(n-1);}ui.label(format!("/ {count}"));});
            egui::ScrollArea::vertical().show(ui,|ui|{for(i,texture)in self.textures.iter().enumerate(){ui.add_space(9.);let r=ui.add(egui::Button::image(egui::Image::new(texture).fit_to_exact_size(egui::vec2(102.,144.))));r.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,format!("Page {}",i+1)));if current==i{ui.painter().rect_stroke(r.rect.expand(1.),3.,egui::Stroke::new(2.,BLUE),egui::StrokeKind::Outside);}if r.clicked(){jump=Some(i);}ui.painter().rect_filled(egui::Rect::from_center_size(r.rect.center_bottom()-egui::vec2(0.,12.),egui::vec2(26.,20.)),7.,Color32::from_white_alpha(240));ui.painter().text(r.rect.center_bottom()-egui::vec2(0.,12.),egui::Align2::CENTER_CENTER,format!("{}",i+1),egui::FontId::proportional(11.),INK);}if {let r=ui.add_sized([100.,36.],egui::Button::new(RichText::new("+ Page").size(15.).color(BLUE)).corner_radius(10.)).on_hover_text("Ajouter une page blanche sans bandeau");r.widget_info(||egui::WidgetInfo::labeled(egui::WidgetType::Button,true,"Ajouter une page blanche sans bandeau"));ui.ctx().data_mut(|d|d.insert_temp(egui::Id::new("blank-page-plus-rect"),r.rect));r.clicked()}{jump=Some(usize::MAX);}if self.textures.is_empty(){ui.label("Préparation des aperçus…");}if count>50{ui.label("Aperçus des 50 premières pages. Le numéro ci-dessus accède à toutes les pages.");}});
        });
        jump
    }
}
