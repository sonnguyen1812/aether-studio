use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use std::f64::consts::PI;
const N: usize = 12;
const N2: usize = N * N;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("stiffness", "Stiffness k", 0.2, 4.0, 0.05, 1.0), ParamSpec::range("coupling", "Coupling", 0.2, 2.0, 0.05, 1.0),
    ParamSpec::range("mass", "Mass m", 0.3, 3.0, 0.05, 1.0), ParamSpec::range("mode_kx", "Mode kx", 1.0, 11.0, 1.0, 3.0),
    ParamSpec::range("mode_ky", "Mode ky", 1.0, 11.0, 1.0, 2.0), ParamSpec::range("temperature", "Temperature", 0.0, 1.0, 0.01, 0.1),
    ParamSpec::range("damping", "Damping", 0.0, 0.5, 0.005, 0.0), ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "acoustic_mode", name: "Acoustic Mode" }, PresetSpec { id: "optical_mode", name: "Optical Mode" },
    PresetSpec { id: "wavepacket", name: "Wavepacket" }, PresetSpec { id: "defect", name: "Defect Mode" },
    PresetSpec { id: "thermal_vibrations", name: "Thermal Vibrations" },
];
#[derive(Clone, Copy, PartialEq)]
enum Pattern { Acoustic, Optical, Wavepacket, Defect, Thermal }
pub struct PhononLatticeSim {
    width: u32, height: u32, seed: u64, pattern: Pattern, steps: u64,
    ux: Vec<f64>, uy: Vec<f64>, vx: Vec<f64>, vy: Vec<f64>,
    stiffness: f64, coupling: f64, mass: f64, mode_kx: f64, mode_ky: f64, temperature: f64, damping: f64, time_scale: f64,
}
pub fn dispersion_omega(q: f64, k: f64, m: f64) -> f64 { 2.0 * (k / m).sqrt() * (0.5 * q).abs().sin() }
fn rng(s: &mut u64) -> f64 { *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((*s >> 11) as f64) / ((1u64 << 53) as f64) }
fn gauss(s: &mut u64) -> f64 { let u1 = rng(s).max(1e-9); (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * rng(s)).cos() }
fn strain_rgb(t: f32) -> [f32; 3] { let t = t.clamp(0.0, 1.0); [0.15 + 0.85 * t, 0.75 - 0.45 * t, 1.0 - 0.85 * t] }
impl PhononLatticeSim {
    pub const META: SimMeta = SimMeta {
        id: "phonon_lattice", name: "2D Phonon Lattice", category: "Statistical",
        description: "2D square lattice of masses and springs: normal modes, dispersion and thermal vibrations.",
        equation: "m u'' = k sum_nn (u_j - u_i),  omega(k) = 2 sqrt(k/m) |sin(k a / 2)|",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, ux: vec![0.0; N2], uy: vec![0.0; N2], vx: vec![0.0; N2], vy: vec![0.0; N2],
            stiffness: 1.0, coupling: 1.0, mass: 1.0, mode_kx: 3.0, mode_ky: 2.0, temperature: 0.1, damping: 0.0, time_scale: 1.0, pattern: Pattern::Acoustic, steps: 0,
        };
        s.init_pattern(); s
    }
    fn k_eff(&self) -> f64 { self.stiffness * self.coupling }
    fn kx(&self) -> f64 { PI * self.mode_kx / N as f64 }
    fn ky(&self) -> f64 { PI * self.mode_ky / N as f64 }
    fn mass_at(&self, i: usize, j: usize) -> f64 { if self.pattern == Pattern::Defect && i == N / 2 && j == N / 2 { self.mass * 0.35 } else { self.mass } }
    fn mode_freq(&self) -> f64 { let (sx, sy) = ((0.5 * self.kx()).sin(), (0.5 * self.ky()).sin()); 2.0 * (self.k_eff() / self.mass).max(0.0).sqrt() * (sx * sx + sy * sy).sqrt() }
    fn init_pattern(&mut self) {
        self.ux.fill(0.0); self.uy.fill(0.0); self.vx.fill(0.0); self.vy.fill(0.0); self.steps = 0;
        let (kx, ky) = (self.kx(), self.ky()); let mut s = self.seed.wrapping_add(1);
        for j in 0..N { for i in 0..N {
            let idx = j * N + i; let (x, y) = (i as f64, j as f64);
            let (cx, cy) = (x - 0.5 * (N as f64 - 1.0), y - 0.5 * (N as f64 - 1.0));
            match self.pattern {
                Pattern::Acoustic | Pattern::Defect => { let a = 0.8 * (kx * x).sin() * (ky * y).sin(); self.ux[idx] = a; self.uy[idx] = a; }
                Pattern::Optical => { let sgn = if (i + j) % 2 == 0 { 1.0 } else { -1.0 }; let a = 0.8 * sgn * (kx * x).sin() * (ky * y).sin(); self.ux[idx] = a; self.uy[idx] = -a; }
                Pattern::Wavepacket => { let g = (-(cx * cx + cy * cy) / 12.0).exp() * (1.2 * cx + 0.8 * cy).cos(); self.ux[idx] = 0.9 * g; self.uy[idx] = 0.5 * g; }
                Pattern::Thermal => {
                    let amp = self.temperature.max(1e-4).sqrt() * 0.5;
                    self.ux[idx] = amp * gauss(&mut s); self.uy[idx] = amp * gauss(&mut s); self.vx[idx] = amp * gauss(&mut s); self.vy[idx] = amp * gauss(&mut s);
                }
            }
        }}
    }
    fn forces(&self) -> (Vec<f64>, Vec<f64>) {
        let k = self.k_eff(); let (mut fx, mut fy) = (vec![0.0; N2], vec![0.0; N2]);
        for j in 0..N { for i in 0..N {
            let idx = j * N + i; let (mut ax, mut ay) = (0.0, 0.0);
            let nbrs = [(i.wrapping_sub(1), j, i > 0), (i + 1, j, i + 1 < N), (i, j.wrapping_sub(1), j > 0), (i, j + 1, j + 1 < N)];
            for &(ni, nj, ok) in &nbrs { if ok { let n = nj * N + ni; ax += self.ux[n] - self.ux[idx]; ay += self.uy[n] - self.uy[idx]; } }
            fx[idx] = k * ax; fy[idx] = k * ay;
        }}
        (fx, fy)
    }
    fn step_verlet(&mut self, dt: f64) {
        let (fx, fy) = self.forces(); let damp = (-self.damping * dt).exp();
        for j in 0..N { for i in 0..N {
            let idx = j * N + i; let m = self.mass_at(i, j);
            self.vx[idx] = (self.vx[idx] + 0.5 * dt * fx[idx] / m) * damp; self.vy[idx] = (self.vy[idx] + 0.5 * dt * fy[idx] / m) * damp;
            self.ux[idx] += dt * self.vx[idx]; self.uy[idx] += dt * self.vy[idx];
        }}
        let (fx, fy) = self.forces();
        for j in 0..N { for i in 0..N { let idx = j * N + i; let m = self.mass_at(i, j); self.vx[idx] += 0.5 * dt * fx[idx] / m; self.vy[idx] += 0.5 * dt * fy[idx] / m; }}
        self.steps += 1;
    }
    fn kinetic(&self) -> f64 {
        let mut ke = 0.0;
        for j in 0..N { for i in 0..N { let idx = j * N + i; ke += 0.5 * self.mass_at(i, j) * (self.vx[idx] * self.vx[idx] + self.vy[idx] * self.vy[idx]); }}
        ke
    }
    fn potential(&self) -> f64 {
        let k = self.k_eff(); let mut pe = 0.0;
        for j in 0..N { for i in 0..N {
            let idx = j * N + i;
            if i + 1 < N { let n = idx + 1; pe += 0.5 * k * ((self.ux[n]-self.ux[idx]).powi(2) + (self.uy[n]-self.uy[idx]).powi(2)); }
            if j + 1 < N { let n = idx + N; pe += 0.5 * k * ((self.ux[n]-self.ux[idx]).powi(2) + (self.uy[n]-self.uy[idx]).powi(2)); }
        }}
        pe
    }
    fn max_disp(&self) -> f64 { (0..N2).map(|i| (self.ux[i] * self.ux[i] + self.uy[i] * self.uy[i]).sqrt()).fold(0.0, f64::max) }
    fn layout(&self, width: u32, height: u32) -> (f32, f32, f32, f32) {
        let (w, h) = (width as f32, height as f32); let left = w * 0.72;
        let cell = ((left - 48.0) / (N as f32 - 1.0)).min((h - 48.0) / (N as f32 - 1.0)).max(4.0);
        (24.0 + 0.5 * (left - 48.0 - cell * (N as f32 - 1.0)), 24.0 + 0.5 * (h - 48.0 - cell * (N as f32 - 1.0)), cell, cell * 0.45)
    }
}
impl Simulation for PhononLatticeSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) { self.init_pattern(); }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale; if !total.is_finite() || total <= 0.0 { return; }
        let h = (total / 2.0).min(0.02); for _ in 0..2 { self.step_verlet(h); }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let Some(v) = value.as_f64() else { return }; if !v.is_finite() { return; }
        match key {
            "stiffness" => self.stiffness = v.clamp(0.2, 4.0), "coupling" => self.coupling = v.clamp(0.2, 2.0), "mass" => self.mass = v.clamp(0.3, 3.0),
            "mode_kx" => { self.mode_kx = v.round().clamp(1.0, 11.0); self.init_pattern(); }
            "mode_ky" => { self.mode_ky = v.round().clamp(1.0, 11.0); self.init_pattern(); }
            "temperature" => { self.temperature = v.clamp(0.0, 1.0); if self.pattern == Pattern::Thermal { self.init_pattern(); } }
            "damping" => self.damping = v.clamp(0.0, 0.5), "time_scale" => self.time_scale = v.clamp(0.1, 3.0),
            "seed" => { self.seed = v.max(1.0) as u64; if self.pattern == Pattern::Thermal { self.init_pattern(); } }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "stiffness" => self.stiffness, "coupling" => self.coupling, "mass" => self.mass, "mode_kx" => self.mode_kx, "mode_ky" => self.mode_ky,
            "temperature" => self.temperature, "damping" => self.damping, "time_scale" => self.time_scale, "seed" => self.seed as f64, _ => return None,
        }))
    }
    fn apply_preset(&mut self, id: &str) {
        match id {
            "acoustic_mode" => { self.pattern = Pattern::Acoustic; self.damping = 0.0; } "optical_mode" => { self.pattern = Pattern::Optical; self.damping = 0.0; }
            "wavepacket" => { self.pattern = Pattern::Wavepacket; self.damping = 0.0; } "defect" => { self.pattern = Pattern::Defect; self.damping = 0.0; }
            "thermal_vibrations" => { self.pattern = Pattern::Thermal; self.temperature = 0.35; self.damping = 0.02; }
            _ => return,
        }
        self.init_pattern();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && !(kind == PointerKind::Move && buttons > 0) { return; }
        let (ox, oy, cell, _) = self.layout(self.width, self.height);
        let i = ((x - ox) / cell).round().clamp(0.0, (N - 1) as f32) as usize; let j = ((y - oy) / cell).round().clamp(0.0, (N - 1) as f32) as usize;
        if (x - (ox + i as f32 * cell)).abs() > cell * 0.6 || (y - (oy + j as f32 * cell)).abs() > cell * 0.6 { return; }
        let idx = j * N + i; self.vx[idx] += 4.0; self.vy[idx] += 2.0; self.ux[idx] += 0.3;
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("Mode Frequency".into(), format!("{:.3}", self.mode_freq())), ("Max Displacement".into(), format!("{:.3}", self.max_disp())),
            ("Kinetic Energy".into(), format!("{:.4}", self.kinetic())), ("Potential Energy".into(), format!("{:.4}", self.potential())), ("Steps".into(), self.steps.to_string())]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Kinetic Energy".into(), self.kinetic())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (ox, oy, cell, ds) = self.layout(width, height);
        let pos = |idx: usize| -> (f32, f32) { (ox + (idx % N) as f32 * cell + self.ux[idx] as f32 * ds, oy + (idx / N) as f32 * cell + self.uy[idx] as f32 * ds) };
        let k = self.k_eff().max(1e-6);
        for j in 0..N { for i in 0..N {
            let idx = j * N + i; let (x1, y1) = pos(idx);
            for &(ok, n) in &[(i + 1 < N, idx + 1), (j + 1 < N, idx + N)] {
                if ok {
                    let (x2, y2) = pos(n);
                    let du = ((self.ux[n]-self.ux[idx]).powi(2) + (self.uy[n]-self.uy[idx]).powi(2)).sqrt();
                    dl.line(x1, y1, x2, y2, strain_rgb((du / (0.6 * k.sqrt())) as f32), 0.85);
                }
            }
        }}
        for idx in 0..N2 {
            let (x, y) = pos(idx);
            let t = ((self.ux[idx].powi(2) + self.uy[idx].powi(2)).sqrt() / 1.2).clamp(0.0, 1.0) as f32;
            dl.circle(x, y, 4.0, [0.25 + 0.75 * t, 0.85 - 0.35 * t, 0.95 - 0.65 * t], 0.95);
        }
        let (w, h) = (width as f32, height as f32); let (x0, y0, pw, ph) = (w * 0.76, h * 0.62, w * 0.20, h * 0.28);
        dl.line(x0, y0, x0 + pw, y0, [0.4, 0.45, 0.5], 0.8); dl.line(x0, y0, x0, y0 - ph, [0.4, 0.45, 0.5], 0.8);
        let wmax = 2.0 * (self.k_eff() / self.mass).max(1e-6).sqrt(); let mut prev = (x0, y0);
        for s in 1..=64 {
            let om = dispersion_omega(PI * s as f64 / 64.0, self.k_eff(), self.mass);
            let p = (x0 + pw * (s as f32 / 64.0), y0 - ph * (om / wmax) as f32);
            dl.line(prev.0, prev.1, p.0, p.1, [0.35, 0.85, 0.95], 0.95); prev = p;
        }
        let (sx, sy) = ((0.5 * self.kx()).sin(), (0.5 * self.ky()).sin());
        let qm = (2.0 * (sx * sx + sy * sy).sqrt().min(1.0).asin()).min(PI);
        let omm = dispersion_omega(qm, self.k_eff(), self.mass);
        dl.circle(x0 + pw * (qm / PI) as f32, y0 - ph * (omm / wmax) as f32, 4.0, [1.0, 0.6, 0.2], 1.0);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn make_sim() -> PhononLatticeSim { let mut s = PhononLatticeSim::new(800, 600, 1337); s.damping = 0.0; s }
    #[test]
    fn single_mode_matches_dispersion() {
        let mut s = make_sim(); let kx = PI * 3.0 / N as f64;
        s.ux.fill(0.0); s.uy.fill(0.0); s.vx.fill(0.0); s.vy.fill(0.0);
        for j in 0..N { for i in 0..N { s.ux[j * N + i] = (kx * i as f64).sin(); } }
        let (probe, dt, mut prev, mut t_zero) = (6, 0.005, s.ux[6], None);
        for n in 1..2000 {
            s.step_verlet(dt); let cur = s.ux[probe];
            if prev != 0.0 && cur != 0.0 && prev.signum() != cur.signum() { t_zero = Some((n as f64 - 1.0 + prev.abs() / (prev.abs() + cur.abs())) * dt); break; }
            prev = cur;
        }
        let measured = (PI * 0.5) / t_zero.expect("mode should cross zero");
        let expected = dispersion_omega(kx, s.k_eff(), s.mass);
        assert!((measured - expected).abs() / expected < 0.03, "measured {measured} expected {expected}");
    }
    #[test]
    fn energy_conserved_without_damping() {
        let mut s = make_sim(); s.pattern = Pattern::Acoustic; s.init_pattern();
        let e0 = s.kinetic() + s.potential(); assert!(e0.is_finite() && e0 > 0.0);
        for _ in 0..500 { s.step_verlet(0.01); }
        let e1 = s.kinetic() + s.potential(); assert!(e1.is_finite() && s.kinetic() > 0.0 && s.potential() > 0.0);
        assert!((e1 - e0).abs() / e0 < 1e-3, "energy drift {e0} -> {e1}");
    }
    #[test]
    fn render_and_presets_work() {
        let mut s = PhononLatticeSim::new(800, 600, 42);
        for id in ["acoustic_mode", "optical_mode", "wavepacket", "defect", "thermal_vibrations"] {
            s.apply_preset(id); s.step(0.016); let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600) && !dl.segments.is_empty() && !dl.circles.is_empty());
            assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
            assert!(dl.circles.len() >= N2 * 7 && s.metrics().iter().any(|(k, _)| k.as_str() == "Mode Frequency"));
        }
        s.set_param("stiffness", ParamValue::Float(2.0)); assert_eq!(s.param("stiffness").and_then(|v| v.as_f64()), Some(2.0));
        s.pointer(PointerKind::Down, 200.0, 300.0, 1); assert!(s.kinetic() > 0.0);
    }
}
