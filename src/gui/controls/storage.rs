use super::ControlConfig;
use eframe::egui::Key;
use std::fs;
use std::path::PathBuf;

const CONTROLS_FILE_NAME: &str = "rustbox_controls.json";

const GB_JSON_KEYS: [&str; 8] = [
    "up", "down", "left", "right", "a", "b", "select", "start",
];

const CHIP8_JSON_KEYS: [&str; 16] = [
    "0", "1", "2", "3", "4", "5", "6", "7",
    "8", "9", "A", "B", "C", "D", "E", "F",
];

pub fn controls_file_path() -> PathBuf {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            return dir.join(CONTROLS_FILE_NAME);
        }
    }
    PathBuf::from(CONTROLS_FILE_NAME)
}

pub fn save_to_disk(cfg: &ControlConfig) {
    let mut json = String::from("{\n  \"gameboy\": {\n");
    for (i, field) in GB_JSON_KEYS.iter().enumerate() {
        let comma = if i + 1 < GB_JSON_KEYS.len() { "," } else { "" };
        json.push_str(&format!(
            "    \"{}\": \"{}\"{}\n",
            field,
            key_to_str(cfg.gb[i]),
            comma
        ));
    }
    json.push_str("  },\n  \"chip8\": {\n");
    for (i, field) in CHIP8_JSON_KEYS.iter().enumerate() {
        let comma = if i + 1 < CHIP8_JSON_KEYS.len() { "," } else { "" };
        json.push_str(&format!(
            "    \"{}\": \"{}\"{}\n",
            field,
            key_to_str(cfg.chip8[i]),
            comma
        ));
    }
    json.push_str("  }\n}\n");

    let _ = fs::write(controls_file_path(), json);
}

pub fn load_from_disk(cfg: &mut ControlConfig) {
    let Ok(contents) = fs::read_to_string(controls_file_path()) else {
        return;
    };

    if let Some(gb_obj) = extract_object(&contents, "gameboy") {
        for (i, field) in GB_JSON_KEYS.iter().enumerate() {
            if let Some(val) = extract_string_field(gb_obj, field) {
                if let Some(k) = str_to_key(&val) {
                    cfg.gb[i] = k;
                }
            }
        }
    }

    if let Some(c8_obj) = extract_object(&contents, "chip8") {
        for (i, field) in CHIP8_JSON_KEYS.iter().enumerate() {
            if let Some(val) = extract_string_field(c8_obj, field) {
                if let Some(k) = str_to_key(&val) {
                    cfg.chip8[i] = k;
                }
            }
        }
    }
}

fn extract_object<'a>(src: &'a str, section: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", section);
    let start_key = src.find(&needle)?;
    let rest = &src[start_key + needle.len()..];
    let open = rest.find('{')?;
    let body = &rest[open + 1..];
    let close = body.find('}')?;
    Some(&body[..close])
}

fn extract_string_field(obj: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let pos = obj.find(&needle)?;
    let rest = &obj[pos + needle.len()..];
    let colon = rest.find(':')?;
    let after_colon = rest[colon + 1..].trim_start();
    let after_quote = after_colon.strip_prefix('"')?;
    let end_quote = after_quote.find('"')?;
    Some(after_quote[..end_quote].to_string())
}

pub fn key_to_str(key: Key) -> &'static str {
    key.name()
}

pub fn str_to_key(name: &str) -> Option<Key> {
    Key::from_name(name)
}
