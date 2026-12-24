pub struct BuiltinRom {
    pub title: &'static str,
    pub data: &'static [u8],
}

include!(concat!(env!("OUT_DIR"), "/generated_roms.rs"));
