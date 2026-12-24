use crate::audio::AudioOut;
use eframe::egui;

pub struct AudioControls {
    pub muted: bool,
    pub volume: f32,
}

impl AudioControls {
    pub fn new() -> Self {
        Self {
            muted: false,
            volume: 0.75,
        }
    }

    pub fn apply(&self, audio: &AudioOut) {
        audio.set_volume(self.volume);
        audio.set_muted(self.muted);
    }

    pub fn render_menu_items(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        if ui.checkbox(&mut self.muted, "🔇 Mute Audio").changed() {
            changed = true;
        }

        let mut vol_pct = (self.volume * 100.0).round() as i32;
        ui.add_enabled_ui(!self.muted, |ui| {
            let slider = egui::Slider::new(&mut vol_pct, 0..=100)
                .text("Volume")
                .suffix("%");
            if ui.add(slider).changed() {
                self.volume = (vol_pct as f32) / 100.0;
                changed = true;
            }
        });

        changed
    }
}
