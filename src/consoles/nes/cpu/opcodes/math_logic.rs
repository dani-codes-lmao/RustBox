use super::super::addressing::AddrMode;
use super::super::{Cpu6502, FLAG_C, FLAG_N, FLAG_V, FLAG_Z};
use crate::consoles::nes::bus::NesBus;

impl Cpu6502 {
    pub(super) fn execute_math_logic(&mut self, bus: &mut NesBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0x29 => self.op_and(bus, AddrMode::Imm, 2),
            0x25 => self.op_and(bus, AddrMode::Zp, 3),
            0x35 => self.op_and(bus, AddrMode::ZpX, 4),
            0x2D => self.op_and(bus, AddrMode::Abs, 4),
            0x3D => self.op_and(bus, AddrMode::AbsX, 4),
            0x39 => self.op_and(bus, AddrMode::AbsY, 4),
            0x21 => self.op_and(bus, AddrMode::IndX, 6),
            0x31 => self.op_and(bus, AddrMode::IndY, 5),

            0x49 => self.op_eor(bus, AddrMode::Imm, 2),
            0x45 => self.op_eor(bus, AddrMode::Zp, 3),
            0x55 => self.op_eor(bus, AddrMode::ZpX, 4),
            0x4D => self.op_eor(bus, AddrMode::Abs, 4),
            0x5D => self.op_eor(bus, AddrMode::AbsX, 4),
            0x59 => self.op_eor(bus, AddrMode::AbsY, 4),
            0x41 => self.op_eor(bus, AddrMode::IndX, 6),
            0x51 => self.op_eor(bus, AddrMode::IndY, 5),

            0x09 => self.op_ora(bus, AddrMode::Imm, 2),
            0x05 => self.op_ora(bus, AddrMode::Zp, 3),
            0x15 => self.op_ora(bus, AddrMode::ZpX, 4),
            0x0D => self.op_ora(bus, AddrMode::Abs, 4),
            0x1D => self.op_ora(bus, AddrMode::AbsX, 4),
            0x19 => self.op_ora(bus, AddrMode::AbsY, 4),
            0x01 => self.op_ora(bus, AddrMode::IndX, 6),
            0x11 => self.op_ora(bus, AddrMode::IndY, 5),

            0x24 => self.op_bit(bus, AddrMode::Zp, 3),
            0x2C => self.op_bit(bus, AddrMode::Abs, 4),

            0x69 => self.op_adc(bus, AddrMode::Imm, 2),
            0x65 => self.op_adc(bus, AddrMode::Zp, 3),
            0x75 => self.op_adc(bus, AddrMode::ZpX, 4),
            0x6D => self.op_adc(bus, AddrMode::Abs, 4),
            0x7D => self.op_adc(bus, AddrMode::AbsX, 4),
            0x79 => self.op_adc(bus, AddrMode::AbsY, 4),
            0x61 => self.op_adc(bus, AddrMode::IndX, 6),
            0x71 => self.op_adc(bus, AddrMode::IndY, 5),

            0xE9 | 0xEB => self.op_sbc(bus, AddrMode::Imm, 2),
            0xE5 => self.op_sbc(bus, AddrMode::Zp, 3),
            0xF5 => self.op_sbc(bus, AddrMode::ZpX, 4),
            0xED => self.op_sbc(bus, AddrMode::Abs, 4),
            0xFD => self.op_sbc(bus, AddrMode::AbsX, 4),
            0xF9 => self.op_sbc(bus, AddrMode::AbsY, 4),
            0xE1 => self.op_sbc(bus, AddrMode::IndX, 6),
            0xF1 => self.op_sbc(bus, AddrMode::IndY, 5),

            0xC9 => self.op_cmp(bus, self.a, AddrMode::Imm, 2),
            0xC5 => self.op_cmp(bus, self.a, AddrMode::Zp, 3),
            0xD5 => self.op_cmp(bus, self.a, AddrMode::ZpX, 4),
            0xCD => self.op_cmp(bus, self.a, AddrMode::Abs, 4),
            0xDD => self.op_cmp(bus, self.a, AddrMode::AbsX, 4),
            0xD9 => self.op_cmp(bus, self.a, AddrMode::AbsY, 4),
            0xC1 => self.op_cmp(bus, self.a, AddrMode::IndX, 6),
            0xD1 => self.op_cmp(bus, self.a, AddrMode::IndY, 5),

            0xE0 => self.op_cmp(bus, self.x, AddrMode::Imm, 2),
            0xE4 => self.op_cmp(bus, self.x, AddrMode::Zp, 3),
            0xEC => self.op_cmp(bus, self.x, AddrMode::Abs, 4),

            0xC0 => self.op_cmp(bus, self.y, AddrMode::Imm, 2),
            0xC4 => self.op_cmp(bus, self.y, AddrMode::Zp, 3),
            0xCC => self.op_cmp(bus, self.y, AddrMode::Abs, 4),

            _ => return None,
        };
        Some(cycles)
    }

    fn op_and(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a &= bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    fn op_eor(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a ^= bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    fn op_ora(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a |= bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    fn op_bit(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        self.set_flag(FLAG_Z, (self.a & val) == 0);
        self.set_flag(FLAG_V, (val & 0x40) != 0);
        self.set_flag(FLAG_N, (val & 0x80) != 0);
        cycles
    }

    fn add_with_carry(&mut self, val: u8) {
        let carry = self.get_flag(FLAG_C) as u16;
        let sum = (self.a as u16) + (val as u16) + carry;
        let res = sum as u8;
        self.set_flag(FLAG_C, sum > 0xFF);
        self.set_flag(FLAG_V, (!(self.a ^ val) & (self.a ^ res) & 0x80) != 0);
        self.a = res;
        self.update_zn(self.a);
    }

    fn op_adc(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        self.add_with_carry(val);
        base_cycles + (crossed as u32)
    }

    fn op_sbc(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr) ^ 0xFF;
        self.add_with_carry(val);
        base_cycles + (crossed as u32)
    }

    fn op_cmp(&mut self, bus: &mut NesBus, reg: u8, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        let res = reg.wrapping_sub(val);
        self.set_flag(FLAG_C, reg >= val);
        self.update_zn(res);
        base_cycles + (crossed as u32)
    }
}
