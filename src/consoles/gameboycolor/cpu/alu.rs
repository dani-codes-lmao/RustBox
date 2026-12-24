use super::CgbCpu;

impl CgbCpu {
    pub fn alu_add(&mut self, val: u8, carry: bool) {
        let c = if carry && self.regs.c_flag() { 1u8 } else { 0 };
        let res = self.regs.a.wrapping_add(val).wrapping_add(c);
        let h = ((self.regs.a & 0x0F) + (val & 0x0F) + c) > 0x0F;
        let cy = (self.regs.a as u16) + (val as u16) + (c as u16) > 0xFF;
        self.regs.a = res;
        self.regs.set_flags(res == 0, false, h, cy);
    }

    pub fn alu_sub(&mut self, val: u8, carry: bool, write_back: bool) {
        let c = if carry && self.regs.c_flag() { 1u8 } else { 0 };
        let res = self.regs.a.wrapping_sub(val).wrapping_sub(c);
        let h = (self.regs.a & 0x0F) < ((val & 0x0F) + c);
        let cy = (self.regs.a as u16) < ((val as u16) + (c as u16));
        if write_back {
            self.regs.a = res;
        }
        self.regs.set_flags(res == 0, true, h, cy);
    }

    pub fn exec_alu_op(&mut self, op_type: u8, val: u8) {
        match op_type {
            0 => self.alu_add(val, false),
            1 => self.alu_add(val, true),
            2 => self.alu_sub(val, false, true),
            3 => self.alu_sub(val, true, true),
            4 => {
                self.regs.a &= val;
                self.regs.set_flags(self.regs.a == 0, false, true, false);
            }
            5 => {
                self.regs.a ^= val;
                self.regs.set_flags(self.regs.a == 0, false, false, false);
            }
            6 => {
                self.regs.a |= val;
                self.regs.set_flags(self.regs.a == 0, false, false, false);
            }
            7 => self.alu_sub(val, false, false),
            _ => {}
        }
    }
}
