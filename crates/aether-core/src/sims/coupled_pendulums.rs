//! Coupled pendulum chain — velocity-Verlet lattice with nearest-neighbour spring coupling.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const MODE_OPTS: &[SelectOption] = &[
    SelectOption { value: "fundamental", label: "Fundamental Mode" }, SelectOption { value: "second", label: "Second Mode" },
    SelectOption { value: "beat", label: "Beat" }, SelectOption { value: "localized", label: "Localized Wavepacket" }, SelectOption { value: "random", label: "Random" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("count", "Pendulum Count", 8.0, 48.0, 1.0, 24.0),
    ParamSpec::range("coupling", "Coupling κ", 0.0, 1.0, 0.02, 0.2),
    ParamSpec::range("gravity", "Gravity", 1.0, 15.0, 0.5, 9.81),
    ParamSpec::range("damping", "Damping", 0.0, 0.3, 0.005, 0.01),
    ParamSpec::range_unit("amplitude", "Initial Amplitude", 1.0, 60.0, 1.0, 15.0, "°"),
    ParamSpec::select("initial_mode", "Initial Mode", "beat", MODE_OPTS),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "fundamental", name: "Fundamental Mode" }, PresetSpec { id: "second", name: "Second Mode" },
    PresetSpec { id: "beat", name: "Energy Beat" }, PresetSpec { id: "localized", name: "Localized Wavepacket" }, PresetSpec { id: "random", name: "Random Phases" },
];
const MAX_N: usize = 48;

pub struct CoupledPendulumsSim {
    width: u32, height: u32, seed: u64, rng_state: u64, preset: String, initial_mode: String,
    n: usize, coupling: f64, gravity: f64, damping: f64, amplitude_deg: f64, time_scale: f64, steps: u64,
    theta: [f64; MAX_N], omega: [f64; MAX_N], acc: [f64; MAX_N],
}

impl CoupledPendulumsSim {
    pub const META: SimMeta = SimMeta {
        id: "coupled_pendulums", name: "Coupled Pendulum Chain", category: "Mechanics",
        description: "Chain of pendulums linked by weak springs: normal modes, beating energy transfer and dispersive wavepackets along the lattice.",
        equation: "θ_i'' = −(g/L) sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γ θ_i'",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, rng_state: seed.max(1), preset: "beat".into(), initial_mode: "beat".into(),
            n: 24, coupling: 0.2, gravity: 9.81, damping: 0.01, amplitude_deg: 15.0, time_scale: 1.0, steps: 0,
            theta: [0.0; MAX_N], omega: [0.0; MAX_N], acc: [0.0; MAX_N],
        };
        s.reset(); s
    }
    fn rnd(&mut self) -> f64 {
        self.rng_state = self.rng_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.rng_state >> 11) as f64) / ((1u64 << 53) as f64)
    }
    /// θ_i'' = −g sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γ θ_i' (open chain: missing neighbours = self).
    fn accel_at(&self, i: usize) -> f64 {
        let t = self.theta[i];
        let left = if i > 0 { self.theta[i - 1] } else { t };
        let right = if i + 1 < self.n { self.theta[i + 1] } else { t };
        -self.gravity * t.sin() + self.coupling * (left - 2.0 * t + right) - self.damping * self.omega[i]
    }
    fn substep(&mut self, h: f64) {
        let n = self.n;
        for i in 0..n { self.acc[i] = self.accel_at(i); }
        for i in 0..n { self.omega[i] += 0.5 * h * self.acc[i]; self.theta[i] += h * self.omega[i]; }
        for i in 0..n { self.acc[i] = self.accel_at(i); }
        for i in 0..n { self.omega[i] += 0.5 * h * self.acc[i]; }
    }
    /// E = Σ [ ½ω_i² + g(1 − cos θ_i) ] + Σ ½κ(θ_{i+1} − θ_i)².
    fn total_energy(&self) -> f64 {
        let mut e = 0.0;
        for i in 0..self.n {
            let t = self.theta[i];
            e += 0.5 * self.omega[i] * self.omega[i] + self.gravity * (1.0 - t.cos());
            if i + 1 < self.n { let d = self.theta[i + 1] - t; e += 0.5 * self.coupling * d * d; }
        }
        e
    }
    fn max_angle(&self) -> f64 { (0..self.n).fold(0.0f64, |m, i| m.max(self.theta[i].abs())) }
}

impl Simulation for CoupledPendulumsSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.rng_state = self.seed.wrapping_add(1); self.steps = 0;
        let n = self.n.clamp(8, MAX_N);
        self.n = n;
        let (amp, pi) = (self.amplitude_deg.to_radians(), std::f64::consts::PI);
        for i in 0..n {
            let f = i as f64 / (n - 1) as f64;
            self.theta[i] = match self.initial_mode.as_str() {
                "fundamental" => amp * (pi * f).sin(),
                "second" => amp * (2.0 * pi * f).sin(),
                "localized" => amp * (-((i as f64 - n as f64 * 0.25) / 2.0).powi(2)).exp(),
                "random" => amp * (self.rnd() * 2.0 - 1.0),
                _ => if i < n / 2 { amp } else { 0.0 }, // beat: left half displaced
            };
            self.omega[i] = 0.0; self.acc[i] = 0.0;
        }
        for i in n..MAX_N { self.theta[i] = 0.0; self.omega[i] = 0.0; self.acc[i] = 0.0; }
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale;
        if total <= 0.0 || !total.is_finite() { return; }
        let h = (total / 4.0).min(0.01);
        for _ in 0..4 { self.substep(h); }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "count" => { self.n = (value.as_f64().unwrap_or(24.0) as usize).clamp(8, MAX_N); self.reset(); }
            "coupling" => self.coupling = value.as_f64().unwrap_or(0.2).clamp(0.0, 1.0),
            "gravity" => self.gravity = value.as_f64().unwrap_or(9.81).clamp(1.0, 15.0),
            "damping" => self.damping = value.as_f64().unwrap_or(0.01).clamp(0.0, 0.3),
            "amplitude" => { self.amplitude_deg = value.as_f64().unwrap_or(15.0).clamp(1.0, 60.0); self.reset(); }
            "initial_mode" => { self.initial_mode = value.as_str().unwrap_or("beat").to_string(); self.reset(); }
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "count" => ParamValue::Float(self.n as f64), "coupling" => ParamValue::Float(self.coupling),
            "gravity" => ParamValue::Float(self.gravity), "damping" => ParamValue::Float(self.damping),
            "amplitude" => ParamValue::Float(self.amplitude_deg), "initial_mode" => ParamValue::Str(self.initial_mode.clone()),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Float(self.seed as f64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "fundamental" | "second" | "beat" | "localized" | "random" => id.to_string(), _ => "beat".into() };
        self.initial_mode = self.preset.clone();
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let w = self.width.max(1) as f32;
        let spacing = (w * 0.82 / self.n as f32).max(1e-3);
        let i = (((x - w * 0.09) / spacing - 0.5).round().max(0.0) as usize).min(self.n - 1);
        self.omega[i] += 2.0;
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mean = (0..self.n).map(|i| self.theta[i]).sum::<f64>() / self.n.max(1) as f64;
        vec![
            ("Total Energy".into(), format!("{:.3}", self.total_energy())),
            ("Max Angle".into(), format!("{:.3}", self.max_angle())),
            ("Mean Angle".into(), format!("{:.3}", mean)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Total Energy".into(), self.total_energy())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let n = self.n.max(1);
        let (w, h) = (width.max(1) as f32, height.max(1) as f32);
        let (top, spacing) = (h * 0.14, w * 0.82 / n as f32);
        let len = (h * 0.42).min(spacing * 3.2).max(20.0);
        let mut bob = [(0.0f32, 0.0f32); MAX_N];
        for i in 0..n {
            let x = w * 0.09 + (i as f32 + 0.5) * spacing;
            let th = self.theta[i] as f32;
            bob[i] = (x + th.sin() * len, top + th.cos() * len);
        }
        for i in 1..n { // faint coupling springs between adjacent bobs
            let (p, c) = (bob[i - 1], bob[i]);
            dl.line(p.0, p.1, c.0, c.1, [0.35, 0.72, 0.85], 0.32);
        }
        for i in 0..n { // pivots, rods, bobs sized by angular speed
            let x = w * 0.09 + (i as f32 + 0.5) * spacing;
            let (bx, by) = bob[i];
            let spd = (self.omega[i].abs() as f32).min(1.5);
            let heat = (spd / 1.5).clamp(0.0, 1.0);
            dl.circle(x, top, 2.0, [0.5, 0.5, 0.5], 0.8);
            dl.line(x, top, bx, by, [0.65, 0.55, 0.4], 0.85);
            dl.circle(bx, by, 4.0 + 2.5 * spd, [0.95, 0.55 + 0.3 * heat, 0.28 + 0.2 * heat], 0.95);
        }
        // Bottom ribbon: angle envelope (copper) and speed/energy envelope (teal).
        let (base_y, amp_y) = (h * 0.87, h * 0.08);
        let max_th = (self.max_angle() as f32).max(0.05);
        let max_w = (0..n).fold(0.0f32, |m, i| m.max(self.omega[i].abs() as f32)).max(0.05);
        dl.line(w * 0.09, base_y, w * 0.91, base_y, [0.32, 0.34, 0.38], 0.6);
        let mut prev = (0.0f32, base_y, base_y);
        for i in 0..n {
            let x = w * 0.09 + (i as f32 + 0.5) * spacing;
            let (ay, ey) = (base_y - (self.theta[i] as f32 / max_th) * amp_y, base_y - (self.omega[i].abs() as f32 / max_w) * amp_y);
            if i > 0 { dl.line(prev.0, prev.1, x, ay, [0.95, 0.64, 0.36], 0.85); dl.line(prev.0, prev.2, x, ey, [0.35, 0.85, 0.78], 0.7); }
            prev = (x, ay, ey);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make(params: &[(&str, f64)], mode: &str) -> CoupledPendulumsSim {
        let mut s = CoupledPendulumsSim::new(800, 600, 1);
        for &(k, v) in params { s.set_param(k, ParamValue::Float(v)); }
        s.set_param("initial_mode", ParamValue::Str(mode.into()));
        s
    }
    #[test]
    fn fundamental_mode_frequency() {
        let mut s = make(&[("count", 24.0), ("coupling", 0.2), ("gravity", 9.81), ("damping", 0.0), ("amplitude", 2.0)], "fundamental");
        let (dt, mid) = (1.0 / 60.0, s.n / 2);
        let (mut crossings, mut t, mut prev) = (Vec::new(), 0.0, s.theta[mid]);
        for _ in 0..4000 {
            s.step(dt as f32); t += dt;
            let cur = s.theta[mid];
            if prev < 0.0 && cur >= 0.0 { crossings.push(t - dt + (-prev / (cur - prev).max(1e-12)) * dt); }
            prev = cur;
            if crossings.len() >= 3 { break; }
        }
        assert!(crossings.len() >= 3, "not enough zero crossings");
        let measured = 2.0 * std::f64::consts::PI / ((crossings[2] - crossings[0]) / 2.0);
        let expected = (s.gravity + s.coupling * 4.0 * (std::f64::consts::PI / (2.0 * s.n as f64)).sin().powi(2)).sqrt();
        let rel = (measured - expected).abs() / expected;
        assert!(rel < 0.10, "measured ω={measured:.4}, expected {expected:.4}, rel={rel:.4}");
    }
    #[test]
    fn undamped_energy_conserved() {
        let mut s = make(&[("count", 24.0), ("coupling", 0.2), ("gravity", 9.81), ("damping", 0.0), ("amplitude", 15.0), ("seed", 42.0)], "random");
        let e0 = s.total_energy(); assert!(e0 > 0.0);
        for _ in 0..100 { s.step(1.0 / 60.0); }
        let e1 = s.total_energy();
        assert!((e1 - e0).abs() < 1e-3, "energy drift {} (E0={e0}, E1={e1})", (e1 - e0).abs());
    }
    #[test]
    fn presets_render_and_pointer() {
        let mut s = CoupledPendulumsSim::new(800, 600, 1);
        for p in ["fundamental", "second", "beat", "localized", "random"] {
            s.apply_preset(p);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.segments.is_empty() && dl.segments.len() % 8 == 0 && !dl.circles.is_empty() && dl.circles.len() % 7 == 0);
            assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
        }
        s.apply_preset("beat");
        let before: Vec<f64> = s.omega[..s.n].to_vec();
        s.pointer(PointerKind::Down, 400.0, 300.0, 1);
        assert!(s.omega[..s.n].iter().zip(before.iter()).any(|(a, b)| (a - b).abs() > 0.5));
        for _ in 0..10 { s.step(1.0 / 60.0); }
        assert!(s.theta[..s.n].iter().all(|v| v.is_finite()));
    }
}
