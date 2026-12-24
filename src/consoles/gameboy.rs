use crate::core::Console;

const GB_WIDTH: usize = 160;
const GB_HEIGHT: usize = 144;

pub struct GameBoy {
    rom: Vec<u8>,
    vram: [u8; 0x2000],
    wram: [u8; 0x2000],
    a: u8,
    f: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    sp: u16,
    pc: u16,
    display: [u32; GB_WIDTH * GB_HEIGHT],
    keys: [bool; 16],
    rom_loaded: bool,
}

impl GameBoy {
    pub fn new() -> Self {
        Self {
            rom: vec![0; 0x8000],
            vram: [0; 0x2000],
            wram: [0; 0x2000],
            a: 0x01,
            f: 0xB0,
            b: 0x00,
            c: 0x13,
            d: 0x00,
            e: 0xD8,
            h: 0x01,
            l: 0x4D,
            sp: 0xFFFE,
            pc: 0x0100,
            display: [0x9BBC0F; GB_WIDTH * GB_HEIGHT],
            keys: [false; 16],
            rom_loaded: false,
        }
    }

    fn read_byte(&self, addr: u16) -> u8 {
        let idx = addr as usize;
        if idx < self.rom.len() {
            self.rom[idx]
        } else {
            0xFF
        }
    }

    fn step_cpu(&mut self) {
        if !self.rom_loaded {
            return;
        }

        let opcode = self.read_byte(self.pc);
        self.pc = self.pc.wrapping_add(1);

        match opcode {
            0x00 => {} // NOP
            0xC3 => {
                // JP nn
                let lo = self.read_byte(self.pc) as u16;
                let hi = self.read_byte(self.pc.wrapping_add(1)) as u16;
                self.pc = (hi << 8) | lo;
            }
            _ => {}
        }
    }
}

impl Console for GameBoy {
    fn name(&self) -> &'static str {
        "Game Boy (DMG)"
    }

    fn tick_frame(&mut self) {
        for _ in 0..17556 {
            self.step_cpu();
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.display
    }

    fn resolution(&self) -> (usize, usize) {
        (GB_WIDTH, GB_HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.keys = *keys;
    }

    fn load_rom(&mut self, data: &[u8]) {
        self.rom = data.to_vec();
        self.pc = 0x0100;
        self.rom_loaded = true;
    }
}
