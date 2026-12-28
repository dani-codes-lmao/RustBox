use crate::consoles::magnavoxodyssey::board::logic::DtlLogicState;
use crate::consoles::magnavoxodyssey::board::spots::{SCREEN_H, SCREEN_W};
use crate::consoles::magnavoxodyssey::cards::presets::{JumperCardConfig, OverlayTheme};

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
}
