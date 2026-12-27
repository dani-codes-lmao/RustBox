use crate::state_codec::{StateReader, StateWriter};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BankScheme {
    Single4K,
    F8,
    F6,
    F4,
}

pub struct AtariCartridge {
    rom: Vec<u8>,
    scheme: BankScheme,
    bank: usize,
}

impl AtariCartridge {
    pub fn empty() -> Self {
        Self {
            rom: vec![0; 0x1000],
            scheme: BankScheme::Single4K,
            bank: 0,
        }
    }

    pub fn from_bytes(data: &[u8]) -> Self {
        if data.is_empty() {
            return Self::empty();
        }
        let (scheme, default_bank) = match data.len() {
            0..=4096 => (BankScheme::Single4K, 0),
            4097..=8192 => (BankScheme::F8, 1),
            8193..=16384 => (BankScheme::F6, 3),
            _ => (BankScheme::F4, 7),
        };
        Self {
            rom: data.to_vec(),
            scheme,
            bank: default_bank,
        }
    }

    fn trigger_hotspot(&mut self, offset: usize) {
        match self.scheme {
            BankScheme::Single4K => {}
            BankScheme::F8 => {
                if offset == 0xFF8 {
                    self.bank = 0;
                } else if offset == 0xFF9 {
                    self.bank = 1;
                }
            }
            BankScheme::F6 => {
                if (0xFF6..=0xFF9).contains(&offset) {
                    self.bank = offset - 0xFF6;
                }
            }
            BankScheme::F4 => {
                if (0xFF4..=0xFFB).contains(&offset) {
                    self.bank = offset - 0xFF4;
                }
            }
        }
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        let offset = (addr & 0x0FFF) as usize;
        self.trigger_hotspot(offset);
        self.peek(addr)
    }

    pub fn peek(&self, addr: u16) -> u8 {
        if self.rom.is_empty() {
            return 0;
        }
        let offset = (addr & 0x0FFF) as usize;
        let idx = (self.bank * 0x1000 + offset) % self.rom.len();
        self.rom[idx]
    }

    pub fn write(&mut self, addr: u16, _val: u8) {
        let offset = (addr & 0x0FFF) as usize;
        self.trigger_hotspot(offset);
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.bank = r.read_usize()?;
        Some(())
    }
}
