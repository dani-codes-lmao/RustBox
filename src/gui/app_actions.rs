use super::app_state::ActiveRustBox;
use super::ConsoleType;
use crate::consoles::roms::load::LoadedRom;
use crate::save_files::state_slot_exists;

impl ActiveRustBox {
    pub(super) fn active_palette_for(&self, target: ConsoleType) -> [u32; 4] {
        match target {
            ConsoleType::Chip8 => self.settings.chip8_palette.colors(),
            ConsoleType::GameBoy
            | ConsoleType::GameBoyColor
            | ConsoleType::Nes
            | ConsoleType::Atari2600
            | ConsoleType::MagnavoxOdyssey => self.settings.gb_palette.colors(),
        }
    }

    pub(super) fn apply_active_palette(&mut self) {
        let colors = self.active_palette_for(self.selected_console);
        self.runner.set_palette(colors);
        self.screen.mark_dirty();
    }

    pub(super) fn switch_console(&mut self, target: ConsoleType) {
        self.audio.clear();
        self.selected_console = target;
        let palette = self.active_palette_for(target);
        self.runner.switch_console(target, palette);
        self.screen.reset();
        self.rom_loaded = false;
        self.playback.reset();
        self.rom_name = "No ROM Loaded".to_string();
        self.last_rom_data = None;
    }

    pub(super) fn apply_loaded_rom(&mut self, loaded: LoadedRom) {
        let target = match loaded.ext.as_str() {
            "ch8" => ConsoleType::Chip8,
            "gb" => ConsoleType::GameBoy,
            "gbc" => ConsoleType::GameBoyColor,
            "nes" => ConsoleType::Nes,
            "a26" | "bin" => ConsoleType::Atari2600,
            "ody" | "odyssey" => ConsoleType::MagnavoxOdyssey,
            _ => return,
        };

        if let Some(path) = &loaded.source_path {
            self.recent_roms.record(path);
        }

        self.audio.clear();
        self.selected_console = target;
        let palette = self.active_palette_for(target);
        self.runner.load_rom(
            target,
            palette,
            loaded.display_name.clone(),
            loaded.data.clone(),
        );
        self.last_rom_data = Some(loaded.data);
        self.rom_name = loaded.display_name;
        self.rom_loaded = true;
        self.playback.reset();
        self.screen.reset();
    }

    pub(super) fn reset_console(&mut self) {
        let target = self.selected_console;
        let saved_rom = self.last_rom_data.clone();
        let saved_name = self.rom_name.clone();

        self.switch_console(target);
        if let Some(data) = saved_rom {
            let palette = self.active_palette_for(target);
            self.runner
                .load_rom(target, palette, saved_name.clone(), data.clone());
            self.last_rom_data = Some(data);
            self.rom_name = saved_name;
            self.rom_loaded = true;
            self.screen.reset();
        }
    }

    pub(super) fn on_pause_toggled(&mut self) {
        self.runner.reset_timing();
        if self.playback.paused {
            self.audio.clear();
        }
    }

    pub(super) fn handle_save_state_requests(&mut self) {
        if !self.rom_loaded {
            return;
        }
        let slot = self.save_states.active_slot;
        if self.save_states.save_requested {
            self.runner.save_state(slot);
            self.save_states.notify_saved(slot);
        }
        if self.save_states.load_requested && state_slot_exists(&self.rom_name, slot) {
            self.audio.clear();
            self.runner.load_state(slot);
            self.screen.mark_dirty();
            self.save_states.notify_loaded(slot);
        }
    }
}
