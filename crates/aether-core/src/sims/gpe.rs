use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::fft::fft2d;

const N: usize = 64;
const L: f64 = 16.0;
const DX: f64 = L / N as f64;

const VIEW_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "density", label: "Density |ψ|²" },
    SelectOption { value: "phase", label: "Phase arg(ψ)" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("nonlinearity", "Nonlinearity g", 0.0, 200.0, 1.0, 80.0),
    ParamSpec::range("harmonic_trap", "Trap Strength", 0.0, 2.0, 0.05, 1.0),
    ParamSpec::range("trap_radius", "Trap Radius", 1.0, 7.5, 0.1, 5.0),
    ParamSpec::range("vortex_count", "Vortices", 0.0, 16.0, 1.0, 4.0),
    ParamSpec::range("dissipation", "Dissipation γ", 0.0, 0.5, 0.01, 0.0),
    ParamSpec::range("dt", "Time Step dt", 0.005, 0.08, 0.005, 0.02),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::select("view_mode", "View Mode", "density", VIEW_OPTIONS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "vortex_lattice", name: "Vortex Lattice" },
    PresetSpec { id: "dark_soliton", name: "Dark Soliton" },
    PresetSpec { id: "breathing_condensate", name: "Breathing Condensate" },
    PresetSpec { id: "dipole_oscillation", name: "Dipole Oscillation" },
    PresetSpec { id: "quantum_turbulence", name: "Quantum Turbulence" },
];

pub struct GpeSim {
    width: u32,
    height: u32,
    seed: u64,
    rng: u64,
    preset: String,
    g: f64,
    harmonic_trap: f64,
    trap_radius: f64,
    vortex_count: usize,
    dissipation: f64,
    dt: f64,
    time_scale: f64,
    view_mode: String,
    re: Vec<f64>,
    im: Vec<f64>,
    k2: Vec<f64>,
    xs: Vec<f64>,
    ys: Vec<f64>,
    norm: f64,
    energy: f64,
    peak: f64,
    vortices: usize,
    steps: u64,
    time: f64,
    dragging: bool,
    barrier_active: bool,
    barrier_x: f64,
    barrier_y: f64,
    display_max: f32,
    render_scratch: Vec<f32>,
}

impl GpeSim {
    pub const META: SimMeta = SimMeta {
        id: "gpe",
        name: "Bose-Einstein Condensate",
        category: "Quantum",
        description: "2D Gross-Pitaevskii equation solved via split-step Fourier. Imprint vortices, dark solitons, breathing modes, dipole oscillations, and quantum turbulence.",
        equation: "i ∂ψ/∂t = [-1/2 ∇² + g|ψ|² + V(r)] ψ",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut k2 = vec![0.0; N * N];
        let dk = std::f64::consts::TAU / L;
        for y in 0..N {
            let ky = if y <= N / 2 { y as f64 } else { y as f64 - N as f64 } * dk;
            for x in 0..N {
                let kx = if x <= N / 2 { x as f64 } else { x as f64 - N as f64 } * dk;
                k2[y * N + x] = kx * kx + ky * ky;
            }
        }
        let coord = |i: usize| (i as f64 + 0.5) * DX - 0.5 * L;
        let xs: Vec<f64> = (0..N).map(coord).collect();
        let ys: Vec<f64> = (0..N).map(coord).collect();
        let s = if seed == 0 { 1337 } else { seed };
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: s,
            rng: s ^ 0x9e37_79b9_7f4a_7c15,
            preset: "vortex_lattice".into(),
            g: 80.0,
            harmonic_trap: 1.0,
            trap_radius: 5.0,
            vortex_count: 4,
            dissipation: 0.0,
            dt: 0.02,
            time_scale: 1.0,
            view_mode: "density".into(),
            re: vec![0.0; N * N],
            im: vec![0.0; N * N],
            k2,
            xs,
            ys,
            norm: 1.0,
            energy: 0.0,
            peak: 0.0,
            vortices: 0,
            steps: 0,
            time: 0.0,
            dragging: false,
            barrier_active: false,
            barrier_x: 0.0,
            barrier_y: 0.0,
            display_max: 1.0,
            render_scratch: Vec::new(),
        };
        sim.reset();
        sim
    }

    fn rand(&mut self) -> f64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }

    fn trap_potential(&self, x: f64, y: f64) -> f64 {
        let r = (x * x + y * y).sqrt();
        let mut v = 0.5 * self.harmonic_trap * (r / self.trap_radius).powi(2);
        if self.barrier_active {
            let dx = x - self.barrier_x;
            let dy = y - self.barrier_y;
            v += 6.0 * (-(dx * dx + dy * dy) / (2.0 * 0.7 * 0.7)).exp();
        }
        v
    }

    fn imprint_vortex(&mut self, vx: f64, vy: f64, charge: f64) {
        let xi = 0.55;
        for y in 0..N {
            let dy = self.ys[y] - vy;
            for x in 0..N {
                let dx = self.xs[x] - vx;
                let r2 = dx * dx + dy * dy;
                let r = (r2 + 1e-12).sqrt();
                let amp = (r / xi).tanh();
                let ang = charge * dy.atan2(dx);
                let (s, c) = ang.sin_cos();
                let idx = y * N + x;
                let rr = self.re[idx] * amp;
                let ii = self.im[idx] * amp;
                self.re[idx] = rr * c - ii * s;
                self.im[idx] = rr * s + ii * c;
            }
        }
    }

    fn normalize(&mut self) {
        let s: f64 = self.re.iter().zip(&self.im).map(|(a, b)| a * a + b * b).sum();
        if s > 1e-12 {
            let scale = 1.0 / (s * DX * DX).sqrt();
            for i in 0..N * N {
                self.re[i] *= scale;
                self.im[i] *= scale;
            }
        }
    }

    fn reset(&mut self) {
        self.re.fill(0.0);
        self.im.fill(0.0);
        self.rng = self.seed ^ 0x9e37_79b9_7f4a_7c15;
        self.steps = 0;
        self.time = 0.0;
        self.barrier_active = false;
        self.dragging = false;
        let w = (self.trap_radius * 0.42).max(1.2);
        for y in 0..N {
            for x in 0..N {
                let gx = self.xs[x];
                let gy = self.ys[y];
                let r2 = gx * gx + gy * gy;
                let idx = y * N + x;
                self.re[idx] = (-r2 / (2.0 * w * w)).exp();
            }
        }
        match self.preset.as_str() {
            "dark_soliton" => {
                let sw = 0.85;
                for y in 0..N {
                    for x in 0..N {
                        let idx = y * N + x;
                        self.re[idx] *= (self.xs[x] / sw).tanh();
                    }
                }
            }
            "breathing_condensate" => {
                for y in 0..N {
                    for x in 0..N {
                        let gx = self.xs[x];
                        let gy = self.ys[y];
                        let r2 = gx * gx + gy * gy + 1e-6;
                        let idx = y * N + x;
                        self.re[idx] *= 1.0 + 0.18 * (gx * gx - gy * gy) / r2;
                    }
                }
            }
            "dipole_oscillation" => {
                let shift = self.trap_radius * 0.35;
                let w2 = (self.trap_radius * 0.32).max(1.0);
                for y in 0..N {
                    for x in 0..N {
                        let dx = self.xs[x] - shift;
                        let dy = self.ys[y];
                        self.re[y * N + x] = (-(dx * dx + dy * dy) / (2.0 * w2 * w2)).exp();
                    }
                }
            }
            "quantum_turbulence" => {
                for i in 0..N * N {
                    let ph = self.rand() * std::f64::consts::TAU;
                    let amp = 0.6 + 0.4 * self.rand();
                    let (s, c) = ph.sin_cos();
                    let rr = self.re[i] * amp;
                    self.re[i] = rr * c;
                    self.im[i] = rr * s;
                }
                let pairs = 6;
                for _ in 0..pairs {
                    let cx = (self.rand() - 0.5) * 5.0;
                    let cy = (self.rand() - 0.5) * 5.0;
                    let ang = self.rand() * std::f64::consts::TAU;
                    let d = 0.9;
                    self.imprint_vortex(cx - d * ang.cos(), cy - d * ang.sin(), 1.0);
                    self.imprint_vortex(cx + d * ang.cos(), cy + d * ang.sin(), -1.0);
                }
            }
            "vortex_lattice" => {
                let n = self.vortex_count.clamp(1, 16);
                let ring = self.trap_radius * 0.38;
                let side = (n as f64).sqrt().ceil().max(2.0) as usize;
                let spacing = ring * 1.15;
                let mut placed = 0;
                for iy in 0..side {
                    for ix in 0..side {
                        if placed >= n {
                            break;
                        }
                        let vx = (ix as f64 - (side as f64 - 1.0) * 0.5) * spacing;
                        let vy = (iy as f64 - (side as f64 - 1.0) * 0.5) * spacing;
                        self.imprint_vortex(vx, vy, 1.0);
                        placed += 1;
                    }
                }
            }
            _ => {}
        }
        self.normalize();
        self.update_diagnostics();
        self.display_max = (self.peak as f32).max(1e-3);
    }

    fn kinetic_step(&mut self, dt_step: f64) {
        fft2d(&mut self.re, &mut self.im, N, N, false);
        for i in 0..N * N {
            let ph = -0.5 * self.k2[i] * dt_step;
            let (s, c) = ph.sin_cos();
            let r = self.re[i];
            let im = self.im[i];
            self.re[i] = r * c - im * s;
            self.im[i] = r * s + im * c;
        }
        fft2d(&mut self.re, &mut self.im, N, N, true);
    }

    fn potential_step(&mut self, dt_step: f64) {
        let damp = (-self.dissipation * dt_step).exp();
        for y in 0..N {
            let gy = self.ys[y];
            for x in 0..N {
                let gx = self.xs[x];
                let idx = y * N + x;
                let r = self.re[idx];
                let im = self.im[idx];
                let rho = r * r + im * im;
                let v = self.trap_potential(gx, gy) + self.g * rho;
                let ph = -v * dt_step;
                let (s, c) = ph.sin_cos();
                self.re[idx] = (r * c - im * s) * damp;
                self.im[idx] = (r * s + im * c) * damp;
            }
        }
    }

    fn count_vortices(&self) -> usize {
        let mut count = 0usize;
        let tau = std::f64::consts::TAU;
        let half = std::f64::consts::PI;
        let wrap = |d: f64| {
            let mut v = d % tau;
            if v > half {
                v -= tau;
            } else if v < -half {
                v += tau;
            }
            v
        };
        let mut max_rho = 0.0f64;
        for i in 0..N * N {
            max_rho = max_rho.max(self.re[i] * self.re[i] + self.im[i] * self.im[i]);
        }
        let thresh = max_rho * 1e-4;
        for y in 0..N {
            let y1 = (y + 1) % N;
            for x in 0..N {
                let x1 = (x + 1) % N;
                let i00 = y * N + x;
                let i10 = y * N + x1;
                let i11 = y1 * N + x1;
                let i01 = y1 * N + x;
                let m = [i00, i10, i11, i01]
                    .iter()
                    .map(|&i| self.re[i] * self.re[i] + self.im[i] * self.im[i])
                    .fold(0.0f64, f64::max);
                if m < thresh {
                    continue;
                }
                let p = [i00, i10, i11, i01].map(|i| self.im[i].atan2(self.re[i]));
                let w = wrap(p[1] - p[0]) + wrap(p[2] - p[1]) + wrap(p[3] - p[2]) + wrap(p[0] - p[3]);
                if w.abs() > half {
                    count += 1;
                }
            }
        }
        count
    }

    fn update_diagnostics(&mut self) {
        let mut norm = 0.0;
        let mut peak = 0.0f64;
        let mut energy = 0.0;
        for y in 0..N {
            let ym = (y + N - 1) % N;
            let yp = (y + 1) % N;
            for x in 0..N {
                let xm = (x + N - 1) % N;
                let xp = (x + 1) % N;
                let idx = y * N + x;
                let r = self.re[idx];
                let im = self.im[idx];
                let rho = r * r + im * im;
                norm += rho;
                peak = peak.max(rho);
                let drx = (self.re[y * N + xp] - self.re[y * N + xm]) / (2.0 * DX);
                let dix = (self.im[y * N + xp] - self.im[y * N + xm]) / (2.0 * DX);
                let dry = (self.re[yp * N + x] - self.re[ym * N + x]) / (2.0 * DX);
                let diy = (self.im[yp * N + x] - self.im[ym * N + x]) / (2.0 * DX);
                let kin = 0.5 * (drx * drx + dix * dix + dry * dry + diy * diy);
                let pot = self.trap_potential(self.xs[x], self.ys[y]) * rho;
                let inter = 0.5 * self.g * rho * rho;
                energy += kin + pot + inter;
            }
        }
        self.norm = norm * DX * DX;
        self.energy = energy * DX * DX;
        self.peak = peak;
        self.vortices = self.count_vortices();
        self.display_max = (self.display_max * 0.9).max(self.peak as f32 * 1.05).max(1e-4);
    }

    fn inject_vortex_dipole(&mut self, gx: f64, gy: f64) {
        let d = 0.85;
        self.imprint_vortex(gx - d, gy, 1.0);
        self.imprint_vortex(gx + d, gy, -1.0);
        self.normalize();
        self.update_diagnostics();
    }
}

impl Simulation for GpeSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        GpeSim::reset(self);
    }

    fn step(&mut self, _dt: f32) {
        let dt_total = self.dt * self.time_scale;
        let half = 0.5 * dt_total;
        self.kinetic_step(half);
        self.potential_step(dt_total);
        self.kinetic_step(half);
        self.time += dt_total;
        self.steps += 1;
        self.update_diagnostics();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "nonlinearity" => {
                if let Some(v) = value.as_f64() {
                    self.g = v.clamp(0.0, 200.0);
                }
            }
            "harmonic_trap" => {
                if let Some(v) = value.as_f64() {
                    self.harmonic_trap = v.clamp(0.0, 2.0);
                }
            }
            "trap_radius" => {
                if let Some(v) = value.as_f64() {
                    self.trap_radius = v.clamp(1.0, 7.5);
                }
            }
            "vortex_count" => {
                if let Some(v) = value.as_i64() {
                    self.vortex_count = v.clamp(0, 16) as usize;
                }
            }
            "dissipation" => {
                if let Some(v) = value.as_f64() {
                    self.dissipation = v.clamp(0.0, 0.5);
                }
            }
            "dt" => {
                if let Some(v) = value.as_f64() {
                    self.dt = v.clamp(0.005, 0.08);
                }
            }
            "time_scale" => {
                if let Some(v) = value.as_f64() {
                    self.time_scale = v.clamp(0.1, 3.0);
                }
            }
            "view_mode" => {
                if let Some(v) = value.as_str() {
                    self.view_mode = if v == "phase" { "phase".into() } else { "density".into() };
                }
            }
            "seed" => {
                if let Some(v) = value.as_i64() {
                    self.seed = v.max(1) as u64;
                    self.rng = self.seed ^ 0x9e37_79b9_7f4a_7c15;
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "nonlinearity" => ParamValue::Float(self.g),
            "harmonic_trap" => ParamValue::Float(self.harmonic_trap),
            "trap_radius" => ParamValue::Float(self.trap_radius),
            "vortex_count" => ParamValue::Int(self.vortex_count as i64),
            "dissipation" => ParamValue::Float(self.dissipation),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "vortex_lattice" => {
                self.g = 80.0;
                self.harmonic_trap = 1.0;
                self.trap_radius = 5.0;
                self.vortex_count = 4;
                self.dissipation = 0.0;
            }
            "dark_soliton" => {
                self.g = 60.0;
                self.harmonic_trap = 1.0;
                self.trap_radius = 5.0;
                self.vortex_count = 0;
                self.dissipation = 0.0;
            }
            "breathing_condensate" => {
                self.g = 40.0;
                self.harmonic_trap = 1.4;
                self.trap_radius = 5.0;
                self.vortex_count = 0;
                self.dissipation = 0.0;
            }
            "dipole_oscillation" => {
                self.g = 35.0;
                self.harmonic_trap = 1.2;
                self.trap_radius = 5.0;
                self.vortex_count = 0;
                self.dissipation = 0.0;
            }
            "quantum_turbulence" => {
                self.g = 120.0;
                self.harmonic_trap = 1.2;
                self.trap_radius = 5.5;
                self.vortex_count = 12;
                self.dissipation = 0.0;
            }
            _ => {}
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let gx = ((x.clamp(0.0, (self.width - 1) as f32) / self.width as f32) as f64) * L - 0.5 * L;
        let gy = ((y.clamp(0.0, (self.height - 1) as f32) / self.height as f32) as f64) * L - 0.5 * L;
        match kind {
            PointerKind::Down => {
                if buttons & 2 != 0 {
                    self.inject_vortex_dipole(gx, gy);
                } else {
                    self.dragging = true;
                    self.barrier_active = true;
                    self.barrier_x = gx;
                    self.barrier_y = gy;
                }
            }
            PointerKind::Move => {
                if self.dragging {
                    self.barrier_x = gx;
                    self.barrier_y = gy;
                }
            }
            PointerKind::Up => {
                self.dragging = false;
                self.barrier_active = false;
            }
            PointerKind::Wheel => {}
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Norm (particles)".into(), format!("{:.4}", self.norm)),
            ("Energy".into(), format!("{:.4}", self.energy)),
            ("Peak Density".into(), format!("{:.4}", self.peak)),
            ("Vortices".into(), format!("{}", self.vortices)),
            ("Time".into(), format!("{:.2}", self.time)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Norm".into(), self.norm))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 || out.len() < w * h * 4 {
            return false;
        }
        let phase_mode = self.view_mode == "phase";
        let peak = self.peak.max(1e-9);
        let mut field = vec![0.0f32; N * N];
        for i in 0..N * N {
            if phase_mode {
                let rho = self.re[i] * self.re[i] + self.im[i] * self.im[i];
                let mask = (rho / (0.03 * peak)).min(1.0);
                field[i] = (self.im[i].atan2(self.re[i]) * mask) as f32;
            } else {
                field[i] = (self.re[i] * self.re[i] + self.im[i] * self.im[i]) as f32;
            }
        }
        self.render_scratch.resize(w * h, 0.0);
        if w == N && h == N {
            self.render_scratch.copy_from_slice(&field);
        } else {
            for y in 0..h {
                let sy = (y * N / h).min(N - 1);
                for x in 0..w {
                    let sx = (x * N / w).min(N - 1);
                    self.render_scratch[y * w + x] = field[sy * N + sx];
                }
            }
        }
        if phase_mode {
            let pi = std::f32::consts::PI;
            write_field(&self.render_scratch, w, h, out, colormap, -pi, pi);
        } else {
            let vmax = self.display_max.max(1e-4);
            write_field(&self.render_scratch, w, h, out, colormap, 0.0, vmax);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_conserved_and_density_nonuniform() {
        let mut sim = GpeSim::new(128, 128, 7);
        sim.apply_preset("vortex_lattice");
        let norm0 = sim.norm;
        for _ in 0..40 {
            sim.step(1.0 / 60.0);
        }
        let drift = ((sim.norm - norm0) / norm0).abs();
        assert!(drift < 0.01, "norm drifted by {drift}");
        assert!(sim.re.iter().chain(&sim.im).all(|v| v.is_finite()));
        let rho_min = sim.re.iter().zip(&sim.im).map(|(r, i)| r * r + i * i).fold(f64::INFINITY, f64::min);
        let rho_max = sim.re.iter().zip(&sim.im).map(|(r, i)| r * r + i * i).fold(0.0f64, f64::max);
        assert!(rho_max > rho_min * 2.0, "density should be non-uniform");
    }

    #[test]
    fn vortex_lattice_persists() {
        let mut sim = GpeSim::new(128, 128, 11);
        sim.apply_preset("vortex_lattice");
        let v0 = sim.vortices;
        assert!(v0 >= 2, "expected imprinted vortices, got {v0}");
        for _ in 0..25 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.vortices >= 1, "vortex lattice vanished: {}", sim.vortices);
        assert!(sim.peak > 0.0 && sim.peak.is_finite());
    }

    #[test]
    fn render_is_non_uniform_and_opaque() {
        let mut sim = GpeSim::new(160, 120, 3);
        sim.apply_preset("dipole_oscillation");
        for _ in 0..5 {
            sim.step(1.0 / 60.0);
        }
        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut buf, 160, 120, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        let non_uniform = buf.chunks_exact(4).any(|px| px[0] != buf[0] || px[1] != buf[1]);
        assert!(non_uniform, "render should be non-uniform");
        sim.set_param("view_mode", ParamValue::Str("phase".into()));
        assert!(sim.render_field(&mut buf, 160, 120, "viridis"));
    }

    #[test]
    fn presets_and_pointer_stay_finite() {
        let mut sim = GpeSim::new(128, 128, 42);
        for preset in [
            "vortex_lattice",
            "dark_soliton",
            "breathing_condensate",
            "dipole_oscillation",
            "quantum_turbulence",
        ] {
            sim.apply_preset(preset);
            for _ in 0..10 {
                sim.step(1.0 / 60.0);
            }
            assert!(sim.re.iter().chain(&sim.im).all(|v| v.is_finite()), "{preset} non-finite");
            assert!(sim.metrics().len() >= 5);
            assert!(sim.primary_metric().is_some());
        }
        sim.pointer(PointerKind::Down, 40.0, 40.0, 1);
        sim.pointer(PointerKind::Move, 60.0, 50.0, 1);
        sim.pointer(PointerKind::Up, 60.0, 50.0, 0);
        sim.pointer(PointerKind::Down, 80.0, 80.0, 2);
        for _ in 0..10 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.re.iter().chain(&sim.im).all(|v| v.is_finite()));
    }
}
