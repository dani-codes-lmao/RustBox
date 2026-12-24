use super::super::memory::CgbMemoryBus;
use super::palette::get_cgb_bg_color;
use super::GBC_WIDTH;

pub fn render_bg_and_window(
    bus: &CgbMemoryBus,
    scanline: u8,
    window_line: &mut u8,
    dmg_palette: &[u32; 4],
    fb_row: &mut [u32],
    bg_color_indices: &mut [u8; GBC_WIDTH],
    bg_priority_flags: &mut [bool; GBC_WIDTH],
) {
    let lcdc = bus.read_byte(0xFF40);
    let scy = bus.read_byte(0xFF42);
    let scx = bus.read_byte(0xFF43);
    let wy = bus.read_byte(0xFF4A);
    let wx = bus.read_byte(0xFF4B);
    let bgp = bus.read_byte(0xFF47);

    let bg_enabled = (lcdc & 0x01) != 0;
    let win_enabled = (lcdc & 0x20) != 0 && wy <= scanline && wx <= 166;
    let unsigned_tiles = (lcdc & 0x10) != 0;
    let bg_map_base: usize = if (lcdc & 0x08) != 0 { 0x1C00 } else { 0x1800 };
    let win_map_base: usize = if (lcdc & 0x40) != 0 { 0x1C00 } else { 0x1800 };

    let mut drew_window = false;

    for x in 0..GBC_WIDTH {
        // On DMG, LCDC bit 0 disables BG/Window; on CGB, bit 0 controls master BG priority instead
        if !bus.cgb_mode && !bg_enabled {
            fb_row[x] = dmg_palette[0];
            bg_color_indices[x] = 0;
            bg_priority_flags[x] = false;
            continue;
        }

        let in_window = win_enabled && (x + 7) >= (wx as usize);
        let (map_base, map_x, map_y) = if in_window {
            drew_window = true;
            (
                win_map_base,
                (x + 7) - (wx as usize),
                *window_line as usize,
            )
        } else {
            (
                bg_map_base,
                (x + scx as usize) & 0xFF,
                (scanline as usize + scy as usize) & 0xFF,
            )
        };

        let tile_col = (map_x >> 3) & 31;
        let tile_row = (map_y >> 3) & 31;
        let map_offset = map_base + tile_row * 32 + tile_col;

        let tile_id = bus.vram[0][map_offset];
        let attr = if bus.cgb_mode {
            bus.vram[1][map_offset]
        } else {
            0
        };

        let cgb_pal = (attr & 0x07) as usize;
        let tile_bank = if bus.cgb_mode {
            ((attr >> 3) & 0x01) as usize
        } else {
            0
        };
        let x_flip = (attr & 0x20) != 0;
        let y_flip = (attr & 0x40) != 0;
        let bg_prio = (attr & 0x80) != 0;

        let mut fine_x = map_x & 7;
        let mut fine_y = map_y & 7;
        if x_flip {
            fine_x = 7 - fine_x;
        }
        if y_flip {
            fine_y = 7 - fine_y;
        }

        let tile_addr = if unsigned_tiles {
            (tile_id as usize) * 16
        } else {
            (0x1000i32 + (tile_id as i8 as i32) * 16) as usize
        };

        let row_addr = tile_addr + fine_y * 2;
        let lo = bus.vram[tile_bank][row_addr & 0x1FFF];
        let hi = bus.vram[tile_bank][(row_addr + 1) & 0x1FFF];

        let bit = 7 - fine_x;
        let color_idx = (((hi >> bit) & 1) << 1) | ((lo >> bit) & 1);

        bg_color_indices[x] = color_idx;
        bg_priority_flags[x] = bg_prio;

        if bus.cgb_mode {
            fb_row[x] = get_cgb_bg_color(&bus.cgb.bg_palette_ram, cgb_pal, color_idx as usize);
        } else {
            let shade = ((bgp >> (color_idx * 2)) & 0x03) as usize;
            fb_row[x] = dmg_palette[shade];
        }
    }

    if drew_window {
        *window_line = window_line.wrapping_add(1);
    }
}
