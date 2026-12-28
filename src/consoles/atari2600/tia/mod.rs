mod audio;
mod io;
mod palette;
mod registers;
mod render;

use crate::consoles::atari2600::tia::audio::TiaAudio;
use crate::consoles::atari2600::tia::registers::TiaRegisters;
use crate::consoles::atari2600::tia::render::{render_pixel, SCREEN_W};
use crate::state_codec::{StateReader, StateWriter};

pub const VISIBLE_HEIGHT: usize = 192;
pub const FRAME_PIXELS: usize = SCREEN_W * VISIBLE_HEIGHT;
const COLOR_CLOCKS_PER_LINE: u32 = 228;
const HBLANK_CLOCKS: u32 = 68;
const SAFETY_MAX_LINES: u32 = 330;

pub struct Tia {
    pub regs: TiaRegisters,
    pub audio: TiaAudio,
    pub frame_buffer: Vec<u32>,
    pub wsync_halt: bool,
    pub frame_complete: bool,
    pub(super) is_pal: bool,
    pub(super) scanline: u32,
    pub(super) color_clock: u32,
    pub(super) pos_p0: i32,
    pub(super) pos_p1: i32,
    pub(super) pos_m0: i32,
    pub(super) pos_m1: i32,
    pub(super) pos_bl: i32,
    pub(super) fire_p0: bool,
    pub(super) paddle_threshold: u32,
    pub(super) paddle_charge: u32,
}

impl Default for Tia {
    fn default() -> Self {
        Self::new()
    }
}

impl Tia {
    pub fn new() -> Self {
        Self {
            regs: TiaRegisters::new(),
            audio: TiaAudio::new(),
            frame_buffer: vec![0x000000; FRAME_PIXELS],
            wsync_halt: false,
            frame_complete: false,
            is_pal: false,
            scanline: 0,
            color_clock: 0,
            pos_p0: 0,
            pos_p1: 0,
            pos_m0: 0,
            pos_m1: 0,
            pos_bl: 0,
            fire_p0: false,
            paddle_threshold: 20_000,
            paddle_charge: 0,
        }
    }

    pub fn reset(&mut self) {
        self.regs.reset();
        self.audio.reset();
        self.frame_buffer.fill(0x000000);
        self.wsync_halt = false;
        self.frame_complete = false;
        self.is_pal = false;
        self.scanline = 0;
        self.color_clock = 0;
        self.pos_p0 = 0;
        self.pos_p1 = 0;
        self.pos_m0 = 0;
        self.pos_m1 = 0;
        self.pos_bl = 0;
        self.fire_p0 = false;
        self.paddle_threshold = 20_000;
        self.paddle_charge = 0;
    }

    #[inline]
    pub fn set_fire(&mut self, pressed: bool) {
        self.fire_p0 = pressed;
    }

    #[inline]
    pub fn update_paddle(&mut self, left: bool, right: bool) {
        if left && !right {
            self.paddle_threshold = self.paddle_threshold.saturating_add(650).min(42_000);
        } else if right && !left {
            self.paddle_threshold = self.paddle_threshold.saturating_sub(650).max(1_500);
        }
    }

    pub fn step_color_clocks(&mut self, clocks: u32) {
        self.audio.step_color_clocks(clocks);
        if (self.regs.vblank & 0x80) == 0 {
            self.paddle_charge = self.paddle_charge.saturating_add(clocks);
        }

        for _ in 0..clocks {
            let vblank_top = if self.is_pal { 68 } else { 40 };
            let visible_bottom = vblank_top + (VISIBLE_HEIGHT as u32);

            if self.color_clock >= HBLANK_CLOCKS
                && (vblank_top..visible_bottom).contains(&self.scanline)
            {
                let x = (self.color_clock - HBLANK_CLOCKS) as usize;
                let y = (self.scanline - vblank_top) as usize;
                let rgb = render_pixel(
                    &mut self.regs,
                    x,
                    self.pos_p0,
                    self.pos_p1,
                    self.pos_m0,
                    self.pos_m1,
                    self.pos_bl,
                    self.is_pal,
                );
                self.frame_buffer[y * SCREEN_W + x] = rgb;
            }

            self.color_clock += 1;
            if self.color_clock >= COLOR_CLOCKS_PER_LINE {
                self.color_clock = 0;
                self.wsync_halt = false;

                if self.regs.resmp0 {
                    self.pos_m0 = (self.pos_p0 + 4).rem_euclid(160);
                }
                if self.regs.resmp1 {
                    self.pos_m1 = (self.pos_p1 + 4).rem_euclid(160);
                }

                self.scanline += 1;
                if self.scanline >= SAFETY_MAX_LINES {
                    self.scanline = 0;
                    self.frame_complete = true;
                }
            }
        }
    }

    pub fn save_state(&self, w: &mut StateWriter) {
        self.regs.save_state(w);
        self.audio.save_state(w);
        w.write_bool(self.wsync_halt);
        w.write_bool(self.is_pal);
        w.write_u32(self.scanline);
        w.write_u32(self.color_clock);
        w.write_u32(self.pos_p0 as u32);
        w.write_u32(self.pos_p1 as u32);
        w.write_u32(self.pos_m0 as u32);
        w.write_u32(self.pos_m1 as u32);
        w.write_u32(self.pos_bl as u32);
        w.write_u32_slice(&self.frame_buffer);
    }

    pub fn load_state(&mut self, r: &mut StateReader<'_>) -> bool {
        if !self.regs.load_state(r) || !self.audio.load_state(r) {
            return false;
        }
        let (
            Some(wsync_halt),
            Some(is_pal),
            Some(scanline),
            Some(color_clock),
            Some(pos_p0),
            Some(pos_p1),
            Some(pos_m0),
            Some(pos_m1),
            Some(pos_bl),
        ) = (
            r.read_bool(),
            r.read_bool(),
            r.read_u32(),
            r.read_u32(),
            r.read_u32(),
            r.read_u32(),
            r.read_u32(),
            r.read_u32(),
            r.read_u32(),
        )
        else {
            return false;
        };

        if self.frame_buffer.len() != FRAME_PIXELS {
            self.frame_buffer.resize(FRAME_PIXELS, 0);
        }
        if r.read_u32_slice_into(&mut self.frame_buffer).is_none() {
            return false;
        }

        self.wsync_halt = wsync_halt;
        self.is_pal = is_pal;
        self.scanline = scanline % SAFETY_MAX_LINES;
        self.color_clock = color_clock % COLOR_CLOCKS_PER_LINE;
        self.pos_p0 = (pos_p0 as i32).rem_euclid(160);
        self.pos_p1 = (pos_p1 as i32).rem_euclid(160);
        self.pos_m0 = (pos_m0 as i32).rem_euclid(160);
        self.pos_m1 = (pos_m1 as i32).rem_euclid(160);
        self.pos_bl = (pos_bl as i32).rem_euclid(160);
        self.frame_complete = false;
        true
    }
}
