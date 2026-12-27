use super::cartridge::AtariCartridge;
use super::riot::Riot6532;
use super::tia::Tia;
use crate::state_codec::{StateReader, StateWriter};

pub struct AtariBus {
    pub tia: Tia,
    pub riot: Riot6532,
    pub cart: AtariCartridge,
    pub last_bus_val: u8,
}

impl AtariBus {
    pub fn new() -> Self {
        Self {
            tia: Tia::new(),
            riot: Riot6532::new(),
            cart: AtariCartridge::empty(),
            last_bus_val: 0,
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.tia = Tia::new();
        self.riot = Riot6532::new();
        self.cart = AtariCartridge::from_bytes(data);
        self.last_bus_val = 0;
    }

    pub fn read(&mut self, raw_addr: u16) -> u8 {
        let addr = raw_addr & 0x1FFF;
        let val = if (addr & 0x1000) != 0 {
            self.cart.read(addr)
        } else if (addr & 0x0080) == 0 {
            self.tia.read(addr & 0x000F, self.last_bus_val)
        } else if (addr & 0x0200) == 0 {
            self.riot.read_ram((addr & 0x007F) as usize)
        } else {
            self.riot.read_io(addr & 0x0007)
        };
        self.last_bus_val = val;
        val
    }

    pub fn write(&mut self, raw_addr: u16, val: u8) {
        self.last_bus_val = val;
        let addr = raw_addr & 0x1FFF;
        if (addr & 0x1000) != 0 {
            self.cart.write(addr);
        } else if (addr & 0x0080) == 0 {
            self.tia.write(addr & 0x003F, val);
        } else if (addr & 0x0200) == 0 {
            self.riot.write_ram((addr & 0x007F) as usize, val);
        } else {
            self.riot.write_io(addr & 0x0007, val);
        }
    }

    pub fn read_word(&mut self, addr: u16) -> u16 {
        let lo = self.read(addr) as u16;
        let hi = self.read(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn read_word_bug(&mut self, addr: u16) -> u16 {
        let lo = self.read(addr) as u16;
        let hi_addr = (addr & 0xFF00) | ((addr.wrapping_add(1)) & 0x00FF);
        let hi = self.read(hi_addr) as u16;
        (hi << 8) | lo
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.last_bus_val);
        self.tia.write_state(w);
        self.riot.write_state(w);
        self.cart.write_state(w);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.last_bus_val = r.read_u8()?;
        self.tia.read_state(r)?;
        self.riot.read_state(r)?;
        self.cart.read_state(r)?;
        Some(())
    }
}
