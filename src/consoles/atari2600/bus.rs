use crate::consoles::atari2600::cartridge::AtariCartridge;
use crate::consoles::atari2600::riot::Riot6532;
use crate::consoles::atari2600::tia::Tia;

pub struct AtariBus {
    pub tia: Tia,
    pub riot: Riot6532,
    pub cart: AtariCartridge,
    pub last_bus_value: u8,
}

impl Default for AtariBus {
    fn default() -> Self {
        Self::new()
    }
}

impl AtariBus {
    pub fn new() -> Self {
        Self {
            tia: Tia::new(),
            riot: Riot6532::new(),
            cart: AtariCartridge::new(),
            last_bus_value: 0,
        }
    }

    pub fn reset(&mut self) {
        self.tia.reset();
        self.riot.reset();
        self.cart.reset();
        self.last_bus_value = 0;
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        let a = addr & 0x1FFF;
        let val = if (a & 0x1000) != 0 {
            self.cart.read(a)
        } else if (a & 0x0080) == 0 {
            // TIA read: lower 6 bits come from TIA, upper 2 bits float from data bus
            let tia_bits = self.tia.read(a & 0x000F) & 0xC0;
            tia_bits | (self.last_bus_value & 0x3F)
        } else if (a & 0x0200) == 0 {
            self.riot.read_ram(a)
        } else {
            self.riot.read_io(a)
        };
        self.last_bus_value = val;
        val
    }

    pub fn peek(&self, addr: u16) -> u8 {
        let a = addr & 0x1FFF;
        if (a & 0x1000) != 0 {
            self.cart.peek(a)
        } else if (a & 0x0080) == 0 {
            let tia_bits = self.tia.peek(a & 0x000F) & 0xC0;
            tia_bits | (self.last_bus_value & 0x3F)
        } else if (a & 0x0200) == 0 {
            self.riot.read_ram(a)
        } else {
            self.riot.peek_io(a)
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        self.last_bus_value = val;
        let a = addr & 0x1FFF;
        if (a & 0x1000) != 0 {
            self.cart.write(a, val);
        } else if (a & 0x0080) == 0 {
            self.tia.write(a & 0x003F, val);
        } else if (a & 0x0200) == 0 {
            self.riot.write_ram(a, val);
        } else {
            self.riot.write_io(a, val);
        }
    }
}
