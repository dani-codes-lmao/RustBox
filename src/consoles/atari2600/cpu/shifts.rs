use crate::consoles::atari2600::bus::AtariBus;
use crate::consoles::atari2600::cpu::addressing::AddrMode;
use crate::consoles::atari2600::cpu::{Cpu6507, FLAG_C};

impl Cpu6507 {
    fn op_asl(&mut self, val: u8) -> u8 {
        self.set_flag(FLAG_C, (val & 0x80) != 0);
        let res = val << 1;
        self.update_zn(res);
        res
    }

    fn op_lsr(&mut self, val: u8) -> u8 {
        self.set_flag(FLAG_C, (val & 0x01) != 0);
        let res = val >> 1;
        self.update_zn(res);
        res
    }

    fn op_rol(&mut self, val: u8) -> u8 {
        let old_c = u8::from(self.get_flag(FLAG_C));
        self.set_flag(FLAG_C, (val & 0x80) != 0);
        let res = (val << 1) | old_c;
        self.update_zn(res);
        res
    }

    fn op_ror(&mut self, val: u8) -> u8 {
        let old_c = if self.get_flag(FLAG_C) { 0x80 } else { 0x00 };
        self.set_flag(FLAG_C, (val & 0x01) != 0);
        let res = (val >> 1) | old_c;
        self.update_zn(res);
        res
    }

    pub fn exec_shifts(&mut self, opcode: u8, bus: &mut AtariBus) -> Option<u32> {
        let cycles = match opcode {
            // ASL
            0x0A => {
                self.a = self.op_asl(self.a);
                2
            }
            0x06 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                let res = self.op_asl(v);
                bus.write(addr, res);
                5
            }
            0x16 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let v = bus.read(addr);
                let res = self.op_asl(v);
                bus.write(addr, res);
                6
            }
            0x0E => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                let res = self.op_asl(v);
                bus.write(addr, res);
                6
            }
            0x1E => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsX, bus);
                let v = bus.read(addr);
                let res = self.op_asl(v);
                bus.write(addr, res);
                7
            }

            // LSR
            0x4A => {
                self.a = self.op_lsr(self.a);
                2
            }
            0x46 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                let res = self.op_lsr(v);
                bus.write(addr, res);
                5
            }
            0x56 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let v = bus.read(addr);
                let res = self.op_lsr(v);
                bus.write(addr, res);
                6
            }
            0x4E => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                let res = self.op_lsr(v);
                bus.write(addr, res);
                6
            }
            0x5E => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsX, bus);
                let v = bus.read(addr);
                let res = self.op_lsr(v);
                bus.write(addr, res);
                7
            }

            // ROL
            0x2A => {
                self.a = self.op_rol(self.a);
                2
            }
            0x26 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                let res = self.op_rol(v);
                bus.write(addr, res);
                5
            }
            0x36 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let v = bus.read(addr);
                let res = self.op_rol(v);
                bus.write(addr, res);
                6
            }
            0x2E => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                let res = self.op_rol(v);
                bus.write(addr, res);
                6
            }
            0x3E => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsX, bus);
                let v = bus.read(addr);
                let res = self.op_rol(v);
                bus.write(addr, res);
                7
            }

            // ROR
            0x6A => {
                self.a = self.op_ror(self.a);
                2
            }
            0x66 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                let res = self.op_ror(v);
                bus.write(addr, res);
                5
            }
            0x76 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let v = bus.read(addr);
                let res = self.op_ror(v);
                bus.write(addr, res);
                6
            }
            0x6E => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                let res = self.op_ror(v);
                bus.write(addr, res);
                6
            }
            0x7E => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsX, bus);
                let v = bus.read(addr);
                let res = self.op_ror(v);
                bus.write(addr, res);
                7
            }

            // INC / DEC memory
            0xE6 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let res = bus.read(addr).wrapping_add(1);
                bus.write(addr, res);
                self.update_zn(res);
                5
            }
            0xF6 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let res = bus.read(addr).wrapping_add(1);
                bus.write(addr, res);
                self.update_zn(res);
                6
            }
            0xEE => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let res = bus.read(addr).wrapping_add(1);
                bus.write(addr, res);
                self.update_zn(res);
                6
            }
            0xFE => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsX, bus);
                let res = bus.read(addr).wrapping_add(1);
                bus.write(addr, res);
                self.update_zn(res);
                7
            }
            0xC6 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let res = bus.read(addr).wrapping_sub(1);
                bus.write(addr, res);
                self.update_zn(res);
                5
            }
            0xD6 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let res = bus.read(addr).wrapping_sub(1);
                bus.write(addr, res);
                self.update_zn(res);
                6
            }
            0xCE => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let res = bus.read(addr).wrapping_sub(1);
                bus.write(addr, res);
                self.update_zn(res);
                6
            }
            0xDE => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsX, bus);
                let res = bus.read(addr).wrapping_sub(1);
                bus.write(addr, res);
                self.update_zn(res);
                7
            }

            // Register INC / DEC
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

            _ => return None,
        };
        Some(cycles)
    }
}
