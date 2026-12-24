use super::super::memory::CgbMemoryBus;
use super::CgbCpu;

impl CgbCpu {
    pub fn exec_cb(&mut self, bus: &mut CgbMemoryBus) -> u32 {
        let cb = self.fetch_byte(bus);
        let r = cb & 7;
        let bit = (cb >> 3) & 7;
        let v = self.regs.get_r8(bus, r);

        match cb >> 6 {
            0 => {
                let (res, cy) = match bit {
                    0 => {
                        let c = (v >> 7) & 1;
                        ((v << 1) | c, c != 0)
                    }
                    1 => {
                        let c = v & 1;
                        ((v >> 1) | (c << 7), c != 0)
                    }
                    2 => {
                        let c = (v >> 7) & 1;
                        ((v << 1) | (self.regs.c_flag() as u8), c != 0)
                    }
                    3 => {
                        let c = v & 1;
                        ((v >> 1) | ((self.regs.c_flag() as u8) << 7), c != 0)
                    }
                    4 => (v << 1, (v & 0x80) != 0),
                    5 => ((v >> 1) | (v & 0x80), (v & 0x01) != 0),
                    6 => (((v & 0x0F) << 4) | (v >> 4), false),
                    _ => (v >> 1, (v & 0x01) != 0),
                };
                self.regs.set_r8(bus, r, res);
                self.regs.set_flags(res == 0, false, false, cy);
                if r == 6 { 16 } else { 8 }
            }
            1 => {
                let z = (v & (1 << bit)) == 0;
                self.regs.set_flags(z, false, true, self.regs.c_flag());
                if r == 6 { 12 } else { 8 }
            }
            2 => {
                self.regs.set_r8(bus, r, v & !(1 << bit));
                if r == 6 { 16 } else { 8 }
            }
            _ => {
                self.regs.set_r8(bus, r, v | (1 << bit));
                if r == 6 { 16 } else { 8 }
            }
        }
    }
}
