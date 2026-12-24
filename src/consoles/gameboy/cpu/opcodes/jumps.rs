use super::super::super::memory::MemoryBus;
use super::super::registers::{FLAG_C, FLAG_Z};
use super::super::Cpu;

impl Cpu {
    fn check_cond(&self, cc: u8) -> bool {
        match cc {
            0 => !self.regs.flag(FLAG_Z),
            1 => self.regs.flag(FLAG_Z),
            2 => !self.regs.flag(FLAG_C),
            3 => self.regs.flag(FLAG_C),
            _ => false,
        }
    }

    pub(super) fn exec_jump(&mut self, bus: &mut MemoryBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0xC3 => { self.regs.pc = self.fetch_word(bus); 16 }
            0xE9 => { self.regs.pc = self.regs.hl(); 4 }
            0xC2 | 0xCA | 0xD2 | 0xDA => {
                let target = self.fetch_word(bus);
                if self.check_cond((op >> 3) & 0x03) { self.regs.pc = target; 16 } else { 12 }
            }
            0x18 => {
                let offset = self.fetch_byte(bus) as i8 as i16 as u16;
                self.regs.pc = self.regs.pc.wrapping_add(offset);
                12
            }
            0x20 | 0x28 | 0x30 | 0x38 => {
                let offset = self.fetch_byte(bus) as i8 as i16 as u16;
                if self.check_cond((op >> 3) & 0x03) {
                    self.regs.pc = self.regs.pc.wrapping_add(offset);
                    12
                } else { 8 }
            }
            0xCD => {
                let target = self.fetch_word(bus);
                self.push(bus, self.regs.pc);
                self.regs.pc = target;
                24
            }
            0xC4 | 0xCC | 0xD4 | 0xDC => {
                let target = self.fetch_word(bus);
                if self.check_cond((op >> 3) & 0x03) {
                    self.push(bus, self.regs.pc);
                    self.regs.pc = target;
                    24
                } else { 12 }
            }
            0xC9 => { self.regs.pc = self.pop(bus); 16 }
            0xD9 => { self.regs.pc = self.pop(bus); self.ime = true; 16 }
            0xC0 | 0xC8 | 0xD0 | 0xD8 => {
                if self.check_cond((op >> 3) & 0x03) { self.regs.pc = self.pop(bus); 20 } else { 8 }
            }
            0xC7 | 0xCF | 0xD7 | 0xDF | 0xE7 | 0xEF | 0xF7 | 0xFF => {
                self.push(bus, self.regs.pc);
                self.regs.pc = (op & 0x38) as u16;
                16
            }
            _ => return None,
        };
        Some(cycles)
    }
}
