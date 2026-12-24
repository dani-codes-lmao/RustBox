pub trait Console {
    fn name(&self) -> &'static str;
    fn tick_frame(&mut self);

    /// Returns pixels in `0x00RRGGBB` format (length must equal `width * height`).
    fn get_frame_buffer(&self) -> &[u32];

    fn resolution(&self) -> (usize, usize);
    fn set_keys(&mut self, keys: &[bool; 16]);
    fn load_rom(&mut self, data: &[u8]);

    /// Optional color palette override (4 shades for GB; [bg, fg, _, _] for CHIP-8)
    fn set_palette(&mut self, _palette: [u32; 4]) {}

    /// Returns true while a simple buzzer/tone should sound (used by CHIP-8)
    fn is_audio_active(&self) -> bool {
        false
    }

    /// Appends interleaved stereo `f32` audio samples (`[L, R, L, R, ...]`) for the host sample rate
    fn drain_audio_samples(&mut self, _sample_rate: u32, _out: &mut Vec<f32>) {}
}
