use super::memory::MemoryBus;

pub const GB_WIDTH: usize = 160;
pub const GB_HEIGHT: usize = 144;

pub const DEFAULT_PALETTE: [u32; 4] = [
    0x9BBC0F, // 0: Lightest green
    0x8BAC0F, // 1: Light green
    0x306230, // 2: Dark green
    0x0F380F, // 3: Darkest green
];

pub struct Gpu {
    pub framebuffer: [u32; GB_WIDTH * GB_HEIGHT],
    pub palette: [u32; 4],
    dot_clock: u32,
    scanline: u8,
}

impl Gpu {
    pub fn new() -> Self {
        Self {
            framebuffer: [DEFAULT_PALETTE[0]; GB_WIDTH * GB_HEIGHT],
            palette: DEFAULT_PALETTE,
            dot_clock: 0,
            scanline: 0,
        }
    }

    pub fn set_palette(&mut self, new_palette: [u32; 4]) {
        // Remap existing pixels on screen immediately so theme changes feel instant
        for px in self.framebuffer.iter_mut() {
            if let Some(idx) = self.palette.iter().position(|&c| c == *px) {
                *px = new_palette[idx];
            }
        }
        self.palette = new_palette;
    }

    pub fn step(&mut self, cycles: u32, bus: &mut MemoryBus) {
        let lcdc = bus.read_byte(0xFF40);
        if (lcdc & 0x80) == 0 {
            self.dot_clock = 0;
            self.scanline = 0;
            bus.write_byte(0xFF44, 0);
            return;
        }

        self.dot_clock += cycles;

        if self.dot_clock >= 456 {
            self.dot_clock -= 456;

            if self.scanline < 144 {
                self.render_scanline(bus);
            }

            self.scanline = (self.scanline + 1) % 154;
            bus.write_byte(0xFF44, self.scanline);

            if self.scanline == 144 {
                let if_reg = bus.read_byte(0xFF0F);
                bus.write_byte(0xFF0F, if_reg | 0x01);
            }
        }
    }

    fn render_scanline(&mut self, bus: &MemoryBus) {
        let lcdc = bus.read_byte(0xFF40);
        let scy = bus.read_byte(0xFF42);
        let scx = bus.read_byte(0xFF43);
        let bgp = bus.read_byte(0xFF47);

        if (lcdc & 0x01) == 0 {
            let row_start = self.scanline as usize * GB_WIDTH;
            self.framebuffer[row_start..row_start + GB_WIDTH].fill(self.palette[0]);
            return;
        }

        let tile_map_base: u16 = if (lcdc & 0x08) != 0 { 0x9C00 } else { 0x9800 };
        let unsigned_tiles = (lcdc & 0x10) != 0;

        let y = self.scanline.wrapping_add(scy);
        let tile_row = (y as u16 / 8) * 32;
        let line_in_tile = (y % 8) as u16 * 2;

        for screen_x in 0..GB_WIDTH {
            let x = (screen_x as u8).wrapping_add(scx);
            let tile_col = (x as u16) / 8;
            let tile_idx_addr = tile_map_base + tile_row + tile_col;
            let tile_id = bus.read_byte(tile_idx_addr);

            let tile_data_addr: u16 = if unsigned_tiles {
                0x8000 + (tile_id as u16) * 16
            } else {
                (0x9000i32 + ((tile_id as i8 as i32) * 16)) as u16
            };

            let byte1 = bus.read_byte(tile_data_addr + line_in_tile);
            let byte2 = bus.read_byte(tile_data_addr + line_in_tile + 1);

            let bit = 7 - (x % 8);
            let lo = (byte1 >> bit) & 1;
            let hi = (byte2 >> bit) & 1;
            let color_num = (hi << 1) | lo;

            let shade = ((bgp >> (color_num * 2)) & 0x03) as usize;
            self.framebuffer[self.scanline as usize * GB_WIDTH + screen_x] = self.palette[shade];
        }
    }
}
