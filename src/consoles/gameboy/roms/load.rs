use super::BuiltinRom;
use rfd::FileDialog;
use std::fs;

pub struct LoadedRom {
    pub ext: String,
    pub display_name: String,
    pub data: Vec<u8>,
}

/// Opens the native OS file picker and reads the selected ROM bytes
pub fn open_external_rom() -> Option<LoadedRom> {
    let path = FileDialog::new()
        .add_filter("All Supported ROMs", &["ch8", "gb"])
        .add_filter("CHIP-8 ROMs", &["ch8"])
        .add_filter("Game Boy ROMs", &["gb"])
        .set_title("Load ROM into RustBox")
        .pick_file()?;

    let data = fs::read(&path).ok()?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext != "ch8" && ext != "gb" {
        return None;
    }

    let display_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    Some(LoadedRom {
        ext,
        display_name,
        data,
    })
}

/// Wraps a compiled-in ROM into a LoadedRom
pub fn load_builtin(rom: &BuiltinRom) -> LoadedRom {
    LoadedRom {
        ext: rom.ext.to_string(),
        display_name: format!("{} (Built-in)", rom.title),
        data: rom.data.to_vec(),
    }
}
