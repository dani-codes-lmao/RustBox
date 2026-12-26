mod background;
mod palette;
mod sprites;

use super::memory::MemoryBus;
use crate::state_codec::{StateReader, StateWriter};
use background::render_bg_and_window;
use palette::{remap_framebuffer, DEFAULT_PALETTE};
use sprites::render_sprites;

pub const GB_WIDTH: usize = 160;
pub const GB_HEIGHT: usize = 144;

pub struct Gpu {
    pub framebuffer: [u32; GB_WIDTH * GB_HEIGHT],
    pub palette: [u32; 4],
    dot_clock: u32,
    scanline: u8,
    window_line: u8,
}

impl Gpu {
    pub fn new() -> Self {
        Self {
            framebuffer: [DEFAULT_PALETTE[0]; GB_WIDTH * GB_HEIGHT],
            palette: DEFAULT_PALETTE,
            dot_clock: 0,
            scanline: 0,
            window_line: 0,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u32(self.dot_clock);
        w.write_u8(self.scanline);
        w.write_u8(self.window_line);
        w.write_u32_slice(&self.palette);
        w.write_u32_slice(&self.framebuffer);
    }

    pub fn read_state(&mut self, r: &mut StateReader, active_palette: [u32; 4]) -> Option<()> {
        self.dot_clock = r.read_u32()?;
        self.scanline = r.read_u8()?;
        self.window_line = r.read_u8()?;
        let mut saved_palette = [0u32; 4];
        r.read_u32_slice_into(&mut saved_palette)?;
        r.read_u32_slice_into(&mut self.framebuffer)?;
        self.palette = saved_palette;
        self.set_palette(active_palette);
        Some(())
    }

    pub fn set_palette(&mut self, new_palette: [u32; 4]) {
        remap_framebuffer(&mut self.framebuffer, &self.palette, &new_palette);
        self.palette = new_palette;
    }

    pub fn step(&mut self, cycles: u32, bus: &mut MemoryBus) {
        let lcdc = bus.read_byte(0xFF40);
        if (lcdc & 0x80) == 0 {
            self.dot_clock = 0;
            self.scanline = 0;
            self.window_line = 0;
            bus.write_byte(0xFF44, 0);
            let stat = bus.read_byte(0xFF41) & 0xFC;
            bus.write_byte(0xFF41, stat);
            return;
        }

        let prev_stat = bus.read_byte(0xFF41);
        let prev_mode = prev_stat & 0x03;

        self.dot_clock += cycles;

        if self.dot_clock >= 456 {
            self.dot_clock -= 456;

            if self.scanline < 144 {
                let row_offset = self.scanline as usize * GB_WIDTH;
                let fb_row = &mut self.framebuffer[row_offset..row_offset + GB_WIDTH];
                let mut bg_color_indices = [0u8; GB_WIDTH];

                render_bg_and_window(
                    bus,
                    self.scanline,
                    &mut self.window_line,
                    &self.palette,
                    fb_row,
                    &mut bg_color_indices,
                );
                render_sprites(
                    bus,
                    self.scanline,
                    &self.palette,
                    fb_row,
                    &bg_color_indices,
                );
            }

            self.scanline = (self.scanline + 1) % 154;
            bus.write_byte(0xFF44, self.scanline);

            let lyc = bus.read_byte(0xFF45);
            let mut stat = bus.read_byte(0xFF41) & 0xFB;
            if self.scanline == lyc {
                stat |= 0x04;
                if (stat & 0x40) != 0 {
                    let if_reg = bus.read_byte(0xFF0F);
                    bus.write_byte(0xFF0F, if_reg | 0x02);
                }
            }
            bus.write_byte(0xFF41, stat);

            if self.scanline == 144 {
                self.window_line = 0;
                let if_reg = bus.read_byte(0xFF0F);
                bus.write_byte(0xFF0F, if_reg | 0x01);
            }
        }

        let new_mode = if self.scanline >= 144 {
            1
        } else if self.dot_clock < 80 {
            2
        } else if self.dot_clock < 252 {
            3
        } else {
            0
        };

        let mut stat = (bus.read_byte(0xFF41) & 0xFC) | new_mode;
        if new_mode != prev_mode {
            let irq_enabled = match new_mode {
                0 => (stat & 0x08) != 0,
                1 => (stat & 0x10) != 0,
                2 => (stat & 0x20) != 0,
                _ => false,
            };
            if irq_enabled {
                let if_reg = bus.read_byte(0xFF0F);
                bus.write_byte(0xFF0F, if_reg | 0x02);
            }
        }
        stat |= 0x80;
        bus.write_byte(0xFF41, stat);
    }
}
