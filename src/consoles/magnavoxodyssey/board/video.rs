use crate::consoles::magnavoxodyssey::board::logic::DtlLogicState;
use crate::consoles::magnavoxodyssey::board::spots::{SCREEN_H, SCREEN_W};
use crate::consoles::magnavoxodyssey::cards::presets::{JumperCardConfig, OverlayTheme};

const DIGIT_BITMAPS: [[u8; 7]; 4] = [
    // 0
    [
        0b11111,
        0b10001,
        0b10001,
        0b10001,
        0b10001,
        0b10001,
        0b11111,
    ],
    // 1
    [
        0b00100,
        0b01100,
        0b00100,
        0b00100,
        0b00100,
        0b00100,
        0b01110,
    ],
    // 2
    [
        0b11111,
        0b00001,
        0b00001,
        0b11111,
        0b10000,
        0b10000,
        0b11111,
    ],
    // 3
    [
        0b11111,
        0b00001,
        0b00001,
        0b01111,
        0b00001,
        0b00001,
        0b11111,
    ],
];

#[inline]
fn blend_overlay(base: u32, tint: u32, alpha: u32) -> u32 {
    let inv = 255 - alpha;
    let br = (base >> 16) & 0xFF;
    let bg = (base >> 8) & 0xFF;
    let bb = base & 0xFF;

    let tr = (tint >> 16) & 0xFF;
    let tg = (tint >> 8) & 0xFF;
    let tb = tint & 0xFF;

    let r = (br * inv + tr * alpha) / 255;
    let g = (bg * inv + tg * alpha) / 255;
    let b = (bb * inv + tb * alpha) / 255;
    (r << 16) | (g << 8) | b
}

#[inline]
fn overlay_pixel(theme: OverlayTheme, x: usize, y: usize) -> (u32, u32) {
    match theme {
        OverlayTheme::None => (0x000000, 0),
        OverlayTheme::TableTennis => {
            if !(14..226).contains(&y) || !(16..304).contains(&x) {
                (0x164A8A, 150)
            } else {
                (0x1E6B38, 115)
            }
        }
        OverlayTheme::Ski => {
            let slope_center = 160 + (((y as i32) - 120) / 3);
            let dist = ((x as i32) - slope_center).abs();
            if dist < 24 {
                (0xDCEEFF, 130)
            } else if dist < 32 {
                (0xD62828, 165)
            } else {
                (0x2B7A4B, 145)
            }
        }
        OverlayTheme::Tennis => {
            if !(24..216).contains(&y) || !(24..296).contains(&x) {
                (0x8C3B2B, 155)
            } else if y == 44 || y == 196 || y == 120 {
                (0xF1FAEE, 140)
            } else {
                (0x2A7B46, 125)
            }
        }
        OverlayTheme::Hockey => {
            if !(20..220).contains(&y) || !(20..300).contains(&x) {
                (0x1D3557, 160)
            } else if x == 106 || x == 214 {
                (0x2563EB, 145)
            } else {
                (0xCBE7F5, 130)
            }
        }
        OverlayTheme::Football => {
            if x < 42 || x >= 278 {
                (0xB91C1C, 150)
            } else if x % 24 == 0 {
                (0xF8FAFC, 130)
            } else {
                (0x15803D, 130)
            }
        }
        OverlayTheme::HauntedHouse => {
            let checker = ((x / 32) + (y / 32)) % 2 == 0;
            if checker {
                (0x3B1D5E, 150)
            } else {
                (0x1E1B2E, 160)
            }
        }
        OverlayTheme::Submarine => {
            if y < 60 {
                (0x0284C7, 135)
            } else if y < 150 {
                (0x0369A1, 150)
            } else {
                (0x1E3A8A, 165)
            }
        }
        OverlayTheme::Roulette => {
            let dx = (x as i32) - 160;
            let dy = (y as i32) - 120;
            let r2 = dx * dx + dy * dy;
            if r2 < 80 * 80 {
                if ((x / 16) + (y / 16)) % 2 == 0 {
                    (0xB91C1C, 145)
                } else {
                    (0x15803D, 145)
                }
            } else {
                (0x78350F, 150)
            }
        }
        OverlayTheme::CatAndMouse => {
            let grid_line = (x % 40 == 0) || (y % 40 == 0);
            if grid_line {
                (0xF59E0B, 145)
            } else {
                (0x4C1D95, 130)
            }
        }
        OverlayTheme::Analogic => {
            let cell = ((x / 32) + (y / 24)) % 3;
            match cell {
                0 => (0x2563EB, 125),
                1 => (0xD97706, 125),
                _ => (0x059669, 125),
            }
        }
        OverlayTheme::States => {
            if x < 110 {
                (0xD97706, 130)
            } else if x < 210 {
                (0x16A34A, 130)
            } else {
                (0x2563EB, 130)
            }
        }
    }
}

fn draw_scaled_digit(
    frame_buffer: &mut [u32],
    digit: u8,
    left_x: usize,
    top_y: usize,
    scale: usize,
    color: u32,
) {
    let idx = (digit.min(3)) as usize;
    let glyph = DIGIT_BITMAPS[idx];
    for (gy, row_bits) in glyph.iter().enumerate() {
        for gx in 0..5usize {
            if ((row_bits >> (4 - gx)) & 1) != 0 {
                for sy in 0..scale {
                    let py = top_y + gy * scale + sy;
                    if py >= SCREEN_H {
                        continue;
                    }
                    for sx in 0..scale {
                        let px = left_x + gx * scale + sx;
                        if px < SCREEN_W {
                            frame_buffer[py * SCREEN_W + px] = color;
                        }
                    }
                }
            }
        }
    }
}

fn draw_scoreboard(logic: &DtlLogicState, frame_buffer: &mut [u32]) {
    let banner_active = logic.round_pause_frames > 0;
    let scale = if banner_active { 4 } else { 2 };
    let digit_w = 5 * scale;
    let digit_h = 7 * scale;
    let dash_w = 3 * scale;
    let gap = 2 * scale;

    let total_w = digit_w * 2 + dash_w + gap * 2;
    let start_x = (SCREEN_W - total_w) / 2;
    let top_y = if banner_active {
        (SCREEN_H - digit_h) / 2
    } else {
        8
    };

    if banner_active {
        let pad_x = 12usize;
        let pad_y = 8usize;
        let box_x0 = start_x.saturating_sub(pad_x);
        let box_x1 = (start_x + total_w + pad_x).min(SCREEN_W);
        let box_y0 = top_y.saturating_sub(pad_y);
        let box_y1 = (top_y + digit_h + pad_y).min(SCREEN_H);
        let border_col = if logic.match_over_reset {
            0xFACC15
        } else {
            0xE2E8F0
        };

        for py in box_y0..box_y1 {
            for px in box_x0..box_x1 {
                let is_border = px == box_x0
                    || px + 1 == box_x1
                    || py == box_y0
                    || py + 1 == box_y1;
                frame_buffer[py * SCREEN_W + px] = if is_border { border_col } else { 0x0B0E14 };
            }
        }
    }

    let text_col = if logic.match_over_reset && banner_active {
        0xFACC15
    } else {
        0xF8FAFC
    };

    // Left score (Player 1)
    draw_scaled_digit(frame_buffer, logic.score_p1, start_x, top_y, scale, text_col);

    // Center hyphen "-"
    let dash_x = start_x + digit_w + gap;
    let dash_y = top_y + (digit_h / 2) - (scale / 2);
    for sy in 0..scale {
        let py = dash_y + sy;
        if py < SCREEN_H {
            for sx in 0..dash_w {
                let px = dash_x + sx;
                if px < SCREEN_W {
                    frame_buffer[py * SCREEN_W + px] = text_col;
                }
            }
        }
    }

    // Right score (AI / Player 2)
    let right_x = dash_x + dash_w + gap;
    draw_scaled_digit(frame_buffer, logic.score_p2, right_x, top_y, scale, text_col);
}

pub fn render_composite_frame(
    logic: &DtlLogicState,
    card: &JumperCardConfig,
    overlay_enabled: bool,
    frame_buffer: &mut [u32],
) {
    let wall_xi = card.wall_x as i32;

    for y in 0..SCREEN_H {
        let yf = y as f32;
        let in_wall_gap = card.wall_gap_half_h > 0.0_f32
            && (yf - card.wall_gap_y).abs() <= card.wall_gap_half_h;
        let row_offset = y * SCREEN_W;

        for x in 0..SCREEN_W {
            let xf = x as f32;

            let wall_on = card.show_wall
                && !in_wall_gap
                && ((x as i32) - wall_xi).abs() <= 1;

            let spot_on = wall_on
                || logic.p1.contains(xf, yf)
                || logic.p2.contains(xf, yf)
                || logic.ball.contains(xf, yf);

            let mono = if spot_on { 0xF4F6F8 } else { 0x101216 };

            let final_pixel = if overlay_enabled && card.overlay != OverlayTheme::None {
                let (tint, alpha) = overlay_pixel(card.overlay, x, y);
                blend_overlay(mono, tint, alpha)
            } else {
                mono
            };

            frame_buffer[row_offset + x] = final_pixel;
        }
    }

    if card.show_ball && card.show_p2 {
        draw_scoreboard(logic, frame_buffer);
    }
}
