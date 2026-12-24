use super::super::memory::CgbMemoryBus;
use super::palette::get_cgb_obj_color;
use super::GBC_WIDTH;

#[derive(Clone, Copy)]
struct Sprite {
    oam_idx: usize,
    y: i32,
    x: i32,
    tile: u8,
    attr: u8,
}

pub fn render_sprites(
    bus: &CgbMemoryBus,
    scanline: u8,
    dmg_palette: &[u32; 4],
    fb_row: &mut [u32],
    bg_color_indices: &[u8; GBC_WIDTH],
    bg_priority_flags: &[bool; GBC_WIDTH],
) {
    let lcdc = bus.read_byte(0xFF40);
    if (lcdc & 0x02) == 0 {
        return;
    }

    let sprite_height: i32 = if (lcdc & 0x04) != 0 { 16 } else { 8 };
    let master_bg_priority = (lcdc & 0x01) != 0;
    let line = scanline as i32;

    let mut visible = [Sprite {
        oam_idx: 0,
        y: 0,
        x: 0,
        tile: 0,
        attr: 0,
    }; 10];
    let mut count = 0usize;

    for i in 0..40usize {
        let base = i * 4;
        let y = (bus.read_oam(base) as i32) - 16;
        let x = (bus.read_oam(base + 1) as i32) - 8;
        let tile = bus.read_oam(base + 2);
        let attr = bus.read_oam(base + 3);

        if line >= y && line < y + sprite_height {
            visible[count] = Sprite {
                oam_idx: i,
                y,
                x,
                tile,
                attr,
            };
            count += 1;
            if count == 10 {
                break;
            }
        }
    }

    if count == 0 {
        return;
    }

    // On DMG, smaller X wins priority; on CGB, lower OAM index always wins priority.
    let sprites = &mut visible[..count];
    if !bus.cgb_mode {
        sprites.sort_by(|a, b| a.x.cmp(&b.x).then_with(|| a.oam_idx.cmp(&b.oam_idx)));
    }

    // Draw back-to-front so highest-priority sprite ends up on top
    for sp in sprites.iter().rev() {
        let y_flip = (sp.attr & 0x40) != 0;
        let x_flip = (sp.attr & 0x20) != 0;
        let obj_behind_bg = (sp.attr & 0x80) != 0;

        let mut row = line - sp.y;
        if y_flip {
            row = sprite_height - 1 - row;
        }

        let tile_num = if sprite_height == 16 {
            (sp.tile & 0xFE) + ((row >> 3) as u8)
        } else {
            sp.tile
        };
        let fine_y = (row & 7) as usize;

        let tile_bank = if bus.cgb_mode {
            ((sp.attr >> 3) & 0x01) as usize
        } else {
            0
        };
        let tile_addr = (tile_num as usize) * 16 + fine_y * 2;
        let lo = bus.vram[tile_bank][tile_addr & 0x1FFF];
        let hi = bus.vram[tile_bank][(tile_addr + 1) & 0x1FFF];

        let cgb_pal = (sp.attr & 0x07) as usize;
        let dmg_obp = if (sp.attr & 0x10) != 0 {
            bus.read_byte(0xFF49)
        } else {
            bus.read_byte(0xFF48)
        };

        for col in 0..8i32 {
            let px = sp.x + col;
            if px < 0 || px >= GBC_WIDTH as i32 {
                continue;
            }
            let ux = px as usize;

            let bit = if x_flip { col } else { 7 - col };
            let color_idx = (((hi >> bit) & 1) << 1) | ((lo >> bit) & 1);
            if color_idx == 0 {
                continue; // Color 0 is transparent for sprites
            }

            let bg_non_zero = bg_color_indices[ux] != 0;
            let hidden_by_bg = if bus.cgb_mode {
                master_bg_priority && bg_non_zero && (obj_behind_bg || bg_priority_flags[ux])
            } else {
                obj_behind_bg && bg_non_zero
            };

            if hidden_by_bg {
                continue;
            }

            if bus.cgb_mode {
                fb_row[ux] =
                    get_cgb_obj_color(&bus.cgb.obj_palette_ram, cgb_pal, color_idx as usize);
            } else {
                let shade = ((dmg_obp >> (color_idx * 2)) & 0x03) as usize;
                fb_row[ux] = dmg_palette[shade];
            }
        }
    }
}
