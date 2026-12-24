use super::super::memory::MemoryBus;
use super::registers::{Registers, FLAG_C, FLAG_H, FLAG_N, FLAG_Z};

pub fn execute_cb(regs: &mut Registers, bus: &mut MemoryBus, cb: u8) -> u32 {
    let r = cb & 0x07;
    let bit = (cb >> 3) & 0x07;
    let val = regs.get_r8(r, bus);
    let mem_cost = if r == 6 { 8 } else { 0 };

    match cb >> 6 {
        0 => {
            let res = match bit {
                0 => { let c = (val >> 7) & 1; let r = (val << 1) | c; regs.f = if c != 0 { FLAG_C } else { 0 }; r }
                1 => { let c = val & 1; let r = (val >> 1) | (c << 7); regs.f = if c != 0 { FLAG_C } else { 0 }; r }
                2 => { let c = regs.flag(FLAG_C) as u8; let nc = (val >> 7) & 1; let r = (val << 1) | c; regs.f = if nc != 0 { FLAG_C } else { 0 }; r }
                3 => { let c = regs.flag(FLAG_C) as u8; let nc = val & 1; let r = (val >> 1) | (c << 7); regs.f = if nc != 0 { FLAG_C } else { 0 }; r }
                4 => { let nc = (val >> 7) & 1; let r = val << 1; regs.f = if nc != 0 { FLAG_C } else { 0 }; r }
                5 => { let nc = val & 1; let r = (val >> 1) | (val & 0x80); regs.f = if nc != 0 { FLAG_C } else { 0 }; r }
                6 => { let r = (val >> 4) | (val << 4); regs.f = 0; r }
                7 => { let nc = val & 1; let r = val >> 1; regs.f = if nc != 0 { FLAG_C } else { 0 }; r }
                _ => val,
            };
            regs.set_flag(FLAG_Z, res == 0);
            regs.set_r8(r, res, bus);
            8 + mem_cost
        }
        1 => {
            // BIT b, r
            regs.set_flag(FLAG_Z, (val & (1 << bit)) == 0);
            regs.set_flag(FLAG_N, false);
            regs.set_flag(FLAG_H, true);
            8 + if r == 6 { 4 } else { 0 }
        }
        2 => {
            // RES b, r
            regs.set_r8(r, val & !(1 << bit), bus);
            8 + mem_cost
        }
        3 => {
            // SET b, r
            regs.set_r8(r, val | (1 << bit), bus);
            8 + mem_cost
        }
        _ => 8,
    }
}
