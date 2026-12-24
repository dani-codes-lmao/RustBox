use super::super::super::memory::MemoryBus;
use super::super::registers::{FLAG_C, FLAG_H, FLAG_N, FLAG_Z};
use super::super::Cpu;

impl Cpu {
    pub(super) fn exec_math(&mut self, bus: &mut MemoryBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0x03 => { self.regs.set_bc(self.regs.bc().wrapping_add(1)); 8 }
            0x13 => { self.regs.set_de(self.regs.de().wrapping_add(1)); 8 }
            0x23 => { self.regs.set_hl(self.regs.hl().wrapping_add(1)); 8 }
            0x33 => { self.regs.sp = self.regs.sp.wrapping_add(1); 8 }
            0x0B => { self.regs.set_bc(self.regs.bc().wrapping_sub(1)); 8 }
            0x1B => { self.regs.set_de(self.regs.de().wrapping_sub(1)); 8 }
            0x2B => { self.regs.set_hl(self.regs.hl().wrapping_sub(1)); 8 }
            0x3B => { self.regs.sp = self.regs.sp.wrapping_sub(1); 8 }

            0x09 | 0x19 | 0x29 | 0x39 => {
                let rhs = match op {
                    0x09 => self.regs.bc(),
                    0x19 => self.regs.de(),
                    0x29 => self.regs.hl(),
                    _ => self.regs.sp,
                };
                let hl = self.regs.hl();
                let (res, carry) = hl.overflowing_add(rhs);
                self.regs.set_flag(FLAG_N, false);
                self.regs.set_flag(FLAG_H, ((hl & 0x0FFF) + (rhs & 0x0FFF)) > 0x0FFF);
                self.regs.set_flag(FLAG_C, carry);
                self.regs.set_hl(res);
                8
            }

            0x04 | 0x0C | 0x14 | 0x1C | 0x24 | 0x2C | 0x34 | 0x3C => {
                let r = (op >> 3) & 0x07;
                let v = self.regs.get_r8(r, bus);
                let res = v.wrapping_add(1);
                self.regs.set_flag(FLAG_Z, res == 0);
                self.regs.set_flag(FLAG_N, false);
                self.regs.set_flag(FLAG_H, (v & 0x0F) == 0x0F);
                self.regs.set_r8(r, res, bus);
                if r == 6 { 12 } else { 4 }
            }
            0x05 | 0x0D | 0x15 | 0x1D | 0x25 | 0x2D | 0x35 | 0x3D => {
                let r = (op >> 3) & 0x07;
                let v = self.regs.get_r8(r, bus);
                let res = v.wrapping_sub(1);
                self.regs.set_flag(FLAG_Z, res == 0);
                self.regs.set_flag(FLAG_N, true);
                self.regs.set_flag(FLAG_H, (v & 0x0F) == 0x00);
                self.regs.set_r8(r, res, bus);
                if r == 6 { 12 } else { 4 }
            }

            0x07 => {
                let c = (self.regs.a >> 7) & 1;
                self.regs.a = (self.regs.a << 1) | c;
                self.regs.f = if c != 0 { FLAG_C } else { 0 };
                4
            }
            0x0F => {
                let c = self.regs.a & 1;
                self.regs.a = (self.regs.a >> 1) | (c << 7);
                self.regs.f = if c != 0 { FLAG_C } else { 0 };
                4
            }
            0x17 => {
                let old_c = self.regs.flag(FLAG_C) as u8;
                let new_c = (self.regs.a >> 7) & 1;
                self.regs.a = (self.regs.a << 1) | old_c;
                self.regs.f = if new_c != 0 { FLAG_C } else { 0 };
                4
            }
            0x1F => {
                let old_c = self.regs.flag(FLAG_C) as u8;
                let new_c = self.regs.a & 1;
                self.regs.a = (self.regs.a >> 1) | (old_c << 7);
                self.regs.f = if new_c != 0 { FLAG_C } else { 0 };
                4
            }
            0x27 => {
                let mut a = self.regs.a;
                let mut adj = 0u8;
                if self.regs.flag(FLAG_H) || (!self.regs.flag(FLAG_N) && (a & 0x0F) > 9) { adj |= 0x06; }
                if self.regs.flag(FLAG_C) || (!self.regs.flag(FLAG_N) && a > 0x99) {
                    adj |= 0x60;
                    self.regs.set_flag(FLAG_C, true);
                }
                a = if self.regs.flag(FLAG_N) { a.wrapping_sub(adj) } else { a.wrapping_add(adj) };
                self.regs.a = a;
                self.regs.set_flag(FLAG_Z, a == 0);
                self.regs.set_flag(FLAG_H, false);
                4
            }
            0x2F => { self.regs.a = !self.regs.a; self.regs.set_flag(FLAG_N, true); self.regs.set_flag(FLAG_H, true); 4 }
            0x37 => { self.regs.set_flag(FLAG_N, false); self.regs.set_flag(FLAG_H, false); self.regs.set_flag(FLAG_C, true); 4 }
            0x3F => {
                let c = !self.regs.flag(FLAG_C);
                self.regs.set_flag(FLAG_N, false);
                self.regs.set_flag(FLAG_H, false);
                self.regs.set_flag(FLAG_C, c);
                4
            }
            _ => return None,
        };
        Some(cycles)
    }
}
