//! Double pendulum chaos — stub to be expanded.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("m1", "Mass 1", 0.2, 5.0, 0.1, 1.0),
    ParamSpec::range("m2", "Mass 2", 0.2, 5.0, 0.1, 1.0),
    ParamSpec::range("l1", "Length 1", 0.3, 2.0, 0.05, 1.0),
    ParamSpec::range("l2", "Length 2", 0.3, 2.0, 0.05, 1.0),
    ParamSpec::range("gravity", "Gravity", 0.0, 20.0, 0.1, 9.81),
    ParamSpec::range("damping", "Damping", 0.0, 1.0, 0.01, 0.0),
    ParamSpec::range_unit("theta1", "Theta 1", -180.0, 180.0, 1.0, 120.0, "°"),
    ParamSpec::range_unit("theta2", "Theta 2", -180.0, 180.0, 1.0, 0.0, "°"),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 600.0, 10.0, 240.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "chaotic", name: "Chaotic" },
    PresetSpec { id: "periodic_small", name: "Small Oscillation" },
    PresetSpec { id: "flip", name: "Full Flip" },
    PresetSpec { id: "high_energy", name: "High Energy" },
    PresetSpec { id: "near_separatrix", name: "Near Separatrix" },
];

pub struct DoublePendulumSim {
    width: u32, height: u32, seed: u64, preset: String,
    m1: f64, m2: f64, l1: f64, l2: f64, gravity: f64, damping: f64,
    theta1: f64, theta2: f64, w1: f64, w2: f64, trail_length: usize, time_scale: f64, steps: u64,
    trail: Vec<(f32, f32)>, energy0: f64, max_angle: f64,
}

impl DoublePendulumSim {
    pub const META: SimMeta = SimMeta {
        id: "double_pendulum", name: "Double Pendulum Chaos", category: "Mechanics",
        description: "Two coupled rigid rods and masses obeying exact Lagrangian equations: sensitive dependence, flips and a fading phase-space trail.",
        equation: "θ1'' = (−g(2m1+m2)sinθ1 − m2 g sin(θ1−2θ2) − 2sin(θ1−θ2)m2(θ2'^2 l2 + θ1'^2 l1 cos(θ1−θ2))) / (l1(2m1+m2−m2cos2(θ1−θ2)))",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, preset: "chaotic".into(), m1: 1.0, m2: 1.0, l1: 1.0, l2: 1.0, gravity: 9.81, damping: 0.0, theta1: 2.094, theta2: 0.0, w1: 0.0, w2: 0.0, trail_length: 240, time_scale: 1.0, steps: 0, trail: Vec::new(), energy0: 1.0, max_angle: 0.0 };
        s.reset(); s
    }
    fn accel(&self, th1: f64, th2: f64, w1: f64, w2: f64) -> (f64, f64) {
        let (m1, m2, l1, l2, g) = (self.m1, self.m2, self.l1, self.l2, self.gravity);
        let d = th1 - th2;
        let den = 2.0 * m1 + m2 - m2 * (2.0 * d).cos();
        let a1 = (-g * (2.0 * m1 + m2) * th1.sin() - m2 * g * (th1 - 2.0 * th2).sin()
            - 2.0 * d.sin() * m2 * (w2 * w2 * l2 + w1 * w1 * l1 * d.cos())) / (l1 * den);
        let a2 = (2.0 * d.sin() * (w1 * w1 * l1 * (m1 + m2) + g * (m1 + m2) * th1.cos()
            + w2 * w2 * l2 * m2 * d.cos())) / (l2 * den);
        (a1 - self.damping * w1, a2 - self.damping * w2)
    }
    fn energy(&self) -> f64 {
        let (m1, m2, l1, l2, g) = (self.m1, self.m2, self.l1, self.l2, self.gravity);
        let v1 = self.w1 * self.w1 * l1 * l1;
        let v2 = v1 + self.w2 * self.w2 * l2 * l2 + 2.0 * l1 * l2 * self.w1 * self.w2 * (self.theta1 - self.theta2).cos();
        let ke = 0.5 * m1 * v1 + 0.5 * m2 * v2;
        let pe = -(m1 + m2) * g * l1 * self.theta1.cos() - m2 * g * l2 * self.theta2.cos();
        ke + pe
    }
    fn tip(&self) -> (f32, f32) {
        let (x1, y1) = (self.l1 * self.theta1.sin(), self.l1 * self.theta1.cos());
        let (x2, y2) = (x1 + self.l2 * self.theta2.sin(), y1 + self.l2 * self.theta2.cos());
        (x2 as f32, y2 as f32)
    }
}

impl Simulation for DoublePendulumSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.theta1 = match self.preset.as_str() { "periodic_small" => 0.25, "flip" => 2.8, "high_energy" => 3.05, "near_separatrix" => 2.4, _ => 2.094 };
        self.theta2 = match self.preset.as_str() { "periodic_small" => -0.1, "flip" => 0.2, _ => 0.0 };
        self.w1 = 0.0; self.w2 = 0.0; self.steps = 0; self.trail.clear();
        self.energy0 = self.energy().abs().max(1e-6); self.max_angle = 0.0;
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale;
        if total <= 0.0 { return; }
        let h = (total / 8.0).min(0.01);
        for _ in 0..8 {
            let (a1, a2) = self.accel(self.theta1, self.theta2, self.w1, self.w2);
            let (w1h, w2h) = (self.w1 + 0.5 * h * a1, self.w2 + 0.5 * h * a2);
            let (th1h, th2h) = (self.theta1 + 0.5 * h * self.w1, self.theta2 + 0.5 * h * self.w2);
            let (b1, b2) = self.accel(th1h, th2h, w1h, w2h);
            self.theta1 += h * w1h; self.theta2 += h * w2h;
            self.w1 += h * b1; self.w2 += h * b2;
        }
        let (tx, ty) = self.tip();
        self.trail.push((tx, ty));
        if self.trail.len() > self.trail_length { self.trail.remove(0); }
        self.max_angle = self.max_angle.max(self.theta1.abs()).max(self.theta2.abs());
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        match key {
            "m1" => self.m1 = f.clamp(0.2, 5.0), "m2" => self.m2 = f.clamp(0.2, 5.0),
            "l1" => self.l1 = f.clamp(0.3, 2.0), "l2" => self.l2 = f.clamp(0.3, 2.0),
            "gravity" => self.gravity = f.clamp(0.0, 20.0), "damping" => self.damping = f.clamp(0.0, 1.0),
            "theta1" => { self.theta1 = f.to_radians(); self.reset(); } "theta2" => { self.theta2 = f.to_radians(); self.reset(); }
            "trail_length" => self.trail_length = (f.max(0.0) as usize).min(600),
            "time_scale" => self.time_scale = f.clamp(0.1, 3.0), "seed" => { self.seed = f.max(1.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "m1" => self.m1, "m2" => self.m2, "l1" => self.l1, "l2" => self.l2,
            "gravity" => self.gravity, "damping" => self.damping,
            "theta1" => self.theta1.to_degrees(), "theta2" => self.theta2.to_degrees(),
            "trail_length" => self.trail_length as f64, "time_scale" => self.time_scale, "seed" => self.seed as f64,
            _ => return None,
        }))
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "chaotic" | "periodic_small" | "flip" | "high_energy" | "near_separatrix" => id.to_string(), _ => "chaotic".into() };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, _x: f32, _y: f32, _buttons: u32) {
        if kind == PointerKind::Down { self.w1 += 1.5; self.w2 -= 1.0; }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("Energy".into(), format!("{:.3}", self.energy() / self.energy0)), ("Max Angle".into(), format!("{:.3}", self.max_angle)),
            ("Tip Speed".into(), format!("{:.3}", (self.w1 * self.l1).abs() + (self.w2 * self.l2).abs())), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Energy".into(), self.energy() / self.energy0)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.38);
        let scale = width.min(height) as f32 * 0.19 / (self.l1 + self.l2).max(0.5) as f32;
        let (x1, y1) = ((self.l1 * self.theta1.sin()) as f32, (self.l1 * self.theta1.cos()) as f32);
        let (x2, y2) = ((self.l1 * self.theta1.sin() + self.l2 * self.theta2.sin()) as f32,
            (self.l1 * self.theta1.cos() + self.l2 * self.theta2.cos()) as f32);
        for w in self.trail.windows(2) {
            dl.line(cx + w[0].0 * scale, cy + w[0].1 * scale, cx + w[1].0 * scale, cy + w[1].1 * scale, [0.55, 0.8, 0.95], 0.45);
        }
        dl.line(cx, cy, cx + x1 * scale, cy + y1 * scale, [0.82, 0.54, 0.27], 0.95);
        dl.line(cx + x1 * scale, cy + y1 * scale, cx + x2 * scale, cy + y2 * scale, [0.82, 0.54, 0.27], 0.95);
        dl.circle(cx, cy, 4.0, [0.8, 0.8, 0.8], 1.0);
        dl.circle(cx + x1 * scale, cy + y1 * scale, 6.0 + self.m1 as f32, [0.92, 0.75, 0.5], 1.0);
        dl.circle(cx + x2 * scale, cy + y2 * scale, 6.0 + self.m2 as f32, [0.95, 0.6, 0.35], 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_and_render_work() {
        let mut s = DoublePendulumSim::new(800, 600, 1);
        for p in ["chaotic", "periodic_small", "flip", "high_energy", "near_separatrix"] {
            s.apply_preset(p); for _ in 0..10 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default(); assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(dl.segments.iter().all(|v| v.is_finite()));
        }
    }
}
