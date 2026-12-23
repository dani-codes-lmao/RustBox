pub trait Console {
    /// Advance the hardware by one frame (or one CPU step)
    fn tick_frame(&mut self);
    
    /// Return the current frame as a 1D slice of 0x00RRGGBB pixels
    fn get_frame_buffer(&self) -> &[u32];
    
    /// Return (width, height) of the console's native screen
    fn resolution(&self) -> (usize, usize);
    
    /// Update controller/keyboard state (16 generic buttons)
    fn set_keys(&mut self, keys: &[bool; 16]);
    
    /// Load ROM bytes into the console's memory
    fn load_rom(&mut self, data: &[u8]);
}
