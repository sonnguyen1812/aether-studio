use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::fft::fft2d;

const MODES: &[SelectOption] = &[
    SelectOption { value: "real", label: "Real Space" },
    SelectOption { value: "diffraction", label: "Diffraction (FFT)" },
];
const RESOLUTIONS: &[SelectOption] = &[
    SelectOption { value: "64", label: "64 x 64" },
    SelectOption { value: "128", label: "128 x 128" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("fold", "Fold (n)", 3.0, 14.0, 1.0, 5.0),
    ParamSpec::range("wave_number", "Wave Number", 1.0, 24.0, 0.25, 6.0),
    ParamSpec::range("amplitude_mod", "Amplitude Mod", 0.0, 1.0, 0.01, 0.0),
    ParamSpec::range("phason", "Phason Shift", 0.0, 6.2832, 0.01, 0.0),
    ParamSpec::select("mode", "Mode", "real", MODES),
    ParamSpec::select("resolution", "Resolution", "64", RESOLUTIONS),
    ParamSpec::range("time_scale", "Time Scale", 0.0, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "five_fold", name: "Five-Fold" },
    PresetSpec { id: "seven_fold", name: "Seven-Fold" },
    PresetSpec { id: "eight_fold", name: "Eight-Fold" },
    PresetSpec { id: "ten_fold", name: "Ten-Fold" },
    PresetSpec { id: "diffraction", name: "Diffraction Peaks" },
];
const GOLDEN: f64 = 0.618_033_988_749_894_9;

pub struct QuasicrystalSim {
    fold: u32, wave_number: f64, amplitude_mod: f64, phason: f64, mode: String,
    resolution: usize, time_scale: f64, seed: u64, cx: f64, cy: f64, t: f64,
    steps: u64, peaks: usize, dirty: bool, field: Vec<f32>,
}

impl QuasicrystalSim {
    pub const META: SimMeta = SimMeta {
        id: "quasicrystal", name: "Quasicrystal & Diffraction", category: "Patterns",
        description: "Quasiperiodic n-fold plane-wave pattern and its FFT diffraction pattern.",
        equation: "psi(r) = sum_i cos(k_i . r + phi_i), k_i at 2 pi i / n; I(q) = log(1 + |FFT(psi)|^2)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(_width: u32, _height: u32, seed: u64) -> Self {
        let mut s = Self {
            fold: 5, wave_number: 6.0, amplitude_mod: 0.0, phason: 0.0, mode: "real".into(),
            resolution: 64, time_scale: 1.0, seed: seed.max(1), cx: 0.0, cy: 0.0, t: 0.0,
            steps: 0, peaks: 0, dirty: true, field: vec![0.0; 64 * 64],
        };
        s.recompute();
        s
    }
    fn real_space(&self) -> Vec<f64> {
        let (n, half, tau) = (self.resolution, self.resolution as f64 * 0.5, std::f64::consts::TAU);
        let (k, folds) = (self.wave_number * std::f64::consts::PI, self.fold.max(3));
        let rot = self.t * 0.25 + self.seed as f64 * GOLDEN;
        let mut out = vec![0.0f64; n * n];
        for y in 0..n {
            let v = (y as f64 - half) / half - self.cy;
            for x in 0..n {
                let u = (x as f64 - half) / half - self.cx;
                let mut sum = 0.0;
                for i in 0..folds {
                    let (sn, cs) = (tau * i as f64 / folds as f64 + rot).sin_cos();
                    let ph = self.phason * (1.0 + GOLDEN * i as f64);
                    sum += (k * (cs * u + sn * v) + ph).cos();
                }
                let env = 1.0 + 0.35 * self.amplitude_mod * (tau * GOLDEN * 0.7 * (u - v) + self.phason).cos();
                out[y * n + x] = sum * env / folds as f64;
            }
        }
        out
    }
    fn count_peaks(f: &[f64], n: usize, thresh: f64) -> usize {
        let mut c = 0;
        for y in 2..n - 2 {
            for x in 2..n - 2 {
                let v = f[y * n + x];
                if v > thresh && v >= f[y * n + x - 1] && v >= f[y * n + x + 1]
                    && v >= f[(y - 1) * n + x] && v >= f[(y + 1) * n + x] { c += 1; }
            }
        }
        c
    }
    fn recompute(&mut self) {
        let n = self.resolution;
        let psi = self.real_space();
        if self.mode == "diffraction" {
            let mut re = psi;
            let mut im = vec![0.0f64; n * n];
            fft2d(&mut re, &mut im, n, n, false);
            let mag: Vec<f64> = (0..n * n).map(|i| (re[i] * re[i] + im[i] * im[i]).ln_1p()).collect();
            let max = mag.iter().cloned().fold(0.0f64, f64::max).max(1e-9);
            let half = n / 2;
            let shifted: Vec<f64> = (0..n * n)
                .map(|i| mag[((i / n + half) % n) * n + (i % n + half) % n] / max).collect();
            self.peaks = Self::count_peaks(&shifted, n, 0.35);
            self.field = shifted.iter().map(|&v| v as f32).collect();
        } else {
            self.peaks = Self::count_peaks(&psi, n, 0.55);
            self.field = psi.iter().map(|&v| v as f32).collect();
        }
        self.dirty = false;
    }
    fn preset(&mut self, f: u32, mode: &str, wn: f64, am: f64, ph: f64) {
        self.fold = f; self.mode = mode.into(); self.wave_number = wn;
        self.amplitude_mod = am; self.phason = ph;
    }
}

impl Simulation for QuasicrystalSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, _width: u32, _height: u32) {}
    fn reset(&mut self) { self.cx = 0.0; self.cy = 0.0; self.t = 0.0; self.steps = 0; self.dirty = true; }
    fn step(&mut self, dt: f32) {
        if self.time_scale > 0.0 { self.t += dt as f64 * self.time_scale; self.steps += 1; self.dirty = true; }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "fold" => if let Some(v) = value.as_f64() { self.fold = (v.round() as u32).clamp(3, 14); }
            "wave_number" => if let Some(v) = value.as_f64() { self.wave_number = v.clamp(1.0, 24.0); }
            "amplitude_mod" => if let Some(v) = value.as_f64() { self.amplitude_mod = v.clamp(0.0, 1.0); }
            "phason" => if let Some(v) = value.as_f64() { self.phason = v; }
            "mode" => if let Some(v) = value.as_str() { self.mode = v.to_string(); }
            "resolution" => if let Some(v) = value.as_str() { self.resolution = if v == "128" { 128 } else { 64 }; }
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.0, 4.0); }
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; }
            _ => {}
        }
        self.dirty = true;
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "fold" => ParamValue::Int(self.fold as i64), "wave_number" => ParamValue::Float(self.wave_number),
            "amplitude_mod" => ParamValue::Float(self.amplitude_mod), "phason" => ParamValue::Float(self.phason),
            "mode" => ParamValue::Str(self.mode.clone()), "resolution" => ParamValue::Str(self.resolution.to_string()),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.cx = 0.0; self.cy = 0.0; self.t = 0.0; self.steps = 0;
        match id {
            "five_fold" => self.preset(5, "real", 6.0, 0.0, 0.0),
            "seven_fold" => self.preset(7, "real", 7.0, 0.15, 0.4),
            "eight_fold" => self.preset(8, "real", 6.0, 0.0, 0.0),
            "ten_fold" => self.preset(10, "real", 8.0, 0.25, 0.7),
            "diffraction" => self.preset(5, "diffraction", 6.0, 0.0, 0.0),
            _ => {}
        }
        self.dirty = true;
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if matches!(kind, PointerKind::Down | PointerKind::Move) {
            let nx = if x > 1.5 { x as f64 / self.resolution as f64 } else { x as f64 };
            let ny = if y > 1.5 { y as f64 / self.resolution as f64 } else { y as f64 };
            self.cx = ((nx - 0.5) * 1.4).clamp(-0.7, 0.7);
            self.cy = ((ny - 0.5) * 1.4).clamp(-0.7, 0.7);
            self.phason = (self.phason + 0.05) % std::f64::consts::TAU;
            self.dirty = true;
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let nf = self.field.len().max(1) as f64;
        let mean = self.field.iter().map(|&v| v as f64).sum::<f64>() / nf;
        let var = self.field.iter().map(|&v| (v as f64 - mean).powi(2)).sum::<f64>() / nf;
        let contrast = var.sqrt() / mean.abs().max(1e-6);
        let (lo, hi) = self.field.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
        let span = (hi - lo).max(1e-6);
        let mut bins = [0usize; 32];
        for &v in &self.field { bins[(((v - lo) / span) * 31.0).round().clamp(0.0, 31.0) as usize] += 1; }
        let ent: f64 = bins.iter().filter(|&&c| c > 0)
            .map(|&c| { let p = c as f64 / nf; -p * p.ln() }).sum::<f64>() / (32.0f64).ln();
        vec![
            ("Rotational Order".into(), format!("{}-fold", self.fold)),
            ("Peak Count".into(), format!("{}", self.peaks)),
            ("Contrast".into(), format!("{contrast:.3}")),
            ("Entropy".into(), format!("{ent:.3}")),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Rotational Order".into(), self.fold as f64)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        if self.dirty { self.recompute(); }
        let n = self.resolution;
        let (w, h) = (width as usize, height as usize);
        let mut buf = vec![0.0f32; w * h];
        for y in 0..h {
            let sy = (y * n / h.max(1)).min(n - 1);
            for x in 0..w { buf[y * w + x] = self.field[sy * n + (x * n / w.max(1)).min(n - 1)]; }
        }
        let (lo, hi) = self.field.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
        let lo = if self.mode == "diffraction" { 0.0 } else { lo };
        write_field(&buf, w, h, out, colormap, lo, hi.max(lo + 1e-6));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_fold_rotational_symmetry_and_peaks() {
        let mut s = QuasicrystalSim::new(64, 64, 1);
        s.apply_preset("five_fold");
        s.recompute();
        let n = s.resolution;
        let (sn, cs) = (std::f64::consts::TAU / 5.0).sin_cos();
        let (mut dot, mut na, mut nb) = (0.0f64, 0.0f64, 0.0f64);
        for y in 0..n { for x in 0..n {
            let (dx, dy) = (x as f64 - n as f64 * 0.5, y as f64 - n as f64 * 0.5);
            let rx = ((cs * dx - sn * dy + n as f64 * 0.5).round() as isize).clamp(0, n as isize - 1) as usize;
            let ry = ((sn * dx + cs * dy + n as f64 * 0.5).round() as isize).clamp(0, n as isize - 1) as usize;
            let (a, b) = (s.field[y * n + x] as f64, s.field[ry * n + rx] as f64);
            dot += a * b; na += a * a; nb += b * b;
        } }
        let corr = dot / (na * nb).sqrt();
        assert!(corr > 0.8, "5-fold pattern should be rotationally symmetric, corr={corr}");
        assert!(s.peaks > 5, "expected multiple peaks, got {}", s.peaks);
        let m = s.metrics();
        assert!(m.iter().any(|(k, v)| k == "Rotational Order" && v == "5-fold"));
        assert!(m.iter().any(|(k, _)| k == "Peak Count"));
    }

    #[test]
    fn diffraction_mode_shows_sharp_peaks() {
        let mut s = QuasicrystalSim::new(64, 64, 3);
        s.apply_preset("diffraction");
        s.recompute();
        let max = s.field.iter().cloned().fold(0.0f32, f32::max);
        let hot = s.field.iter().filter(|&&v| v > 0.5 * max).count();
        assert!(max > 0.9 && hot > 0 && hot < 64 * 64 / 4, "sparse sharp peaks, hot={hot}");
        assert!(s.peaks >= 5, "expected Bragg peaks, got {}", s.peaks);
        let mut r = QuasicrystalSim::new(64, 64, 3);
        r.apply_preset("five_fold");
        r.recompute();
        let rmax = r.field.iter().cloned().fold(0.0f32, f32::max);
        let rhot = r.field.iter().filter(|&&v| v > 0.5 * rmax).count();
        assert!(hot < rhot, "diffraction ({hot}) should be sharper than real pattern ({rhot})");
    }

    #[test]
    fn render_non_uniform_finite_and_presets_work() {
        let mut s = QuasicrystalSim::new(64, 64, 7);
        let mut out = vec![0u8; 64 * 64 * 4];
        for p in ["five_fold", "seven_fold", "eight_fold", "ten_fold", "diffraction"] {
            s.apply_preset(p);
            assert!(s.render_field(&mut out, 64, 64, "copper"));
            assert!(out.chunks_exact(4).any(|px| px[..3] != [0, 0, 0]));
            let (lo, hi) = s.field.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
            assert!(lo.is_finite() && hi.is_finite() && hi > lo);
            assert!(!s.metrics().is_empty());
        }
        s.set_param("resolution", ParamValue::Str("128".into()));
        s.step(0.016);
        assert!(s.render_field(&mut vec![0u8; 64 * 64 * 4], 64, 64, "viridis"));
        assert_eq!(s.resolution, 128);
    }
}
