mod cpu;
mod memory;

use crate::core::Console;
use cpu::{Cpu, HEIGHT, WIDTH};
use memory::Memory;

pub struct Chip8 {
    cpu: Cpu,
    memory: Memory,
    display: [u32; WIDTH * HEIGHT],
    rom_loaded: bool,
}

impl Chip8 {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            memory: Memory::new(),
            display: [0; WIDTH * HEIGHT],
            rom_loaded: false,
        }
    }
}

impl Console for Chip8 {
    fn name(&self) -> &'static str {
        "CHIP-8"
    }

    fn tick_frame(&mut self) {
        if !self.rom_loaded {
            return;
        }
        for _ in 0..10 {
            self.cpu.step(&mut self.memory, &mut self.display);
        }
        self.cpu.tick_timers();
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.display
    }

    fn resolution(&self) -> (usize, usize) {
        (WIDTH, HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.memory.keys = *keys;
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.memory.load_rom(data);
        self.cpu.pc = 0x200;
        self.rom_loaded = true;
    }
}
