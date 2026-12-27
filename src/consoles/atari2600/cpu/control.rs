use crate::consoles::atari2600::bus::AtariBus;
use crate::consoles::atari2600::cpu::addressing::AddrMode;
use crate::consoles::atari2600::cpu::{
    Cpu6507, FLAG_B, FLAG_C, FLAG_D, FLAG_I, FLAG_N, FLAG_U, FLAG_V, FLAG_Z,
};

impl Cpu6507 {
    fn op_branch(&mut self, cond: bool, bus: &mut AtariBus) -> u32 {
        let (target, crossed) = self.resolve_addr(AddrMode::Rel, bus);
        if cond {
            self.pc = target;
            3 + u32::from(crossed)
        } else {
            2
        }
    }

    pub fn exec_control(&mut self, opcode: u8, bus: &mut AtariBus) -> Option<u32> {
        let cycles = match opcode {
            // Branches
            0x10 => self.op_branch(!self.get_flag(FLAG_N), bus),
            0x30 => self.op_branch(self.get_flag(FLAG_N), bus),
            0x50 => self.op_branch(!self.get_flag(FLAG_V), bus),
            0x70 => self.op_branch(self.get_flag(FLAG_V), bus),
            0x90 => self.op_branch(!self.get_flag(FLAG_C), bus),
            0xB0 => self.op_branch(self.get_flag(FLAG_C), bus),
            0xD0 => self.op_branch(!self.get_flag(FLAG_Z), bus),
            0xF0 => self.op_branch(self.get_flag(FLAG_Z), bus),

            // Jumps & Subroutines
            0x4C => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                self.pc = addr;
                3
            }
            0x6C => {
                let (addr, _) = self.resolve_addr(AddrMode::Ind, bus);
                self.pc = addr;
                5
            }
            0x20 => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let ret = self.pc.wrapping_sub(1);
                self.push_word(bus, ret);
                self.pc = addr;
                6
            }
            0x60 => {
                let ret = self.pop_word(bus);
                self.pc = ret.wrapping_add(1) & 0x1FFF;
                6
            }
            0x40 => {
                let pulled = self.pop_byte(bus);
                self.status = (pulled & !FLAG_B) | FLAG_U;
                self.pc = self.pop_word(bus) & 0x1FFF;
                6
            }
            0x00 => {
                let ret = self.pc.wrapping_add(1);
                self.push_word(bus, ret);
                self.push_byte(bus, self.status | FLAG_B | FLAG_U);
                self.set_flag(FLAG_I, true);
                let lo = bus.read(0x1FFE) as u16;
                let hi = bus.read(0x1FFF) as u16;
                self.pc = ((hi << 8) | lo) & 0x1FFF;
                7
            }

            // Flag ops & NOP
            0x18 => {
                self.set_flag(FLAG_C, false);
                2
            }
            0x38 => {
                self.set_flag(FLAG_C, true);
                2
            }
            0x58 => {
                self.set_flag(FLAG_I, false);
                2
            }
            0x78 => {
                self.set_flag(FLAG_I, true);
                2
            }
            0xD8 => {
                self.set_flag(FLAG_D, false);
                2
            }
            0xF8 => {
                self.set_flag(FLAG_D, true);
                2
            }
            0xB8 => {
                self.set_flag(FLAG_V, false);
                2
            }
            0xEA => 2,

            _ => return None,
        };
        Some(cycles)
    }
}
