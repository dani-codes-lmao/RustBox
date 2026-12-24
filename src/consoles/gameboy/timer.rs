pub struct Timer {
    div_counter: u16, // Upper 8 bits = DIV (0xFF04)
    pub tima: u8,     // 0xFF05: Timer counter
    pub tma: u8,      // 0xFF06: Timer modulo (reload value)
    pub tac: u8,      // 0xFF07: Timer control
    tima_counter: u32,
}

impl Timer {
    pub fn new() -> Self {
        Self {
            div_counter: 0xABCC, // Standard post-boot DIV value
            tima: 0,
            tma: 0,
            tac: 0xF8,
            tima_counter: 0,
        }
    }

    pub fn read_div(&self) -> u8 {
        (self.div_counter >> 8) as u8
    }

    pub fn reset_div(&mut self) {
        self.div_counter = 0;
    }

    /// Advances timers by `cycles` T-cycles; returns `true` if a Timer Interrupt should fire
    pub fn step(&mut self, cycles: u32) -> bool {
        self.div_counter = self.div_counter.wrapping_add(cycles as u16);

        // Bit 2 of TAC enables TIMA
        if (self.tac & 0x04) == 0 {
            return false;
        }

        let threshold = match self.tac & 0x03 {
            0 => 1024, // 4096 Hz
            1 => 16,   // 262144 Hz
            2 => 64,   // 65536 Hz
            3 => 256,  // 16384 Hz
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
