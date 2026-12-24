use super::sampler::ResourceSnapshot;
use eframe::egui::{self, Color32, RichText};

/// Draggable, closable floating window showing RustBox vs. Total System usage.
pub fn render_window(ctx: &egui::Context, open: &mut bool, s: &ResourceSnapshot) {
    let bg_black = Color32::from_rgb(16, 16, 18);
    let card_dark = Color32::from_rgb(26, 26, 30);
    let border_gray = Color32::from_rgb(64, 64, 70);
    let label_gray = Color32::from_rgb(165, 165, 175);
    let value_white = Color32::from_rgb(245, 245, 248);

    let window_frame = egui::Frame::window(&ctx.style())
        .fill(bg_black)
        .stroke(egui::Stroke::new(1.0_f32, border_gray))
        .rounding(egui::Rounding::same(8.0));

    egui::Window::new("Resource Monitor")
        .open(open)
        .frame(window_frame)
        .resizable(false)
        .collapsible(false)
        .default_width(310.0)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);

            // Section 1: RustBox Process
            egui::Frame::none()
                .fill(card_dark)
                .stroke(egui::Stroke::new(1.0_f32, border_gray))
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("RUSTBOX PROCESS")
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(label_gray),
                    );
                    ui.add_space(4.0);

                    egui::Grid::new("res_app_grid")
                        .num_columns(2)
                        .spacing([28.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("CPU").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!("{:.1}%", s.app_cpu_pct))
                                    .monospace()
                                    .strong()
                                    .color(value_white),
                            );
                            ui.end_row();

                            ui.label(RichText::new("GPU").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!("{:.1}%", s.app_gpu_pct))
                                    .monospace()
                                    .strong()
                                    .color(value_white),
                            );
                            ui.end_row();

                            ui.label(RichText::new("RAM").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!("{:.1} MB", s.app_ram_mb))
                                    .monospace()
                                    .strong()
                                    .color(value_white),
                            );
                            ui.end_row();

                            ui.label(RichText::new("Disk").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!("{:.2} MB/s", s.app_disk_mb_s))
                                    .monospace()
                                    .strong()
                                    .color(value_white),
                            );
                            ui.end_row();
                        });
                });

            // Section 2: Total System
            egui::Frame::none()
                .fill(card_dark)
                .stroke(egui::Stroke::new(1.0_f32, border_gray))
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("TOTAL SYSTEM")
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(label_gray),
                    );
                    ui.add_space(4.0);

                    egui::Grid::new("res_sys_grid")
                        .num_columns(2)
                        .spacing([28.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("CPU").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!("{:.1}%", s.sys_cpu_pct))
                                    .monospace()
                                    .strong()
                                    .color(value_white),
                            );
                            ui.end_row();

                            ui.label(RichText::new("GPU").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!("{:.1}%", s.sys_gpu_pct))
                                    .monospace()
                                    .strong()
                                    .color(value_white),
                            );
                            ui.end_row();

                            ui.label(RichText::new("RAM").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!(
                                    "{:.1} / {:.1} GB ({:.0}%)",
                                    s.sys_ram_used_gb, s.sys_ram_total_gb, s.sys_ram_pct
                                ))
                                .monospace()
                                .strong()
                                .color(value_white),
                            );
                            ui.end_row();

                            ui.label(RichText::new("Disk").monospace().color(label_gray));
                            ui.label(
                                RichText::new(format!("{:.2} MB/s", s.sys_disk_mb_s))
                                    .monospace()
                                    .strong()
                                    .color(value_white),
                            );
                            ui.end_row();
                        });
                });
        });
}

/// Built-in sleek monochrome black/gray/white HUD positioned cleanly below the FPS pill.
pub fn render_builtin_hud(ctx: &egui::Context, fps_hud_visible: bool, s: &ResourceSnapshot) {
    let top_y = if fps_hud_visible { 80.0 } else { 44.0 };

    let bg_black = Color32::from_rgba_unmultiplied(14, 14, 16, 222);
    let border_dark_gray = Color32::from_rgba_unmultiplied(78, 78, 84, 190);
    let divider_gray = Color32::from_rgb(56, 56, 62);
    let light_gray = Color32::from_rgb(172, 172, 180);
    let pure_white = Color32::from_rgb(245, 245, 248);

    egui::Area::new(egui::Id::new("builtin_resource_hud"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, top_y))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(bg_black)
                .rounding(egui::Rounding::same(6.0))
                .stroke(egui::Stroke::new(1.0_f32, border_dark_gray))
                .inner_margin(egui::Margin::symmetric(10.0, 7.0))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 3.0);

                    // RustBox App row block
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("APP")
                                .monospace()
                                .strong()
                                .size(11.0)
                                .color(light_gray),
                        );
                        ui.label(
                            RichText::new(format!(
                                "CPU {:>4.1}% | GPU {:>4.1}% | RAM {:>5.1} MB | DISK {:>4.1} MB/s",
                                s.app_cpu_pct, s.app_gpu_pct, s.app_ram_mb, s.app_disk_mb_s
                            ))
                            .monospace()
                            .size(11.0)
                            .color(pure_white),
                        );
                    });

                    // Subtle dark-gray separator line
                    let (sep_rect, _) =
                        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(sep_rect, 0.0, divider_gray);

                    // Total System row block
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("SYS")
                                .monospace()
                                .strong()
                                .size(11.0)
                                .color(light_gray),
                        );
                        ui.label(
                            RichText::new(format!(
                                "CPU {:>4.1}% | GPU {:>4.1}% | RAM {:>4.1}/{:.1} GB ({:.0}%) | DISK {:>4.1} MB/s",
                                s.sys_cpu_pct,
                                s.sys_gpu_pct,
                                s.sys_ram_used_gb,
                                s.sys_ram_total_gb,
                                s.sys_ram_pct,
                                s.sys_disk_mb_s
                            ))
                            .monospace()
                            .size(11.0)
                            .color(pure_white),
                        );
                    });
                });
        });
}
