mod cpu;
mod gpu;
mod memory;

use crate::core::Console;
use cpu::Cpu;
use gpu::{Gpu, GB_HEIGHT, GB_WIDTH};
use memory::MemoryBus;

pub struct GameBoy {
    cpu: Cpu,
    bus: MemoryBus,
    gpu: Gpu,
    rom_loaded: bool,
}

impl GameBoy {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            bus: MemoryBus::new(),
            gpu: Gpu::new(),
            rom_loaded: false,
        }
    }
}
