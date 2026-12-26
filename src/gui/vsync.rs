use super::restart::restart_application;
use crate::settings_store::StoredSettings;
use eframe::egui;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct VsyncSetting {
    pub enabled: bool,
}

impl VsyncSetting {
    pub fn load_from_disk() -> Self {
        let stored = StoredSettings::load();
        Self {
            enabled: stored.vsync,
        }
    }

    pub fn save_to_disk(&self) {
        let mut stored = StoredSettings::load();
        stored.vsync = self.enabled;
        stored.save();
    }

    pub fn render_checkbox(&mut self, ui: &mut egui::Ui) -> bool {
        if ui
            .checkbox(&mut self.enabled, "VSync")
            .on_hover_text("Synchronize presentation with monitor refresh rate (restarts RustBox)")
            .changed()
        {
            self.save_to_disk();
            ui.close_menu();
            restart_application(ui.ctx());
            return true;
        }
        false
    }
}
