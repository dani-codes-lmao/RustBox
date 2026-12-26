use crate::save_files::state_slot_exists;
use eframe::egui;
use std::time::{Duration, Instant};

pub struct SaveStateControl {
    pub active_slot: u8,
    pub save_requested: bool,
    pub load_requested: bool,
    status_toast: Option<(String, Instant)>,
}

impl SaveStateControl {
    pub fn new() -> Self {
        Self {
            active_slot: 1,
            save_requested: false,
            load_requested: false,
            status_toast: None,
        }
    }

    pub fn handle_hotkeys(&mut self, ctx: &egui::Context, rom_loaded: bool) {
        self.save_requested = false;
        self.load_requested = false;

        if !rom_loaded || ctx.wants_keyboard_input() {
            return;
        }

        ctx.input(|i| {
            if !i.focused {
                return;
            }
            if i.key_pressed(egui::Key::F5) {
                self.save_requested = true;
            }
            if i.key_pressed(egui::Key::F8) {
                self.load_requested = true;
            }
        });
    }

    pub fn render_controls(&mut self, ui: &mut egui::Ui, rom_loaded: bool, rom_name: &str) {
        ui.separator();
        ui.label("Slot:");

        for slot in 1..=3u8 {
            let filled = rom_loaded && state_slot_exists(rom_name, slot);
            let label = if filled {
                format!("{}*", slot)
            } else {
                format!("{}", slot)
            };
            if ui
                .selectable_label(self.active_slot == slot, label)
                .on_hover_text(if filled {
                    format!("Save Slot {} (saved)", slot)
                } else {
                    format!("Save Slot {} (empty)", slot)
                })
                .clicked()
            {
                self.active_slot = slot;
            }
        }

        if ui
            .add_enabled(rom_loaded, egui::Button::new("💾 Save"))
            .on_hover_text(format!("Save State to Slot {} (F5)", self.active_slot))
            .clicked()
        {
            self.save_requested = true;
        }

        let can_load = rom_loaded && state_slot_exists(rom_name, self.active_slot);
        if ui
            .add_enabled(can_load, egui::Button::new("📂 Load"))
            .on_hover_text(format!("Load State from Slot {} (F8)", self.active_slot))
            .clicked()
        {
            self.load_requested = true;
        }
    }

    pub fn notify_saved(&mut self, slot: u8) {
        self.status_toast = Some((format!("Saved Slot {}", slot), Instant::now()));
    }

    pub fn notify_loaded(&mut self, slot: u8) {
        self.status_toast = Some((format!("Loaded Slot {}", slot), Instant::now()));
    }

    pub fn render_status_badge(&mut self, ui: &mut egui::Ui) {
        if let Some((ref msg, at)) = self.status_toast {
            if at.elapsed() < Duration::from_secs(3) {
                ui.separator();
                ui.colored_label(egui::Color32::from_rgb(120, 235, 160), msg);
            } else {
                self.status_toast = None;
            }
        }
    }
}
