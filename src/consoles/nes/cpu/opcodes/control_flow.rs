use super::super::addressing::AddrMode;
use super::super::{Cpu6502, FLAG_C};
use crate::consoles::nes::bus::NesBus;

impl Cpu6502 {
    pub(super) fn op_branch(&mut self, bus: &mut NesBus, condition: bool) -> u32 {
        let (target, crossed) = self.fetch_operand_addr(bus, AddrMode::Rel);
        if condition {
            self.pc = target;
            3 + (crossed as u32)
        } else {
            2
        }
    }

    pub(super) fn op_inc(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr).wrapping_add(1);
        bus.cpu_write(addr, val);
        self.update_zn(val);
        cycles
    }

    pub(super) fn op_dec(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr).wrapping_sub(1);
        bus.cpu_write(addr, val);
        self.update_zn(val);
        cycles
    }

    pub(super) fn op_asl_acc(&mut self) -> u32 {
        self.set_flag(FLAG_C, (self.a & 0x80) != 0);
        self.a <<= 1;
        self.update_zn(self.a);
        2
    }

    pub(super) fn op_asl(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        self.set_flag(FLAG_C, (val & 0x80) != 0);
        let res = val << 1;
        bus.cpu_write(addr, res);
        self.update_zn(res);
        cycles
    }

    pub(super) fn op_lsr_acc(&mut self) -> u32 {
        self.set_flag(FLAG_C, (self.a & 0x01) != 0);
        self.a >>= 1;
        self.update_zn(self.a);
        2
    }

    pub(super) fn op_lsr(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        self.set_flag(FLAG_C, (val & 0x01) != 0);
        let res = val >> 1;
        bus.cpu_write(addr, res);
        self.update_zn(res);
        cycles
    }

    pub(super) fn op_rol_acc(&mut self) -> u32 {
        let old_c = self.get_flag(FLAG_C) as u8;
        self.set_flag(FLAG_C, (self.a & 0x80) != 0);
        self.a = (self.a << 1) | old_c;
        self.update_zn(self.a);
        2
    }

    pub(super) fn op_rol(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        let old_c = self.get_flag(FLAG_C) as u8;
        self.set_flag(FLAG_C, (val & 0x80) != 0);
        let res = (val << 1) | old_c;
        bus.cpu_write(addr, res);
        self.update_zn(res);
        cycles
    }

    pub(super) fn op_ror_acc(&mut self) -> u32 {
        let old_c = (self.get_flag(FLAG_C) as u8) << 7;
        self.set_flag(FLAG_C, (self.a & 0x01) != 0);
        self.a = (self.a >> 1) | old_c;
        self.update_zn(self.a);
        2
    }

    pub(super) fn op_ror(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        let old_c = (self.get_flag(FLAG_C) as u8) << 7;
        self.set_flag(FLAG_C, (val & 0x01) != 0);
        let res = (val >> 1) | old_c;
        bus.cpu_write(addr, res);
        self.update_zn(res);
        cycles
    }
}
