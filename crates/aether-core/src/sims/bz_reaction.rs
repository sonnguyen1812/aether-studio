//! Belousov–Zhabotinsky Oregonator reaction-diffusion excitable medium.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::Rng;

const N: usize = 128;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "both", label: "Both Fields" },
    SelectOption { value: "u", label: "Activator u" },
    SelectOption { value: "v", label: "Inhibitor v" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("feed_rate", "Feed Rate ε", 0.02, 0.20, 0.005, 0.08),
    ParamSpec::range("epsilon", "Time Scale ε", 0.005, 0.08, 0.005, 0.02),
    ParamSpec::range("q_param", "Oregonator q", 0.0005, 0.01, 0.0005, 0.002),
    ParamSpec::range("diff_u", "Diffusion u", 0.05, 0.5, 0.01, 0.2),
    ParamSpec::range("diff_v", "Diffusion v", 0.0, 0.2, 0.01, 0.08),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "both", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "spiral_wave", name: "Spiral Wave" },
    PresetSpec { id: "target_waves", name: "Target Waves" },
    PresetSpec { id: "turbulence", name: "Turbulence" },
    PresetSpec { id: "broken_wave", name: "Broken Wave" },
    PresetSpec { id: "pacemaker", name: "Pacemaker" },
];

pub struct BzReactionSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String, view_mode: String,
    u: Vec<f32>, v: Vec<f32>, un: Vec<f32>, vn: Vec<f32>, field: Vec<f32>,
    feed_rate: f64, epsilon: f64, q_param: f64, diff_u: f64, diff_v: f64, time_scale: f64,
    steps: u64, excited: f64, mean_v: f64, wave_speed: f64,
}

impl BzReactionSim {
    pub const META: SimMeta = SimMeta {
        id: "bz_reaction", name: "Belousov–Zhabotinsky Reaction", category: "Chemistry",
        description: "Excitable Oregonator medium: autocatalytic activator waves, refractory wake and rotating spiral waves in the Belousov–Zhabotinsky reaction.",
        equation: "∂u/∂t = D_u∇²u + (1/ε)(u − u² − f v (u−q)/(u+q)),  ∂v/∂t = D_v∇²v + u − v",
        controls: CONTROLS, presets: PRESETS, default_colormap: "fire",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, rng: Rng::new(seed.max(1)), preset: "spiral_wave".into(), view_mode: "both".into(),
            u: vec![0.0; N * N], v: vec![0.0; N * N], un: vec![0.0; N * N], vn: vec![0.0; N * N], field: Vec::new(),
            feed_rate: 0.08, epsilon: 0.02, q_param: 0.002, diff_u: 0.2, diff_v: 0.08, time_scale: 1.0,
            steps: 0, excited: 0.0, mean_v: 0.0, wave_speed: 0.0,
        };
        s.reset();
        s
    }
    fn idx(x: usize, y: usize) -> usize { y * N + x }
    fn lap(f: &[f32], x: usize, y: usize) -> f32 {
        let (xm, xp, ym, yp) = ((x + N - 1) % N, (x + 1) % N, (y + N - 1) % N, (y + 1) % N);
        f[Self::idx(xm, y)] + f[Self::idx(xp, y)] + f[Self::idx(x, ym)] + f[Self::idx(x, yp)] - 4.0 * f[Self::idx(x, y)]
    }
}

impl Simulation for BzReactionSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.u.fill(0.0); self.v.fill(0.0); self.un.fill(0.0); self.vn.fill(0.0);
        self.rng = Rng::new(self.seed.max(1));
        self.steps = 0; self.excited = 0.0; self.mean_v = 0.0; self.wave_speed = 0.0;
        let (cx, cy) = (N / 2, N / 2);
        match self.preset.as_str() {
            "spiral_wave" => {
                for x in 0..cx {
                    self.u[Self::idx(x, cy)] = 1.0;
                    self.u[Self::idx(x, cy - 1)] = 1.0;
                }
                for y in cy..(cy + 28).min(N) {
                    for x in cx..N {
                        let d = (x - cx) + (y - cy);
                        self.v[Self::idx(x, y)] = (0.6 - 0.004 * d as f32).clamp(0.1, 0.8);
                    }
                }
            }
            "target_waves" => {
                for y in (cy - 6)..(cy + 6) {
                    for x in (cx - 6)..(cx + 6) {
                        let d = ((x as i32 - cx as i32).pow(2) + (y as i32 - cy as i32).pow(2)) as f32;
                        if d <= 36.0 { self.u[Self::idx(x, y)] = 1.0; }
                    }
                }
            }
            "turbulence" => {
                for i in 0..N * N {
                    self.u[i] = self.rng.range(0.0, 1.0) as f32;
                    self.v[i] = self.rng.range(0.0, 0.5) as f32;
                }
            }
            "broken_wave" => {
                for y in 0..N {
                    let g = 0.25 * ((y as f32 - cy as f32) / N as f32 + 0.5);
                    for x in 0..N { self.v[Self::idx(x, y)] = g; }
                }
                for x in 0..N {
                    if (40..52).contains(&x) || (76..88).contains(&x) { continue; }
                    self.u[Self::idx(x, cy)] = 1.0;
                }
            }
            "pacemaker" => { self.u[Self::idx(cx, cy)] = 1.0; self.v[Self::idx(cx, cy)] = 0.0; }
            _ => {
                for y in cy..(cy + 24).min(N) {
                    for x in (cx - 12)..(cx + 12) { self.u[Self::idx(x, y)] = 1.0; }
                }
            }
        }
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 4.0;
        if total <= 0.0 { return; }
        let h = (total / 4.0).min(0.08) as f32;
        let (eps, f, q) = (self.epsilon.max(0.001) as f32, self.feed_rate as f32, self.q_param.max(0.0001) as f32);
        let (du, dv) = (self.diff_u as f32, self.diff_v as f32);
        let mut speed_sum = 0.0f32;
        let mut speed_cnt = 0u32;
        for _ in 0..4 {
            for y in 0..N {
                for x in 0..N {
                    let i = Self::idx(x, y);
                    let (u, v) = (self.u[i], self.v[i]);
                    let ru = (u - u * u - f * v * (u - q) / (u + q)) / eps;
                    let rv = u - v;
                    let nu = (u + h * (ru + du * Self::lap(&self.u, x, y))).clamp(0.0, 4.0);
                    let nv = (v + h * (rv + dv * Self::lap(&self.v, x, y))).clamp(0.0, 4.0);
                    self.un[i] = nu;
                    self.vn[i] = nv;
                    if u < 0.5 && nu >= 0.5 {
                        speed_sum += (du.max(0.0) / eps.max(0.001)).sqrt();
                        speed_cnt += 1;
                    }
                }
            }
            std::mem::swap(&mut self.u, &mut self.un);
            std::mem::swap(&mut self.v, &mut self.vn);
        }
        let n = (N * N) as f64;
        let mut ex = 0usize;
        let mut mv = 0.0f64;
        for i in 0..N * N {
            if self.u[i] > 0.5 { ex += 1; }
            mv += self.v[i] as f64;
        }
        self.excited = ex as f64 / n;
        self.mean_v = mv / n;
        if speed_cnt > 0 {
            let est = (speed_sum / speed_cnt as f32) as f64;
            self.wave_speed = if self.wave_speed <= 0.0 { est } else { 0.8 * self.wave_speed + 0.2 * est };
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "feed_rate" => self.feed_rate = value.as_f64().unwrap_or(0.08).clamp(0.02, 0.20),
            "epsilon" => self.epsilon = value.as_f64().unwrap_or(0.02).clamp(0.005, 0.08),
            "q_param" => self.q_param = value.as_f64().unwrap_or(0.002).clamp(0.0005, 0.01),
            "diff_u" => self.diff_u = value.as_f64().unwrap_or(0.2).clamp(0.05, 0.5),
            "diff_v" => self.diff_v = value.as_f64().unwrap_or(0.08).clamp(0.0, 0.2),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("both").to_string(),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0).clamp(1.0, 9999.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "feed_rate" => ParamValue::Float(self.feed_rate), "epsilon" => ParamValue::Float(self.epsilon),
            "q_param" => ParamValue::Float(self.q_param), "diff_u" => ParamValue::Float(self.diff_u),
            "diff_v" => ParamValue::Float(self.diff_v), "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()), "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "spiral_wave" | "target_waves" | "turbulence" | "broken_wave" | "pacemaker" => id.to_string(), _ => "spiral_wave".into() };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move { return; }
        let gx = ((x / self.width.max(1) as f32) * N as f32).clamp(0.0, N as f32 - 1.0) as usize;
        let gy = ((y / self.height.max(1) as f32) * N as f32).clamp(0.0, N as f32 - 1.0) as usize;
        for dy in 0..3 { for dx in 0..3 {
            let i = Self::idx((gx + dx) % N, (gy + dy) % N);
            if buttons & 2 != 0 { self.v[i] = 0.8; } else { self.u[i] = 1.0; }
        } }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mut ex = 0usize; let mut mv = 0.0f64;
        for i in 0..N * N { if self.u[i] > 0.5 { ex += 1; } mv += self.v[i] as f64; }
        let spd = if self.wave_speed.is_finite() { self.wave_speed } else { 0.0 };
        vec![
            ("Excited Fraction".into(), format!("{:.3}", ex as f64 / (N * N) as f64)),
            ("Mean Inhibitor".into(), format!("{:.3}", mv / (N * N) as f64)),
            ("Wave Speed".into(), format!("{:.2}", spd)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        let ex = (0..N * N).filter(|&i| self.u[i] > 0.5).count() as f64 / (N * N) as f64;
        Some(("Excited Fraction".into(), ex))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        self.field.resize(w * h, 0.0);
        let mode = self.view_mode.as_str();
        for py in 0..h {
            for px in 0..w {
                let i = Self::idx((px * N / w).min(N - 1), (py * N / h).min(N - 1));
                self.field[py * w + px] = match mode {
                    "u" => self.u[i].clamp(0.0, 2.0),
                    "v" => self.v[i].clamp(0.0, 2.0),
                    _ => (self.u[i] + 0.6 * self.v[i]).clamp(0.0, 2.5),
                };
            }
        }
        write_field(&self.field, w, h, out, colormap, 0.0, 1.6);
        true
    }
    fn render_drawlist(&mut self, _dl: &mut crate::engine::DrawList, _width: u32, _height: u32) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excitation_propagates_from_local_seed() {
        let mut s = BzReactionSim::new(800, 600, 5);
        s.apply_preset("pacemaker");
        let mut ex0 = 0usize;
        for i in 0..N * N { if s.u[i] > 0.5 { ex0 += 1; } }
        for _ in 0..20 { s.step(1.0 / 60.0); }
        let ex1: usize = (0..N * N).filter(|&i| s.u[i] > 0.5).count();
        assert!(ex1 > ex0, "excited pixels did not grow: {ex0} -> {ex1}");
        assert!(s.u.iter().chain(&s.v).all(|v| v.is_finite() && *v >= 0.0 && *v <= 4.0));
    }

    #[test]
    fn spiral_wave_bounded_and_nonuniform() {
        let mut s = BzReactionSim::new(800, 600, 9);
        s.apply_preset("spiral_wave");
        for _ in 0..60 { s.step(1.0 / 60.0); }
        assert!(s.u.iter().chain(&s.v).all(|v| v.is_finite() && *v >= 0.0 && *v <= 4.0));
        let mean = s.u.iter().sum::<f32>() / (N * N) as f32;
        let var = s.u.iter().map(|&x| (x - mean) * (x - mean)).sum::<f32>() / (N * N) as f32;
        assert!(var > 1e-4, "spiral field collapsed to uniform: var={var}");
    }

    #[test]
    fn render_finite_presets_and_pointer() {
        let mut s = BzReactionSim::new(800, 600, 3);
        for p in PRESETS {
            s.apply_preset(p.id);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            for mode in ["both", "u", "v"] {
                s.set_param("view_mode", ParamValue::Str(mode.into()));
                let mut out = vec![0u8; 64 * 48 * 4];
                assert!(s.render_field(&mut out, 64, 48, "fire"));
                assert!(out.chunks(4).all(|px| px[3] == 255));
            }
            assert_eq!(s.metrics().len(), 4);
            assert!(s.primary_metric().is_some());
        }
        s.apply_preset("spiral_wave");
        for i in 0..N * N { s.u[i] = 0.0; s.v[i] = 0.0; }
        s.pointer(PointerKind::Down, 0.5, 0.5, 1);
        s.pointer(PointerKind::Down, 0.25, 0.25, 2);
        assert!(s.u.iter().any(|&x| x >= 1.0));
        assert!(s.v.iter().any(|&x| x >= 0.8));
    }
}
