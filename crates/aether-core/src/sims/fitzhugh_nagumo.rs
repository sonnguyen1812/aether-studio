//! FitzHugh–Nagumo excitable medium on a 96×96 toroidal grid.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::Rng;

const N: usize = 96;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "v", label: "Membrane v" },
    SelectOption { value: "w", label: "Recovery w" },
    SelectOption { value: "both", label: "Both" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("stimulus", "Stimulus Current I", 0.0, 1.0, 0.02, 0.3),
    ParamSpec::range("epsilon", "Recovery ε", 0.01, 0.3, 0.01, 0.08),
    ParamSpec::range("beta", "Threshold β", 0.0, 1.5, 0.05, 0.7),
    ParamSpec::range("gamma", "Recovery γ", 0.2, 2.0, 0.05, 0.8),
    ParamSpec::range("diffusion", "Diffusion D", 0.05, 1.0, 0.05, 0.3),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "v", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "traveling_pulse", name: "Traveling Action Potential" },
    PresetSpec { id: "spiral_wave", name: "Spiral Wave" },
    PresetSpec { id: "periodic", name: "Periodic Oscillation" },
    PresetSpec { id: "quiescent", name: "Quiescent" },
    PresetSpec { id: "depressed", name: "Depressed / Refractory" },
];

pub struct FitzhughNagumoSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String, view_mode: String,
    v: Vec<f32>, w: Vec<f32>, vn: Vec<f32>, wn: Vec<f32>, field: Vec<f32>,
    stimulus: f64, epsilon: f64, beta: f64, gamma: f64, diffusion: f64, time_scale: f64, steps: u64, excited: f64,
}

impl FitzhughNagumoSim {
    pub const META: SimMeta = SimMeta {
        id: "fitzhugh_nagumo", name: "FitzHugh–Nagumo Excitable Medium", category: "Neuroscience",
        description: "Two-variable FitzHugh–Nagumo nerve model on a 2D tissue: traveling action potentials, refractory tails and rotating spiral waves.",
        equation: "∂v/∂t = v − v³/3 − w + D∇²v + I,  ∂w/∂t = ε(v + β − γw)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "fire",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, rng: Rng::new(seed.max(1)), preset: "traveling_pulse".into(), view_mode: "v".into(),
            v: vec![-1.0; N * N], w: vec![0.0; N * N], vn: vec![0.0; N * N], wn: vec![0.0; N * N], field: Vec::new(),
            stimulus: 0.3, epsilon: 0.08, beta: 0.7, gamma: 0.8, diffusion: 0.3, time_scale: 1.0, steps: 0, excited: 0.0,
        };
        s.reset();
        s
    }
    #[inline]
    fn idx(x: usize, y: usize) -> usize { y * N + x }
    fn lap(f: &[f32], x: usize, y: usize) -> f32 {
        let (xm, xp, ym, yp) = ((x + N - 1) % N, (x + 1) % N, (y + N - 1) % N, (y + 1) % N);
        f[Self::idx(xm, y)] + f[Self::idx(xp, y)] + f[Self::idx(x, ym)] + f[Self::idx(x, yp)] - 4.0 * f[Self::idx(x, y)]
    }
    fn substep(&mut self, h: f32, t: f32) {
        let (eps, beta, gamma, d) = (self.epsilon as f32, self.beta as f32, self.gamma as f32, self.diffusion as f32);
        let base = self.stimulus as f32;
        let (pulse, noise) = if self.preset == "periodic" {
            let p = 0.35 * (t * 0.45).sin();
            let n = (self.rng.range(0.0, 1.0) as f32 - 0.5) * 0.06;
            (p, n)
        } else { (0.0, 0.0) };
        let input = base + pulse + noise;
        for y in 0..N {
            for x in 0..N {
                let i = Self::idx(x, y);
                let (v, w) = (self.v[i], self.w[i]);
                let dv = v - v * v * v / 3.0 - w + d * Self::lap(&self.v, x, y) + input;
                let dw = eps * (v + beta - gamma * w);
                self.vn[i] = (v + h * dv).clamp(-3.0, 3.0);
                self.wn[i] = (w + h * dw).clamp(-2.0, 3.0);
            }
        }
        std::mem::swap(&mut self.v, &mut self.vn);
        std::mem::swap(&mut self.w, &mut self.wn);
    }
}

impl Simulation for FitzhughNagumoSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1));
        self.steps = 0;
        self.v.fill(-1.0);
        self.w.fill(0.0);
        let (cx, cy) = (N / 2, N / 2);
        match self.preset.as_str() {
            "traveling_pulse" => {
                for x in 0..2 { for y in 0..N { self.v[Self::idx(x, y)] = 1.2; } }
            }
            "spiral_wave" => {
                for y in cy..N { self.v[Self::idx(cx, y)] = 1.2; }
                for x in cx..N { self.v[Self::idx(x, cy)] = 1.2; }
                for y in (cy + 1)..N { for x in (cx + 1)..N { self.w[Self::idx(x, y)] = 0.5; } }
            }
            "periodic" => {
                self.stimulus = 0.45;
                for i in 0..N * N {
                    self.v[i] = -0.8 + 0.3 * (self.rng.range(0.0, 1.0) as f32);
                    self.w[i] = 0.1;
                }
            }
            "depressed" => { self.v.fill(-1.2); self.w.fill(0.6); }
            _ => {}
        }
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 8.0;
        if total <= 0.0 { return; }
        let nsub = ((total / 0.1).ceil() as usize).max(1);
        let h = (total / nsub as f64) as f32;
        for k in 0..nsub {
            let t = (self.steps as f64 * total + k as f64 * h as f64) as f32;
            self.substep(h, t);
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "stimulus" => self.stimulus = value.as_f64().unwrap_or(0.3).clamp(0.0, 1.0),
            "epsilon" => self.epsilon = value.as_f64().unwrap_or(0.08).clamp(0.01, 0.3),
            "beta" => self.beta = value.as_f64().unwrap_or(0.7).clamp(0.0, 1.5),
            "gamma" => self.gamma = value.as_f64().unwrap_or(0.8).clamp(0.2, 2.0),
            "diffusion" => self.diffusion = value.as_f64().unwrap_or(0.3).clamp(0.05, 1.0),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("v").to_string(),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "stimulus" => ParamValue::Float(self.stimulus), "epsilon" => ParamValue::Float(self.epsilon),
            "beta" => ParamValue::Float(self.beta), "gamma" => ParamValue::Float(self.gamma),
            "diffusion" => ParamValue::Float(self.diffusion), "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()), "seed" => ParamValue::Float(self.seed as f64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "traveling_pulse" | "spiral_wave" | "periodic" | "quiescent" | "depressed" => id.to_string(), _ => "traveling_pulse".into() };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move { return; }
        let gx = ((x / self.width.max(1) as f32) * N as f32).clamp(0.0, N as f32 - 1.0) as usize;
        let gy = ((y / self.height.max(1) as f32) * N as f32).clamp(0.0, N as f32 - 1.0) as usize;
        for dy in 0..4 { for dx in 0..4 {
            let i = Self::idx((gx + dx) % N, (gy + dy) % N);
            if buttons & 2 != 0 { self.w[i] = (self.w[i] + 1.5).clamp(-2.0, 3.0); } else { self.v[i] = 1.2; }
        } }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mut ex = 0usize;
        let mut mw = 0.0f64;
        for i in 0..N * N { if self.v[i] > 0.0 { ex += 1; } mw += self.w[i] as f64; }
        vec![
            ("Excited Fraction".into(), format!("{:.3}", ex as f64 / (N * N) as f64)),
            ("Mean Recovery".into(), format!("{:.3}", mw / (N * N) as f64)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        let ex = (0..N * N).filter(|&i| self.v[i] > 0.0).count() as f64 / (N * N) as f64;
        Some(("Excited Fraction".into(), ex))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        self.field.resize(w * h, 0.0);
        for py in 0..h {
            for px in 0..w {
                let i = Self::idx((px * N / w).min(N - 1), (py * N / h).min(N - 1));
                let val = match self.view_mode.as_str() {
                    "w" => self.w[i] + 2.0,
                    "both" => (self.v[i] + 2.0) * 0.5 + (self.w[i] + 2.0) * 0.5,
                    _ => self.v[i] + 2.0,
                };
                self.field[py * w + px] = if val.is_finite() { val.clamp(0.0, 4.0) } else { 0.0 };
            }
        }
        write_field(&self.field, w, h, out, colormap, 0.0, 4.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn excited_fraction(s: &FitzhughNagumoSim) -> f64 {
        (0..N * N).filter(|&i| s.v[i] > 0.0).count() as f64 / (N * N) as f64
    }
    #[test]
    fn traveling_pulse_spreads() {
        let mut s = FitzhughNagumoSim::new(800, 600, 1);
        s.apply_preset("traveling_pulse");
        for _ in 0..30 { s.step(1.0 / 60.0); }
        let f1 = excited_fraction(&s);
        assert!(f1 > 0.005, "excited fraction {f1} did not exceed 0.005");
        for _ in 0..30 { s.step(1.0 / 60.0); }
        let f2 = excited_fraction(&s);
        assert!(f2 > 0.005, "excited fraction {f2} did not stay above 0.005");
        assert!((f2 - f1).abs() > 1e-4, "excited fraction stayed constant: {f1} vs {f2}");
    }
    #[test]
    fn spiral_wave_bounded_nonuniform() {
        let mut s = FitzhughNagumoSim::new(800, 600, 1);
        s.apply_preset("spiral_wave");
        for _ in 0..60 { s.step(1.0 / 60.0); }
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for i in 0..N * N {
            assert!(s.v[i].is_finite() && s.w[i].is_finite(), "non-finite state at {i}");
            assert!(s.v[i].abs() <= 3.0 && s.w[i].abs() <= 3.0, "state escaped bounds at {i}");
            lo = lo.min(s.v[i]);
            hi = hi.max(s.v[i]);
        }
        assert!(hi - lo > 1e-3, "spiral wave field is uniform: {lo}..{hi}");
    }
    #[test]
    fn presets_render_and_pointer() {
        let mut s = FitzhughNagumoSim::new(800, 600, 1);
        for p in ["traveling_pulse", "spiral_wave", "periodic", "quiescent", "depressed"] {
            s.apply_preset(p);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            for vm in ["v", "w", "both"] {
                s.set_param("view_mode", ParamValue::Str(vm.into()));
                let mut out = vec![0u8; 48 * 48 * 4];
                assert!(s.render_field(&mut out, 48, 48, "fire"));
                assert!(out.iter().any(|&b| b != 0), "render was blank for {p}/{vm}");
            }
        }
        s.apply_preset("quiescent");
        let before_v = s.v[0];
        s.pointer(PointerKind::Down, 0.0, 0.0, 0);
        assert!(s.v[0] > before_v, "pointer did not excite cell");
        s.pointer(PointerKind::Down, 0.0, 0.0, 2);
        assert!(s.w[0] > 0.0, "pointer did not hyperpolarize cell");
    }
}
