use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const N: usize = 64;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "pressure", label: "Pressure" }, SelectOption { value: "permeability", label: "Permeability" },
    SelectOption { value: "dye", label: "Dye + Velocity" }, SelectOption { value: "velocity", label: "Speed" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("permeability", "Permeability", 0.1, 5.0, 0.05, 1.0), ParamSpec::range("viscosity", "Viscosity", 0.2, 5.0, 0.05, 1.0),
    ParamSpec::range("flow_rate", "Flow Rate", 0.1, 3.0, 0.05, 1.0), ParamSpec::range("dye_rate", "Dye Rate", 0.0, 2.0, 0.05, 0.6),
    ParamSpec::range("dt", "Time Step", 0.005, 0.08, 0.005, 0.02), ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "dye", VIEW_OPTS), ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "layered", name: "Layered" }, PresetSpec { id: "channel", name: "Channel" },
    PresetSpec { id: "obstacle", name: "Obstacle" }, PresetSpec { id: "random_field", name: "Random Field" },
    PresetSpec { id: "injection", name: "Injection" },
];

pub struct PorousFlowSim {
    perm: Vec<f32>, base: Vec<f32>, p: Vec<f32>, vx: Vec<f32>, vy: Vec<f32>, dye: Vec<f32>, tmp: Vec<f32>, field: Vec<f32>,
    layout: String, view_mode: String,
    permeability: f32, viscosity: f32, flow_rate: f32, dye_rate: f32, dt: f32, time_scale: f32, seed: u64, steps: u64,
    q_flow: f32, dp: f32, mean_speed: f32, dye_mass: f32,
}

impl PorousFlowSim {
    pub const META: SimMeta = SimMeta {
        id: "porous_flow", name: "Darcy Flow in Porous Media", category: "Fluid",
        description: "2D Darcy flow through heterogeneous porous media with passive dye transport.",
        equation: "div(K grad p) = 0,  v = -(K/mu) grad p", controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(_width: u32, _height: u32, seed: u64) -> Self {
        let n = N * N;
        let mut s = Self {
            perm: vec![1.0; n], base: vec![1.0; n], p: vec![0.0; n], vx: vec![0.0; n], vy: vec![0.0; n],
            dye: vec![0.0; n], tmp: vec![0.0; n], field: Vec::new(), layout: "layered".into(), view_mode: "dye".into(),
            permeability: 1.0, viscosity: 1.0, flow_rate: 1.0, dye_rate: 0.6, dt: 0.02, time_scale: 1.0, seed, steps: 0,
            q_flow: 0.0, dp: 0.0, mean_speed: 0.0, dye_mass: 0.0,
        };
        s.build("layered");
        s.reset();
        s
    }
    fn hash(x: u32, y: u32, seed: u64) -> f32 {
        let mut h = seed.wrapping_mul(6364136223846793005).wrapping_add((x as u64).wrapping_mul(374761393) + (y as u64).wrapping_mul(668265263));
        h ^= h >> 13; h = h.wrapping_mul(1274126177); h ^= h >> 16;
        (h & 0xffff) as f32 / 65535.0
    }
    fn build(&mut self, kind: &str) {
        self.layout = kind.to_string();
        for y in 0..N { for x in 0..N {
            let i = y * N + x;
            let k = match kind {
                "channel" => { let c = (y as i32 - 32).abs(); if c < 5 { 3.0 } else if (x + y) % 19 == 0 { 0.05 } else { 0.25 } }
                "obstacle" => {
                    let mut k = 1.0f32;
                    for &(ox, oy, r) in &[(20i32, 20i32, 8i32), (40, 42, 10), (28, 48, 6), (46, 18, 7)] {
                        let (dx, dy) = (x as i32 - ox, y as i32 - oy);
                        if dx * dx + dy * dy <= r * r { k = 0.01; }
                    }
                    k
                }
                "random_field" => { let h = Self::hash((x / 8) as u32, (y / 8) as u32, self.seed); 0.15 + 2.0 * h * h }
                "injection" => { let (dx, dy) = (x as f32 - 32.0, y as f32 - 32.0); if dx * dx + dy * dy < 100.0 { 2.5 } else { 0.6 } }
                _ => [0.25, 1.2, 0.5, 2.2][(y / 8) % 4],
            };
            self.base[i] = k;
            self.perm[i] = k * self.permeability;
        } }
    }
    fn rescale(&mut self) { for i in 0..N * N { self.perm[i] = self.base[i] * self.permeability; } }
    fn solve(&mut self) {
        let pin = self.flow_rate;
        for y in 0..N { self.p[y * N] = pin; self.p[y * N + N - 1] = 0.0; }
        for _ in 0..24 { for y in 0..N { for x in 1..N - 1 {
            let i = y * N + x;
            let kc = self.perm[i];
            let (mut num, mut den) = (0.0f32, 0.0f32);
            let add = |kn: f32, pn: f32, num: &mut f32, den: &mut f32| {
                let f = 2.0 * kc * kn / (kc + kn + 1e-9);
                *num += f * pn; *den += f;
            };
            add(self.perm[i - 1], self.p[i - 1], &mut num, &mut den);
            add(self.perm[i + 1], self.p[i + 1], &mut num, &mut den);
            if y > 0 { add(self.perm[i - N], self.p[i - N], &mut num, &mut den); }
            if y < N - 1 { add(self.perm[i + N], self.p[i + N], &mut num, &mut den); }
            if den > 1e-12 { self.p[i] += 1.6 * (num / den - self.p[i]); }
        } } }
        for y in 0..N { self.p[y * N] = pin; self.p[y * N + N - 1] = 0.0; }
    }
    fn compute_velocity(&mut self) {
        let mu = self.viscosity.max(0.05);
        let mut sp = 0.0f32;
        for y in 0..N { for x in 0..N {
            let i = y * N + x;
            let (pl, pr) = (if x > 0 { self.p[i - 1] } else { self.p[i] }, if x < N - 1 { self.p[i + 1] } else { self.p[i] });
            let (pd, pu) = (if y > 0 { self.p[i - N] } else { self.p[i] }, if y < N - 1 { self.p[i + N] } else { self.p[i] });
            let k = self.perm[i] * 0.5 * N as f32 / mu;
            self.vx[i] = -k * (pr - pl);
            self.vy[i] = -k * (pu - pd);
            sp += (self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i]).sqrt();
        } }
        let mid = N / 2;
        let (mut q, mut pa, mut pb) = (0.0f32, 0.0f32, 0.0f32);
        for y in 0..N { q += self.vx[y * N + mid]; pa += self.p[y * N + 1]; pb += self.p[y * N + N - 2]; }
        self.q_flow = q; self.dp = (pa - pb) / N as f32; self.mean_speed = sp / (N * N) as f32;
    }
    fn sample(f: &[f32], x: f32, y: f32) -> f32 {
        let (x, y) = (x.clamp(0.0, (N - 1) as f32), y.clamp(0.0, (N - 1) as f32));
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1, fx, fy) = ((x0 + 1).min(N - 1), (y0 + 1).min(N - 1), x - x0 as f32, y - y0 as f32);
        let a = f[y0 * N + x0] * (1.0 - fx) + f[y0 * N + x1] * fx;
        let b = f[y1 * N + x0] * (1.0 - fx) + f[y1 * N + x1] * fx;
        a * (1.0 - fy) + b * fy
    }
    fn advect(&mut self, d: f32) {
        let (vx, vy, dye, tmp) = (&self.vx, &self.vy, &self.dye, &mut self.tmp);
        for y in 0..N { for x in 0..N {
            let i = y * N + x;
            tmp[i] = Self::sample(dye, x as f32 - vx[i] * d, y as f32 - vy[i] * d);
        } }
        std::mem::swap(&mut self.dye, &mut self.tmp);
        let inj = self.dye_rate * d * 8.0;
        if inj > 0.0 { for y in 0..N { self.dye[y * N] += inj; } }
        let mut mass = 0.0f32;
        for v in self.dye.iter_mut() { *v = v.clamp(0.0, 4.0); mass += *v; }
        self.dye_mass = mass;
    }
    fn brush(&mut self, x: f32, y: f32, barrier: bool) {
        let (gx, gy) = ((x * N as f32) as i32, (y * N as f32) as i32);
        let c = gx.clamp(0, N as i32 - 1) as usize + gy.clamp(0, N as i32 - 1) as usize * N;
        let to_low = self.base[c] >= 0.03;
        for dy in -2..=2 { for dx in -2..=2 {
            let (cx, cy) = (gx + dx, gy + dy);
            if cx < 0 || cy < 0 || cx as usize >= N || cy as usize >= N || dx * dx + dy * dy > 5 { continue; }
            let i = cy as usize * N + cx as usize;
            if barrier { self.base[i] = if to_low { 0.01 } else { 1.0 }; }
            else { self.dye[i] += 0.6 * (1.0 - 0.2 * (dx * dx + dy * dy) as f32); }
        } }
        if barrier { self.rescale(); }
    }
}

impl Simulation for PorousFlowSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, _width: u32, _height: u32) {}
    fn reset(&mut self) {
        for y in 0..N { for x in 0..N {
            let i = y * N + x;
            self.p[i] = self.flow_rate * (1.0 - x as f32 / (N - 1) as f32);
            self.vx[i] = 0.0; self.vy[i] = 0.0; self.dye[i] = 0.0;
        } }
        self.steps = 0; self.dye_mass = 0.0;
    }
    fn step(&mut self, dt: f32) {
        let d = (dt * 60.0).clamp(0.1, 2.0) * self.dt * self.time_scale * 4.0;
        self.solve(); self.compute_velocity(); self.advect(d); self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "permeability" => { self.permeability = value.as_f64().unwrap_or(1.0) as f32; self.rescale(); }
            "viscosity" => self.viscosity = value.as_f64().unwrap_or(1.0) as f32,
            "flow_rate" => self.flow_rate = value.as_f64().unwrap_or(1.0) as f32,
            "dye_rate" => self.dye_rate = value.as_f64().unwrap_or(0.6) as f32,
            "dt" => self.dt = value.as_f64().unwrap_or(0.02) as f32,
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0) as f32,
            "view_mode" => self.view_mode = value.as_str().unwrap_or("dye").to_string(),
            "seed" => {
                self.seed = value.as_i64().unwrap_or(1337) as u64;
                if self.layout == "random_field" { let l = self.layout.clone(); self.build(&l); }
            }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "permeability" => ParamValue::Float(self.permeability as f64), "viscosity" => ParamValue::Float(self.viscosity as f64),
            "flow_rate" => ParamValue::Float(self.flow_rate as f64), "dye_rate" => ParamValue::Float(self.dye_rate as f64),
            "dt" => ParamValue::Float(self.dt as f64), "time_scale" => ParamValue::Float(self.time_scale as f64),
            "view_mode" => ParamValue::Str(self.view_mode.clone()), "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        let id = if PRESETS.iter().any(|p| p.id == preset_id) { preset_id } else { "layered" };
        self.build(id); self.reset();
    }
    fn pointer(&mut self, _kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if buttons & 2 != 0 { self.brush(x, y, true); } else if buttons & 1 != 0 { self.brush(x, y, false); }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Flow Rate".into(), format!("{:.3}", self.q_flow)), ("Pressure Drop".into(), format!("{:.3}", self.dp)),
            ("Mean Speed".into(), format!("{:.4}", self.mean_speed)), ("Dye Mass".into(), format!("{:.2}", self.dye_mass)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Flow Rate".into(), self.q_flow as f64)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        self.field.resize(w * h, 0.0);
        let mode = self.view_mode.as_str();
        let mut mx = 0.0f32;
        for py in 0..h { for px in 0..w {
            let i = (py * N / h).min(N - 1) * N + (px * N / w).min(N - 1);
            let v = match mode {
                "pressure" => self.p[i],
                "permeability" => self.perm[i].max(1e-3).ln() * 0.25 + 0.5,
                "velocity" => (self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i]).sqrt(),
                _ => self.dye[i] + 0.15 * (self.vx[i].abs() + self.vy[i].abs()),
            };
            self.field[py * w + px] = v;
            if v > mx { mx = v; }
        } }
        let (lo, hi) = match mode {
            "pressure" => (0.0, 1.0f32.max(self.flow_rate)),
            "permeability" => (0.0, 1.0),
            _ => (0.0, if mx > 1e-6 { mx } else { 1.0 }),
        };
        write_field(&self.field, w, h, out, colormap, lo, hi);
        true
    }
    fn render_drawlist(&mut self, _dl: &mut crate::engine::DrawList, _width: u32, _height: u32) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mass_conserved_and_flow_finite() {
        let mut s = PorousFlowSim::new(800, 600, 7);
        s.set_param("dye_rate", ParamValue::Float(0.0));
        for y in 30..35 { for x in 30..35 { s.dye[y * N + x] = 1.0; } }
        let m0: f32 = s.dye.iter().sum();
        for _ in 0..10 { s.step(1.0 / 60.0); }
        let m1: f32 = s.dye.iter().sum();
        assert!(m1.is_finite() && s.q_flow.is_finite() && s.dp.is_finite());
        assert!(m1 > m0 * 0.7 && m1 < m0 * 1.3, "mass drift {m0} -> {m1}");
        assert!(s.p.iter().chain(&s.vx).chain(&s.vy).all(|v| v.is_finite()));
    }
    #[test]
    fn higher_permeability_increases_flow() {
        let mut lo = PorousFlowSim::new(800, 600, 1);
        let mut hi = PorousFlowSim::new(800, 600, 1);
        lo.set_param("permeability", ParamValue::Float(0.5));
        hi.set_param("permeability", ParamValue::Float(2.0));
        lo.step(1.0 / 60.0); hi.step(1.0 / 60.0);
        assert!(lo.q_flow > 0.0 && hi.q_flow > lo.q_flow * 1.5, "{} vs {}", hi.q_flow, lo.q_flow);
    }
    #[test]
    fn render_nonuniform_finite_and_presets() {
        let mut s = PorousFlowSim::new(800, 600, 42);
        for p in PRESETS {
            s.apply_preset(p.id);
            assert_eq!(s.layout, p.id);
            for _ in 0..3 { s.step(1.0 / 60.0); }
            for mode in ["pressure", "permeability", "dye", "velocity"] {
                s.set_param("view_mode", ParamValue::Str(mode.into()));
                let mut out = vec![0u8; 64 * 48 * 4];
                assert!(s.render_field(&mut out, 64, 48, "copper"));
                assert!(out.chunks(4).all(|px| px[3] == 255));
                assert!(out.chunks(4).any(|px| px[0..3] != out[0..3]), "uniform {} / {}", p.id, mode);
            }
            assert_eq!(s.metrics().len(), 5);
            assert!(s.primary_metric().is_some());
        }
        s.pointer(PointerKind::Down, 0.5, 0.5, 1);
        s.pointer(PointerKind::Down, 0.5, 0.5, 2);
        s.step(1.0 / 60.0);
        assert!(s.dye.iter().sum::<f32>() > 0.0);
    }
}
