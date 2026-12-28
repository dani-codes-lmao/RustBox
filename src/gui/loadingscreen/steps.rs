use super::super::emulation::EmulationRunner;
use super::super::file_explorer::RomExplorer;
use super::super::recent_roms::RecentRoms;
use super::super::screen_dirty::ScreenRenderer;
use super::super::screenshots::ScreenshotControl;
use super::super::settings::Settings;
use super::BootStaging;
use crate::audio::AudioOut;
use crate::consoles::roms::BUILTIN_ROMS;
use crate::save_files::{ensure_saves_dir, saves_dir};
use eframe::egui;
use rand::Rng;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

pub const TOTAL_BOOT_STEPS: usize = 8;
pub const ROM_SCAN_STEP_INDEX: usize = 6;

pub struct BootProgress {
    milestones: [u32; TOTAL_BOOT_STEPS + 1],
}

impl BootProgress {
    pub fn new_random() -> Self {
        let mut rng = rand::thread_rng();
        let mut milestones = [0u32; TOTAL_BOOT_STEPS + 1];
        let mut current = 0u32;

        for (i, slot) in milestones
            .iter_mut()
            .enumerate()
            .take(TOTAL_BOOT_STEPS)
            .skip(1)
        {
            let remaining_steps = (TOTAL_BOOT_STEPS - i) as u32;
            let min_next = current + 4;
            let max_next = (100 - remaining_steps * 4).max(min_next + 1);
            current = rng.gen_range(min_next..=max_next);
            *slot = current;
        }

        milestones[TOTAL_BOOT_STEPS] = 100;
        Self { milestones }
    }

    pub fn percent_at(&self, step: usize) -> u32 {
        let clamped = step.min(TOTAL_BOOT_STEPS);
        self.milestones[clamped]
    }
}

fn exe_neighbor(filename: &str) -> PathBuf {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(dir) = exe_path.parent() {
            return dir.join(filename);
        }
    }
    PathBuf::from(filename)
}

fn count_gallery_screenshots() -> usize {
    let Ok(entries) = fs::read_dir(exe_neighbor("screenshots")) else {
        return 0;
    };
    entries
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|s| s.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("png") || ext.eq_ignore_ascii_case("bmp"))
                .unwrap_or(false)
        })
        .count()
}

fn format_console_breakdown() -> String {
    let gb = BUILTIN_ROMS.iter().filter(|r| r.ext == "gb").count();
    let gbc = BUILTIN_ROMS.iter().filter(|r| r.ext == "gbc").count();
    let nes = BUILTIN_ROMS.iter().filter(|r| r.ext == "nes").count();
    let a26 = BUILTIN_ROMS.iter().filter(|r| r.ext == "a26").count();
    let ody = BUILTIN_ROMS.iter().filter(|r| r.ext == "ody").count();
    let ch8 = BUILTIN_ROMS.iter().filter(|r| r.ext == "ch8").count();
    format!(
        "{} GB, {} GBC, {} NES, {} A26, {} ODY, {} CH8",
        gb, gbc, nes, a26, ody, ch8
    )
}

pub fn describe_upcoming_step(step: usize) -> String {
    match step {
        0 => {
            if saves_dir().exists() {
                "Checking saves/ directory... found".to_string()
            } else {
                "Checking saves/ directory... creating saves/".to_string()
            }
        }
        1 => {
            if exe_neighbor("screenshots").exists() {
                "Checking screenshots/ directory... found".to_string()
            } else {
                "Checking screenshots/ directory... creating screenshots/".to_string()
            }
        }
        2 => {
            let count = count_gallery_screenshots();
            format!("Loading screenshots into gallery ({} found)...", count)
        }
        3 => {
            if exe_neighbor("settings.json").is_file() {
                "Checking settings.json... found".to_string()
            } else {
                "Checking settings.json... creating settings.json".to_string()
            }
        }
        4 => {
            if exe_neighbor("recent_games.json").is_file() {
                "Checking recent_games.json... found".to_string()
            } else {
                "Checking recent_games.json... creating recent_games.json".to_string()
            }
        }
        5 => "Initializing stereo cpal audio output stream".to_string(),
        ROM_SCAN_STEP_INDEX => format_rom_scan_line(0),
        7 => "Spawning 6-core rustbox-emu-worker thread".to_string(),
        _ => "All 6 console cores ready — launching RustBox".to_string(),
    }
}

pub fn format_rom_scan_line(tick: usize) -> String {
    let total = BUILTIN_ROMS.len();
    if total == 0 {
        return "Scanning bundled ROM catalog (GB, GBC, NES, A26, ODY, CH8)".to_string();
    }
    let idx = (tick * 17) % total;
    let rom = &BUILTIN_ROMS[idx];
    let tag = rom.ext.to_ascii_uppercase();
    format!("Loading ROM [{}/{}]: [{}] {}", idx + 1, total, tag, rom.title)
}

pub fn execute_boot_step(step: usize, ctx: &egui::Context, staging: &mut BootStaging) -> String {
    match step {
        0 => {
            let existed = saves_dir().exists();
            ensure_saves_dir();
            if existed {
                "Checked saves/ directory (exists)".to_string()
            } else {
                "Created saves/ directory".to_string()
            }
        }
        1 => {
            let existed = exe_neighbor("screenshots").exists();
            ScreenshotControl::ensure_dir();
            if existed {
                "Checked screenshots/ directory (exists)".to_string()
            } else {
                "Created screenshots/ directory".to_string()
            }
        }
        2 => {
            let count = count_gallery_screenshots();
            format!("Loaded {} screenshots into gallery", count)
        }
        3 => {
            let existed = exe_neighbor("settings.json").is_file();
            staging.settings = Some(Settings::new());
            if existed {
                "Loaded settings.json".to_string()
            } else {
                "Created default settings.json".to_string()
            }
        }
        4 => {
            let existed = exe_neighbor("recent_games.json").is_file();
            staging.recent_roms = Some(RecentRoms::new());
            if existed {
                "Loaded recent_games.json".to_string()
            } else {
                "Created recent_games.json".to_string()
            }
        }
        5 => {
            let audio = Arc::new(AudioOut::new());
            if let Some(settings) = &staging.settings {
                settings.audio.apply(&audio);
            }
            staging.audio = Some(audio);
            "Stereo cpal audio engine ready".to_string()
        }
        ROM_SCAN_STEP_INDEX => {
            staging.rom_explorer = Some(RomExplorer::new());
            staging.screen = Some(ScreenRenderer::new());
            format!(
                "Indexed {} ROMs ({})",
                BUILTIN_ROMS.len(),
                format_console_breakdown()
            )
        }
        7 => {
            if let (Some(settings), Some(audio)) = (&staging.settings, &staging.audio) {
                let palette = settings.chip8_palette.colors();
                staging.runner = Some(EmulationRunner::new(ctx, palette, Arc::clone(audio)));
            }
            "Emulation worker thread online (6 cores)".to_string()
        }
        _ => "All 6 console cores ready".to_string(),
    }
}
