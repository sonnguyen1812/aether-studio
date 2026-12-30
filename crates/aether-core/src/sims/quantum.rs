use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::fft::fft2d;

const GRID: usize = 128;
const DOMAIN: f64 = 8.0;

const COLOR_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "magnitude", label: "Probability |ψ|²" },
    SelectOption { value: "phase", label: "Phase arg ψ" },
    SelectOption { value: "real", label: "Real Part Re ψ" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("hbar", "Planck ħ", 0.1, 2.0, 0.05, 0.5),
    ParamSpec::range("mass", "Mass m", 0.2, 4.0, 0.1, 1.0),
    ParamSpec::range("potential_strength", "Potential Scale", 0.0, 5.0, 0.05, 1.0),
    ParamSpec::range("barrier_height", "Barrier Height V₀", 0.0, 12.0, 0.25, 4.0),
    ParamSpec::range("barrier_width", "Barrier Width", 0.1, 0.8, 0.05, 0.5),
    ParamSpec::range("phase_kick", "Phase Kick Δk", -2.0, 2.0, 0.1, 0.0),
    ParamSpec::range("packet_width", "Packet Width σ", 0.3, 1.5, 0.05, 0.7),
    ParamSpec::range("dt", "Time Step", 0.005, 0.1, 0.005, 0.02),
    ParamSpec::range("time_scale", "Speed", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::select("color_mode", "Field View", "magnitude", COLOR_OPTIONS),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "free_packet", name: "Free Packet" },
    PresetSpec { id: "harmonic", name: "Harmonic Trap" },
    PresetSpec { id: "double_slit", name: "Double Slit" },
    PresetSpec { id: "barrier", name: "Barrier Tunneling" },
    PresetSpec { id: "resonant_double_barrier", name: "Resonant Double Barrier" },
    PresetSpec { id: "triple_slit", name: "Triple Slit" },
    PresetSpec { id: "vortex_pair", name: "Vortex Pair" },
];

pub struct QuantumSim {
    width: u32,
    height: u32,
    seed: u64,
    n: usize,
    dx: f64,
    k: Vec<f64>,
    potential: Vec<f64>,
    re: Vec<f64>,
    im: Vec<f64>,
    grid_field: Vec<f32>,
    render_buf: Vec<f32>,
    preset: String,
    hbar: f64,
    mass: f64,
    potential_strength: f64,
    barrier_height: f64,
    barrier_width: f64,
    phase_kick: f64,
    packet_width: f64,
    dt: f64,
    time_scale: f64,
    color_mode: String,
    norm: f64,
    kin_sum: f64,
    kinetic: f64,
    potential_energy: f64,
    energy: f64,
    cx: f64,
    cy: f64,
    rms_width: f64,
}

impl QuantumSim {
    pub const META: SimMeta = SimMeta {
        id: "quantum",
        name: "Quantum Wave Packet",
        category: "Quantum",
        description: "2D Schrödinger evolution via split-step Fourier propagation. Send Gaussian packets through double slits, tunnel across barriers, orbit in a harmonic trap, or paint new wave packets with the pointer.",
        equation: "iℏ ∂ψ/∂t = [-(ℏ²/2m)∇² + V(x,y)] ψ",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "cyanotype",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let n = GRID;
        let dx = 2.0 * DOMAIN / n as f64;
        let dk = std::f64::consts::TAU / (n as f64 * dx);
        let mut k = vec![0.0; n];
        for (i, kv) in k.iter_mut().enumerate() {
            let m = if i <= n / 2 { i as f64 } else { i as f64 - n as f64 };
            *kv = m * dk;
        }
        let len = n * n;
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed },
            n,
            dx,
            k,
            potential: vec![0.0; len],
            re: vec![0.0; len],
            im: vec![0.0; len],
            grid_field: vec![0.0; len],
            render_buf: Vec::new(),
            preset: "free_packet".into(),
            hbar: 0.5,
            mass: 1.0,
            potential_strength: 0.0,
            barrier_height: 4.0,
            barrier_width: 0.5,
            phase_kick: 0.0,
            packet_width: 0.7,
            dt: 0.02,
            time_scale: 1.0,
            color_mode: "magnitude".into(),
            norm: 1.0,
            kin_sum: 0.0,
            kinetic: 0.0,
            potential_energy: 0.0,
            energy: 0.0,
            cx: 0.0,
            cy: 0.0,
            rms_width: 0.0,
        };
        sim.reset();
        sim
    }

    fn rebuild_potential(&mut self) {
        let n = self.n;
        let half = n as f64 * 0.5;
        let dx = self.dx;
        let strength = self.potential_strength;
        let barrier = self.barrier_height * strength;
        let half_w = 0.5 * self.barrier_width;
        let preset = self.preset.as_str();
        for j in 0..n {
            let y = (j as f64 - half) * dx;
            let row = j * n;
            for i in 0..n {
                let x = (i as f64 - half) * dx;
                let v = match preset {
                    "harmonic" => 0.5 * strength * (x * x + y * y),
                    "double_slit" => {
                        if x.abs() < half_w {
                            let open = (y - 1.0).abs() < 0.45 || (y + 1.0).abs() < 0.45;
                            if open { 0.0 } else { barrier }
                        } else {
                            0.0
                        }
                    }
                    "triple_slit" => {
                        if x.abs() < half_w {
                            let open = y.abs() < 0.35
                                || (y - 1.2).abs() < 0.35
                                || (y + 1.2).abs() < 0.35;
                            if open { 0.0 } else { barrier }
                        } else {
                            0.0
                        }
                    }
                    "barrier" => {
                        if x.abs() < half_w { barrier } else { 0.0 }
                    }
                    "resonant_double_barrier" => {
                        if (x.abs() - 0.7).abs() < half_w { barrier } else { 0.0 }
                    }
                    _ => 0.0,
                };
                self.potential[row + i] = v;
            }
        }
    }

    fn add_packet(&mut self, x0: f64, y0: f64, sigma: f64, kx: f64, ky: f64, amp: f64) {
        let n = self.n;
        let half = n as f64 * 0.5;
        let dx_step = self.dx;
        let inv_2s2 = 1.0 / (2.0 * sigma * sigma);
        for j in 0..n {
            let y = (j as f64 - half) * dx_step;
            let dy = y - y0;
            let row = j * n;
            for i in 0..n {
                let x = (i as f64 - half) * dx_step;
                let dx = x - x0;
                let g = amp * (-(dx * dx + dy * dy) * inv_2s2).exp();
                let (s, c) = (kx * x + ky * y).sin_cos();
                self.re[row + i] += g * c;
                self.im[row + i] += g * s;
            }
        }
    }

    fn add_vortex(&mut self, x0: f64, y0: f64, sigma: f64, charge: f64, kx: f64, ky: f64, amp: f64) {
        let n = self.n;
        let half = n as f64 * 0.5;
        let dx_step = self.dx;
        let inv_2s2 = 1.0 / (2.0 * sigma * sigma);
        let inv_s = 1.0 / sigma;
        for j in 0..n {
            let y = (j as f64 - half) * dx_step;
            let dy = y - y0;
            let row = j * n;
            for i in 0..n {
                let x = (i as f64 - half) * dx_step;
                let dx = x - x0;
                let g = amp * inv_s * (-(dx * dx + dy * dy) * inv_2s2).exp();
                let (s, c) = (kx * x + ky * y).sin_cos();
                let br = g * dx;
                let bi = g * charge * dy;
                self.re[row + i] += br * c - bi * s;
                self.im[row + i] += br * s + bi * c;
            }
        }
    }

    fn measure_spectral_kinetic(&mut self) {
        let n = self.n;
        let mut re = self.re.clone();
        let mut im = self.im.clone();
        fft2d(&mut re, &mut im, n, n, false);
        let mut sum = 0.0;
        for j in 0..n {
            let ky2 = self.k[j] * self.k[j];
            let row = j * n;
            for i in 0..n {
                let k2 = self.k[i] * self.k[i] + ky2;
                let idx = row + i;
                sum += k2 * (re[idx] * re[idx] + im[idx] * im[idx]);
            }
        }
        let parseval = self.dx * self.dx / ((n * n) as f64);
        self.kin_sum = parseval * sum;
        self.kinetic = (self.hbar * self.hbar) / (2.0 * self.mass) * self.kin_sum;
    }

    fn measure_real(&mut self) {
        let n = self.n;
        let dx = self.dx;
        let dx2 = dx * dx;
        let half = n as f64 * 0.5;
        let mut norm = 0.0;
        let mut mx = 0.0;
        let mut my = 0.0;
        let mut pot = 0.0;
        for j in 0..n {
            let y = (j as f64 - half) * dx;
            let row = j * n;
            for i in 0..n {
                let x = (i as f64 - half) * dx;
                let idx = row + i;
                let p = (self.re[idx] * self.re[idx] + self.im[idx] * self.im[idx]) * dx2;
                norm += p;
                mx += p * x;
                my += p * y;
                pot += p * self.potential[idx];
            }
        }
        let inv_norm = if norm > 1e-15 { 1.0 / norm } else { 0.0 };
        let cx = mx * inv_norm;
        let cy = my * inv_norm;
        let mut var = 0.0;
        for j in 0..n {
            let y = (j as f64 - half) * dx - cy;
            let row = j * n;
            for i in 0..n {
                let x = (i as f64 - half) * dx - cx;
                let idx = row + i;
                let p = (self.re[idx] * self.re[idx] + self.im[idx] * self.im[idx]) * dx2;
                var += p * (x * x + y * y);
            }
        }
        self.norm = norm;
        self.cx = cx;
        self.cy = cy;
        self.rms_width = (var * inv_norm).max(0.0).sqrt();
        self.potential_energy = pot;
        self.energy = self.kinetic + self.potential_energy;
    }

    fn update_energy(&mut self) {
        self.kinetic = (self.hbar * self.hbar) / (2.0 * self.mass) * self.kin_sum;
        self.energy = self.kinetic + self.potential_energy;
    }
}

impl Simulation for QuantumSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        let n = self.n;
        let len = n * n;
        self.re.clear();
        self.re.resize(len, 0.0);
        self.im.clear();
        self.im.resize(len, 0.0);
        self.rebuild_potential();

        let sigma = self.packet_width;
        match self.preset.as_str() {
            "harmonic" => {
                self.add_packet(2.2, 0.8, sigma, 0.0, 0.0, 1.0);
            }
            "double_slit" => {
                self.add_packet(-3.2, 0.0, sigma * 1.1, 5.0, 0.0, 1.0);
            }
            "barrier" | "resonant_double_barrier" => {
                self.add_packet(-3.2, 0.0, sigma, 3.2, 0.0, 1.0);
            }
            "triple_slit" => {
                self.add_packet(-3.2, 0.0, sigma * 1.1, 5.0, 0.0, 1.0);
            }
            "vortex_pair" => {
                self.add_vortex(-1.8, 0.0, sigma * 1.2, 1.0, 0.0, 0.0, 1.0);
                self.add_vortex(1.8, 0.0, sigma * 1.2, -1.0, 0.0, 0.0, 1.0);
            }
            _ => {
                self.add_packet(-3.0, 0.0, sigma, 3.0, 0.6, 1.0);
            }
        }

        let dx2 = self.dx * self.dx;
        let mut norm = 0.0;
        for idx in 0..len {
            norm += self.re[idx] * self.re[idx] + self.im[idx] * self.im[idx];
        }
        norm *= dx2;
        if norm > 1e-15 {
            let scale = 1.0 / norm.sqrt();
            for r in &mut self.re {
                *r *= scale;
            }
            for i in &mut self.im {
                *i *= scale;
            }
        }

        let gphase = (self.seed as f64 * 0.618_033_988_749_894_9).fract() * std::f64::consts::TAU;
        if gphase != 0.0 {
            let (gs, gc) = gphase.sin_cos();
            for idx in 0..len {
                let r = self.re[idx];
                let i = self.im[idx];
                self.re[idx] = r * gc - i * gs;
                self.im[idx] = r * gs + i * gc;
            }
        }

        let pk = self.phase_kick;
        if pk != 0.0 {
            let half = n as f64 * 0.5;
            for j in 0..n {
                let row = j * n;
                for i in 0..n {
                    let x = (i as f64 - half) * self.dx;
                    let (s, c) = (pk * x).sin_cos();
                    let idx = row + i;
                    let r = self.re[idx];
                    let im = self.im[idx];
                    self.re[idx] = r * c - im * s;
                    self.im[idx] = r * s + im * c;
                }
            }
        }

        self.measure_spectral_kinetic();
        self.measure_real();
    }

    fn step(&mut self, _dt: f32) {
        let dt = self.dt * self.time_scale;
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        let n = self.n;
        let len = n * n;
        let hbar = self.hbar;
        let half = 0.5 * dt / hbar;

        for idx in 0..len {
            let ang = -self.potential[idx] * half;
            let (s, c) = ang.sin_cos();
            let r = self.re[idx];
            let i = self.im[idx];
            self.re[idx] = r * c - i * s;
            self.im[idx] = r * s + i * c;
        }

        fft2d(&mut self.re, &mut self.im, n, n, false);

        let dx = self.dx;
        let kin_coeff = (hbar * hbar) / (2.0 * self.mass);
        let parseval = dx * dx / (len as f64);
        let phase_coeff = -kin_coeff * dt / hbar;
        let mut kin_sum = 0.0;
        for j in 0..n {
            let ky2 = self.k[j] * self.k[j];
            let row = j * n;
            for i in 0..n {
                let k2 = self.k[i] * self.k[i] + ky2;
                let idx = row + i;
                let r = self.re[idx];
                let im = self.im[idx];
                kin_sum += k2 * (r * r + im * im);
                let ang = phase_coeff * k2;
                let (s, c) = ang.sin_cos();
                self.re[idx] = r * c - im * s;
                self.im[idx] = r * s + im * c;
            }
        }
        self.kin_sum = parseval * kin_sum;
        self.kinetic = kin_coeff * self.kin_sum;

        fft2d(&mut self.re, &mut self.im, n, n, true);

        for idx in 0..len {
            let ang = -self.potential[idx] * half;
            let (s, c) = ang.sin_cos();
            let r = self.re[idx];
            let i = self.im[idx];
            self.re[idx] = r * c - i * s;
            self.im[idx] = r * s + i * c;
        }

        self.measure_real();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => {
                if let Some(s) = value.as_str() {
                    self.apply_preset(s);
                }
            }
            "hbar" => {
                if let Some(v) = value.as_f64() {
                    self.hbar = v.clamp(0.1, 2.0);
                    self.update_energy();
                }
            }
            "mass" => {
                if let Some(v) = value.as_f64() {
                    self.mass = v.clamp(0.2, 4.0);
                    self.update_energy();
                }
            }
            "potential_strength" => {
                if let Some(v) = value.as_f64() {
                    self.potential_strength = v.clamp(0.0, 5.0);
                    self.rebuild_potential();
                    self.measure_real();
                }
            }
            "barrier_height" => {
                if let Some(v) = value.as_f64() {
                    self.barrier_height = v.clamp(0.0, 12.0);
                    self.rebuild_potential();
                    self.measure_real();
                }
            }
            "barrier_width" => {
                if let Some(v) = value.as_f64() {
                    self.barrier_width = v.clamp(0.1, 0.8);
                    self.rebuild_potential();
                    self.measure_real();
                }
            }
            "phase_kick" => {
                if let Some(v) = value.as_f64() {
                    self.phase_kick = v.clamp(-2.0, 2.0);
                    self.reset();
                }
            }
            "packet_width" => {
                if let Some(v) = value.as_f64() {
                    self.packet_width = v.clamp(0.3, 1.5);
                    self.reset();
                }
            }
            "dt" => {
                if let Some(v) = value.as_f64() {
                    self.dt = v.clamp(0.005, 0.1);
                }
            }
            "time_scale" => {
                if let Some(v) = value.as_f64() {
                    self.time_scale = v.clamp(0.1, 4.0);
                }
            }
            "color_mode" => {
                if let Some(s) = value.as_str() {
                    if matches!(s, "magnitude" | "phase" | "real") {
                        self.color_mode = s.to_string();
                    }
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "hbar" => ParamValue::Float(self.hbar),
            "mass" => ParamValue::Float(self.mass),
            "potential_strength" => ParamValue::Float(self.potential_strength),
            "barrier_height" => ParamValue::Float(self.barrier_height),
            "barrier_width" => ParamValue::Float(self.barrier_width),
            "phase_kick" => ParamValue::Float(self.phase_kick),
            "packet_width" => ParamValue::Float(self.packet_width),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "color_mode" => ParamValue::Str(self.color_mode.clone()),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "harmonic" => {
                self.hbar = 0.5;
                self.mass = 1.0;
                self.potential_strength = 1.0;
                self.barrier_height = 4.0;
                self.barrier_width = 0.5;
                self.phase_kick = 0.0;
                self.packet_width = 0.7;
                self.dt = 0.02;
                self.time_scale = 1.0;
                self.color_mode = "magnitude".into();
            }
            "double_slit" => {
                self.hbar = 0.5;
                self.mass = 1.0;
                self.potential_strength = 1.0;
                self.barrier_height = 8.0;
                self.barrier_width = 0.5;
                self.phase_kick = 0.0;
                self.packet_width = 0.7;
                self.dt = 0.015;
                self.time_scale = 1.0;
                self.color_mode = "magnitude".into();
            }
            "barrier" => {
                self.hbar = 0.5;
                self.mass = 1.0;
                self.potential_strength = 1.0;
                self.barrier_height = 3.0;
                self.barrier_width = 0.5;
                self.phase_kick = 0.0;
                self.packet_width = 0.7;
                self.dt = 0.015;
                self.time_scale = 1.0;
                self.color_mode = "magnitude".into();
            }
            "vortex_pair" => {
                self.hbar = 0.5;
                self.mass = 1.0;
                self.potential_strength = 0.0;
                self.barrier_height = 4.0;
                self.barrier_width = 0.5;
                self.phase_kick = 0.0;
                self.packet_width = 0.7;
                self.dt = 0.02;
                self.time_scale = 1.0;
                self.color_mode = "phase".into();
            }
            "resonant_double_barrier" => {
                self.hbar = 0.5;
                self.mass = 1.0;
                self.potential_strength = 1.0;
                self.barrier_height = 6.0;
                self.barrier_width = 0.5;
                self.phase_kick = 0.0;
                self.packet_width = 0.7;
                self.dt = 0.015;
                self.time_scale = 1.0;
                self.color_mode = "magnitude".into();
            }
            "triple_slit" => {
                self.hbar = 0.5;
                self.mass = 1.0;
                self.potential_strength = 1.0;
                self.barrier_height = 8.0;
                self.barrier_width = 0.5;
                self.phase_kick = 0.0;
                self.packet_width = 0.7;
                self.dt = 0.015;
                self.time_scale = 1.0;
                self.color_mode = "magnitude".into();
            }
            _ => {
                self.preset = "free_packet".into();
                self.hbar = 0.5;
                self.mass = 1.0;
                self.potential_strength = 0.0;
                self.barrier_height = 4.0;
                self.barrier_width = 0.5;
                self.phase_kick = 0.0;
                self.packet_width = 0.7;
                self.dt = 0.02;
                self.time_scale = 1.0;
                self.color_mode = "magnitude".into();
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let inject = match kind {
            PointerKind::Down => true,
            PointerKind::Move => buttons != 0,
            _ => false,
        };
        if !inject {
            return;
        }
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        let wx = ((x / w) * 2.0 - 1.0).clamp(-1.0, 1.0) as f64 * DOMAIN;
        let wy = (1.0 - (y / h) * 2.0).clamp(-1.0, 1.0) as f64 * DOMAIN;
        let amp = if kind == PointerKind::Down { 0.45 } else { 0.08 };
        let sigma = 0.45;
        let n = self.n;
        let half = n as f64 * 0.5;
        let dx_step = self.dx;
        let inv_2s2 = 1.0 / (2.0 * sigma * sigma);
        let cutoff = 9.0 * sigma * sigma;
        for j in 0..n {
            let gy = (j as f64 - half) * dx_step;
            let dy = gy - wy;
            let row = j * n;
            for i in 0..n {
                let gx = (i as f64 - half) * dx_step;
                let dx = gx - wx;
                let r2 = dx * dx + dy * dy;
                if r2 > cutoff {
                    continue;
                }
                let g = amp * (-r2 * inv_2s2).exp();
                let (s, c) = (2.0 * dx).sin_cos();
                self.re[row + i] += g * c;
                self.im[row + i] += g * s;
            }
        }
        self.measure_spectral_kinetic();
        self.measure_real();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let n = self.n;
        let dx = self.dx;
        let half = n as f64 * 0.5;
        let x0 = if self.preset == "resonant_double_barrier" {
            0.8 + 0.5 * self.barrier_width
        } else {
            0.5 * self.barrier_width + 0.1
        };
        let mut passed = 0.0;
        for j in 0..n {
            let row = j * n;
            for i in 0..n {
                let x = (i as f64 - half) * dx;
                if x > x0 {
                    let idx = row + i;
                    passed += self.re[idx] * self.re[idx] + self.im[idx] * self.im[idx];
                }
            }
        }
        let transmitted = if self.norm > 1e-15 {
            passed * dx * dx / self.norm
        } else {
            0.0
        };
        vec![
            ("Norm ⟨ψ|ψ⟩".into(), format!("{:.6}", self.norm)),
            ("Energy ⟨H⟩".into(), format!("{:.4}", self.energy)),
            ("Kinetic E".into(), format!("{:.4}", self.kinetic)),
            ("Potential E".into(), format!("{:.4}", self.potential_energy)),
            ("Centroid".into(), format!("({:.2}, {:.2})", self.cx, self.cy)),
            ("Width σ".into(), format!("{:.3}", self.rms_width)),
            ("Transmitted".into(), format!("{:.4}", transmitted)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Width σ".into(), self.rms_width))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 || out.len() < w * h * 4 {
            return false;
        }
        let n = self.n;
        let n_f = n as f64;
        let mode = self.color_mode.as_str();
        let mut max_val = 0.0f32;
        for j in 0..n {
            let row = j * n;
            for i in 0..n {
                let idx = row + i;
                let r = self.re[idx] as f32;
                let im = self.im[idx] as f32;
                let val = match mode {
                    "phase" => im.atan2(r),
                    "real" => r,
                    _ => r * r + im * im,
                };
                self.grid_field[idx] = val;
                let a = val.abs();
                if a > max_val {
                    max_val = a;
                }
            }
        }
        let (min, max) = match mode {
            "phase" => (-std::f32::consts::PI, std::f32::consts::PI),
            "real" => {
                let m = max_val.max(1e-9);
                (-m, m)
            }
            _ => (0.0, max_val.max(1e-9)),
        };

        if self.render_buf.len() != w * h {
            self.render_buf.resize(w * h, 0.0);
        }
        if mode == "phase" {
            for py in 0..h {
                let j = (((1.0 - (py as f64 + 0.5) / h as f64) * n_f).floor() as usize).min(n - 1);
                let grid_row = j * n;
                let out_row = py * w;
                for px in 0..w {
                    let i = ((((px as f64 + 0.5) / w as f64) * n_f).floor() as usize).min(n - 1);
                    self.render_buf[out_row + px] = self.grid_field[grid_row + i];
                }
            }
        } else {
            for py in 0..h {
                let gy = ((1.0 - (py as f64 + 0.5) / h as f64) * n_f - 0.5)
                    .clamp(0.0, (n - 1) as f64);
                let j0 = gy.floor() as usize;
                let j1 = (j0 + 1).min(n - 1);
                let fy = (gy - j0 as f64) as f32;
                let out_row = py * w;
                let row0 = j0 * n;
                let row1 = j1 * n;
                for px in 0..w {
                    let gx = (((px as f64 + 0.5) / w as f64) * n_f - 0.5)
                        .clamp(0.0, (n - 1) as f64);
                    let i0 = gx.floor() as usize;
                    let i1 = (i0 + 1).min(n - 1);
                    let fx = (gx - i0 as f64) as f32;
                    let v00 = self.grid_field[row0 + i0];
                    let v10 = self.grid_field[row0 + i1];
                    let v01 = self.grid_field[row1 + i0];
                    let v11 = self.grid_field[row1 + i1];
                    let top = v00 + (v10 - v00) * fx;
                    let bot = v01 + (v11 - v01) * fx;
                    self.render_buf[out_row + px] = top + (bot - top) * fy;
                }
            }
        }

        write_field(&self.render_buf, w, h, out, colormap, min, max);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_and_energy_conserved() {
        let mut sim = QuantumSim::new(800, 600, 1337);
        sim.apply_preset("harmonic");
        let norm0 = sim.norm;
        let energy0 = sim.energy;
        assert!((norm0 - 1.0).abs() < 1e-6, "initial norm {norm0}");
        assert!(energy0.is_finite() && energy0 > 0.0);
        for _ in 0..200 {
            sim.step(1.0 / 60.0);
        }
        let norm_drift = (sim.norm - norm0).abs();
        assert!(norm_drift < 1e-4, "norm drift too high: {norm_drift}");
        let energy_drift = ((sim.energy - energy0) / energy0).abs();
        assert!(energy_drift < 1e-2, "energy drift too high: {energy_drift}");
    }

    #[test]
    fn free_packet_disperses_and_moves() {
        let mut sim = QuantumSim::new(800, 600, 1337);
        sim.apply_preset("free_packet");
        assert!(sim.potential_energy.abs() < 1e-12);
        let width0 = sim.rms_width;
        let cx0 = sim.cx;
        let cy0 = sim.cy;
        for _ in 0..120 {
            sim.step(1.0 / 60.0);
        }
        // Group velocity v = hbar*k/m = (1.5, 0.3); t = 2.4.
        assert!((sim.cx - (cx0 + 3.6)).abs() < 0.35, "centroid x = {}", sim.cx);
        assert!((sim.cy - (cy0 + 0.72)).abs() < 0.3, "centroid y = {}", sim.cy);
        assert!(
            sim.rms_width > width0 * 1.4,
            "packet did not disperse: {width0} -> {}",
            sim.rms_width
        );
        assert!((sim.norm - 1.0).abs() < 1e-4, "norm drift: {}", sim.norm);
    }

    #[test]
    fn harmonic_trap_confines_packet() {
        let mut sim = QuantumSim::new(800, 600, 1337);
        sim.apply_preset("harmonic");
        let r0 = sim.cx.hypot(sim.cy);
        let mut min_r = f64::INFINITY;
        let mut max_r: f64 = 0.0;
        let mut max_w: f64 = 0.0;
        for _ in 0..350 {
            sim.step(1.0 / 60.0);
            let r = sim.cx.hypot(sim.cy);
            min_r = min_r.min(r);
            max_r = max_r.max(r);
            max_w = max_w.max(sim.rms_width);
        }
        assert!(max_r < 4.0, "packet escaped harmonic trap: max r = {max_r}");
        assert!(min_r < 1.0, "centroid did not oscillate: min r = {min_r} (r0 = {r0})");
        assert!(max_w < 1.2, "packet spread in harmonic trap: {max_w}");
        assert!(max_w > 0.4, "width collapsed unrealistically: {max_w}");
        assert!((sim.norm - 1.0).abs() < 1e-4, "norm drift: {}", sim.norm);
    }

    #[test]
    fn presets_potentials_render_and_pointer_injects() {
        for preset in ["free_packet", "harmonic", "double_slit", "barrier", "vortex_pair"] {
            let mut sim = QuantumSim::new(320, 240, 42);
            sim.apply_preset(preset);
            assert!((sim.norm - 1.0).abs() < 1e-4, "norm not 1 for {preset}");
            sim.step(1.0 / 60.0);
            sim.step(1.0 / 60.0);
            assert!(sim.energy.is_finite(), "non-finite energy for {preset}");
            let mut out = vec![0u8; 320 * 240 * 4];
            assert!(sim.render_field(&mut out, 320, 240, "cyanotype"));
            assert!(out.iter().skip(3).step_by(4).all(|&a| a == 255));
            let first = [out[0], out[1], out[2]];
            assert!(out.chunks_exact(4).any(|px| [px[0], px[1], px[2]] != first));
        }

        let mut sim = QuantumSim::new(320, 240, 42);
        sim.apply_preset("double_slit");
        let n = sim.n;
        let wall = sim.potential[(n / 2) * n + (n / 2)];
        let slit = sim.potential[(n / 2 + 8) * n + (n / 2)];
        assert!(wall > 0.0, "double-slit barrier missing: {wall}");
        assert_eq!(slit, 0.0, "double-slit aperture blocked: {slit}");

        let mut sim = QuantumSim::new(320, 240, 42);
        sim.apply_preset("free_packet");
        let norm0 = sim.norm;
        sim.pointer(PointerKind::Down, 160.0, 120.0, 1);
        assert!(sim.norm > norm0 + 0.02, "pointer did not inject packet: {}", sim.norm);

        let mut out = vec![0u8; 160 * 120 * 4];
        sim.set_param("color_mode", ParamValue::Str("phase".into()));
        assert!(sim.render_field(&mut out, 160, 120, "copper"));
        sim.set_param("color_mode", ParamValue::Str("real".into()));
        assert!(sim.render_field(&mut out, 160, 120, "cyanotype"));
    }

    #[test]
    fn new_barrier_presets_and_controls_work() {
        let mut sim = QuantumSim::new(320, 240, 7);
        sim.apply_preset("resonant_double_barrier");
        let n = sim.n;
        let well = sim.potential[(n / 2) * n + (n / 2)];
        let left = sim.potential[(n / 2) * n + (n / 2 - 5)];
        let right = sim.potential[(n / 2) * n + (n / 2 + 5)];
        assert_eq!(well, 0.0, "resonant well should be open");
        assert!(left > 0.0 && right > 0.0, "double barriers missing: {left}, {right}");

        sim.apply_preset("triple_slit");
        let center = sim.potential[(n / 2) * n + (n / 2)];
        let wall = sim.potential[(n / 2 + 4) * n + (n / 2)];
        let outer = sim.potential[(n / 2 + 10) * n + (n / 2)];
        assert_eq!(center, 0.0, "center slit blocked");
        assert!(wall > 0.0, "triple-slit wall missing");
        assert_eq!(outer, 0.0, "outer slit blocked");

        sim.set_param("barrier_width", ParamValue::Float(0.8));
        sim.set_param("phase_kick", ParamValue::Float(0.5));
        assert!((sim.barrier_width - 0.8).abs() < 1e-9);
        assert!((sim.phase_kick - 0.5).abs() < 1e-9);
        for _ in 0..20 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.energy.is_finite());
        let metrics = sim.metrics();
        assert!(metrics.iter().any(|(k, _)| k == "Transmitted"));
    }
}
