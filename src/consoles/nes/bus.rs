use super::apu::NesApu;
use super::cartridge::Cartridge;
use super::ppu::NesPpu;
use crate::state_codec::{StateReader, StateWriter};

pub struct NesBus {
    pub wram: [u8; 0x0800],
    pub cart: Cartridge,
    pub ppu: NesPpu,
    pub apu: NesApu,
    pub keys: [bool; 16],
    joypad_strobe: bool,
    joypad_shift: u8,
    pub dma_stall_cycles: u32,
}

impl NesBus {
    pub fn new() -> Self {
        Self {
            wram: [0; 0x0800],
            cart: Cartridge::empty(),
            ppu: NesPpu::new(),
            apu: NesApu::new(),
            keys: [false; 16],
            joypad_strobe: false,
            joypad_shift: 0,
            dma_stall_cycles: 0,
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.wram.fill(0);
        self.cart = Cartridge::from_ines(data);
        self.ppu = NesPpu::new();
        self.apu = NesApu::new();
        self.joypad_strobe = false;
        self.joypad_shift = 0;
        self.dma_stall_cycles = 0;
    }

    fn latch_controller(&self) -> u8 {
        let mut state = 0u8;
        if self.keys[0] {
            state |= 0x01;
        }
        if self.keys[10] {
            state |= 0x02;
        }
        if self.keys[14] {
            state |= 0x04;
        }
        if self.keys[13] {
            state |= 0x08;
        }
        if self.keys[5] {
            state |= 0x10;
        }
        if self.keys[8] {
            state |= 0x20;
        }
        if self.keys[7] {
            state |= 0x40;
        }
        if self.keys[9] {
            state |= 0x80;
        }
        state
    }

    pub fn cpu_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.wram[(addr & 0x07FF) as usize],
            0x2000..=0x3FFF => self.ppu.state.cpu_read(addr, &self.cart),
            0x4015 => self.apu.read_status(),
            0x4016 => {
                if self.joypad_strobe {
                    self.joypad_shift = self.latch_controller();
                }
                let bit = self.joypad_shift & 0x01;
                self.joypad_shift = (self.joypad_shift >> 1) | 0x80;
                0x40 | bit
            }
            0x4017 => 0x40,
            0x6000..=0xFFFF => self.cart.cpu_read(addr),
            _ => 0,
        }
    }

    pub fn cpu_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.wram[(addr & 0x07FF) as usize] = val,
            0x2000..=0x3FFF => self.ppu.state.cpu_write(addr, val, &mut self.cart),
            0x4000..=0x4013 | 0x4015 | 0x4017 => self.apu.write_register(addr, val),
            0x4014 => {
                let base = (val as u16) << 8;
                for i in 0..256u16 {
                    let byte = self.cpu_read(base.wrapping_add(i));
                    let oam_idx = self.ppu.state.oam_addr.wrapping_add(i as u8) as usize;
                    self.ppu.state.oam[oam_idx] = byte;
                }
                self.dma_stall_cycles += 513;
            }
            0x4016 => {
                let next_strobe = (val & 0x01) != 0;
                if self.joypad_strobe && !next_strobe {
                    self.joypad_shift = self.latch_controller();
                }
                self.joypad_strobe = next_strobe;
                if self.joypad_strobe {
                    self.joypad_shift = self.latch_controller();
                }
            }
            0x6000..=0xFFFF => self.cart.cpu_write(addr, val),
            _ => {}
        }
    }

    pub fn read_word(&mut self, addr: u16) -> u16 {
        let lo = self.cpu_read(addr) as u16;
        let hi = self.cpu_read(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn read_word_bug(&mut self, addr: u16) -> u16 {
        let lo = self.cpu_read(addr) as u16;
        let hi_addr = (addr & 0xFF00) | ((addr.wrapping_add(1)) & 0x00FF);
        let hi = self.cpu_read(hi_addr) as u16;
        (hi << 8) | lo
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.wram);
        self.cart.write_state(w);
        self.ppu.write_state(w);
        w.write_bool(self.joypad_strobe);
        w.write_u8(self.joypad_shift);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.wram)?;
        self.cart.read_state(r)?;
        self.ppu.read_state(r)?;
        self.joypad_strobe = r.read_bool()?;
        self.joypad_shift = r.read_u8()?;
        Some(())
    }
}
