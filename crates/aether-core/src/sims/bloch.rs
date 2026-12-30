use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::fft::fft1d;
const N: usize = 256;
const L: f64 = 64.0;
const DX: f64 = L / N as f64;
const HIST: usize = 96;
const TAU: f64 = std::f64::consts::TAU;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("force", "Force F", -2.0, 2.0, 0.01, 0.35), ParamSpec::range("lattice_depth", "Lattice Depth V₀", 0.0, 8.0, 0.1, 2.0),
    ParamSpec::range("lattice_period", "Lattice Period a", 2.0, 32.0, 0.5, 8.0), ParamSpec::range("dt", "Time Step dt", 0.001, 0.05, 0.001, 0.01),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.05, 1.0), ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "bloch_oscillation", name: "Bloch Oscillation" }, PresetSpec { id: "wannier_stark", name: "Wannier-Stark Ladder" },
    PresetSpec { id: "band_transport", name: "Band Transport" }, PresetSpec { id: "breathing_packet", name: "Breathing Packet" },
    PresetSpec { id: "landau_zener", name: "Landau-Zener" },
];
pub struct BlochSim {
    width: u32, height: u32, seed: u64, rng: u64, force: f64, lattice_depth: f64, lattice_period: f64, dt: f64, time_scale: f64,
    re: Vec<f64>, im: Vec<f64>, k: Vec<f64>, k2: Vec<f64>, vpot: Vec<f64>, norm: f64, energy: f64, position: f64, velocity: f64,
    steps: u64, time: f64, dragging: bool, hist: Vec<f32>, head: usize, count: usize,
}
impl BlochSim {
    pub const META: SimMeta = SimMeta {
        id: "bloch", name: "Bloch Oscillations", category: "Quantum",
        description: "1D quantum wave packet on a periodic ring under a cosine lattice and constant force, solved via split-step Fourier.",
        equation: "i ∂ψ/∂t = [-1/2 ∂²/∂x² + V₀ cos(2πx/a) - F x] ψ", controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let k: Vec<f64> = (0..N).map(|i| { let m = if i <= N / 2 { i as f64 } else { i as f64 - N as f64 }; m * TAU / L }).collect();
        let (k2, s) = (k.iter().map(|v| v * v).collect::<Vec<f64>>(), if seed == 0 { 1337 } else { seed });
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed: s, rng: s ^ 0x9e37_79b9_7f4a_7c15,
            force: 0.35, lattice_depth: 2.0, lattice_period: 8.0, dt: 0.01, time_scale: 1.0,
            re: vec![0.0; N], im: vec![0.0; N], k, k2, vpot: vec![0.0; N], norm: 1.0, energy: 0.0, position: 0.0, velocity: 0.0,
            steps: 0, time: 0.0, dragging: false, hist: vec![0.0; HIST * N], head: 0, count: 0,
        };
        sim.reset(); sim
    }
    fn rand(&mut self) -> f64 {
        let mut x = self.rng; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.rng = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn rebuild_potential(&mut self) {
        let a = self.lattice_period.max(0.5);
        for i in 0..N { let x = (i as f64 + 0.5) * DX; self.vpot[i] = self.lattice_depth * (TAU * x / a).cos() - self.force * (x - 0.5 * L); }
    }
    fn measure(&mut self) {
        let (mut n, mut pos) = (0.0, 0.0);
        for i in 0..N { let rho = self.re[i] * self.re[i] + self.im[i] * self.im[i]; n += rho; pos += rho * (i as f64 + 0.5) * DX; }
        let (mut rk, mut ik, mut psum, mut ke, mut pe) = (self.re.clone(), self.im.clone(), 0.0, 0.0, 0.0);
        fft1d(&mut rk, &mut ik, false);
        for i in 0..N {
            let a2 = rk[i] * rk[i] + ik[i] * ik[i]; psum += a2 * self.k[i]; ke += 0.5 * self.k2[i] * a2;
            pe += self.vpot[i] * (self.re[i] * self.re[i] + self.im[i] * self.im[i]);
        }
        let inv = if n > 1e-12 { 1.0 / n } else { 0.0 };
        self.norm = n; self.position = pos * inv; self.velocity = psum * inv; self.energy = (ke + pe) * inv;
    }
    fn push_hist(&mut self) {
        let maxv = (0..N).map(|i| self.re[i] * self.re[i] + self.im[i] * self.im[i]).fold(1e-9f64, f64::max);
        let inv = 1.0 / maxv;
        for i in 0..N { self.hist[self.head * N + i] = ((self.re[i] * self.re[i] + self.im[i] * self.im[i]) * inv) as f32; }
        self.head = (self.head + 1) % HIST; if self.count < HIST { self.count += 1; }
    }
    fn kick(&mut self, h: f64) {
        for i in 0..N {
            let (s, c) = (-self.vpot[i] * h).sin_cos();
            let (r, m) = (self.re[i] * c - self.im[i] * s, self.re[i] * s + self.im[i] * c); self.re[i] = r; self.im[i] = m;
        }
    }
}
impl Simulation for BlochSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) {
        let (x0, sigma, k0, mut n) = (0.5 * L, 3.0, 1.6, 0.0);
        for i in 0..N {
            let x = (i as f64 + 0.5) * DX;
            let mut d = x - x0; if d > 0.5 * L { d -= L; } if d < -0.5 * L { d += L; }
            let (env, ph) = ((-(d * d) / (2.0 * sigma * sigma)).exp(), k0 * x + 0.15 * (self.rand() - 0.5));
            self.re[i] = env * ph.cos(); self.im[i] = env * ph.sin(); n += env * env;
        }
        let sc = 1.0 / n.max(1e-12).sqrt(); for i in 0..N { self.re[i] *= sc; self.im[i] *= sc; }
        self.rebuild_potential(); self.steps = 0; self.time = 0.0; self.head = 0; self.count = 0; self.measure(); self.push_hist();
    }
    fn step(&mut self, dt: f32) {
        let h = (dt as f64 * self.time_scale * self.dt / 0.01).clamp(1e-4, 0.05);
        self.kick(0.5 * h); fft1d(&mut self.re, &mut self.im, false);
        for i in 0..N {
            let (s, c) = (-0.5 * self.k2[i] * h).sin_cos();
            let (r, m) = (self.re[i] * c - self.im[i] * s, self.re[i] * s + self.im[i] * c);
            self.re[i] = r; self.im[i] = m;
        }
        fft1d(&mut self.re, &mut self.im, true); self.kick(0.5 * h);
        self.steps += 1; self.time += h; self.measure(); self.push_hist();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "force" => self.force = value.as_f64().unwrap_or(self.force),
            "lattice_depth" => self.lattice_depth = value.as_f64().unwrap_or(self.lattice_depth),
            "lattice_period" => self.lattice_period = value.as_f64().unwrap_or(self.lattice_period).max(1.0),
            "dt" => self.dt = value.as_f64().unwrap_or(self.dt).clamp(0.001, 0.05),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(self.time_scale).max(0.05),
            "seed" => { let s = value.as_i64().unwrap_or(self.seed as i64).max(1) as u64; self.seed = s; self.rng = s ^ 0x9e37_79b9_7f4a_7c15; }
            _ => return,
        }
        if matches!(key, "force" | "lattice_depth" | "lattice_period") { self.rebuild_potential(); self.measure(); }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "force" => ParamValue::Float(self.force), "lattice_depth" => ParamValue::Float(self.lattice_depth),
            "lattice_period" => ParamValue::Float(self.lattice_period), "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Int(self.seed as i64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        let (f, v, a, dt, ts) = match id {
            "bloch_oscillation" => (0.35, 2.0, 8.0, 0.01, 1.0), "wannier_stark" => (0.8, 3.5, 6.0, 0.01, 1.0),
            "band_transport" => (0.15, 0.8, 12.0, 0.01, 1.2), "breathing_packet" => (0.0, 2.5, 8.0, 0.01, 1.0),
            "landau_zener" => (0.6, 1.5, 10.0, 0.008, 1.5), _ => (self.force, self.lattice_depth, self.lattice_period, self.dt, self.time_scale),
        };
        self.force = f; self.lattice_depth = v; self.lattice_period = a; self.dt = dt; self.time_scale = ts; self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        let frac = (x / self.width.max(1) as f32).clamp(0.0, 1.0) as f64;
        match kind { PointerKind::Down => self.dragging = true, PointerKind::Up => self.dragging = false, PointerKind::Move if !self.dragging => return, _ => {} }
        let k_shift = (frac - 0.5) * 6.0;
        for i in 0..N {
            let (s, c) = (k_shift * (i as f64 + 0.5) * DX).sin_cos();
            let (r, m) = (self.re[i] * c - self.im[i] * s, self.re[i] * s + self.im[i] * c);
            self.re[i] = r; self.im[i] = m;
        }
        self.measure();
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("Position".into(), format!("{:.3}", self.position)), ("Group Velocity".into(), format!("{:.4}", self.velocity)),
             ("Norm".into(), format!("{:.6}", self.norm)), ("Energy".into(), format!("{:.4}", self.energy)), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Position".into(), self.position)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let (wave_h, kymo_h) = ((h / 4).max(2), h - (h / 4).max(2));
        let mut field = vec![0.0f32; w * h];
        for y in 0..kymo_h {
            let row = if self.count == 0 { 0 } else { let age = ((kymo_h - 1 - y) * self.count / kymo_h.max(1)).min(HIST - 1); (self.head + HIST - 1 - age) % HIST };
            for x in 0..w { field[y * w + x] = self.hist[row * N + (x * N / w).min(N - 1)]; }
        }
        let max_amp = (0..N).map(|i| (self.re[i] * self.re[i] + self.im[i] * self.im[i]).sqrt()).fold(1e-9f64, f64::max);
        for x in 0..w {
            let sx = (x * N / w).min(N - 1);
            let a = ((self.re[sx] * self.re[sx] + self.im[sx] * self.im[sx]).sqrt() / max_amp) as f32;
            let (mid, dy) = (kymo_h + wave_h / 2, ((a * wave_h as f32 * 0.45).round() as usize).min(wave_h / 2 - 1));
            for y in mid.saturating_sub(dy)..=(mid + dy).min(h - 1) { field[y * w + x] = 1.0; }
        }
        write_field(&field, w, h, out, colormap, 0.0, 1.0); true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn norm_conserved() {
        let mut sim = BlochSim::new(128, 96, 7); sim.apply_preset("bloch_oscillation"); let n0 = sim.norm; for _ in 0..60 { sim.step(1.0 / 60.0); }
        assert!(((sim.norm - n0) / n0.max(1e-12)).abs() < 1e-6 && sim.re.iter().chain(&sim.im).all(|v| v.is_finite()));
    }
    #[test]
    fn bloch_com_oscillates() {
        let mut sim = BlochSim::new(128, 96, 3); sim.apply_preset("bloch_oscillation"); let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for _ in 0..600 { sim.step(1.0 / 60.0); lo = lo.min(sim.position); hi = hi.max(sim.position); }
        assert!(TAU / sim.force > 0.0 && (hi - lo) > 0.05 && sim.velocity.is_finite() && sim.energy.is_finite(), "COM span {}", hi - lo);
    }
    #[test]
    fn render_and_presets_work() {
        let (mut sim, mut buf) = (BlochSim::new(160, 120, 11), vec![0u8; 160 * 120 * 4]);
        for p in ["bloch_oscillation", "wannier_stark", "band_transport", "breathing_packet", "landau_zener"] {
            sim.apply_preset(p); for _ in 0..8 { sim.step(1.0 / 60.0); }
            assert!(sim.re.iter().chain(&sim.im).all(|v| v.is_finite()) && sim.metrics().len() >= 5);
        }
        assert!(sim.render_field(&mut buf, 160, 120, "copper") && buf.chunks_exact(4).all(|px| px[3] == 255));
        assert!(buf.chunks_exact(4).any(|px| px[0] != buf[0] || px[1] != buf[1]), "render non-uniform");
        sim.pointer(PointerKind::Down, 80.0, 40.0, 1); sim.pointer(PointerKind::Move, 100.0, 40.0, 1); sim.pointer(PointerKind::Up, 100.0, 40.0, 0);
        for _ in 0..5 { sim.step(1.0 / 60.0); }
        assert!(sim.re.iter().chain(&sim.im).all(|v| v.is_finite()));
    }
}
