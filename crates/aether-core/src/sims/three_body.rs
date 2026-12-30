//! Three-body problem — stub to be expanded.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("g", "Gravity G", 0.1, 5.0, 0.1, 1.0),
    ParamSpec::range("m1", "Mass 1", 0.1, 5.0, 0.1, 1.0),
    ParamSpec::range("m2", "Mass 2", 0.1, 5.0, 0.1, 1.0),
    ParamSpec::range("m3", "Mass 3", 0.1, 5.0, 0.1, 1.0),
    ParamSpec::range("softening", "Softening", 0.01, 0.3, 0.01, 0.05),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("trail_length", "Trail Length", 20.0, 1200.0, 20.0, 400.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "figure_eight", name: "Figure-Eight Choreography" },
    PresetSpec { id: "lagrange", name: "Lagrange Triangle" },
    PresetSpec { id: "chaotic", name: "Chaotic Scattering" },
    PresetSpec { id: "hierarchical", name: "Hierarchical Binary" },
    PresetSpec { id: "burrau", name: "Pythagorean Problem" },
];

pub struct ThreeBodySim {
    width: u32, height: u32, seed: u64, preset: String,
    g: f64, mass: [f64; 3], pos: [[f64; 2]; 3], vel: [[f64; 2]; 3], softening: f64, time_scale: f64, trail_length: usize, steps: u64,
    trails: [Vec<(f32, f32)>; 3], energy0: f64,
}

impl ThreeBodySim {
    pub const META: SimMeta = SimMeta {
        id: "three_body", name: "Three-Body Problem", category: "Gravity",
        description: "Three mutually gravitating point masses: periodic figure-eight choreography, Lagrange equilateral orbits and chaotic close encounters.",
        equation: "r_i'' = G Σ_{j≠i} m_j (r_j − r_i) / (|r_j − r_i|² + ε²)^{3/2}",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, preset: "figure_eight".into(), g: 1.0, mass: [1.0, 1.0, 1.0], pos: [[0.0; 2]; 3], vel: [[0.0; 2]; 3], softening: 0.05, time_scale: 1.0, trail_length: 400, steps: 0, trails: [Vec::new(), Vec::new(), Vec::new()], energy0: 1.0 };
        s.reset(); s
    }
    fn energy(&self) -> f64 {
        let mut e = 0.0;
        for i in 0..3 {
            e += 0.5 * self.mass[i] * (self.vel[i][0].powi(2) + self.vel[i][1].powi(2));
            for j in i + 1..3 {
                let (dx, dy) = (self.pos[j][0] - self.pos[i][0], self.pos[j][1] - self.pos[i][1]);
                e -= self.g * self.mass[i] * self.mass[j] / (dx * dx + dy * dy + self.softening * self.softening).sqrt();
            }
        }
        e
    }
}

impl Simulation for ThreeBodySim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.steps = 0;
        for t in &mut self.trails { t.clear(); }
        self.vel = [[0.0; 2]; 3];
        match self.preset.as_str() {
            "lagrange" => { let r = 1.0; for i in 0..3 { let a = i as f64 * 2.0943951; self.pos[i] = [r * a.cos(), r * a.sin()]; self.vel[i] = [-0.5 * a.sin(), 0.5 * a.cos()]; } }
            "burrau" => { self.mass = [3.0, 4.0, 5.0]; self.pos = [[1.0, 3.0], [-2.0, -1.0], [1.0, -1.0]]; self.vel = [[0.0; 2]; 3]; }
            "chaotic" => { self.pos = [[-1.0, 0.0], [1.0, 0.2], [0.0, 1.5]]; self.vel = [[0.1, 0.4], [-0.1, -0.3], [0.0, 0.1]]; }
            "hierarchical" => { self.pos = [[-1.0, 0.0], [1.0, 0.0], [0.0, 3.0]]; self.vel = [[0.0, 0.6], [0.0, -0.6], [-0.45, 0.0]]; }
            _ => { self.pos = [[-0.97000436, 0.24308753], [0.97000436, -0.24308753], [0.0, 0.0]]; self.vel = [[0.46620368, 0.43236573], [0.46620368, 0.43236573], [-0.93240737, -0.86473146]]; }
        }
        self.energy0 = self.energy().abs().max(1e-9);
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 1.5;
        if total <= 0.0 { return; }
        let h = (total / 8.0).min(0.005);
        for _ in 0..8 {
            let mut acc = [[0.0f64; 2]; 3];
            for i in 0..3 { for j in 0..3 { if i == j { continue; }
                let (dx, dy) = (self.pos[j][0] - self.pos[i][0], self.pos[j][1] - self.pos[i][1]);
                let r2 = dx * dx + dy * dy + self.softening * self.softening;
                let f = self.g * self.mass[j] / (r2 * r2.sqrt());
                acc[i][0] += f * dx; acc[i][1] += f * dy;
            } }
            for i in 0..3 { self.vel[i][0] += h * acc[i][0]; self.vel[i][1] += h * acc[i][1]; self.pos[i][0] += h * self.vel[i][0]; self.pos[i][1] += h * self.vel[i][1]; }
        }
        for i in 0..3 {
            self.trails[i].push((self.pos[i][0] as f32, self.pos[i][1] as f32));
            if self.trails[i].len() > self.trail_length { self.trails[i].remove(0); }
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        match key {
            "g" => self.g = f.clamp(0.1, 5.0), "m1" => self.mass[0] = f.clamp(0.1, 5.0), "m2" => self.mass[1] = f.clamp(0.1, 5.0), "m3" => self.mass[2] = f.clamp(0.1, 5.0),
            "softening" => self.softening = f.clamp(0.01, 0.3), "time_scale" => self.time_scale = f.clamp(0.1, 3.0),
            "trail_length" => self.trail_length = (f.max(20.0) as usize).min(1200), "seed" => { self.seed = f.max(1.0) as u64; self.reset(); }, _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "g" => self.g, "m1" => self.mass[0], "m2" => self.mass[1], "m3" => self.mass[2], "softening" => self.softening,
            "time_scale" => self.time_scale, "trail_length" => self.trail_length as f64, "seed" => self.seed as f64, _ => return None,
        }))
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "figure_eight" | "lagrange" | "chaotic" | "hierarchical" | "burrau" => id.to_string(), _ => "figure_eight".into() };
        self.mass = [1.0, 1.0, 1.0]; self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let wx = (x / self.width.max(1) as f32 - 0.5) * 4.0;
        let wy = (0.5 - y / self.height.max(1) as f32) * 4.0;
        self.vel[0][0] += (-wy * 0.2) as f64; self.vel[0][1] += (wx * 0.2) as f64;
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("Energy".into(), format!("{:.4}", self.energy() / self.energy0)), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Energy".into(), self.energy() / self.energy0)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = width.min(height) as f32 * 0.14;
        let cols = [[0.95, 0.62, 0.32], [0.35, 0.75, 0.92], [0.85, 0.85, 0.55]];
        for i in 0..3 {
            for w in self.trails[i].windows(2) { dl.line(cx + w[0].0 * sc, cy - w[0].1 * sc, cx + w[1].0 * sc, cy - w[1].1 * sc, cols[i], 0.5); }
            dl.circle(cx + self.pos[i][0] as f32 * sc, cy - self.pos[i][1] as f32 * sc, 3.0 + 3.0 * self.mass[i] as f32, cols[i], 1.0);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_render() {
        let mut s = ThreeBodySim::new(800, 600, 1);
        for p in ["figure_eight", "lagrange", "chaotic", "hierarchical", "burrau"] {
            s.apply_preset(p); for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default(); assert!(s.render_drawlist(&mut dl, 800, 600));
        }
    }
}
