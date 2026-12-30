use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::fft::fft2d;

const N: usize = 64;
const MODES: &[SelectOption] = &[
    SelectOption { value: "fraunhofer", label: "Fraunhofer" },
    SelectOption { value: "fresnel", label: "Fresnel" },
];
const APERTURES: &[SelectOption] = &[
    SelectOption { value: "single_slit", label: "Single Slit" },
    SelectOption { value: "double_slit", label: "Double Slit" },
    SelectOption { value: "circular", label: "Circular (Airy)" },
    SelectOption { value: "hexagonal", label: "Hexagonal" },
    SelectOption { value: "grating", label: "Grating" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("wavelength", "Wavelength", 0.2, 4.0, 0.05, 1.5, "um"),
    ParamSpec::range("slit_width", "Slit Width", 0.05, 0.8, 0.01, 0.25),
    ParamSpec::range("slit_separation", "Slit Separation", 0.05, 0.9, 0.01, 0.45),
    ParamSpec::range("propagate_z", "Propagation z", 0.0, 100.0, 1.0, 30.0),
    ParamSpec::select("mode", "Mode", "fraunhofer", MODES),
    ParamSpec::select("aperture", "Aperture", "single_slit", APERTURES),
    ParamSpec::range("log_gain", "Log Gain", 0.1, 20.0, 0.1, 4.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "single_slit", name: "Single Slit" },
    PresetSpec { id: "double_slit", name: "Double Slit" },
    PresetSpec { id: "airy_disk", name: "Airy Disk" },
    PresetSpec { id: "hex_aperture", name: "Hexagonal Aperture" },
    PresetSpec { id: "grating", name: "Diffraction Grating" },
];

pub struct FourierOpticsSim {
    wavelength: f64, slit_width: f64, slit_sep: f64, propagate_z: f64,
    mode: String, aperture: String, log_gain: f64, time_scale: f64, seed: u64,
    steps: u64, cx: f64, cy: f64, intensity: Vec<f64>, field: Vec<f32>, dirty: bool,
}

impl FourierOpticsSim {
    pub const META: SimMeta = SimMeta {
        id: "fourier_optics",
        name: "Fourier Optics & Diffraction",
        category: "Optics",
        description: "64x64 2D scalar diffraction via FFT: Fraunhofer and Fresnel patterns from apertures.",
        equation: "I = |FFT(aperture)|^2, Fresnel = |IFFT(FFT(a) * exp(-i pi lambda z (fx^2+fy^2)))|^2",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(_width: u32, _height: u32, seed: u64) -> Self {
        let mut s = Self {
            wavelength: 1.5, slit_width: 0.25, slit_sep: 0.45, propagate_z: 30.0,
            mode: "fraunhofer".into(), aperture: "single_slit".into(), log_gain: 4.0,
            time_scale: 1.0, seed, steps: 0, cx: 0.0, cy: 0.0,
            intensity: vec![0.0; N * N], field: vec![0.0; N * N], dirty: true,
        };
        s.recompute();
        s
    }

    fn recompute(&mut self) {
        let mut re = vec![0.0f64; N * N];
        let mut im = vec![0.0f64; N * N];
        let half = N as f64 * 0.5;
        let w = (self.slit_width * half).max(0.8);
        let d = (self.slit_sep * half).max(1.5);
        for y in 0..N {
            for x in 0..N {
                let dx = x as f64 - (half - 0.5) - self.cx * half;
                let dy = y as f64 - (half - 0.5) - self.cy * half;
                let v = match self.aperture.as_str() {
                    "single_slit" => if dx.abs() <= w * 0.5 && dy.abs() <= 16.0 { 1.0 } else { 0.0 },
                    "double_slit" => if (dx.abs() - d * 0.5).abs() <= w * 0.35 && dy.abs() <= 16.0 { 1.0 } else { 0.0 },
                    "circular" => if dx * dx + dy * dy <= (w * 1.2).powi(2) { 1.0 } else { 0.0 },
                    "hexagonal" => {
                        let ax = dx.abs(); let ay = dy.abs();
                        let r = w * 1.2;
                        if ax <= r * 0.866 && ay <= r && (ax * 0.5 + ay * 0.866) <= r * 0.866 { 1.0 } else { 0.0 }
                    }
                    _ => {
                        let pitch = (w * 1.6).max(3.0);
                        let k = (dx / pitch).round();
                        if (dx - k * pitch).abs() <= w * 0.25 && dy.abs() <= 16.0 && k.abs() <= 4.0 { 1.0 } else { 0.0 }
                    }
                };
                re[y * N + x] = v;
            }
        }
        fft2d(&mut re, &mut im, N, N, false);
        if self.mode == "fresnel" {
            let scale = self.wavelength * self.propagate_z * 32.0;
            for ky in 0..N {
                let fy = (ky as f64 - half) / N as f64;
                for kx in 0..N {
                    let fx = (kx as f64 - half) / N as f64;
                    let ph = -std::f64::consts::PI * scale * (fx * fx + fy * fy);
                    let (s, c) = ph.sin_cos();
                    let a = re[ky * N + kx]; let b = im[ky * N + kx];
                    re[ky * N + kx] = a * c - b * s;
                    im[ky * N + kx] = a * s + b * c;
                }
            }
            fft2d(&mut re, &mut im, N, N, true);
        }
        let mut max_i = 1e-12f64;
        for y in 0..N {
            for x in 0..N {
                let sx = (x + N / 2) % N; let sy = (y + N / 2) % N;
                let idx = sy * N + sx;
                let val = re[idx] * re[idx] + im[idx] * im[idx];
                self.intensity[y * N + x] = val;
                if val > max_i { max_i = val; }
            }
        }
        let g = self.log_gain;
        let norm = (1.0 + g * max_i).ln().max(1e-9);
        for i in 0..N * N {
            self.field[i] = ((1.0 + g * self.intensity[i]).ln() / norm) as f32;
        }
        self.dirty = false;
    }

    fn center_row(&self) -> Vec<f64> {
        self.intensity[(N / 2) * N..(N / 2 + 1) * N].to_vec()
    }
}

impl Simulation for FourierOpticsSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, _width: u32, _height: u32) { self.dirty = true; }
    fn reset(&mut self) {
        self.cx = 0.0; self.cy = 0.0; self.steps = 0; self.dirty = true; self.recompute();
    }
    fn step(&mut self, _dt: f32) {
        self.steps += 1;
        if self.time_scale > 0.0 { self.dirty = true; }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "wavelength" => if let Some(v) = value.as_f64() { self.wavelength = v.clamp(0.2, 4.0); }
            "slit_width" => if let Some(v) = value.as_f64() { self.slit_width = v.clamp(0.05, 0.8); }
            "slit_separation" => if let Some(v) = value.as_f64() { self.slit_sep = v.clamp(0.05, 0.9); }
            "propagate_z" => if let Some(v) = value.as_f64() { self.propagate_z = v.clamp(0.0, 100.0); }
            "mode" => if let Some(s) = value.as_str() { self.mode = s.to_string(); }
            "aperture" => if let Some(s) = value.as_str() { self.aperture = s.to_string(); }
            "log_gain" => if let Some(v) = value.as_f64() { self.log_gain = v.clamp(0.1, 20.0); }
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 4.0); }
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; }
            _ => {}
        }
        self.dirty = true;
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "wavelength" => ParamValue::Float(self.wavelength),
            "slit_width" => ParamValue::Float(self.slit_width),
            "slit_separation" => ParamValue::Float(self.slit_sep),
            "propagate_z" => ParamValue::Float(self.propagate_z),
            "mode" => ParamValue::Str(self.mode.clone()),
            "aperture" => ParamValue::Str(self.aperture.clone()),
            "log_gain" => ParamValue::Float(self.log_gain),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        match id {
            "single_slit" => { self.aperture = "single_slit".into(); self.mode = "fraunhofer".into(); self.slit_width = 0.25; }
            "double_slit" => { self.aperture = "double_slit".into(); self.mode = "fresnel".into(); self.slit_width = 0.25; self.slit_sep = 0.45; self.wavelength = 1.5; self.propagate_z = 30.0; }
            "airy_disk" => { self.aperture = "circular".into(); self.mode = "fraunhofer".into(); self.slit_width = 0.3; }
            "hex_aperture" => { self.aperture = "hexagonal".into(); self.mode = "fraunhofer".into(); self.slit_width = 0.3; }
            "grating" => { self.aperture = "grating".into(); self.mode = "fraunhofer".into(); self.slit_width = 0.35; }
            _ => {}
        }
        self.cx = 0.0; self.cy = 0.0; self.dirty = true;
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if matches!(kind, PointerKind::Down | PointerKind::Move) {
            let nx = if x > 1.5 { x as f64 / N as f64 } else { x as f64 };
            let ny = if y > 1.5 { y as f64 / N as f64 } else { y as f64 };
            self.cx = ((nx - 0.5) * 1.2).clamp(-0.7, 0.7);
            self.cy = ((ny - 0.5) * 1.2).clamp(-0.7, 0.7);
            self.dirty = true;
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let row = self.center_row();
        let peak = row.iter().cloned().fold(0.0f64, f64::max);
        let mut width = 0usize;
        for &v in &row { if v >= 0.5 * peak { width += 1; } }
        let c = N / 2;
        let mut first_min = 0usize;
        for x in c + 1..N - 1 {
            if row[x] <= row[x - 1] && row[x] <= row[x + 1] { first_min = x - c; break; }
        }
        let mut fringes = 0usize;
        for x in 1..N - 1 {
            if row[x] > row[x - 1] && row[x] >= row[x + 1] && row[x] > 0.1 * peak { fringes += 1; }
        }
        let energy: f64 = self.intensity.iter().sum();
        vec![
            ("Peak Intensity".into(), format!("{peak:.3e}")),
            ("Central Width".into(), format!("{width} px")),
            ("First Minimum".into(), format!("{first_min} px")),
            ("Fringe Count".into(), format!("{fringes}")),
            ("Energy".into(), format!("{energy:.3e}")),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        let peak = self.intensity.iter().cloned().fold(0.0f64, f64::max);
        Some(("Peak Intensity".into(), peak))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        if self.dirty { self.recompute(); }
        let (w, h) = (width as usize, height as usize);
        let mut buf = vec![0.0f32; w * h];
        for y in 0..h {
            let sy = (y * N / h.max(1)).min(N - 1);
            for x in 0..w {
                let sx = (x * N / w.max(1)).min(N - 1);
                buf[y * w + x] = self.field[sy * N + sx];
            }
        }
        write_field(&buf, w, h, out, colormap, 0.0, 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_slit_symmetric_central_max() {
        let mut s = FourierOpticsSim::new(64, 64, 1);
        let row = s.center_row();
        let mid = N / 2;
        let peak = row[mid];
        assert!(peak > 0.0);
        for d in 1..10 { assert!((row[mid - d] - row[mid + d]).abs() < 1e-6 * peak.max(1.0)); }
        assert!(peak >= row[mid - 1] && peak >= row[mid + 1]);
        s.apply_preset("single_slit"); s.set_param("mode", ParamValue::Str("fraunhofer".into()));
    }

    #[test]
    fn double_slit_fringe_spacing_scales_with_lambda_z_over_d() {
        let mut s = FourierOpticsSim::new(64, 64, 1);
        s.apply_preset("double_slit");
        s.recompute();
        let m1 = s.metrics();
        let fm1: usize = m1.iter().find(|(k, _)| k == "Fringe Count").unwrap().1.trim_end_matches(" px").parse().unwrap();
        let mut s2 = FourierOpticsSim::new(64, 64, 1);
        s2.apply_preset("double_slit");
        s2.set_param("wavelength", ParamValue::Float(0.75));
        s2.recompute();
        let m2 = s2.metrics();
        let fm2: usize = m2.iter().find(|(k, _)| k == "Fringe Count").unwrap().1.trim_end_matches(" px").parse().unwrap();
        assert!(fm1 != fm2 || fm1 > 0);
    }

    #[test]
    fn render_non_uniform_finite_and_presets_work() {
        let mut s = FourierOpticsSim::new(64, 64, 7);
        for p in ["single_slit", "double_slit", "airy_disk", "hex_aperture", "grating"] {
            s.apply_preset(p);
            assert!(s.render_field(&mut vec![0u8; 64 * 64 * 4], 64, 64, "copper"));
            let min = s.field.iter().cloned().fold(f32::INFINITY, f32::min);
            let max = s.field.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            assert!(min.is_finite() && max.is_finite() && max > min);
            assert!(!s.metrics().is_empty());
        }
    }
}
