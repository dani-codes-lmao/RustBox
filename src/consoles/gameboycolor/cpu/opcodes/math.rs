use super::super::super::memory::CgbMemoryBus;
use super::super::CgbCpu;

impl CgbCpu {
    pub fn exec_math(&mut self, bus: &mut CgbMemoryBus, op: u8) -> Option<u32> {
        let cycles = match op {
            // 16-bit INC / DEC
            0x03 => { self.regs.set_bc(self.regs.bc().wrapping_add(1)); 8 }
            0x13 => { self.regs.set_de(self.regs.de().wrapping_add(1)); 8 }
            0x23 => { self.regs.set_hl(self.regs.hl().wrapping_add(1)); 8 }
            0x33 => { self.regs.sp = self.regs.sp.wrapping_add(1); 8 }

            0x0B => { self.regs.set_bc(self.regs.bc().wrapping_sub(1)); 8 }
            0x1B => { self.regs.set_de(self.regs.de().wrapping_sub(1)); 8 }
            0x2B => { self.regs.set_hl(self.regs.hl().wrapping_sub(1)); 8 }
            0x3B => { self.regs.sp = self.regs.sp.wrapping_sub(1); 8 }

            // ADD HL, r16
            0x09 | 0x19 | 0x29 | 0x39 => {
                let rhs = match op {
                    0x09 => self.regs.bc(),
                    0x19 => self.regs.de(),
                    0x29 => self.regs.hl(),
                    _ => self.regs.sp,
                };
                let hl = self.regs.hl();
                let (res, cy) = hl.overflowing_add(rhs);
                let h = ((hl & 0x0FFF) + (rhs & 0x0FFF)) > 0x0FFF;
                self.regs.set_hl(res);
                self.regs.set_flags(self.regs.z(), false, h, cy);
                8
            }

            // 8-bit INC / DEC
            0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x34 | 0x3C => {
                let r = (op >> 3) & 7;
                let v = self.regs.get_r8(bus, r);
                let res = v.wrapping_add(1);
                self.regs.set_r8(bus, r, res);
                self.regs.set_flags(res == 0, false, (v & 0x0F) == 0x0F, self.regs.c_flag());
                if r == 6 { 12 } else { 4 }
            }
            0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x35 | 0x3D => {
                let r = (op >> 3) & 7;
                let v = self.regs.get_r8(bus, r);
                let res = v.wrapping_sub(1);
                self.regs.set_r8(bus, r, res);
                self.regs.set_flags(res == 0, true, (v & 0x0F) == 0x00, self.regs.c_flag());
                if r == 6 { 12 } else { 4 }
            }

            // Accumulator rotates & flag helpers
            0x07 => {
                let c = (self.regs.a >> 7) & 1;
                self.regs.a = (self.regs.a << 1) | c;
                self.regs.set_flags(false, false, false, c != 0);
                4
            }
            0x0F => {
                let c = self.regs.a & 1;
                self.regs.a = (self.regs.a >> 1) | (c << 7);
                self.regs.set_flags(false, false, false, c != 0);
                4
            }
            0x17 => {
                let old_c = self.regs.c_flag() as u8;
                let c = (self.regs.a >> 7) & 1;
                self.regs.a = (self.regs.a << 1) | old_c;
                self.regs.set_flags(false, false, false, c != 0);
                4
            }
            0x1F => {
                let old_c = self.regs.c_flag() as u8;
                let c = self.regs.a & 1;
                self.regs.a = (self.regs.a >> 1) | (old_c << 7);
                self.regs.set_flags(false, false, false, c != 0);
                4
            }
            0x27 => {
                let mut adj = 0u8;
                let mut cy = self.regs.c_flag();
                if !self.regs.n() {
                    if self.regs.h_flag() || (self.regs.a & 0x0F) > 0x09 { adj |= 0x06; }
                    if cy || self.regs.a > 0x99 { adj |= 0x60; cy = true; }
                    self.regs.a = self.regs.a.wrapping_add(adj);
                } else {
                    if self.regs.h_flag() { adj |= 0x06; }
                    if cy { adj |= 0x60; }
                    self.regs.a = self.regs.a.wrapping_sub(adj);
                }
                self.regs.set_flags(self.regs.a == 0, self.regs.n(), false, cy);
                4
            }
            0x2F => {
                self.regs.a = !self.regs.a;
                self.regs.set_flags(self.regs.z(), true, true, self.regs.c_flag());
                4
            }
            0x37 => {
                self.regs.set_flags(self.regs.z(), false, false, true);
                4
            }
            0x3F => {
                self.regs.set_flags(self.regs.z(), false, false, !self.regs.c_flag());
                4
            }

            _ => return None,
        };
        Some(cycles)
    }
}
