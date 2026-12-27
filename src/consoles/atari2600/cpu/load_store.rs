use crate::consoles::atari2600::bus::AtariBus;
use crate::consoles::atari2600::cpu::addressing::AddrMode;
use crate::consoles::atari2600::cpu::{Cpu6507, FLAG_B, FLAG_U};

impl Cpu6507 {
    pub fn exec_load_store(&mut self, opcode: u8, bus: &mut AtariBus) -> Option<u32> {
        let cycles = match opcode {
            // LDA
            0xA9 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                2
            }
            0xA5 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                3
            }
            0xB5 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0xAD => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                4
            }
            0xBD => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0xB9 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                4 + u32::from(crossed)
            }
            0xA1 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                6
            }
            0xB1 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                self.a = bus.read(addr);
                self.update_zn(self.a);
                5 + u32::from(crossed)
            }

            // LDX
            0xA2 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                self.x = bus.read(addr);
                self.update_zn(self.x);
                2
            }
            0xA6 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                self.x = bus.read(addr);
                self.update_zn(self.x);
                3
            }
            0xB6 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpY, bus);
                self.x = bus.read(addr);
                self.update_zn(self.x);
                4
            }
            0xAE => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                self.x = bus.read(addr);
                self.update_zn(self.x);
                4
            }
            0xBE => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                self.x = bus.read(addr);
                self.update_zn(self.x);
                4 + u32::from(crossed)
            }

            // LDY
            0xA0 => {
                let (addr, _) = self.resolve_addr(AddrMode::Imm, bus);
                self.y = bus.read(addr);
                self.update_zn(self.y);
                2
            }
            0xA4 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                self.y = bus.read(addr);
                self.update_zn(self.y);
                3
            }
            0xB4 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                self.y = bus.read(addr);
                self.update_zn(self.y);
                4
            }
            0xAC => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                self.y = bus.read(addr);
                self.update_zn(self.y);
                4
            }
            0xBC => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                self.y = bus.read(addr);
                self.update_zn(self.y);
                4 + u32::from(crossed)
            }

            // STA
            0x85 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                bus.write(addr, self.a);
                3
            }
            0x95 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                bus.write(addr, self.a);
                4
            }
            0x8D => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                bus.write(addr, self.a);
                4
            }
            0x9D => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsX, bus);
                bus.write(addr, self.a);
                5
            }
            0x99 => {
                let (addr, _) = self.resolve_addr(AddrMode::AbsY, bus);
                bus.write(addr, self.a);
                5
            }
            0x81 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                bus.write(addr, self.a);
                6
            }
            0x91 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndY, bus);
                bus.write(addr, self.a);
                6
            }

            // STX
            0x86 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                bus.write(addr, self.x);
                3
            }
            0x96 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpY, bus);
                bus.write(addr, self.x);
                4
            }
            0x8E => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                bus.write(addr, self.x);
                4
            }

            // STY
            0x84 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                bus.write(addr, self.y);
                3
            }
            0x94 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                bus.write(addr, self.y);
                4
            }
            0x8C => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                bus.write(addr, self.y);
                4
            }

            // Transfers
            0xAA => {
                self.x = self.a;
                self.update_zn(self.x);
                2
            }
            0xA8 => {
                self.y = self.a;
                self.update_zn(self.y);
                2
            }
            0xBA => {
                self.x = self.sp;
                self.update_zn(self.x);
                2
            }
            0x8A => {
                self.a = self.x;
                self.update_zn(self.a);
                2
            }
            0x9A => {
                self.sp = self.x;
                2
            }
            0x98 => {
                self.a = self.y;
                self.update_zn(self.a);
                2
            }

            // Stack
            0x48 => {
                self.push_byte(bus, self.a);
                3
            }
            0x08 => {
                self.push_byte(bus, self.status | FLAG_B | FLAG_U);
                3
            }
            0x68 => {
                self.a = self.pop_byte(bus);
                self.update_zn(self.a);
                4
            }
            0x28 => {
                let pulled = self.pop_byte(bus);
                self.status = (pulled & !FLAG_B) | FLAG_U;
                4
            }

            _ => return None,
        };
        Some(cycles)
    }
}

