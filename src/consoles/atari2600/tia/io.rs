use crate::consoles::atari2600::tia::registers::TiaRegisters;
use crate::consoles::atari2600::tia::Tia;

impl Tia {
    #[inline]
    pub(super) fn strobe_x(&self) -> i32 {
        // 68 color clocks of HBLANK precede the 160 visible pixels; +5 accounts for reset latch delay
        let vis = (self.color_clock as i32) - 68;
        if vis < 0 {
            0
        } else {
            (vis + 5).rem_euclid(160)
        }
    }

    #[inline]
    pub(super) fn apply_hm(pos: i32, hm: i8) -> i32 {
        (pos - (hm as i32)).rem_euclid(160)
    }

    pub fn read(&self, reg: u16) -> u8 {
        match reg & 0x0F {
            0x00..=0x07 => self.regs.collisions[(reg & 0x07) as usize],
            0x08..=0x0B => 0x00, // Paddle inputs (unconnected/charged)
            0x0C => {
                // INPT4: P0 Fire button (active low in bit 7)
                if self.fire_p0 {
                    0x00
                } else {
                    0x80
                }
            }
            0x0D => 0x80, // INPT5: P1 Fire button (released)
            _ => 0x00,
        }
    }

    pub fn peek(&self, reg: u16) -> u8 {
        self.read(reg)
    }

    pub fn write(&mut self, reg: u16, val: u8) {
        match reg & 0x3F {
            0x00 => {
                // VSYNC: bit 1 transitions 0 -> 1 restart vertical beam at top of frame
                let prev_vsync = (self.regs.vsync & 0x02) != 0;
                let next_vsync = (val & 0x02) != 0;
                self.regs.vsync = val;
                if !prev_vsync && next_vsync && self.scanline > 100 {
                    self.scanline = 0;
                    self.frame_complete = true;
                }
            }
            0x01 => self.regs.vblank = val,
            0x02 => self.wsync_halt = true,
            0x03 => {
                // RSYNC: resets horizontal sync counter
                self.color_clock = 0;
            }
            0x04 => self.regs.nusiz0 = val,
            0x05 => self.regs.nusiz1 = val,
            0x06 => self.regs.colup0 = val,
            0x07 => self.regs.colup1 = val,
            0x08 => self.regs.colupf = val,
            0x09 => self.regs.colubk = val,
            0x0A => self.regs.ctrlpf = val,
            0x0B => self.regs.refp0 = (val & 0x08) != 0,
            0x0C => self.regs.refp1 = (val & 0x08) != 0,
            0x0D => self.regs.pf0 = val,
            0x0E => self.regs.pf1 = val,
            0x0F => self.regs.pf2 = val,
            0x10 => self.pos_p0 = self.strobe_x(),
            0x11 => self.pos_p1 = self.strobe_x(),
            0x12 => self.pos_m0 = self.strobe_x(),
            0x13 => self.pos_m1 = self.strobe_x(),
            0x14 => self.pos_bl = self.strobe_x(),
            0x15 => self.audio.write_audc(0, val),
            0x16 => self.audio.write_audc(1, val),
            0x17 => self.audio.write_audf(0, val),
            0x18 => self.audio.write_audf(1, val),
            0x19 => self.audio.write_audv(0, val),
            0x1A => self.audio.write_audv(1, val),
            0x1B => {
                // Writing GRP0 copies GRP1 -> GRP1_OLD
                self.regs.grp0 = val;
                self.regs.grp1_old = self.regs.grp1;
            }
            0x1C => {
                // Writing GRP1 copies GRP0 -> GRP0_OLD and ENABL -> ENABL_OLD
                self.regs.grp1 = val;
                self.regs.grp0_old = self.regs.grp0;
                self.regs.enabl_old = self.regs.enabl;
            }
            0x1D => self.regs.enam0 = (val & 0x02) != 0,
            0x1E => self.regs.enam1 = (val & 0x02) != 0,
            0x1F => self.regs.enabl = (val & 0x02) != 0,
            0x20 => self.regs.hmp0 = TiaRegisters::decode_hm(val),
            0x21 => self.regs.hmp1 = TiaRegisters::decode_hm(val),
            0x22 => self.regs.hmm0 = TiaRegisters::decode_hm(val),
            0x23 => self.regs.hmm1 = TiaRegisters::decode_hm(val),
            0x24 => self.regs.hmbl = TiaRegisters::decode_hm(val),
            0x25 => self.regs.vdelp0 = (val & 0x01) != 0,
            0x26 => self.regs.vdelp1 = (val & 0x01) != 0,
            0x27 => self.regs.vdelbl = (val & 0x01) != 0,
            0x28 => {
                self.regs.resmp0 = (val & 0x02) != 0;
                if self.regs.resmp0 {
                    self.pos_m0 = (self.pos_p0 + 4).rem_euclid(160);
                }
            }
            0x29 => {
                self.regs.resmp1 = (val & 0x02) != 0;
                if self.regs.resmp1 {
                    self.pos_m1 = (self.pos_p1 + 4).rem_euclid(160);
                }
            }
            0x2A => {
                // HMOVE: apply horizontal motion offsets
                self.pos_p0 = Self::apply_hm(self.pos_p0, self.regs.hmp0);
                self.pos_p1 = Self::apply_hm(self.pos_p1, self.regs.hmp1);
                self.pos_m0 = Self::apply_hm(self.pos_m0, self.regs.hmm0);
                self.pos_m1 = Self::apply_hm(self.pos_m1, self.regs.hmm1);
                self.pos_bl = Self::apply_hm(self.pos_bl, self.regs.hmbl);
            }
            0x2B => {
                // HMCLR: clear all horizontal motion registers
                self.regs.hmp0 = 0;
                self.regs.hmp1 = 0;
                self.regs.hmm0 = 0;
                self.regs.hmm1 = 0;
                self.regs.hmbl = 0;
            }
            0x2C => {
                // CXCLR: clear all collision latches
                self.regs.collisions = [0; 8];
            }
            _ => {}
        }
    }
}
