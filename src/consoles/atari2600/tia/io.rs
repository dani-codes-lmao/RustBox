use crate::consoles::atari2600::tia::registers::TiaRegisters;
use crate::consoles::atari2600::tia::Tia;

impl Tia {
    #[inline]
    pub(super) fn strobe_x(&self) -> i32 {
        let vis = (self.color_clock as i32) - 68;
        if vis < 0 {
            3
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
            0x08 | 0x09 => {
                // INPT0 / INPT1: Paddle RC capacitor threshold (bit 7 = 1 once charged)
                if (self.regs.vblank & 0x80) == 0 && self.paddle_charge >= self.paddle_threshold {
                    0x80
                } else {
                    0x00
                }
            }
            0x0A | 0x0B => 0x80,
            0x0C => {
                if self.fire_p0 {
                    0x00
                } else {
                    0x80
                }
            }
            0x0D => 0x80,
            _ => 0x00,
        }
    }

    pub fn peek(&self, reg: u16) -> u8 {
        self.read(reg)
    }

    pub fn write(&mut self, reg: u16, val: u8) {
        match reg & 0x3F {
            0x00 => {
                let prev_vsync = (self.regs.vsync & 0x02) != 0;
                let next_vsync = (val & 0x02) != 0;
                self.regs.vsync = val;
                if !prev_vsync && next_vsync && self.scanline > 200 {
                    self.is_pal = self.scanline > 285;
                    self.scanline = 0;
                    self.frame_complete = true;
                }
            }
            0x01 => {
                self.regs.vblank = val;
                if (val & 0x80) != 0 {
                    // Bit 7 dumps paddle capacitors to ground
                    self.paddle_charge = 0;
                }
            }
            0x02 => self.wsync_halt = true,
            0x03 => {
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
                self.regs.grp0 = val;
                self.regs.grp1_old = self.regs.grp1;
            }
            0x1C => {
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
                self.pos_p0 = Self::apply_hm(self.pos_p0, self.regs.hmp0);
                self.pos_p1 = Self::apply_hm(self.pos_p1, self.regs.hmp1);
                self.pos_m0 = Self::apply_hm(self.pos_m0, self.regs.hmm0);
                self.pos_m1 = Self::apply_hm(self.pos_m1, self.regs.hmm1);
                self.pos_bl = Self::apply_hm(self.pos_bl, self.regs.hmbl);
            }
            0x2B => {
                self.regs.hmp0 = 0;
                self.regs.hmp1 = 0;
                self.regs.hmm0 = 0;
                self.regs.hmm1 = 0;
                self.regs.hmbl = 0;
            }
            0x2C => {
                self.regs.collisions = [0; 8];
            }
            _ => {}
        }
    }
}
