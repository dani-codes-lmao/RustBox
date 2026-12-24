pub const DEFAULT_DMG_PALETTE: [u32; 4] = [0x9BBC0F, 0x8BAC0F, 0x306230, 0x0F380F];

/// Converts a 15-bit GBC RGB555 color (`0bbbbbgggggrrrrr`) to `0x00RRGGBB`.
#[inline]
pub fn rgb555_to_rgb888(lo: u8, hi: u8) -> u32 {
    let raw = ((hi as u16) << 8) | (lo as u16);
    let r5 = (raw & 0x1F) as u32;
    let g5 = ((raw >> 5) & 0x1F) as u32;
    let b5 = ((raw >> 10) & 0x1F) as u32;

    let r8 = (r5 << 3) | (r5 >> 2);
    let g8 = (g5 << 3) | (g5 >> 2);
    let b8 = (b5 << 3) | (b5 >> 2);

    (r8 << 16) | (g8 << 8) | b8
}

#[inline]
pub fn get_cgb_bg_color(bg_palette_ram: &[u8; 64], pal_idx: usize, color_idx: usize) -> u32 {
    let offset = (pal_idx & 7) * 8 + (color_idx & 3) * 2;
    rgb555_to_rgb888(bg_palette_ram[offset], bg_palette_ram[offset + 1])
}

#[inline]
pub fn get_cgb_obj_color(obj_palette_ram: &[u8; 64], pal_idx: usize, color_idx: usize) -> u32 {
    let offset = (pal_idx & 7) * 8 + (color_idx & 3) * 2;
    rgb555_to_rgb888(obj_palette_ram[offset], obj_palette_ram[offset + 1])
}

pub fn remap_framebuffer(fb: &mut [u32], old_pal: &[u32; 4], new_pal: &[u32; 4]) {
    if old_pal == new_pal {
        return;
    }
    for px in fb.iter_mut() {
        for i in 0..4 {
            if *px == old_pal[i] {
                *px = new_pal[i];
                break;
            }
        }
    }
}
