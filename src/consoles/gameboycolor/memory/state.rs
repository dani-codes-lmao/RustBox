use super::CgbMemoryBus;
use crate::state_codec::{StateReader, StateWriter};

impl CgbMemoryBus {
    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.rom_bank);
        w.write_usize(self.ram_bank);
        w.write_bool(self.ram_enabled);
        w.write_bool(self.cgb_mode);
        w.write_usize(self.vbk);
        w.write_usize(self.svbk);
        for bank in &self.vram {
            w.write_bytes(bank);
        }
        for bank in &self.wram {
            w.write_bytes(bank);
        }
        for bank in &self.eram {
            w.write_bytes(bank);
        }
        w.write_bytes(&self.oam);
        w.write_bytes(&self.io);
        w.write_bytes(&self.hram);
        w.write_u8(self.ie);
        self.cgb.write_state(w);
        self.timer.write_state(w);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.rom_bank = r.read_usize()?;
        self.ram_bank = r.read_usize()?;
        self.ram_enabled = r.read_bool()?;
        self.cgb_mode = r.read_bool()?;
        self.vbk = r.read_usize()? & 1;
        let svbk = r.read_usize()? & 0x07;
        self.svbk = if svbk == 0 { 1 } else { svbk };
        for bank in &mut self.vram {
            r.read_bytes_into(bank)?;
        }
        for bank in &mut self.wram {
            r.read_bytes_into(bank)?;
        }
        for bank in &mut self.eram {
            r.read_bytes_into(bank)?;
        }
        r.read_bytes_into(&mut self.oam)?;
        r.read_bytes_into(&mut self.io)?;
        r.read_bytes_into(&mut self.hram)?;
        self.ie = r.read_u8()?;
        self.cgb.read_state(r)?;
        self.timer.read_state(r)?;
        self.eram_dirty = true;
        Some(())
    }
}
