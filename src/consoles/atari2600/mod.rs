mod bus;
mod cartridge;
mod cpu;
mod riot;
mod tia;

use crate::core::Console;
use crate::state_codec::{StateReader, StateWriter};
use bus::AtariBus;
use cpu::Cpu6507;
use tia::{ATARI_HEIGHT, ATARI_WIDTH};

const ATARI_STATE_MAGIC: &[u8; 8] = b"RBX_A261";

pub struct Atari2600 {
    cpu: Cpu6507,
    bus: AtariBus,
    rom_loaded: bool,
}

impl Atari2600 {
    pub fn new() -> Self {
        Self {
            cpu: Cpu6507::new(),
            bus: AtariBus::new(),
            rom_loaded: false,
        }
    }
}

impl Console for Atari2600 {
    fn name(&self) -> &'static str {
        "Atari 2600"
    }

    fn tick_frame(&mut self) {
        if !self.rom_loaded {
            return;
        }

        let mut scanlines_done = 0u32;
        while scanlines_done < 262 {
            let cpu_cycles = if self.bus.tia.wsync_halted {
                self.bus.tia.wsync_halted = false;
                let clocks_left = 228u32.saturating_sub(self.bus.tia.color_clock);
                (clocks_left + 2) / 3
            } else {
                self.cpu.step(&mut self.bus)
            };

            self.bus.riot.step_timer(cpu_cycles);
            let completed_lines = self.bus.tia.step_color_clocks(cpu_cycles * 3);
            if completed_lines > 0 {
                self.bus.tia.wsync_halted = false;
                scanlines_done += completed_lines;
            }
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.bus.tia.framebuffer
    }

    fn resolution(&self) -> (usize, usize) {
        (ATARI_WIDTH, ATARI_HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.bus.riot.set_keys(keys);
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.bus.load_rom(data);
        self.cpu.reset(&self.bus);
        self.rom_loaded = true;
    }

    fn drain_audio_samples(&mut self, sample_rate: u32, out: &mut Vec<f32>) {
        self.bus.tia.audio.set_sample_rate(sample_rate);
        self.bus.tia.audio.drain_samples(out);
    }

    fn save_state(&self) -> Option<Vec<u8>> {
        if !self.rom_loaded {
            return None;
        }
        let mut w = StateWriter::new(ATARI_STATE_MAGIC);
        self.cpu.write_state(&mut w);
        self.bus.write_state(&mut w);
        Some(w.into_bytes())
    }

    fn load_state(&mut self, data: &[u8]) -> bool {
        if !self.rom_loaded {
            return false;
        }
        let Some(mut r) = StateReader::new(data, ATARI_STATE_MAGIC) else {
            return false;
        };
        if self.cpu.read_state(&mut r).is_none() {
            return false;
        }
        if self.bus.read_state(&mut r).is_none() {
            return false;
        }
        r.is_eof()
    }
}
