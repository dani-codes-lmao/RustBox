pub const SCREEN_W: usize = 320;
pub const SCREEN_H: usize = 240;

#[derive(Clone, Copy)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub half_w: f32,
    pub half_h: f32,
    pub visible: bool,
}

impl Spot {
    pub fn new(x: f32, y: f32, half_w: f32, half_h: f32, visible: bool) -> Self {
        Self {
            x,
            y,
            half_w,
            half_h,
            visible,
        }
    }

    #[inline]
    pub fn contains(&self, px: f32, py: f32) -> bool {
        self.visible
            && (px - self.x).abs() <= self.half_w
            && (py - self.y).abs() <= self.half_h
    }

    #[inline]
    pub fn overlaps(&self, other: &Spot) -> bool {
        self.visible
            && other.visible
            && (self.x - other.x).abs() <= (self.half_w + other.half_w)
            && (self.y - other.y).abs() <= (self.half_h + other.half_h)
    }

    #[inline]
    pub fn clamp_to_screen(&mut self) {
        let min_x = self.half_w + 4.0_f32;
        let max_x = (SCREEN_W as f32) - self.half_w - 4.0_f32;
        let min_y = self.half_h + 4.0_f32;
        let max_y = (SCREEN_H as f32) - self.half_h - 4.0_f32;
        self.x = self.x.clamp(min_x, max_x);
        self.y = self.y.clamp(min_y, max_y);
    }
}
