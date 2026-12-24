pub const DEFAULT_PALETTE: [u32; 4] = [
    0x9BBC0F, // 0: Lightest green
    0x8BAC0F, // 1: Light green
    0x306230, // 2: Dark green
    0x0F380F, // 3: Darkest green
];

pub fn remap_framebuffer(fb: &mut [u32], old_pal: &[u32; 4], new_pal: &[u32; 4]) {
    for px in fb.iter_mut() {
        if let Some(idx) = old_pal.iter().position(|&c| c == *px) {
            *px = new_pal[idx];
        }
    }
}
