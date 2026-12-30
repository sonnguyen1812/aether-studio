use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::fft::fft1d;
use crate::math::Rng;

const N: usize = 256;
const L: f64 = 64.0;
const DX: f64 = L / N as f64;
const HIST: usize = 192;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("amplitude1", "Soliton 1 Amp", 0.1, 2.5, 0.05, 1.4),
    ParamSpec::range("amplitude2", "Soliton 2 Amp", 0.0, 2.5, 0.05, 0.7),
    ParamSpec::range("dispersion", "Dispersion", 0.2, 2.0, 0.05, 1.0),
    ParamSpec::range("nonlinearity", "Nonlinearity", 0.1, 2.0, 0.05, 1.0),
    ParamSpec::range("damping", "Damping", 0.0, 0.2, 0.005, 0.0),
    ParamSpec::range("dt", "Time Step", 0.002, 0.03, 0.001, 0.02),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "two_soliton", name: "Two-Soliton Collision" },
    PresetSpec { id: "single_soliton", name: "Single Soliton" },
    PresetSpec { id: "soliton_train", name: "Soliton Train" },
    PresetSpec { id: "kdv_turbulence", name: "KdV Turbulence" },
    PresetSpec { id: "wave_breaking", name: "Wave Breaking" },
];

pub struct SolitonSim {
    width: u32,
    height: u32,
    seed: u64,
    rng: Rng,
    preset: String,
    amplitude1: f64,
    amplitude2: f64,
    dispersion: f64,
    nonlinearity: f64,
    damping: f64,
    dt: f64,
    time_scale: f64,
    u: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
    k1: Vec<f64>,
    k2: Vec<f64>,
    k3: Vec<f64>,
    k4: Vec<f64>,
    tmp: Vec<f64>,
    k: Vec<f64>,
    hist: Vec<f32>,
    hist_head: usize,
    field: Vec<f32>,
    steps: u64,
    max_amp: f64,
    l2: f64,
    mass: f64,
    peaks: usize,
}

impl SolitonSim {
    pub const META: SimMeta = SimMeta {
        id: "soliton",
        name: "KdV Solitons",
        category: "Waves",
        description: "1D Korteweg-de Vries equation u_t + 6 u u_x + u_xxx = 0 via split-step Fourier with RK4 nonlinear step. Solitons collide elastically and preserve shape; rendered as a scrolling space-time kymograph.",
        equation: "∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0,  u = (2κ²/nl) sech²(κ(x - 2·disp·nl·A·t))",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut k = vec![0.0; N];
        let dk = std::f64::consts::TAU / L;
        for (i, ki) in k.iter_mut().enumerate() {
            let m = if i <= N / 2 { i as i64 } else { i as i64 - N as i64 };
            *ki = m as f64 * dk;
        }
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 42 } else { seed },
            rng: Rng::new(seed),
            preset: "two_soliton".into(),
            amplitude1: 1.4,
            amplitude2: 0.7,
            dispersion: 1.0,
            nonlinearity: 1.0,
            damping: 0.0,
            dt: 0.02,
            time_scale: 1.0,
            u: vec![0.0; N],
            re: vec![0.0; N],
            im: vec![0.0; N],
            k1: vec![0.0; N],
            k2: vec![0.0; N],
            k3: vec![0.0; N],
            k4: vec![0.0; N],
            tmp: vec![0.0; N],
            k,
            hist: vec![0.0; HIST * N],
            hist_head: 0,
            field: Vec::new(),
            steps: 0,
            max_amp: 0.0,
            l2: 0.0,
            mass: 0.0,
            peaks: 0,
        };
        sim.reset();
        sim
    }

    fn add_soliton(&mut self, x0: f64, amp: f64) {
        if amp <= 1e-4 {
            return;
        }
        let kappa = (self.nonlinearity * amp * 0.5).max(1e-6).sqrt();
        for i in 0..N {
            let x = i as f64 * DX;
            let mut d = (x - x0).rem_euclid(L);
            if d > 0.5 * L {
                d -= L;
            }
            let s = 1.0 / (kappa * d).cosh();
            self.u[i] += amp * s * s;
        }
    }

    fn build_initial(&mut self) {
        self.u.fill(0.0);
        match self.preset.as_str() {
            "single_soliton" => self.add_soliton(L * 0.30, self.amplitude1),
            "soliton_train" => {
                let a = self.amplitude1;
                let amps = [a, 0.82 * a, 0.68 * a, 0.55 * a, 0.42 * a];
                for (idx, &amp) in amps.iter().enumerate() {
                    self.add_soliton(L * (0.12 + 0.19 * idx as f64), amp);
                }
            }
            "kdv_turbulence" => {
                let mut rng = Rng::new(self.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(17));
                let amp = self.amplitude1;
                let mut re = vec![0.0; N];
                let mut im = vec![0.0; N];
                for m in 1..=10usize {
                    let phase = rng.next_f64() * std::f64::consts::TAU;
                    let weight = amp * (0.55 / (m as f64).sqrt()) * (0.5 + rng.next_f64());
                    re[m] = weight * phase.cos();
                    im[m] = -weight * phase.sin();
                    re[N - m] = re[m];
                    im[N - m] = -im[m];
                }
                fft1d(&mut re, &mut im, true);
                for i in 0..N {
                    self.u[i] = re[i];
                }
            }
            "wave_breaking" => {
                let a = self.amplitude1;
                let a2 = self.amplitude2.max(0.15);
                let x0 = L * 0.42;
                for i in 0..N {
                    let x = i as f64 * DX;
                    let shelf = 0.5 * a * (1.0 - ((x - x0) / 1.4).tanh());
                    let bump = 0.35 * a2 * (1.0 / ((x - L * 0.62) / 2.2).cosh()).powi(2);
                    self.u[i] = shelf + bump;
                }
            }
            _ => {
                self.add_soliton(L * 0.22, self.amplitude1);
                self.add_soliton(L * 0.46, self.amplitude2);
            }
        }
    }

    fn linear_half(&mut self, h: f64) {
        self.re.copy_from_slice(&self.u);
        self.im.fill(0.0);
        fft1d(&mut self.re, &mut self.im, false);
        let coef = self.dispersion * h * 0.5;
        for i in 0..N {
            let ki = self.k[i];
            let ang = coef * ki * ki * ki;
            let (s, c) = ang.sin_cos();
            let (r, im) = (self.re[i], self.im[i]);
            self.re[i] = r * c - im * s;
            self.im[i] = r * s + im * c;
        }
        fft1d(&mut self.re, &mut self.im, true);
        self.u.copy_from_slice(&self.re);
    }

    fn nonlinear_step(&mut self, h: f64) {
        let c = -3.0 * self.nonlinearity / (2.0 * DX);
        let rk = |src: &[f64], dst: &mut [f64]| {
            for i in 0..N {
                let ip = if i + 1 == N { 0 } else { i + 1 };
                let im = if i == 0 { N - 1 } else { i - 1 };
                let a = src[ip];
                let b = src[im];
                dst[i] = c * (a * a - b * b);
            }
        };
        rk(&self.u, &mut self.k1);
        for i in 0..N { self.tmp[i] = self.u[i] + 0.5 * h * self.k1[i]; }
        let tmp = self.tmp.clone();
        rk(&tmp, &mut self.k2);
        for i in 0..N { self.tmp[i] = self.u[i] + 0.5 * h * self.k2[i]; }
        let tmp = self.tmp.clone();
        rk(&tmp, &mut self.k3);
        for i in 0..N { self.tmp[i] = self.u[i] + h * self.k3[i]; }
        let tmp = self.tmp.clone();
        rk(&tmp, &mut self.k4);
        let h6 = h / 6.0;
        for i in 0..N {
            self.u[i] += h6 * (self.k1[i] + 2.0 * self.k2[i] + 2.0 * self.k3[i] + self.k4[i]);
        }
    }

    fn substep(&mut self, h: f64) {
        if h <= 0.0 || !h.is_finite() {
            return;
        }
        let max_u = self.u.iter().fold(0.0f64, |m, &v| m.max(v.abs())).max(0.5);
        let h_max = 2.4 * DX / (6.0 * std::f64::consts::PI * self.nonlinearity.max(0.05) * max_u);
        let n = ((h / h_max.max(1e-5)).ceil() as usize).clamp(1, 16);
        let hs = h / n as f64;
        for _ in 0..n {
            self.linear_half(hs);
            self.nonlinear_step(hs);
            self.linear_half(hs);
            if self.damping > 0.0 {
                let damp = (-self.damping * hs).exp();
                for v in self.u.iter_mut() { *v *= damp; }
            }
        }
        self.steps += 1;
    }

    fn record_history(&mut self) {
        let row = self.hist_head * N;
        for i in 0..N { self.hist[row + i] = self.u[i] as f32; }
        self.hist_head = (self.hist_head + 1) % HIST;
    }

    fn compute_metrics(&mut self) {
        let mut max_amp = 0.0f64;
        let mut sum_sq = 0.0f64;
        let mut sum = 0.0f64;
        for &v in &self.u {
            if v > max_amp { max_amp = v; }
            sum_sq += v * v;
            sum += v;
        }
        let mut peaks = 0usize;
        let thresh = 0.15 * max_amp.max(1e-6);
        for i in 0..N {
            let l = self.u[if i == 0 { N - 1 } else { i - 1 }];
            let r = self.u[if i + 1 == N { 0 } else { i + 1 }];
            if self.u[i] > l && self.u[i] >= r && self.u[i] > thresh { peaks += 1; }
        }
        self.max_amp = max_amp;
        self.l2 = (sum_sq * DX).sqrt();
        self.mass = sum * DX;
        self.peaks = peaks;
    }
}

impl Simulation for SolitonSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed);
        self.steps = 0;
        self.hist_head = 0;
        self.build_initial();
        self.compute_metrics();
        let row: Vec<f32> = self.u.iter().map(|&v| v as f32).collect();
        for r in 0..HIST { self.hist[r * N..(r + 1) * N].copy_from_slice(&row); }
    }
    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 { return; }
        let n_sub = ((dt as f64 * 60.0 * self.time_scale).round() as usize).clamp(1, 16);
        for _ in 0..n_sub { self.substep(self.dt); }
        self.compute_metrics();
        self.record_history();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            "amplitude1" => if let Some(v) = value.as_f64() { self.amplitude1 = v.clamp(0.1, 2.5); self.reset(); },
            "amplitude2" => if let Some(v) = value.as_f64() { self.amplitude2 = v.clamp(0.0, 2.5); self.reset(); },
            "dispersion" => if let Some(v) = value.as_f64() { self.dispersion = v.clamp(0.2, 2.0); },
            "nonlinearity" => if let Some(v) = value.as_f64() { self.nonlinearity = v.clamp(0.1, 2.0); },
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 0.2); },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.002, 0.03); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; self.reset(); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "amplitude1" => ParamValue::Float(self.amplitude1),
            "amplitude2" => ParamValue::Float(self.amplitude2),
            "dispersion" => ParamValue::Float(self.dispersion),
            "nonlinearity" => ParamValue::Float(self.nonlinearity),
            "damping" => ParamValue::Float(self.damping),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.amplitude1 = 1.4;
        self.amplitude2 = 0.7;
        self.dispersion = 1.0;
        self.nonlinearity = 1.0;
        self.damping = 0.0;
        self.dt = 0.02;
        self.time_scale = 1.0;
        self.preset = preset_id.to_string();
        match preset_id {
            "single_soliton" => { self.amplitude1 = 1.2; self.amplitude2 = 0.0; }
            "soliton_train" => { self.amplitude1 = 1.1; self.amplitude2 = 0.6; }
            "kdv_turbulence" => { self.amplitude1 = 1.0; self.amplitude2 = 0.0; }
            "wave_breaking" => { self.amplitude1 = 1.6; self.amplitude2 = 0.8; }
            "two_soliton" => {}
            _ => { self.preset = "two_soliton".into(); }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        if !matches!(kind, PointerKind::Down | PointerKind::Move) || !x.is_finite() {
            return;
        }
        let cx = ((x.clamp(0.0, self.width as f32) / self.width as f32) * N as f32) as f64;
        let amp = self.amplitude1 * if kind == PointerKind::Down { 0.9 } else { 0.4 };
        for i in 0..N {
            let mut d = i as f64 - cx;
            if d > (N as f64) * 0.5 { d -= N as f64; }
            if d < -(N as f64) * 0.5 { d += N as f64; }
            self.u[i] += amp * (-0.5 * (d / 2.2).powi(2)).exp();
        }
        self.compute_metrics();
        self.record_history();
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Max Amplitude".into(), format!("{:.4}", self.max_amp)),
            ("L2 Norm".into(), format!("{:.4}", self.l2)),
            ("Mass".into(), format!("{:.4}", self.mass)),
            ("Peaks".into(), format!("{}", self.peaks)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Max Amplitude".into(), self.max_amp)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        if self.field.len() != w * h { self.field.resize(w * h, 0.0); }
        let mut peak = 0.0f32;
        for &v in &self.hist { if v > peak { peak = v; } }
        let peak = peak.max(0.2);
        for y in 0..h {
            let age = ((h - 1 - y) * HIST / h).min(HIST - 1);
            let row = (self.hist_head + HIST - 1 - age) % HIST;
            for x in 0..w {
                let gx = (x * N / w).min(N - 1);
                self.field[y * w + x] = self.hist[row * N + gx];
            }
        }
        write_field(&self.field, w, h, out, colormap, -0.35 * peak, 1.05 * peak);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn single_soliton_translates_at_expected_speed() {
        let mut sim = SolitonSim::new(320, 240, 42);
        sim.apply_preset("single_soliton");
        sim.set_param("amplitude1", ParamValue::Float(1.2));
        sim.set_param("dispersion", ParamValue::Float(1.0));
        sim.set_param("nonlinearity", ParamValue::Float(1.0));
        sim.set_param("damping", ParamValue::Float(0.0));
        let amp0 = sim.max_amp;
        let peak_idx = |s: &SolitonSim| {
            let mut best = 0usize;
            for i in 0..N {
                if s.u[i] > s.u[best] { best = i; }
            }
            best
        };
        let x0 = peak_idx(&sim) as f64 * DX;
        let t_total: f64 = 2.0;
        let h: f64 = 0.005;
        let steps = (t_total / h).round() as usize;
        for _ in 0..steps { sim.substep(h); }
        let x1 = peak_idx(&sim) as f64 * DX;
        let expected = 2.0 * 1.0 * 1.0 * amp0 * t_total;
        assert!((x1 - x0 - expected).abs() < 0.35, "moved {}, expected {expected}", x1 - x0);
        sim.compute_metrics();
        assert!((sim.max_amp - amp0).abs() / amp0 < 0.08, "amp {} vs {amp0}", sim.max_amp);
    }

    #[test]
    fn collision_preserves_l2_and_amplitudes() {
        let mut sim = SolitonSim::new(320, 240, 42);
        sim.apply_preset("two_soliton");
        let l2_0 = sim.l2;
        let amp0 = sim.max_amp;
        let mass0 = sim.mass;
        let mut max_drift = 0.0f64;
        for _ in 0..1200 {
            sim.substep(0.01);
            sim.compute_metrics();
            max_drift = max_drift.max((sim.l2 - l2_0).abs() / l2_0);
            assert!(sim.u.iter().all(|v| v.is_finite()));
        }
        assert!(max_drift < 0.02, "L2 drifted by {max_drift}");
        assert!((sim.mass - mass0).abs() / mass0.max(1e-6) < 0.01, "mass drifted");
        assert!((sim.max_amp - amp0).abs() / amp0 < 0.15, "amp after collision {} vs {amp0}", sim.max_amp);
        assert!(sim.peaks >= 2, "two solitons should remain after collision, peaks={}", sim.peaks);
    }

    #[test]
    fn presets_controls_render_and_pointer_work() {
        for preset in ["two_soliton", "single_soliton", "soliton_train", "kdv_turbulence", "wave_breaking"] {
            let mut sim = SolitonSim::new(240, 160, 1337);
            sim.apply_preset(preset);
            for _ in 0..12 { sim.step(1.0 / 60.0); }
            assert!(sim.u.iter().all(|v| v.is_finite() && v.abs() < 50.0), "{preset} blew up");
            assert!(sim.metrics().len() >= 5 && sim.primary_metric().is_some());
            let mut buf = vec![0u8; 160 * 120 * 4];
            assert!(sim.render_field(&mut buf, 160, 120, "copper"), "{preset} render failed");
            assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
            let distinct: HashSet<_> = buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
            assert!(distinct.len() >= 4, "{preset} render too uniform: {}", distinct.len());
        }
        let mut sim = SolitonSim::new(320, 240, 7);
        sim.set_param("dispersion", ParamValue::Float(1.3));
        sim.set_param("nonlinearity", ParamValue::Float(1.1));
        sim.set_param("damping", ParamValue::Float(0.02));
        sim.set_param("dt", ParamValue::Float(0.01));
        sim.set_param("time_scale", ParamValue::Float(2.0));
        sim.set_param("seed", ParamValue::Int(99));
        assert_eq!(sim.param("dispersion").and_then(|v| v.as_f64()), Some(1.3));
        assert_eq!(sim.param("seed").and_then(|v| v.as_i64()), Some(99));
        assert!(sim.param("nope").is_none());
        let mass_before = sim.mass;
        sim.pointer(PointerKind::Down, 120.0, 0.0, 1);
        assert!(sim.mass > mass_before, "pointer bump should raise mass");
        sim.step(1.0 / 60.0);
        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut buf, 160, 120, "copper"));
    }
}
