use std::f64::consts::TAU;
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const NCELL: usize = 64;
const L: f64 = TAU;
const QM: f64 = 0.015625;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("particle_count", "Particles", 200.0, 400.0, 8.0, 256.0),
    ParamSpec::range("temperature", "Temperature", 0.01, 2.0, 0.05, 0.15),
    ParamSpec::range("drift", "Drift", -3.0, 3.0, 0.05, 0.0),
    ParamSpec::range("beam_fraction", "Beam Fraction", 0.0, 0.5, 0.01, 0.0),
    ParamSpec::range("dt", "dt", 0.005, 0.05, 0.001, 0.02),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "landau", name: "Landau Damping" },
    PresetSpec { id: "two_stream", name: "Two-Stream Instability" },
    PresetSpec { id: "plasma_osc", name: "Plasma Oscillation" },
    PresetSpec { id: "bump_on_tail", name: "Bump-on-Tail" },
    PresetSpec { id: "ion_sheath", name: "Ion Sheath" },
];
pub struct PlasmaPicSim {
    width: u32, height: u32, seed: u64,
    n: usize, temp: f64, drift: f64, beam_frac: f64, dt: f64, time_scale: f64,
    x: Vec<f64>, v: Vec<f64>, e: [f64; NCELL], steps: u64, preset: &'static str,
}

impl PlasmaPicSim {
    pub const META: SimMeta = SimMeta {
        id: "plasma_pic", name: "Plasma PIC (1D)", category: "Plasma",
        description: "1D periodic electrostatic PIC with CIC deposition, Poisson E, leapfrog push.",
        equation: "dE/dx = rho - n0,  dv/dt = E,  dx/dt = v",
        controls: CONTROLS, presets: PRESETS, default_colormap: "inferno",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), seed,
            n: 256, temp: 0.15, drift: 0.0, beam_frac: 0.0, dt: 0.02, time_scale: 1.0,
            x: Vec::with_capacity(400), v: Vec::with_capacity(400), e: [0.0; NCELL],
            steps: 0, preset: "landau",
        };
        s.reset();
        s
    }

    fn deposit_and_field(&mut self) {
        let dx = L / NCELL as f64;
        let mut rho = [0.0; NCELL];
        for i in 0..self.n {
            let s = self.x[i].rem_euclid(L) / dx;
            let c = (s.floor() as usize) % NCELL;
            let f = s - s.floor();
            rho[c] += (1.0 - f) / dx;
            rho[(c + 1) % NCELL] += f / dx;
        }
        let n0 = self.n as f64 / L;
        let mut e = [0.0; NCELL];
        for c in 1..NCELL { e[c] = e[c - 1] + (rho[c - 1] - n0) * dx; }
        let mean = e.iter().sum::<f64>() / NCELL as f64;
        for val in e.iter_mut() { *val -= mean; }
        self.e = e;
    }

    fn field_at(&self, x: f64) -> f64 {
        let dx = L / NCELL as f64;
        let s = x.rem_euclid(L) / dx;
        let c = (s.floor() as usize) % NCELL;
        let f = s - s.floor();
        self.e[c] * (1.0 - f) + self.e[(c + 1) % NCELL] * f
    }

    fn pic_step(&mut self, h: f64) {
        let half = 0.5 * h;
        for i in 0..self.n {
            self.v[i] += QM * self.field_at(self.x[i]) * half;
            self.x[i] = (self.x[i] + self.v[i] * h).rem_euclid(L);
        }
        self.deposit_and_field();
        for i in 0..self.n { self.v[i] += QM * self.field_at(self.x[i]) * half; }
        self.steps += 1;
    }

    fn field_energy(&self) -> f64 {
        0.5 * (L / NCELL as f64) * self.e.iter().map(|v| v * v).sum::<f64>()
    }
    fn kinetic_energy(&self) -> f64 { 0.5 * self.v.iter().map(|v| v * v).sum::<f64>() }

    fn init_particles(&mut self) {
        let mut st = self.seed ^ 0x9E37_79B9_7F4A_7C15;
        let mut rnd = move || {
            st = st.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((st >> 11) as f64) / ((1u64 << 53) as f64)
        };
        self.x.clear();
        self.v.clear();
        let amp = if self.preset == "plasma_osc" { 0.02 } else { 0.05 };
        let beam_v = match self.preset { "bump_on_tail" => 3.2, "ion_sheath" => 2.0, _ => 1.6 };
        for i in 0..self.n {
            let u0 = (i as f64 + 0.5) / self.n as f64 * L;
            let jitter = (rnd() - 0.5) * 0.02 * L / self.n as f64;
            let x0 = (u0 + jitter + amp * u0.sin()).rem_euclid(L);
            let g = (rnd() + rnd() + rnd() - 1.5) * 1.1547;
            let is_beam = (i as f64 / self.n as f64) < self.beam_frac;
            let v0 = if self.preset == "two_stream" {
                (if i < self.n / 2 { 0.9 } else { -0.9 }) + (rnd() - 0.5) * self.temp.sqrt()
            } else if is_beam {
                beam_v + g * self.temp.sqrt() * 0.5
            } else {
                self.drift + g * self.temp.sqrt()
            };
            self.x.push(x0);
            self.v.push(v0);
        }
    }
}

impl Simulation for PlasmaPicSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }

    fn reset(&mut self) {
        self.steps = 0;
        self.init_particles();
        self.deposit_and_field();
    }

    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale;
        if total <= 0.0 || self.dt <= 0.0 { return; }
        let nsub = ((total / self.dt).ceil() as usize).max(1);
        let h = total / nsub as f64;
        for _ in 0..nsub { self.pic_step(h); }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "particle_count" => if let Some(v) = value.as_i64() { self.n = (v as usize).clamp(200, 400); }
            "temperature" => if let Some(v) = value.as_f64() { self.temp = v.clamp(0.01, 2.0); }
            "drift" => if let Some(v) = value.as_f64() { self.drift = v; }
            "beam_fraction" => if let Some(v) = value.as_f64() { self.beam_frac = v.clamp(0.0, 0.5); }
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.005, 0.05); }
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); }
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; }
            _ => return,
        }
        self.reset();
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "particle_count" => ParamValue::Int(self.n as i64),
            "temperature" => ParamValue::Float(self.temp),
            "drift" => ParamValue::Float(self.drift),
            "beam_fraction" => ParamValue::Float(self.beam_frac),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = match preset_id {
            "two_stream" => "two_stream",
            "plasma_osc" => "plasma_osc",
            "bump_on_tail" => "bump_on_tail",
            "ion_sheath" => "ion_sheath",
            _ => "landau",
        };
        let (t, bf, dt) = match self.preset {
            "two_stream" => (0.05, 0.0, 0.02),
            "plasma_osc" => (0.01, 0.0, 0.02),
            "bump_on_tail" => (0.25, 0.2, 0.02),
            "ion_sheath" => (0.2, 0.25, 0.02),
            _ => (1.0, 0.0, 0.02),
        };
        self.n = 256;
        self.drift = if self.preset == "ion_sheath" { 0.5 } else { 0.0 };
        self.temp = t;
        self.beam_frac = bf;
        self.dt = dt;
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if matches!(kind, PointerKind::Down | PointerKind::Move) && (buttons & 1 != 0 || kind == PointerKind::Down) {
            let wx = ((x as f64 / self.width.max(1) as f64).clamp(0.0, 0.999)) * L;
            let dv = if y < self.height as f32 * 0.5 { -1.5 } else { 1.5 };
            let rad = 0.25 * L;
            for i in 0..self.n {
                let d = (self.x[i] - wx).abs().min(L - (self.x[i] - wx).abs());
                if d < rad { self.v[i] += dv * (1.0 - d / rad); }
            }
            self.deposit_and_field();
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let fe = self.field_energy();
        let ke = self.kinetic_energy();
        let mom: f64 = self.v.iter().sum();
        let fpeak = self.e.iter().fold(0.0_f64, |a, &b| a.max(b.abs()));
        vec![
            ("Field Energy".into(), format!("{fe:.4}")),
            ("Kinetic Energy".into(), format!("{ke:.4}")),
            ("Total Energy".into(), format!("{:.4}", fe + ke)),
            ("Momentum".into(), format!("{mom:.3}")),
            ("Field Peak".into(), format!("{fpeak:.3}")),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Field Energy".into(), self.field_energy()))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h, pad) = (width as f32, height as f32, 24.0);
        let (pt, pb, st, sb) = (pad + 10.0, h * 0.68, h * 0.76, h - pad);
        let axis = [0.35, 0.42, 0.50];
        let my = 0.5 * (pt + pb);
        let ez = 0.5 * (st + sb);
        for &(x1, y1, x2, y2, a) in &[
            (pad, pt, w - pad, pt, 0.8), (pad, pb, w - pad, pb, 0.8),
            (pad, pt, pad, pb, 0.8), (w - pad, pt, w - pad, pb, 0.8),
            (pad, my, w - pad, my, 0.35), (pad, st, w - pad, st, 0.7),
            (pad, sb, w - pad, sb, 0.7), (pad, st, pad, sb, 0.7),
            (w - pad, st, w - pad, sb, 0.7), (pad, ez, w - pad, ez, 0.35),
        ] { dl.line(x1, y1, x2, y2, axis, a); }
        let (pw, ph) = ((w - 2.0 * pad).max(1.0), (pb - pt).max(1.0));
        let vmax = self.v.iter().fold(1.5_f64, |a, &b| a.max(b.abs())) * 1.1;
        for i in 0..self.n {
            let px = pad + (self.x[i] / L) as f32 * pw;
            let py = my - (self.v[i] / vmax) as f32 * (0.5 * ph);
            let t = (0.5 + 0.5 * (self.v[i] / vmax).clamp(-1.0, 1.0)) as f32;
            let col = [0.25 + 0.75 * t, 0.45 + 0.35 * (1.0 - (2.0 * t - 1.0).abs()), 1.0 - 0.75 * t];
            dl.circle(px, py, 2.4, col, 0.92);
        }
        let emax = self.e.iter().fold(0.5_f64, |a, &b| a.max(b.abs()));
        let sh = (sb - st).max(1.0) * 0.45;
        for c in 0..NCELL {
            let c2 = (c + 1) % NCELL;
            let x1 = pad + (c as f64 / NCELL as f64) as f32 * pw;
            let x2 = pad + ((c + 1) as f64 / NCELL as f64) as f32 * pw;
            dl.line(x1, ez - (self.e[c] / emax) as f32 * sh, x2, ez - (self.e[c2] / emax) as f32 * sh, [0.98, 0.72, 0.25], 0.95);
        }
        !dl.segments.is_empty() && !dl.circles.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run_steps(sim: &mut PlasmaPicSim, count: usize) { for _ in 0..count { sim.step(sim.dt as f32); } }
    fn mode1(sim: &PlasmaPicSim) -> f64 {
        let dx = L / NCELL as f64;
        (0..NCELL).map(|c| sim.e[c] * ((c as f64 + 0.5) * dx).sin()).sum()
    }
    #[test]
    fn plasma_oscillation_frequency_near_omega_p() {
        let mut sim = PlasmaPicSim::new(800, 600, 1337);
        sim.apply_preset("plasma_osc");
        let wp = (QM * sim.n as f64 / L).sqrt();
        let mut prev = mode1(&sim);
        let mut t = 0.0;
        let mut crossings = Vec::new();
        for _ in 0..400 {
            sim.step(sim.dt as f32);
            t += sim.dt;
            let cur = mode1(&sim);
            if prev * cur < 0.0 {
                crossings.push(t);
                if crossings.len() == 2 { break; }
            }
            prev = cur;
        }
        let half = crossings.get(1).copied().unwrap_or(t) - crossings.first().copied().unwrap_or(0.0);
        let omega = std::f64::consts::PI / half.max(1e-6);
        assert!((omega - wp).abs() / wp < 0.25, "omega={omega} wp={wp}");
    }
    #[test]
    fn landau_damping_reduces_field_energy() {
        let mut sim = PlasmaPicSim::new(800, 600, 1337);
        sim.apply_preset("landau");
        let m0 = mode1(&sim).abs();
        let e0 = sim.field_energy();
        assert!(m0 > 0.0 && e0 > 0.0);
        run_steps(&mut sim, 200);
        let m1 = mode1(&sim).abs();
        assert!(m1 < m0 * 0.5, "coherent field mode should Landau-damp: m0={m0}, m1={m1}");
        assert!(sim.field_energy().is_finite() && sim.field_energy() > 0.0);
    }
    #[test]
    fn two_stream_grows_field_energy() {
        let mut sim = PlasmaPicSim::new(800, 600, 1337);
        sim.apply_preset("two_stream");
        let e0 = sim.field_energy();
        run_steps(&mut sim, 200);
        assert!(sim.field_energy() > e0 * 1.5);
    }
    #[test]
    fn render_and_presets_work() {
        let mut sim = PlasmaPicSim::new(800, 600, 1337);
        for p in ["landau", "two_stream", "plasma_osc", "bump_on_tail", "ion_sheath"] {
            sim.apply_preset(p);
            run_steps(&mut sim, 5);
            let mut dl = DrawList::default();
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
            assert!(!sim.metrics().is_empty());
        }
    }
}
