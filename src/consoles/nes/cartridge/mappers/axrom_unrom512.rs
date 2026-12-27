use super::Mirroring;
use crate::state_codec::{StateReader, StateWriter};

pub struct AxromState {
    prg_banks_32k: usize,
    prg_bank: usize,
}

impl AxromState {
    pub fn new(prg_banks_16k: usize) -> Self {
        Self {
            prg_banks_32k: (prg_banks_16k / 2).max(1),
            prg_bank: 0,
        }
    }

    pub fn write_prg(&mut self, _addr: u16, val: u8, mirroring: &mut Mirroring) {
        self.prg_bank = ((val & 0x07) as usize) % self.prg_banks_32k;
        if (val & 0x10) != 0 {
            *mirroring = Mirroring::SingleScreenUpper;
        } else {
            *mirroring = Mirroring::SingleScreenLower;
        }
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        self.prg_bank * 0x8000 + ((addr.saturating_sub(0x8000)) as usize)
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.prg_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.prg_bank = r.read_usize()? % self.prg_banks_32k;
        Some(())
    }
}

pub struct Unrom512State {
    prg_banks: usize,
    prg_bank: usize,
    chr_bank: usize,
    one_screen_capable: bool,
}

impl Unrom512State {
    pub fn new(prg_banks: usize, initial_mirroring: Mirroring) -> Self {
        Self {
            prg_banks: prg_banks.max(1),
            prg_bank: 0,
            chr_bank: 0,
            one_screen_capable: initial_mirroring == Mirroring::FourScreen,
        }
    }

    pub fn write_prg(&mut self, _addr: u16, val: u8, mirroring: &mut Mirroring) {
        self.prg_bank = ((val & 0x1F) as usize) % self.prg_banks;
        self.chr_bank = ((val >> 5) & 0x03) as usize;
        if self.one_screen_capable {
            if (val & 0x80) != 0 {
                *mirroring = Mirroring::SingleScreenUpper;
            } else {
                *mirroring = Mirroring::SingleScreenLower;
            }
        }
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        let offset = (addr.saturating_sub(0x8000)) as usize;
        if addr < 0xC000 {
            self.prg_bank * 0x4000 + (offset & 0x3FFF)
        } else {
            (self.prg_banks - 1) * 0x4000 + (offset & 0x3FFF)
        }
    }

    pub fn map_chr(&self, addr: u16) -> usize {
        self.chr_bank * 0x2000 + ((addr & 0x1FFF) as usize)
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.prg_bank);
        w.write_usize(self.chr_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.prg_bank = r.read_usize()? % self.prg_banks;
        self.chr_bank = r.read_usize()? & 0x03;
        Some(())
    }
}
