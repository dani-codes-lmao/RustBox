pub mod load;

pub struct BuiltinRom {
    pub ext: &'static str,
    pub folder: &'static str,
    pub title: &'static str,
    pub data: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/generated_roms.rs"));
