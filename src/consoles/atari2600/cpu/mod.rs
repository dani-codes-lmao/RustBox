mod addressing;
mod opcodes;

use super::bus::AtariBus;
use crate::state_codec::{StateReader, StateWriter};

pub const FLAG_C: u8 = 0x01;
pub const FLAG_Z: u8 = 0x02;
pub const FLAG_I: u8 = 0x04;
pub const FLAG_D: u8 = 0x08;
pub const FLAG_B: u8 = 0x10;
pub const FLAG_U: u8 = 0x20;
pub const FLAG_V: u8 = 0x40;
pub const FLAG_N: u8 = 0x80;

pub struct Cpu6507 {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub status: u8,
}

impl Cpu6507 {
    pub fn new() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xFD,
            pc: 0xF000,
            status: FLAG_I | FLAG_U,
        }
    }

    pub fn reset(&mut self, bus: &AtariBus) {
        self.a = 0;
        self.x = 0;
        self.y = 0;
        self.sp = 0xFD;
        self.status = FLAG_I | FLAG_U;
        self.pc = bus.peek_word(0xFFFC);
    }

    pub fn set_flag(&mut self, flag: u8, cond: bool) {
        if cond {
            self.status |= flag;
        } else {
            self.status &= !flag;
        }
    }

    pub fn get_flag(&self, flag: u8) -> bool {
        (self.status & flag) != 0
    }

    pub fn update_zn(&mut self, val: u8) {
        self.set_flag(FLAG_Z, val == 0);
        self.set_flag(FLAG_N, (val & 0x80) != 0);
    }

    pub fn fetch_byte(&mut self, bus: &mut AtariBus) -> u8 {
        let val = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        val
    }

    pub fn fetch_word(&mut self, bus: &mut AtariBus) -> u16 {
        let lo = self.fetch_byte(bus) as u16;
        let hi = self.fetch_byte(bus) as u16;
        (hi << 8) | lo
    }

    pub fn push_byte(&mut self, bus: &mut AtariBus, val: u8) {
        bus.write(0x0100 | (self.sp as u16), val);
        self.sp = self.sp.wrapping_sub(1);
    }

    pub fn pop_byte(&mut self, bus: &mut AtariBus) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        bus.read(0x0100 | (self.sp as u16))
    }

    pub fn push_word(&mut self, bus: &mut AtariBus, val: u16) {
        self.push_byte(bus, (val >> 8) as u8);
        self.push_byte(bus, (val & 0xFF) as u8);
    }

    pub fn pop_word(&mut self, bus: &mut AtariBus) -> u16 {
        let lo = self.pop_byte(bus) as u16;
        let hi = self.pop_byte(bus) as u16;
        (hi << 8) | lo
    }

    pub fn step(&mut self, bus: &mut AtariBus) -> u32 {
        let opcode = self.fetch_byte(bus);
        self.execute_opcode(bus, opcode)
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.a);
        w.write_u8(self.x);
        w.write_u8(self.y);
        w.write_u8(self.sp);
        w.write_u16(self.pc);
        w.write_u8(self.status);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.a = r.read_u8()?;
        self.x = r.read_u8()?;
        self.y = r.read_u8()?;
        self.sp = r.read_u8()?;
        self.pc = r.read_u16()?;
        self.status = r.read_u8()?;
        Some(())
    }
}
