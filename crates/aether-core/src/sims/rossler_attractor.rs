//! Rössler attractor — RK4 chaotic flow with rotating 3D trail and x-y inset.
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
const LIMIT: f64 = 58.0;

pub struct RosslerAttractorSim {
    width: u32, height: u32, seed: u64, preset: String,
    a: f64, b: f64, c: f64, x: f64, y: f64, z: f64, speed: f64,
    time_scale: f64, trail_length: usize, steps: u64,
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
        let mut s = Self {
            width, height, seed, preset: "classic".into(), a: 0.2, b: 0.2, c: 5.7,
            x: 0.0, y: 0.0, z: 0.0, speed: 0.0, time_scale: 1.0, trail_length: 900,
            steps: 0, trail: Vec::new(), angle: 0.5,
        };
        s.reset();
        s
    }
    fn deriv(&self, x: f64, y: f64, z: f64) -> (f64, f64, f64) {
        (-y - z, x + self.a * y, self.b + z * (x - self.c))
    }
    fn init_state(&mut self) {
        let (ix, iy, iz) = match self.preset.as_str() {
            "funnel" | "möbius" => (1.0, 1.0, 1.0),
            _ => (2.0, 2.0, 2.0),
        };
        let j = ((self.seed % 1000) as f64 / 1000.0 - 0.5) * 0.02;
        self.x = ix + j;
        self.y = iy - 0.5 * j;
        self.z = iz;
        self.speed = 0.0;
        self.trail.clear();
        self.trail.push((self.x as f32, self.y as f32, self.z as f32));
    }
}

impl Simulation for RosslerAttractorSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) { self.steps = 0; self.init_state(); }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 3.0;
        if total <= 0.0 || !total.is_finite() { return; }
        let h = (total / 12.0).min(0.008);
        let (ox, oy, oz) = (self.x, self.y, self.z);
        for _ in 0..12 {
            let (k1x, k1y, k1z) = self.deriv(self.x, self.y, self.z);
            let (k2x, k2y, k2z) = self.deriv(self.x + 0.5 * h * k1x, self.y + 0.5 * h * k1y, self.z + 0.5 * h * k1z);
            let (k3x, k3y, k3z) = self.deriv(self.x + 0.5 * h * k2x, self.y + 0.5 * h * k2y, self.z + 0.5 * h * k2z);
            let (k4x, k4y, k4z) = self.deriv(self.x + h * k3x, self.y + h * k3y, self.z + h * k3z);
            self.x = (self.x + h * (k1x + 2.0 * k2x + 2.0 * k3x + k4x) / 6.0).clamp(-LIMIT, LIMIT);
            self.y = (self.y + h * (k1y + 2.0 * k2y + 2.0 * k3y + k4y) / 6.0).clamp(-LIMIT, LIMIT);
            self.z = (self.z + h * (k1z + 2.0 * k2z + 2.0 * k3z + k4z) / 6.0).clamp(-LIMIT, LIMIT);
        }
        let adv = h * 12.0;
        let dist = ((self.x - ox).powi(2) + (self.y - oy).powi(2) + (self.z - oz).powi(2)).sqrt();
        self.speed = if adv > 0.0 { dist / adv } else { 0.0 };
        self.trail.push((self.x as f32, self.y as f32, self.z as f32));
        if self.trail.len() > self.trail_length {
            let excess = self.trail.len() - self.trail_length;
            self.trail.drain(..excess);
        }
        self.angle = (self.angle + 0.002) % std::f32::consts::TAU;
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        match key {
            "a" => self.a = f.clamp(0.05, 0.4),
            "b" => self.b = f.clamp(0.05, 1.0),
            "c" => self.c = f.clamp(1.0, 12.0),
            "time_scale" => self.time_scale = f.clamp(0.1, 3.0),
            "trail_length" => self.trail_length = (f.max(50.0) as usize).min(2000),
            "seed" => self.seed = f.max(1.0) as u64,
            _ => {}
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
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind == PointerKind::Down || (kind == PointerKind::Move && buttons != 0) {
            let nx = (x / self.width.max(1) as f32 - 0.5) * 3.0;
            let ny = (0.5 - y / self.height.max(1) as f32) * 3.0;
            self.x = (self.x + nx as f64).clamp(-LIMIT, LIMIT);
            self.y = (self.y + ny as f64).clamp(-LIMIT, LIMIT);
            self.z = (self.z + 1.5).clamp(-LIMIT, LIMIT);
            self.trail.clear();
            self.trail.push((self.x as f32, self.y as f32, self.z as f32));
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("x".into(), format!("{:.3}", self.x)),
            ("y".into(), format!("{:.3}", self.y)),
            ("z".into(), format!("{:.3}", self.z)),
            ("Speed".into(), format!("{:.3}", self.speed)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("z".into(), self.z)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let w = width as f32;
        let h = height as f32;
        let (mut min_x, mut max_x, mut min_y, mut max_y, mut min_z, mut max_z) =
            (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
        for &(x, y, z) in &self.trail {
            min_x = min_x.min(x); max_x = max_x.max(x);
            min_y = min_y.min(y); max_y = max_y.max(y);
            min_z = min_z.min(z); max_z = max_z.max(z);
        }
        let cx = 0.5 * (min_x + max_x);
        let cy = 0.5 * (min_y + max_y);
        let cz = 0.5 * (min_z + max_z);
        let mx = min_x.abs().max(max_x.abs()).max(1e-3);
        let my = min_y.abs().max(max_y.abs()).max(1e-3);
        let mz = min_z.abs().max(max_z.abs()).max(1e-3);
        let m = mx.max(my).max(mz).max(1.0);
        let scale = w.min(h) * 0.40 / m;
        let (ca, sa) = (self.angle.cos(), self.angle.sin());
        let proj = |x: f32, y: f32, z: f32| -> (f32, f32) {
            let dx = x - cx; let dy = y - cy; let dz = z - cz;
            let rx = dx * ca - dy * sa;
            let ry = dx * sa + dy * ca;
            (w * 0.5 + rx * scale, h * 0.5 + (ry * 0.35 - dz * 0.85) * scale)
        };
        let n = self.trail.len();
        for i in 0..n.saturating_sub(1) {
            let t = (i as f32 + 1.0) / n as f32;
            let a = proj(self.trail[i].0, self.trail[i].1, self.trail[i].2);
            let b = proj(self.trail[i + 1].0, self.trail[i + 1].1, self.trail[i + 1].2);
            dl.line(a.0, a.1, b.0, b.1, [0.30 + 0.60 * t, 0.20 + 0.45 * t, 0.10 + 0.28 * t], 0.12 + 0.88 * t);
        }
        let p = proj(self.x as f32, self.y as f32, self.z as f32);
        dl.circle(p.0, p.1, 4.0, [1.0, 0.88, 0.62], 1.0);

        let s = w.min(h) * 0.26;
        let pad = 14.0;
        let (ix, iy) = (w - s - pad, h - s - pad);
        let (icx, icy) = (ix + 0.5 * s, iy + 0.5 * s);
        let isc = s * 0.42 / mx.max(my).max(1.0);
        let pxy = |x: f32, y: f32| -> (f32, f32) { (icx + (x - cx) * isc, icy - (y - cy) * isc) };
        let edge = [0.24, 0.30, 0.36];
        dl.line(ix, iy, ix + s, iy, edge, 0.7);
        dl.line(ix + s, iy, ix + s, iy + s, edge, 0.7);
        dl.line(ix + s, iy + s, ix, iy + s, edge, 0.7);
        dl.line(ix, iy + s, ix, iy, edge, 0.7);
        for i in 0..n.saturating_sub(1) {
            let t = (i as f32 + 1.0) / n as f32;
            let a = pxy(self.trail[i].0, self.trail[i].1);
            let b = pxy(self.trail[i + 1].0, self.trail[i + 1].1);
            dl.line(a.0, a.1, b.0, b.1, [0.25 + 0.45 * t, 0.35 + 0.35 * t, 0.50 + 0.20 * t], 0.20 + 0.65 * t);
        }
        let q = pxy(self.x as f32, self.y as f32);
        dl.circle(q.0, q.1, 3.0, [1.0, 0.88, 0.62], 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_chaotic_bounded() {
        let mut s = RosslerAttractorSim::new(800, 600, 1);
        s.apply_preset("classic");
        let mut max_z = 0.0_f64;
        for _ in 0..400 {
            s.step(1.0 / 60.0);
            assert!(s.x.is_finite() && s.y.is_finite() && s.z.is_finite());
            max_z = max_z.max(s.z.abs());
        }
        assert!(max_z > 1.0, "classic should spike in z, got {max_z}");
        assert!(max_z < 60.0, "classic z should stay bounded, got {max_z}");
        assert!(s.x.abs() < 60.0 && s.y.abs() < 60.0);
        assert_eq!(s.steps, 400);
    }

    #[test]
    fn presets_bounded_growth() {
        let mut s = RosslerAttractorSim::new(800, 600, 7);
        for p in ["classic", "period_doubling", "funnel", "möbius", "sparse"] {
            s.apply_preset(p);
            let (mut peak, mut energy0) = (0.0_f64, None::<f64>);
            for i in 0..400 {
                s.step(1.0 / 60.0);
                assert!(s.x.is_finite() && s.y.is_finite() && s.z.is_finite(), "{p} non-finite");
                let e = s.x * s.x + s.y * s.y + s.z * s.z;
                assert!(e.is_finite());
                if i == 0 { energy0 = Some(e); }
                peak = peak.max(s.x.abs()).max(s.y.abs()).max(s.z.abs());
            }
            assert!(peak < 60.0, "{p} blew up to {peak}");
            assert!(energy0.is_some());
            assert!(s.speed.is_finite() && s.speed >= 0.0);
        }
    }

    #[test]
    fn render_and_pointer() {
        let mut s = RosslerAttractorSim::new(800, 600, 1);
        for _ in 0..20 { s.step(1.0 / 60.0); }
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert!(dl.segments.len() >= 8);
        assert!(dl.segments.iter().all(|v| v.is_finite()));
        assert!(dl.circles.iter().all(|v| v.is_finite()));
        assert!(dl.circles.len() >= 7);
        let (x0, y0, z0) = (s.x, s.y, s.z);
        s.pointer(PointerKind::Down, 600.0, 150.0, 1);
        assert!((s.x - x0).abs() > 1e-6 || (s.y - y0).abs() > 1e-6 || (s.z - z0).abs() > 1e-6);
        assert!(s.metrics().iter().any(|(k, _)| k == "Speed"));
        assert_eq!(s.primary_metric().map(|(k, _)| k), Some("z".to_string()));
    }
}
