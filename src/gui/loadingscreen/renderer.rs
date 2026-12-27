use super::steps::current_step_status;
use super::widgets::draw_progress_bar;
use eframe::egui;

pub fn render_loading_screen(
    ctx: &egui::Context,
    step: usize,
    percent: u32,
    _elapsed_secs: f32,
    slow_mo: bool,
) {
    let clamped_percent = percent.min(100);
    let progress = clamped_percent as f32 / 100.0_f32;

    let backdrop = egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("rustbox_boot_backdrop"),
    );
    ctx.layer_painter(backdrop).rect_filled(
        ctx.screen_rect(),
        0.0_f32,
        egui::Color32::BLACK,
    );

    egui::Area::new(egui::Id::new("rustbox_boot_splash_card"))
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            ui.set_width(540.0_f32);
            ui.vertical_centered(|ui| {
                if slow_mo {
                    ui.label(
                        egui::RichText::new("SLOW-MOTION REPLAY")
                            .size(11.0_f32)
                            .strong()
                            .color(egui::Color32::from_rgb(160, 160, 160)),
                    );
                    ui.add_space(6.0_f32);
                }

                ui.label(
                    egui::RichText::new("RustBox")
                        .size(96.0_f32)
                        .strong()
                        .color(egui::Color32::WHITE),
                );

                ui.add_space(4.0_f32);
                ui.label(
                    egui::RichText::new("loading...")
                        .size(15.0_f32)
                        .color(egui::Color32::from_rgb(150, 150, 150)),
                );

                ui.add_space(28.0_f32);
                draw_progress_bar(ui, progress);
                ui.add_space(14.0_f32);

                ui.label(
                    egui::RichText::new(format!(
                        "{}%  —  {}...",
                        clamped_percent,
                        current_step_status(step)
                    ))
                    .size(14.0_f32)
                    .color(egui::Color32::from_rgb(200, 200, 200)),
                );
            });
        });
}
