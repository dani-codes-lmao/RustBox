mod background;
mod palette;
mod sprites;

use super::memory::CgbMemoryBus;
use crate::state_codec::{StateReader, StateWriter};
use background::render_bg_and_window;
use palette::{remap_framebuffer, DEFAULT_DMG_PALETTE};
use sprites::render_sprites;

pub const GBC_WIDTH: usize = 160;
pub const GBC_HEIGHT: usize = 144;

pub struct CgbGpu {
    pub framebuffer: [u32; GBC_WIDTH * GBC_HEIGHT],
    pub dmg_palette: [u32; 4],
    dot_clock: u32,
    scanline: u8,
    window_line: u8,
    hblank_hdma_done: bool,
}

impl CgbGpu {
    pub fn new() -> Self {
        Self {
            framebuffer: [0xFFFFFF; GBC_WIDTH * GBC_HEIGHT],
            dmg_palette: DEFAULT_DMG_PALETTE,
            dot_clock: 0,
            scanline: 0,
            window_line: 0,
            hblank_hdma_done: false,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u32(self.dot_clock);
        w.write_u8(self.scanline);
        w.write_u8(self.window_line);
        w.write_bool(self.hblank_hdma_done);
        w.write_u32_slice(&self.dmg_palette);
        w.write_u32_slice(&self.framebuffer);
    }

    pub fn read_state(
        &mut self,
        r: &mut StateReader,
        active_dmg_palette: [u32; 4],
        cgb_mode: bool,
    ) -> Option<()> {
        self.dot_clock = r.read_u32()?;
        self.scanline = r.read_u8()?;
        self.window_line = r.read_u8()?;
        self.hblank_hdma_done = r.read_bool()?;
        let mut saved_palette = [0u32; 4];
        r.read_u32_slice_into(&mut saved_palette)?;
        r.read_u32_slice_into(&mut self.framebuffer)?;
        self.dmg_palette = saved_palette;
        if !cgb_mode {
            self.set_dmg_fallback_palette(active_dmg_palette);
        } else {
            self.dmg_palette = active_dmg_palette;
        }
        Some(())
    }

    pub fn set_dmg_fallback_palette(&mut self, new_palette: [u32; 4]) {
        remap_framebuffer(&mut self.framebuffer, &self.dmg_palette, &new_palette);
        self.dmg_palette = new_palette;
    }

    pub fn step(&mut self, cycles: u32, bus: &mut CgbMemoryBus) {
        let lcdc = bus.read_byte(0xFF40);
        if (lcdc & 0x80) == 0 {
            self.dot_clock = 0;
            self.scanline = 0;
            self.window_line = 0;
            self.hblank_hdma_done = false;
            bus.write_byte(0xFF44, 0);
            return;
        }

        self.dot_clock += cycles;

        if self.scanline < 144 && self.dot_clock >= 252 && !self.hblank_hdma_done {
            self.hblank_hdma_done = true;
            bus.step_hdma_hblank();
        }

        if self.dot_clock >= 456 {
            self.dot_clock -= 456;
            self.hblank_hdma_done = false;

            if self.scanline < 144 {
                let row_offset = self.scanline as usize * GBC_WIDTH;
                let fb_row = &mut self.framebuffer[row_offset..row_offset + GBC_WIDTH];
                let mut bg_color_indices = [0u8; GBC_WIDTH];
                let mut bg_priority_flags = [false; GBC_WIDTH];

                render_bg_and_window(
                    bus,
                    self.scanline,
                    &mut self.window_line,
                    &self.dmg_palette,
                    fb_row,
                    &mut bg_color_indices,
                    &mut bg_priority_flags,
                );
                render_sprites(
                    bus,
                    self.scanline,
                    &self.dmg_palette,
                    fb_row,
                    &bg_color_indices,
                    &bg_priority_flags,
                );
            }

            self.scanline = (self.scanline + 1) % 154;
            bus.write_byte(0xFF44, self.scanline);

            let lyc = bus.read_byte(0xFF45);
            let mut stat = bus.read_byte(0xFF41) & 0xF8;
            if self.scanline == lyc {
                stat |= 0x04;
                if (stat & 0x40) != 0 {
                    let if_reg = bus.read_byte(0xFF0F);
                    bus.write_byte(0xFF0F, if_reg | 0x02);
                }
            }
            if self.scanline >= 144 {
                stat |= 0x01;
            }
            bus.write_byte(0xFF41, stat);

            if self.scanline == 144 {
                self.window_line = 0;
                let if_reg = bus.read_byte(0xFF0F);
                bus.write_byte(0xFF0F, if_reg | 0x01);
            }
        }
    }
}
