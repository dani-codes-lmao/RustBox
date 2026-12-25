pub mod load;

pub struct BuiltinRom {
    pub ext: &'static str,
    pub folder: &'static str,
    pub title: &'static str,
    pub raw_size: usize,
    pub data: &'static [u8],
}

impl BuiltinRom {
    pub fn formatted_size(&self) -> String {
        let bytes = self.raw_size as f64;
        if self.raw_size < 1024 {
            format!("{} B", self.raw_size)
        } else if self.raw_size < 1024 * 1024 {
            let kb = bytes / 1024.0;
            if kb >= 100.0 {
                format!("{:.0} KB", kb)
            } else {
                format!("{:.1} KB", kb)
            }
        } else {
            format!("{:.1} MB", bytes / (1024.0 * 1024.0))
        }
    }
}

include!(concat!(env!("OUT_DIR"), "/generated_roms.rs"));
