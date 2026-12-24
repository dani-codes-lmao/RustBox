use super::memory::MemoryBus;

pub struct Cpu {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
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
        }
    }

    pub fn step(&mut self, bus: &mut MemoryBus) -> u32 {
        let opcode = bus.read_byte(self.pc);
        self.pc = self.pc.wrapping_add(1);

        match opcode {
            0x00 => 4, // NOP
            0xC3 => {
                // JP nn
                let target = bus.read_word(self.pc);
                self.pc = target;
                16
            }
            0xAF => {
                // XOR A
                self.a = 0;
                self.f = 0x80; // Zero flag set
                4
            }
            // Add more Sharp LR35902 instructions here!
            _ => 4,
        }
    }
}
