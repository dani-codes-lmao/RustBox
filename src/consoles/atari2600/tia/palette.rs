const LUMA_BASE: [u8; 8] = [0x00, 0x24, 0x48, 0x6C, 0x90, 0xB4, 0xD8, 0xFC];

const HUE_CHROMA: [(i16, i16); 16] = [
    (0, 0),
    (42, -26),
    (52, -16),
    (56, -4),
    (50, 12),
    (36, 28),
    (16, 40),
    (-8, 44),
    (-32, 40),
    (-48, 28),
    (-54, 12),
    (-50, -8),
    (-36, -24),
    (-14, -34),
    (12, -36),
    (32, -32),
];

pub fn ntsc_color_to_rgb(color_reg: u8) -> u32 {
    let hue = ((color_reg >> 4) & 0x0F) as usize;
    let lum = ((color_reg >> 1) & 0x07) as usize;
    let y = LUMA_BASE[lum] as i16;
    let (cr, cb) = HUE_CHROMA[hue];

    let r = (y + cr).clamp(0, 255) as u32;
    let g = (y - ((cr + cb) / 3)).clamp(0, 255) as u32;
    let b = (y + cb).clamp(0, 255) as u32;

    (r << 16) | (g << 8) | b
}
