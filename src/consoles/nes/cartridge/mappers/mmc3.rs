use super::Mirroring;
use crate::state_codec::{StateReader, StateWriter};

pub struct Mmc3State {
    prg_banks_8k: usize,
    chr_banks_1k: usize,
    bank_select: u8,
    regs: [u8; 8],
    irq_latch: u8,
    irq_counter: u8,
    irq_reload: bool,
    irq_enabled: bool,
    irq_pending: bool,
}

impl Mmc3State {
    pub fn new(prg_banks_16k: usize, chr_banks_8k: usize) -> Self {
        Self {
            prg_banks_8k: (prg_banks_16k * 2).max(2),
            chr_banks_1k: chr_banks_8k * 8,
            bank_select: 0,
            regs: [0; 8],
            irq_latch: 0,
            irq_counter: 0,
            irq_reload: false,
            irq_enabled: false,
            irq_pending: false,
        }
    }

    pub fn write_prg(&mut self, addr: u16, val: u8, mirroring: &mut Mirroring) {
        let even = (addr & 1) == 0;
        match addr {
            0x8000..=0x9FFF => {
                if even {
                    self.bank_select = val;
                } else {
                    let target = (self.bank_select & 0x07) as usize;
                    self.regs[target] = val;
                }
            }
            0xA000..=0xBFFF => {
                if even && *mirroring != Mirroring::FourScreen {
                    *mirroring = if (val & 0x01) != 0 {
                        Mirroring::Horizontal
                    } else {
                        Mirroring::Vertical
                    };
                }
            }
            0xC000..=0xDFFF => {
                if even {
                    self.irq_latch = val;
                } else {
                    self.irq_reload = true;
                }
            }
            0xE000..=0xFFFF => {
                if even {
                    self.irq_enabled = false;
                    self.irq_pending = false;
                } else {
                    self.irq_enabled = true;
                }
            }
            _ => {}
        }
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        let prg_mode = (self.bank_select & 0x40) != 0;
        let last = self.prg_banks_8k - 1;
        let second_last = self.prg_banks_8k - 2;
        let r6 = (self.regs[6] as usize) % self.prg_banks_8k;
        let r7 = (self.regs[7] as usize) % self.prg_banks_8k;

        let bank = match addr {
            0x8000..=0x9FFF => {
                if prg_mode {
                    second_last
                } else {
                    r6
                }
            }
            0xA000..=0xBFFF => r7,
            0xC000..=0xDFFF => {
                if prg_mode {
                    r6
                } else {
                    second_last
                }
            }
            _ => last,
        };

        bank * 0x2000 + ((addr & 0x1FFF) as usize)
    }

    pub fn map_chr(&self, addr: u16) -> usize {
        let offset = (addr & 0x1FFF) as usize;
        if self.chr_banks_1k == 0 {
            return offset;
        }

        let chr_a12_inv = (self.bank_select & 0x80) != 0;
        let slot = (addr >> 10) & 0x07;
        let r0 = (self.regs[0] & !1) as usize;
        let r1 = (self.regs[1] & !1) as usize;

        let bank_1k = if !chr_a12_inv {
            match slot {
                0 => r0,
                1 => r0 + 1,
                2 => r1,
                3 => r1 + 1,
                4 => self.regs[2] as usize,
                5 => self.regs[3] as usize,
                6 => self.regs[4] as usize,
                _ => self.regs[5] as usize,
            }
        } else {
            match slot {
                0 => self.regs[2] as usize,
                1 => self.regs[3] as usize,
                2 => self.regs[4] as usize,
                3 => self.regs[5] as usize,
                4 => r0,
                5 => r0 + 1,
                6 => r1,
                _ => r1 + 1,
            }
        };

        (bank_1k % self.chr_banks_1k) * 0x0400 + ((addr & 0x03FF) as usize)
    }

    pub fn clock_scanline(&mut self) {
        if self.irq_counter == 0 || self.irq_reload {
            self.irq_counter = self.irq_latch;
            self.irq_reload = false;
        } else {
            self.irq_counter -= 1;
        }

        if self.irq_counter == 0 && self.irq_enabled {
            self.irq_pending = true;
        }
    }

    pub fn poll_irq(&mut self) -> bool {
        let active = self.irq_pending;
        self.irq_pending = false;
        active
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.bank_select);
        w.write_bytes(&self.regs);
        w.write_u8(self.irq_latch);
        w.write_u8(self.irq_counter);
        w.write_bool(self.irq_reload);
        w.write_bool(self.irq_enabled);
        w.write_bool(self.irq_pending);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.bank_select = r.read_u8()?;
        r.read_bytes_into(&mut self.regs)?;
        self.irq_latch = r.read_u8()?;
        self.irq_counter = r.read_u8()?;
        self.irq_reload = r.read_bool()?;
        self.irq_enabled = r.read_bool()?;
        self.irq_pending = r.read_bool()?;
        Some(())
    }
}
