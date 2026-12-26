use super::super::addressing::AddrMode;
use super::super::{Cpu6502, FLAG_B, FLAG_C, FLAG_D, FLAG_I, FLAG_N, FLAG_U, FLAG_V, FLAG_Z};
use crate::consoles::nes::bus::NesBus;

impl Cpu6502 {
    pub(super) fn execute_control_flow(&mut self, bus: &mut NesBus, op: u8) -> u32 {
        match op {
            0x4C => {
                let (addr, _) = self.fetch_operand_addr(bus, AddrMode::Abs);
                self.pc = addr;
                3
            }
            0x6C => {
                let (addr, _) = self.fetch_operand_addr(bus, AddrMode::Ind);
                self.pc = addr;
                5
            }
            0x20 => {
                let (addr, _) = self.fetch_operand_addr(bus, AddrMode::Abs);
                self.push_word(bus, self.pc.wrapping_sub(1));
                self.pc = addr;
                6
            }
            0x60 => {
                self.pc = self.pop_word(bus).wrapping_add(1);
                6
            }
            0x40 => {
                let flags = self.pop_byte(bus);
                self.status = (flags & !FLAG_B) | FLAG_U;
                self.pc = self.pop_word(bus);
                6
            }
            0x00 => {
                self.pc = self.pc.wrapping_add(1);
                self.push_word(bus, self.pc);
                self.push_byte(bus, self.status | FLAG_B | FLAG_U);
                self.set_flag(FLAG_I, true);
                self.pc = bus.read_word(0xFFFE);
                7
            }

            0x90 => self.op_branch(bus, !self.get_flag(FLAG_C)),
            0xB0 => self.op_branch(bus, self.get_flag(FLAG_C)),
            0xF0 => self.op_branch(bus, self.get_flag(FLAG_Z)),
            0x30 => self.op_branch(bus, self.get_flag(FLAG_N)),
            0xD0 => self.op_branch(bus, !self.get_flag(FLAG_Z)),
            0x10 => self.op_branch(bus, !self.get_flag(FLAG_N)),
            0x50 => self.op_branch(bus, !self.get_flag(FLAG_V)),
            0x70 => self.op_branch(bus, self.get_flag(FLAG_V)),

            0x18 => {
                self.set_flag(FLAG_C, false);
                2
            }
            0xD8 => {
                self.set_flag(FLAG_D, false);
                2
            }
            0x58 => {
                self.set_flag(FLAG_I, false);
                2
            }
            0xB8 => {
                self.set_flag(FLAG_V, false);
                2
            }
            0x38 => {
                self.set_flag(FLAG_C, true);
                2
            }
            0xF8 => {
                self.set_flag(FLAG_D, true);
                2
            }
            0x78 => {
                self.set_flag(FLAG_I, true);
                2
            }

            0xEA | 0x1A | 0x3A | 0x5A | 0x7A | 0xDA | 0xFA => 2,
            0x80 | 0x82 | 0x89 | 0xC2 | 0xE2 | 0x04 | 0x44 | 0x64 => {
                self.pc = self.pc.wrapping_add(1);
                3
            }
            0x14 | 0x34 | 0x54 | 0x74 | 0xD4 | 0xF4 => {
                self.pc = self.pc.wrapping_add(1);
                4
            }
            0x0C => {
                self.pc = self.pc.wrapping_add(2);
                4
            }
            0x1C | 0x3C | 0x5C | 0x7C | 0xDC | 0xFC => {
                let (_, crossed) = self.fetch_operand_addr(bus, AddrMode::AbsX);
                4 + (crossed as u32)
            }
            _ => 2,
        }
    }

    fn op_branch(&mut self, bus: &mut NesBus, condition: bool) -> u32 {
        let (target, crossed) = self.fetch_operand_addr(bus, AddrMode::Rel);
        if condition {
            self.pc = target;
            3 + (crossed as u32)
        } else {
            2
        }
    }
}
