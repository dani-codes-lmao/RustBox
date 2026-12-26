use super::super::addressing::AddrMode;
use super::super::{Cpu6502, FLAG_B, FLAG_U};
use crate::consoles::nes::bus::NesBus;

impl Cpu6502 {
    pub(super) fn execute_load_store_transfer(&mut self, bus: &mut NesBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0xA9 => self.op_lda(bus, AddrMode::Imm, 2),
            0xA5 => self.op_lda(bus, AddrMode::Zp, 3),
            0xB5 => self.op_lda(bus, AddrMode::ZpX, 4),
            0xAD => self.op_lda(bus, AddrMode::Abs, 4),
            0xBD => self.op_lda(bus, AddrMode::AbsX, 4),
            0xB9 => self.op_lda(bus, AddrMode::AbsY, 4),
            0xA1 => self.op_lda(bus, AddrMode::IndX, 6),
            0xB1 => self.op_lda(bus, AddrMode::IndY, 5),

            0xA2 => self.op_ldx(bus, AddrMode::Imm, 2),
            0xA6 => self.op_ldx(bus, AddrMode::Zp, 3),
            0xB6 => self.op_ldx(bus, AddrMode::ZpY, 4),
            0xAE => self.op_ldx(bus, AddrMode::Abs, 4),
            0xBE => self.op_ldx(bus, AddrMode::AbsY, 4),

            0xA0 => self.op_ldy(bus, AddrMode::Imm, 2),
            0xA4 => self.op_ldy(bus, AddrMode::Zp, 3),
            0xB4 => self.op_ldy(bus, AddrMode::ZpX, 4),
            0xAC => self.op_ldy(bus, AddrMode::Abs, 4),
            0xBC => self.op_ldy(bus, AddrMode::AbsX, 4),

            0x85 => self.op_sta(bus, AddrMode::Zp, 3),
            0x95 => self.op_sta(bus, AddrMode::ZpX, 4),
            0x8D => self.op_sta(bus, AddrMode::Abs, 4),
            0x9D => self.op_sta(bus, AddrMode::AbsX, 5),
            0x99 => self.op_sta(bus, AddrMode::AbsY, 5),
            0x81 => self.op_sta(bus, AddrMode::IndX, 6),
            0x91 => self.op_sta(bus, AddrMode::IndY, 6),

            0x86 => self.op_stx(bus, AddrMode::Zp, 3),
            0x96 => self.op_stx(bus, AddrMode::ZpY, 4),
            0x8E => self.op_stx(bus, AddrMode::Abs, 4),

            0x84 => self.op_sty(bus, AddrMode::Zp, 3),
            0x94 => self.op_sty(bus, AddrMode::ZpX, 4),
            0x8C => self.op_sty(bus, AddrMode::Abs, 4),

            0xAA => {
                self.x = self.a;
                self.update_zn(self.x);
                2
            }
            0xA8 => {
                self.y = self.a;
                self.update_zn(self.y);
                2
            }
            0xBA => {
                self.x = self.sp;
                self.update_zn(self.x);
                2
            }
            0x8A => {
                self.a = self.x;
                self.update_zn(self.a);
                2
            }
            0x9A => {
                self.sp = self.x;
                2
            }
            0x98 => {
                self.a = self.y;
                self.update_zn(self.a);
                2
            }

            0x48 => {
                self.push_byte(bus, self.a);
                3
            }
            0x08 => {
                self.push_byte(bus, self.status | FLAG_B | FLAG_U);
                3
            }
            0x68 => {
                self.a = self.pop_byte(bus);
                self.update_zn(self.a);
                4
            }
            0x28 => {
                let flags = self.pop_byte(bus);
                self.status = (flags & !FLAG_B) | FLAG_U;
                4
            }

            _ => return None,
        };
        Some(cycles)
    }

    fn op_lda(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.a = bus.cpu_read(addr);
        self.update_zn(self.a);
        base_cycles + (crossed as u32)
    }

    fn op_ldx(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.x = bus.cpu_read(addr);
        self.update_zn(self.x);
        base_cycles + (crossed as u32)
    }

    fn op_ldy(&mut self, bus: &mut NesBus, mode: AddrMode, base_cycles: u32) -> u32 {
        let (addr, crossed) = self.fetch_operand_addr(bus, mode);
        self.y = bus.cpu_read(addr);
        self.update_zn(self.y);
        base_cycles + (crossed as u32)
    }

    fn op_sta(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.cpu_write(addr, self.a);
        cycles
    }

    fn op_stx(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.cpu_write(addr, self.x);
        cycles
    }

    fn op_sty(&mut self, bus: &mut NesBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.cpu_write(addr, self.y);
        cycles
    }
}
