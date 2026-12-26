use crate::state_codec::{StateReader, StateWriter};

const FONTSET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0,
    0x20, 0x60, 0x20, 0x20, 0x70,
    0xF0, 0x10, 0xF0, 0x80, 0xF0,
    0xF0, 0x10, 0xF0, 0x10, 0xF0,
    0x90, 0x90, 0xF0, 0x10, 0x10,
    0xF0, 0x80, 0xF0, 0x10, 0xF0,
    0xF0, 0x80, 0xF0, 0x90, 0xF0,
    0xF0, 0x10, 0x20, 0x40, 0x40,
    0xF0, 0x90, 0xF0, 0x90, 0xF0,
    0xF0, 0x90, 0xF0, 0x10, 0xF0,
    0xF0, 0x90, 0xF0, 0x90, 0x90,
    0xE0, 0x90, 0xE0, 0x90, 0xE0,
    0xF0, 0x80, 0x80, 0x80, 0xF0,
    0xE0, 0x90, 0x90, 0x90, 0xE0,
    0xF0, 0x80, 0xF0, 0x80, 0xF0,
    0xF0, 0x80, 0xF0, 0x80, 0x80,
];

pub struct Memory {
    ram: [u8; 4096],
    pub keys: [bool; 16],
}

impl Memory {
    pub fn new() -> Self {
        let mut ram = [0; 4096];
        ram[0x050..0x050 + 80].copy_from_slice(&FONTSET);
        Self {
            ram,
            keys: [false; 16],
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.ram);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.ram)
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        self.ram[(addr as usize) & 0x0FFF]
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        self.ram[(addr as usize) & 0x0FFF] = val;
    }

    pub fn read_word(&self, addr: u16) -> u16 {
        let hi = self.read_byte(addr) as u16;
        let lo = self.read_byte(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        let start = 0x200;
        let max_len = self.ram.len() - start;
        let len = data.len().min(max_len);
        self.ram[start..start + len].copy_from_slice(&data[..len]);
    }
}
