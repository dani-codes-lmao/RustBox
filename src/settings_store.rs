use std::fs;
use std::path::PathBuf;

pub const SETTINGS_FILE_NAME: &str = "settings.json";

#[derive(Clone, Debug)]
pub struct StoredSettings {
    pub graphics_api: String,
    pub vsync: bool,
    pub delta_lock: bool,
    pub integer_scaling: bool,
    pub scale_factor: String,
    pub screen_filter: String,
    pub show_fps: bool,
    pub monitor_enabled: bool,
    pub monitor_mode: String,
    pub audio_muted: bool,
    pub audio_volume: f32,
    pub fps_cap: String,
    pub chip8_palette: String,
    pub gb_palette: String,
    pub gb_keys: [String; 8],
    pub chip8_keys: [String; 16],
}

impl Default for StoredSettings {
    fn default() -> Self {
        Self {
            graphics_api: "auto".to_string(),
            vsync: true,
            delta_lock: true,
            integer_scaling: false,
            scale_factor: "auto".to_string(),
            screen_filter: "none".to_string(),
            show_fps: false,
            monitor_enabled: false,
            monitor_mode: "builtin".to_string(),
            audio_muted: false,
            audio_volume: 0.75,
            fps_cap: "60".to_string(),
            chip8_palette: "classic_bw".to_string(),
            gb_palette: "classic_green".to_string(),
            gb_keys: [
                "W".to_string(),
                "S".to_string(),
                "A".to_string(),
                "D".to_string(),
                "X".to_string(),
                "Z".to_string(),
                "F".to_string(),
                "R".to_string(),
            ],
            chip8_keys: [
                "X".to_string(),
                "Num1".to_string(),
                "Num2".to_string(),
                "Num3".to_string(),
                "Q".to_string(),
                "W".to_string(),
                "E".to_string(),
                "A".to_string(),
                "S".to_string(),
                "D".to_string(),
                "Z".to_string(),
                "C".to_string(),
                "Num4".to_string(),
                "R".to_string(),
                "F".to_string(),
                "V".to_string(),
            ],
        }
    }
}

const GB_KEYS: [&str; 8] = ["up", "down", "left", "right", "a", "b", "select", "start"];
const CHIP8_KEYS: [&str; 16] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F",
];

pub fn settings_file_path() -> PathBuf {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            return dir.join(SETTINGS_FILE_NAME);
        }
    }
    PathBuf::from(SETTINGS_FILE_NAME)
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

impl StoredSettings {
    pub fn load() -> Self {
        let mut out = Self::default();
        let Ok(raw) = fs::read_to_string(settings_file_path()) else {
            return out;
        };

        if let Some(v) = extract_str(&raw, "graphics_api") {
            out.graphics_api = v;
        }
        if let Some(v) = extract_bool(&raw, "vsync") {
            out.vsync = v;
        }
        if let Some(v) = extract_bool(&raw, "delta_lock") {
            out.delta_lock = v;
        }
        if let Some(v) = extract_bool(&raw, "integer_scaling") {
            out.integer_scaling = v;
        }
        if let Some(v) = extract_str(&raw, "scale_factor") {
            out.scale_factor = v;
        }
        if let Some(v) = extract_str(&raw, "screen_filter") {
            out.screen_filter = v;
        }
        if let Some(v) = extract_bool(&raw, "show_fps") {
            out.show_fps = v;
        }
        if let Some(v) = extract_bool(&raw, "monitor_enabled") {
            out.monitor_enabled = v;
        }
        if let Some(v) = extract_str(&raw, "monitor_mode") {
            out.monitor_mode = v;
        }
        if let Some(v) = extract_bool(&raw, "audio_muted") {
            out.audio_muted = v;
        }
        if let Some(v) = extract_f32(&raw, "audio_volume") {
            out.audio_volume = v.clamp(0.0, 1.0);
        }
        if let Some(v) = extract_str(&raw, "fps_cap") {
            out.fps_cap = v;
        }
        if let Some(v) = extract_str(&raw, "chip8_palette") {
            out.chip8_palette = v;
        }
        if let Some(v) = extract_str(&raw, "gb_palette") {
            out.gb_palette = v;
        }

        if let Some(gb_obj) = extract_object(&raw, "gameboy") {
            for (i, field) in GB_KEYS.iter().enumerate() {
                if let Some(val) = extract_str(gb_obj, field) {
                    out.gb_keys[i] = val;
                }
            }
        }

        if let Some(c8_obj) = extract_object(&raw, "chip8") {
            for (i, field) in CHIP8_KEYS.iter().enumerate() {
                if let Some(val) = extract_str(c8_obj, field) {
                    out.chip8_keys[i] = val;
                }
            }
        }

        out
    }

    pub fn save(&self) {
        let mut json = String::new();
        json.push_str("{\n");
        json.push_str(&format!(
            "  \"graphics_api\": \"{}\",\n",
            escape_json(&self.graphics_api)
        ));
        json.push_str(&format!("  \"vsync\": {},\n", self.vsync));
        json.push_str(&format!("  \"delta_lock\": {},\n", self.delta_lock));
        json.push_str(&format!(
            "  \"integer_scaling\": {},\n",
            self.integer_scaling
        ));
        json.push_str(&format!(
            "  \"scale_factor\": \"{}\",\n",
            escape_json(&self.scale_factor)
        ));
        json.push_str(&format!(
            "  \"screen_filter\": \"{}\",\n",
            escape_json(&self.screen_filter)
        ));
        json.push_str(&format!("  \"show_fps\": {},\n", self.show_fps));
        json.push_str(&format!(
            "  \"monitor_enabled\": {},\n",
            self.monitor_enabled
        ));
        json.push_str(&format!(
            "  \"monitor_mode\": \"{}\",\n",
            escape_json(&self.monitor_mode)
        ));
        json.push_str(&format!("  \"audio_muted\": {},\n", self.audio_muted));
        json.push_str(&format!(
            "  \"audio_volume\": {:.2},\n",
            self.audio_volume.clamp(0.0, 1.0)
        ));
        json.push_str(&format!(
            "  \"fps_cap\": \"{}\",\n",
            escape_json(&self.fps_cap)
        ));
        json.push_str(&format!(
            "  \"chip8_palette\": \"{}\",\n",
            escape_json(&self.chip8_palette)
        ));
        json.push_str(&format!(
            "  \"gb_palette\": \"{}\",\n",
            escape_json(&self.gb_palette)
        ));

        json.push_str("  \"controls\": {\n");
        json.push_str("    \"gameboy\": {\n");
        for (i, field) in GB_KEYS.iter().enumerate() {
            let comma = if i + 1 < GB_KEYS.len() { "," } else { "" };
            json.push_str(&format!(
                "      \"{}\": \"{}\"{}\n",
                field,
                escape_json(&self.gb_keys[i]),
                comma
            ));
        }
        json.push_str("    },\n");
        json.push_str("    \"chip8\": {\n");
        for (i, field) in CHIP8_KEYS.iter().enumerate() {
            let comma = if i + 1 < CHIP8_KEYS.len() { "," } else { "" };
            json.push_str(&format!(
                "      \"{}\": \"{}\"{}\n",
                field,
                escape_json(&self.chip8_keys[i]),
                comma
            ));
        }
        json.push_str("    }\n");
        json.push_str("  }\n");
        json.push_str("}\n");

        let _ = fs::write(settings_file_path(), json);
    }
}

fn find_value_slice<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let pos = src.find(&needle)?;
    let rest = &src[pos + needle.len()..];
    let colon = rest.find(':')?;
    Some(rest[colon + 1..].trim_start())
}

fn extract_str(src: &str, key: &str) -> Option<String> {
    let after_colon = find_value_slice(src, key)?;
    let after_quote = after_colon.strip_prefix('"')?;
    let end_quote = after_quote.find('"')?;
    Some(after_quote[..end_quote].to_string())
}

fn extract_bool(src: &str, key: &str) -> Option<bool> {
    let after_colon = find_value_slice(src, key)?;
    if after_colon.starts_with("true") {
        Some(true)
    } else if after_colon.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn extract_f32(src: &str, key: &str) -> Option<f32> {
    let after_colon = find_value_slice(src, key)?;
    let end = after_colon
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(after_colon.len());
    after_colon[..end].parse::<f32>().ok()
}

fn extract_object<'a>(src: &'a str, section: &str) -> Option<&'a str> {
    let after_colon = find_value_slice(src, section)?;
    let body = after_colon.strip_prefix('{')?;
    let close = body.find('}')?;
    Some(&body[..close])
}
