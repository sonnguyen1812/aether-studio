use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng; const GRID_N: usize = 140;
const SYMMETRY_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "6", label: "Hexagonal (6-fold)" }, SelectOption { value: "4", label: "Square (4-fold)" },
    SelectOption { value: "none", label: "Isotropic (None)" },
];
const VIEW_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "mass", label: "Crystal Mass" }, SelectOption { value: "age", label: "Crystal Age" },
    SelectOption { value: "temperature", label: "Supercooling" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("anisotropy", "Anisotropy", 0.0, 1.0, 0.01, 0.65),
    ParamSpec::range("supercooling", "Supercooling", 0.1, 2.0, 0.05, 1.0),
    ParamSpec::range("attachment_prob", "Attachment Prob", 0.05, 1.0, 0.01, 0.55),
    ParamSpec::range("diffusion", "Diffusion", 0.0, 0.24, 0.01, 0.12),
    ParamSpec::select("symmetry", "Symmetry", "6", SYMMETRY_OPTIONS),
    ParamSpec::range("growth_rate", "Growth Rate", 1.0, 200.0, 1.0, 48.0),
    ParamSpec::range("time_scale", "Time Scale", 0.25, 4.0, 0.05, 1.0),
    ParamSpec::select("view", "View", "mass", VIEW_OPTIONS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset Crystal"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "snowflake", name: "Snowflake" }, PresetSpec { id: "dendrite", name: "Dendrite" },
    PresetSpec { id: "hoarfrost", name: "Hoarfrost" }, PresetSpec { id: "sea_ice", name: "Sea Ice" },
    PresetSpec { id: "coral", name: "Coral Crystal" },
];
pub struct CrystalGrowthSim {
    width: u32, height: u32, seed: u64, rng: Rng,
    crystal: Vec<f32>, birth: Vec<u32>, temp: Vec<f32>, temp_next: Vec<f32>,
    frontier: Vec<usize>, in_frontier: Vec<u8>, field: Vec<f32>, cx: i32, cy: i32,
    anisotropy: f64, supercooling: f64, attach: f64, diffusion: f64,
    symmetry: i32, growth_rate: usize, time_scale: f64, view: u8, steps: u64, crystal_count: usize, radius: f64, ambient: f32, sink: f32,
}
impl CrystalGrowthSim {
    pub const META: SimMeta = SimMeta {
        id: "crystal_growth", name: "Dendritic Crystal Growth", category: "Patterns",
        description: "Anisotropic diffusion-limited dendritic crystal growth with supercooling depletion, surface-tension anisotropy, and 6-fold, 4-fold, or isotropic symmetry. Click to seed new crystals.",
        equation: "dT/dt = D * nabla^2 T,  P_attach ~ p * (1 + A cos(n theta)) * (T_supercool / T_ambient)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed: seed.max(1), rng: Rng::new(seed),
            crystal: vec![0.0; GRID_N * GRID_N], birth: vec![0; GRID_N * GRID_N],
            temp: vec![1.0; GRID_N * GRID_N], temp_next: vec![1.0; GRID_N * GRID_N],
            frontier: Vec::new(), in_frontier: vec![0; GRID_N * GRID_N], field: Vec::new(),
            cx: (GRID_N / 2) as i32, cy: (GRID_N / 2) as i32,
            anisotropy: 0.65, supercooling: 1.0, attach: 0.55, diffusion: 0.12,
            symmetry: 6, growth_rate: 48, time_scale: 1.0, view: 0,
            steps: 0, crystal_count: 0, radius: 0.0, ambient: 1.0, sink: 0.05,
        };
        sim.reset();
        sim
    }
    fn push_frontier(&mut self, idx: usize) {
        if self.crystal[idx] <= 0.5 && self.in_frontier[idx] == 0 { self.in_frontier[idx] = 1; self.frontier.push(idx); }
    }
    fn add_cell(&mut self, x: i32, y: i32, step: u64) {
        let n = GRID_N as i32; if x < 0 || y < 0 || x >= n || y >= n { return; }
        let idx = y as usize * GRID_N + x as usize; if self.crystal[idx] > 0.5 { return; }
        self.crystal[idx] = 1.0; self.birth[idx] = step.min(u32::MAX as u64) as u32;
        self.temp[idx] = self.sink; self.crystal_count += 1;
        let r = (((x - self.cx) as f64).powi(2) + ((y - self.cy) as f64).powi(2)).sqrt();
        if r > self.radius { self.radius = r; }
        for dy in -1i32..=1 { for dx in -1i32..=1 {
            if dx == 0 && dy == 0 { continue; }
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && ny >= 0 && nx < n && ny < n { self.push_frontier(ny as usize * GRID_N + nx as usize); }
        }}
    }
    fn grow_at(&mut self, x: i32, y: i32, step: u64) {
        self.add_cell(x, y, step);
        let sym = self.symmetry; if sym <= 0 { return; }
        let (dx, dy) = ((x - self.cx) as f64, (y - self.cy) as f64);
        for k in 1..sym {
            let ang = k as f64 * std::f64::consts::TAU / sym as f64;
            let (s, c) = ang.sin_cos();
            let rx = (self.cx as f64 + dx * c - dy * s).round() as i32;
            let ry = (self.cy as f64 + dx * s + dy * c).round() as i32;
            self.add_cell(rx, ry, step);
        }
    }
    fn diffuse(&mut self) {
        if self.diffusion <= 1e-6 { return; }
        let (n, d, amb, sink) = (GRID_N as i32, self.diffusion as f32, self.ambient, self.sink);
        for y in 0..n { for x in 0..n {
            let i = y as usize * GRID_N + x as usize;
            if self.crystal[i] > 0.5 { self.temp_next[i] = sink; continue; }
            let l = if x > 0 { self.temp[i - 1] } else { amb };
            let r = if x + 1 < n { self.temp[i + 1] } else { amb };
            let u = if y > 0 { self.temp[i - GRID_N] } else { amb };
            let dn = if y + 1 < n { self.temp[i + GRID_N] } else { amb };
            let avg = 0.25 * (l + r + u + dn);
            self.temp_next[i] = (self.temp[i] + d * (avg - self.temp[i])).clamp(0.0, 1.0);
        }}
        std::mem::swap(&mut self.temp, &mut self.temp_next);
    }
    fn grow_step(&mut self, step: u64) {
        for _ in 0..self.growth_rate {
            if self.frontier.is_empty() { break; }
            let pick = (self.rng.next_u64() as usize) % self.frontier.len();
            let idx = self.frontier.swap_remove(pick);
            self.in_frontier[idx] = 0;
            if self.crystal[idx] > 0.5 { continue; }
            let (x, y) = ((idx % GRID_N) as i32, (idx / GRID_N) as i32);
            let weight = if self.symmetry > 0 {
                let theta = ((y - self.cy) as f64).atan2((x - self.cx) as f64);
                let lobe = (self.symmetry as f64 * theta).cos() * 0.5 + 0.5;
                (1.0 - self.anisotropy) + self.anisotropy * lobe.powi(3)
            } else { 1.0 };
            let p = (self.attach * weight * self.supercooling * self.temp[idx] as f64).clamp(0.0, 0.98);
            if self.rng.next_f64() < p { self.grow_at(x, y, step); } else { self.push_frontier(idx); }
        }
    }
    fn fraction(&self) -> f64 { self.crystal_count as f64 / (GRID_N * GRID_N) as f64 }
    fn tips(&self) -> usize {
        let (n, mut count) = (GRID_N as i32, 0usize);
        for y in 0..n { for x in 0..n {
            let i = y as usize * GRID_N + x as usize;
            if self.crystal[i] <= 0.5 { continue; }
            let mut nb = 0u32;
            for dy in -1i32..=1 { for dx in -1i32..=1 {
                if dx == 0 && dy == 0 { continue; }
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && ny >= 0 && nx < n && ny < n && self.crystal[ny as usize * GRID_N + nx as usize] > 0.5 { nb += 1; }
            }}
            if (1..=2).contains(&nb) { count += 1; }
        }}
        count
    }
    fn mean_symmetry(&self) -> f64 {
        let sym = self.symmetry;
        if sym <= 0 || self.crystal_count == 0 { return 0.0; }
        let (n, mut matches, mut total) = (GRID_N as i32, 0usize, 0usize);
        for y in 0..n { for x in 0..n {
            let i = y as usize * GRID_N + x as usize;
            if self.crystal[i] <= 0.5 { continue; }
            let (dx, dy) = ((x - self.cx) as f64, (y - self.cy) as f64);
            for k in 1..sym {
                let ang = k as f64 * std::f64::consts::TAU / sym as f64;
                let (s, c) = ang.sin_cos();
                let rx = (self.cx as f64 + dx * c - dy * s).round() as i32;
                let ry = (self.cy as f64 + dx * s + dy * c).round() as i32;
                total += 1;
                if rx >= 0 && ry >= 0 && rx < n && ry < n && self.crystal[ry as usize * GRID_N + rx as usize] > 0.5 { matches += 1; }
            }
        }}
        if total == 0 { 0.0 } else { matches as f64 / total as f64 }
    }
    fn view_id(&self) -> &'static str { match self.view { 1 => "age", 2 => "temperature", _ => "mass" } }
    fn symmetry_id(&self) -> &'static str { match self.symmetry { 6 => "6", 4 => "4", _ => "none" } }
}
impl Simulation for CrystalGrowthSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64); self.height = height.max(64);
    }
    fn reset(&mut self) {
        let n = GRID_N * GRID_N; self.crystal = vec![0.0; n]; self.birth = vec![0; n];
        self.temp = vec![self.ambient; n]; self.temp_next = vec![self.ambient; n];
        self.frontier.clear(); self.in_frontier = vec![0; n];
        self.rng = Rng::new(self.seed);
        self.cx = (GRID_N / 2) as i32; self.cy = (GRID_N / 2) as i32;
        self.steps = 0; self.crystal_count = 0; self.radius = 0.0;
        self.add_cell(self.cx, self.cy, 0);
    }
    fn step(&mut self, dt: f32) {
        let n_sub = if dt > 0.0 { ((dt as f64 * 60.0 * self.time_scale).round() as usize).clamp(1, 8) } else { 1 };
        for _ in 0..n_sub { self.steps += 1; self.diffuse(); let s = self.steps; self.grow_step(s); }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "anisotropy" => if let Some(v) = value.as_f64() { self.anisotropy = v.clamp(0.0, 1.0); },
            "supercooling" => if let Some(v) = value.as_f64() { self.supercooling = v.clamp(0.1, 2.0); },
            "attachment_prob" => if let Some(v) = value.as_f64() { self.attach = v.clamp(0.05, 1.0); },
            "diffusion" => if let Some(v) = value.as_f64() { self.diffusion = v.clamp(0.0, 0.24); },
            "symmetry" => if let Some(s) = value.as_str() { self.symmetry = match s { "6" => 6, "4" => 4, _ => 0 }; },
            "growth_rate" => if let Some(v) = value.as_i64() { self.growth_rate = v.clamp(1, 200) as usize; },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.25, 4.0); },
            "view" => if let Some(s) = value.as_str() { self.view = match s { "age" => 1, "temperature" => 2, _ => 0 }; },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.clamp(1, 9999) as u64; self.reset(); },
            "reset" => self.reset(),
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "anisotropy" => ParamValue::Float(self.anisotropy),
            "supercooling" => ParamValue::Float(self.supercooling),
            "attachment_prob" => ParamValue::Float(self.attach),
            "diffusion" => ParamValue::Float(self.diffusion),
            "symmetry" => ParamValue::Str(self.symmetry_id().into()),
            "growth_rate" => ParamValue::Int(self.growth_rate as i64),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view" => ParamValue::Str(self.view_id().into()),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        let (aniso, superc, attach, diff, sym, rate, view) = match preset_id {
            "dendrite" => (0.9, 1.2, 0.45, 0.15, 4, 60, 1u8),
            "hoarfrost" => (0.3, 0.8, 0.7, 0.05, 6, 80, 2),
            "sea_ice" => (0.15, 1.4, 0.8, 0.2, 0, 100, 0),
            "coral" => (0.5, 0.7, 0.35, 0.08, 4, 30, 1),
            _ => (0.7, 1.0, 0.55, 0.12, 6, 48, 0),
        };
        self.anisotropy = aniso; self.supercooling = superc; self.attach = attach;
        self.diffusion = diff; self.symmetry = sym; self.growth_rate = rate; self.view = view; self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind == PointerKind::Down && buttons & 1 != 0 && x.is_finite() && y.is_finite() {
            let gx = (((x / self.width.max(1) as f32) * GRID_N as f32).floor() as i32).clamp(0, GRID_N as i32 - 1);
            let gy = (((y / self.height.max(1) as f32) * GRID_N as f32).floor() as i32).clamp(0, GRID_N as i32 - 1);
            let s = self.steps;
            self.grow_at(gx, gy, s);
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Crystal Fraction".into(), format!("{:.2}%", self.fraction() * 100.0)),
            ("Radius".into(), format!("{:.1} px", self.radius)),
            ("Branches / Tips".into(), format!("{}", self.tips())),
            ("Mean Symmetry".into(), format!("{:.2}", self.mean_symmetry())),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Crystal Fraction".into(), self.fraction() * 100.0)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let n = w * h; if self.field.len() != n { self.field.resize(n, 0.0); }
        let max_birth = self.birth.iter().copied().max().unwrap_or(1).max(1) as f32;
        for py in 0..h {
            let (row, out_row) = ((py * GRID_N / h).min(GRID_N - 1) * GRID_N, py * w);
            for px in 0..w {
                let gi = row + (px * GRID_N / w).min(GRID_N - 1);
                let v = match self.view {
                    0 => if self.crystal[gi] > 0.5 { 1.0 } else { 0.25 * self.temp[gi] },
                    1 => if self.crystal[gi] > 0.5 { self.birth[gi] as f32 / max_birth } else { 0.0 },
                    _ => self.temp[gi],
                };
                self.field[out_row + px] = v;
            }
        }
        write_field(&self.field, w, h, out, colormap, 0.0, 1.0);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn crystal_grows_from_seed_with_finite_bounds() {
        let mut sim = CrystalGrowthSim::new(140, 140, 42); assert_eq!(sim.crystal_count, 1);
        assert!(sim.crystal[sim.cy as usize * GRID_N + sim.cx as usize] > 0.5);
        for _ in 0..35 { sim.step(1.0 / 60.0); }
        assert!(sim.crystal_count > 20, "crystal must grow from seed");
        assert!(sim.temp.iter().all(|v| v.is_finite() && *v >= 0.0 && *v <= 1.0));
        assert!(sim.radius.is_finite() && sim.radius > 1.0 && sim.radius <= 102.0);
        let f = sim.fraction(); assert!(f > 0.0 && f < 1.0 && sim.tips() > 0 && sim.mean_symmetry().is_finite());
    }
    #[test]
    fn six_fold_symmetry_and_anisotropy_increases_branchiness() {
        let mut snow = CrystalGrowthSim::new(140, 140, 1337); snow.apply_preset("snowflake");
        for _ in 0..30 { snow.step(1.0 / 60.0); }
        assert!(snow.mean_symmetry() > 0.7, "snowflake must be 6-fold symmetric"); assert!(snow.tips() > 6, "dendrite must have multiple tips");
        let (mut lo, mut hi) = (CrystalGrowthSim::new(140, 140, 7), CrystalGrowthSim::new(140, 140, 7));
        for sim in [&mut lo, &mut hi] {
            sim.set_param("symmetry", ParamValue::Str("6".into()));
            sim.set_param("diffusion", ParamValue::Float(0.0));
            sim.set_param("growth_rate", ParamValue::Int(60));
            sim.set_param("attachment_prob", ParamValue::Float(0.7));
            sim.set_param("supercooling", ParamValue::Float(1.0));
        }
        lo.set_param("anisotropy", ParamValue::Float(0.0)); hi.set_param("anisotropy", ParamValue::Float(0.95));
        for _ in 0..30 { lo.step(1.0 / 60.0); hi.step(1.0 / 60.0); }
        assert!(hi.tips() > lo.tips(), "anisotropy must increase branchiness: hi={} lo={}", hi.tips(), lo.tips());
    }
    #[test]
    fn presets_views_render_non_uniform_and_controls_work() {
        for preset in ["snowflake", "dendrite", "hoarfrost", "sea_ice", "coral"] {
            let mut sim = CrystalGrowthSim::new(140, 140, 1337); sim.apply_preset(preset);
            for _ in 0..20 { sim.step(1.0 / 60.0); }
            assert!(sim.crystal_count > 1, "{preset} did not grow");
            for view in ["mass", "age", "temperature"] {
                sim.set_param("view", ParamValue::Str(view.into()));
                let mut buf = vec![0u8; 140 * 140 * 4]; assert!(sim.render_field(&mut buf, 140, 140, "copper"), "{preset}/{view} render");
                assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
                let distinct: HashSet<_> = buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect(); assert!(distinct.len() >= 3, "{preset}/{view} non-uniform: {}", distinct.len());
            }
            let metrics = sim.metrics();
            assert_eq!(metrics.len(), 5);
            for (k, v) in &metrics { assert!(!v.is_empty(), "{preset} empty metric {k}"); }
            let pm = sim.primary_metric().expect("primary metric"); assert!(pm.1.is_finite() && pm.1 > 0.0);
        }
        let mut sim = CrystalGrowthSim::new(140, 140, 9);
        sim.set_param("symmetry", ParamValue::Str("4".into())); sim.set_param("time_scale", ParamValue::Float(2.0)); sim.set_param("seed", ParamValue::Int(123));
        assert_eq!(sim.param("symmetry").and_then(|v| v.as_str().map(|s| s.to_string())), Some("4".into()));
        assert_eq!(sim.param("seed").and_then(|v| v.as_i64()), Some(123)); assert!(sim.param("missing").is_none());
        sim.pointer(PointerKind::Down, 10.0, 10.0, 1);
        assert!(sim.crystal_count > 1, "pointer must seed a crystal");
        sim.set_param("reset", ParamValue::Int(1)); assert_eq!(sim.crystal_count, 1); assert_eq!(sim.steps, 0);
    }
}
