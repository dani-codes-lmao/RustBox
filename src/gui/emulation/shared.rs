use crate::gui::ConsoleType;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Mutex;

pub enum WorkerCommand {
    SwitchConsole {
        target: ConsoleType,
        palette: [u32; 4],
    },
    LoadRom {
        target: ConsoleType,
        palette: [u32; 4],
        rom_name: String,
        data: Vec<u8>,
    },
    SetPalette([u32; 4]),
    SaveState {
        slot: u8,
    },
    LoadState {
        slot: u8,
    },
    StepOnce,
    ResetTiming,
    Shutdown,
}

#[derive(Clone)]
pub struct FrameSnapshot {
    pub core_name: &'static str,
    pub resolution: (usize, usize),
    pub pixels: Vec<u32>,
}

pub struct SharedState {
    pub keys: Mutex<[bool; 16]>,
    pub running: AtomicBool,
    pub delta_lock: AtomicBool,
    pub speed_multiplier: AtomicU32,
    pub target_step_ns: AtomicU64,
    pub game_fps_bits: AtomicU32,
    pub loop_fps_bits: AtomicU32,
    pub generation: AtomicU64,
    pub frame: Mutex<FrameSnapshot>,
}

impl SharedState {
    pub fn new(initial: FrameSnapshot) -> Self {
        Self {
            keys: Mutex::new([false; 16]),
            running: AtomicBool::new(false),
            delta_lock: AtomicBool::new(true),
            speed_multiplier: AtomicU32::new(1),
            target_step_ns: AtomicU64::new(16_666_667),
            game_fps_bits: AtomicU32::new(0.0_f32.to_bits()),
            loop_fps_bits: AtomicU32::new(0.0_f32.to_bits()),
            generation: AtomicU64::new(1),
            frame: Mutex::new(initial),
        }
    }

    pub fn set_target_step_secs(&self, secs: Option<f64>) {
        let ns = match secs {
            Some(s) if s > 0.0 => (s * 1_000_000_000.0) as u64,
            _ => 0,
        };
        self.target_step_ns.store(ns, Ordering::Relaxed);
    }

    pub fn get_target_step_ns(&self) -> u64 {
        self.target_step_ns.load(Ordering::Relaxed)
    }

    pub fn set_game_fps(&self, fps: f32) {
        self.game_fps_bits.store(fps.to_bits(), Ordering::Relaxed);
    }

    pub fn get_game_fps(&self) -> f32 {
        f32::from_bits(self.game_fps_bits.load(Ordering::Relaxed))
    }

    pub fn set_loop_fps(&self, fps: f32) {
        self.loop_fps_bits.store(fps.to_bits(), Ordering::Relaxed);
    }

    pub fn get_loop_fps(&self) -> f32 {
        f32::from_bits(self.loop_fps_bits.load(Ordering::Relaxed))
    }
}
