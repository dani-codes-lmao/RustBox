use super::super::super::memory::MemoryBus;
use super::super::registers::{FLAG_C, FLAG_H};
use super::super::Cpu;

impl Cpu {
    pub(super) fn exec_stack(&mut self, bus: &mut MemoryBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0xC5 => { self.push(bus, self.regs.bc()); 16 }
            0xD5 => { self.push(bus, self.regs.de()); 16 }
            0xE5 => { self.push(bus, self.regs.hl()); 16 }
            0xF5 => { self.push(bus, self.regs.af()); 16 }
            0xC1 => { let v = self.pop(bus); self.regs.set_bc(v); 12 }
            0xD1 => { let v = self.pop(bus); self.regs.set_de(v); 12 }
            0xE1 => { let v = self.pop(bus); self.regs.set_hl(v); 12 }
            0xF1 => { let v = self.pop(bus); self.regs.set_af(v); 12 }
            0xE8 => {
                let offset = self.fetch_byte(bus) as i8 as i16 as u16;
                self.regs.f = 0;
                self.regs.set_flag(FLAG_H, ((self.regs.sp & 0x0F) + (offset & 0x0F)) > 0x0F);
                self.regs.set_flag(FLAG_C, ((self.regs.sp & 0xFF) + (offset & 0xFF)) > 0xFF);
                self.regs.sp = self.regs.sp.wrapping_add(offset);
                16
            }
            _ => return None,
        };
        Some(cycles)
    }
}
