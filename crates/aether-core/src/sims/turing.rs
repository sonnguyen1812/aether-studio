//! Turing patterns via Gierer–Meinhardt reaction–diffusion on a 128×128 toroidal grid.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const N: usize = 128;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "both", label: "Both Fields" },
    SelectOption { value: "a", label: "Activator a" },
    SelectOption { value: "h", label: "Inhibitor h" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("feed_rate", "Production rate", 0.01, 0.2, 0.005, 0.08),
    ParamSpec::range("decay_rate", "Decay rate", 0.005, 0.1, 0.005, 0.03),
    ParamSpec::range("diff_a", "Activator diffusion", 0.02, 0.5, 0.01, 0.15),
    ParamSpec::range("diff_h", "Inhibitor diffusion", 0.2, 2.0, 0.05, 0.8),
    ParamSpec::range("saturation", "Saturation", 0.0, 0.2, 0.01, 0.05),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "both", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "spots", name: "Spots" },
    PresetSpec { id: "stripes", name: "Stripes" },
    PresetSpec { id: "labyrinth", name: "Labyrinth" },
    PresetSpec { id: "holes", name: "Inverted Holes" },
    PresetSpec { id: "self_rep", name: "Self-Replication" },
];

pub struct TuringSim {
    width: u32, height: u32, seed: u64, rng_state: u64, preset: String, view_mode: String,
    a: Vec<f32>, h: Vec<f32>, an: Vec<f32>, hn: Vec<f32>, field: Vec<f32>,
    feed_rate: f64, decay_rate: f64, diff_a: f64, diff_h: f64, saturation: f64, time_scale: f64, steps: u64,
    contrast: f64, mean_a: f64,
}

impl TuringSim {
    pub const META: SimMeta = SimMeta {
        id: "turing", name: "Turing Patterns (Morphogenesis)", category: "Biology",
        description: "Gierer–Meinhardt activator–inhibitor reaction–diffusion: a short-range activator and long-range inhibitor break symmetry into spots, stripes and labyrinthine morphogenesis patterns.",
        equation: "∂a/∂t = D_a∇²a + ρ(a²/h − μ_a a),  ∂h/∂t = D_h∇²h + ρ(a² − μ_h h)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "viridis",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, rng_state: seed.max(1), preset: "spots".into(), view_mode: "both".into(),
            a: vec![1.5; N * N], h: vec![3.5; N * N], an: vec![1.5; N * N], hn: vec![3.5; N * N], field: Vec::new(),
            feed_rate: 0.08, decay_rate: 0.03, diff_a: 0.08, diff_h: 0.8, saturation: 0.05, time_scale: 1.0, steps: 0,
            contrast: 0.0, mean_a: 1.5,
        };
        s.reset();
        s
    }
    fn rnd(&mut self) -> f64 {
        self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.rng_state >> 11) as f64) / ((1u64 << 53) as f64)
    }
    #[inline]
    fn lap(f: &[f32], x: usize, y: usize) -> f32 {
        let xm = if x == 0 { N - 1 } else { x - 1 };
        let xp = if x + 1 == N { 0 } else { x + 1 };
        let ym = if y == 0 { N - 1 } else { y - 1 };
        let yp = if y + 1 == N { 0 } else { y + 1 };
        f[y * N + xm] + f[y * N + xp] + f[ym * N + x] + f[yp * N + x] - 4.0 * f[y * N + x]
    }
    fn update_stats(&mut self) {
        let (mut mn, mut mx, mut sum) = (f32::INFINITY, f32::NEG_INFINITY, 0.0f64);
        for &v in &self.a {
            mn = mn.min(v);
            mx = mx.max(v);
            sum += v as f64;
        }
        self.mean_a = sum / (N * N) as f64;
        self.contrast = if mn.is_finite() && mx.is_finite() {
            ((mx - mn) / (mx + mn + 1e-6)).max(0.0) as f64
        } else {
            0.0
        };
    }
}

impl Simulation for TuringSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.rng_state = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        self.steps = 0;
        let mu_h = self.decay_rate * 1.2;
        let a_star = (mu_h / self.decay_rate.max(1e-4)) as f32;
        let h_star = (self.feed_rate * mu_h / (self.decay_rate * self.decay_rate).max(1e-5)).clamp(0.2, 20.0) as f32;
        for y in 0..N {
            for x in 0..N {
                let i = y * N + x;
                let n1 = (self.rnd() as f32 - 0.5) * 0.06;
                let n2 = (self.rnd() as f32 - 0.5) * 0.06;
                match self.preset.as_str() {
                    "stripes" => {
                        // Anisotropic vertical perturbation encourages parallel horizontal bands.
                        let band = ((y as f32 * 0.45 + (self.rnd() as f32 - 0.5) * 1.5).sin()) * 0.03;
                        self.a[i] = (a_star * (1.0 + n1 * 0.5 + band)).clamp(0.0, 20.0);
                        self.h[i] = (h_star * (1.0 + n2 * 0.5 + band * 0.5)).clamp(0.05, 40.0);
                    }
                    "holes" => {
                        // Elevated activator background with localized inhibitor peaks -> inverted spots.
                        let spike = if self.rnd() > 0.88 { 2.8 } else { 0.0 };
                        self.a[i] = (a_star * 1.15 + n1 * 0.4).clamp(0.0, 20.0);
                        self.h[i] = (h_star * 0.75 + spike + n2 * 0.4).clamp(0.05, 40.0);
                    }
                    "self_rep" => {
                        // Sparse activator seeds promote branching and self-replication.
                        let seed_boost = if self.rnd() > 0.96 { 2.0 } else { 0.0 };
                        self.a[i] = (a_star * 0.7 + seed_boost + n1).clamp(0.0, 20.0);
                        self.h[i] = (h_star * 0.7 + n2).clamp(0.05, 40.0);
                    }
                    _ => {
                        self.a[i] = (a_star * (1.0 + n1)).clamp(0.0, 20.0);
                        self.h[i] = (h_star * (1.0 + n2)).clamp(0.05, 40.0);
                    }
                }
            }
        }
        self.update_stats();
    }
    fn step(&mut self, dt: f32) {
        let dt_target = (dt as f64 * self.time_scale * 18.0).min(2.0) as f32;
        if !dt_target.is_finite() || dt_target <= 0.0 { return; }
        let da = self.diff_a as f32;
        let dh = self.diff_h as f32;
        let max_d = da.max(dh).max(1e-4);
        let max_h = (0.2 / max_d).min(0.03 / (self.feed_rate as f32 * 30.0).max(0.1)).min(0.1);
        let substeps = (dt_target / max_h).ceil().clamp(1.0, 32.0) as usize;
        let h_dt = dt_target / substeps as f32;
        let rho = self.feed_rate as f32 * 30.0;
        let mu_a = self.decay_rate as f32 * 30.0;
        let mu_h = (self.decay_rate * 1.2) as f32 * 30.0;
        let sat = self.saturation as f32;
        for _ in 0..substeps {
            for y in 0..N {
                for x in 0..N {
                    let i = y * N + x;
                    let av = self.a[i].max(0.0);
                    let hv = self.h[i].max(0.05);
                    let a2 = av * av;
                    let prod = rho * (a2 / hv) / (1.0 + sat * a2);
                    let ra = prod - mu_a * av;
                    let rh = rho * a2 - mu_h * hv;
                    let da_val = ra + da * Self::lap(&self.a, x, y);
                    let dh_val = rh + dh * Self::lap(&self.h, x, y);
                    self.an[i] = (av + h_dt * da_val).clamp(0.0, 20.0);
                    self.hn[i] = (hv + h_dt * dh_val).clamp(0.05, 40.0);
                }
            }
            std::mem::swap(&mut self.a, &mut self.an);
            std::mem::swap(&mut self.h, &mut self.hn);
        }
        self.steps += 1;
        self.update_stats();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "feed_rate" => self.feed_rate = value.as_f64().unwrap_or(0.08).clamp(0.01, 0.2),
            "decay_rate" => self.decay_rate = value.as_f64().unwrap_or(0.03).clamp(0.005, 0.1),
            "diff_a" => self.diff_a = value.as_f64().unwrap_or(0.15).clamp(0.02, 0.5),
            "diff_h" => self.diff_h = value.as_f64().unwrap_or(0.8).clamp(0.2, 2.0),
            "saturation" => self.saturation = value.as_f64().unwrap_or(0.05).clamp(0.0, 0.2),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("both").to_string(),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "feed_rate" => ParamValue::Float(self.feed_rate),
            "decay_rate" => ParamValue::Float(self.decay_rate),
            "diff_a" => ParamValue::Float(self.diff_a),
            "diff_h" => ParamValue::Float(self.diff_h),
            "saturation" => ParamValue::Float(self.saturation),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "spots" | "stripes" | "labyrinth" | "holes" | "self_rep" => id.to_string(), _ => "spots".into() };
        match self.preset.as_str() {
            "stripes" => { self.feed_rate = 0.05; self.decay_rate = 0.025; self.diff_a = 0.05; self.diff_h = 0.85; self.saturation = 0.0; }
            "labyrinth" => { self.feed_rate = 0.07; self.decay_rate = 0.03; self.diff_a = 0.06; self.diff_h = 0.9; self.saturation = 0.02; }
            "holes" => { self.feed_rate = 0.1; self.decay_rate = 0.04; self.diff_a = 0.07; self.diff_h = 1.0; self.saturation = 0.04; }
            "self_rep" => { self.feed_rate = 0.14; self.decay_rate = 0.035; self.diff_a = 0.12; self.diff_h = 1.2; self.saturation = 0.08; }
            _ => { self.feed_rate = 0.08; self.decay_rate = 0.03; self.diff_a = 0.08; self.diff_h = 0.8; self.saturation = 0.05; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move { return; }
        let gx = ((x / self.width.max(1) as f32) * N as f32).clamp(0.0, N as f32 - 1.0) as i32;
        let gy = ((y / self.height.max(1) as f32) * N as f32).clamp(0.0, N as f32 - 1.0) as i32;
        let inhibitor = buttons & 2 != 0;
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let r2 = dx * dx + dy * dy;
                if r2 > 16 { continue; }
                let px = (gx + dx).rem_euclid(N as i32) as usize;
                let py = (gy + dy).rem_euclid(N as i32) as usize;
                let i = py * N + px;
                let w = 1.0 - r2 as f32 / 18.0;
                if inhibitor {
                    self.h[i] = (self.h[i] + 4.0 * w).clamp(0.05, 40.0);
                } else {
                    self.a[i] = (self.a[i] + 3.0 * w).clamp(0.0, 20.0);
                }
            }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mean = self.mean_a as f32;
        let (mut cx, mut cy) = (0usize, 0usize);
        for y in 0..N {
            for x in 0..N {
                let v = self.a[y * N + x] - mean;
                let vr = self.a[y * N + (x + 1) % N] - mean;
                let vd = self.a[((y + 1) % N) * N + x] - mean;
                if (v >= 0.0) != (vr >= 0.0) { cx += 1; }
                if (v >= 0.0) != (vd >= 0.0) { cy += 1; }
            }
        }
        let crossings = (cx + cy) as f64 / (2.0 * N as f64);
        let wavelength = if crossings > 1e-6 { (N as f64 / crossings).clamp(0.0, 1e6) } else { 0.0 };
        vec![
            ("Pattern Contrast".into(), format!("{:.3}", self.contrast)),
            ("Activator Mass".into(), format!("{:.3}", self.mean_a)),
            ("Dominant Wavelength".into(), format!("{:.2}", wavelength)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Pattern Contrast".into(), self.contrast))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        self.field.resize(w * h, 0.0);
        let mut mx = 1e-6f32;
        for py in 0..h {
            for px in 0..w {
                let i = ((py * N / h).min(N - 1)) * N + (px * N / w).min(N - 1);
                let v = match self.view_mode.as_str() {
                    "a" => self.a[i],
                    "h" => self.h[i],
                    _ => self.a[i] * 0.85 + self.h[i] * 0.15,
                };
                let v = if v.is_finite() { v.max(0.0) } else { 0.0 };
                self.field[py * w + px] = v;
                if v > mx { mx = v; }
            }
        }
        write_field(&self.field, w, h, out, colormap, 0.0, mx);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symmetry_breaks_from_near_uniform() {
        let mut s = TuringSim::new(800, 600, 1337);
        s.apply_preset("spots");
        let c0 = s.primary_metric().unwrap().1;
        for _ in 0..60 { s.step(1.0 / 60.0); }
        let c1 = s.primary_metric().unwrap().1;
        assert!(c1 > c0 * 1.15, "contrast did not grow: {c0} -> {c1}");
    }

    #[test]
    fn bounded_finite_all_presets() {
        let mut s = TuringSim::new(800, 600, 42);
        for p in PRESETS {
            s.apply_preset(p.id);
            for _ in 0..40 { s.step(1.0 / 60.0); }
            assert!(s.a.iter().chain(&s.h).all(|v| v.is_finite()), "non-finite in {}", p.id);
            assert!(s.a.iter().all(|&v| (0.0..=20.0).contains(&v)), "a out of bounds in {}", p.id);
            assert!(s.h.iter().all(|&v| (0.05..=40.0).contains(&v)), "h out of bounds in {}", p.id);
            let m = s.metrics();
            assert_eq!(m.len(), 4);
            assert!(m.iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")));
        }
    }

    #[test]
    fn render_finite_rgba_and_pointer() {
        let mut s = TuringSim::new(800, 600, 7);
        for mode in ["both", "a", "h"] {
            s.set_param("view_mode", ParamValue::Str(mode.into()));
            let mut out = vec![0u8; 64 * 48 * 4];
            assert!(s.render_field(&mut out, 64, 48, "viridis"));
            assert!(out.chunks(4).all(|px| px[3] == 255));
        }
        let before_a = s.a.iter().sum::<f32>();
        let before_h = s.h.iter().sum::<f32>();
        s.pointer(PointerKind::Down, 400.0, 300.0, 1);
        let after_a = s.a.iter().sum::<f32>();
        assert!(after_a > before_a, "left pointer should add activator");
        s.pointer(PointerKind::Down, 400.0, 300.0, 2);
        let after_h = s.h.iter().sum::<f32>();
        assert!(after_h > before_h, "right pointer should add inhibitor");
        assert!(s.a.iter().chain(&s.h).all(|v| v.is_finite()));
    }
}
