#[derive(Clone, Copy)]
pub struct OdysseyControls {
    pub p1_up: bool,
    pub p1_down: bool,
    pub p1_left: bool,
    pub p1_right: bool,
    pub p1_reset: bool,
    pub english_up: bool,
    pub english_down: bool,
    pub toggle_overlay: bool,
    prev_toggle_overlay: bool,
    pub overlay_enabled: bool,
}

impl Default for OdysseyControls {
    fn default() -> Self {
        Self::new()
    }
}

impl OdysseyControls {
    pub fn new() -> Self {
        Self {
            p1_up: false,
            p1_down: false,
            p1_left: false,
            p1_right: false,
            p1_reset: false,
            english_up: false,
            english_down: false,
            toggle_overlay: false,
            prev_toggle_overlay: false,
            overlay_enabled: true,
        }
    }

    pub fn update_from_keys(&mut self, keys: &[bool; 16]) {
        // Shared 8-key GB/Console mapping:
        // keys[5]=Up, keys[8]=Down, keys[7]=Left, keys[9]=Right,
        // keys[0]=A (Serve/Reset), keys[10]=B (English Up), keys[14]=Select (English Down), keys[13]=Start (Toggle TV Overlay)
        self.p1_up = keys[5];
        self.p1_down = keys[8];
        self.p1_left = keys[7];
        self.p1_right = keys[9];
        self.p1_reset = keys[0];
        self.english_up = keys[10];
        self.english_down = keys[14];

        let overlay_btn = keys[13];
        if overlay_btn && !self.prev_toggle_overlay {
            self.overlay_enabled = !self.overlay_enabled;
        }
        self.prev_toggle_overlay = overlay_btn;
        self.toggle_overlay = overlay_btn;
    }
}
