//! Three-body problem with velocity Verlet integration.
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
    g: f64, mass: [f64; 3], pos: [[f64; 2]; 3], vel: [[f64; 2]; 3],
    softening: f64, time_scale: f64, trail_length: usize, steps: u64,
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
        let mut s = Self {
            width, height, seed, preset: "figure_eight".into(), g: 1.0, mass: [1.0, 1.0, 1.0],
            pos: [[0.0; 2]; 3], vel: [[0.0; 2]; 3], softening: 0.05, time_scale: 1.0,
            trail_length: 400, steps: 0, trails: [Vec::new(), Vec::new(), Vec::new()], energy0: 1.0,
        };
        s.reset(); s
    }
    fn accel(&self) -> [[f64; 2]; 3] {
        let mut acc = [[0.0f64; 2]; 3];
        let eps2 = self.softening * self.softening;
        for i in 0..3 {
            for j in 0..3 {
                if i == j { continue; }
                let (dx, dy) = (self.pos[j][0] - self.pos[i][0], self.pos[j][1] - self.pos[i][1]);
                let r2 = dx * dx + dy * dy + eps2;
                let f = self.g * self.mass[j] / (r2 * r2.sqrt());
                acc[i][0] += f * dx; acc[i][1] += f * dy;
            }
        }
        acc
    }
    fn energy(&self) -> f64 {
        let mut e = 0.0;
        let eps2 = self.softening * self.softening;
        for i in 0..3 {
            e += 0.5 * self.mass[i] * (self.vel[i][0].powi(2) + self.vel[i][1].powi(2));
            for j in i + 1..3 {
                let (dx, dy) = (self.pos[j][0] - self.pos[i][0], self.pos[j][1] - self.pos[i][1]);
                e -= self.g * self.mass[i] * self.mass[j] / (dx * dx + dy * dy + eps2).sqrt();
            }
        }
        e
    }
    fn momentum(&self) -> f64 {
        let mut px = 0.0; let mut py = 0.0;
        for i in 0..3 { px += self.mass[i] * self.vel[i][0]; py += self.mass[i] * self.vel[i][1]; }
        (px * px + py * py).sqrt()
    }
    fn min_distance(&self) -> f64 {
        let mut md = f64::INFINITY;
        for i in 0..3 { for j in i + 1..3 {
            let (dx, dy) = (self.pos[j][0] - self.pos[i][0], self.pos[j][1] - self.pos[i][1]);
            md = md.min((dx * dx + dy * dy).sqrt());
        } }
        md
    }
    fn camera_scale(&self, w: u32, h: u32) -> f32 {
        let max_r = self.pos.iter().map(|p| (p[0] * p[0] + p[1] * p[1]).sqrt()).fold(0.0f64, f64::max);
        (0.14 * w.min(h) as f64 / max_r.max(1.2)).clamp(6.0, 60.0) as f32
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
            "burrau" => { self.pos = [[1.0, 3.0], [-2.0, -1.0], [1.0, -1.0]]; }
            "chaotic" => { self.pos = [[-1.0, 0.0], [1.0, 0.2], [0.0, 1.5]]; self.vel = [[0.1, 0.4], [-0.1, -0.3], [0.0, 0.1]]; }
            "hierarchical" => { self.pos = [[-1.0, 0.0], [1.0, 0.0], [0.0, 3.0]]; self.vel = [[0.0, 0.6], [0.0, -0.6], [-0.45, 0.0]]; }
            _ => { self.pos = [[-0.97000436, 0.24308753], [0.97000436, -0.24308753], [0.0, 0.0]]; self.vel = [[0.46620368, 0.43236573], [0.46620368, 0.43236573], [-0.93240737, -0.86473146]]; }
        }
        let e0 = self.energy(); self.energy0 = if e0.abs() > 1e-9 { e0 } else { 1.0 };
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale;
        if total <= 0.0 { return; }
        let h = (total / 8.0).min(0.002);
        let mut acc = self.accel();
        for _ in 0..8 {
            for i in 0..3 {
                self.pos[i][0] += self.vel[i][0] * h + 0.5 * acc[i][0] * h * h;
                self.pos[i][1] += self.vel[i][1] * h + 0.5 * acc[i][1] * h * h;
            }
            let acc_new = self.accel();
            for i in 0..3 {
                self.vel[i][0] += 0.5 * (acc[i][0] + acc_new[i][0]) * h;
                self.vel[i][1] += 0.5 * (acc[i][1] + acc_new[i][1]) * h;
            }
            acc = acc_new;
        }
        for i in 0..3 {
            self.trails[i].push((self.pos[i][0] as f32, self.pos[i][1] as f32));
            if self.trails[i].len() > self.trail_length {
                let drop = self.trails[i].len() - self.trail_length;
                self.trails[i].drain(0..drop);
            }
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
        self.mass = if self.preset == "burrau" { [3.0, 4.0, 5.0] } else { [1.0, 1.0, 1.0] };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let sc = self.camera_scale(self.width, self.height);
        let wx = (x - self.width as f32 * 0.5) / sc;
        let wy = (self.height as f32 * 0.5 - y) / sc;
        let (dx, dy) = (wx - self.pos[0][0] as f32, wy - self.pos[0][1] as f32);
        let d = (dx * dx + dy * dy).sqrt();
        let (kx, ky) = if d > 1e-4 { (dx / d, dy / d) } else { (0.0, 1.0) };
        self.vel[0][0] += (kx * 0.35) as f64;
        self.vel[0][1] += (ky * 0.35) as f64;
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Energy".into(), format!("{:.4}", self.energy() / self.energy0)),
            ("Momentum".into(), format!("{:.4}", self.momentum())),
            ("Min Distance".into(), format!("{:.3}", self.min_distance())),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Energy".into(), self.energy() / self.energy0)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = self.camera_scale(width, height);
        let cols = [[0.95, 0.62, 0.32], [0.35, 0.75, 0.92], [0.85, 0.85, 0.55]];
        for i in 0..3 {
            for w in self.trails[i].windows(2) {
                dl.line(cx + w[0].0 * sc, cy - w[0].1 * sc, cx + w[1].0 * sc, cy - w[1].1 * sc, cols[i], 0.55);
            }
            dl.circle(cx + self.pos[i][0] as f32 * sc, cy - self.pos[i][1] as f32 * sc, 3.0 + 3.0 * self.mass[i] as f32, cols[i], 1.0);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn figure_eight_energy_and_period() {
        let mut s = ThreeBodySim::new(800, 600, 1);
        s.set_param("softening", ParamValue::Float(0.01));
        s.reset();
        let start = s.pos;
        let e_init = s.energy();
        let mut max_e_drift = 0.0f64;
        let mut max_r = 0.0f64;
        for _ in 0..150 {
            s.step(1.0 / 60.0);
            max_e_drift = max_e_drift.max(((s.energy() - e_init) / e_init.abs()).abs());
            for p in s.pos { max_r = max_r.max((p[0] * p[0] + p[1] * p[1]).sqrt()); }
        }
        assert!(max_e_drift < 1e-3, "energy drift {}", max_e_drift);
        assert!(max_r < 2.0, "orbit bounded {}", max_r);
        for _ in 150..395 { s.step(1.0 / 60.0); }
        let ret_err = (0..3).map(|i| ((s.pos[i][0] - start[i][0]).powi(2) + (s.pos[i][1] - start[i][1]).powi(2)).sqrt()).fold(0.0f64, f64::max);
        assert!(ret_err < 0.2, "period return error {}", ret_err);
    }
    #[test]
    fn momentum_conserved() {
        let mut s = ThreeBodySim::new(800, 600, 1);
        s.apply_preset("figure_eight");
        let p0 = s.momentum();
        for _ in 0..150 { s.step(1.0 / 60.0); }
        let dp = (s.momentum() - p0).abs();
        assert!(dp < 1e-4, "momentum drift {}", dp);
    }
    #[test]
    fn presets_render_and_pointer() {
        let mut s = ThreeBodySim::new(800, 600, 1);
        for p in ["figure_eight", "lagrange", "chaotic", "hierarchical", "burrau"] {
            s.apply_preset(p);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.segments.is_empty() && dl.segments.iter().all(|v| v.is_finite()));
            assert!(dl.circles.len() >= 21 && dl.circles.iter().all(|v| v.is_finite()));
        }
        s.apply_preset("figure_eight");
        let v0 = s.vel[0];
        s.pointer(PointerKind::Down, 500.0, 200.0, 1);
        assert!((s.vel[0][0] - v0[0]).abs() + (s.vel[0][1] - v0[1]).abs() > 1e-3);
        let _ = s.metrics();
        assert!(s.primary_metric().is_some());
    }
}
