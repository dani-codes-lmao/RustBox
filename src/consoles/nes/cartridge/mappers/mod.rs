mod mmc1;
mod mmc3;
mod nrom;
mod uxrom_cnrom;

use crate::state_codec::{StateReader, StateWriter};
use mmc1::Mmc1State;
use mmc3::Mmc3State;
use nrom::NromState;
use uxrom_cnrom::{CnromState, UxromState};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mirroring {
    Horizontal,
    Vertical,
    SingleScreenLower,
    SingleScreenUpper,
    FourScreen,
}

impl Mirroring {
    pub fn to_u8(self) -> u8 {
        match self {
            Mirroring::Horizontal => 0,
            Mirroring::Vertical => 1,
            Mirroring::SingleScreenLower => 2,
            Mirroring::SingleScreenUpper => 3,
            Mirroring::FourScreen => 4,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Mirroring::Vertical,
            2 => Mirroring::SingleScreenLower,
            3 => Mirroring::SingleScreenUpper,
            4 => Mirroring::FourScreen,
            _ => Mirroring::Horizontal,
        }
    }
}

pub enum MapperKind {
    Nrom(NromState),
    Mmc1(Mmc1State),
    Uxrom(UxromState),
    Cnrom(CnromState),
    Mmc3(Mmc3State),
}

pub struct MapperState {
    pub mirroring: Mirroring,
    kind: MapperKind,
}

impl MapperState {
    pub fn new(mapper_id: u8, mirroring: Mirroring, prg_banks: usize, chr_banks: usize) -> Self {
        let kind = match mapper_id {
            1 => MapperKind::Mmc1(Mmc1State::new(prg_banks, chr_banks)),
            2 => MapperKind::Uxrom(UxromState::new(prg_banks)),
            3 => MapperKind::Cnrom(CnromState::new(chr_banks)),
            4 => MapperKind::Mmc3(Mmc3State::new(prg_banks, chr_banks)),
            _ => MapperKind::Nrom(NromState::new(prg_banks)),
        };

        Self { mirroring, kind }
    }

    pub fn map_prg_addr(&self, addr: u16, prg_len: usize) -> usize {
        if prg_len == 0 {
            return 0;
        }
        let raw = match &self.kind {
            MapperKind::Nrom(m) => m.map_prg(addr),
            MapperKind::Mmc1(m) => m.map_prg(addr),
            MapperKind::Uxrom(m) => m.map_prg(addr),
            MapperKind::Cnrom(m) => m.map_prg(addr),
            MapperKind::Mmc3(m) => m.map_prg(addr),
        };
        raw % prg_len
    }

    pub fn write_prg(&mut self, addr: u16, val: u8) {
        match &mut self.kind {
            MapperKind::Nrom(_) => {}
            MapperKind::Mmc1(m) => m.write_prg(addr, val, &mut self.mirroring),
            MapperKind::Uxrom(m) => m.write_prg(addr, val),
            MapperKind::Cnrom(m) => m.write_prg(addr, val),
            MapperKind::Mmc3(m) => m.write_prg(addr, val, &mut self.mirroring),
        }
    }

    pub fn map_chr_addr(&self, addr: u16, chr_len: usize) -> usize {
        if chr_len == 0 {
            return 0;
        }
        let raw = match &self.kind {
            MapperKind::Nrom(_) | MapperKind::Uxrom(_) => (addr & 0x1FFF) as usize,
            MapperKind::Mmc1(m) => m.map_chr(addr),
            MapperKind::Cnrom(m) => m.map_chr(addr),
            MapperKind::Mmc3(m) => m.map_chr(addr),
        };
        raw % chr_len
    }

    pub fn clock_scanline(&mut self) {
        if let MapperKind::Mmc3(m) = &mut self.kind {
            m.clock_scanline();
        }
    }

    pub fn poll_irq(&mut self) -> bool {
        if let MapperKind::Mmc3(m) = &mut self.kind {
            return m.poll_irq();
        }
        false
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.mirroring.to_u8());
        match &self.kind {
            MapperKind::Nrom(_) => w.write_u8(0),
            MapperKind::Mmc1(m) => {
                w.write_u8(1);
                m.write_state(w);
            }
            MapperKind::Uxrom(m) => {
                w.write_u8(2);
                m.write_state(w);
            }
            MapperKind::Cnrom(m) => {
                w.write_u8(3);
                m.write_state(w);
            }
            MapperKind::Mmc3(m) => {
                w.write_u8(4);
                m.write_state(w);
            }
        }
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.mirroring = Mirroring::from_u8(r.read_u8()?);
        let tag = r.read_u8()?;
        match (&mut self.kind, tag) {
            (MapperKind::Nrom(_), 0) => Some(()),
            (MapperKind::Mmc1(m), 1) => m.read_state(r),
            (MapperKind::Uxrom(m), 2) => m.read_state(r),
            (MapperKind::Cnrom(m), 3) => m.read_state(r),
            (MapperKind::Mmc3(m), 4) => m.read_state(r),
            _ => None,
        }
    }
}
