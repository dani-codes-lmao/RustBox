use super::steps::{BOOT_STEP_LABELS, TOTAL_BOOT_STEPS};
use eframe::egui;

pub fn draw_progress_bar(ui: &mut egui::Ui, progress: f32, elapsed_secs: f32) {
    let desired_size = egui::vec2(400.0_f32, 16.0_f32);
    let (rect, _) = ui.allocate_exact_size(desired_size, egui::Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, 8.0_f32, egui::Color32::from_rgb(28, 34, 48));
    painter.rect_stroke(
        rect,
        8.0_f32,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(65, 78, 108)),
    );

    let clamped = progress.clamp(0.0_f32, 1.0_f32);
    if clamped > 0.0_f32 {
        let inner = rect.shrink(2.0_f32);
        let fill_width = inner.width() * clamped;
        let fill_rect =
            egui::Rect::from_min_size(inner.min, egui::vec2(fill_width, inner.height()));

        let pulse = ((elapsed_secs * 4.5_f32).sin() * 14.0_f32) as i16;
        let g = (195 + pulse).clamp(160, 235) as u8;
        let b = (145 + pulse).clamp(115, 185) as u8;

        painter.rect_filled(
            fill_rect,
            6.0_f32,
            egui::Color32::from_rgb(75, g, b),
        );
    }
}

pub fn draw_step_checklist(ui: &mut egui::Ui, current_step: usize) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0_f32;
        for (idx, label) in BOOT_STEP_LABELS.iter().enumerate() {
            let (icon, color) = if idx < current_step {
                ("✔", egui::Color32::from_rgb(100, 215, 150))
            } else if idx == current_step && current_step < TOTAL_BOOT_STEPS {
                ("▶", egui::Color32::from_rgb(245, 205, 95))
            } else {
                ("•", egui::Color32::from_rgb(95, 105, 130))
            };

            ui.horizontal(|ui| {
                ui.add_space(34.0_f32);
                ui.label(
                    egui::RichText::new(format!("{}  {}", icon, label))
                        .size(12.5_f32)
                        .color(color),
                );
            });
        }
    });
}
