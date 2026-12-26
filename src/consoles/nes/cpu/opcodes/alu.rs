use super::super::addressing::AddrMode;
use super::super::{Cpu6502, FLAG_C, FLAG_N, FLAG_V, FLAG_Z};
use crate::consoles::nes::bus::NesBus;

impl Cpu6502 {
    pub(super) fn op_lda(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a = bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_ldx(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.x = bus.cpu_read(addr);
        self.update_zn(self.x);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_ldy(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.y = bus.cpu_read(addr);
        self.update_zn(self.y);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_sta(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.cpu_write(addr, self.a);
        cycles
    }

    pub(super) fn op_stx(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.cpu_write(addr, self.x);
        cycles
    }

    pub(super) fn op_sty(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.cpu_write(addr, self.y);
        cycles
    }

    pub(super) fn op_and(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a &= bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_eor(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a ^= bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_ora(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a |= bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_bit(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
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

    pub(super) fn op_adc(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        self.add_with_carry(val);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_sbc(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr) ^ 0xFF;
        self.add_with_carry(val);
        base_cycles + (crossed as u32)
    }

    pub(super) fn op_cmp(
        &mut self,
        bus: &mut NesBus,
        reg: u8,
        mode: AddrMode,
        base_cycles: u32,
    ) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        let res = reg.wrapping_sub(val);
        self.set_flag(FLAG_C, reg >= val);
        self.update_zn(res);
        base_cycles + (crossed as u32)
    }
}
