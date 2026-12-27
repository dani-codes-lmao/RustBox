use super::cartridge::AtariCartridge;
use super::riot::Riot6532;
use super::tia::Tia;
use crate::state_codec::{StateReader, StateWriter};

pub struct AtariBus {
    pub tia: Tia,
    pub riot: Riot6532,
    pub cart: AtariCartridge,
}

impl AtariBus {
    pub fn new() -> Self {
        Self {
            tia: Tia::new(),
            riot: Riot6532::new(),
            cart: AtariCartridge::empty(),
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.tia = Tia::new();
        self.riot = Riot6532::new();
        self.cart = AtariCartridge::from_bytes(data);
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        let a = addr & 0x1FFF;
        if (a & 0x1000) != 0 {
            return self.cart.read(a);
        }
        if (a & 0x0080) == 0 {
            return self.tia.read(a & 0x0F, self.riot.inpt4, self.riot.inpt5);
        }
        if (a & 0x0200) == 0 {
            return self.riot.read_ram(a & 0x7F);
        }
        self.riot.read_io(a & 0x1F)
    }

    pub fn peek(&self, addr: u16) -> u8 {
        let a = addr & 0x1FFF;
        if (a & 0x1000) != 0 {
            return self.cart.peek(a);
        }
        if (a & 0x0080) == 0 {
            return self.tia.read(a & 0x0F, self.riot.inpt4, self.riot.inpt5);
        }
        if (a & 0x0200) == 0 {
            return self.riot.read_ram(a & 0x7F);
        }
        self.riot.peek_io(a & 0x1F)
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        let a = addr & 0x1FFF;
        if (a & 0x1000) != 0 {
            self.cart.write(a, val);
            return;
        }
        if (a & 0x0080) == 0 {
            self.tia.write(a & 0x3F, val);
            return;
        }
        if (a & 0x0200) == 0 {
            self.riot.write_ram(a & 0x7F, val);
            return;
        }
        self.riot.write_io(a & 0x1F, val);
    }

    pub fn read_word(&mut self, addr: u16) -> u16 {
        let lo = self.read(addr) as u16;
        let hi = self.read(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn peek_word(&self, addr: u16) -> u16 {
        let lo = self.peek(addr) as u16;
        let hi = self.peek(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn read_word_bug(&mut self, addr: u16) -> u16 {
        let lo = self.read(addr) as u16;
        let hi_addr = (addr & 0xFF00) | ((addr.wrapping_add(1)) & 0x00FF);
        let hi = self.read(hi_addr) as u16;
        (hi << 8) | lo
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        self.tia.write_state(w);
        self.riot.write_state(w);
        self.cart.write_state(w);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.tia.read_state(r)?;
        self.riot.read_state(r)?;
        self.cart.read_state(r)?;
        Some(())
    }
}
