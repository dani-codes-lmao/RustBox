use crate::consoles::atari2600::bus::AtariBus;
use crate::consoles::atari2600::cpu::addressing::AddrMode;
use crate::consoles::atari2600::cpu::{Cpu6507, FLAG_N, FLAG_V, FLAG_Z};

impl Cpu6507 {
    fn op_bit(&mut self, val: u8) {
        self.set_flag(FLAG_Z, (self.a & val) == 0);
        self.set_flag(FLAG_V, (val & 0x40) != 0);
        self.set_flag(FLAG_N, (val & 0x80) != 0);
    }

    pub fn exec_logic(&mut self, opcode: u8, bus: &mut AtariBus) -> Option<u32> {
        let cycles = match opcode {
            // AND
            0x29 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                2
            }
            0x25 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                3
            }
            0x35 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0x2D => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0x3D => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0x39 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0x21 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                6
            }
            0x31 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                self.a &= bus.read(addr);
                self.update_zn(self.a);
                5 + u32::from(crossed)
            }

            // ORA
            0x09 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                2
            }
            0x05 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                3
            }
            0x15 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0x0D => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0x1D => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0x19 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0x01 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                6
            }
            0x11 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                self.a |= bus.read(addr);
                self.update_zn(self.a);
                5 + u32::from(crossed)
            }

            // EOR
            0x49 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                2
            }
            0x45 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                3
            }
            0x55 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0x4D => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0x5D => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0x59 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0x41 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                6
            }
            0x51 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                self.a ^= bus.read(addr);
                self.update_zn(self.a);
                5 + u32::from(crossed)
            }

            // BIT
            0x24 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let v = bus.read(addr);
                self.op_bit(v);
                3
            }
            0x2C => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let v = bus.read(addr);
                self.op_bit(v);
                4
            }

            _ => return None,
        };
        Some(cycles)
    }
}
