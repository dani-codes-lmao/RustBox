use super::ControlConfig;
use crate::settings_store::StoredSettings;
use eframe::egui::Key;

pub fn save_to_disk(cfg: &ControlConfig) {
    let mut stored = StoredSettings::load();
    for i in 0..8 {
        stored.gb_keys[i] = key_to_str(cfg.gb[i]).to_string();
    }
    for i in 0..16 {
        stored.chip8_keys[i] = key_to_str(cfg.chip8[i]).to_string();
    }
    stored.save();
}

pub fn load_from_disk(cfg: &mut ControlConfig) {
    let stored = StoredSettings::load();
    for i in 0..8 {
        if let Some(k) = str_to_key(&stored.gb_keys[i]) {
            cfg.gb[i] = k;
        }
    }
    for i in 0..16 {
        if let Some(k) = str_to_key(&stored.chip8_keys[i]) {
            cfg.chip8[i] = k;
        }
    }
}

pub fn key_to_str(key: Key) -> &'static str {
    key.name()
}

pub fn str_to_key(name: &str) -> Option<Key> {
    Key::from_name(name)
}
