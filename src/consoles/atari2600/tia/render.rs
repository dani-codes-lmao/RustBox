use super::palette::ntsc_color_to_rgb;
use super::{Tia, ATARI_HEIGHT, ATARI_WIDTH};

fn player_pixel_on(x: usize, pos: u8, grp: u8, nusiz: u8, refp: bool) -> bool {
    if grp == 0 {
        return false;
    }
    let mode = nusiz & 0x07;
    let (scale, offsets): (usize, &[usize]) = match mode {
        0 => (1, &[0]),
        1 => (1, &[0, 16]),
        2 => (1, &[0, 32]),
        3 => (1, &[0, 16, 32]),
        4 => (1, &[0, 64]),
        5 => (2, &[0]),
        6 => (1, &[0, 32, 64]),
        _ => (4, &[0]),
    };

    let width = 8 * scale;
    let base = (pos as usize) % ATARI_WIDTH;

    for &off in offsets {
        let start = (base + off) % ATARI_WIDTH;
        let dx = if x >= start {
            x - start
        } else {
            x + ATARI_WIDTH - start
        };
        if dx < width {
            let bit_idx = dx / scale;
            let shift = if refp { bit_idx } else { 7 - bit_idx };
            if ((grp >> shift) & 1) != 0 {
                return true;
            }
        }
    }
    false
}

fn missile_or_ball_on(x: usize, pos: u8, enabled: bool, size_bits: u8) -> bool {
    if !enabled {
        return false;
    }
    let width = 1usize << (size_bits & 0x03);
    let start = (pos as usize) % ATARI_WIDTH;
    let dx = if x >= start {
        x - start
    } else {
        x + ATARI_WIDTH - start
    };
    dx < width
}

fn playfield_on(tia: &Tia, x: usize) -> bool {
    let pf_col = x / 4;
    let reflected = (tia.ctrlpf & 0x01) != 0;
    let idx = if pf_col < 20 {
        pf_col
    } else if reflected {
        39 - pf_col
    } else {
        pf_col - 20
    };

    if idx < 4 {
        ((tia.pf0 >> (4 + idx)) & 1) != 0
    } else if idx < 12 {
        ((tia.pf1 >> (11 - idx)) & 1) != 0
    } else {
        ((tia.pf2 >> (idx - 12)) & 1) != 0
    }
}

pub fn render_visible_pixel(tia: &mut Tia, visible_y: usize, x: usize) {
    if visible_y >= ATARI_HEIGHT || x >= ATARI_WIDTH {
        return;
    }

    if tia.vblank {
        tia.framebuffer[visible_y * ATARI_WIDTH + x] = 0x000000;
        return;
    }

    let p0 = player_pixel_on(x, tia.pos_p0, tia.grp0, tia.nusiz0, tia.refp0);
    let p1 = player_pixel_on(x, tia.pos_p1, tia.grp1, tia.nusiz1, tia.refp1);
    let m0 = missile_or_ball_on(
        x,
        tia.pos_m0,
        tia.enam0 && !tia.resmp0,
        (tia.nusiz0 >> 4) & 0x03,
    );
    let m1 = missile_or_ball_on(
        x,
        tia.pos_m1,
        tia.enam1 && !tia.resmp1,
        (tia.nusiz1 >> 4) & 0x03,
    );
    let bl = missile_or_ball_on(x, tia.pos_bl, tia.enabl, (tia.ctrlpf >> 4) & 0x03);
    let pf = playfield_on(tia, x);

    if m0 && p1 {
        tia.cxm0p |= 0x80;
    }
    if m0 && p0 {
        tia.cxm0p |= 0x40;
    }
    if m1 && p0 {
        tia.cxm1p |= 0x80;
    }
    if m1 && p1 {
        tia.cxm1p |= 0x40;
    }
    if p0 && pf {
        tia.cxp0fb |= 0x80;
    }
    if p0 && bl {
        tia.cxp0fb |= 0x40;
    }
    if p1 && pf {
        tia.cxp1fb |= 0x80;
    }
    if p1 && bl {
        tia.cxp1fb |= 0x40;
    }
    if m0 && pf {
        tia.cxm0fb |= 0x80;
    }
    if m0 && bl {
        tia.cxm0fb |= 0x40;
    }
    if m1 && pf {
        tia.cxm1fb |= 0x80;
    }
    if m1 && bl {
        tia.cxm1fb |= 0x40;
    }
    if bl && pf {
        tia.cxblpf |= 0x80;
    }
    if p0 && p1 {
        tia.cxppmm |= 0x80;
    }
    if m0 && m1 {
        tia.cxppmm |= 0x40;
    }

    let score_mode = (tia.ctrlpf & 0x02) != 0;
    let pf_priority = (tia.ctrlpf & 0x04) != 0;

    let pf_color = if score_mode {
        if x < ATARI_WIDTH / 2 {
            tia.colup0
        } else {
            tia.colup1
        }
    } else {
        tia.colupf
    };

    let color_reg = if pf_priority {
        if pf || bl {
            pf_color
        } else if p0 || m0 {
            tia.colup0
        } else if p1 || m1 {
            tia.colup1
        } else {
            tia.colubk
        }
    } else if p0 || m0 {
        tia.colup0
    } else if p1 || m1 {
        tia.colup1
    } else if pf || bl {
        pf_color
    } else {
        tia.colubk
    };

    tia.framebuffer[visible_y * ATARI_WIDTH + x] = ntsc_color_to_rgb(color_reg);
}
