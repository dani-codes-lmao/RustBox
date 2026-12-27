use crate::state_codec::{StateReader, StateWriter};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BankScheme {
    Standard2K,
    Standard4K,
    F8,
    F6,
    F4,
}

pub struct AtariCartridge {
    rom: Vec<u8>,
    scheme: BankScheme,
    current_bank: usize,
}

impl AtariCartridge {
    pub fn empty() -> Self {
        Self {
            rom: vec![0; 0x1000],
            scheme: BankScheme::Standard4K,
            current_bank: 0,
        }
    }

    pub fn from_bytes(data: &[u8]) -> Self {
        if data.is_empty() {
            return Self::empty();
        }
        let len = data.len();
        let (scheme, initial_bank) = if len <= 2048 {
            (BankScheme::Standard2K, 0)
        } else if len <= 4096 {
            (BankScheme::Standard4K, 0)
        } else if len <= 8192 {
            (BankScheme::F8, 1)
        } else if len <= 16384 {
            (BankScheme::F6, 3)
        } else {
            (BankScheme::F4, 7)
        };

        Self {
            rom: data.to_vec(),
            scheme,
            current_bank: initial_bank,
        }
    }

    fn update_bank(&mut self, offset: u16) {
        match self.scheme {
            BankScheme::Standard2K | BankScheme::Standard4K => {}
            BankScheme::F8 => match offset {
                0x0FF8 => self.current_bank = 0,
                0x0FF9 => self.current_bank = 1,
                _ => {}
            },
            BankScheme::F6 => match offset {
                0x0FF6 => self.current_bank = 0,
                0x0FF7 => self.current_bank = 1,
                0x0FF8 => self.current_bank = 2,
                0x0FF9 => self.current_bank = 3,
                _ => {}
            },
            BankScheme::F4 => match offset {
                0x0FF4..=0x0FFB => self.current_bank = (offset - 0x0FF4) as usize,
                _ => {}
            },
        }
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        let offset = addr & 0x0FFF;
        self.update_bank(offset);

        let idx = match self.scheme {
            BankScheme::Standard2K => (offset & 0x07FF) as usize,
            BankScheme::Standard4K => offset as usize,
            BankScheme::F8 | BankScheme::F6 | BankScheme::F4 => {
                self.current_bank * 0x1000 + (offset as usize)
            }
        };

        self.rom.get(idx).copied().unwrap_or(0)
    }

    pub fn write(&mut self, addr: u16) {
        let offset = addr & 0x0FFF;
        self.update_bank(offset);
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.current_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        let max_banks = match self.scheme {
            BankScheme::Standard2K | BankScheme::Standard4K => 1,
            BankScheme::F8 => 2,
            BankScheme::F6 => 4,
            BankScheme::F4 => 8,
        };
        self.current_bank = r.read_usize()? % max_banks;
        Some(())
    }
}
