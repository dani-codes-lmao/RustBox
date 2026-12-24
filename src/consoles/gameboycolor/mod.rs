mod cpu;
mod gpu;
mod memory;

use crate::core::Console;
use cpu::CgbCpu;
use gpu::{CgbGpu, GBC_HEIGHT, GBC_WIDTH};
use memory::CgbMemoryBus;

pub struct GameBoyColor {
    cpu: CgbCpu,
    bus: CgbMemoryBus,
    gpu: CgbGpu,
    rom_loaded: bool,
}

impl GameBoyColor {
    pub fn new() -> Self {
        Self {
            cpu: CgbCpu::new(),
            bus: CgbMemoryBus::new(),
            gpu: CgbGpu::new(),
            rom_loaded: false,
        }
    }
}

impl Console for GameBoyColor {
    fn name(&self) -> &'static str {
        if self.bus.double_speed {
            "Game Boy Color (2x)"
        } else {
            "Game Boy Color"
        }
    }

    fn tick_frame(&mut self) {
        if !self.rom_loaded {
            return;
        }

        // In CGB Double Speed mode, CPU & Timer run at 8.38 MHz (140,448 T-cycles/frame)
        // while GPU & APU remain locked to real-time 4.19 MHz (70,224 dot/base cycles/frame).
        let target_cycles = if self.bus.double_speed { 140_448 } else { 70_224 };
        let mut cycles_this_frame = 0;

        while cycles_this_frame < target_cycles {
            let cpu_cycles = self.cpu.step(&mut self.bus);

            if self.bus.timer.step(cpu_cycles) {
                let if_reg = self.bus.read_byte(0xFF0F);
                self.bus.write_byte(0xFF0F, if_reg | 0x04);
            }

            let base_cycles = if self.bus.double_speed {
                cpu_cycles / 2
            } else {
                cpu_cycles
            };

            self.gpu.step(base_cycles, &mut self.bus);
            self.bus.apu.step(base_cycles);
            cycles_this_frame += cpu_cycles;
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.gpu.framebuffer
    }

    fn resolution(&self) -> (usize, usize) {
        (GBC_WIDTH, GBC_HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.bus.keys = *keys;
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.bus.load_rom(data);
        self.cpu.init_cgb_state(self.bus.cgb_mode);
        self.rom_loaded = true;
    }

    fn set_palette(&mut self, palette: [u32; 4]) {
        self.gpu.set_dmg_fallback_palette(palette);
    }

    fn drain_audio_samples(&mut self, sample_rate: u32, out: &mut Vec<f32>) {
        self.bus.apu.set_sample_rate(sample_rate);
        self.bus.apu.drain_samples(out);
    }
}
