//! Chua's circuit — double-scroll, periodic, and funnel attractors in 3D phase space.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("alpha", "Alpha", 5.0, 20.0, 0.1, 15.6),
    ParamSpec::range("beta", "Beta", 10.0, 40.0, 0.5, 28.0),
    ParamSpec::range("m0", "Slope m0", -2.0, -0.2, 0.05, -1.143),
    ParamSpec::range("m1", "Slope m1", -1.0, -0.01, 0.02, -0.714),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("trail_length", "Trail Length", 50.0, 2000.0, 50.0, 800.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "double_scroll", name: "Double Scroll" },
    PresetSpec { id: "single_scroll", name: "Single Scroll" },
    PresetSpec { id: "periodic", name: "Periodic Orbit" },
    PresetSpec { id: "funnel", name: "Funnel" },
    PresetSpec { id: "chaos_2", name: "Alternate Chaos" },
];

struct PresetCfg {
    alpha: f64,
    beta: f64,
    m0: f64,
    m1: f64,
    state: (f64, f64, f64),
}

fn preset_cfg(id: &str) -> PresetCfg {
    match id {
        "single_scroll" => PresetCfg { alpha: 10.5, beta: 14.87, m0: -1.27, m1: -0.68, state: (0.1, 0.0, 0.0) },
        "periodic" => PresetCfg { alpha: 12.0, beta: 20.0, m0: -1.0, m1: -0.5, state: (0.87, -2.28, -16.42) },
        "funnel" => PresetCfg { alpha: 15.6, beta: 36.0, m0: -1.143, m1: -0.714, state: (0.1, 0.0, 0.0) },
        "chaos_2" => PresetCfg { alpha: 14.0, beta: 24.0, m0: -1.2, m1: -0.6, state: (0.1, 0.0, 0.0) },
        _ => PresetCfg { alpha: 15.6, beta: 28.0, m0: -1.143, m1: -0.714, state: (0.1, 0.0, 0.0) },
    }
}

pub struct ChuaCircuitSim {
    width: u32,
    height: u32,
    seed: u64,
    preset: String,
    alpha: f64,
    beta: f64,
    m0: f64,
    m1: f64,
    x: f64,
    y: f64,
    z: f64,
    time_scale: f64,
    trail_length: usize,
    steps: u64,
    trail: Vec<(f32, f32, f32)>,
    angle: f32,
}

impl ChuaCircuitSim {
    pub const META: SimMeta = SimMeta {
        id: "chua_circuit",
        name: "Chua's Circuit",
        category: "Chaos",
        description: "Autonomous chaotic circuit with a piecewise-linear Chua diode producing the iconic double-scroll attractor in 3D phase space.",
        equation: "x' = α(y − x − f(x)),  y' = x − y + z,  z' = −βy,  f(x) = m1 x + ½(m0 − m1)(|x+1| − |x−1|)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width,
            height,
            seed,
            preset: "double_scroll".into(),
            alpha: 15.6,
            beta: 28.0,
            m0: -1.143,
            m1: -0.714,
            x: 0.1,
            y: 0.0,
            z: 0.0,
            time_scale: 1.0,
            trail_length: 800,
            steps: 0,
            trail: Vec::new(),
            angle: 0.5,
        };
        s.reset();
        s
    }

    fn deriv(&self, x: f64, y: f64, z: f64) -> (f64, f64, f64) {
        let fx = self.m1 * x + 0.5 * (self.m0 - self.m1) * ((x + 1.0).abs() - (x - 1.0).abs());
        (self.alpha * (y - x - fx), x - y + z, -self.beta * y)
    }

    fn rk4(&mut self, h: f64) {
        let (k1x, k1y, k1z) = self.deriv(self.x, self.y, self.z);
        let (k2x, k2y, k2z) = self.deriv(self.x + 0.5 * h * k1x, self.y + 0.5 * h * k1y, self.z + 0.5 * h * k1z);
        let (k3x, k3y, k3z) = self.deriv(self.x + 0.5 * h * k2x, self.y + 0.5 * h * k2y, self.z + 0.5 * h * k2z);
        let (k4x, k4y, k4z) = self.deriv(self.x + h * k3x, self.y + h * k3y, self.z + h * k3z);
        self.x = (self.x + h * (k1x + 2.0 * k2x + 2.0 * k3x + k4x) / 6.0).clamp(-20.0, 20.0);
        self.y = (self.y + h * (k1y + 2.0 * k2y + 2.0 * k3y + k4y) / 6.0).clamp(-20.0, 20.0);
        self.z = (self.z + h * (k1z + 2.0 * k2z + 2.0 * k3z + k4z) / 6.0).clamp(-20.0, 20.0);
    }
}

impl Simulation for ChuaCircuitSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }

    fn reset(&mut self) {
        let cfg = preset_cfg(&self.preset);
        self.alpha = cfg.alpha;
        self.beta = cfg.beta;
        self.m0 = cfg.m0;
        self.m1 = cfg.m1;
        self.x = cfg.state.0;
        self.y = cfg.state.1;
        self.z = cfg.state.2;
        self.steps = 0;
        self.angle = 0.5;
        self.trail.clear();
        self.trail.push((self.x as f32, self.y as f32, self.z as f32));
    }

    fn step(&mut self, dt: f32) {
        let total = ((dt as f64) * self.time_scale * 3.0).clamp(0.0, 0.5);
        if total <= 0.0 { return; }
        let n = ((total / 0.005).ceil() as usize).max(1);
        let h = total / n as f64;
        for _ in 0..n { self.rk4(h); }
        self.trail.push((self.x as f32, self.y as f32, self.z as f32));
        if self.trail.len() > self.trail_length {
            let drop = self.trail.len() - self.trail_length;
            self.trail.drain(0..drop);
        }
        self.angle = (self.angle + 0.004) % std::f32::consts::TAU;
        self.steps += 1;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        let mut dynamics_changed = false;
        match key {
            "alpha" => { self.alpha = f.clamp(5.0, 20.0); dynamics_changed = true; }
            "beta" => { self.beta = f.clamp(10.0, 40.0); dynamics_changed = true; }
            "m0" => { self.m0 = f.clamp(-2.0, -0.2); dynamics_changed = true; }
            "m1" => { self.m1 = f.clamp(-1.0, -0.01); dynamics_changed = true; }
            "time_scale" => self.time_scale = f.clamp(0.1, 3.0),
            "trail_length" => self.trail_length = (f.max(50.0) as usize).min(2000),
            "seed" => self.seed = f.max(1.0) as u64,
            _ => {}
        }
        if dynamics_changed {
            self.trail.clear();
            self.trail.push((self.x as f32, self.y as f32, self.z as f32));
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "alpha" => self.alpha,
            "beta" => self.beta,
            "m0" => self.m0,
            "m1" => self.m1,
            "time_scale" => self.time_scale,
            "trail_length" => self.trail_length as f64,
            "seed" => self.seed as f64,
            _ => return None,
        }))
    }

    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "double_scroll" | "single_scroll" | "periodic" | "funnel" | "chaos_2" => id.to_string(),
            _ => "double_scroll".into(),
        };
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let active = kind == PointerKind::Down || (kind == PointerKind::Move && buttons > 0);
        if !active { return; }
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        let nx = ((x - w * 0.5) / w) as f64;
        let ny = ((y - h * 0.5) / h) as f64;
        let k = if kind == PointerKind::Down { 1.0 } else { 0.2 };
        self.x = (self.x + nx * 2.0 * k).clamp(-20.0, 20.0);
        self.y = (self.y - ny * 1.5 * k).clamp(-20.0, 20.0);
        self.z = (self.z + (nx - ny) * 2.0 * k).clamp(-20.0, 20.0);
        if kind == PointerKind::Down {
            self.trail.clear();
            self.trail.push((self.x as f32, self.y as f32, self.z as f32));
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let (dx, dy, dz) = self.deriv(self.x, self.y, self.z);
        let speed = (dx * dx + dy * dy + dz * dz).sqrt();
        vec![
            ("x".into(), format!("{:.3}", self.x)),
            ("y".into(), format!("{:.3}", self.y)),
            ("z".into(), format!("{:.3}", self.z)),
            ("Speed".into(), format!("{:.3}", speed)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("x".into(), self.x)) }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width as f32, height as f32);
        let (cx, cy) = (w * 0.5, h * 0.5);
        let extent = if self.preset == "periodic" { 22.0 } else { 4.8 };
        let sc = (w.min(h) * 0.36) / extent;
        let (ca, sa) = (self.angle.cos(), self.angle.sin());
        let (cp, sp) = (0.55f32.cos(), 0.55f32.sin());
        let proj = |x: f32, y: f32, z: f32| -> (f32, f32) {
            let xr = x * ca + z * sa;
            let zr = -x * sa + z * ca;
            let yr = y * cp - zr * sp;
            (cx + xr * sc, cy - yr * sc)
        };
        let speed_color = |spd: f32| -> [f32; 3] {
            let t = (spd / 0.45).clamp(0.0, 1.0);
            if t < 0.5 {
                let u = t * 2.0;
                [0.18 + 0.77 * u, 0.35 + 0.22 * u, 0.80 - 0.58 * u]
            } else {
                let u = (t - 0.5) * 2.0;
                [0.95 + 0.05 * u, 0.57 + 0.38 * u, 0.22 + 0.48 * u]
            }
        };
        let n = self.trail.len();
        let denom = n.saturating_sub(1).max(1) as f32;
        for (i, seg) in self.trail.windows(2).enumerate() {
            let a = proj(seg[0].0, seg[0].1, seg[0].2);
            let b = proj(seg[1].0, seg[1].1, seg[1].2);
            let (dx, dy, dz) = (seg[1].0 - seg[0].0, seg[1].1 - seg[0].1, seg[1].2 - seg[0].2);
            let spd = (dx * dx + dy * dy + dz * dz).sqrt();
            let fade = 0.10 + 0.82 * (i as f32 / denom);
            dl.line(a.0, a.1, b.0, b.1, speed_color(spd), fade);
        }

        let size = (w.min(h) * 0.26).clamp(96.0, 170.0);
        let (ix, iy) = (w - size - 16.0, 16.0);
        let (icx, icy) = (ix + size * 0.5, iy + size * 0.5);
        let (xe, ye) = match self.preset.as_str() {
            "periodic" => (8.5f32, 5.0f32),
            "funnel" => (2.5, 0.8),
            _ => (3.2, 1.2),
        };
        let (sx, sy) = (size * 0.42 / xe, size * 0.42 / ye);
        let inset = |x: f32, y: f32| -> (f32, f32) { (icx + x * sx, icy - y * sy) };
        let frame = [0.42, 0.48, 0.55];
        dl.line(ix, iy, ix + size, iy, frame, 0.35);
        dl.line(ix + size, iy, ix + size, iy + size, frame, 0.35);
        dl.line(ix + size, iy + size, ix, iy + size, frame, 0.35);
        dl.line(ix, iy + size, ix, iy, frame, 0.35);
        for (i, seg) in self.trail.windows(2).enumerate() {
            let a = inset(seg[0].0, seg[0].1);
            let b = inset(seg[1].0, seg[1].1);
            let (dx, dy) = (seg[1].0 - seg[0].0, seg[1].1 - seg[0].1);
            let spd = (dx * dx + dy * dy).sqrt();
            let fade = 0.12 + 0.58 * (i as f32 / denom);
            dl.line(a.0, a.1, b.0, b.1, speed_color(spd), fade);
        }

        let cur = proj(self.x as f32, self.y as f32, self.z as f32);
        dl.circle(cur.0, cur.1, 4.5, [1.0, 0.92, 0.65], 1.0);
        let cur2 = inset(self.x as f32, self.y as f32);
        dl.circle(cur2.0, cur2.1, 2.2, [1.0, 0.92, 0.65], 0.95);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double_scroll_visits_both_scrolls() {
        let mut s = ChuaCircuitSim::new(800, 600, 1);
        s.apply_preset("double_scroll");
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for _ in 0..600 {
            s.step(1.0 / 60.0);
            assert!(s.x.is_finite() && s.y.is_finite() && s.z.is_finite());
            assert!(s.x.abs() <= 20.0 && s.y.abs() <= 20.0 && s.z.abs() <= 20.0);
            lo = lo.min(s.x);
            hi = hi.max(s.x);
        }
        assert!(lo < -1.0, "expected negative scroll visit, min x = {lo}");
        assert!(hi > 1.0, "expected positive scroll visit, max x = {hi}");
    }

    #[test]
    fn periodic_returns_near_start() {
        let mut s = ChuaCircuitSim::new(800, 600, 1);
        s.apply_preset("periodic");
        let start = (s.x, s.y, s.z);
        let mut best = f64::INFINITY;
        for i in 0..600 {
            s.step(1.0 / 60.0);
            assert!(s.x.is_finite() && s.y.is_finite() && s.z.is_finite());
            assert!(s.x.abs() <= 20.0 && s.y.abs() <= 20.0 && s.z.abs() <= 20.0);
            if i >= 20 {
                let dx = s.x - start.0;
                let dy = s.y - start.1;
                let dz = s.z - start.2;
                best = best.min((dx * dx + dy * dy + dz * dz).sqrt());
            }
        }
        assert!(best < 0.25, "periodic orbit should return near start, best = {best}");
    }

    #[test]
    fn render_and_presets_finite() {
        let mut s = ChuaCircuitSim::new(800, 600, 1);
        for p in ["double_scroll", "single_scroll", "periodic", "funnel", "chaos_2"] {
            s.apply_preset(p);
            for _ in 0..120 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.segments.is_empty());
            assert!(!dl.circles.is_empty());
            assert!(dl.segments.iter().all(|v| v.is_finite()));
            assert!(dl.circles.iter().all(|v| v.is_finite()));
        }
    }
}
