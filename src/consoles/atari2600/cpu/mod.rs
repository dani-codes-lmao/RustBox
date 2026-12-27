mod addressing;
mod arithmetic;
mod control;
mod load_store;
mod logic;
mod shifts;

use crate::consoles::atari2600::bus::AtariBus;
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
    pub cycles: u64,
}

impl Default for Cpu6507 {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu6507 {
    pub fn new() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xFD,
            pc: 0x1000,
            status: FLAG_I | FLAG_U,
            cycles: 0,
        }
    }

    pub fn reset(&mut self, bus: &mut AtariBus) {
        self.a = 0;
        self.x = 0;
        self.y = 0;
        self.sp = 0xFD;
        self.status = FLAG_I | FLAG_U;
        let lo = bus.read(0x1FFC) as u16;
        let hi = bus.read(0x1FFD) as u16;
        self.pc = ((hi << 8) | lo) & 0x1FFF;
        self.cycles = 0;
    }

    #[inline]
    pub fn get_flag(&self, flag: u8) -> bool {
        (self.status & flag) != 0
    }

    #[inline]
    pub fn set_flag(&mut self, flag: u8, cond: bool) {
        if cond {
            self.status |= flag;
        } else {
            self.status &= !flag;
        }
    }

    #[inline]
    pub fn update_zn(&mut self, val: u8) {
        self.set_flag(FLAG_Z, val == 0);
        self.set_flag(FLAG_N, (val & 0x80) != 0);
    }

    #[inline]
    pub fn fetch_byte(&mut self, bus: &mut AtariBus) -> u8 {
        let val = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1) & 0x1FFF;
        val
    }

    #[inline]
    pub fn fetch_word(&mut self, bus: &mut AtariBus) -> u16 {
        let lo = self.fetch_byte(bus) as u16;
        let hi = self.fetch_byte(bus) as u16;
        (hi << 8) | lo
    }

    #[inline]
    pub fn push_byte(&mut self, bus: &mut AtariBus, val: u8) {
        let addr = 0x0100 | (self.sp as u16);
        bus.write(addr, val);
        self.sp = self.sp.wrapping_sub(1);
    }

    #[inline]
    pub fn pop_byte(&mut self, bus: &mut AtariBus) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        let addr = 0x0100 | (self.sp as u16);
        bus.read(addr)
    }

    #[inline]
    pub fn push_word(&mut self, bus: &mut AtariBus, val: u16) {
        self.push_byte(bus, (val >> 8) as u8);
        self.push_byte(bus, val as u8);
    }

    #[inline]
    pub fn pop_word(&mut self, bus: &mut AtariBus) -> u16 {
        let lo = self.pop_byte(bus) as u16;
        let hi = self.pop_byte(bus) as u16;
        (hi << 8) | lo
    }

    pub fn step(&mut self, bus: &mut AtariBus) -> u32 {
        let opcode = self.fetch_byte(bus);
        let elapsed = if let Some(c) = self.exec_load_store(opcode, bus) {
            c
        } else if let Some(c) = self.exec_arithmetic(opcode, bus) {
            c
        } else if let Some(c) = self.exec_logic(opcode, bus) {
            c
        } else if let Some(c) = self.exec_shifts(opcode, bus) {
            c
        } else if let Some(c) = self.exec_control(opcode, bus) {
            c
        } else {
            self.exec_unofficial_nop(opcode, bus)
        };
        self.cycles += elapsed as u64;
        elapsed
    }

    fn exec_unofficial_nop(&mut self, opcode: u8, bus: &mut AtariBus) -> u32 {
        use addressing::AddrMode;
        match opcode {
            // 1-byte unofficial NOPs
            0x1A | 0x3A | 0x5A | 0x7A | 0xDA | 0xFA => 2,
            // 2-byte immediate unofficial NOPs
            0x80 | 0x82 | 0x89 | 0xC2 | 0xE2 => {
                let _ = self.fetch_byte(bus);
                2
            }
            // 2-byte zero-page unofficial NOPs
            0x04 | 0x44 | 0x64 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let _ = bus.read(addr);
                3
            }
            // 2-byte zero-page,X unofficial NOPs
            0x14 | 0x34 | 0x54 | 0x74 | 0xD4 | 0xF4 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpX, bus);
                let _ = bus.read(addr);
                4
            }
            // 3-byte absolute unofficial NOP
            0x0C => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let _ = bus.read(addr);
                4
            }
            // 3-byte absolute,X unofficial NOPs
            0x1C | 0x3C | 0x5C | 0x7C | 0xDC | 0xFC => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsX, bus);
                let _ = bus.read(addr);
                4 + u32::from(crossed)
            }
            // LAX (unofficial LDA + LDX)
            0xA7 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                let val = bus.read(addr);
                self.a = val;
                self.x = val;
                self.update_zn(val);
                3
            }
            0xB7 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpY, bus);
                let val = bus.read(addr);
                self.a = val;
                self.x = val;
                self.update_zn(val);
                4
            }
            0xAF => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                let val = bus.read(addr);
                self.a = val;
                self.x = val;
                self.update_zn(val);
                4
            }
            0xBF => {
                let (addr, crossed) = self.resolve_addr(AddrMode::AbsY, bus);
                let val = bus.read(addr);
                self.a = val;
                self.x = val;
                self.update_zn(val);
                4 + u32::from(crossed)
            }
            0xA3 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                let val = bus.read(addr);
                self.a = val;
                self.x = val;
                self.update_zn(val);
                6
            }
            0xB3 => {
                let (addr, crossed) = self.resolve_addr(AddrMode::IndY, bus);
                let val = bus.read(addr);
                self.a = val;
                self.x = val;
                self.update_zn(val);
                5 + u32::from(crossed)
            }
            // SAX (unofficial store A & X)
            0x87 => {
                let (addr, _) = self.resolve_addr(AddrMode::Zp, bus);
                bus.write(addr, self.a & self.x);
                3
            }
            0x97 => {
                let (addr, _) = self.resolve_addr(AddrMode::ZpY, bus);
                bus.write(addr, self.a & self.x);
                4
            }
            0x8F => {
                let (addr, _) = self.resolve_addr(AddrMode::Abs, bus);
                bus.write(addr, self.a & self.x);
                4
            }
            0x83 => {
                let (addr, _) = self.resolve_addr(AddrMode::IndX, bus);
                bus.write(addr, self.a & self.x);
                6
            }
            _ => 2,
        }
    }

    pub fn save_state(&self, w: &mut StateWriter) {
        w.write_u8(self.a);
        w.write_u8(self.x);
        w.write_u8(self.y);
        w.write_u8(self.sp);
        w.write_u16(self.pc);
        w.write_u8(self.status);
        w.write_u32((self.cycles & 0xFFFF_FFFF) as u32);
        w.write_u32((self.cycles >> 32) as u32);
    }

    pub fn load_state(&mut self, r: &mut StateReader<'_>) -> bool {
        let (
            Some(a),
            Some(x),
            Some(y),
            Some(sp),
            Some(pc),
            Some(status),
            Some(cyc_lo),
            Some(cyc_hi),
        ) = (
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u16(),
            r.read_u8(),
            r.read_u32(),
            r.read_u32(),
        )
        else {
            return false;
        };

        self.a = a;
        self.x = x;
        self.y = y;
        self.sp = sp;
        self.pc = pc & 0x1FFF;
        self.status = status | FLAG_U;
        self.cycles = ((cyc_hi as u64) << 32) | (cyc_lo as u64);
        true
    }
}
