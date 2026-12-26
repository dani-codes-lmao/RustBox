use super::BuiltinRom;
use rfd::FileDialog;
use std::fs;
use std::io::Read;
use xz2::read::XzDecoder;

pub struct LoadedRom {
    pub ext: String,
    pub display_name: String,
    pub data: Vec<u8>,
}

pub fn open_external_rom() -> Option<LoadedRom> {
    let path = FileDialog::new()
        .add_filter("All Supported ROMs", &["ch8", "gb", "gbc", "nes"])
        .add_filter("CHIP-8 ROMs", &["ch8"])
        .add_filter("Game Boy ROMs", &["gb"])
        .add_filter("Game Boy Color ROMs", &["gbc"])
        .add_filter("NES ROMs", &["nes"])
        .set_title("Load ROM into RustBox")
        .pick_file()?;

    let data = fs::read(&path).ok()?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    if ext != "ch8" && ext != "gb" && ext != "gbc" && ext != "nes" {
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

pub fn load_builtin(rom: &BuiltinRom) -> LoadedRom {
    let mut decoder = XzDecoder::new(rom.data);
    let mut decompressed = Vec::with_capacity(rom.raw_size);
    let data = if decoder.read_to_end(&mut decompressed).is_ok() {
        decompressed
    } else {
        rom.data.to_vec()
    };

    LoadedRom {
        ext: rom.ext.to_string(),
        display_name: format!("{} (Built-in)", rom.title),
        data,
    }
}
