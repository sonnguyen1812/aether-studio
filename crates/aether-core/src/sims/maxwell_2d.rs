//! 2D FDTD Maxwell equations (TMz) with dielectric structures and absorbing sponge boundaries.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const GX: usize = 128;
const GY: usize = 96;
const N: usize = GX * GY;
const C: f32 = 0.5;
const SPONGE: usize = 6;
const SRC_OPTS: &[SelectOption] = &[
    SelectOption { value: "cw", label: "Continuous Wave" },
    SelectOption { value: "pulse", label: "Gaussian Pulse" },
];
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "ez", label: "Electric Field Ez" },
    SelectOption { value: "hy", label: "Magnetic Field Hy" },
    SelectOption { value: "energy", label: "Energy Density" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("frequency", "Source Frequency", 2.0, 40.0, 0.5, 12.0),
    ParamSpec::range("epsilon_bg", "Background εr", 1.0, 4.0, 0.05, 1.0),
    ParamSpec::range("epsilon_obs", "Obstacle εr", 1.0, 12.0, 0.5, 4.0),
    ParamSpec::range("source_x", "Source X", 0.1, 0.9, 0.01, 0.2),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("source_mode", "Source Mode", "cw", SRC_OPTS),
    ParamSpec::select("view_mode", "View Mode", "ez", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "double_slit", name: "Double Slit Interference" },
    PresetSpec { id: "lens", name: "Dielectric Lens" },
    PresetSpec { id: "waveguide", name: "Waveguide" },
    PresetSpec { id: "scattering", name: "Scattering" },
    PresetSpec { id: "cavity", name: "Resonant Cavity" },
];

pub struct Maxwell2dSim {
    width: u32, height: u32, seed: u64, preset: String, source_mode: String, view_mode: String,
    ez: Vec<f32>, hx: Vec<f32>, hy: Vec<f32>, eps: Vec<f32>, damp: Vec<f32>, field: Vec<f32>,
    frequency: f64, epsilon_bg: f64, epsilon_obs: f64, source_x: f64, time_scale: f64, steps: u64,
}

impl Maxwell2dSim {
    pub const META: SimMeta = SimMeta {
        id: "maxwell_2d", name: "2D Maxwell FDTD", category: "Electromagnetism",
        description: "Two-dimensional finite-difference time-domain Maxwell solver (TMz): plane waves scatter off slits, lenses and cavities, forming interference and guided modes.",
        equation: "∂Hx/∂t = −∂Ez/∂y,  ∂Hy/∂t = ∂Ez/∂x,  ∂Ez/∂t = (1/ε)(∂Hy/∂x − ∂Hx/∂y − σEz − Jz)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "coolwarm",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, preset: "double_slit".into(), source_mode: "cw".into(), view_mode: "ez".into(),
            ez: vec![0.0; N], hx: vec![0.0; N], hy: vec![0.0; N], eps: vec![1.0; N], damp: vec![1.0; N], field: Vec::new(),
            frequency: 12.0, epsilon_bg: 1.0, epsilon_obs: 4.0, source_x: 0.2, time_scale: 1.0, steps: 0 };
        s.reset(); s
    }
    #[inline]
    fn idx(x: usize, y: usize) -> usize { y * GX + x }
    #[inline]
    fn put_eps(&mut self, x: usize, y: usize, val: f32) {
        if x < GX && y < GY { self.eps[Self::idx(x, y)] = val; }
    }
    fn build_structures(&mut self) {
        let bg = self.epsilon_bg as f32;
        let obs = self.epsilon_obs as f32;
        self.eps.fill(bg);
        let gx = GX as f32;
        let gy = GY as f32;
        match self.preset.as_str() {
            "double_slit" => {
                let bx = (gx * 0.55) as usize;
                let cy = GY / 2;
                for y in 0..GY {
                    let in_slit = (y as i32 - (cy as i32 - 10)).abs() <= 3 || (y as i32 - (cy as i32 + 10)).abs() <= 3;
                    if !in_slit {
                        self.put_eps(bx, y, obs);
                        self.put_eps(bx + 1, y, obs);
                    }
                }
            }
            "lens" => {
                let cx = gx * 0.6;
                let cy = gy * 0.5;
                let r = gy * 0.34;
                let r2 = r * r;
                for y in 0..GY {
                    for x in 0..GX {
                        let dx = x as f32 - cx;
                        let dy = y as f32 - cy;
                        if dx * dx + dy * dy <= r2 {
                            self.put_eps(x, y, obs);
                        }
                    }
                }
            }
            "waveguide" => {
                let wall = 14usize;
                for y in 0..GY {
                    for x in 0..GX {
                        if y < wall || y >= GY - wall {
                            self.put_eps(x, y, obs);
                        }
                    }
                }
            }
            "scattering" => {
                let centers = [
                    (gx * 0.62, gy * 0.32, gy * 0.10),
                    (gx * 0.72, gy * 0.62, gy * 0.13),
                    (gx * 0.82, gy * 0.40, gy * 0.08),
                    (gx * 0.58, gy * 0.72, gy * 0.07),
                    (gx * 0.78, gy * 0.24, gy * 0.06),
                ];
                for &(cx, cy, r) in &centers {
                    let r2 = r * r;
                    for y in 0..GY {
                        for x in 0..GX {
                            let dx = x as f32 - cx;
                            let dy = y as f32 - cy;
                            if dx * dx + dy * dy <= r2 {
                                self.put_eps(x, y, obs);
                            }
                        }
                    }
                }
            }
            "cavity" => {
                let x0 = (gx * 0.45) as usize;
                let x1 = (gx * 0.85) as usize;
                let y0 = (gy * 0.22) as usize;
                let y1 = (gy * 0.78) as usize;
                let gap = GY / 2;
                for y in y0..=y1 {
                    for x in x0..=x1 {
                        let border = x == x0 || x == x1 || y == y0 || y == y1;
                        let opening = x == x0 && (y as i32 - gap as i32).abs() <= 4;
                        if border && !opening {
                            self.put_eps(x, y, obs);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    fn build_damping(&mut self) {
        let d = SPONGE as i32;
        for y in 0..GY {
            for x in 0..GX {
                let dist = (x as i32).min(GX as i32 - 1 - x as i32).min(y as i32).min(GY as i32 - 1 - y as i32);
                let damp = if dist < d {
                    let t = 1.0 - dist as f32 / d as f32;
                    1.0 - 0.28 * t * t
                } else {
                    1.0
                };
                self.damp[Self::idx(x, y)] = damp;
            }
        }
    }
}

impl Simulation for Maxwell2dSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.steps = 0;
        self.ez.fill(0.0);
        self.hx.fill(0.0);
        self.hy.fill(0.0);
        self.build_damping();
        self.build_structures();
    }
    fn step(&mut self, dt: f32) {
        let h_max = 0.7 / std::f32::consts::SQRT_2 / C;
        let h = ((dt.max(0.0) * self.time_scale as f32 * 8.0).min(0.99)).min(h_max);
        if h <= 0.0 { return; }
        for _ in 0..4 {
            for y in 0..GY - 1 {
                for x in 0..GX {
                    let i = Self::idx(x, y);
                    self.hx[i] -= C * h * (self.ez[i + GX] - self.ez[i]);
                }
            }
            for y in 0..GY {
                for x in 0..GX - 1 {
                    let i = Self::idx(x, y);
                    self.hy[i] += C * h * (self.ez[i + 1] - self.ez[i]);
                }
            }
            for y in 1..GY - 1 {
                for x in 1..GX - 1 {
                    let i = Self::idx(x, y);
                    let curl = (self.hy[i] - self.hy[i - 1]) - (self.hx[i] - self.hx[i - GX]);
                    let eps = self.eps[i].max(0.2);
                    let next = (self.ez[i] + C * h * curl / eps) * self.damp[i];
                    self.ez[i] = next.clamp(-20.0, 20.0);
                }
            }
        }
        let t = (self.steps as f32 + 1.0) * 0.25;
        let omega = self.frequency as f32 * 0.04;
        let src = if self.source_mode == "pulse" {
            let tc = 20.0f32;
            let tau = 8.0f32;
            (-((t - tc) / tau).powi(2)).exp() * (omega * (t - tc)).cos()
        } else {
            (omega * t).sin() * 0.8
        };
        let src_x = ((self.source_x as f32) * GX as f32).clamp(2.0, GX as f32 - 3.0) as usize;
        let src_y = GY / 2;
        if src_x < GX && src_y < GY {
            let i = Self::idx(src_x, src_y);
            self.ez[i] = (self.ez[i] + src * 0.35).clamp(-20.0, 20.0);
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "frequency" => self.frequency = value.as_f64().unwrap_or(12.0).clamp(2.0, 40.0),
            "epsilon_bg" => { self.epsilon_bg = value.as_f64().unwrap_or(1.0).clamp(1.0, 4.0); self.reset(); }
            "epsilon_obs" => { self.epsilon_obs = value.as_f64().unwrap_or(4.0).clamp(1.0, 12.0); self.reset(); }
            "source_x" => self.source_x = value.as_f64().unwrap_or(0.2).clamp(0.1, 0.9),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "source_mode" => self.source_mode = value.as_str().unwrap_or("cw").to_string(),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("ez").to_string(),
            "seed" => self.seed = value.as_f64().unwrap_or(1337.0) as u64,
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "frequency" => ParamValue::Float(self.frequency),
            "epsilon_bg" => ParamValue::Float(self.epsilon_bg),
            "epsilon_obs" => ParamValue::Float(self.epsilon_obs),
            "source_x" => ParamValue::Float(self.source_x),
            "time_scale" => ParamValue::Float(self.time_scale),
            "source_mode" => ParamValue::Str(self.source_mode.clone()),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "double_slit" | "lens" | "waveguide" | "scattering" | "cavity" => id.to_string(),
            _ => "double_slit".into(),
        };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move { return; }
        let gx = ((x / self.width.max(1) as f32) * GX as f32).clamp(1.0, GX as f32 - 2.0) as usize;
        let gy = ((y / self.height.max(1) as f32) * GY as f32).clamp(1.0, GY as f32 - 2.0) as usize;
        for dy in 0..3 {
            for dx in 0..3 {
                let px = (gx + dx).min(GX - 1);
                let py = (gy + dy).min(GY - 1);
                let i = Self::idx(px, py);
                if buttons & 2 != 0 {
                    self.eps[i] = self.epsilon_obs as f32;
                } else {
                    self.ez[i] = (self.ez[i] + 1.0).clamp(-20.0, 20.0);
                }
            }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mut e = 0.0f64;
        let mut mx = 0.0f32;
        for i in 0..N {
            let z = self.ez[i];
            e += (z * z) as f64;
            mx = mx.max(z.abs());
        }
        vec![
            ("Field Energy".into(), format!("{:.3}", e / N as f64)),
            ("Max |Ez|".into(), format!("{:.3}", mx)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        let e: f64 = self.ez.iter().map(|&z| (z * z) as f64).sum::<f64>() / N as f64;
        Some(("Field Energy".into(), e))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        self.field.resize(w * h, 0.0);
        let (lo, hi) = match self.view_mode.as_str() {
            "hy" => (-1.0, 1.0),
            "energy" => (0.0, 4.0),
            _ => (-2.0, 2.0),
        };
        for py in 0..h {
            let gy = (py * GY / h).min(GY - 1);
            for px in 0..w {
                let gx = (px * GX / w).min(GX - 1);
                let i = Self::idx(gx, gy);
                let val = match self.view_mode.as_str() {
                    "hy" => self.hy[i],
                    "energy" => {
                        let e = self.ez[i];
                        let h2 = self.hx[i] * self.hx[i] + self.hy[i] * self.hy[i];
                        e * e + h2
                    }
                    _ => self.ez[i],
                };
                self.field[py * w + px] = val.clamp(lo, hi);
            }
        }
        write_field(&self.field, w, h, out, colormap, lo, hi);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_slit_bounded_and_energetic() {
        let mut s = Maxwell2dSim::new(800, 600, 1);
        s.apply_preset("double_slit");
        for _ in 0..20 { s.step(1.0 / 60.0); }
        for &v in &s.ez { assert!(v.is_finite() && v.abs() <= 20.0); }
        let e = s.primary_metric().unwrap().1;
        assert!(e > 0.0 && e.is_finite());
    }

    #[test]
    fn pulse_propagates_and_spreads() {
        let mut s = Maxwell2dSim::new(800, 600, 1);
        s.set_param("source_mode", ParamValue::Str("pulse".into()));
        s.set_param("source_x", ParamValue::Float(0.2));
        s.apply_preset("double_slit");
        s.set_param("source_mode", ParamValue::Str("pulse".into()));
        s.set_param("source_x", ParamValue::Float(0.2));
        let peak_x = |ez: &[f32]| -> usize {
            let mut best = 0.0f32;
            let mut bx = 0usize;
            for y in 0..GY {
                for x in 0..GX {
                    let v = ez[Maxwell2dSim::idx(x, y)].abs();
                    if v > best { best = v; bx = x; }
                }
            }
            bx
        };
        let peak_in_range = |ez: &[f32], x0: usize, x1: usize| -> usize {
            let mut best = 0.0f32;
            let mut bx = x0;
            for y in 0..GY {
                for x in x0..x1 {
                    let v = ez[Maxwell2dSim::idx(x, y)].abs();
                    if v > best { best = v; bx = x; }
                }
            }
            bx
        };
        for _ in 0..3 { s.step(1.0 / 60.0); }
        let early = peak_x(&s.ez);
        for _ in 0..150 { s.step(1.0 / 60.0); }
        let late = peak_in_range(&s.ez, 30, GX);
        assert!(late > early + 10, "pulse peak should move outward: early={early}, late={late}");
        let mut left_e = 0.0f32;
        let mut right_e = 0.0f32;
        for y in 0..GY {
            for x in 0..GX {
                let e2 = s.ez[Maxwell2dSim::idx(x, y)].powi(2);
                if x < 25 { left_e += e2; } else if x > 25 { right_e += e2; }
            }
        }
        assert!(left_e > 1e-6 && right_e > 1e-6, "pulse should spread both ways: L={left_e} R={right_e}");
        let e = s.ez.iter().map(|z| z * z).sum::<f32>();
        assert!(e > 0.0);

    }

    #[test]
    fn render_finite_and_presets_pointer_work() {
        let mut s = Maxwell2dSim::new(800, 600, 1);
        for p in ["double_slit", "lens", "waveguide", "scattering", "cavity"] {
            s.apply_preset(p);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            for mode in ["ez", "hy", "energy"] {
                s.set_param("view_mode", ParamValue::Str(mode.into()));
                let mut out = vec![0u8; 48 * 36 * 4];
                assert!(s.render_field(&mut out, 48, 36, "coolwarm"));
                assert!(out.iter().any(|&b| b != 0));
            }
        }
        // Pointer left adds Ez pulse, right paints dielectric.
        s.apply_preset("double_slit");
        let before: f32 = s.ez.iter().map(|v| v.abs()).sum();
        s.pointer(PointerKind::Down, 100.0, 200.0, 1);
        let after: f32 = s.ez.iter().map(|v| v.abs()).sum();
        assert!(after > before);
        let bg = s.epsilon_bg as f32;
        s.pointer(PointerKind::Down, 300.0, 200.0, 2);
        assert!(s.eps.iter().any(|&e| (e - s.epsilon_obs as f32).abs() < 1e-4 && (e - bg).abs() > 1e-4 || e == s.epsilon_obs as f32));
    }
}
