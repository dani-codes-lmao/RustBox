mod cpu;
mod memory;
mod ppu;

use crate::core::Console;
use cpu::Cpu;
use memory::MemoryBus;
use ppu::{Ppu, GB_HEIGHT, GB_WIDTH};

pub struct GameBoy {
    cpu: Cpu,
    bus: MemoryBus,
    ppu: Ppu,
    rom_loaded: bool,
}

impl GameBoy {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            bus: MemoryBus::new(),
            ppu: Ppu::new(),
            rom_loaded: false,
        }
    }
}

impl Console for GameBoy {
    fn name(&self) -> &'static str {
        "Game Boy (DMG)"
    }

    fn tick_frame(&mut self) {
        if !self.rom_loaded {
            return;
        }

        // 70,224 T-cycles per 59.7Hz frame
        let mut cycles_this_frame = 0;
        while cycles_this_frame < 70224 {
            let cycles = self.cpu.step(&mut self.bus);
            self.ppu.step(cycles, &mut self.bus);
            cycles_this_frame += cycles;
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.ppu.framebuffer
    }

    fn resolution(&self) -> (usize, usize) {
        (GB_WIDTH, GB_HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.bus.keys = *keys;
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.bus.load_rom(data);
        self.cpu.pc = 0x0100;
        self.rom_loaded = true;
    }
}
