use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const GRID_N: usize = 96;

const DYNAMICS_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "metropolis", label: "Metropolis" },
    SelectOption { value: "checkerboard", label: "Checkerboard" },
    SelectOption { value: "kawasaki", label: "Kawasaki" },
    SelectOption { value: "wolff", label: "Wolff Cluster" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("temperature", "Temperature", 0.2, 5.0, 0.01, 2.269, "J/kB"),
    ParamSpec::range_unit("field", "External Field", -1.0, 1.0, 0.01, 0.0, "h"),
    ParamSpec::range_unit("coupling", "Coupling", 0.2, 2.0, 0.05, 1.0, "J"),
    ParamSpec::range_unit("disorder", "J Disorder", 0.0, 1.0, 0.02, 0.0, "sigma"),
    ParamSpec::range_unit("sweep_speed", "Sweep Speed", 1.0, 24.0, 1.0, 6.0, "sweeps/f"),
    ParamSpec::range_unit("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0, ""),
    ParamSpec::select("dynamics_mode", "Dynamics", "checkerboard", DYNAMICS_OPTIONS),
    ParamSpec::toggle("show_domain_walls", "Domain Walls", true),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "ferromagnetic", name: "Ferromagnetic" },
    PresetSpec { id: "critical", name: "Critical Point (Tc=2.269)" },
    PresetSpec { id: "quench", name: "First-Order Quench" },
    PresetSpec { id: "domain_wall", name: "Domain Wall" },
    PresetSpec { id: "wolff_critical", name: "Wolff Critical" },
    PresetSpec { id: "spin_glass", name: "Spin Glass (Random J)" },
    PresetSpec { id: "paramagnetic", name: "Paramagnet" },
    PresetSpec { id: "nucleation", name: "Nucleation" },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum InitKind { Random, Ordered, DomainWall, Nucleation }

#[derive(Clone, Copy, PartialEq, Eq)]
enum DynamicsMode { Metropolis, Checkerboard, Kawasaki, Wolff }

pub struct IsingSim {
    width: u32, height: u32, n: usize,
    spins: Vec<i8>, bonds: Vec<f64>, seed: u64, rng: u64,
    temperature: f64, field: f64, coupling: f64, disorder: f64, sweep_speed: f64,
    dynamics: DynamicsMode, show_domain_walls: bool, init_kind: InitKind,
    acc: f64, mag: f64, energy: f64, wall_fraction: f64,
    // Running thermodynamic accumulators
    obs_samples: u64, sum_e: f64, sum_e2: f64, sum_m: f64, sum_m2: f64, sum_m4: f64,
    cv: f64, chi: f64, binder_u4: f64, accept_rate: f64, acc_attempts: u64, acc_accepts: u64,
    painted: Vec<bool>, dragging: bool,
}

impl IsingSim {
    pub const META: SimMeta = SimMeta {
        id: "ising",
        name: "Ising Model",
        category: "Statistical",
        description: "2D Ising Monte Carlo with Metropolis, checkerboard, Kawasaki, and Wolff cluster dynamics, bond disorder, running Cv/chi/Binder observables, and domain-wall overlay.",
        equation: "E = -sum J_ij s_i s_j - H sum s_i,  P = min(1, exp(-dE/T))",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let n = GRID_N;
        let mut sim = Self {
            width: width.max(64), height: height.max(64), n,
            spins: vec![0; n * n], bonds: vec![1.0; n * n], seed: seed.max(1), rng: 0,
            temperature: 2.269, field: 0.0, coupling: 1.0, disorder: 0.0, sweep_speed: 6.0,
            dynamics: DynamicsMode::Checkerboard, show_domain_walls: true,
            init_kind: InitKind::Random, acc: 0.0, mag: 0.0, energy: 0.0, wall_fraction: 0.0,
            obs_samples: 0, sum_e: 0.0, sum_e2: 0.0, sum_m: 0.0, sum_m2: 0.0, sum_m4: 0.0,
            cv: 0.0, chi: 0.0, binder_u4: 0.0, accept_rate: 0.0, acc_attempts: 0, acc_accepts: 0,
            painted: vec![false; n * n], dragging: false,
        };
        sim.reset();
        sim
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn next_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64)) }

    fn rebuild_bonds(&mut self) {
        let n = self.n;
        let total = n * n;
        if self.disorder <= 0.0 {
            self.bonds.fill(self.coupling);
            return;
        }
        for idx in 0..total {
            let g = (self.next_f64() * 2.0 - 1.0) * self.disorder;
            self.bonds[idx] = self.coupling * (1.0 + g);
        }
    }

    fn reset_observables(&mut self) {
        self.obs_samples = 0; self.sum_e = 0.0; self.sum_e2 = 0.0;
        self.sum_m = 0.0; self.sum_m2 = 0.0; self.sum_m4 = 0.0;
        self.cv = 0.0; self.chi = 0.0; self.binder_u4 = 0.0;
        self.accept_rate = 0.0; self.acc_attempts = 0; self.acc_accepts = 0;
    }

    fn local_bond(&self, idx: usize) -> f64 {
        self.bonds[idx]
    }

    fn metropolis_flip(&mut self, i: usize, j: usize) -> bool {
        let n = self.n;
        let idx = i * n + j;
        let s = self.spins[idx] as f64;
        let j_avg = 0.25 * (self.bonds[idx]
            + self.bonds[((i + n - 1) % n) * n + j]
            + self.bonds[i * n + (j + n - 1) % n]
            + self.bonds[((i + 1) % n) * n + j]);
        let nbr = (self.spins[((i + n - 1) % n) * n + j] as i32
            + self.spins[((i + 1) % n) * n + j] as i32
            + self.spins[i * n + (j + n - 1) % n] as i32
            + self.spins[i * n + (j + 1) % n] as i32) as f64;
        let de = 2.0 * s * (j_avg * nbr + self.field);
        let t = self.temperature.max(0.05);
        self.acc_attempts += 1;
        if de <= 0.0 || self.next_f64() < (-de / t).exp() {
            self.spins[idx] = -self.spins[idx];
            self.acc_accepts += 1;
            true
        } else {
            false
        }
    }

    fn kawasaki_swap(&mut self, i1: usize, j1: usize, i2: usize, j2: usize) -> bool {
        let n = self.n;
        let idx1 = i1 * n + j1;
        let idx2 = i2 * n + j2;
        if idx1 == idx2 || self.spins[idx1] == self.spins[idx2] { return false; }
        let s1 = self.spins[idx1] as f64;
        let s2 = self.spins[idx2] as f64;
        let j1v = self.local_bond(idx1);
        let j2v = self.local_bond(idx2);
        let nbr = |s: &[i8], i: usize, j: usize| -> f64 {
            (s[((i + n - 1) % n) * n + j] as i32
                + s[((i + 1) % n) * n + j] as i32
                + s[i * n + (j + n - 1) % n] as i32
                + s[i * n + (j + 1) % n] as i32) as f64
        };
        let h1 = nbr(&self.spins, i1, j1);
        let h2 = nbr(&self.spins, i2, j2);
        let de = 2.0 * (s1 - s2) * (j1v * h1 - j2v * h2);
        let t = self.temperature.max(0.05);
        self.acc_attempts += 1;
        if de <= 0.0 || self.next_f64() < (-de / t).exp() {
            self.spins[idx1] = self.spins[idx2];
            self.spins[idx2] = s1 as i8;
            self.acc_accepts += 1;
            true
        } else {
            false
        }
    }

    fn kawasaki_sweep(&mut self) {
        let n = self.n;
        let total = n * n;
        let attempts = total;
        for _ in 0..attempts {
            let a = (self.next_u64() as usize) % total;
            let b = (self.next_u64() as usize) % total;
            self.kawasaki_swap(a / n, a % n, b / n, b % n);
        }
    }

    fn wolff_step(&mut self) {
        let n = self.n;
        let total = n * n;
        let seed_idx = (self.next_u64() as usize) % total;
        let cluster_spin = self.spins[seed_idx];
        if cluster_spin == 0 { return; }
        let j = self.coupling;
        if j <= 0.0 { return; }
        let t = self.temperature.max(0.05);
        let p_add = (1.0 - (-2.0 * j / t).exp()).clamp(0.0, 1.0);
        let mut stack = vec![seed_idx];
        let mut in_cluster = vec![false; total];
        in_cluster[seed_idx] = true;
        let mut cluster = vec![seed_idx];
        while let Some(idx) = stack.pop() {
            let (i, jj) = (idx / n, idx % n);
            let nbrs = [
                ((i + n - 1) % n) * n + jj,
                ((i + 1) % n) * n + jj,
                i * n + (jj + n - 1) % n,
                i * n + (jj + 1) % n,
            ];
            for &nb in &nbrs {
                if !in_cluster[nb] && self.spins[nb] == cluster_spin {
                    if self.next_f64() < p_add {
                        in_cluster[nb] = true;
                        cluster.push(nb);
                        stack.push(nb);
                    }
                }
            }
        }
        for &idx in &cluster {
            self.spins[idx] = -self.spins[idx];
        }
        self.acc_attempts += cluster.len() as u64;
        self.acc_accepts += cluster.len() as u64;
    }

    fn sweep_once(&mut self) {
        let n = self.n;
        match self.dynamics {
            DynamicsMode::Kawasaki => self.kawasaki_sweep(),
            DynamicsMode::Wolff => self.wolff_step(),
            DynamicsMode::Metropolis => {
                let total = n * n;
                for _ in 0..total {
                    let idx = (self.next_u64() as usize) % total;
                    self.metropolis_flip(idx / n, idx % n);
                }
            }
            DynamicsMode::Checkerboard => {
                for parity in 0..2usize {
                    for i in 0..n {
                        for j in (((i + parity) & 1)..n).step_by(2) { self.metropolis_flip(i, j); }
                    }
                }
            }
        }
        self.recompute_observables();
        self.record_observables();
    }

    fn recompute_observables(&mut self) {
        let n = self.n;
        let (mut sum, mut bonds, mut walls) = (0i64, 0.0f64, 0i64);
        for i in 0..n {
            for j in 0..n {
                let idx = i * n + j;
                let s = self.spins[idx] as f64;
                let rt_idx = i * n + (j + 1) % n;
                let dn_idx = ((i + 1) % n) * n + j;
                let rt = self.spins[rt_idx] as f64;
                let dn = self.spins[dn_idx] as f64;
                let j_h = self.bonds[idx];
                let j_v = self.bonds[idx];
                sum += self.spins[idx] as i64;
                bonds += j_h * s * rt + j_v * s * dn;
                walls += (self.spins[idx] != self.spins[rt_idx]) as i64
                    + (self.spins[idx] != self.spins[dn_idx]) as i64;
            }
        }
        let total = (n * n) as f64;
        self.mag = sum as f64 / total;
        self.energy = (-bonds - self.field * sum as f64) / total;
        self.wall_fraction = walls as f64 / (2.0 * total);
    }

    fn record_observables(&mut self) {
        let total = (self.n * self.n) as f64;
        let e = self.energy;
        let m = self.mag;
        self.obs_samples += 1;
        self.sum_e += e;
        self.sum_e2 += e * e;
        self.sum_m += m;
        self.sum_m2 += m * m;
        self.sum_m4 += m * m * m * m;
        let n = self.obs_samples as f64;
        let t = self.temperature.max(0.05);
        let e_mean = self.sum_e / n;
        let e_var = (self.sum_e2 / n - e_mean * e_mean).max(0.0);
        let m2_mean = self.sum_m2 / n;
        let m4_mean = self.sum_m4 / n;
        self.cv = e_var * total / (t * t);
        self.chi = (m2_mean - (self.sum_m / n).powi(2)).max(0.0) * total / t;
        self.binder_u4 = if m2_mean > 1e-12 { 1.0 - m4_mean / (3.0 * m2_mean * m2_mean) } else { 0.0 };
        if self.acc_attempts > 0 {
            self.accept_rate = self.acc_accepts as f64 / self.acc_attempts as f64;
        }
    }

    fn flip_brush(&mut self, x: f32, y: f32) {
        if self.width == 0 || self.height == 0 { return; }
        let n = self.n;
        let gx = ((x / self.width as f32).clamp(0.0, 0.9999) * n as f32) as i32;
        let gy = ((y / self.height as f32).clamp(0.0, 0.9999) * n as f32) as i32;
        let r = 2i32;
        let mut changed = false;
        for di in -r..=r {
            for dj in -r..=r {
                if di * di + dj * dj > r * r { continue; }
                let (i, j) = (gy + di, gx + dj);
                if i < 0 || j < 0 || i >= n as i32 || j >= n as i32 { continue; }
                let idx = i as usize * n + j as usize;
                if !self.painted[idx] {
                    self.painted[idx] = true;
                    self.spins[idx] = -self.spins[idx];
                    changed = true;
                }
            }
        }
        if changed { self.recompute_observables(); }
    }
}

impl Simulation for IsingSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64); self.height = height.max(64);
    }

    fn reset(&mut self) {
        let n = self.n;
        self.rng = self.seed.max(1) ^ 0x9E37_79B9_7F4A_7C15;
        if self.rng == 0 { self.rng = 0x9E37_79B9_7F4A_7C15; }
        self.rebuild_bonds();
        match self.init_kind {
            InitKind::Ordered => self.spins.fill(1),
            InitKind::DomainWall => {
                for i in 0..n { for j in 0..n { self.spins[i * n + j] = if j < n / 2 { 1 } else { -1 }; } }
            }
            InitKind::Nucleation => {
                let (c, r2) = ((n as f32 - 1.0) * 0.5, (n as f32 / 6.0).powi(2));
                for i in 0..n { for j in 0..n {
                    let (di, dj) = (i as f32 - c, j as f32 - c);
                    self.spins[i * n + j] = if di * di + dj * dj <= r2 { 1 } else { -1 };
                } }
            }
            InitKind::Random => {
                let mut rng = self.rng;
                for s in &mut self.spins {
                    rng ^= rng >> 12; rng ^= rng << 25; rng ^= rng >> 27;
                    *s = if (rng.wrapping_mul(0x2545F4914F6CDD1D) >> 32) & 1 == 0 { 1 } else { -1 };
                }
                self.rng = rng;
            }
        }
        self.painted.fill(false);
        self.dragging = false;
        self.acc = 0.0;
        self.reset_observables();
        self.recompute_observables();
    }

    fn step(&mut self, dt: f32) {
        if self.spins.is_empty() { return; }
        let dt = if dt.is_finite() && dt > 0.0 { dt.clamp(0.0, 0.1) as f64 } else { 1.0 / 60.0 };
        self.acc += self.sweep_speed * (dt * 60.0).min(4.0);
        let sweeps = (self.acc.floor() as usize).min(24);
        self.acc -= sweeps as f64;
        for _ in 0..sweeps { self.sweep_once(); }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().filter(|v| v.is_finite());
        match key {
            "temperature" => if let Some(v) = f { self.temperature = v.clamp(0.2, 5.0); },
            "field" => if let Some(v) = f {
                self.field = v.clamp(-1.0, 1.0);
                self.recompute_observables();
            },
            "coupling" => if let Some(v) = f {
                self.coupling = v.clamp(0.2, 2.0);
                self.rebuild_bonds();
                self.recompute_observables();
            },
            "disorder" => if let Some(v) = f {
                self.disorder = v.clamp(0.0, 1.0);
                self.rebuild_bonds();
                self.recompute_observables();
            },
            "sweep_speed" => if let Some(v) = f { self.sweep_speed = v.clamp(1.0, 24.0); },
            "seed" => if let Some(v) = value.as_i64() {
                self.seed = v.max(1) as u64;
                self.rng = self.seed ^ 0x9E37_79B9_7F4A_7C15;
                if self.rng == 0 { self.rng = 0x9E37_79B9_7F4A_7C15; }
                self.rebuild_bonds();
            },
            "dynamics_mode" | "sweep_mode" => if let Some(s) = value.as_str() {
                self.dynamics = match s {
                    "metropolis" | "random" => DynamicsMode::Metropolis,
                    "checkerboard" => DynamicsMode::Checkerboard,
                    "kawasaki" => DynamicsMode::Kawasaki,
                    "wolff" => DynamicsMode::Wolff,
                    _ => self.dynamics,
                };
            },
            "show_domain_walls" => {
                if let Some(b) = value.as_bool().or_else(|| value.as_i64().map(|i| i != 0)) {
                    self.show_domain_walls = b;
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "temperature" => ParamValue::Float(self.temperature),
            "field" => ParamValue::Float(self.field),
            "coupling" => ParamValue::Float(self.coupling),
            "disorder" => ParamValue::Float(self.disorder),
            "sweep_speed" => ParamValue::Float(self.sweep_speed),
            "seed" => ParamValue::Int(self.seed as i64),
            "dynamics_mode" | "sweep_mode" => ParamValue::Str(match self.dynamics {
                DynamicsMode::Metropolis => "metropolis",
                DynamicsMode::Checkerboard => "checkerboard",
                DynamicsMode::Kawasaki => "kawasaki",
                DynamicsMode::Wolff => "wolff",
            }.into()),
            "show_domain_walls" => ParamValue::Bool(self.show_domain_walls),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        let (t, h, spd, dyn_mode, walls, init, dis) = match preset_id {
            "ferromagnetic" => (1.2, 0.05, 6.0, DynamicsMode::Checkerboard, true, InitKind::Ordered, 0.0),
            "critical" => (2.269, 0.0, 4.0, DynamicsMode::Checkerboard, true, InitKind::Random, 0.0),
            "quench" => (0.5, 0.0, 8.0, DynamicsMode::Metropolis, true, InitKind::Random, 0.0),
            "domain_wall" => (1.5, 0.0, 4.0, DynamicsMode::Checkerboard, true, InitKind::DomainWall, 0.0),
            "wolff_critical" => (2.269, 0.0, 4.0, DynamicsMode::Wolff, true, InitKind::Random, 0.0),
            "spin_glass" => (1.2, 0.0, 4.0, DynamicsMode::Metropolis, true, InitKind::Random, 0.7),
            "paramagnetic" => (4.5, 0.0, 6.0, DynamicsMode::Metropolis, false, InitKind::Random, 0.0),
            "nucleation" => (2.0, 0.35, 8.0, DynamicsMode::Metropolis, true, InitKind::Nucleation, 0.0),
            _ => return,
        };
        self.temperature = t;
        self.field = h;
        self.coupling = 1.0;
        self.disorder = dis;
        self.sweep_speed = spd;
        self.dynamics = dyn_mode;
        self.show_domain_walls = walls;
        self.init_kind = init;
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                self.dragging = true;
                self.painted.fill(false);
                self.flip_brush(x, y);
            }
            PointerKind::Move => if self.dragging && (buttons & 1) != 0 { self.flip_brush(x, y); },
            PointerKind::Up => {
                self.dragging = false;
                self.painted.fill(false);
            }
            PointerKind::Wheel => {
                let delta = if buttons > 0 { -0.1 } else { 0.1 };
                self.temperature = (self.temperature + delta).clamp(0.2, 5.0);
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Magnetization".into(), format!("{:+.3}", self.mag)),
            ("|Magnetization|".into(), format!("{:.3}", self.mag.abs())),
            ("Energy / spin".into(), format!("{:+.4}", self.energy)),
            ("Domain walls".into(), format!("{:.1}%", self.wall_fraction * 100.0)),
            ("Temperature".into(), format!("{:.3} J/kB", self.temperature)),
            ("Field".into(), format!("{:+.2} h", self.field)),
            ("Specific Heat Cv".into(), format!("{:.3}", self.cv)),
            ("Susceptibility chi".into(), format!("{:.3}", self.chi)),
            ("Binder U4".into(), format!("{:.4}", self.binder_u4)),
            ("Acceptance".into(), format!("{:.1}%", self.accept_rate * 100.0)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Magnetization".into(), self.mag)) }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        let needed = w.saturating_mul(h).saturating_mul(4);
        if w == 0 || h == 0 || out.len() < needed { return false; }
        let n = self.n;
        let mut field = vec![0.0f32; w * h];
        for py in 0..h {
            let sy = ((py * n) / h).min(n - 1);
            let (row, out_row) = (sy * n, py * w);
            for px in 0..w {
                let sx = ((px * n) / w).min(n - 1);
                field[out_row + px] = if self.spins[row + sx] > 0 { 1.0 } else { 0.0 };
            }
        }
        write_field(&field, w, h, out, colormap, 0.0, 1.0);
        if self.show_domain_walls {
            for py in 0..h {
                let sy = ((py * n) / h).min(n - 1);
                let row_dn = ((sy + 1) % n) * n;
                let bottom_edge = py + 1 == h || ((py + 1) * n) / h != sy;
                for px in 0..w {
                    let sx = ((px * n) / w).min(n - 1);
                    let right_edge = px + 1 == w || ((px + 1) * n) / w != sx;
                    let s = self.spins[sy * n + sx];
                    let v_wall = right_edge && s != self.spins[sy * n + (sx + 1) % n];
                    let h_wall = bottom_edge && s != self.spins[row_dn + sx];
                    if v_wall || h_wall {
                        let o = (py * w + px) * 4;
                        out[o] = (out[o] as f32 * 0.3 + 67.2) as u8;
                        out[o + 1] = (out[o + 1] as f32 * 0.3 + 137.2) as u8;
                        out[o + 2] = (out[o + 2] as f32 * 0.3 + 147.0) as u8;
                        out[o + 3] = 255;
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_temp_orders_and_high_temp_disorders() {
        let mut sim = IsingSim::new(200, 150, 1337);
        sim.apply_preset("ferromagnetic");
        for _ in 0..40 { sim.sweep_once(); }
        assert!(sim.mag.abs() > 0.97, "low T should stay ordered: m={}", sim.mag);
        sim.apply_preset("paramagnetic");
        for _ in 0..120 { sim.sweep_once(); }
        assert!(sim.mag.abs() < 0.15, "high T should be disordered: m={}", sim.mag);
        assert!(sim.energy > -0.8, "high T energy near zero: e={}", sim.energy);
    }

    #[test]
    fn energy_decreases_under_quench() {
        let mut sim = IsingSim::new(200, 150, 42);
        sim.init_kind = InitKind::Random;
        sim.temperature = 5.0;
        sim.reset();
        let e0 = sim.energy;
        sim.set_param("temperature", ParamValue::Float(0.5));
        for _ in 0..150 { sim.sweep_once(); }
        assert!(sim.energy < e0 - 0.5, "quench lowers energy: e0={e0}, e1={}", sim.energy);
        assert!(sim.energy < -1.0, "quenched energy low: {}", sim.energy);
    }

    #[test]
    fn render_and_pointer_flip_spins() {
        let mut sim = IsingSim::new(160, 120, 7);
        sim.apply_preset("domain_wall");
        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut buf, 160, 120, "copper"));
        let first = [buf[0], buf[1], buf[2], buf[3]];
        assert!(buf.chunks_exact(4).any(|p| [p[0], p[1], p[2], p[3]] != first));
        assert!(buf.chunks_exact(4).all(|p| p[3] == 255));
        let before = sim.spins.clone();
        sim.pointer(PointerKind::Down, 10.0, 10.0, 1);
        assert_ne!(before, sim.spins, "pointer down flips spins");
        let t0 = sim.temperature;
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        assert!(sim.temperature > t0);
    }

    #[test]
    fn kawasaki_conserves_magnetization() {
        let mut sim = IsingSim::new(160, 120, 99);
        sim.apply_preset("critical");
        sim.set_param("dynamics_mode", ParamValue::Str("kawasaki".into()));
        let initial_sum: i64 = sim.spins.iter().map(|&s| s as i64).sum();
        for _ in 0..30 { sim.sweep_once(); }
        let final_sum: i64 = sim.spins.iter().map(|&s| s as i64).sum();
        assert_eq!(initial_sum, final_sum, "Kawasaki exchange must conserve total spin");
        assert!(sim.accept_rate >= 0.0 && sim.accept_rate <= 1.0);
    }

    #[test]
    fn wolff_cluster_flips_aligned_domain() {
        let mut sim = IsingSim::new(160, 120, 7);
        sim.apply_preset("ferromagnetic");
        sim.set_param("dynamics_mode", ParamValue::Str("wolff".into()));
        sim.set_param("temperature", ParamValue::Float(2.269));
        let m_before = sim.mag;
        let before = sim.spins.clone();
        sim.sweep_once();
        let flipped = sim.spins.iter().zip(before.iter()).filter(|(a, b)| a != b).count();
        assert!(flipped > 0, "Wolff cluster must flip at least one spin");
        assert!(sim.mag.abs() < m_before.abs() || (sim.mag - m_before).abs() > 1e-6,
            "Wolff cluster flip changes magnetization");
        assert!(sim.cv.is_finite() && sim.chi.is_finite() && sim.binder_u4.is_finite());
    }
}
