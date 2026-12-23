use crate::core::Console;

const GB_WIDTH: usize = 160;
const GB_HEIGHT: usize = 144;

pub struct GameBoy {
    rom: Vec<u8>,
    vram: [u8; 0x2000],
    wram: [u8; 0x2000],
    // Sharp LR35902 Registers
    a: u8, f: u8,
    b: u8, c: u8,
    d: u8, e: u8,
    h: u8, l: u8,
    sp: u16,
    pc: u16,
    display: [u32; GB_WIDTH * GB_HEIGHT],
    keys: [bool; 16],
}

impl GameBoy {
    pub fn new() -> Self {
        Self {
            rom: vec![0; 0x8000],
            vram: [0; 0x2000],
            wram: [0; 0x2000],
            a: 0x01, f: 0xB0, // Post-boot ROM register values
            b: 0x00, c: 0x13,
            d: 0x00, e: 0xD8,
            h: 0x01, l: 0x4D,
            sp: 0xFFFE,
            pc: 0x0100, // Game Boy cartridge entry point
            display: [0x9BBC0F; GB_WIDTH * GB_HEIGHT], // Classic DMG green screen
            keys: [false; 16],
        }
    }

    fn step_cpu(&mut self) {
        let opcode = self.rom[self.pc as usize];
        self.pc = self.pc.wrapping_add(1);

        match opcode {
            0x00 => {} // NOP
            0xC3 => {  // JP nn (Jump to 16-bit immediate address)
                let lo = self.rom[self.pc as usize] as u16;
                let hi = self.rom[(self.pc + 1) as usize] as u16;
                self.pc = (hi << 8) | lo;
            }
            // Add Sharp LR35902 opcodes here!
            _ => {}
        }
    }
}

impl Console for GameBoy {
    fn name(&self) -> &'static str {
        "Game Boy (DMG)"
    }

    fn tick_frame(&mut self) {
        // DMG runs at ~4.19 MHz (~70,224 clock cycles per 60Hz frame)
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
    }
}
