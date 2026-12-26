use eframe::egui;

pub fn draw_progress_bar(ui: &mut egui::Ui, progress: f32) {
    let desired_size = egui::vec2(440.0_f32, 16.0_f32);
    let (rect, _) = ui.allocate_exact_size(desired_size, egui::Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, 0.0_f32, egui::Color32::from_rgb(24, 24, 24));
    painter.rect_stroke(
        rect,
        0.0_f32,
        egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(90, 90, 90)),
    );

    let clamped = progress.clamp(0.0_f32, 1.0_f32);
    if clamped > 0.0_f32 {
        let inner = rect.shrink(2.0_f32);
        let fill_width = inner.width() * clamped;
        let fill_rect =
            egui::Rect::from_min_size(inner.min, egui::vec2(fill_width, inner.height()));

        painter.rect_filled(fill_rect, 0.0_f32, egui::Color32::WHITE);
    }
}
