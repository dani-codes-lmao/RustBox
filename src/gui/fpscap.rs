use eframe::egui;

#[derive(PartialEq, Clone, Copy)]
pub enum FpsCap {
    Fps10,
    Fps30,
    Fps60,
    Fps120,
    Fps165,
    Fps240,
    Fps480,
    Uncapped,
}

impl FpsCap {
    pub fn id(&self) -> &'static str {
        match self {
            FpsCap::Fps10 => "10",
            FpsCap::Fps30 => "30",
            FpsCap::Fps60 => "60",
            FpsCap::Fps120 => "120",
            FpsCap::Fps165 => "165",
            FpsCap::Fps240 => "240",
            FpsCap::Fps480 => "480",
            FpsCap::Uncapped => "uncapped",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "10" => FpsCap::Fps10,
            "30" => FpsCap::Fps30,
            "120" => FpsCap::Fps120,
            "165" => FpsCap::Fps165,
            "240" => FpsCap::Fps240,
            "480" => FpsCap::Fps480,
            "uncapped" => FpsCap::Uncapped,
            _ => FpsCap::Fps60,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            FpsCap::Fps10 => "10 FPS",
            FpsCap::Fps30 => "30 FPS",
            FpsCap::Fps60 => "60 FPS",
            FpsCap::Fps120 => "120 FPS",
            FpsCap::Fps165 => "165 FPS",
            FpsCap::Fps240 => "240 FPS",
            FpsCap::Fps480 => "480 FPS",
            FpsCap::Uncapped => "Uncapped",
        }
    }

    pub fn emu_step_duration(&self) -> Option<f64> {
        match self {
            FpsCap::Fps10 => Some(1.0 / 10.0),
            FpsCap::Fps30 => Some(1.0 / 30.0),
            FpsCap::Fps60 => Some(1.0 / 60.0),
            FpsCap::Fps120 => Some(1.0 / 120.0),
            FpsCap::Fps165 => Some(1.0 / 165.0),
            FpsCap::Fps240 => Some(1.0 / 240.0),
            FpsCap::Fps480 => Some(1.0 / 480.0),
            FpsCap::Uncapped => None,
        }
    }

    pub fn render_submenu(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.menu_button(format!("Game FPS: {}", self.label()), |ui| {
            let options = [
                FpsCap::Fps10,
                FpsCap::Fps30,
                FpsCap::Fps60,
                FpsCap::Fps120,
                FpsCap::Fps165,
                FpsCap::Fps240,
                FpsCap::Fps480,
                FpsCap::Uncapped,
            ];
            for cap in options {
                if ui.selectable_label(*self == cap, cap.label()).clicked() {
                    if *self != cap {
                        *self = cap;
                        changed = true;
                    }
                    ui.close_menu();
                }
            }
        });
        changed
    }
}

pub fn render_fps_hud(
    ctx: &egui::Context,
    show: bool,
    rom_loaded: bool,
    loop_fps: f32,
    game_fps: f32,
) {
    if !show {
        return;
    }

    let text = if !rom_loaded {
        "⚡ Idle".to_string()
    } else {
        let render_rounded = loop_fps.round() as u32;
        let emu_rounded = game_fps.round() as u32;
        if render_rounded > emu_rounded + 2 {
            format!("⚡ {} FPS ({} Hz)", render_rounded, emu_rounded)
        } else {
            format!("⚡ {} FPS", emu_rounded)
        }
    };

    egui::Area::new(egui::Id::new("fps_hud"))
        .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0_f32, 44.0_f32))
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_unmultiplied(15, 18, 24, 210))
                .rounding(egui::Rounding::same(6.0_f32))
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    egui::Color32::from_rgba_unmultiplied(80, 220, 140, 120),
                ))
                .inner_margin(egui::Margin::symmetric(10.0_f32, 5.0_f32))
                .show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(text)
                                .monospace()
                                .strong()
                                .size(13.0_f32)
                                .color(egui::Color32::from_rgb(100, 240, 160)),
                        )
                        .extend(),
                    );
                });
        });
}
