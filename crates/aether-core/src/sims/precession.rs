use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use std::f64::consts::PI;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("gr_strength", "GR Strength", 0.0, 0.2, 0.001, 0.02), ParamSpec::range("eccentricity", "Eccentricity", 0.0, 0.9, 0.01, 0.2056),
    ParamSpec::range("semi_major", "Semi-major Axis", 0.5, 2.5, 0.05, 1.0), ParamSpec::range("mass", "Central Mass", 0.5, 3.0, 0.05, 1.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 5.0, 0.05, 1.0), ParamSpec::range("trail_length", "Trail Length", 100.0, 4000.0, 50.0, 1500.0),
    ParamSpec::range("seed", "Seed", 1.0, 999.0, 1.0, 1.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "mercury", name: "Mercury" }, PresetSpec { id: "s2_star", name: "S2 Star" }, PresetSpec { id: "binary_pulsar", name: "Binary Pulsar" },
    PresetSpec { id: "eccentric_comet", name: "Eccentric Comet" }, PresetSpec { id: "newtonian_control", name: "Newtonian Control" },
];

fn wrap(a: f64) -> f64 { let t = a % (2.0 * PI); if t > PI { t - 2.0 * PI } else if t < -PI { t + 2.0 * PI } else { t } }

pub struct PrecessionSim {
    width: u32, height: u32, seed: f64, gr: f64, ecc: f64, a: f64, mass: f64, ts: f64, trail_len: usize,
    st: [f64; 4], trail: Vec<[f64; 2]>, perihelia: Vec<[f64; 2]>,
    prev_peri: Option<f64>, prev_rv: f64, prev_angle: f64, theta: f64,
    advance: f64, period: f64, sim_time: f64, last_peri_time: f64, steps: u64,
}

impl PrecessionSim {
    pub const META: SimMeta = SimMeta {
        id: "precession", name: "Orbital Precession", category: "Gravity",
        description: "Relativistic perihelion advance: a rosette orbit under a 1/r^4 GR correction (Mercury / S2 star).",
        equation: "a = -GM r/r³ - g·GM·h² r/r⁵", controls: CONTROLS, presets: PRESETS, default_colormap: "inferno",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed: (seed % 999 + 1) as f64, gr: 0.02, ecc: 0.2056, a: 1.0, mass: 1.0, ts: 1.0, trail_len: 1500,
            st: [0.0; 4], trail: Vec::new(), perihelia: Vec::new(), prev_peri: None, prev_rv: 0.0, prev_angle: 0.0, theta: 0.0,
            advance: 0.0, period: 1.0, sim_time: 0.0, last_peri_time: 0.0, steps: 0,
        };
        s.reset_orbit(); s
    }

    fn reset_orbit(&mut self) {
        let rp = (self.a * (1.0 - self.ecc)).max(0.05);
        let vp = (self.mass * (1.0 + self.ecc) / rp).sqrt();
        self.st = [rp, 0.0, 0.0, vp];
        self.trail.clear(); self.trail.push([rp, 0.0]); self.perihelia.clear();
        self.prev_peri = None; self.prev_rv = 0.0; self.prev_angle = 0.0; self.theta = 0.0;
        self.advance = 0.0; self.sim_time = 0.0; self.last_peri_time = 0.0; self.steps = 0;
        self.period = 2.0 * PI * (self.a.powi(3) / self.mass).sqrt();
    }

    fn deriv(&self, s: [f64; 4]) -> [f64; 4] {
        let (x, y, vx, vy) = (s[0], s[1], s[2], s[3]);
        let r2 = x * x + y * y; let r = r2.sqrt().max(1e-6);
        let h = x * vy - y * vx;
        let k = -self.mass / (r2 * r) - self.gr * self.mass * h * h / (r2 * r2 * r);
        [vx, vy, k * x, k * y]
    }

    fn rk4(&self, s: [f64; 4], dt: f64) -> [f64; 4] {
        let add = |a: [f64; 4], b: [f64; 4], h: f64| [a[0] + b[0] * h, a[1] + b[1] * h, a[2] + b[2] * h, a[3] + b[3] * h];
        let k1 = self.deriv(s); let k2 = self.deriv(add(s, k1, dt * 0.5));
        let k3 = self.deriv(add(s, k2, dt * 0.5)); let k4 = self.deriv(add(s, k3, dt));
        let mut o = [0.0; 4];
        for i in 0..4 { o[i] = s[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]); }
        o
    }

    fn eccentricity(&self) -> f64 {
        let [x, y, vx, vy] = self.st; let r = (x * x + y * y).sqrt().max(1e-9);
        let h = x * vy - y * vx;
        let (ex, ey) = (vy * h / self.mass - x / r, -vx * h / self.mass - y / r);
        (ex * ex + ey * ey).sqrt()
    }

    fn energy(&self) -> f64 {
        let [x, y, vx, vy] = self.st;
        0.5 * (vx * vx + vy * vy) - self.mass / (x * x + y * y).sqrt().max(1e-9)
    }

    fn scale(&self) -> f64 { 0.42 * self.width.min(self.height) as f64 / (self.a * (1.0 + self.ecc)).max(0.6) }

    fn to_screen(&self, p: [f64; 2]) -> (f32, f32) {
        let sc = self.scale();
        ((self.width as f64 * 0.5 + p[0] * sc) as f32, (self.height as f64 * 0.5 - p[1] * sc) as f32)
    }
}

impl Simulation for PrecessionSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, w: u32, h: u32) { self.width = w.max(64); self.height = h.max(64); }
    fn reset(&mut self) { self.reset_orbit(); }

    fn step(&mut self, dt: f32) {
        let h = (dt as f64) * 3.0 * self.ts / 8.0;
        for _ in 0..8 {
            self.st = self.rk4(self.st, h);
            self.sim_time += h; self.steps += 1;
            let [x, y, vx, vy] = self.st;
            let ang = y.atan2(x); let dth = wrap(ang - self.prev_angle); let rv = x * vx + y * vy;
            if self.prev_rv < 0.0 && rv >= 0.0 {
                let frac = (-self.prev_rv / (rv - self.prev_rv)).clamp(0.0, 1.0);
                let th = self.theta + frac * dth; let t_cross = self.sim_time - h + frac * h;
                if let Some(prev) = self.prev_peri { self.advance += wrap(th - prev); self.period = (t_cross - self.last_peri_time).max(1e-6); }
                self.prev_peri = Some(th); self.last_peri_time = t_cross; self.perihelia.push([x, y]);
                if self.perihelia.len() > 24 { self.perihelia.remove(0); }
            }
            self.theta += dth; self.prev_angle = ang; self.prev_rv = rv;
        }
        self.trail.push([self.st[0], self.st[1]]);
        if self.trail.len() > self.trail_len { self.trail.remove(0); }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let Some(v) = value.as_f64() else { return; };
        match key {
            "gr_strength" => self.gr = v.clamp(0.0, 0.2), "time_scale" => self.ts = v.clamp(0.1, 5.0), "seed" => self.seed = v.clamp(1.0, 999.0),
            "eccentricity" => { self.ecc = v.clamp(0.0, 0.9); self.reset_orbit(); }, "semi_major" => { self.a = v.clamp(0.5, 2.5); self.reset_orbit(); },
            "mass" => { self.mass = v.clamp(0.5, 3.0); self.reset_orbit(); },
            "trail_length" => { self.trail_len = v.clamp(100.0, 4000.0) as usize; let n = self.trail.len().saturating_sub(self.trail_len); self.trail.drain(..n); }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "gr_strength" => self.gr, "eccentricity" => self.ecc, "semi_major" => self.a, "mass" => self.mass,
            "time_scale" => self.ts, "trail_length" => self.trail_len as f64, "seed" => self.seed, _ => return None,
        }))
    }

    fn apply_preset(&mut self, id: &str) {
        let (gr, ecc, a, mass, ts) = match id {
            "mercury" => (0.015, 0.2056, 1.0, 1.0, 1.0), "s2_star" => (0.008, 0.884, 1.0, 1.0, 1.4),
            "binary_pulsar" => (0.012, 0.617, 0.9, 1.3, 1.1), "eccentric_comet" => (0.01, 0.8, 1.3, 1.0, 0.8),
            "newtonian_control" => (0.0, 0.5, 1.0, 1.0, 1.0), _ => return,
        };
        self.gr = gr; self.ecc = ecc; self.a = a; self.mass = mass; self.ts = ts; self.reset_orbit();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let sc = self.scale();
        let (dx, dy) = ((x as f64 - self.width as f64 * 0.5) / sc - self.st[0], (self.height as f64 * 0.5 - y as f64) / sc - self.st[1]);
        let len = (dx * dx + dy * dy).sqrt();
        if len > 1e-6 { let k = (0.35 * len).min(0.4) / len; self.st[2] += dx * k; self.st[3] += dy * k; }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Perihelion Advance".into(), format!("{:.3}°", self.advance.to_degrees())), ("Orbital Period".into(), format!("{:.3}", self.period)),
            ("Eccentricity".into(), format!("{:.4}", self.eccentricity())), ("Energy".into(), format!("{:.4}", self.energy())),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Perihelion Advance".into(), self.advance.to_degrees())) }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        self.width = width; self.height = height;
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        dl.circle(cx, cy, 15.0, [1.0, 0.62, 0.18], 0.18); dl.circle(cx, cy, 7.0, [1.0, 0.85, 0.45], 1.0);
        let n = self.trail.len();
        for i in 1..n {
            let (x1, y1) = self.to_screen(self.trail[i - 1]); let (x2, y2) = self.to_screen(self.trail[i]);
            let t = i as f32 / n as f32;
            dl.line(x1, y1, x2, y2, [0.25 + 0.35 * t, 0.55 + 0.35 * t, 1.0 - 0.25 * t], 0.1 + 0.75 * t);
        }
        let np = self.perihelia.len().max(1);
        for (i, &p) in self.perihelia.iter().enumerate() {
            let (sx, sy) = self.to_screen(p); let t = (i + 1) as f32 / np as f32;
            dl.line(cx, cy, sx, sy, [1.0, 0.4, 0.25], 0.1 + 0.22 * t); dl.circle(sx, sy, 3.5, [1.0, 0.45, 0.25], 0.35 + 0.6 * t);
        }
        let (bx, by) = self.to_screen([self.st[0], self.st[1]]);
        dl.circle(bx, by, 8.0, [0.5, 0.85, 1.0], 0.22); dl.circle(bx, by, 4.0, [0.9, 0.97, 1.0], 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(s: &mut PrecessionSim, n: usize) { for _ in 0..n { s.step(1.0 / 60.0); } }
    #[test]
    fn newtonian_orbit_stays_closed() {
        let mut s = PrecessionSim::new(640, 480, 1);
        s.set_param("gr_strength", ParamValue::Float(0.0)); s.set_param("eccentricity", ParamValue::Float(0.4));
        run(&mut s, 700);
        assert!(s.advance.abs() < 0.01, "advance {}", s.advance);
        assert!((s.eccentricity() - 0.4).abs() < 0.02 && s.perihelia.len() >= 2);
    }
    #[test]
    fn gr_correction_advances_perihelion() {
        let mut s = PrecessionSim::new(640, 480, 1);
        s.set_param("gr_strength", ParamValue::Float(0.05)); s.set_param("eccentricity", ParamValue::Float(0.3));
        run(&mut s, 900);
        assert!(s.advance > 0.05 && s.perihelia.len() >= 2, "advance {}", s.advance);
    }
    #[test]
    fn render_and_presets() {
        let mut s = PrecessionSim::new(800, 600, 42);
        for p in PRESETS {
            s.apply_preset(p.id); run(&mut s, 200);
            assert!(s.st.iter().all(|v| v.is_finite()) && !s.metrics().is_empty());
        }
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600) && !dl.segments.is_empty() && !dl.circles.is_empty());
        assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
    }
}
