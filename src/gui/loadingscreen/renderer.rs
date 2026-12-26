use super::steps::{current_step_status, TOTAL_BOOT_STEPS};
use super::widgets::{draw_progress_bar, draw_step_checklist};
use eframe::egui;

pub fn render_loading_screen(
    ctx: &egui::Context,
    step: usize,
    elapsed_secs: f32,
    slow_mo: bool,
) {
    let progress = (step as f32 / TOTAL_BOOT_STEPS as f32).clamp(0.0_f32, 1.0_f32);
    let percent = (progress * 100.0_f32).round() as u32;

    let backdrop = egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("rustbox_boot_backdrop"),
    );
    ctx.layer_painter(backdrop).rect_filled(
        ctx.screen_rect(),
        0.0_f32,
        egui::Color32::from_rgb(11, 13, 20),
    );

    let card_frame = egui::Frame::none()
        .fill(egui::Color32::from_rgb(18, 22, 32))
        .rounding(egui::Rounding::same(16.0_f32))
        .stroke(egui::Stroke::new(
            1.5_f32,
            egui::Color32::from_rgb(56, 68, 96),
        ))
        .inner_margin(egui::Margin::symmetric(32.0_f32, 26.0_f32));

    egui::Area::new(egui::Id::new("rustbox_boot_splash_card"))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            card_frame.show(ui, |ui| {
                ui.set_width(420.0_f32);
                ui.vertical_centered(|ui| {
                    if slow_mo {
                        ui.label(
                            egui::RichText::new("🎬 SLOW-MOTION REPLAY")
                                .size(11.0_f32)
                                .strong()
                                .color(egui::Color32::from_rgb(245, 205, 95)),
                        );
                        ui.add_space(2.0_f32);
                    }

                    ui.label(
                        egui::RichText::new("RustBox")
                            .size(48.0_f32)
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
                            .size(22.0_f32)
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


