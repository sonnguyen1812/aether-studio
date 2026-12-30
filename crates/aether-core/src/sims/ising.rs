use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const GRID_N: usize = 96;

const SWEEP_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "checkerboard", label: "Checkerboard" },
    SelectOption { value: "random", label: "Random" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("temperature", "Temperature", 0.2, 5.0, 0.01, 2.269, "J/kB"),
    ParamSpec::range_unit("field", "External Field", -1.0, 1.0, 0.01, 0.0, "h"),
    ParamSpec::range_unit("coupling", "Coupling", 0.2, 2.0, 0.05, 1.0, "J"),
    ParamSpec::range_unit("sweep_speed", "Sweep Speed", 1.0, 24.0, 1.0, 6.0, "sweeps/f"),
    ParamSpec::range_unit("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0, ""),
    ParamSpec::select("sweep_mode", "Update Order", "checkerboard", SWEEP_OPTIONS),
    ParamSpec::toggle("show_domain_walls", "Domain Walls", true),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "ferromagnetic", name: "Ferromagnetic" },
    PresetSpec { id: "critical", name: "Critical (Tc=2.269)" },
    PresetSpec { id: "paramagnetic", name: "Paramagnetic" },
    PresetSpec { id: "domain_wall", name: "Domain Wall" },
    PresetSpec { id: "nucleation", name: "Nucleation" },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum InitKind { Random, Ordered, DomainWall, Nucleation }

pub struct IsingSim {
    width: u32, height: u32, n: usize,
    spins: Vec<i8>, seed: u64, rng: u64,
    temperature: f64, field: f64, coupling: f64, sweep_speed: f64,
    sweep_mode: String, show_domain_walls: bool, init_kind: InitKind,
    acc: f64, mag: f64, energy: f64, wall_fraction: f64,
    painted: Vec<bool>, dragging: bool,
}

impl IsingSim {
    pub const META: SimMeta = SimMeta {
        id: "ising",
        name: "Ising Model",
        category: "Statistical",
        description: "2D Metropolis Monte Carlo Ising spins with periodic boundaries, external field, and domain-wall overlay. Drag to flip spins; scroll to tune temperature.",
        equation: "E = -J sum s_i s_j - H sum s_i,  P(flip) = min(1, exp(-dE/T))",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let n = GRID_N;
        let mut sim = Self {
            width: width.max(64), height: height.max(64), n,
            spins: vec![0; n * n], seed: seed.max(1), rng: 0,
            temperature: 2.269, field: 0.0, coupling: 1.0, sweep_speed: 6.0,
            sweep_mode: "checkerboard".into(), show_domain_walls: true,
            init_kind: InitKind::Random, acc: 0.0, mag: 0.0, energy: 0.0,
            wall_fraction: 0.0, painted: vec![false; n * n], dragging: false,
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

    fn metropolis_flip(&mut self, i: usize, j: usize) {
        let n = self.n;
        let idx = i * n + j;
        let s = self.spins[idx] as f64;
        let nbr = (self.spins[((i + n - 1) % n) * n + j] as i32
            + self.spins[((i + 1) % n) * n + j] as i32
            + self.spins[i * n + (j + n - 1) % n] as i32
            + self.spins[i * n + (j + 1) % n] as i32) as f64;
        let de = 2.0 * s * (self.coupling * nbr + self.field);
        let t = self.temperature.max(0.05);
        if de <= 0.0 || self.next_f64() < (-de / t).exp() { self.spins[idx] = -self.spins[idx]; }
    }

    fn sweep_once(&mut self) {
        let n = self.n;
        if self.sweep_mode == "random" {
            let total = n * n;
            for _ in 0..total {
                let idx = (self.next_u64() as usize) % total;
                self.metropolis_flip(idx / n, idx % n);
            }
        } else {
            for parity in 0..2usize {
                for i in 0..n {
                    for j in (((i + parity) & 1)..n).step_by(2) { self.metropolis_flip(i, j); }
                }
            }
        }
        self.recompute_observables();
    }

    fn recompute_observables(&mut self) {
        let n = self.n;
        let (mut sum, mut bonds, mut walls) = (0i64, 0i64, 0i64);
        for i in 0..n {
            for j in 0..n {
                let s = self.spins[i * n + j] as i64;
                let rt = self.spins[i * n + (j + 1) % n] as i64;
                let dn = self.spins[((i + 1) % n) * n + j] as i64;
                sum += s;
                bonds += s * rt + s * dn;
                walls += (s != rt) as i64 + (s != dn) as i64;
            }
        }
        let total = (n * n) as f64;
        self.mag = sum as f64 / total;
        self.energy = (-self.coupling * bonds as f64 - self.field * sum as f64) / total;
        self.wall_fraction = walls as f64 / (2.0 * total);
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
                self.recompute_observables();
            },
            "sweep_speed" => if let Some(v) = f { self.sweep_speed = v.clamp(1.0, 24.0); },
            "seed" => if let Some(v) = value.as_i64() {
                self.seed = v.max(1) as u64;
                self.rng = self.seed ^ 0x9E37_79B9_7F4A_7C15;
                if self.rng == 0 { self.rng = 0x9E37_79B9_7F4A_7C15; }
            },
            "sweep_mode" => if let Some(s) = value.as_str() {
                if s == "random" || s == "checkerboard" { self.sweep_mode = s.to_string(); }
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
            "sweep_speed" => ParamValue::Float(self.sweep_speed),
            "seed" => ParamValue::Int(self.seed as i64),
            "sweep_mode" => ParamValue::Str(self.sweep_mode.clone()),
            "show_domain_walls" => ParamValue::Bool(self.show_domain_walls),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        let (t, h, spd, mode, walls, init) = match preset_id {
            "ferromagnetic" => (1.2, 0.05, 6.0, "checkerboard", true, InitKind::Ordered),
            "critical" => (2.269, 0.0, 4.0, "checkerboard", true, InitKind::Random),
            "paramagnetic" => (4.5, 0.0, 6.0, "random", false, InitKind::Random),
            "domain_wall" => (1.5, 0.0, 4.0, "checkerboard", true, InitKind::DomainWall),
            "nucleation" => (2.0, 0.35, 8.0, "random", true, InitKind::Nucleation),
            _ => return,
        };
        self.temperature = t;
        self.field = h;
        self.coupling = 1.0;
        self.sweep_speed = spd;
        self.sweep_mode = mode.into();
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
}
