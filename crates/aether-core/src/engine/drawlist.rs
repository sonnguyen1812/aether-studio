#[derive(Clone, Debug)]
pub struct DrawList {
    /// 8 f32 per segment: x1, y1, x2, y2, r, g, b, a
    pub segments: Vec<f32>,
    /// 7 f32 per circle: x, y, radius, r, g, b, a
    pub circles: Vec<f32>,
    pub background: [f32; 3],
}

impl Default for DrawList {
    fn default() -> Self {
        Self {
            segments: Vec::with_capacity(4096),
            circles: Vec::with_capacity(1024),
            background: [0.043, 0.055, 0.067],
        }
    }
}

impl DrawList {
    pub fn clear(&mut self, bg: [f32; 3]) {
        self.segments.clear();
        self.circles.clear();
        self.background = bg;
    }

    #[inline]
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, rgb: [f32; 3], alpha: f32) {
        self.segments.extend_from_slice(&[x1, y1, x2, y2, rgb[0], rgb[1], rgb[2], alpha]);
    }

    #[inline]
    pub fn circle(&mut self, x: f32, y: f32, radius: f32, rgb: [f32; 3], alpha: f32) {
        self.circles.extend_from_slice(&[x, y, radius, rgb[0], rgb[1], rgb[2], alpha]);
    }
}
