use super::memory::MemoryBus;

pub const GB_WIDTH: usize = 160;
pub const GB_HEIGHT: usize = 144;

pub const DMG_PALETTE: [u32; 4] = [
    0x9BBC0F, // Lightest green
    0x8BAC0F, // Light green
    0x306230, // Dark green
    0x0F380F, // Darkest green
];

pub struct Ppu {
    pub framebuffer: [u32; GB_WIDTH * GB_HEIGHT],
    dot_clock: u32,
    scanline: u8,
}

impl Ppu {
    pub fn new() -> Self {
        Self {
            framebuffer: [DMG_PALETTE[0]; GB_WIDTH * GB_HEIGHT],
            dot_clock: 0,
            scanline: 0,
        }
    }

    pub fn step(&mut self, cycles: u32, bus: &mut MemoryBus) {
        self.dot_clock += cycles;

        // 456 dots per scanline
        if self.dot_clock >= 456 {
            self.dot_clock -= 456;
            self.scanline = (self.scanline + 1) % 154;
            bus.write_byte(0xFF44, self.scanline); // Update LY register
        }
    }
}
