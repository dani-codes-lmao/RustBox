use super::super::memory::MemoryBus;
use super::GB_WIDTH;

pub fn render_bg_and_window(
    bus: &MemoryBus,
    scanline: u8,
    window_line: &mut u8,
    palette: &[u32; 4],
    fb_row: &mut [u32],
    bg_color_indices: &mut [u8; GB_WIDTH],
) {
    let lcdc = bus.read_byte(0xFF40);
    if (lcdc & 0x01) == 0 {
        fb_row.fill(palette[0]);
        return;
    }

    let scy = bus.read_byte(0xFF42);
    let scx = bus.read_byte(0xFF43);
    let wy = bus.read_byte(0xFF4A);
    let wx = bus.read_byte(0xFF4B);
    let bgp = bus.read_byte(0xFF47);

    let bg_map_base: u16 = if (lcdc & 0x08) != 0 { 0x9C00 } else { 0x9800 };
    let win_map_base: u16 = if (lcdc & 0x40) != 0 { 0x9C00 } else { 0x9800 };
    let unsigned_tiles = (lcdc & 0x10) != 0;
    let win_enabled = (lcdc & 0x20) != 0 && scanline >= wy && wx <= 166;
    let win_x_start = wx.saturating_sub(7) as usize;
    let mut drew_window = false;

    for screen_x in 0..GB_WIDTH {
        let (map_base, x, y) = if win_enabled && screen_x >= win_x_start {
            drew_window = true;
            (
                win_map_base,
                (screen_x - win_x_start) as u8,
                *window_line,
            )
        } else {
            (
                bg_map_base,
                (screen_x as u8).wrapping_add(scx),
                scanline.wrapping_add(scy),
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
        fb_row[screen_x] = palette[shade];
    }

    if drew_window {
        *window_line = window_line.wrapping_add(1);
    }
}
