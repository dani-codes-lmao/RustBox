use crate::state_codec::{StateReader, StateWriter};

pub struct UxromState {
    prg_banks: usize,
    selected_bank: usize,
}

impl UxromState {
    pub fn new(prg_banks: usize) -> Self {
        Self {
            prg_banks: prg_banks.max(1),
            selected_bank: 0,
        }
    }

    pub fn write_prg(&mut self, _addr: u16, val: u8) {
        self.selected_bank = (val as usize) % self.prg_banks;
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        let offset = (addr.saturating_sub(0x8000)) as usize;
        if addr < 0xC000 {
            self.selected_bank * 0x4000 + (offset & 0x3FFF)
        } else {
            (self.prg_banks - 1) * 0x4000 + (offset & 0x3FFF)
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.selected_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.selected_bank = r.read_usize()? % self.prg_banks;
        Some(())
    }
}

pub struct CnromState {
    chr_banks: usize,
    chr_bank: usize,
}

impl CnromState {
    pub fn new(chr_banks: usize) -> Self {
        Self {
            chr_banks: chr_banks.max(1),
            chr_bank: 0,
        }
    }

    pub fn write_prg(&mut self, _addr: u16, val: u8) {
        self.chr_bank = (val as usize) % self.chr_banks;
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        (addr.saturating_sub(0x8000)) as usize
    }

    pub fn map_chr(&self, addr: u16) -> usize {
        self.chr_bank * 0x2000 + ((addr & 0x1FFF) as usize)
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.chr_bank);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.chr_bank = r.read_usize()? % self.chr_banks;
        Some(())
    }
}
