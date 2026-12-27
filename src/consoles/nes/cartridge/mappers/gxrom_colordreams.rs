use crate::state_codec::{StateReader, StateWriter};

pub struct GxromState {
    prg_banks_32k: usize,
    chr_banks: usize,
    prg_bank: usize,
    chr_bank: usize,
}

impl GxromState {
    pub fn new(prg_banks_16k: usize, chr_banks: usize) -> Self {
        Self {
            prg_banks_32k: (prg_banks_16k / 2).max(1),
            chr_banks: chr_banks.max(1),
            prg_bank: 0,
            chr_bank: 0,
        }
    }

    pub fn write_prg(&mut self, _addr: u16, val: u8) {
        self.chr_bank = ((val & 0x03) as usize) % self.chr_banks;
        self.prg_bank = (((val >> 4) & 0x03) as usize) % self.prg_banks_32k;
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        self.prg_bank * 0x8000 + ((addr.saturating_sub(0x8000)) as usize)
    }

    pub fn map_chr(&self, addr: u16) -> usize {
        self.chr_bank * 0x2000 + ((addr & 0x1FFF) as usize)
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.prg_bank);
        w.write_usize(self.chr_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.prg_bank = r.read_usize()? % self.prg_banks_32k;
        self.chr_bank = r.read_usize()? % self.chr_banks;
        Some(())
    }
}

pub struct ColorDreamsState {
    prg_banks_32k: usize,
    chr_banks: usize,
    prg_bank: usize,
    chr_bank: usize,
}

impl ColorDreamsState {
    pub fn new(prg_banks_16k: usize, chr_banks: usize) -> Self {
        Self {
            prg_banks_32k: (prg_banks_16k / 2).max(1),
            chr_banks: chr_banks.max(1),
            prg_bank: 0,
            chr_bank: 0,
        }
    }

    pub fn write_prg(&mut self, _addr: u16, val: u8) {
        self.prg_bank = ((val & 0x03) as usize) % self.prg_banks_32k;
        self.chr_bank = (((val >> 4) & 0x0F) as usize) % self.chr_banks;
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        self.prg_bank * 0x8000 + ((addr.saturating_sub(0x8000)) as usize)
    }

    pub fn map_chr(&self, addr: u16) -> usize {
        self.chr_bank * 0x2000 + ((addr & 0x1FFF) as usize)
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.prg_bank);
        w.write_usize(self.chr_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.prg_bank = r.read_usize()? % self.prg_banks_32k;
        self.chr_bank = r.read_usize()? % self.chr_banks;
        Some(())
    }
}
