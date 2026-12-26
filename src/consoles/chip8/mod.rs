mod cpu;
mod memory;

use crate::core::Console;
use crate::state_codec::{StateReader, StateWriter};
use cpu::{Cpu, HEIGHT, WIDTH};
use memory::Memory;

const CHIP8_STATE_MAGIC: &[u8; 8] = b"RBX_CH81";

pub struct Chip8 {
    cpu: Cpu,
    memory: Memory,
    display: [u32; WIDTH * HEIGHT],
    frame_buffer: [u32; WIDTH * HEIGHT],
    palette: [u32; 2],
    rom_loaded: bool,
}

impl Chip8 {
    pub fn new() -> Self {
        Self {
            cpu: Cpu::new(),
            memory: Memory::new(),
            display: [0; WIDTH * HEIGHT],
            frame_buffer: [0; WIDTH * HEIGHT],
            palette: [0x000000, 0xFFFFFF],
            rom_loaded: false,
        }
    }

    fn refresh_frame_buffer(&mut self) {
        let bg = self.palette[0];
        let fg = self.palette[1];
        for (dst, &src) in self.frame_buffer.iter_mut().zip(self.display.iter()) {
            *dst = if src != 0 { fg } else { bg };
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
        self.refresh_frame_buffer();
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.frame_buffer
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
        self.display.fill(0);
        self.rom_loaded = true;
        self.refresh_frame_buffer();
    }

    fn set_palette(&mut self, palette: [u32; 4]) {
        self.palette = [palette[0], palette[1]];
        self.refresh_frame_buffer();
    }

    fn is_audio_active(&self) -> bool {
        self.rom_loaded && self.cpu.sound_timer > 0
    }

    fn save_state(&self) -> Option<Vec<u8>> {
        if !self.rom_loaded {
            return None;
        }
        let mut w = StateWriter::new(CHIP8_STATE_MAGIC);
        self.cpu.write_state(&mut w);
        self.memory.write_state(&mut w);
        w.write_u32_slice(&self.display);
        Some(w.into_bytes())
    }

    fn load_state(&mut self, data: &[u8]) -> bool {
        if !self.rom_loaded {
            return false;
        }
        let Some(mut r) = StateReader::new(data, CHIP8_STATE_MAGIC) else {
            return false;
        };
        if self.cpu.read_state(&mut r).is_none() {
            return false;
        }
        if self.memory.read_state(&mut r).is_none() {
            return false;
        }
        if r.read_u32_slice_into(&mut self.display).is_none() {
            return false;
        }
        if !r.is_eof() {
            return false;
        }
        self.refresh_frame_buffer();
        true
    }
}
