use super::rng::Rng;

pub struct Noise2D {
    perm: [u8; 512],
    grad: [f32; 256],
}

impl Noise2D {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut base = [0u8; 256];
        for (i, b) in base.iter_mut().enumerate() {
            *b = i as u8;
        }
        rng.shuffle(&mut base);
        let mut perm = [0u8; 512];
        for i in 0..512 {
            perm[i] = base[i & 255];
        }
        let mut grad = [0.0f32; 256];
        for g in grad.iter_mut() {
            *g = rng.range_f32(-1.0, 1.0);
        }
        Self { perm, grad }
    }

    #[inline]
    fn fade(t: f32) -> f32 {
        t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
    }

    pub fn noise2d(&self, x: f32, y: f32) -> f32 {
        let xi = x.floor() as i32;
        let yi = y.floor() as i32;
        let xf = x - xi as f32;
        let yf = y - yi as f32;
        let xx = (xi & 255) as usize;
        let yy = (yi & 255) as usize;
        let h00 = self.grad[self.perm[xx + self.perm[yy] as usize] as usize];
        let h10 = self.grad[self.perm[xx + 1 + self.perm[yy] as usize] as usize];
        let h01 = self.grad[self.perm[xx + self.perm[yy + 1] as usize] as usize];
        let h11 = self.grad[self.perm[xx + 1 + self.perm[yy + 1] as usize] as usize];
        let u = Self::fade(xf);
        let v = Self::fade(yf);
        let nx0 = h00 + (h10 - h00) * u;
        let nx1 = h01 + (h11 - h01) * u;
        nx0 + (nx1 - nx0) * v
    }

    pub fn fbm(&self, x: f32, y: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
        let mut amp = 0.5;
        let mut freq = 1.0;
        let mut sum = 0.0;
        let mut norm = 0.0;
        for _ in 0..octaves {
            sum += amp * self.noise2d(x * freq, y * freq);
            norm += amp;
            amp *= gain;
            freq *= lacunarity;
        }
        sum / norm.max(1e-6)
    }
}
