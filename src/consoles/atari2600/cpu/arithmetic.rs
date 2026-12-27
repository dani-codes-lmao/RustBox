use crate::consoles::atari2600::bus::AtariBus;
use crate::consoles::atari2600::cpu::addressing::AddrMode;
use crate::consoles::atari2600::cpu::{Cpu6507, FLAG_C, FLAG_D, FLAG_N, FLAG_V, FLAG_Z};

impl Cpu6507 {
    fn op_adc(&mut self, val: u8) {
        let carry = u16::from(self.get_flag(FLAG_C));
        if self.get_flag(FLAG_D) {
            let mut lo = (self.a & 0x0F) as u16 + (val & 0x0F) as u16 + carry;
            if lo > 0x09 {
                lo += 0x06;
            }
            let mut hi = (self.a >> 4) as u16 + (val >> 4) as u16 + u16::from(lo > 0x0F);
            let bin_sum = self.a as u16 + val as u16 + carry;
            self.set_flag(FLAG_Z, (bin_sum as u8) == 0);
            self.set_flag(FLAG_N, (hi & 0x08) != 0);
            let overflow = (!(self.a ^ val) & (self.a ^ ((hi as u8) << 4)) & 0x80) != 0;
            self.set_flag(FLAG_V, overflow);
            if hi > 0x09 {
                hi += 0x06;
            }
            self.set_flag(FLAG_C, hi > 0x0F);
            self.a = (((hi & 0x0F) as u8) << 4) | ((lo & 0x0F) as u8);
        } else {
            let sum = self.a as u16 + val as u16 + carry;
            let res = sum as u8;
            self.set_flag(FLAG_C, sum > 0xFF);
            let overflow = (!(self.a ^ val) & (self.a ^ res) & 0x80) != 0;
            self.set_flag(FLAG_V, overflow);
            self.a = res;
            self.update_zn(self.a);
        }
    }

    fn op_sbc(&mut self, val: u8) {
        let borrow = u16::from(!self.get_flag(FLAG_C));
        let diff = (self.a as u16).wrapping_sub(val as u16).wrapping_sub(borrow);
        let res_bin = diff as u8;
        let overflow = ((self.a ^ val) & (self.a ^ res_bin) & 0x80) != 0;

        if self.get_flag(FLAG_D) {
            let mut lo = (self.a & 0x0F) as i16 - (val & 0x0F) as i16 - borrow as i16;
            let mut hi = (self.a >> 4) as i16 - (val >> 4) as i16;
            if lo < 0 {
                lo -= 6;
                hi -= 1;
            }
            if hi < 0 {
                hi -= 6;
            }
            self.set_flag(FLAG_C, diff < 0x0100);
            self.set_flag(FLAG_V, overflow);
            self.update_zn(res_bin);
            self.a = (((hi & 0x0F) as u8) << 4) | ((lo & 0x0F) as u8);
        } else {
            self.set_flag(FLAG_C, diff < 0x0100);
            self.set_flag(FLAG_V, overflow);
            self.a = res_bin;
            self.update_zn(self.a);
        }
    }

    fn op_compare(&mut self, reg: u8, val: u8) {
        let res = reg.wrapping_sub(val);
        self.set_flag(FLAG_C, reg >= val);
        self.update_zn(res);
    }

    pub fn exec_arithmetic(&mut self, opcode: u8, bus: &mut AtariBus) -> Option<u32> {
        let cycles = match opcode {
            // ADC
            0x69 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                2
            }
            0x65 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                3
            }
            0x75 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                4
            }
            0x6D => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                4
            }
            0x7D => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                4 + u32::from(crossed)
            }
            0x79 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                4 + u32::from(crossed)
            }
            0x61 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                6
            }
            0x71 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                let v = bus.read(addr);
                self.op_adc(v);
                5 + u32::from(crossed)
            }

            // SBC (including unofficial 0xEB)
            0xE9 | 0xEB => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                2
            }
            0xE5 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                3
            }
            0xF5 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                4
            }
            0xED => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                4
            }
            0xFD => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                4 + u32::from(crossed)
            }
            0xF9 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                4 + u32::from(crossed)
            }
            0xE1 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                6
            }
            0xF1 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                let v = bus.read(addr);
                self.op_sbc(v);
                5 + u32::from(crossed)
            }

            // CMP
            0xC9 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                2
            }
            0xC5 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                3
            }
            0xD5 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                4
            }
            0xCD => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                4
            }
            0xDD => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                4 + u32::from(crossed)
            }
            0xD9 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                4 + u32::from(crossed)
            }
            0xC1 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                6
            }
            0xD1 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                let v = bus.read(addr);
                self.op_compare(self.a, v);
                5 + u32::from(crossed)
            }

            // CPX
            0xE0 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                let v = bus.read(addr);
                self.op_compare(self.x, v);
                2
            }
            0xE4 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                self.op_compare(self.x, v);
                3
            }
            0xEC => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                self.op_compare(self.x, v);
                4
            }

            // CPY
            0xC0 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                let v = bus.read(addr);
                self.op_compare(self.y, v);
                2
            }
            0xC4 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                self.op_compare(self.y, v);
                3
            }
            0xCC => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                self.op_compare(self.y, v);
                4
            }

            _ => return None,
        };
        Some(cycles)
    }
}
