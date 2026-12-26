mod alu;
mod cb;
mod opcodes;
pub mod registers;

use super::memory::CgbMemoryBus;
use crate::state_codec::{StateReader, StateWriter};
use registers::CgbRegisters;

pub struct CgbCpu {
    pub regs: CgbRegisters,
    pub ime: bool,
    pub halted: bool,
}

impl CgbCpu {
    pub fn new() -> Self {
        Self {
            regs: CgbRegisters::new(true),
            ime: false,
            halted: false,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.regs.a);
        w.write_u8(self.regs.f);
        w.write_u8(self.regs.b);
        w.write_u8(self.regs.c);
        w.write_u8(self.regs.d);
        w.write_u8(self.regs.e);
        w.write_u8(self.regs.h);
        w.write_u8(self.regs.l);
        w.write_u16(self.regs.sp);
        w.write_u16(self.regs.pc);
        w.write_bool(self.ime);
        w.write_bool(self.halted);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.regs.a = r.read_u8()?;
        self.regs.f = r.read_u8()?;
        self.regs.b = r.read_u8()?;
        self.regs.c = r.read_u8()?;
        self.regs.d = r.read_u8()?;
        self.regs.e = r.read_u8()?;
        self.regs.h = r.read_u8()?;
        self.regs.l = r.read_u8()?;
        self.regs.sp = r.read_u16()?;
        self.regs.pc = r.read_u16()?;
        self.ime = r.read_bool()?;
        self.halted = r.read_bool()?;
        Some(())
    }

    pub fn init_cgb_state(&mut self, cgb_mode: bool) {
        self.regs = CgbRegisters::new(cgb_mode);
        self.ime = false;
        self.halted = false;
    }

    pub fn fetch_byte(&mut self, bus: &CgbMemoryBus) -> u8 {
        let b = bus.read_byte(self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(1);
        b
    }

    pub fn fetch_word(&mut self, bus: &CgbMemoryBus) -> u16 {
        let w = bus.read_word(self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(2);
        w
    }

    pub fn push(&mut self, bus: &mut CgbMemoryBus, val: u16) {
        self.regs.sp = self.regs.sp.wrapping_sub(2);
        bus.write_word(self.regs.sp, val);
    }

    pub fn pop(&mut self, bus: &CgbMemoryBus) -> u16 {
        let val = bus.read_word(self.regs.sp);
        self.regs.sp = self.regs.sp.wrapping_add(2);
        val
    }

    fn handle_interrupts(&mut self, bus: &mut CgbMemoryBus) -> u32 {
        let pending = bus.ie & bus.read_byte(0xFF0F) & 0x1F;
        if pending != 0 {
            self.halted = false;
            if self.ime {
                for bit in 0..5u8 {
                    if (pending & (1 << bit)) != 0 {
                        self.ime = false;
                        let if_reg = bus.read_byte(0xFF0F);
                        bus.write_byte(0xFF0F, if_reg & !(1 << bit));
                        self.push(bus, self.regs.pc);
                        self.regs.pc = 0x0040 + (bit as u16) * 8;
                        return 20;
                    }
                }
            }
        }
        0
    }

    pub fn step(&mut self, bus: &mut CgbMemoryBus) -> u32 {
        let int_cycles = self.handle_interrupts(bus);
        if int_cycles > 0 {
            return int_cycles;
        }
        if self.halted {
            return 4;
        }

        let op = self.fetch_byte(bus);
        self.execute(bus, op)
    }
}
