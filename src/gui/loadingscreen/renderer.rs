use super::steps::{current_step_status, TOTAL_BOOT_STEPS};
use super::widgets::{draw_progress_bar, draw_step_checklist};
use eframe::egui;

pub fn render_loading_screen(ctx: &egui::Context, step: usize, elapsed_secs: f32) {
    let progress = (step as f32 / TOTAL_BOOT_STEPS as f32).clamp(0.0_f32, 1.0_f32);
    let percent = (progress * 100.0_f32).round() as u32;

    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(egui::Color32::from_rgb(11, 13, 20)))
        .show(ctx, |ui| {
            let center = ui.max_rect().center();
            let card_size = egui::vec2(480.0_f32, 370.0_f32);
            let card_rect = egui::Rect::from_center_size(center, card_size);

            let painter = ui.painter();
            painter.rect_filled(
                card_rect,
                16.0_f32,
                egui::Color32::from_rgb(18, 22, 32),
            );
            painter.rect_stroke(
                card_rect,
                16.0_f32,
                egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(56, 68, 96)),
            );

            ui.allocate_ui_at_rect(card_rect.shrink(24.0_f32), |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(4.0_f32);
                    ui.label(
                        egui::RichText::new("RustBox")
                            .size(46.0_f32)
                            .strong()
                            .color(egui::Color32::WHITE),
                    );
                    ui.label(
                        egui::RichText::new("MULTI-CONSOLE RETRO EMULATOR")
                            .size(12.0_f32)
                            .strong()
                            .color(egui::Color32::from_rgb(125, 145, 185)),
                    );

                    ui.add_space(18.0_f32);
                    draw_progress_bar(ui, progress, elapsed_secs);
                    ui.add_space(8.0_f32);

                    ui.label(
                        egui::RichText::new(format!("{}%", percent))
                            .size(20.0_f32)
                            .strong()
                            .color(egui::Color32::from_rgb(100, 220, 155)),
                    );

                    ui.label(
                        egui::RichText::new(format!("{}...", current_step_status(step)))
                            .size(13.0_f32)
                            .color(egui::Color32::from_rgb(185, 198, 224)),
                    );

                    ui.add_space(14.0_f32);
                });

                draw_step_checklist(ui, step);

                ui.vertical_centered(|ui| {
                    ui.add_space(14.0_f32);
                    ui.label(
                        egui::RichText::new("CHIP-8  •  GAME BOY  •  GAME BOY COLOR  •  NES")
                            .size(11.0_f32)
                            .color(egui::Color32::from_rgb(105, 118, 148)),
                    );
                });
            });
        });
}
