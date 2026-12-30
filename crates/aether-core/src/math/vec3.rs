#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub const fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    pub fn len_sq(self) -> f64 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    #[inline]
    pub fn len(self) -> f64 {
        self.x.hypot(self.y).hypot(self.z)
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let l = self.len();
        if l > 1e-12 {
            self.scale(1.0 / l)
        } else {
            Self::zero()
        }
    }

    #[inline]
    pub fn rotate(self, yaw: f64, pitch: f64, roll: f64) -> Self {
        let mut x = self.x;
        let mut y = self.y;
        let mut z = self.z;
        if roll != 0.0 {
            let (s, c) = roll.sin_cos();
            let nx = x * c - y * s;
            let ny = x * s + y * c;
            x = nx;
            y = ny;
        }
        if pitch != 0.0 {
            let (s, c) = pitch.sin_cos();
            let ny = y * c - z * s;
            let nz = y * s + z * c;
            y = ny;
            z = nz;
        }
        if yaw != 0.0 {
            let (s, c) = yaw.sin_cos();
            let nx = x * c + z * s;
            let nz = -x * s + z * c;
            x = nx;
            z = nz;
        }
        Self::new(x, y, z)
    }

    pub fn project(self, width: f32, height: f32, scale: f32, yaw: f32, pitch: f32, roll: f32) -> (f32, f32, f32) {
        let r = self.rotate(yaw as f64, pitch as f64, roll as f64);
        let dist = 3.2_f64;
        let persp = dist / (dist - r.z).max(0.25);
        let sx = width * 0.5 + (r.x * scale as f64 * persp) as f32;
        let sy = height * 0.5 - (r.y * scale as f64 * persp) as f32;
        (sx, sy, persp as f32)
    }
}
