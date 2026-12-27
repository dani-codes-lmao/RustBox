mod bus;
pub mod cartridge;
pub mod cpu;
pub mod riot;
pub mod tia;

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

        let mut scanlines_rendered = 0usize;
        let mut safety_cycles = 0usize;

        while scanlines_rendered < 262 && safety_cycles < 30_000 {
            let cpu_cycles = if self.bus.tia.wsync_halted {
                1
            } else {
                self.cpu.step(&mut self.bus)
            };

            self.bus.riot.step(cpu_cycles);

            let color_clocks = cpu_cycles * 3;
            for _ in 0..color_clocks {
                if self.bus.tia.step_color_clock() {
                    scanlines_rendered += 1;
                }
            }

            safety_cycles += cpu_cycles;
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
        self.bus.tia.set_fire_button(keys[0]);
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.bus.load_rom(data);
        self.cpu.reset(&mut self.bus);
        self.rom_loaded = true;
    }

    fn drain_audio_samples(&mut self, sample_rate: u32, out: &mut Vec<f32>) {
        self.bus.tia.audio.drain_samples(sample_rate, out);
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
