use super::super::addressing::AddrMode;
use super::super::{Cpu6502, FLAG_C};
use crate::consoles::nes::bus::NesBus;

impl Cpu6502 {
    pub(super) fn execute_shifts_inc(&mut self, bus: &mut NesBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0xE6 => self.op_inc(bus, AddrMode::Zp, 5),
            0xF6 => self.op_inc(bus, AddrMode::ZpX, 6),
            0xEE => self.op_inc(bus, AddrMode::Abs, 6),
            0xFE => self.op_inc(bus, AddrMode::AbsX, 7),
            0xE8 => {
                self.x = self.x.wrapping_add(1);
                self.update_zn(self.x);
                2
            }
            0xC8 => {
                self.y = self.y.wrapping_add(1);
                self.update_zn(self.y);
                2
            }

            0xC6 => self.op_dec(bus, AddrMode::Zp, 5),
            0xD6 => self.op_dec(bus, AddrMode::ZpX, 6),
            0xCE => self.op_dec(bus, AddrMode::Abs, 6),
            0xDE => self.op_dec(bus, AddrMode::AbsX, 7),
            0xCA => {
                self.x = self.x.wrapping_sub(1);
                self.update_zn(self.x);
                2
            }
            0x88 => {
                self.y = self.y.wrapping_sub(1);
                self.update_zn(self.y);
                2
            }

            0x0A => self.op_asl_acc(),
            0x06 => self.op_asl(bus, AddrMode::Zp, 5),
            0x16 => self.op_asl(bus, AddrMode::ZpX, 6),
            0x0E => self.op_asl(bus, AddrMode::Abs, 6),
            0x1E => self.op_asl(bus, AddrMode::AbsX, 7),

            0x4A => self.op_lsr_acc(),
            0x46 => self.op_lsr(bus, AddrMode::Zp, 5),
            0x56 => self.op_lsr(bus, AddrMode::ZpX, 6),
            0x4E => self.op_lsr(bus, AddrMode::Abs, 6),
            0x5E => self.op_lsr(bus, AddrMode::AbsX, 7),

            0x2A => self.op_rol_acc(),
            0x26 => self.op_rol(bus, AddrMode::Zp, 5),
            0x36 => self.op_rol(bus, AddrMode::ZpX, 6),
            0x2E => self.op_rol(bus, AddrMode::Abs, 6),
            0x3E => self.op_rol(bus, AddrMode::AbsX, 7),

            0x6A => self.op_ror_acc(),
            0x66 => self.op_ror(bus, AddrMode::Zp, 5),
            0x76 => self.op_ror(bus, AddrMode::ZpX, 6),
            0x6E => self.op_ror(bus, AddrMode::Abs, 6),
            0x7E => self.op_ror(bus, AddrMode::AbsX, 7),

            _ => return None,
        };
        Some(cycles)
    }

    fn op_inc(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr).wrapping_add(1);
        bus.cpu_write(addr, val);
        self.update_zn(val);
        cycles
    }

    fn op_dec(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr).wrapping_sub(1);
        bus.cpu_write(addr, val);
        self.update_zn(val);
        cycles
    }

    fn op_asl_acc(&mut self) -> u32 {
        self.set_flag(FLAG_C, (self.a & 0x80) != 0);
        self.a <<= 1;
        self.update_zn(self.a);
        2
    }

    fn op_asl(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        self.set_flag(FLAG_C, (val & 0x80) != 0);
        let res = val << 1;
        bus.cpu_write(addr, res);
        self.update_zn(res);
        cycles
    }

    fn op_lsr_acc(&mut self) -> u32 {
        self.set_flag(FLAG_C, (self.a & 0x01) != 0);
        self.a >>= 1;
        self.update_zn(self.a);
        2
    }

    fn op_lsr(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        self.set_flag(FLAG_C, (val & 0x01) != 0);
        let res = val >> 1;
        bus.cpu_write(addr, res);
        self.update_zn(res);
        cycles
    }

    fn op_rol_acc(&mut self) -> u32 {
        let old_c = self.get_flag(FLAG_C) as u8;
        self.set_flag(FLAG_C, (self.a & 0x80) != 0);
        self.a = (self.a << 1) | old_c;
        self.update_zn(self.a);
        2
    }

    fn op_rol(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        let val = bus.cpu_read(addr);
        let old_c = self.get_flag(FLAG_C) as u8;
        self.set_flag(FLAG_C, (val & 0x80) != 0);
        let res = (val << 1) | old_c;
        bus.cpu_write(addr, res);
        self.update_zn(res);
        cycles
    }

    fn op_ror_acc(&mut self) -> u32 {
        let old_c = (self.get_flag(FLAG_C) as u8) << 7;
        self.set_flag(FLAG_C, (self.a & 0x01) != 0);
        self.a = (self.a >> 1) | old_c;
        self.update_zn(self.a);
        2
    }

    fn op_ror(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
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
