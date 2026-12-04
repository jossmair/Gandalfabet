//! Drag bar handles to edit measures; text fields remain the precise alternative.
use super::*;
pub(super) fn plot(ui: &mut egui::Ui, labels: &[String], values: &mut [String], line: bool) {
    let parsed: Option<Vec<f32>> = values
        .iter()
        .map(|v| v.replace(',', ".").parse().ok())
        .collect();
    let Some(nums) = parsed else {
        return;
    };
    if nums.is_empty() || nums.iter().any(|v| !v.is_finite()) {
        return;
    }
    let lo = nums.iter().copied().fold(0f32, f32::min);
    let hi = nums.iter().copied().fold(0f32, f32::max);
    let span = (hi - lo).max(1.);
    if !span.is_finite() {
        return;
    }
    let domain = nice_domain(lo,hi);
    ui.label(
        RichText::new("Glisse les points pour ajuster les mesures.")
            .size(12.)
            .color(ribbon::MUTED),
    );
    let width = ui.available_width();
    let rect = ui.allocate_space(egui::vec2(width, (ui.ctx().content_rect().height()*0.18).clamp(110.,145.))).1;
    ui.painter()
        .rect_filled(rect, 12., Color32::from_rgb(246, 249, 254));
    let plot = egui::Rect::from_min_max(
        rect.min + egui::vec2(34., 20.),
        rect.max - egui::vec2(16., 35.),
    );
    let key = ui.id().with("chart-domain");
    let stored = ui.ctx().data(|d| d.get_temp::<(f32, f32)>(key));
    let (low, high) = if ui.input(|i| i.pointer.any_down()) {
        stored.unwrap_or(domain)
    } else {
        domain
    };
    let range = (high - low).max(1.);
    let y = |v: f32| plot.bottom() - (v - low) / range * plot.height();
    let zero = y(0.);
    for i in 0..=4{let value=low+(high-low)*i as f32/4.;let yy=y(value);ui.painter().line_segment([egui::pos2(plot.left(),yy),egui::pos2(plot.right(),yy)],egui::Stroke::new(0.7,Color32::from_rgb(218,227,240)));ui.painter().text(egui::pos2(plot.left()-5.,yy),egui::Align2::RIGHT_CENTER,tick_label(value),egui::FontId::proportional(10.5),INK);}
    ui.painter().line_segment([plot.left_top(),plot.left_bottom()],egui::Stroke::new(1.,Color32::from_rgb(130,151,180)));
    ui.painter().line_segment(
        [
            egui::pos2(plot.left(), zero),
            egui::pos2(plot.right(), zero),
        ],
        egui::Stroke::new(1., Color32::from_rgb(160, 179, 204)),
    );
    let step = plot.width() / nums.len() as f32;
    if line {let points=nums.iter().enumerate().map(|(i,n)|egui::pos2(plot.left()+step*(i as f32+0.5),y(*n))).collect();ui.painter().add(egui::Shape::line(points,egui::Stroke::new(2.5,BLUE)));}
    for (i, num) in nums.iter().enumerate() {
        let x = plot.left() + step * (i as f32 + 0.5);
        let top = y(*num);
        let bar = egui::Rect::from_two_pos(
            egui::pos2(x - step * 0.3, zero),
            egui::pos2(x + step * 0.3, top),
        );
        if !line {ui.painter().rect_filled(bar, 5., Color32::from_rgb(96, 151, 250));}
        let handle = egui::pos2(x, top);
        ui.painter().circle_filled(handle, 6., BLUE);
        ui.painter()
            .circle_stroke(handle, 6., egui::Stroke::new(2., Color32::WHITE));
        let hit = egui::Rect::from_center_size(handle, egui::vec2(step.min(36.), 30.));
        let r = ui
            .interact(hit, ui.id().with(("chart-bar", i)), egui::Sense::drag())
            .on_hover_cursor(egui::CursorIcon::ResizeVertical)
            .on_hover_text(format!("Ajuster la mesure {}", labels[i]));
        ui.ctx()
            .data_mut(|d| d.insert_temp(egui::Id::new(("chart-bar-rect", i)), hit));
        r.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Slider,
                true,
                format!("Mesure {}", labels[i]),
            )
        });
        if r.drag_started() {
            ui.ctx().data_mut(|d| d.insert_temp(key, (low, high)));
        }
        if r.dragged() {
            if let Some(p) = r.interact_pointer_pos() {
                let value = (low + (plot.bottom() - p.y) / plot.height() * range).clamp(low, high);
                values[i] = format!("{:.1}", value).replace('.', ",");
            }
        }
        ui.painter().text(
            handle - egui::vec2(0., 15.),
            egui::Align2::CENTER_CENTER,
            &values[i],
            egui::FontId::proportional(12.),
            INK,
        );
        let title: String = labels[i]
            .chars()
            .take((step / 6.).max(3.) as usize)
            .collect();
        ui.painter().text(
            egui::pos2(x, plot.bottom() + 18.),
            egui::Align2::CENTER_CENTER,
            title,
            egui::FontId::proportional(11.),
            INK,
        );
    }
    if !ui.input(|i| i.pointer.any_down()) {
        ui.ctx().data_mut(|d| d.remove::<(f32, f32)>(key));
    }
}

pub(super) fn cartesian(ui:&mut egui::Ui,xs:&mut [String],ys:&mut [String],connect:bool){
 let parse=|s:&String|s.replace(',',".").parse::<f32>().ok().filter(|v|v.is_finite());let Some(x)=xs.iter().map(parse).collect::<Option<Vec<_>>>()else{return;};let Some(y)=ys.iter().map(parse).collect::<Option<Vec<_>>>()else{return;};if x.is_empty()||x.len()!=y.len(){return;}
 let bounds=|v:&[f32]|nice_domain(v.iter().copied().fold(0.,f32::min),v.iter().copied().fold(0.,f32::max));
 let key=ui.id().with("cartesian-domain");let current=(bounds(&x),bounds(&y));let domain=if ui.input(|i|i.pointer.any_down()){ui.ctx().data(|d|d.get_temp::<((f32,f32),(f32,f32))>(key)).unwrap_or(current)}else{current};
 let rect=ui.allocate_space(egui::vec2(ui.available_width(),(ui.ctx().content_rect().height()*0.18).clamp(110.,145.))).1;ui.painter().rect_filled(rect,12.,Color32::from_rgb(246,249,254));let plot=rect.shrink2(egui::vec2(34.,26.));let((xmin,xmax),(ymin,ymax))=domain;
 let at=|x:f32,y:f32|egui::pos2(plot.left()+(x-xmin)/(xmax-xmin).max(0.001)*plot.width(),plot.bottom()-(y-ymin)/(ymax-ymin).max(0.001)*plot.height());
 for i in 0..=4{let xx=xmin+(xmax-xmin)*i as f32/4.;let yy=ymin+(ymax-ymin)*i as f32/4.;let px=at(xx,0.).x;let py=at(0.,yy).y;ui.painter().line_segment([egui::pos2(px,plot.top()),egui::pos2(px,plot.bottom())],egui::Stroke::new(0.7,Color32::from_rgb(218,227,240)));ui.painter().line_segment([egui::pos2(plot.left(),py),egui::pos2(plot.right(),py)],egui::Stroke::new(0.7,Color32::from_rgb(218,227,240)));ui.painter().text(egui::pos2(px,plot.bottom()+11.),egui::Align2::CENTER_CENTER,tick_label(xx),egui::FontId::proportional(10.5),INK);ui.painter().text(egui::pos2(plot.left()-4.,py),egui::Align2::RIGHT_CENTER,tick_label(yy),egui::FontId::proportional(10.5),INK);}
 ui.painter().line_segment([at(xmin,0.),at(xmax,0.)],egui::Stroke::new(1.2,INK));ui.painter().line_segment([at(0.,ymin),at(0.,ymax)],egui::Stroke::new(1.2,INK));
 let points=x.iter().zip(&y).map(|(x,y)|at(*x,*y)).collect::<Vec<_>>();if connect{ui.painter().add(egui::Shape::line(points.clone(),egui::Stroke::new(2.,BLUE)));}
 for(i,p)in points.into_iter().enumerate(){ui.painter().circle_filled(p,5.,BLUE);let r=ui.interact(egui::Rect::from_center_size(p,egui::vec2(26.,26.)),ui.id().with(("cartesian-point",i)),egui::Sense::drag()).on_hover_text("Glisser le point pour modifier X et Y").on_hover_cursor(egui::CursorIcon::Grab);if r.drag_started(){ui.ctx().data_mut(|d|d.insert_temp(key,domain));}if r.dragged(){if let Some(p)=r.interact_pointer_pos(){xs[i]=format!("{:.2}",xmin+(p.x-plot.left())/plot.width()*(xmax-xmin)).replace('.',",");ys[i]=format!("{:.2}",ymin+(plot.bottom()-p.y)/plot.height()*(ymax-ymin)).replace('.',",");}}}
}

// Four equal intervals, with a round 1 / 2 / 5 step.
fn nice_domain(low:f32,high:f32)->(f32,f32){
 let raw=((high-low)/4.).max(0.001);let mag=10f32.powf(raw.log10().floor());let step=[1.,2.,5.,10.].into_iter().map(|m|m*mag).find(|s|*s>=raw).unwrap_or(mag*10.);
 let start=(low/step).floor()*step;let step=if start+4.*step<high{step*2.}else{step};((low/step).floor()*step,(low/step).floor()*step+4.*step)
}

fn tick_label(v:f32)->String{if v.fract().abs()<0.00001{format!("{v:.0}")}else{format!("{v:.3}").trim_end_matches('0').trim_end_matches('.').replace('.',",")}}
