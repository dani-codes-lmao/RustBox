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
    window_line: u8,
}

impl Gpu {
    pub fn new() -> Self {
        Self {
            framebuffer: [DEFAULT_PALETTE[0]; GB_WIDTH * GB_HEIGHT],
            palette: DEFAULT_PALETTE,
            dot_clock: 0,
            scanline: 0,
            window_line: 0,
        }
    }

    pub fn set_palette(&mut self, new_palette: [u32; 4]) {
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
            self.window_line = 0;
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

            // Check LYC == LY coincidence for STAT interrupt
            let lyc = bus.read_byte(0xFF45);
            let mut stat = bus.read_byte(0xFF41) & 0xF8;
            if self.scanline == lyc {
                stat |= 0x04;
                if (stat & 0x40) != 0 {
                    let if_reg = bus.read_byte(0xFF0F);
                    bus.write_byte(0xFF0F, if_reg | 0x02);
                }
            }
            if self.scanline >= 144 {
                stat |= 0x01; // Mode 1: VBlank
            }
            bus.write_byte(0xFF41, stat);

            if self.scanline == 144 {
                self.window_line = 0;
                let if_reg = bus.read_byte(0xFF0F);
                bus.write_byte(0xFF0F, if_reg | 0x01);
            }
        }
    }

    fn render_scanline(&mut self, bus: &MemoryBus) {
        let lcdc = bus.read_byte(0xFF40);
        let scy = bus.read_byte(0xFF42);
        let scx = bus.read_byte(0xFF43);
        let wy = bus.read_byte(0xFF4A);
        let wx = bus.read_byte(0xFF4B);
        let bgp = bus.read_byte(0xFF47);

        let row_offset = self.scanline as usize * GB_WIDTH;
        let mut bg_color_indices = [0u8; GB_WIDTH];

        // 1. Background & Window Layer
        if (lcdc & 0x01) != 0 {
            let bg_map_base: u16 = if (lcdc & 0x08) != 0 { 0x9C00 } else { 0x9800 };
            let win_map_base: u16 = if (lcdc & 0x40) != 0 { 0x9C00 } else { 0x9800 };
            let unsigned_tiles = (lcdc & 0x10) != 0;
            let win_enabled = (lcdc & 0x20) != 0 && self.scanline >= wy && wx <= 166;
            let win_x_start = wx.saturating_sub(7) as usize;
            let mut drew_window = false;

            for screen_x in 0..GB_WIDTH {
                let (map_base, x, y) = if win_enabled && screen_x >= win_x_start {
                    drew_window = true;
                    (
                        win_map_base,
                        (screen_x - win_x_start) as u8,
                        self.window_line,
                    )
                } else {
                    (
                        bg_map_base,
                        (screen_x as u8).wrapping_add(scx),
                        self.scanline.wrapping_add(scy),
                    )
                };

                let tile_row = (y as u16 / 8) * 32;
                let tile_col = (x as u16) / 8;
                let tile_id = bus.read_byte(map_base + tile_row + tile_col);

                let tile_data_addr: u16 = if unsigned_tiles {
                    0x8000 + (tile_id as u16) * 16
                } else {
                    (0x9000i32 + ((tile_id as i8 as i32) * 16)) as u16
                };

                let line_in_tile = (y % 8) as u16 * 2;
                let byte1 = bus.read_byte(tile_data_addr + line_in_tile);
                let byte2 = bus.read_byte(tile_data_addr + line_in_tile + 1);

                let bit = 7 - (x % 8);
                let color_num = (((byte2 >> bit) & 1) << 1) | ((byte1 >> bit) & 1);
                bg_color_indices[screen_x] = color_num;

                let shade = ((bgp >> (color_num * 2)) & 0x03) as usize;
                self.framebuffer[row_offset + screen_x] = self.palette[shade];
            }

            if drew_window {
                self.window_line = self.window_line.wrapping_add(1);
            }
        } else {
            self.framebuffer[row_offset..row_offset + GB_WIDTH].fill(self.palette[0]);
        }

        // 2. Sprite (OAM) Layer
        if (lcdc & 0x02) != 0 {
            let sprite_height: i32 = if (lcdc & 0x04) != 0 { 16 } else { 8 };
            let obp0 = bus.read_byte(0xFF48);
            let obp1 = bus.read_byte(0xFF49);

            // Collect up to 10 sprites on this scanline (OAM order = priority)
            let mut line_sprites = Vec::with_capacity(10);
            for i in 0..40u16 {
                let base = 0xFE00 + i * 4;
                let y = bus.read_byte(base) as i32 - 16;
                let x = bus.read_byte(base + 1) as i32 - 8;
                let tile = bus.read_byte(base + 2);
                let attrs = bus.read_byte(base + 3);

                let ly = self.scanline as i32;
                if ly >= y && ly < y + sprite_height {
                    line_sprites.push((x, y, tile, attrs));
                    if line_sprites.len() == 10 {
                        break;
                    }
                }
            }

            // Draw in reverse order so lower OAM indices (and smaller X) win priority
            for &(sx, sy, mut tile, attrs) in line_sprites.iter().rev() {
                let y_flip = (attrs & 0x40) != 0;
                let x_flip = (attrs & 0x20) != 0;
                let bg_priority = (attrs & 0x80) != 0;
                let pal_reg = if (attrs & 0x10) != 0 { obp1 } else { obp0 };

                let mut row = self.scanline as i32 - sy;
                if y_flip {
                    row = sprite_height - 1 - row;
                }
                if sprite_height == 16 {
                    tile &= 0xFE;
                }

                let tile_addr = 0x8000 + (tile as u16) * 16 + (row as u16) * 2;
                let byte1 = bus.read_byte(tile_addr);
                let byte2 = bus.read_byte(tile_addr + 1);

                for col in 0..8 {
                    let px = sx + col;
                    if px < 0 || px >= GB_WIDTH as i32 {
                        continue;
                    }
                    let screen_x = px as usize;

                    if bg_priority && bg_color_indices[screen_x] != 0 {
                        continue;
                    }

                    let bit = if x_flip { col } else { 7 - col };
                    let color_num = (((byte2 >> bit) & 1) << 1) | ((byte1 >> bit) & 1);
                    if color_num == 0 {
                        continue; // Color 0 is transparent for sprites
                    }

                    let shade = ((pal_reg >> (color_num * 2)) & 0x03) as usize;
                    self.framebuffer[row_offset + screen_x] = self.palette[shade];
                }
            }
        }
    }
}
