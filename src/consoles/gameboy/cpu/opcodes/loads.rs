use super::super::super::memory::MemoryBus;
use super::super::registers::{FLAG_C, FLAG_H};
use super::super::Cpu;

impl Cpu {
    pub(super) fn exec_load(&mut self, bus: &mut MemoryBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0x01 => { let v = self.fetch_word(bus); self.regs.set_bc(v); 12 }
            0x11 => { let v = self.fetch_word(bus); self.regs.set_de(v); 12 }
            0x21 => { let v = self.fetch_word(bus); self.regs.set_hl(v); 12 }
            0x31 => { self.regs.sp = self.fetch_word(bus); 12 }
            0x08 => { let a = self.fetch_word(bus); bus.write_word(a, self.regs.sp); 20 }
            0xF9 => { self.regs.sp = self.regs.hl(); 8 }
            0xF8 => {
                let offset = self.fetch_byte(bus) as i8 as i16 as u16;
                let res = self.regs.sp.wrapping_add(offset);
                self.regs.f = 0;
                self.regs.set_flag(FLAG_H, ((self.regs.sp & 0x0F) + (offset & 0x0F)) > 0x0F);
                self.regs.set_flag(FLAG_C, ((self.regs.sp & 0xFF) + (offset & 0xFF)) > 0xFF);
                self.regs.set_hl(res);
                12
            }

            0x02 => { bus.write_byte(self.regs.bc(), self.regs.a); 8 }
            0x12 => { bus.write_byte(self.regs.de(), self.regs.a); 8 }
            0x22 => { let hl = self.regs.hl(); bus.write_byte(hl, self.regs.a); self.regs.set_hl(hl.wrapping_add(1)); 8 }
            0x32 => { let hl = self.regs.hl(); bus.write_byte(hl, self.regs.a); self.regs.set_hl(hl.wrapping_sub(1)); 8 }
            0x0A => { self.regs.a = bus.read_byte(self.regs.bc()); 8 }
            0x1A => { self.regs.a = bus.read_byte(self.regs.de()); 8 }
            0x2A => { let hl = self.regs.hl(); self.regs.a = bus.read_byte(hl); self.regs.set_hl(hl.wrapping_add(1)); 8 }
            0x3A => { let hl = self.regs.hl(); self.regs.a = bus.read_byte(hl); self.regs.set_hl(hl.wrapping_sub(1)); 8 }

            0xE0 => { let a = 0xFF00 | (self.fetch_byte(bus) as u16); bus.write_byte(a, self.regs.a); 12 }
            0xF0 => { let a = 0xFF00 | (self.fetch_byte(bus) as u16); self.regs.a = bus.read_byte(a); 12 }
            0xE2 => { bus.write_byte(0xFF00 | (self.regs.c as u16), self.regs.a); 8 }
            0xF2 => { self.regs.a = bus.read_byte(0xFF00 | (self.regs.c as u16)); 8 }
            0xEA => { let a = self.fetch_word(bus); bus.write_byte(a, self.regs.a); 16 }
            0xFA => { let a = self.fetch_word(bus); self.regs.a = bus.read_byte(a); 16 }

            0x06 | 0x0E | 0x16 | 0x1E | 0x26 | 0x2E | 0x36 | 0x3E => {
                let dst = (op >> 3) & 0x07;
                let val = self.fetch_byte(bus);
                self.regs.set_r8(dst, val, bus);
                if dst == 6 { 12 } else { 8 }
            }
            0x40..=0x7F if op != 0x76 => {
                let dst = (op >> 3) & 0x07;
                let src = op & 0x07;
                let val = self.regs.get_r8(src, bus);
                self.regs.set_r8(dst, val, bus);
                if dst == 6 || src == 6 { 8 } else { 4 }
            }
            _ => return None,
        };
        Some(cycles)
    }
}
