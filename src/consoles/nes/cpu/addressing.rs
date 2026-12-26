use super::Cpu6502;
use crate::consoles::nes::bus::NesBus;

#[derive(Clone, Copy)]
pub enum AddrMode {
    Imp,
    Acc,
    Imm,
    Zp,
    ZpX,
    ZpY,
    Rel,
    Abs,
    AbsX,
    AbsY,
    Ind,
    IndX,
    IndY,
}

impl Cpu6502 {
    pub fn fetch_operand_addr(&mut self, bus: &mut NesBus, mode: AddrMode) -> (u16, bool) {
        match mode {
            AddrMode::Imp | AddrMode::Acc => (0, false),
            AddrMode::Imm => {
                let addr = self.pc;
                self.pc = self.pc.wrapping_add(1);
                (addr, false)
            }
            AddrMode::Zp => {
                let addr = self.fetch_byte(bus) as u16;
                (addr, false)
            }
            AddrMode::ZpX => {
                let base = self.fetch_byte(bus);
                (base.wrapping_add(self.x) as u16, false)
            }
            AddrMode::ZpY => {
                let base = self.fetch_byte(bus);
                (base.wrapping_add(self.y) as u16, false)
            }
            AddrMode::Rel => {
                let offset = self.fetch_byte(bus) as i8;
                let target = self.pc.wrapping_add(offset as u16);
                (target, (target & 0xFF00) != (self.pc & 0xFF00))
            }
            AddrMode::Abs => (self.fetch_word(bus), false),
            AddrMode::AbsX => {
                let base = self.fetch_word(bus);
                let addr = base.wrapping_add(self.x as u16);
                (addr, (base & 0xFF00) != (addr & 0xFF00))
            }
            AddrMode::AbsY => {
                let base = self.fetch_word(bus);
                let addr = base.wrapping_add(self.y as u16);
                (addr, (base & 0xFF00) != (addr & 0xFF00))
            }
            AddrMode::Ind => {
                let ptr = self.fetch_word(bus);
                (bus.read_word_bug(ptr), false)
            }
            AddrMode::IndX => {
                let base = self.fetch_byte(bus).wrapping_add(self.x);
                let lo = bus.cpu_read(base as u16) as u16;
                let hi = bus.cpu_read(base.wrapping_add(1) as u16) as u16;
                ((hi << 8) | lo, false)
            }
            AddrMode::IndY => {
                let zp = self.fetch_byte(bus);
                let lo = bus.cpu_read(zp as u16) as u16;
                let hi = bus.cpu_read(zp.wrapping_add(1) as u16) as u16;
                let base = (hi << 8) | lo;
                let addr = base.wrapping_add(self.y as u16);
                (addr, (base & 0xFF00) != (addr & 0xFF00))
            }
        }
    }
}
