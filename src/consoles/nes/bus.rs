use super::apu::NesApu;
use super::cartridge::Cartridge;
use super::ppu::NesPpu;
use crate::state_codec::{StateReader, StateWriter};

pub struct NesBus {
    pub ram: [u8; 2048],
    pub cart: Cartridge,
    pub ppu: NesPpu,
    pub apu: NesApu,
    pub keys: [bool; 16],
    joy1_strobe: bool,
    joy1_shift: u8,
    pub dma_cycles: u32,
}

impl NesBus {
    pub fn new() -> Self {
        Self {
            ram: [0; 2048],
            cart: Cartridge::empty(),
            ppu: NesPpu::new(),
            apu: NesApu::new(),
            keys: [false; 16],
            joy1_strobe: false,
            joy1_shift: 0,
            dma_cycles: 0,
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.ram.fill(0);
        self.cart = Cartridge::from_ines(data);
        self.ppu = NesPpu::new();
        self.apu = NesApu::new();
        self.joy1_strobe = false;
        self.joy1_shift = 0;
        self.dma_cycles = 0;
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.ram);
        w.write_bool(self.joy1_strobe);
        w.write_u8(self.joy1_shift);
        self.cart.write_state(w);
        self.ppu.write_state(w);
        self.apu.write_state(w);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.ram)?;
        self.joy1_strobe = r.read_bool()?;
        self.joy1_shift = r.read_u8()?;
        self.cart.read_state(r)?;
        self.ppu.read_state(r)?;
        self.apu.read_state(r)?;
        Some(())
    }

    fn current_controller1_byte(&self) -> u8 {
        let mut bits = 0u8;
        if self.keys[0] {
            bits |= 0x01;
        }
        if self.keys[10] {
            bits |= 0x02;
        }
        if self.keys[14] {
            bits |= 0x04;
        }
        if self.keys[13] {
            bits |= 0x08;
        }
        if self.keys[5] {
            bits |= 0x10;
        }
        if self.keys[8] {
            bits |= 0x20;
        }
        if self.keys[7] {
            bits |= 0x40;
        }
        if self.keys[9] {
            bits |= 0x80;
        }
        bits
    }

    pub fn read_byte(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize],
            0x2000..=0x3FFF => self.ppu.cpu_read(addr, &self.cart),
            0x4015 => self.apu.read_status(),
            0x4016 => {
                if self.joy1_strobe {
                    (self.current_controller1_byte() & 1) | 0x40
                } else {
                    let bit = self.joy1_shift & 1;
                    self.joy1_shift = (self.joy1_shift >> 1) | 0x80;
                    bit | 0x40
                }
            }
            0x4017 => 0x40,
            0x6000..=0xFFFF => self.cart.cpu_read(addr),
            _ => 0,
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.ram[(addr & 0x07FF) as usize] = val,
            0x2000..=0x3FFF => self.ppu.cpu_write(addr, val, &mut self.cart),
            0x4000..=0x4013 | 0x4015 | 0x4017 => self.apu.write_register(addr, val),
            0x4014 => {
                let page = (val as u16) << 8;
                for i in 0..256u16 {
                    let byte = self.read_byte(page + i);
                    let dst = self.ppu.oam_addr.wrapping_add(i as u8) as usize;
                    self.ppu.oam[dst] = byte;
                }
                self.dma_cycles += 513;
            }
            0x4016 => {
                let new_strobe = (val & 1) != 0;
                if self.joy1_strobe && !new_strobe {
                    self.joy1_shift = self.current_controller1_byte();
                }
                self.joy1_strobe = new_strobe;
                if self.joy1_strobe {
                    self.joy1_shift = self.current_controller1_byte();
                }
            }
            0x6000..=0xFFFF => self.cart.cpu_write(addr, val),
            _ => {}
        }
    }

    pub fn read_word(&mut self, addr: u16) -> u16 {
        let lo = self.read_byte(addr) as u16;
        let hi = self.read_byte(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn read_word_zp_bug(&mut self, addr: u16) -> u16 {
        let lo = self.read_byte(addr) as u16;
        let hi_addr = (addr & 0xFF00) | ((addr.wrapping_add(1)) & 0x00FF);
        let hi = self.read_byte(hi_addr) as u16;
        (hi << 8) | lo
    }
}
