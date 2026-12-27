mod control_flow;
mod load_store;
mod math_logic;
mod shifts_inc;

use super::Cpu6507;
use crate::consoles::atari2600::bus::AtariBus;

impl Cpu6507 {
    pub fn execute_opcode(&mut self, bus: &mut AtariBus, op: u8) -> u32 {
        if let Some(cycles) = self.exec_load_store(bus, op) {
            return cycles;
        }
        if let Some(cycles) = self.exec_math_logic(bus, op) {
            return cycles;
        }
        if let Some(cycles) = self.exec_shifts_inc(bus, op) {
            return cycles;
        }
        self.exec_control_flow(bus, op)
    }
}
