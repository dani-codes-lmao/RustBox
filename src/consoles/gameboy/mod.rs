pub mod apu;
mod cpu;
mod gpu;
mod memory;
pub mod timer;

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
            if self.bus.timer.step(cycles) {
                let if_reg = self.bus.read_byte(0xFF0F);
                self.bus.write_byte(0xFF0F, if_reg | 0x04);
            }
            self.gpu.step(cycles, &mut self.bus);
            self.bus.apu.step(cycles);
            cycles_this_frame += cycles;
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.gpu.framebuffer
    }

    fn resolution(&self) -> (usize, usize) {
        (GB_WIDTH, GB_HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.bus.keys = *keys;
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.bus.load_rom(data);
        self.cpu.regs.pc = 0x0100;
        self.rom_loaded = true;
    }

    fn set_palette(&mut self, palette: [u32; 4]) {
        self.gpu.set_palette(palette);
    }

    fn drain_audio_samples(&mut self, sample_rate: u32, out: &mut Vec<f32>) {
        self.bus.apu.set_sample_rate(sample_rate);
        self.bus.apu.drain_samples(out);
    }
}
