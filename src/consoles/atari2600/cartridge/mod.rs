use crate::state_codec::{StateReader, StateWriter};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BankScheme {
    Rom2K,
    Rom4K,
    F8,
    F6,
    F4,
}

pub struct AtariCartridge {
    rom: Vec<u8>,
    scheme: BankScheme,
    bank: usize,
    boot_bank: usize,
}

impl Default for AtariCartridge {
    fn default() -> Self {
        Self::new()
    }
}

impl AtariCartridge {
    pub fn new() -> Self {
        Self {
            rom: vec![0; 4096],
            scheme: BankScheme::Rom4K,
            bank: 0,
            boot_bank: 0,
        }
    }

    fn detect_boot_bank(rom: &[u8], num_banks: usize) -> usize {
        for b in (0..num_banks).rev() {
            let base = b * 4096;
            let vec_lo = rom[base + 0x0FFC] as u16;
            let vec_hi = rom[base + 0x0FFD] as u16;
            let reset_pc = (vec_hi << 8) | vec_lo;
            if (reset_pc & 0x1000) != 0 {
                let entry_off = (reset_pc & 0x0FFF) as usize;
                let first_op = rom[base + entry_off];
                if matches!(first_op, 0x78 | 0xD8 | 0xA2 | 0xA9 | 0x4C | 0x20) {
                    return b;
                }
            }
        }
        for b in (0..num_banks).rev() {
            let base = b * 4096;
            let vec_hi = rom[base + 0x0FFD];
            if (vec_hi & 0x10) != 0 {
                return b;
            }
        }
        num_banks.saturating_sub(1)
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        if data.is_empty() {
            self.rom = vec![0; 4096];
            self.scheme = BankScheme::Rom4K;
            self.boot_bank = 0;
            self.bank = 0;
            return;
        }

        let len = data.len();
        if len <= 2048 {
            let mut buf = vec![0u8; 2048];
            buf[..len].copy_from_slice(data);
            self.rom = buf;
            self.scheme = BankScheme::Rom2K;
            self.boot_bank = 0;
        } else if len <= 4096 {
            let mut buf = vec![0u8; 4096];
            buf[..len].copy_from_slice(data);
            self.rom = buf;
            self.scheme = BankScheme::Rom4K;
            self.boot_bank = 0;
        } else if len <= 8192 {
            let mut buf = vec![0u8; 8192];
            buf[..len].copy_from_slice(data);
            self.rom = buf;
            self.scheme = BankScheme::F8;
            self.boot_bank = Self::detect_boot_bank(&self.rom, 2);
        } else if len <= 16384 {
            let mut buf = vec![0u8; 16384];
            buf[..len].copy_from_slice(data);
            self.rom = buf;
            self.scheme = BankScheme::F6;
            self.boot_bank = Self::detect_boot_bank(&self.rom, 4);
        } else {
            let mut buf = vec![0u8; 32768];
            let copy_len = len.min(32768);
            buf[..copy_len].copy_from_slice(&data[..copy_len]);
            self.rom = buf;
            self.scheme = BankScheme::F4;
            self.boot_bank = Self::detect_boot_bank(&self.rom, 8);
        }
        self.bank = self.boot_bank;
    }

    pub fn reset(&mut self) {
        self.bank = self.boot_bank;
    }

    #[inline]
    fn check_hotspot(&mut self, addr: u16) {
        let masked = addr & 0x1FFF;
        match self.scheme {
            BankScheme::Rom2K | BankScheme::Rom4K => {}
            BankScheme::F8 => match masked {
                0x1FF8 => self.bank = 0,
                0x1FF9 => self.bank = 1,
                _ => {}
            },
            BankScheme::F6 => {
                if (0x1FF6..=0x1FF9).contains(&masked) {
                    self.bank = (masked - 0x1FF6) as usize;
                }
            }
            BankScheme::F4 => {
                if (0x1FF4..=0x1FFB).contains(&masked) {
                    self.bank = (masked - 0x1FF4) as usize;
                }
            }
        }
    }

    pub fn read(&mut self, addr: u16) -> u8 {
        self.check_hotspot(addr);
        let offset = (addr & 0x0FFF) as usize;
        match self.scheme {
            BankScheme::Rom2K => self.rom[offset & 0x07FF],
            BankScheme::Rom4K => self.rom[offset],
            BankScheme::F8 | BankScheme::F6 | BankScheme::F4 => {
                let idx = self.bank * 4096 + offset;
                self.rom.get(idx).copied().unwrap_or(0)
            }
        }
    }

    pub fn peek(&self, addr: u16) -> u8 {
        let offset = (addr & 0x0FFF) as usize;
        match self.scheme {
            BankScheme::Rom2K => self.rom[offset & 0x07FF],
            BankScheme::Rom4K => self.rom[offset],
            BankScheme::F8 | BankScheme::F6 | BankScheme::F4 => {
                let idx = self.bank * 4096 + offset;
                self.rom.get(idx).copied().unwrap_or(0)
            }
        }
    }

    pub fn write(&mut self, addr: u16, _val: u8) {
        self.check_hotspot(addr);
    }

    pub fn save_state(&self, w: &mut StateWriter) {
        w.write_usize(self.bank);
    }

    pub fn load_state(&mut self, r: &mut StateReader<'_>) -> bool {
        let Some(bank) = r.read_usize() else {
            return false;
        };
        let max_banks = match self.scheme {
            BankScheme::Rom2K | BankScheme::Rom4K => 1,
            BankScheme::F8 => 2,
            BankScheme::F6 => 4,
            BankScheme::F4 => 8,
        };
        if bank >= max_banks {
            return false;
        }
        self.bank = bank;
        true
    }
}
