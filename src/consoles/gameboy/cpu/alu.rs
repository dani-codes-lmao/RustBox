use super::registers::{Registers, FLAG_C, FLAG_H, FLAG_N, FLAG_Z};

pub fn execute_alu(regs: &mut Registers, op: u8, val: u8) {
    match op {
        0 => {
            // ADD
            let (res, c) = regs.a.overflowing_add(val);
            regs.set_flag(FLAG_Z, res == 0);
            regs.set_flag(FLAG_N, false);
            regs.set_flag(FLAG_H, ((regs.a & 0x0F) + (val & 0x0F)) > 0x0F);
            regs.set_flag(FLAG_C, c);
            regs.a = res;
        }
        1 => {
            // ADC
            let carry = regs.flag(FLAG_C) as u8;
            let sum = (regs.a as u16) + (val as u16) + (carry as u16);
            let res = sum as u8;
            regs.set_flag(FLAG_Z, res == 0);
            regs.set_flag(FLAG_N, false);
            regs.set_flag(FLAG_H, ((regs.a & 0x0F) + (val & 0x0F) + carry) > 0x0F);
            regs.set_flag(FLAG_C, sum > 0xFF);
            regs.a = res;
        }
        2 => {
            // SUB
            let (res, c) = regs.a.overflowing_sub(val);
            regs.set_flag(FLAG_Z, res == 0);
            regs.set_flag(FLAG_N, true);
            regs.set_flag(FLAG_H, (regs.a & 0x0F) < (val & 0x0F));
            regs.set_flag(FLAG_C, c);
            regs.a = res;
        }
        3 => {
            // SBC
            let carry = regs.flag(FLAG_C) as u8;
            let diff = (regs.a as i16) - (val as i16) - (carry as i16);
            let res = diff as u8;
            regs.set_flag(FLAG_Z, res == 0);
            regs.set_flag(FLAG_N, true);
            regs.set_flag(FLAG_H, ((regs.a & 0x0F) as i16 - (val & 0x0F) as i16 - carry as i16) < 0);
            regs.set_flag(FLAG_C, diff < 0);
            regs.a = res;
        }
        4 => {
            // AND
            regs.a &= val;
            regs.f = FLAG_H | if regs.a == 0 { FLAG_Z } else { 0 };
        }
        5 => {
            // XOR
            regs.a ^= val;
            regs.f = if regs.a == 0 { FLAG_Z } else { 0 };
        }
        6 => {
            // OR
            regs.a |= val;
            regs.f = if regs.a == 0 { FLAG_Z } else { 0 };
        }
        7 => {
            // CP
            let (res, c) = regs.a.overflowing_sub(val);
            regs.set_flag(FLAG_Z, res == 0);
            regs.set_flag(FLAG_N, true);
            regs.set_flag(FLAG_H, (regs.a & 0x0F) < (val & 0x0F));
            regs.set_flag(FLAG_C, c);
        }
        _ => {}
    }
}
