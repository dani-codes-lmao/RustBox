mod apu;
mod bus;
mod cartridge;
mod cpu;
mod ppu;

use crate::core::Console;
use crate::state_codec::{StateReader, StateWriter};
use bus::NesBus;
use cpu::Cpu6502;
use ppu::{NES_HEIGHT, NES_WIDTH};

const NES_STATE_MAGIC: [u8; 8] = *b"RBX_NES\x01";

pub struct Nes {
    cpu: Cpu6502,
    bus: NesBus,
    rom_loaded: bool,
}

impl Nes {
    pub fn new() -> Self {
        Self {
            cpu: Cpu6502::new(),
            bus: NesBus::new(),
            rom_loaded: false,
        }
    }
}

impl Console for Nes {
    fn name(&self) -> &'static str {
        "Nintendo (NES)"
    }

    fn tick_frame(&mut self) {
        if !self.rom_loaded {
            return;
        }

        let mut cycles_this_frame: u32 = 0;
        while cycles_this_frame < 29_780 {
            let mut cpu_cycles = self.cpu.step(&mut self.bus);
            if self.bus.dma_cycles > 0 {
                cpu_cycles += self.bus.dma_cycles;
                self.bus.dma_cycles = 0;
            }
            if self.bus.ppu.nmi_pending {
                self.bus.ppu.nmi_pending = false;
                cpu_cycles += self.cpu.trigger_nmi(&mut self.bus);
            }
            self.bus.ppu.step(cpu_cycles * 3, &self.bus.cart);
            if self.bus.ppu.nmi_pending {
                self.bus.ppu.nmi_pending = false;
                let nmi_cycles = self.cpu.trigger_nmi(&mut self.bus);
                self.bus.ppu.step(nmi_cycles * 3, &self.bus.cart);
                cpu_cycles += nmi_cycles;
            }
            self.bus.apu.step(cpu_cycles);
            cycles_this_frame += cpu_cycles;
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.bus.ppu.framebuffer
    }

    fn resolution(&self) -> (usize, usize) {
        (NES_WIDTH, NES_HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.bus.keys = *keys;
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.bus.load_rom(data);
        self.cpu.reset(&mut self.bus);
        self.rom_loaded = true;
    }

    fn drain_audio_samples(&mut self, sample_rate: u32, out: &mut Vec<f32>) {
        self.bus.apu.set_sample_rate(sample_rate);
        self.bus.apu.drain_samples(out);
    }

    fn has_battery_save(&self) -> bool {
        self.rom_loaded && self.bus.cart.has_battery
    }

    fn is_save_dirty(&self) -> bool {
        self.bus.cart.prg_ram_dirty
    }

    fn clear_save_dirty(&mut self) {
        self.bus.cart.prg_ram_dirty = false;
    }

    fn export_save_data(&self) -> Option<Vec<u8>> {
        if !self.has_battery_save() {
            return None;
        }
        Some(self.bus.cart.prg_ram.clone())
    }

    fn import_save_data(&mut self, data: &[u8]) {
        let len = data.len().min(self.bus.cart.prg_ram.len());
        self.bus.cart.prg_ram[..len].copy_from_slice(&data[..len]);
        self.bus.cart.prg_ram_dirty = false;
    }

    fn save_state(&self) -> Option<Vec<u8>> {
        if !self.rom_loaded {
            return None;
        }
        let mut w = StateWriter::new(&NES_STATE_MAGIC);
        self.cpu.write_state(&mut w);
        self.bus.write_state(&mut w);
        Some(w.into_bytes())
    }

    fn load_state(&mut self, data: &[u8]) -> bool {
        if !self.rom_loaded {
            return false;
        }
        let Some(mut r) = StateReader::new(data, &NES_STATE_MAGIC) else {
            return false;
        };
        if self.cpu.read_state(&mut r).is_none() {
            return false;
        }
        if self.bus.read_state(&mut r).is_none() {
            return false;
        }
        true
    }
}
