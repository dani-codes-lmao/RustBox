use super::super::memory::CgbMemoryBus;

pub const FLAG_Z: u8 = 0x80;
pub const FLAG_N: u8 = 0x40;
pub const FLAG_H: u8 = 0x20;
pub const FLAG_C: u8 = 0x10;

pub struct CgbRegisters {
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

impl CgbRegisters {
    pub fn new(cgb_mode: bool) -> Self {
        Self {
            a: if cgb_mode { 0x11 } else { 0x01 },
            f: 0x80,
            b: 0x00,
            c: 0x00,
            d: 0xFF,
            e: 0x56,
            h: 0x00,
            l: 0x0D,
            sp: 0xFFFE,
            pc: 0x0100,
        }
    }

    #[inline] pub fn af(&self) -> u16 { ((self.a as u16) << 8) | ((self.f & 0xF0) as u16) }
    #[inline] pub fn set_af(&mut self, v: u16) { self.a = (v >> 8) as u8; self.f = (v as u8) & 0xF0; }
    #[inline] pub fn bc(&self) -> u16 { ((self.b as u16) << 8) | (self.c as u16) }
    #[inline] pub fn set_bc(&mut self, v: u16) { self.b = (v >> 8) as u8; self.c = v as u8; }
    #[inline] pub fn de(&self) -> u16 { ((self.d as u16) << 8) | (self.e as u16) }
    #[inline] pub fn set_de(&mut self, v: u16) { self.d = (v >> 8) as u8; self.e = v as u8; }
    #[inline] pub fn hl(&self) -> u16 { ((self.h as u16) << 8) | (self.l as u16) }
    #[inline] pub fn set_hl(&mut self, v: u16) { self.h = (v >> 8) as u8; self.l = v as u8; }

    #[inline] pub fn z(&self) -> bool { (self.f & FLAG_Z) != 0 }
    #[inline] pub fn n(&self) -> bool { (self.f & FLAG_N) != 0 }
    #[inline] pub fn h_flag(&self) -> bool { (self.f & FLAG_H) != 0 }
    #[inline] pub fn c_flag(&self) -> bool { (self.f & FLAG_C) != 0 }

    pub fn set_flags(&mut self, z: bool, n: bool, h: bool, c: bool) {
        self.f = (if z { FLAG_Z } else { 0 })
            | (if n { FLAG_N } else { 0 })
            | (if h { FLAG_H } else { 0 })
            | (if c { FLAG_C } else { 0 });
    }

    pub fn get_r8(&self, bus: &CgbMemoryBus, idx: u8) -> u8 {
        match idx {
            0 => self.b,
            1 => self.c,
            2 => self.d,
            3 => self.e,
            4 => self.h,
            5 => self.l,
            6 => bus.read_byte(self.hl()),
            7 => self.a,
            _ => 0,
        }
    }

    pub fn set_r8(&mut self, bus: &mut CgbMemoryBus, idx: u8, val: u8) {
        match idx {
            0 => self.b = val,
            1 => self.c = val,
            2 => self.d = val,
            3 => self.e = val,
            4 => self.h = val,
            5 => self.l = val,
            6 => bus.write_byte(self.hl(), val),
            7 => self.a = val,
            _ => {}
        }
    }
}
