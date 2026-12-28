pub mod bus;
pub mod cartridge;
pub mod cpu;
pub mod riot;
pub mod tia;

use crate::consoles::atari2600::bus::AtariBus;
use crate::consoles::atari2600::cpu::Cpu6507;
use crate::consoles::atari2600::tia::VISIBLE_HEIGHT;
use crate::core::Console;
use crate::state_codec::{StateReader, StateWriter};

const ATARI_STATE_MAGIC: &[u8; 8] = b"RBX_A261";
const SCREEN_WIDTH: usize = 160;
const MAX_CPU_CYCLES_PER_FRAME: u32 = 25_500;

pub struct Atari2600 {
    cpu: Cpu6507,
    bus: AtariBus,
}

impl Default for Atari2600 {
    fn default() -> Self {
        Self::new()
    }
}

impl Atari2600 {
    pub fn new() -> Self {
        let mut sys = Self {
            cpu: Cpu6507::new(),
            bus: AtariBus::new(),
        };
        sys.reset();
        sys
    }

    pub fn reset(&mut self) {
        self.bus.reset();
        self.cpu.reset(&mut self.bus);
    }
}

impl Console for Atari2600 {
    fn name(&self) -> &'static str {
        "Atari 2600"
    }

    fn tick_frame(&mut self) {
        self.bus.tia.frame_complete = false;
        let mut cycles_ran = 0u32;

        while !self.bus.tia.frame_complete && cycles_ran < MAX_CPU_CYCLES_PER_FRAME {
            let cpu_cycles = if self.bus.tia.wsync_halt {
                1
            } else {
                self.cpu.step(&mut self.bus)
            };

            self.bus.riot.step_cycles(cpu_cycles);
            self.bus.tia.step_color_clocks(cpu_cycles * 3);
            cycles_ran += cpu_cycles;
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.bus.tia.frame_buffer
    }

    fn resolution(&self) -> (usize, usize) {
        (SCREEN_WIDTH, VISIBLE_HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        let up = keys[5];
        let down = keys[8];
        let left = keys[7];
        let right = keys[9];
        let fire = keys[0] || keys[10];
        let select = keys[14];
        let reset = keys[13];

        self.bus
            .riot
            .set_inputs(up, down, left, right, reset, select);
        self.bus.tia.set_fire(fire);
        self.bus.tia.update_paddle(left, right);
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.bus.cart.load_rom(data);
        self.reset();
    }

    fn is_audio_active(&self) -> bool {
        self.bus.tia.audio.is_active()
    }

    fn drain_audio_samples(&mut self, sample_rate: u32, out: &mut Vec<f32>) {
        self.bus.tia.audio.drain_stereo(sample_rate, out);
    }

    fn save_state(&self) -> Option<Vec<u8>> {
        let mut w = StateWriter::new(ATARI_STATE_MAGIC);
        self.cpu.save_state(&mut w);
        self.bus.cart.save_state(&mut w);
        self.bus.riot.save_state(&mut w);
        self.bus.tia.save_state(&mut w);
        w.write_u8(self.bus.last_bus_value);
        Some(w.into_bytes())
    }

    fn load_state(&mut self, data: &[u8]) -> bool {
        let Some(mut r) = StateReader::new(data, ATARI_STATE_MAGIC) else {
            return false;
        };

        if !self.cpu.load_state(&mut r) {
            return false;
        }
        if !self.bus.cart.load_state(&mut r) {
            return false;
        }
        if !self.bus.riot.load_state(&mut r) {
            return false;
        }
        if !self.bus.tia.load_state(&mut r) {
            return false;
        }
        let Some(last_bus) = r.read_u8() else {
            return false;
        };
        if !r.is_eof() {
            return false;
        }

        self.bus.last_bus_value = last_bus;
        true
    }
}
