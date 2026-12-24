use super::super::super::memory::CgbMemoryBus;
use super::super::CgbCpu;

impl CgbCpu {
    pub fn exec_stack(&mut self, bus: &mut CgbMemoryBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0xC5 => { self.push(bus, self.regs.bc()); 16 }
            0xD5 => { self.push(bus, self.regs.de()); 16 }
            0xE5 => { self.push(bus, self.regs.hl()); 16 }
            0xF5 => { self.push(bus, self.regs.af()); 16 }

            0xC1 => { let w = self.pop(bus); self.regs.set_bc(w); 12 }
            0xD1 => { let w = self.pop(bus); self.regs.set_de(w); 12 }
            0xE1 => { let w = self.pop(bus); self.regs.set_hl(w); 12 }
            0xF1 => { let w = self.pop(bus); self.regs.set_af(w); 12 }

            0xE8 => {
                let e = self.fetch_byte(bus) as i8 as i16 as u16;
                let sp = self.regs.sp;
                let h = ((sp & 0x0F) + (e & 0x0F)) > 0x0F;
                let cy = ((sp & 0xFF) + (e & 0xFF)) > 0xFF;
                self.regs.sp = sp.wrapping_add(e);
                self.regs.set_flags(false, false, h, cy);
                16
            }

            _ => return None,
        };
        Some(cycles)
    }
}
