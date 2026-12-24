mod jumps;
mod loads;
mod math;
mod stack;

use super::super::memory::CgbMemoryBus;
use super::CgbCpu;

impl CgbCpu {
    pub fn execute(&mut self, bus: &mut CgbMemoryBus, op: u8) -> u32 {
        match op {
            0x00 => 4,
            0x10 => {
                let _ = self.fetch_byte(bus);
                if bus.perform_speed_switch() {
                    return 4;
                }
                self.halted = true;
                4
            }
            0x76 => {
                self.halted = true;
                4
            }
            0xF3 => {
                self.ime = false;
                4
            }
            0xFB => {
                self.ime = true;
                4
            }
            0x80..=0xBF => {
                let src = op & 7;
                let v = self.regs.get_r8(bus, src);
                self.exec_alu_op((op >> 3) & 7, v);
                if src == 6 { 8 } else { 4 }
            }
            0xC6 | 0xCE | 0xD6 | 0xDE | 0xE6 | 0xEE | 0xF6 | 0xFE => {
                let v = self.fetch_byte(bus);
                self.exec_alu_op((op >> 3) & 7, v);
                8
            }
            0xCB => self.exec_cb(bus),
            _ => self
                .exec_load(bus, op)
                .or_else(|| self.exec_math(bus, op))
                .or_else(|| self.exec_jump(bus, op))
                .or_else(|| self.exec_stack(bus, op))
                .unwrap_or(4),
        }
    }
}
