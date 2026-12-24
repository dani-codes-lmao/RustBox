use super::super::super::memory::CgbMemoryBus;
use super::super::CgbCpu;

impl CgbCpu {
    pub fn exec_jump(&mut self, bus: &mut CgbMemoryBus, op: u8) -> Option<u32> {
        let cycles = match op {
            // Relative jumps (JR)
            0x18 | 0x20 | 0x28 | 0x30 | 0x38 => {
                let offset = self.fetch_byte(bus) as i8 as i16;
                let cond = match op {
                    0x18 => true,
                    0x20 => !self.regs.z(),
                    0x28 => self.regs.z(),
                    0x30 => !self.regs.c_flag(),
                    _ => self.regs.c_flag(),
                };
                if cond {
                    self.regs.pc = self.regs.pc.wrapping_add(offset as u16);
                    12
                } else {
                    8
                }
            }

            // Absolute jumps (JP)
            0xC3 | 0xC2 | 0xCA | 0xD2 | 0xDA => {
                let addr = self.fetch_word(bus);
                let cond = match op {
                    0xC3 => true,
                    0xC2 => !self.regs.z(),
                    0xCA => self.regs.z(),
                    0xD2 => !self.regs.c_flag(),
                    _ => self.regs.c_flag(),
                };
                if cond {
                    self.regs.pc = addr;
                    16
                } else {
                    12
                }
            }
            0xE9 => {
                self.regs.pc = self.regs.hl();
                4
            }

            // Subroutines (CALL)
            0xCD | 0xC4 | 0xCC | 0xD4 | 0xDC => {
                let addr = self.fetch_word(bus);
                let cond = match op {
                    0xCD => true,
                    0xC4 => !self.regs.z(),
                    0xCC => self.regs.z(),
                    0xD4 => !self.regs.c_flag(),
                    _ => self.regs.c_flag(),
                };
                if cond {
                    self.push(bus, self.regs.pc);
                    self.regs.pc = addr;
                    24
                } else {
                    12
                }
            }

            // Returns (RET / RETI)
            0xC9 => {
                self.regs.pc = self.pop(bus);
                16
            }
            0xD9 => {
                self.regs.pc = self.pop(bus);
                self.ime = true;
                16
            }
            0xC0 | 0xC8 | 0xD0 | 0xD8 => {
                let cond = match op {
                    0xC0 => !self.regs.z(),
                    0xC8 => self.regs.z(),
                    0xD0 => !self.regs.c_flag(),
                    _ => self.regs.c_flag(),
                };
                if cond {
                    self.regs.pc = self.pop(bus);
                    20
                } else {
                    8
                }
            }

            // Restart vectors (RST)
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
