pub trait Console: Send {
    fn name(&self) -> &'static str;
    fn tick_frame(&mut self);
    fn get_frame_buffer(&self) -> &[u32]; // 0x00RRGGBB pixels, len == width * height
    fn resolution(&self) -> (usize, usize);
    fn set_keys(&mut self, keys: &[bool; 16]);
    fn load_rom(&mut self, data: &[u8]);
    fn set_palette(&mut self, _palette: [u32; 4]) {}
    fn is_audio_active(&self) -> bool { false }
    fn drain_audio_samples(&mut self, _sample_rate: u32, _out: &mut Vec<f32>) {}
}
