use crate::core::Console;
use rand::Rng;

const WIDTH: usize = 64;
const HEIGHT: usize = 32;

pub struct Chip8 {
    memory: [u8; 4096],
    v: [u8; 16],          // General purpose registers V0-VF
    i: u16,               // Index register
    pc: u16,              // Program counter
    stack: [u16; 16],
    sp: usize,
    display: [u32; WIDTH * HEIGHT],
    keys: [bool; 16],
}

impl Chip8 {
    pub fn new() -> Self {
        Self {
            memory: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: 0x200, // Standard CHIP-8 ROM start address
            stack: [0; 16],
            sp: 0,
            display: [0; WIDTH * HEIGHT],
            keys: [false; 16],
        }
    }

    fn step_cpu(&mut self) {
        // 1. Fetch 2-byte opcode
        let hi = self.memory[self.pc as usize] as u16;
        let lo = self.memory[(self.pc + 1) as usize] as u16;
        let opcode = (hi << 8) | lo;
        self.pc += 2;

        // 2. Decode nibbles
        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;
        let n = (opcode & 0x000F) as u8;
        let nn = (opcode & 0x00FF) as u8;
        let nnn = opcode & 0x0FFF;

        // 3. Execute (Core subset to get you started)
        match opcode & 0xF000 {
            0x0000 => match opcode {
                0x00E0 => self.display.fill(0), // Clear screen
                0x00EE => {                     // Return from subroutine
                    self.sp -= 1;
                    self.pc = self.stack[self.sp];
                }
                _ => {}
            },
            0x1000 => self.pc = nnn,            // Jump to NNN
            0x2000 => {                         // Call subroutine at NNN
                self.stack[self.sp] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }
            0x6000 => self.v[x] = nn,           // Set VX = NN
            0x7000 => self.v[x] = self.v[x].wrapping_add(nn), // VX += NN
            0xA000 => self.i = nnn,             // Set I = NNN
            0xC000 => {                         // Random byte & NN
                let rng: u8 = rand::thread_rng().gen();
                self.v[x] = rng & nn;
            }
            0xD000 => {                         // Draw sprite at (VX, VY)
                let x_coord = self.v[x] as usize % WIDTH;
                let y_coord = self.v[y] as usize % HEIGHT;
                self.v[0xF] = 0;

                for row in 0..n as usize {
                    let sprite_byte = self.memory[self.i as usize + row];
                    for col in 0..8 {
                        if (sprite_byte & (0x80 >> col)) != 0 {
                            let px = (x_coord + col) % WIDTH;
                            let py = (y_coord + row) % HEIGHT;
                            let idx = py * WIDTH + px;
                            if self.display[idx] == 0xFFFFFF {
                                self.v[0xF] = 1;
                            }
                            self.display[idx] ^= 0xFFFFFF;
                        }
                    }
                }
            }
            _ => println!("Unimplemented opcode: {:#06X}", opcode),
        }
    }
}

impl Console for Chip8 {
    fn name(&self) -> &'static str {
        "CHIP-8"
    }

    fn tick_frame(&mut self) {
        // Run ~10 instructions per 60Hz frame (~600Hz CPU clock)
        for _ in 0..10 {
            self.step_cpu();
        }
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.display
    }

    fn resolution(&self) -> (usize, usize) {
        (WIDTH, HEIGHT)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.keys = *keys;
    }

    fn load_rom(&mut self, data: &[u8]) {
        let start = 0x200;
        self.memory[start..start + data.len()].copy_from_slice(data);
    }
}
