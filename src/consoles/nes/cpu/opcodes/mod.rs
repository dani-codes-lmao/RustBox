mod alu;
mod control_flow;
mod load_store;

use super::Cpu6502;
use crate::consoles::nes::bus::NesBus;

impl Cpu6502 {
    pub fn execute_opcode(&mut self, bus: &mut NesBus, op: u8) -> u32 {
        if let Some(cycles) = self.execute_load_store_transfer(bus, op) {
            return cycles;
        }
        if let Some(cycles) = self.execute_alu_inc_shift(bus, op) {
            return cycles;
        }
        self.execute_control_flow(bus, op)
    }
}
