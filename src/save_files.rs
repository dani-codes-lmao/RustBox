use std::fs;
use std::path::PathBuf;

pub fn has_battery_ram(rom: &[u8]) -> bool {
    let cart_type = rom.get(0x0147).copied().unwrap_or(0);
    matches!(
        cart_type,
        0x03 | 0x06 | 0x09 | 0x0D | 0x0F | 0x10 | 0x13 | 0x1B | 0x1E | 0x22 | 0xFF
    )
}

pub fn expected_save_len(rom: &[u8]) -> usize {
    let cart_type = rom.get(0x0147).copied().unwrap_or(0);
    if cart_type == 0x06 {
        return 512;
    }
    match rom.get(0x0149).copied().unwrap_or(0) {
        0x01 => 2 * 1024,
        0x02 => 8 * 1024,
        0x03 => 32 * 1024,
        0x04 => 128 * 1024,
        0x05 => 64 * 1024,
        _ => {
            if has_battery_ram(rom) {
                8 * 1024
            } else {
                0
            }
        }
    }
}

pub fn saves_dir() -> PathBuf {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            return dir.join("saves");
        }
    }
    PathBuf::from("saves")
}

pub fn ensure_saves_dir() {
    let _ = fs::create_dir_all(saves_dir());
}

pub fn sanitize_rom_stem(display_name: &str) -> String {
    let stem = display_name
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(display_name);

    let cleaned: String = stem
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            _ => c,
        })
        .collect();

    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "untitled".to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn save_path_for(display_name: &str) -> PathBuf {
    saves_dir().join(format!("{}.sav", sanitize_rom_stem(display_name)))
}

pub fn state_path_for(display_name: &str, slot: u8) -> PathBuf {
    let clamped_slot = slot.clamp(1, 3);
    saves_dir().join(format!(
        "{}.slot{}.state",
        sanitize_rom_stem(display_name),
        clamped_slot
    ))
}

pub fn state_exists(display_name: &str, slot: u8) -> bool {
    state_path_for(display_name, slot).is_file()
}

pub fn read_state_file(display_name: &str, slot: u8) -> Option<Vec<u8>> {
    fs::read(state_path_for(display_name, slot)).ok()
}

pub fn write_state_file(display_name: &str, slot: u8, data: &[u8]) -> bool {
    if data.is_empty() {
        return false;
    }
    ensure_saves_dir();
    fs::write(state_path_for(display_name, slot), data).is_ok()
}

pub fn read_save_file(display_name: &str) -> Option<Vec<u8>> {
    fs::read(save_path_for(display_name)).ok()
}

pub fn write_save_file(display_name: &str, data: &[u8]) {
    if data.is_empty() {
        return;
    }
    ensure_saves_dir();
    let _ = fs::write(save_path_for(display_name), data);
}
