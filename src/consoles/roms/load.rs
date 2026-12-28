use super::BuiltinRom;
use rfd::FileDialog;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use xz2::read::XzDecoder;

pub struct LoadedRom {
    pub ext: String,
    pub display_name: String,
    pub data: Vec<u8>,
    pub source_path: Option<PathBuf>,
}

pub fn is_supported_extension(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "ch8" | "gb" | "gbc" | "nes" | "a26" | "bin" | "ody" | "odyssey"
    )
}

pub fn load_from_path(path: &Path) -> Option<LoadedRom> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if !is_supported_extension(&ext) {
        return None;
    }

    let data = fs::read(path).ok()?;
    let display_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    Some(LoadedRom {
        ext,
        display_name,
        data,
        source_path: Some(path.to_path_buf()),
    })
}

pub fn load_from_bytes(file_name: &str, data: Vec<u8>) -> Option<LoadedRom> {
    let path = Path::new(file_name);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if !is_supported_extension(&ext) {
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
        source_path: None,
    })
}

pub fn open_external_rom() -> Option<LoadedRom> {
    let path = FileDialog::new()
        .add_filter(
            "All Supported ROMs",
            &["ch8", "gb", "gbc", "nes", "a26", "bin", "ody", "odyssey"],
        )
        .add_filter("CHIP-8 ROMs", &["ch8"])
        .add_filter("Game Boy ROMs", &["gb"])
        .add_filter("Game Boy Color ROMs", &["gbc"])
        .add_filter("NES ROMs", &["nes"])
        .add_filter("Atari 2600 ROMs", &["a26", "bin"])
        .add_filter("Magnavox Odyssey Cards", &["ody", "odyssey"])
        .set_title("Load ROM into RustBox")
        .pick_file()?;

    load_from_path(&path)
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
        source_path: None,
    }
}
