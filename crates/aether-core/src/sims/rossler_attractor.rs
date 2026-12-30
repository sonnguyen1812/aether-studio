//! Rössler attractor — stub to be expanded.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("a", "Parameter a", 0.05, 0.4, 0.01, 0.2),
    ParamSpec::range("b", "Parameter b", 0.05, 1.0, 0.01, 0.2),
    ParamSpec::range("c", "Parameter c", 1.0, 12.0, 0.1, 5.7),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("trail_length", "Trail Length", 50.0, 2000.0, 50.0, 900.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "classic", name: "Classic Rössler" },
    PresetSpec { id: "period_doubling", name: "Period Doubling" },
    PresetSpec { id: "funnel", name: "Funnel Chaos" },
    PresetSpec { id: "möbius", name: "Möbius Band" },
    PresetSpec { id: "sparse", name: "Sparse Chaos" },
];

pub struct RosslerAttractorSim {
    width: u32, height: u32, seed: u64, preset: String,
    a: f64, b: f64, c: f64, x: f64, y: f64, z: f64, time_scale: f64, trail_length: usize, steps: u64,
    trail: Vec<(f32, f32, f32)>, angle: f32,
}

impl RosslerAttractorSim {
    pub const META: SimMeta = SimMeta {
        id: "rossler_attractor", name: "Rössler Attractor", category: "Chaos",
        description: "Three-dimensional Rössler system: stretch-and-fold dynamics around a single unstable focus producing a band-like chaotic attractor.",
        equation: "x' = −y − z,  y' = x + a y,  z' = b + z(x − c)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, preset: "classic".into(), a: 0.2, b: 0.2, c: 5.7, x: 0.1, y: 0.0, z: 0.0, time_scale: 1.0, trail_length: 900, steps: 0, trail: Vec::new(), angle: 0.5 };
        s.reset(); s
    }
    fn deriv(&self, x: f64, y: f64, z: f64) -> (f64, f64, f64) { (-y - z, x + self.a * y, self.b + z * (x - self.c)) }
}

impl Simulation for RosslerAttractorSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) { self.x = 0.1; self.y = 0.0; self.z = 0.0; self.steps = 0; self.trail.clear(); }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 3.0;
        if total <= 0.0 { return; }
        let h = (total / 12.0).min(0.01);
        for _ in 0..12 {
            let (k1x, k1y, k1z) = self.deriv(self.x, self.y, self.z);
            let (k2x, k2y, k2z) = self.deriv(self.x + 0.5 * h * k1x, self.y + 0.5 * h * k1y, self.z + 0.5 * h * k1z);
            let (k3x, k3y, k3z) = self.deriv(self.x + 0.5 * h * k2x, self.y + 0.5 * h * k2y, self.z + 0.5 * h * k2z);
            let (k4x, k4y, k4z) = self.deriv(self.x + h * k3x, self.y + h * k3y, self.z + h * k3z);
            self.x = (self.x + h * (k1x + 2.0 * k2x + 2.0 * k3x + k4x) / 6.0).clamp(-60.0, 60.0);
            self.y = (self.y + h * (k1y + 2.0 * k2y + 2.0 * k3y + k4y) / 6.0).clamp(-60.0, 60.0);
            self.z = (self.z + h * (k1z + 2.0 * k2z + 2.0 * k3z + k4z) / 6.0).clamp(-10.0, 80.0);
        }
        self.trail.push((self.x as f32, self.y as f32, self.z as f32));
        if self.trail.len() > self.trail_length { self.trail.remove(0); }
        self.angle = (self.angle + 0.002) % std::f32::consts::TAU;
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        match key {
            "a" => self.a = f.clamp(0.05, 0.4), "b" => self.b = f.clamp(0.05, 1.0), "c" => self.c = f.clamp(1.0, 12.0),
            "time_scale" => self.time_scale = f.clamp(0.1, 3.0), "trail_length" => self.trail_length = (f.max(50.0) as usize).min(2000),
            "seed" => self.seed = f.max(1.0) as u64, _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "a" => self.a, "b" => self.b, "c" => self.c, "time_scale" => self.time_scale,
            "trail_length" => self.trail_length as f64, "seed" => self.seed as f64, _ => return None,
        }))
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "classic" | "period_doubling" | "funnel" | "möbius" | "sparse" => id.to_string(), _ => "classic".into() };
        match self.preset.as_str() {
            "period_doubling" => { self.a = 0.2; self.b = 0.2; self.c = 4.0; }
            "funnel" => { self.a = 0.1; self.b = 0.1; self.c = 14.0; }
            "möbius" => { self.a = 0.1; self.b = 0.1; self.c = 4.0; }
            "sparse" => { self.a = 0.2; self.b = 0.2; self.c = 6.5; }
            _ => { self.a = 0.2; self.b = 0.2; self.c = 5.7; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, _x: f32, _y: f32, _buttons: u32) { if kind == PointerKind::Down { self.x += 0.2; self.z += 0.2; } }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("x".into(), format!("{:.3}", self.x)), ("y".into(), format!("{:.3}", self.y)), ("z".into(), format!("{:.3}", self.z)), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("z".into(), self.z)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = width.min(height) as f32 * 0.05;
        let (ca, sa) = (self.angle.cos(), self.angle.sin());
        let proj = |x: f32, y: f32, z: f32| -> (f32, f32) { (cx + (x * ca - y * sa) * sc, cy - ((x * sa + y * ca) * 0.35 + z * 0.8) * sc + height as f32 * 0.12) };
        for t in self.trail.windows(2) {
            let a = proj(t[0].0, t[0].1, t[0].2); let b = proj(t[1].0, t[1].1, t[1].2);
            dl.line(a.0, a.1, b.0, b.1, [0.85, 0.58, 0.32], 0.7);
        }
        let p = proj(self.x as f32, self.y as f32, self.z as f32);
        dl.circle(p.0, p.1, 4.0, [0.95, 0.85, 0.6], 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_render() {
        let mut s = RosslerAttractorSim::new(800, 600, 1);
        for p in ["classic", "period_doubling", "funnel", "möbius", "sparse"] {
            s.apply_preset(p); for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default(); assert!(s.render_drawlist(&mut dl, 800, 600));
        }
    }
}
