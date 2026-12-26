pub mod registers;
pub mod render;

use crate::consoles::nes::cartridge::Cartridge;
use crate::state_codec::{StateReader, StateWriter};
use registers::PpuState;
use render::{render_scanline, NES_HEIGHT, NES_WIDTH};

pub struct NesPpu {
    pub state: PpuState,
    pub framebuffer: [u32; NES_WIDTH * NES_HEIGHT],
    dot: u16,
    scanline: i16,
    pub nmi_pending: bool,
    pub frame_complete: bool,
}

impl NesPpu {
    pub fn new() -> Self {
        Self {
            state: PpuState::new(),
            framebuffer: [0x000000; NES_WIDTH * NES_HEIGHT],
            dot: 0,
            scanline: -1,
            nmi_pending: false,
            frame_complete: false,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        self.state.write_state(w);
        w.write_u16(self.dot);
        w.write_u16(self.scanline as u16);
        w.write_bool(self.nmi_pending);
        w.write_u32_slice(&self.framebuffer);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.state.read_state(r)?;
        self.dot = r.read_u16()?;
        self.scanline = r.read_u16()? as i16;
        self.nmi_pending = r.read_bool()?;
        for pixel in &mut self.framebuffer {
            *pixel = r.read_u32()?;
        }
        Some(())
    }

    pub fn step_ppu_cycles(&mut self, ppu_cycles: u32, cart: &mut Cartridge) {
        for _ in 0..ppu_cycles {
            if self.scanline >= 0 && self.scanline < 240 {
                if self.dot == 256 {
                    render_scanline(
                        &mut self.state,
                        cart,
                        self.scanline as usize,
                        &mut self.framebuffer,
                    );
                    self.state.increment_scroll_y();
                } else if self.dot == 257 {
                    self.state.copy_horizontal_bits();
                } else if self.dot == 260 && self.state.rendering_enabled() {
                    cart.mapper.clock_scanline();
                }
            } else if self.scanline == -1 {
                if self.dot == 1 {
                    self.state.status &= !0xE0;
                } else if self.dot == 257 {
                    self.state.copy_horizontal_bits();
                } else if self.dot >= 280 && self.dot <= 304 {
                    self.state.copy_vertical_bits();
                } else if self.dot == 260 && self.state.rendering_enabled() {
                    cart.mapper.clock_scanline();
                }
            } else if self.scanline == 241 && self.dot == 1 {
                self.state.status |= 0x80;
                if (self.state.ctrl & 0x80) != 0 {
                    self.nmi_pending = true;
                }
            }

            self.dot += 1;
            if self.dot >= 341 {
                self.dot = 0;
                self.scanline += 1;
                if self.scanline >= 261 {
                    self.scanline = -1;
                    self.frame_complete = true;
                }
            }
        }
    }
}
