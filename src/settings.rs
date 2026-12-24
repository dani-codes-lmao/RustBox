use eframe::egui;
use std::time::Duration;

#[derive(PartialEq, Clone, Copy)]
pub enum FpsCap {
    Fps10,
    Fps30,
    Fps60,
    Fps120,
    Fps240,
    Fps480,
    Uncapped,
}

impl FpsCap {
    pub fn label(&self) -> &'static str {
        match self {
            FpsCap::Fps10 => "10 FPS",
            FpsCap::Fps30 => "30 FPS",
            FpsCap::Fps60 => "60 FPS",
            FpsCap::Fps120 => "120 FPS",
            FpsCap::Fps240 => "240 FPS",
            FpsCap::Fps480 => "480 FPS",
            FpsCap::Uncapped => "Uncapped",
        }
    }

    pub fn frame_duration(&self) -> Option<Duration> {
        match self {
            FpsCap::Fps10 => Some(Duration::from_secs_f64(1.0 / 10.0)),
            FpsCap::Fps30 => Some(Duration::from_secs_f64(1.0 / 30.0)),
            FpsCap::Fps60 => Some(Duration::from_secs_f64(1.0 / 60.0)),
            FpsCap::Fps120 => Some(Duration::from_secs_f64(1.0 / 120.0)),
            FpsCap::Fps240 => Some(Duration::from_secs_f64(1.0 / 240.0)),
            FpsCap::Fps480 => Some(Duration::from_secs_f64(1.0 / 480.0)),
            FpsCap::Uncapped => None,
        }
    }
}

pub struct Settings {
    pub show_fps: bool,
    pub show_controls: bool,
    pub fps_cap: FpsCap,
}

impl Settings {
    pub fn new() -> Self {
        Self {
            show_fps: false,
            show_controls: false,
            fps_cap: FpsCap::Fps60,
        }
    }

    /// Renders the Settings dropdown menu inside the top bar
    pub fn render_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("⚙ Settings", |ui| {
            ui.set_min_width(175.0);
            ui.checkbox(&mut self.show_fps, "Show FPS");
            ui.checkbox(&mut self.show_controls, "Controls Guide");
            ui.separator();

            ui.menu_button(format!("Cap FPS: {}", self.fps_cap.label()), |ui| {
                let options = [
                    FpsCap::Fps10,
                    FpsCap::Fps30,
                    FpsCap::Fps60,
                    FpsCap::Fps120,
                    FpsCap::Fps240,
                    FpsCap::Fps480,
                    FpsCap::Uncapped,
                ];
                for cap in options {
                    if ui
                        .selectable_label(self.fps_cap == cap, cap.label())
                        .clicked()
                    {
                        self.fps_cap = cap;
                        ui.close_menu();
                    }
                }
            });
        });
    }

    /// Renders the floating FPS pill and optional Controls popup
    pub fn render_fps_hud(&mut self, ctx: &egui::Context, fps: f32) {
        if self.show_fps {
            egui::Area::new(egui::Id::new("fps_hud"))
                .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 44.0))
                .interactable(false)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgba_unmultiplied(15, 18, 24, 210))
                        .rounding(egui::Rounding::same(6.0))
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            egui::Color32::from_rgba_unmultiplied(80, 220, 140, 120),
                        ))
                        .inner_margin(egui::Margin::symmetric(10.0, 5.0))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!("⚡ {:.0} FPS", fps))
                                    .monospace()
                                    .strong()
                                    .size(13.0)
                                    .color(egui::Color32::from_rgb(100, 240, 160)),
                            );
                        });
                });
        }

        if self.show_controls {
            egui::Window::new("🎮 Controls Guide")
                .open(&mut self.show_controls)
                .resizable(false)
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("CHIP-8 Keypad  →  PC Keyboard");
                    ui.separator();
                    ui.monospace("1 2 3 C        →  1 2 3 4");
                    ui.monospace("4 5 6 D        →  Q W E R");
                    ui.monospace("7 8 9 E        →  A S D F");
                    ui.monospace("A 0 B F        →  Z X C V");
                });
        }
    }
}
