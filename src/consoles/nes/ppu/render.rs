use super::registers::PpuState;
use crate::consoles::nes::cartridge::Cartridge;

pub const NES_WIDTH: usize = 256;
pub const NES_HEIGHT: usize = 240;

pub const NES_PALETTE: [u32; 64] = [
    0x666666, 0x002A88, 0x1412A7, 0x3B00A4, 0x5C007E, 0x6E0040, 0x6C0600, 0x561D00,
    0x333500, 0x0B4800, 0x005200, 0x004F08, 0x00404D, 0x000000, 0x000000, 0x000000,
    0xADADAD, 0x155FD9, 0x4240FF, 0x7527FE, 0xA01ACC, 0xB71E7B, 0xB53120, 0x994E00,
    0x6B6D00, 0x388700, 0x0C9300, 0x008F32, 0x007C8D, 0x000000, 0x000000, 0x000000,
    0xFFFEFF, 0x64B0FF, 0x9290FF, 0xC676FF, 0xF36AFF, 0xFE6ECC, 0xFE8170, 0xEA9E22,
    0xBCBE00, 0x88D800, 0x5CE430, 0x45E082, 0x48CDDE, 0x4F4F4F, 0x000000, 0x000000,
    0xFFFEFF, 0xC0DFFF, 0xD3D2FF, 0xE8C8FF, 0xFBC2FF, 0xFEC4EA, 0xFECCC5, 0xF7D8A5,
    0xE4E594, 0xCFEF96, 0xBDF4AB, 0xB3F3CC, 0xB5EBF2, 0xB8B8B8, 0x000000, 0x000000,
];

pub fn render_scanline(
    state: &mut PpuState,
    cart: &Cartridge,
    scanline: usize,
    framebuffer: &mut [u32; NES_WIDTH * NES_HEIGHT],
) {
    let row_start = scanline * NES_WIDTH;
    let universal_bg = NES_PALETTE[(state.palette_ram[0] & 0x3F) as usize];
    for x in 0..NES_WIDTH {
        framebuffer[row_start + x] = universal_bg;
    }

    let mut bg_pixel_ids = [0u8; NES_WIDTH];
    let show_bg = (state.mask & 0x08) != 0;
    let show_sprites = (state.mask & 0x10) != 0;
    let show_bg_left8 = (state.mask & 0x02) != 0;
    let show_sp_left8 = (state.mask & 0x04) != 0;

    if show_bg {
        let bg_pattern_base: u16 = if (state.ctrl & 0x10) != 0 { 0x1000 } else { 0x0000 };
        let mut v_cursor = state.v;
        let fine_x = state.fine_x as usize;

        let mut tile_x = 0usize;
        while tile_x < 33 {
            let nt_addr = 0x2000 | (v_cursor & 0x0FFF);
            let tile_id = state.ppu_read(nt_addr, cart) as u16;

            let coarse_x = (v_cursor & 0x001F) as u16;
            let coarse_y = ((v_cursor >> 5) & 0x001F) as u16;
            let nt_select = v_cursor & 0x0C00;
            let attr_addr = 0x23C0 | nt_select | ((coarse_y >> 2) << 3) | (coarse_x >> 2);
            let attr_byte = state.ppu_read(attr_addr, cart);
            let shift = ((coarse_y & 2) << 1) | (coarse_x & 2);
            let palette_idx = (attr_byte >> shift) & 0x03;

            let fine_y = (v_cursor >> 12) & 0x07;
            let pattern_addr = bg_pattern_base + tile_id * 16 + fine_y;
            let lo_plane = state.ppu_read(pattern_addr, cart);
            let hi_plane = state.ppu_read(pattern_addr + 8, cart);

            for bit in 0..8usize {
                let screen_x_signed = (tile_x * 8 + bit) as isize - (fine_x as isize);
                if screen_x_signed < 0 || screen_x_signed >= NES_WIDTH as isize {
                    continue;
                }
                let sx = screen_x_signed as usize;
                if sx < 8 && !show_bg_left8 {
                    continue;
                }
                let mask_bit = 7 - bit;
                let color_id = (((hi_plane >> mask_bit) & 1) << 1) | ((lo_plane >> mask_bit) & 1);
                bg_pixel_ids[sx] = color_id;
                if color_id != 0 {
                    let pal_addr = 0x3F00 + ((palette_idx as u16) << 2) + (color_id as u16);
                    let nes_color = state.ppu_read(pal_addr, cart) & 0x3F;
                    framebuffer[row_start + sx] = NES_PALETTE[nes_color as usize];
                }
            }

            if (v_cursor & 0x001F) == 31 {
                v_cursor &= !0x001F;
                v_cursor ^= 0x0400;
            } else {
                v_cursor += 1;
            }
            tile_x += 1;
        }
    }

    if show_sprites {
        let tall_sprites = (state.ctrl & 0x20) != 0;
        let sprite_height = if tall_sprites { 16isize } else { 8isize };
        let sprite_pattern_base: u16 = if (state.ctrl & 0x08) != 0 { 0x1000 } else { 0x0000 };

        let mut line_sprites: Vec<(usize, u8, u8, u8, u8)> = Vec::with_capacity(8);
        for idx in 0..64usize {
            let base = idx * 4;
            let y_top = state.oam[base] as isize + 1;
            let tile = state.oam[base + 1];
            let attr = state.oam[base + 2];
            let x_left = state.oam[base + 3];
            let sl = scanline as isize;
            if sl >= y_top && sl < y_top + sprite_height {
                if line_sprites.len() < 8 {
                    line_sprites.push((idx, y_top as u8, tile, attr, x_left));
                } else {
                    state.status |= 0x20;
                    break;
                }
            }
        }

        for &(oam_idx, y_top, tile, attr, x_left) in line_sprites.iter().rev() {
            let flip_h = (attr & 0x40) != 0;
            let flip_v = (attr & 0x80) != 0;
            let behind_bg = (attr & 0x20) != 0;
            let palette_idx = attr & 0x03;

            let mut row_in_sprite = (scanline as isize - y_top as isize) as u16;
            if flip_v {
                row_in_sprite = (sprite_height as u16 - 1) - row_in_sprite;
            }

            let pattern_addr = if tall_sprites {
                let bank: u16 = if (tile & 1) != 0 { 0x1000 } else { 0x0000 };
                let base_tile = (tile & 0xFE) as u16;
                let tile_offset = if row_in_sprite >= 8 {
                    (base_tile + 1) * 16 + (row_in_sprite - 8)
                } else {
                    base_tile * 16 + row_in_sprite
                };
                bank + tile_offset
            } else {
                sprite_pattern_base + (tile as u16) * 16 + row_in_sprite
            };

            let lo_plane = state.ppu_read(pattern_addr, cart);
            let hi_plane = state.ppu_read(pattern_addr + 8, cart);

            for bit in 0..8usize {
                let sx = (x_left as usize) + bit;
                if sx >= NES_WIDTH {
                    continue;
                }
                if sx < 8 && !show_sp_left8 {
                    continue;
                }
                let src_bit = if flip_h { bit } else { 7 - bit };
                let color_id = (((hi_plane >> src_bit) & 1) << 1) | ((lo_plane >> src_bit) & 1);
                if color_id == 0 {
                    continue;
                }

                if oam_idx == 0 && show_bg && bg_pixel_ids[sx] != 0 && sx < 255 {
                    state.status |= 0x40;
                }

                if !behind_bg || bg_pixel_ids[sx] == 0 {
                    let pal_addr = 0x3F10 + ((palette_idx as u16) << 2) + (color_id as u16);
                    let nes_color = state.ppu_read(pal_addr, cart) & 0x3F;
                    framebuffer[row_start + sx] = NES_PALETTE[nes_color as usize];
                }
            }
        }
    }
}
