use crate::consoles::atari2600::tia::palette::ntsc_color_to_rgb;
use crate::consoles::atari2600::tia::registers::TiaRegisters;

pub const SCREEN_W: usize = 160;

#[inline]
fn playfield_bit(regs: &TiaRegisters, x: usize) -> bool {
    let half_x = x / 4; // 0..=39 (20 bits per half-screen)
    let reflect = (regs.ctrlpf & 0x01) != 0;
    let pf_col = if half_x < 20 {
        half_x
    } else if reflect {
        39 - half_x
    } else {
        half_x - 20
    };

    if pf_col < 4 {
        // PF0 bits 4..=7 mapped left-to-right
        ((regs.pf0 >> (4 + pf_col)) & 0x01) != 0
    } else if pf_col < 12 {
        // PF1 bits 7..=0 mapped left-to-right
        let bit = 7 - (pf_col - 4);
        ((regs.pf1 >> bit) & 0x01) != 0
    } else {
        // PF2 bits 0..=7 mapped left-to-right
        let bit = pf_col - 12;
        ((regs.pf2 >> bit) & 0x01) != 0
    }
}

#[inline]
fn player_copy_offsets(nusiz: u8) -> (&'static [i32], i32) {
    match nusiz & 0x07 {
        0x00 => (&[0], 1),
        0x01 => (&[0, 16], 1),
        0x02 => (&[0, 32], 1),
        0x03 => (&[0, 16, 32], 1),
        0x04 => (&[0, 64], 1),
        0x05 => (&[0], 2),
        0x06 => (&[0, 32, 64], 1),
        _ => (&[0], 4),
    }
}

#[inline]
fn player_pixel(x: i32, pos: i32, grp: u8, nusiz: u8, reflect: bool) -> bool {
    if grp == 0 {
        return false;
    }
    let (offsets, scale) = player_copy_offsets(nusiz);
    let width = 8 * scale;
    for &off in offsets {
        let mut rel = x - (pos + off);
        if rel < 0 {
            rel += 160;
        }
        if (0..width).contains(&rel) {
            let bit_idx = (rel / scale) as u8;
            let shift = if reflect { bit_idx } else { 7 - bit_idx };
            if ((grp >> shift) & 0x01) != 0 {
                return true;
            }
        }
    }
    false
}

#[inline]
fn missile_pixel(x: i32, pos: i32, enabled: bool, nusiz: u8) -> bool {
    if !enabled {
        return false;
    }
    let width = 1i32 << ((nusiz >> 4) & 0x03);
    let (offsets, _) = player_copy_offsets(nusiz);
    for &off in offsets {
        let mut rel = x - (pos + off);
        if rel < 0 {
            rel += 160;
        }
        if (0..width).contains(&rel) {
            return true;
        }
    }
    false
}

#[inline]
fn ball_pixel(x: i32, pos: i32, enabled: bool, ctrlpf: u8) -> bool {
    if !enabled {
        return false;
    }
    let width = 1i32 << ((ctrlpf >> 4) & 0x03);
    let mut rel = x - pos;
    if rel < 0 {
        rel += 160;
    }
    (0..width).contains(&rel)
}

pub fn render_scanline(
    regs: &mut TiaRegisters,
    pos_p0: i32,
    pos_p1: i32,
    pos_m0: i32,
    pos_m1: i32,
    pos_bl: i32,
    out_line: &mut [u32],
) {
    if (regs.vblank & 0x02) != 0 {
        out_line.fill(0x000000);
        return;
    }

    let grp0 = if regs.vdelp0 { regs.grp0_old } else { regs.grp0 };
    let grp1 = if regs.vdelp1 { regs.grp1_old } else { regs.grp1 };
    let enabl = if regs.vdelbl { regs.enabl_old } else { regs.enabl };
    let enam0 = regs.enam0 && !regs.resmp0;
    let enam1 = regs.enam1 && !regs.resmp1;

    let bg_rgb = ntsc_color_to_rgb(regs.colubk);
    let p0_rgb = ntsc_color_to_rgb(regs.colup0);
    let p1_rgb = ntsc_color_to_rgb(regs.colup1);
    let pf_base_rgb = ntsc_color_to_rgb(regs.colupf);
    let score_mode = (regs.ctrlpf & 0x02) != 0;
    let pf_priority = (regs.ctrlpf & 0x04) != 0;

    for (x, pixel) in out_line.iter_mut().take(SCREEN_W).enumerate() {
        let xi = x as i32;
        let pf = playfield_bit(regs, x);
        let p0 = player_pixel(xi, pos_p0, grp0, regs.nusiz0, regs.refp0);
        let p1 = player_pixel(xi, pos_p1, grp1, regs.nusiz1, regs.refp1);
        let m0 = missile_pixel(xi, pos_m0, enam0, regs.nusiz0);
        let m1 = missile_pixel(xi, pos_m1, enam1, regs.nusiz1);
        let bl = ball_pixel(xi, pos_bl, enabl, regs.ctrlpf);

        // Update TIA hardware collision latches
        if m0 && p1 {
            regs.collisions[0] |= 0x80;
        }
        if m0 && p0 {
            regs.collisions[0] |= 0x40;
        }
        if m1 && p0 {
            regs.collisions[1] |= 0x80;
        }
        if m1 && p1 {
            regs.collisions[1] |= 0x40;
        }
        if p0 && pf {
            regs.collisions[2] |= 0x80;
        }
        if p0 && bl {
            regs.collisions[2] |= 0x40;
        }
        if p1 && pf {
            regs.collisions[3] |= 0x80;
        }
        if p1 && bl {
            regs.collisions[3] |= 0x40;
        }
        if m0 && pf {
            regs.collisions[4] |= 0x80;
        }
        if m0 && bl {
            regs.collisions[4] |= 0x40;
        }
        if m1 && pf {
            regs.collisions[5] |= 0x80;
        }
        if m1 && bl {
            regs.collisions[5] |= 0x40;
        }
        if bl && pf {
            regs.collisions[6] |= 0x80;
        }
        if p0 && p1 {
            regs.collisions[7] |= 0x80;
        }
        if m0 && m1 {
            regs.collisions[7] |= 0x40;
        }

        let pf_rgb = if score_mode {
            if x < 80 {
                p0_rgb
            } else {
                p1_rgb
            }
        } else {
            pf_base_rgb
        };

        let p0_group = p0 || m0;
        let p1_group = p1 || m1;
        let pf_group = pf || bl;

        *pixel = if pf_priority {
            if pf_group {
                pf_rgb
            } else if p0_group {
                p0_rgb
            } else if p1_group {
                p1_rgb
            } else {
                bg_rgb
            }
        } else if p0_group {
            p0_rgb
        } else if p1_group {
            p1_rgb
        } else if pf_group {
            pf_rgb
        } else {
            bg_rgb
        };
    }
}
