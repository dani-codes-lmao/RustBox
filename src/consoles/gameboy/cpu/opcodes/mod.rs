mod jumps;
mod loads;
mod math;
mod stack;

use super::super::memory::MemoryBus;
use super::alu::execute_alu;
use super::cb::execute_cb;
use super::Cpu;

impl Cpu {
    pub(in super::super) fn execute(&mut self, bus: &mut MemoryBus, op: u8) -> u32 {
        // 1. Try specialized instruction groups
        if let Some(cycles) = self.exec_load(bus, op) {
            return cycles;
        }
        if let Some(cycles) = self.exec_math(bus, op) {
            return cycles;
        }
        if let Some(cycles) = self.exec_jump(bus, op) {
            return cycles;
        }
        if let Some(cycles) = self.exec_stack(bus, op) {
            return cycles;
        }

        // 2. Core control, 8-bit ALU & CB prefix
        match op {
            0x00 => 4,
            0x10 => { self.fetch_byte(bus); 4 }
            0x76 => { self.halted = true; 4 }
            0xF3 => { self.ime = false; 4 }
            0xFB => { self.ime = true; 4 }

            0x80..=0xBF => {
                let src = op & 0x07;
                let val = self.regs.get_r8(src, bus);
                execute_alu(&mut self.regs, (op >> 3) & 0x07, val);
                if src == 6 { 8 } else { 4 }
            }
            0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
                let val = self.fetch_byte(bus);
                execute_alu(&mut self.regs, (op >> 3) & 0x07, val);
                8
            }
            0xCB => {
                let cb_op = self.fetch_byte(bus);
                execute_cb(&mut self.regs, bus, cb_op)
            }
            _ => 4,
        }
    }
}
