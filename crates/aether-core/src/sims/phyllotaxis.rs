use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
const GOLDEN: f64 = 137.50776405003785;
#[derive(Clone, Copy)]
struct Prim { seq: usize, angle: f64, radius: f64, age: f64 }
pub struct PhyllotaxisSim {
    width: u32, height: u32, divergence_angle: f64, growth_rate: f64, particle_count: usize,
    spiral_pull: f64, color_mode: String, time_scale: f64, seed: f64, spawn_acc: f64, steps: u64, primordia: Vec<Prim>,
}
const COLORS: &[SelectOption] = &[
    SelectOption { value: "age", label: "Copper / Cyan Age" }, SelectOption { value: "spiral", label: "Spiral Spectrum" },
    SelectOption { value: "mono", label: "Solar Copper" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("divergence_angle", "Divergence Angle", 0.0, 360.0, 0.01, GOLDEN, "°"),
    ParamSpec::range("growth_rate", "Growth Rate", 1.0, 120.0, 1.0, 24.0), ParamSpec::range("particle_count", "Particle Count", 32.0, 800.0, 1.0, 320.0),
    ParamSpec::range("spiral_pull", "Spiral Pull", 0.0, 1.0, 0.01, 0.25), ParamSpec::select("color_mode", "Color Mode", "age", COLORS),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.05, 1.0), ParamSpec::range("seed", "Seed", 0.0, 1000.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "sunflower", name: "Sunflower" }, PresetSpec { id: "fibonacci", name: "Fibonacci 610" },
    PresetSpec { id: "vortex_flower", name: "Vortex Flower" }, PresetSpec { id: "cactus", name: "Cactus" },
    PresetSpec { id: "alternate_spiral", name: "Alternate Spiral" },
];
impl PhyllotaxisSim {
    pub const META: SimMeta = SimMeta {
        id: "phyllotaxis", name: "Phyllotaxis Golden Angle", category: "Patterns",
        description: "Meristem primordia emitted at a divergence angle with spiral pull.",
        equation: "r_n = sqrt(n / N), θ_n = n · α", controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(w: u32, h: u32, seed: u64) -> Self {
        let mut s = Self { width: w.max(64), height: h.max(64), divergence_angle: GOLDEN, growth_rate: 24.0,
            particle_count: 320, spiral_pull: 0.25, color_mode: "age".into(), time_scale: 1.0,
            seed: (seed % 1000) as f64, spawn_acc: 0.0, steps: 0, primordia: Vec::with_capacity(800) };
        s.reset(); s
    }
    fn radius_for(seq: usize, max_n: usize, pull: f64) -> f64 {
        let (n, m) = (seq as f64, max_n.max(1) as f64);
        (n.sqrt() / m.sqrt()) * (1.0 - 0.3 * pull) + pull * 0.35 * (n / m).powf(0.75)
    }
    fn position(seq: usize, ang: f64, max_n: usize, pull: f64) -> (f64, f64) {
        let (r, a) = (Self::radius_for(seq, max_n, pull), seq as f64 * ang); (r * a.cos(), r * a.sin())
    }
    fn golden_error(&self) -> f64 { let d = (self.divergence_angle - GOLDEN).abs() % 360.0; d.min(360.0 - d) }
    fn rebuild(&mut self) {
        let (rad, ph) = (self.divergence_angle.to_radians(), self.seed * 0.0137);
        for p in &mut self.primordia { p.angle = ph + p.seq as f64 * rad; p.radius = Self::radius_for(p.seq, self.particle_count, self.spiral_pull); }
    }
    fn spawn_one(&mut self) {
        let seq = self.primordia.last().map(|p| p.seq + 1).unwrap_or(0);
        let angle = self.seed * 0.0137 + seq as f64 * self.divergence_angle.to_radians();
        self.primordia.push(Prim { seq, angle, radius: Self::radius_for(seq, self.particle_count, self.spiral_pull), age: 0.0 });
        if self.primordia.len() > self.particle_count.max(1) { self.primordia.remove(0); }
    }
}
impl Simulation for PhyllotaxisSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, w: u32, h: u32) { self.width = w.max(64); self.height = h.max(64); }
    fn reset(&mut self) {
        self.primordia.clear(); self.spawn_acc = 0.0; self.steps = 0;
        let (rad, ph) = (self.divergence_angle.to_radians(), self.seed * 0.0137);
        for seq in 0..self.particle_count.min(24) {
            self.primordia.push(Prim { seq, angle: ph + seq as f64 * rad, radius: Self::radius_for(seq, self.particle_count, self.spiral_pull), age: seq as f64 * 0.1 });
        }
    }
    fn step(&mut self, dt: f32) {
        self.steps += 1; let dt_eff = (dt as f64).max(0.0) * self.time_scale; if dt_eff <= 0.0 { return; }
        self.spawn_acc += self.growth_rate * dt_eff;
        while self.spawn_acc >= 1.0 { self.spawn_acc -= 1.0; self.spawn_one(); }
        for p in &mut self.primordia { p.age += dt_eff; }
    }
    fn set_param(&mut self, key: &str, v: ParamValue) {
        match key {
            "divergence_angle" => if let Some(x) = v.as_f64() { self.divergence_angle = x.rem_euclid(360.0); self.rebuild(); },
            "growth_rate" => if let Some(x) = v.as_f64() { self.growth_rate = x.max(0.1); },
            "particle_count" => if let Some(x) = v.as_i64() {
                self.particle_count = (x as usize).clamp(8, 800);
                if self.primordia.len() > self.particle_count { let c = self.primordia.len() - self.particle_count; self.primordia.drain(0..c); }
                self.rebuild();
            },
            "spiral_pull" => if let Some(x) = v.as_f64() { self.spiral_pull = x.clamp(0.0, 1.0); self.rebuild(); },
            "color_mode" => if let Some(x) = v.as_str() { self.color_mode = x.into(); },
            "time_scale" => if let Some(x) = v.as_f64() { self.time_scale = x.clamp(0.05, 8.0); },
            "seed" => if let Some(x) = v.as_f64() { self.seed = x.rem_euclid(1000.0); self.rebuild(); },
            _ => {}
        }
    }
    fn param(&self, k: &str) -> Option<ParamValue> {
        Some(match k {
            "divergence_angle" => ParamValue::Float(self.divergence_angle), "growth_rate" => ParamValue::Float(self.growth_rate),
            "particle_count" => ParamValue::Int(self.particle_count as i64), "spiral_pull" => ParamValue::Float(self.spiral_pull),
            "color_mode" => ParamValue::Str(self.color_mode.clone()), "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Float(self.seed), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        let (ang, rate, cnt, pull, mode, ts) = match id {
            "sunflower" => (GOLDEN, 20.0, 400, 0.15, "age", 1.0), "fibonacci" => (GOLDEN, 16.0, 610, 0.05, "spiral", 1.0),
            "vortex_flower" => (99.5, 30.0, 480, 0.65, "spiral", 1.2), "cactus" => (136.5, 14.0, 260, 0.45, "mono", 0.8),
            "alternate_spiral" => (222.4922, 28.0, 360, 0.3, "age", 1.0), _ => return,
        };
        self.divergence_angle = ang; self.growth_rate = rate; self.particle_count = cnt;
        self.spiral_pull = pull; self.color_mode = mode.into(); self.time_scale = ts; self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, buttons: u32) {
        let nx = (x / self.width as f32).clamp(0.0, 1.0) as f64;
        match kind {
            PointerKind::Down => { self.divergence_angle = nx * 360.0; self.rebuild(); for _ in 0..10 { self.spawn_one(); } }
            PointerKind::Move if buttons != 0 => { self.divergence_angle = nx * 360.0; self.rebuild(); }
            _ => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let max_r = self.primordia.iter().map(|p| p.radius).fold(0.0_f64, f64::max);
        vec![("Divergence Angle".into(), format!("{:.2}°", self.divergence_angle)), ("Golden Error".into(), format!("{:.4}°", self.golden_error())),
            ("Particle Count".into(), format!("{}", self.primordia.len())), ("Radius".into(), format!("{:.3}", max_r)),
            ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Golden Error".into(), self.golden_error())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, w: u32, h: u32) -> bool {
        let (wf, hf) = (w as f32, h as f32);
        let (cx, cy, scale) = (wf * 0.5, hf * 0.5, (wf.min(hf) * 0.42) as f64);
        let max_age = self.primordia.iter().map(|p| p.age).fold(0.001_f64, f64::max);
        let color = |t: f64| -> [f32; 3] {
            let t = t.clamp(0.0, 1.0);
            match self.color_mode.as_str() {
                "spiral" => { let a = t * std::f64::consts::TAU; [(0.55 + 0.45 * a.cos()) as f32, (0.55 + 0.45 * (a + 2.094).cos()) as f32, (0.55 + 0.45 * (a + 4.188).cos()) as f32] }
                "mono" => [(0.95 * (0.55 + 0.45 * t)) as f32, (0.48 * (0.4 + 0.6 * t)) as f32, (0.16 * (0.3 + 0.7 * t)) as f32],
                _ => [(0.22 + 0.73 * t) as f32, (0.88 - 0.36 * t) as f32, (0.95 - 0.75 * t) as f32],
            }
        };
        let pts: Vec<(f32, f32)> = self.primordia.iter().map(|p| (
            (cx + (p.radius * p.angle.cos() * scale) as f32), (cy + (p.radius * p.angle.sin() * scale) as f32)
        )).collect();
        for i in 1..pts.len() {
            let (x1, y1, x2, y2) = (pts[i - 1].0, pts[i - 1].1, pts[i].0, pts[i].1);
            let col = color(self.primordia[i].age / max_age);
            dl.line(x1, y1, x2, y2, col, 0.35);
            if i >= 13 { let (px, py) = pts[i - 13]; dl.line(px, py, x2, y2, col, 0.16); }
        }
        let base_r = (scale * 0.042).max(1.5) as f32;
        for (i, p) in self.primordia.iter().enumerate() {
            let t = p.age / max_age;
            dl.circle(pts[i].0, pts[i].1, (base_r * (0.45 + 0.55 * (1.0 - t.clamp(0.0, 1.0)) as f32)).max(1.2), color(t), 0.9);
        }
        dl.circle(cx, cy, (scale * 0.03).max(2.5) as f32, [0.98, 0.84, 0.38], 0.95);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn min_d(pts: &[(f64, f64)]) -> f64 {
        let mut m = f64::MAX;
        for i in 0..pts.len() { for j in (i + 1)..pts.len() { m = m.min(((pts[i].0 - pts[j].0).powi(2) + (pts[i].1 - pts[j].1).powi(2)).sqrt()); } }
        m
    }
    #[test]
    fn golden_angle_parastichy_packing() {
        let n = 160;
        let g: Vec<_> = (0..n).map(|i| PhyllotaxisSim::position(i, GOLDEN.to_radians(), n, 0.0)).collect();
        let b: Vec<_> = (0..n).map(|i| PhyllotaxisSim::position(i, 0.0, n, 0.0)).collect();
        assert!(g.iter().all(|(x, y)| x.is_finite() && y.is_finite()));
        let (gd, bd) = (min_d(&g), min_d(&b));
        assert!(gd > bd * 5.0 && gd > 0.04, "golden={gd} bad={bd}");
    }
    #[test]
    fn changing_angle_changes_pattern() {
        let a = PhyllotaxisSim::new(800, 600, 7); let mut b = PhyllotaxisSim::new(800, 600, 7);
        b.set_param("divergence_angle", ParamValue::Float(90.0));
        let diff: f64 = a.primordia.iter().zip(b.primordia.iter()).map(|(pa, pb)| (pa.angle - pb.angle).abs()).sum();
        assert!(diff > 1.0 && b.golden_error() > 40.0);
    }
    #[test]
    fn render_and_presets_work() {
        let mut sim = PhyllotaxisSim::new(800, 600, 42); sim.step(0.5);
        let mut dl = DrawList::default(); assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(dl.circles.len() >= 14 && dl.circles.len() % 7 == 0 && dl.segments.len() >= 16 && dl.segments.len() % 8 == 0);
        assert!(dl.circles.iter().all(|v| v.is_finite()) && dl.segments.iter().all(|v| v.is_finite()));
        for p in PRESETS {
            sim.apply_preset(p.id); dl.clear([0.0, 0.0, 0.0]);
            assert!(sim.render_drawlist(&mut dl, 800, 600) && dl.circles.len() >= 7 && sim.metrics().len() == 5);
        }
        sim.pointer(PointerKind::Down, 100.0, 200.0, 1);
        assert!((sim.divergence_angle - 45.0).abs() < 1e-6);
    }
}
