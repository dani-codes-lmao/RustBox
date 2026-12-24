use super::super::memory::MemoryBus;
use super::GB_WIDTH;

pub fn render_sprites(
    bus: &MemoryBus,
    scanline: u8,
    palette: &[u32; 4],
    fb_row: &mut [u32],
    bg_color_indices: &[u8; GB_WIDTH],
) {
    let lcdc = bus.read_byte(0xFF40);
    if (lcdc & 0x02) == 0 {
        return;
    }

    let sprite_height: i32 = if (lcdc & 0x04) != 0 { 16 } else { 8 };
    let obp0 = bus.read_byte(0xFF48);
    let obp1 = bus.read_byte(0xFF49);

    let mut line_sprites = Vec::with_capacity(10);
    for i in 0..40u16 {
        let base = 0xFE00 + i * 4;
        let y = bus.read_byte(base) as i32 - 16;
        let x = bus.read_byte(base + 1) as i32 - 8;
        let tile = bus.read_byte(base + 2);
        let attrs = bus.read_byte(base + 3);

        let ly = scanline as i32;
        if ly >= y && ly < y + sprite_height {
            line_sprites.push((x, y, tile, attrs));
            if line_sprites.len() == 10 {
                break;
            }
        }
    }

    for &(sx, sy, mut tile, attrs) in line_sprites.iter().rev() {
        let y_flip = (attrs & 0x40) != 0;
        let x_flip = (attrs & 0x20) != 0;
        let bg_priority = (attrs & 0x80) != 0;
        let pal_reg = if (attrs & 0x10) != 0 { obp1 } else { obp0 };

        let mut row = scanline as i32 - sy;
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
                continue;
            }

            let shade = ((pal_reg >> (color_num * 2)) & 0x03) as usize;
            fb_row[screen_x] = palette[shade];
        }
    }
}
