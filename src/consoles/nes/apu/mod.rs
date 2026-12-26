mod channels;

use channels::{NoiseChannel, PulseChannel, TriangleChannel};

const NES_CPU_CLOCK: f64 = 1_789_773.0;

pub struct NesApu {
    pulse1: PulseChannel,
    pulse2: PulseChannel,
    triangle: TriangleChannel,
    noise: NoiseChannel,
    frame_mode_5step: bool,
    irq_inhibit: bool,
    pub frame_irq_pending: bool,
    cycle_accum: u32,
    frame_step: u8,
    sample_rate: u32,
    sample_accum: f64,
    mix_accum: f64,
    mix_count: u32,
    hp_prev_in: f32,
    hp_prev_out: f32,
    samples: Vec<f32>,
}

impl NesApu {
    pub fn new() -> Self {
        Self {
            pulse1: PulseChannel::new(true),
            pulse2: PulseChannel::new(false),
            triangle: TriangleChannel::new(),
            noise: NoiseChannel::new(),
            frame_mode_5step: false,
            irq_inhibit: false,
            frame_irq_pending: false,
            cycle_accum: 0,
            frame_step: 0,
            sample_rate: 44100,
            sample_accum: 0.0,
            mix_accum: 0.0,
            mix_count: 0,
            hp_prev_in: 0.0,
            hp_prev_out: 0.0,
            samples: Vec::with_capacity(4096),
        }
    }

    pub fn set_sample_rate(&mut self, rate: u32) {
        if rate > 0 {
            self.sample_rate = rate;
        }
    }

    pub fn drain_samples(&mut self, out: &mut Vec<f32>) {
        out.extend_from_slice(&self.samples);
        self.samples.clear();
    }

    pub fn read_status(&mut self) -> u8 {
        let mut s = 0;
        if self.pulse1.length_counter > 0 {
            s |= 0x01;
        }
        if self.pulse2.length_counter > 0 {
            s |= 0x02;
        }
        if self.triangle.length_counter > 0 {
            s |= 0x04;
        }
        if self.noise.length_counter > 0 {
            s |= 0x08;
        }
        if self.frame_irq_pending {
            s |= 0x40;
        }
        self.frame_irq_pending = false;
        s
    }

    pub fn write_register(&mut self, addr: u16, val: u8) {
        match addr {
            0x4000..=0x4003 => self.pulse1.write_reg((addr & 3) as u8, val),
            0x4004..=0x4007 => self.pulse2.write_reg((addr & 3) as u8, val),
            0x4008..=0x400B => self.triangle.write_reg((addr & 3) as u8, val),
            0x400C..=0x400F => self.noise.write_reg((addr & 3) as u8, val),
            0x4015 => {
                self.pulse1.enabled = (val & 0x01) != 0;
                if !self.pulse1.enabled {
                    self.pulse1.length_counter = 0;
                }
                self.pulse2.enabled = (val & 0x02) != 0;
                if !self.pulse2.enabled {
                    self.pulse2.length_counter = 0;
                }
                self.triangle.enabled = (val & 0x04) != 0;
                if !self.triangle.enabled {
                    self.triangle.length_counter = 0;
                }
                self.noise.enabled = (val & 0x08) != 0;
                if !self.noise.enabled {
                    self.noise.length_counter = 0;
                }
            }
            0x4017 => {
                self.frame_mode_5step = (val & 0x80) != 0;
                self.irq_inhibit = (val & 0x40) != 0;
                if self.irq_inhibit {
                    self.frame_irq_pending = false;
                }
                self.frame_step = 0;
                if self.frame_mode_5step {
                    self.clock_quarter_frame();
                    self.clock_half_frame();
                }
            }
            _ => {}
        }
    }

    fn clock_quarter_frame(&mut self) {
        self.pulse1.clock_envelope();
        self.pulse2.clock_envelope();
        self.triangle.clock_linear();
        self.noise.clock_envelope();
    }

    fn clock_half_frame(&mut self) {
        self.pulse1.clock_length_and_sweep();
        self.pulse2.clock_length_and_sweep();
        self.triangle.clock_length();
        self.noise.clock_length();
    }

    fn step_frame_sequencer(&mut self) {
        if self.frame_mode_5step {
            match self.frame_step {
                0 | 2 => {
                    self.clock_quarter_frame();
                    self.clock_half_frame();
                }
                1 | 3 => self.clock_quarter_frame(),
                _ => {}
            }
            self.frame_step = (self.frame_step + 1) % 5;
        } else {
            match self.frame_step {
                0 | 2 => self.clock_quarter_frame(),
                1 => {
                    self.clock_quarter_frame();
                    self.clock_half_frame();
                }
                3 => {
                    self.clock_quarter_frame();
                    self.clock_half_frame();
                    if !self.irq_inhibit {
                        self.frame_irq_pending = true;
                    }
                }
                _ => {}
            }
            self.frame_step = (self.frame_step + 1) & 3;
        }
    }

    fn mix_instant(&self) -> f64 {
        let p1 = self.pulse1.output() as f64;
        let p2 = self.pulse2.output() as f64;
        let t = self.triangle.output() as f64;
        let n = self.noise.output() as f64;

        let pulse_sum = p1 + p2;
        let pulse_out = if pulse_sum > 0.0 {
            95.88 / ((8128.0 / pulse_sum) + 100.0)
        } else {
            0.0
        };

        let tnd_denom = (t / 8227.0) + (n / 12241.0);
        let tnd_out = if tnd_denom > 0.0 {
            159.79 / ((1.0 / tnd_denom) + 100.0)
        } else {
            0.0
        };

        pulse_out + tnd_out
    }

    fn filter_dc(&mut self, input: f32) -> f32 {
        let out = input - self.hp_prev_in + 0.996 * self.hp_prev_out;
        self.hp_prev_in = input;
        self.hp_prev_out = out;
        (out * 0.85).clamp(-1.0, 1.0)
    }

    pub fn step_cpu_cycles(&mut self, cpu_cycles: u32) {
        let cycles_per_sample = NES_CPU_CLOCK / (self.sample_rate as f64);

        for _ in 0..cpu_cycles {
            self.triangle.clock_timer();
            if (self.cycle_accum & 1) == 0 {
                self.pulse1.clock_timer();
                self.pulse2.clock_timer();
                self.noise.clock_timer();
            }

            self.cycle_accum += 1;
            if self.cycle_accum >= 7457 {
                self.cycle_accum = 0;
                self.step_frame_sequencer();
            }

            self.mix_accum += self.mix_instant();
            self.mix_count += 1;
            self.sample_accum += 1.0;

            if self.sample_accum >= cycles_per_sample {
                self.sample_accum -= cycles_per_sample;
                let avg = if self.mix_count > 0 {
                    (self.mix_accum / (self.mix_count as f64)) as f32
                } else {
                    0.0
                };
                self.mix_accum = 0.0;
                self.mix_count = 0;

                let filtered = self.filter_dc(avg);
                if self.samples.len() + 2 <= 8192 {
                    self.samples.push(filtered);
                    self.samples.push(filtered);
                }
            }
        }
    }
}
