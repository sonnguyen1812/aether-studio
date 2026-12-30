use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const N: usize = 256;
const L: f64 = 64.0;
const DX: f64 = L / N as f64;
const HIST: usize = 192;
const PI: f64 = std::f64::consts::PI;
const TAU: f64 = std::f64::consts::TAU;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("wave_speed", "Wave Speed", 0.2, 2.5, 0.05, 1.0),
    ParamSpec::range("mass_term", "Mass Term", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::range("damping", "Damping", 0.0, 0.3, 0.005, 0.0),
    ParamSpec::range("initial_velocity", "Initial Velocity", -0.9, 0.9, 0.05, 0.4),
    ParamSpec::range("dt", "Time Step", 0.002, 0.03, 0.001, 0.02),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "kink_antikink", name: "Kink-Antikink Collision" },
    PresetSpec { id: "breather", name: "Breather Oscillation" },
    PresetSpec { id: "kink_collision", name: "Kink-Kink Collision" },
    PresetSpec { id: "phonon_packet", name: "Phonon Wave Packet" },
    PresetSpec { id: "sine_gordon_chain", name: "Sine-Gordon Chain" },
];

pub struct SineGordonSim {
    width: u32, height: u32, seed: u64, preset: String,
    wave_speed: f64, mass_term: f64, damping: f64, initial_velocity: f64, dt: f64, time_scale: f64,
    u: Vec<f64>, v: Vec<f64>, u_next: Vec<f64>, acc: Vec<f64>,
    hist: Vec<f32>, hist_head: usize, field: Vec<f32>,
    steps: u64, max_amp: f64, energy: f64, kink_count: usize, speed: f64,
}

impl SineGordonSim {
    pub const META: SimMeta = SimMeta {
        id: "sine_gordon", name: "Sine-Gordon Solitons", category: "Waves",
        description: "1D sine-Gordon equation u_tt = c^2 u_xx - m sin(u) - damping u_t on a periodic ring via velocity-Verlet leapfrog. Kinks, antikinks, breathers and phonon packets render as a kymograph with live waveform.",
        equation: "∂²u/∂t² = c² ∂²u/∂x² - m·sin(u) - γ ∂u/∂t",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed: if seed == 0 { 42 } else { seed },
            preset: "kink_antikink".into(), wave_speed: 1.0, mass_term: 1.0, damping: 0.0,
            initial_velocity: 0.4, dt: 0.02, time_scale: 1.0,
            u: vec![0.0; N], v: vec![0.0; N], u_next: vec![0.0; N], acc: vec![0.0; N],
            hist: vec![0.0; HIST * N], hist_head: 0, field: Vec::new(),
            steps: 0, max_amp: 0.0, energy: 0.0, kink_count: 0, speed: 0.0,
        };
        sim.reset();
        sim
    }
    fn wrap(d: f64) -> f64 {
        let x = d.rem_euclid(L);
        if x > 0.5 * L { x - L } else { x }
    }
    fn kink_w(&self) -> f64 { 1.0 / self.mass_term.max(0.05).sqrt() }
    fn kink_step(&self, x: f64, x0: f64, sign: f64, vel: f64) -> f64 {
        let c = self.wave_speed.max(0.05);
        let r = (vel / c).clamp(-0.95, 0.95);
        let g = 1.0 / (1.0 - r * r).sqrt();
        sign * 4.0 * (g * Self::wrap(x - x0) / self.kink_w()).exp().atan()
    }
    fn kink_dt(&self, x: f64, x0: f64, sign: f64, vel: f64, dxdt: f64) -> f64 {
        let c = self.wave_speed.max(0.05);
        let r = (vel / c).clamp(-0.95, 0.95);
        let g = 1.0 / (1.0 - r * r).sqrt();
        let w = self.kink_w();
        let z = g * Self::wrap(x - x0) / w;
        sign * 4.0 * (1.0 / z.cosh()) * (g / w) * dxdt
    }
    fn add_kink_vel(&self, x: f64, x0: f64, sign: f64, vel: f64, dt_shift: f64) -> f64 {
        self.kink_step(x - dt_shift, x0, sign, vel)
    }
    fn build_initial(&mut self) {
        let vel = self.initial_velocity;
        let h = 1e-4;
        match self.preset.as_str() {
            "breather" => {
                let eta = 0.5 * self.mass_term.max(0.05).sqrt();
                for i in 0..N {
                    let d = Self::wrap(i as f64 * DX - 0.5 * L);
                    self.u[i] = 0.0;
                    self.v[i] = 4.0 * eta / (eta * d).cosh();
                }
            }
            "kink_collision" => {
                let spd = vel.abs().max(0.2);
                for i in 0..N {
                    let x = i as f64 * DX;
                    let u0 = self.kink_step(x, 0.25 * L, 1.0, spd)
                        + self.kink_step(x, 0.75 * L, 1.0, -spd) - TAU * (x / L);
                    let v0 = self.kink_dt(x, 0.25 * L, 1.0, spd, -spd)
                        + self.kink_dt(x, 0.75 * L, 1.0, -spd, spd);
                    self.u[i] = u0;
                    self.v[i] = v0;
                }
            }
            "phonon_packet" => {
                let mut rng = Rng::new(self.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(29));
                let phase = rng.next_f64() * TAU;
                let k0 = 4.0 * TAU / L;
                let c = self.wave_speed.max(0.05);
                let amp = 0.6 + 0.3 * vel.abs();
                for i in 0..N {
                    let x = i as f64 * DX;
                    let d = Self::wrap(x - 0.5 * L);
                    let env = (-0.5 * (d / 2.8).powi(2)).exp();
                    let arg = k0 * x + phase;
                    self.u[i] = amp * env * arg.cos();
                    self.v[i] = -amp * env * arg.sin() * k0 * c;
                }
            }
            "sine_gordon_chain" => {
                for i in 0..N {
                    let x = i as f64 * DX;
                    let mut u = 0.0;
                    let mut v = 0.0;
                    for k in 0..4 {
                        let xk = L * (0.125 + 0.25 * k as f64);
                        let dir = if k % 2 == 0 { 1.0 } else { -1.0 };
                        let spd = vel * dir;
                        u += self.kink_step(x, xk, dir, spd);
                        v += self.kink_dt(x, xk, dir, spd, -spd);
                    }
                    self.u[i] = u;
                    self.v[i] = v;
                }
            }
            _ => {
                let spd = vel.abs().max(0.2);
                for i in 0..N {
                    let x = i as f64 * DX;
                    let u0 = self.kink_step(x, 0.25 * L, 1.0, spd)
                        + self.kink_step(x, 0.75 * L, -1.0, -spd);
                    let v0 = self.kink_dt(x, 0.25 * L, 1.0, spd, -spd)
                        + self.kink_dt(x, 0.75 * L, -1.0, -spd, spd);
                    self.u[i] = u0;
                    self.v[i] = v0;
                }
            }
        }
    }
    fn compute_acc(&mut self) {
        let (c2, m, d) = (self.wave_speed * self.wave_speed, self.mass_term, self.damping);
        for i in 0..N {
            let l = self.u[if i == 0 { N - 1 } else { i - 1 }];
            let r = self.u[if i + 1 == N { 0 } else { i + 1 }];
            let lap = (l + r - 2.0 * self.u[i]) / (DX * DX);
            self.acc[i] = c2 * lap - m * self.u[i].sin() - d * self.v[i];
        }
    }
    fn substep(&mut self, h: f64) {
        if h <= 0.0 || !h.is_finite() { return; }
        let h_max = 0.4 * DX / self.wave_speed.max(0.05);
        let n = ((h / h_max).ceil() as usize).clamp(1, 32);
        let hs = h / n as f64;
        for _ in 0..n {
            self.compute_acc();
            for i in 0..N { self.v[i] += 0.5 * hs * self.acc[i]; self.u_next[i] = self.u[i] + hs * self.v[i]; }
            self.u.copy_from_slice(&self.u_next);
            self.compute_acc();
            for i in 0..N { self.v[i] += 0.5 * hs * self.acc[i]; }
        }
        self.steps += 1;
    }
    fn compute_metrics(&mut self) {
        let (c2, m) = (self.wave_speed * self.wave_speed, self.mass_term);
        let (mut max_amp, mut energy, mut sum_v2, mut kinks) = (0.0f64, 0.0f64, 0.0f64, 0usize);
        for i in 0..N {
            let (ui, vi) = (self.u[i], self.v[i]);
            max_amp = max_amp.max(ui.abs());
            let l = self.u[if i == 0 { N - 1 } else { i - 1 }];
            let r = self.u[if i + 1 == N { 0 } else { i + 1 }];
            let ux = (r - l) / (2.0 * DX);
            energy += 0.5 * vi * vi + 0.5 * c2 * ux * ux + m * (1.0 - ui.cos());
            sum_v2 += vi * vi;
            if ui.cos() < -0.8 && l.cos() >= -0.8 { kinks += 1; }
        }
        self.max_amp = max_amp;
        self.energy = energy * DX;
        self.kink_count = kinks;
        self.speed = (sum_v2 / N as f64).sqrt();
    }
    fn record_history(&mut self) {
        let row = self.hist_head * N;
        for i in 0..N { self.hist[row + i] = self.u[i] as f32; }
        self.hist_head = (self.hist_head + 1) % HIST;
    }
}

impl Simulation for SineGordonSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }
    fn reset(&mut self) {
        self.steps = 0;
        self.hist_head = 0;
        self.u.fill(0.0);
        self.v.fill(0.0);
        self.build_initial();
        self.compute_metrics();
        let row: Vec<f32> = self.u.iter().map(|&v| v as f32).collect();
        for r in 0..HIST { self.hist[r * N..(r + 1) * N].copy_from_slice(&row); }
    }
    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 { return; }
        let n_sub = ((dt as f64 * 60.0 * self.time_scale).round() as usize).clamp(1, 16);
        for _ in 0..n_sub { self.substep(self.dt); }
        self.compute_metrics();
        self.record_history();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            "wave_speed" => if let Some(v) = value.as_f64() { self.wave_speed = v.clamp(0.2, 2.5); self.reset(); },
            "mass_term" => if let Some(v) = value.as_f64() { self.mass_term = v.clamp(0.1, 3.0); self.reset(); },
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 0.3); },
            "initial_velocity" => if let Some(v) = value.as_f64() { self.initial_velocity = v.clamp(-0.9, 0.9); self.reset(); },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.002, 0.03); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; self.reset(); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "wave_speed" => ParamValue::Float(self.wave_speed),
            "mass_term" => ParamValue::Float(self.mass_term),
            "damping" => ParamValue::Float(self.damping),
            "initial_velocity" => ParamValue::Float(self.initial_velocity),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.wave_speed = 1.0;
        self.mass_term = 1.0;
        self.damping = 0.0;
        self.initial_velocity = 0.4;
        self.dt = 0.02;
        self.time_scale = 1.0;
        self.preset = preset_id.to_string();
        match preset_id {
            "breather" => self.initial_velocity = 0.0,
            "kink_collision" => self.initial_velocity = 0.45,
            "phonon_packet" => self.initial_velocity = 0.3,
            "sine_gordon_chain" => self.initial_velocity = 0.35,
            "kink_antikink" => {}
            _ => self.preset = "kink_antikink".into(),
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        if !matches!(kind, PointerKind::Down | PointerKind::Move) || !x.is_finite() { return; }
        let cx = ((x.clamp(0.0, self.width as f32) / self.width as f32) * N as f32) as f64;
        let scale = if kind == PointerKind::Down { 1.0 } else { 0.35 };
        let w = self.kink_w();
        for i in 0..N {
            let d = Self::wrap(i as f64 - cx);
            self.u[i] += scale * 4.0 * (d / w).exp().atan();
        }
        self.compute_metrics();
        self.record_history();
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Max Amplitude".into(), format!("{:.4}", self.max_amp)),
            ("Soliton Energy".into(), format!("{:.4}", self.energy)),
            ("Kink Count".into(), format!("{}", self.kink_count)),
            ("Speed".into(), format!("{:.4}", self.speed)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Soliton Energy".into(), self.energy)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h < 4 || out.len() < w * h * 4 { return false; }
        if self.field.len() != w * h { self.field.resize(w * h, 0.0); }
        let wave_h = (h / 4).max(1);
        let kymo_h = h - wave_h;
        let mut peak = 0.5f32;
        for &v in &self.hist { peak = peak.max(v.abs()); }
        let (lo, hi) = (-1.2 * peak, 1.2 * peak);
        for y in 0..kymo_h {
            let age = ((kymo_h - 1 - y) * HIST / kymo_h).min(HIST - 1);
            let row = (self.hist_head + HIST - 1 - age) % HIST;
            for x in 0..w {
                let gx = (x * N / w).min(N - 1);
                self.field[y * w + x] = self.hist[row * N + gx];
            }
        }
        let span = (hi - lo).max(1e-6);
        for y in 0..wave_h {
            let frac = 1.0 - y as f32 / (wave_h - 1).max(1) as f32;
            for x in 0..w {
                let gx = (x * N / w).min(N - 1);
                let curve = ((self.u[gx] as f32 - lo) / span).clamp(0.0, 1.0);
                let d = (frac - curve).abs() * wave_h as f32;
                self.field[(kymo_h + y) * w + x] = if d < 1.25 { hi } else { lo };
            }
        }
        write_field(&self.field, w, h, out, colormap, lo, hi);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn kink_propagates_and_kink_antikink_collide_finite_energy() {
        let mut sim = SineGordonSim::new(320, 240, 42);
        sim.apply_preset("kink_antikink");
        let e0 = sim.energy;
        assert!(e0.is_finite() && e0 > 0.0);
        let mut max_e = e0;
        for _ in 0..160 {
            sim.step(1.0 / 60.0);
            assert!(sim.u.iter().all(|v| v.is_finite()));
            max_e = max_e.max(sim.energy);
        }
        assert!(max_e < 4.0 * e0, "energy blew up: {max_e} vs {e0}");
        let mut s = SineGordonSim::new(320, 240, 7);
        s.apply_preset("kink_collision");
        s.set_param("damping", ParamValue::Float(0.0));
        for _ in 0..30 { s.substep(s.dt); }
        assert!(s.u.iter().all(|v| v.is_finite()) && s.energy.is_finite());
    }

    #[test]
    fn energy_finite_bounded_and_damping_dissipates() {
        let mut sim = SineGordonSim::new(240, 160, 99);
        sim.apply_preset("breather");
        let e0 = sim.energy;
        let mut max_e = e0;
        for _ in 0..120 {
            sim.substep(sim.dt);
            max_e = max_e.max(sim.energy);
        }
        sim.compute_metrics();
        assert!(sim.energy.is_finite() && sim.energy >= 0.0);
        assert!(max_e < 3.0 * e0.max(1e-3), "breather energy drift {max_e} vs {e0}");
        sim.set_param("damping", ParamValue::Float(0.15));
        for _ in 0..120 { sim.substep(sim.dt); }
        sim.compute_metrics();
        assert!(sim.energy < max_e, "damping should reduce energy");
    }

    #[test]
    fn render_non_uniform_finite_presets_controls_pointer() {
        for preset in ["kink_antikink", "breather", "kink_collision", "phonon_packet", "sine_gordon_chain"] {
            let mut sim = SineGordonSim::new(240, 160, 1337);
            sim.apply_preset(preset);
            let u0m = sim.u.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
            let v0m = sim.v.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
            for _ in 0..12 { sim.step(1.0 / 60.0); }
            let mu = sim.u.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
            let mv = sim.v.iter().map(|v| v.abs()).fold(0.0f64, f64::max);
            assert!(sim.u.iter().all(|v| v.is_finite() && v.abs() < 60.0), "{preset} blew up: init_u={u0m} init_v={v0m} max_u={mu} max_v={mv}");
            assert!(sim.v.iter().all(|v| v.is_finite()));
            assert!(sim.metrics().len() >= 5 && sim.primary_metric().is_some());
            let mut buf = vec![0u8; 160 * 120 * 4];
            assert!(sim.render_field(&mut buf, 160, 120, "copper"), "{preset} render failed");
            assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
            let distinct: HashSet<_> = buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
            assert!(distinct.len() >= 4, "{preset} render too uniform: {}", distinct.len());
        }
        let mut sim = SineGordonSim::new(320, 240, 7);
        sim.set_param("wave_speed", ParamValue::Float(1.4));
        sim.set_param("mass_term", ParamValue::Float(1.2));
        sim.set_param("damping", ParamValue::Float(0.02));
        sim.set_param("initial_velocity", ParamValue::Float(0.5));
        sim.set_param("dt", ParamValue::Float(0.01));
        sim.set_param("time_scale", ParamValue::Float(2.0));
        sim.set_param("seed", ParamValue::Int(99));
        assert_eq!(sim.param("wave_speed").and_then(|v| v.as_f64()), Some(1.4));
        assert_eq!(sim.param("seed").and_then(|v| v.as_i64()), Some(99));
        assert!(sim.param("nope").is_none());
        let e_before = sim.energy;
        sim.pointer(PointerKind::Down, 120.0, 0.0, 1);
        assert!(sim.energy > e_before, "pointer kink pulse should raise energy");
        sim.step(1.0 / 60.0);
        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut buf, 160, 120, "copper"));
    }
}
