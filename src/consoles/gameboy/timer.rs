use crate::state_codec::{StateReader, StateWriter};

pub struct Timer {
    div_counter: u16,
    pub tima: u8,
    pub tma: u8,
    pub tac: u8,
    tima_counter: u32,
}

impl Timer {
    pub fn new() -> Self {
        Self {
            div_counter: 0xABCC,
            tima: 0,
            tma: 0,
            tac: 0xF8,
            tima_counter: 0,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u16(self.div_counter);
        w.write_u8(self.tima);
        w.write_u8(self.tma);
        w.write_u8(self.tac);
        w.write_u32(self.tima_counter);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.div_counter = r.read_u16()?;
        self.tima = r.read_u8()?;
        self.tma = r.read_u8()?;
        self.tac = r.read_u8()?;
        self.tima_counter = r.read_u32()?;
        Some(())
    }

    pub fn read_div(&self) -> u8 {
        (self.div_counter >> 8) as u8
    }

    pub fn reset_div(&mut self) {
        self.div_counter = 0;
    }

    pub fn step(&mut self, cycles: u32) -> bool {
        self.div_counter = self.div_counter.wrapping_add(cycles as u16);

        if (self.tac & 0x04) == 0 {
            return false;
        }

        let threshold = match self.tac & 0x03 {
            0 => 1024,
            1 => 16,
            2 => 64,
            3 => 256,
            _ => 1024,
        };

        self.tima_counter += cycles;
        let mut interrupt = false;

        while self.tima_counter >= threshold {
            self.tima_counter -= threshold;
            let (next_tima, overflow) = self.tima.overflowing_add(1);
            if overflow {
                self.tima = self.tma;
                interrupt = true;
            } else {
                self.tima = next_tima;
            }
        }

        interrupt
    }
}
