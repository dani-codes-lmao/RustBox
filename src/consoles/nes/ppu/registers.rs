use crate::consoles::nes::cartridge::mappers::Mirroring;
use crate::consoles::nes::cartridge::Cartridge;
use crate::state_codec::{StateReader, StateWriter};

pub struct PpuState {
    pub ctrl: u8,
    pub mask: u8,
    pub status: u8,
    pub oam_addr: u8,
    pub oam: [u8; 256],
    pub vram: [u8; 2048],
    pub palette_ram: [u8; 32],
    pub v: u16,
    pub t: u16,
    pub fine_x: u8,
    pub write_latch: bool,
    pub data_buffer: u8,
}

impl PpuState {
    pub fn new() -> Self {
        Self {
            ctrl: 0,
            mask: 0,
            status: 0,
            oam_addr: 0,
            oam: [0; 256],
            vram: [0; 2048],
            palette_ram: [0; 32],
            v: 0,
            t: 0,
            fine_x: 0,
            write_latch: false,
            data_buffer: 0,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.ctrl);
        w.write_u8(self.mask);
        w.write_u8(self.status);
        w.write_u8(self.oam_addr);
        w.write_bytes(&self.oam);
        w.write_bytes(&self.vram);
        w.write_bytes(&self.palette_ram);
        w.write_u16(self.v);
        w.write_u16(self.t);
        w.write_u8(self.fine_x);
        w.write_bool(self.write_latch);
        w.write_u8(self.data_buffer);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.ctrl = r.read_u8()?;
        self.mask = r.read_u8()?;
        self.status = r.read_u8()?;
        self.oam_addr = r.read_u8()?;
        r.read_bytes_into(&mut self.oam)?;
        r.read_bytes_into(&mut self.vram)?;
        r.read_bytes_into(&mut self.palette_ram)?;
        self.v = r.read_u16()?;
        self.t = r.read_u16()?;
        self.fine_x = r.read_u8()?;
        self.write_bool_into(r)?;
        self.data_buffer = r.read_u8()?;
        Some(())
    }

    fn write_bool_into(&mut self, r: &mut StateReader) -> Option<()> {
        self.write_latch = r.read_bool()?;
        Some(())
    }

    pub fn rendering_enabled(&self) -> bool {
        (self.mask & 0x18) != 0
    }

    pub fn mirror_nametable_addr(addr: u16, mirroring: Mirroring) -> usize {
        let a = (addr - 0x2000) & 0x0FFF;
        let table = a / 0x0400;
        let offset = (a & 0x03FF) as usize;
        match mirroring {
            Mirroring::Vertical => ((table & 1) as usize) * 0x0400 + offset,
            Mirroring::Horizontal => ((table >> 1) as usize) * 0x0400 + offset,
            Mirroring::SingleScreenLower => offset,
            Mirroring::SingleScreenUpper => 0x0400 + offset,
            Mirroring::FourScreen => ((table & 1) as usize) * 0x0400 + offset,
        }
    }

    pub fn mirror_palette_addr(addr: u16) -> usize {
        let idx = (addr & 0x1F) as usize;
        match idx {
            0x10 => 0x00,
            0x14 => 0x04,
            0x18 => 0x08,
            0x1C => 0x0C,
            _ => idx,
        }
    }

    pub fn ppu_read(&self, addr: u16, cart: &Cartridge) -> u8 {
        let a = addr & 0x3FFF;
        match a {
            0x0000..=0x1FFF => cart.ppu_read(a),
            0x2000..=0x3EFF => {
                let idx = Self::mirror_nametable_addr(a, cart.mapper.mirroring);
                self.vram[idx]
            }
            0x3F00..=0x3FFF => self.palette_ram[Self::mirror_palette_addr(a)] & 0x3F,
            _ => 0,
        }
    }

    pub fn ppu_write(&mut self, addr: u16, val: u8, cart: &mut Cartridge) {
        let a = addr & 0x3FFF;
        match a {
            0x0000..=0x1FFF => cart.ppu_write(a, val),
            0x2000..=0x3EFF => {
                let idx = Self::mirror_nametable_addr(a, cart.mapper.mirroring);
                self.vram[idx] = val;
            }
            0x3F00..=0x3FFF => {
                let idx = Self::mirror_palette_addr(a);
                self.palette_ram[idx] = val & 0x3F;
            }
            _ => {}
        }
    }

    pub fn cpu_read(&mut self, reg: u16, cart: &Cartridge) -> u8 {
        match reg & 0x07 {
            2 => {
                let res = self.status & 0xE0;
                self.status &= !0x80;
                self.write_latch = false;
                res
            }
            4 => self.oam[self.oam_addr as usize],
            7 => {
                let addr = self.v & 0x3FFF;
                let res = if addr >= 0x3F00 {
                    self.data_buffer = self.ppu_read(addr - 0x1000, cart);
                    self.ppu_read(addr, cart)
                } else {
                    let buffered = self.data_buffer;
                    self.data_buffer = self.ppu_read(addr, cart);
                    buffered
                };
                let step = if (self.ctrl & 0x04) != 0 { 32 } else { 1 };
                self.v = self.v.wrapping_add(step) & 0x7FFF;
                res
            }
            _ => 0,
        }
    }

    pub fn cpu_write(&mut self, reg: u16, val: u8, cart: &mut Cartridge) {
        match reg & 0x07 {
            0 => {
                self.ctrl = val;
                self.t = (self.t & 0xF3FF) | (((val & 0x03) as u16) << 10);
            }
            1 => self.mask = val,
            3 => self.oam_addr = val,
            4 => {
                self.oam[self.oam_addr as usize] = val;
                self.oam_addr = self.oam_addr.wrapping_add(1);
            }
            5 => {
                if !self.write_latch {
                    self.fine_x = val & 0x07;
                    self.t = (self.t & 0xFFE0) | ((val as u16) >> 3);
                    self.write_latch = true;
                } else {
                    let fine_y = ((val & 0x07) as u16) << 12;
                    let coarse_y = (((val >> 3) & 0x1F) as u16) << 5;
                    self.t = (self.t & 0x8C1F) | fine_y | coarse_y;
                    self.write_latch = false;
                }
            }
            6 => {
                if !self.write_latch {
                    self.t = (self.t & 0x00FF) | (((val & 0x3F) as u16) << 8);
                    self.write_latch = true;
                } else {
                    self.t = (self.t & 0xFF00) | (val as u16);
                    self.v = self.t;
                    self.write_latch = false;
                }
            }
            7 => {
                self.ppu_write(self.v, val, cart);
                let step = if (self.ctrl & 0x04) != 0 { 32 } else { 1 };
                self.v = self.v.wrapping_add(step) & 0x7FFF;
            }
            _ => {}
        }
    }

    pub fn increment_scroll_x(&mut self) {
        if !self.rendering_enabled() {
            return;
        }
        if (self.v & 0x001F) == 31 {
            self.v &= !0x001F;
            self.v ^= 0x0400;
        } else {
            self.v += 1;
        }
    }

    pub fn increment_scroll_y(&mut self) {
        if !self.rendering_enabled() {
            return;
        }
        if (self.v & 0x7000) != 0x7000 {
            self.v += 0x1000;
        } else {
            self.v &= !0x7000;
            let mut y = (self.v & 0x03E0) >> 5;
            if y == 29 {
                y = 0;
                self.v ^= 0x0800;
            } else if y == 31 {
                y = 0;
            } else {
                y += 1;
            }
            self.v = (self.v & !0x03E0) | (y << 5);
        }
    }

    pub fn copy_horizontal_bits(&mut self) {
        if self.rendering_enabled() {
            self.v = (self.v & !0x041F) | (self.t & 0x041F);
        }
    }

    pub fn copy_vertical_bits(&mut self) {
        if self.rendering_enabled() {
            self.v = (self.v & !0x7BE0) | (self.t & 0x7BE0);
        }
    }
}
