use super::memory::Memory;
use crate::state_codec::{StateReader, StateWriter};
use rand::Rng;

pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;

pub struct Cpu {
    v: [u8; 16],
    i: u16,
    pub pc: u16,
    stack: [u16; 16],
    sp: usize,
    pub delay_timer: u8,
    pub sound_timer: u8,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: [0; 16],
            sp: 0,
            delay_timer: 0,
            sound_timer: 0,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.v);
        w.write_u16(self.i);
        w.write_u16(self.pc);
        w.write_u16_slice(&self.stack);
        w.write_usize(self.sp);
        w.write_u8(self.delay_timer);
        w.write_u8(self.sound_timer);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.v)?;
        self.i = r.read_u16()?;
        self.pc = r.read_u16()?;
        r.read_u16_slice_into(&mut self.stack)?;
        let sp = r.read_usize()?;
        if sp > self.stack.len() {
            return None;
        }
        self.sp = sp;
        self.delay_timer = r.read_u8()?;
        self.sound_timer = r.read_u8()?;
        Some(())
    }

    pub fn step(&mut self, mem: &mut Memory, display: &mut [u32; WIDTH * HEIGHT]) {
        let opcode = mem.read_word(self.pc);
        self.pc = (self.pc + 2) & 0x0FFF;

        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;
        let n = (opcode & 0x000F) as u8;
        let nn = (opcode & 0x00FF) as u8;
        let nnn = opcode & 0x0FFF;

        match opcode & 0xF000 {
            0x0000 => match opcode {
                0x00E0 => display.fill(0),
                0x00EE => {
                    if self.sp > 0 {
                        self.sp -= 1;
                        self.pc = self.stack[self.sp];
                    }
                }
                _ => {}
            },
            0x1000 => self.pc = nnn,
            0x2000 => {
                if self.sp < self.stack.len() {
                    self.stack[self.sp] = self.pc;
                    self.sp += 1;
                    self.pc = nnn;
                }
            }
            0x3000 => {
                if self.v[x] == nn {
                    self.pc = (self.pc + 2) & 0x0FFF;
                }
            }
            0x4000 => {
                if self.v[x] != nn {
                    self.pc = (self.pc + 2) & 0x0FFF;
                }
            }
            0x5000 => {
                if self.v[x] == self.v[y] {
                    self.pc = (self.pc + 2) & 0x0FFF;
                }
            }
            0x6000 => self.v[x] = nn,
            0x7000 => self.v[x] = self.v[x].wrapping_add(nn),
            0x8000 => match opcode & 0x000F {
                0x0 => self.v[x] = self.v[y],
                0x1 => self.v[x] |= self.v[y],
                0x2 => self.v[x] &= self.v[y],
                0x3 => self.v[x] ^= self.v[y],
                0x4 => {
                    let (res, carry) = self.v[x].overflowing_add(self.v[y]);
                    self.v[x] = res;
                    self.v[0xF] = carry as u8;
                }
                0x5 => {
                    let (res, borrow) = self.v[x].overflowing_sub(self.v[y]);
                    self.v[x] = res;
                    self.v[0xF] = (!borrow) as u8;
                }
                0x6 => {
                    self.v[0xF] = self.v[x] & 1;
                    self.v[x] >>= 1;
                }
                0x7 => {
                    let (res, borrow) = self.v[y].overflowing_sub(self.v[x]);
                    self.v[x] = res;
                    self.v[0xF] = (!borrow) as u8;
                }
                0xE => {
                    self.v[0xF] = (self.v[x] >> 7) & 1;
                    self.v[x] <<= 1;
                }
                _ => {}
            },
            0x9000 => {
                if self.v[x] != self.v[y] {
                    self.pc = (self.pc + 2) & 0x0FFF;
                }
            }
            0xA000 => self.i = nnn,
            0xB000 => self.pc = (nnn + self.v[0] as u16) & 0x0FFF,
            0xC000 => {
                let rng: u8 = rand::thread_rng().gen();
                self.v[x] = rng & nn;
            }
            0xD000 => {
                let x_coord = self.v[x] as usize % WIDTH;
                let y_coord = self.v[y] as usize % HEIGHT;
                self.v[0xF] = 0;

                for row in 0..n as usize {
                    let sprite_byte = mem.read_byte(self.i.wrapping_add(row as u16));
                    for col in 0..8 {
                        if (sprite_byte & (0x80 >> col)) != 0 {
                            let px = (x_coord + col) % WIDTH;
                            let py = (y_coord + row) % HEIGHT;
                            let idx = py * WIDTH + px;
                            if display[idx] == 0xFFFFFF {
                                self.v[0xF] = 1;
                            }
                            display[idx] ^= 0xFFFFFF;
                        }
                    }
                }
            }
            0xE000 => match opcode & 0x00FF {
                0x9E => {
                    let key = (self.v[x] & 0x0F) as usize;
                    if mem.keys[key] {
                        self.pc = (self.pc + 2) & 0x0FFF;
                    }
                }
                0xA1 => {
                    let key = (self.v[x] & 0x0F) as usize;
                    if !mem.keys[key] {
                        self.pc = (self.pc + 2) & 0x0FFF;
                    }
                }
                _ => {}
            },
            0xF000 => match opcode & 0x00FF {
                0x07 => self.v[x] = self.delay_timer,
                0x0A => {
                    if let Some(pressed) = mem.keys.iter().position(|&k| k) {
                        self.v[x] = pressed as u8;
                    } else {
                        self.pc = self.pc.wrapping_sub(2) & 0x0FFF;
                    }
                }
                0x15 => self.delay_timer = self.v[x],
                0x18 => self.sound_timer = self.v[x],
                0x1E => self.i = self.i.wrapping_add(self.v[x] as u16) & 0x0FFF,
                0x29 => self.i = 0x050 + ((self.v[x] & 0x0F) as u16 * 5),
                0x33 => {
                    let val = self.v[x];
                    mem.write_byte(self.i, val / 100);
                    mem.write_byte(self.i.wrapping_add(1), (val / 10) % 10);
                    mem.write_byte(self.i.wrapping_add(2), val % 10);
                }
                0x55 => {
                    for idx in 0..=x {
                        mem.write_byte(self.i.wrapping_add(idx as u16), self.v[idx]);
                    }
                }
                0x65 => {
                    for idx in 0..=x {
                        self.v[idx] = mem.read_byte(self.i.wrapping_add(idx as u16));
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    pub fn tick_timers(&mut self) {
        if self.delay_timer > 0 {
            self.delay_timer -= 1;
        }
        if self.sound_timer > 0 {
            self.sound_timer -= 1;
        }
    }
}
