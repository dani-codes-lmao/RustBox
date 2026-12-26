use super::Mirroring;
use crate::state_codec::{StateReader, StateWriter};

pub struct Mmc1State {
    prg_banks: usize,
    chr_banks: usize,
    shift_reg: u8,
    shift_count: u8,
    control: u8,
    chr_bank_0: u8,
    chr_bank_1: u8,
    prg_bank: u8,
}

impl Mmc1State {
    pub fn new(prg_banks: usize, chr_banks: usize) -> Self {
        Self {
            prg_banks: prg_banks.max(1),
            chr_banks,
            shift_reg: 0x10,
            shift_count: 0,
            control: 0x0C,
            chr_bank_0: 0,
            chr_bank_1: 0,
            prg_bank: 0,
        }
    }

    pub fn write_prg(&mut self, addr: u16, val: u8, mirroring: &mut Mirroring) {
        if (val & 0x80) != 0 {
            self.shift_reg = 0x10;
            self.shift_count = 0;
            self.control |= 0x0C;
            return;
        }

        let bit = val & 0x01;
        self.shift_reg = (self.shift_reg >> 1) | (bit << 4);
        self.shift_count += 1;

        if self.shift_count == 5 {
            let reg_val = self.shift_reg & 0x1F;
            match addr {
                0x8000..=0x9FFF => {
                    self.control = reg_val;
                    *mirroring = match reg_val & 0x03 {
                        0 => Mirroring::SingleScreenLower,
                        1 => Mirroring::SingleScreenUpper,
                        2 => Mirroring::Vertical,
                        _ => Mirroring::Horizontal,
                    };
                }
                0xA000..=0xBFFF => self.chr_bank_0 = reg_val,
                0xC000..=0xDFFF => self.chr_bank_1 = reg_val,
                0xE000..=0xFFFF => self.prg_bank = reg_val & 0x0F,
                _ => {}
            }
            self.shift_reg = 0x10;
            self.shift_count = 0;
        }
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        let mode = (self.control >> 2) & 0x03;
        let bank = (self.prg_bank as usize) % self.prg_banks;
        let last_bank = self.prg_banks - 1;
        let offset = (addr.saturating_sub(0x8000)) as usize;

        match mode {
            0 | 1 => {
                let bank32 = (bank & !1) * 0x4000;
                bank32 + (offset & 0x7FFF)
            }
            2 => {
                if addr < 0xC000 {
                    offset & 0x3FFF
                } else {
                    bank * 0x4000 + (offset & 0x3FFF)
                }
            }
            _ => {
                if addr < 0xC000 {
                    bank * 0x4000 + (offset & 0x3FFF)
                } else {
                    last_bank * 0x4000 + (offset & 0x3FFF)
                }
            }
        }
    }

    pub fn map_chr(&self, addr: u16) -> usize {
        let offset = (addr & 0x1FFF) as usize;
        if self.chr_banks == 0 {
            return offset;
        }
        let mode_4kb = (self.control & 0x10) != 0;
        if mode_4kb {
            if addr < 0x1000 {
                (self.chr_bank_0 as usize) * 0x1000 + (offset & 0x0FFF)
            } else {
                (self.chr_bank_1 as usize) * 0x1000 + (offset & 0x0FFF)
            }
        } else {
            ((self.chr_bank_0 & !1) as usize) * 0x1000 + offset
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.shift_reg);
        w.write_u8(self.shift_count);
        w.write_u8(self.control);
        w.write_u8(self.chr_bank_0);
        w.write_u8(self.chr_bank_1);
        w.write_u8(self.prg_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.shift_reg = r.read_u8()?;
        self.shift_count = r.read_u8()?;
        self.control = r.read_u8()?;
        self.chr_bank_0 = r.read_u8()?;
        self.chr_bank_1 = r.read_u8()?;
        self.prg_bank = r.read_u8()?;
        Some(())
    }
}
