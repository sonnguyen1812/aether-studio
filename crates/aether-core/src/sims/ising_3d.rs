//! 3D Ising model on a cubic lattice with Metropolis Monte Carlo.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const L: usize = 10;
const N3: usize = L * L * L;
const QUENCH_FRAMES: f64 = 240.0;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("temperature", "Temperature", 0.5, 8.0, 0.05, 4.5),
    ParamSpec::range("coupling", "Coupling J", 0.2, 3.0, 0.05, 1.0),
    ParamSpec::range("field", "External Field", -2.0, 2.0, 0.05, 0.0),
    ParamSpec::range("sweeps", "Sweeps / Frame", 1.0, 10.0, 1.0, 4.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "ferromagnetic", name: "Ferromagnetic Order" },
    PresetSpec { id: "critical", name: "Near Critical Point" },
    PresetSpec { id: "paramagnetic", name: "Paramagnetic" },
    PresetSpec { id: "domain_wall", name: "Domain Wall" },
    PresetSpec { id: "quench", name: "Thermal Quench" },
];

pub struct Ising3dSim {
    width: u32,
    height: u32,
    seed: u64,
    rng: Rng,
    preset: String,
    spins: Vec<i8>,
    temperature: f64,
    coupling: f64,
    field: f64,
    sweeps: usize,
    time_scale: f64,
    steps: u64,
    magnetization: f64,
    energy: f64,
    susceptibility: f64,
    heat_capacity: f64,
    sum_m: f64,
    sum_m2: f64,
    sum_e: f64,
    sum_e2: f64,
    samples: f64,
    quench_t: f64,
    angle: f32,
}

impl Ising3dSim {
    pub const META: SimMeta = SimMeta {
        id: "ising_3d",
        name: "3D Ising Model",
        category: "Statistical",
        description: "Three-dimensional cubic-lattice Ising model with Metropolis Monte Carlo: spontaneous magnetization, domain walls and the ferromagnetic phase transition near Tc ≈ 4.51 J.",
        equation: "H = −J Σ_<ij> s_i s_j − h Σ_i s_i,  P(ΔE) = exp(−ΔE / k_B T),  ΔE = 2 s_i (J Σ_nn s_j + h)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64),
            height: height.max(64),
            seed: seed.max(1),
            rng: Rng::new(seed.max(1)),
            preset: "ferromagnetic".into(),
            spins: vec![1; N3],
            temperature: 2.0,
            coupling: 1.0,
            field: 0.0,
            sweeps: 4,
            time_scale: 1.0,
            steps: 0,
            magnetization: 1.0,
            energy: 0.0,
            susceptibility: 0.0,
            heat_capacity: 0.0,
            sum_m: 0.0,
            sum_m2: 0.0,
            sum_e: 0.0,
            sum_e2: 0.0,
            samples: 0.0,
            quench_t: 0.0,
            angle: 0.6,
        };
        s.reset();
        s
    }

    #[inline]
    fn site(x: usize, y: usize, z: usize) -> usize {
        (z * L + y) * L + x
    }

    fn neighbor_sum(&self, x: usize, y: usize, z: usize) -> i32 {
        let s = &self.spins;
        (s[Self::site((x + 1) % L, y, z)] as i32
            + s[Self::site((x + L - 1) % L, y, z)] as i32
            + s[Self::site(x, (y + 1) % L, z)] as i32
            + s[Self::site(x, (y + L - 1) % L, z)] as i32
            + s[Self::site(x, y, (z + 1) % L)] as i32
            + s[Self::site(x, y, (z + L - 1) % L)] as i32)
    }

    fn compute(&mut self) {
        let mut m = 0.0f64;
        let mut e = 0.0f64;
        for z in 0..L {
            for y in 0..L {
                for x in 0..L {
                    let si = self.spins[Self::site(x, y, z)] as f64;
                    m += si;
                    e -= self.coupling * si * (self.neighbor_sum(x, y, z) as f64) * 0.5 + self.field * si;
                }
            }
        }
        self.magnetization = m / N3 as f64;
        self.energy = e / N3 as f64;
        self.sum_m += self.magnetization;
        self.sum_m2 += self.magnetization * self.magnetization;
        self.sum_e += self.energy;
        self.sum_e2 += self.energy * self.energy;
        self.samples += 1.0;
        let n = self.samples.max(1.0);
        let t = self.temperature.max(0.05);
        let m_mean = self.sum_m / n;
        let e_mean = self.sum_e / n;
        let m_var = (self.sum_m2 / n - m_mean * m_mean).max(0.0);
        let e_var = (self.sum_e2 / n - e_mean * e_mean).max(0.0);
        let chi = m_var * N3 as f64 / t;
        let cv = e_var * N3 as f64 / (t * t);
        self.susceptibility = if chi.is_finite() { chi.max(0.0) } else { 0.0 };
        self.heat_capacity = if cv.is_finite() { cv.max(0.0) } else { 0.0 };
    }

    fn clear_accumulators(&mut self) {
        self.sum_m = 0.0;
        self.sum_m2 = 0.0;
        self.sum_e = 0.0;
        self.sum_e2 = 0.0;
        self.samples = 0.0;
    }
}

impl Simulation for Ising3dSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1));
        self.steps = 0;
        self.quench_t = 0.0;
        self.clear_accumulators();
        match self.preset.as_str() {
            "paramagnetic" => {
                for s in &mut self.spins {
                    *s = if self.rng.range(0.0, 1.0) < 0.5 { 1 } else { -1 };
                }
                self.temperature = 7.0;
            }
            "critical" => {
                for s in &mut self.spins {
                    *s = if self.rng.range(0.0, 1.0) < 0.5 { 1 } else { -1 };
                }
                self.temperature = 4.5;
            }
            "domain_wall" => {
                for z in 0..L {
                    for y in 0..L {
                        for x in 0..L {
                            self.spins[Self::site(x, y, z)] = if x < L / 2 { 1 } else { -1 };
                        }
                    }
                }
                self.temperature = 2.5;
            }
            "quench" => {
                for s in &mut self.spins {
                    *s = if self.rng.range(0.0, 1.0) < 0.5 { 1 } else { -1 };
                }
                self.temperature = 7.0;
            }
            _ => {
                self.spins.fill(1);
                self.temperature = 2.0;
            }
        }
        self.compute();
    }

    fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() && dt > 0.0 { dt.clamp(0.0, 0.1) as f64 } else { 1.0 / 60.0 };
        if self.preset == "quench" && self.quench_t < QUENCH_FRAMES {
            self.quench_t += dt * 60.0 * self.time_scale;
            let f = (self.quench_t / QUENCH_FRAMES).clamp(0.0, 1.0);
            let smooth = f * f * (3.0 - 2.0 * f);
            self.temperature = 7.0 - 5.5 * smooth;
        }
        let beta = 1.0 / self.temperature.max(0.05);
        let mut exp_tab = [[0.0f64; 13]; 2];
        for (si, s) in [-1.0f64, 1.0].into_iter().enumerate() {
            for hnn in -6i32..=6 {
                let de = 2.0 * s * (self.coupling * hnn as f64 + self.field);
                exp_tab[si][(hnn + 6) as usize] = if de <= 0.0 { 1.0 } else { (-beta * de).exp() };
            }
        }
        let sweeps = self.sweeps.clamp(1, 10);
        for _ in 0..sweeps {
            for _ in 0..N3 {
                let idx = (self.rng.next_u64() as usize) % N3;
                let x = idx % L;
                let y = (idx / L) % L;
                let z = idx / (L * L);
                let s = self.spins[idx];
                let hnn = self.neighbor_sum(x, y, z);
                let p = exp_tab[(s > 0) as usize][(hnn + 6) as usize];
                if self.rng.next_f64() < p {
                    self.spins[idx] = -s;
                }
            }
        }
        self.angle = (self.angle + 0.012 * dt as f32 * self.time_scale as f32).rem_euclid(std::f32::consts::TAU);
        self.compute();
        self.steps += (sweeps * N3) as u64;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().filter(|v| v.is_finite());
        match key {
            "temperature" => {
                if let Some(v) = f {
                    self.temperature = v.clamp(0.5, 8.0);
                }
            }
            "coupling" => {
                if let Some(v) = f {
                    self.coupling = v.clamp(0.2, 3.0);
                    self.compute();
                }
            }
            "field" => {
                if let Some(v) = f {
                    self.field = v.clamp(-2.0, 2.0);
                    self.compute();
                }
            }
            "sweeps" => {
                if let Some(v) = f {
                    self.sweeps = (v.round() as usize).clamp(1, 10);
                }
            }
            "time_scale" => {
                if let Some(v) = f {
                    self.time_scale = v.clamp(0.1, 3.0);
                }
            }
            "seed" => {
                if let Some(v) = f {
                    self.seed = (v.round() as u64).clamp(1, 9999);
                    self.reset();
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "temperature" => ParamValue::Float(self.temperature),
            "coupling" => ParamValue::Float(self.coupling),
            "field" => ParamValue::Float(self.field),
            "sweeps" => ParamValue::Float(self.sweeps as f64),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "ferromagnetic" | "critical" | "paramagnetic" | "domain_wall" | "quench" => id.to_string(),
            _ => "ferromagnetic".into(),
        };
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down {
            return;
        }
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        let gx = ((x / w).clamp(0.0, 0.9999) * L as f32) as usize;
        let gy = ((y / h).clamp(0.0, 0.9999) * L as f32) as usize;
        for dz in 0..L {
            for dy in 0..3 {
                for dx in 0..3 {
                    let ix = (gx + dx + L - 1) % L;
                    let iy = (gy + dy + L - 1) % L;
                    let i = Self::site(ix, iy, dz);
                    self.spins[i] = -self.spins[i];
                }
            }
        }
        self.compute();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Magnetization".into(), format!("{:+.3}", self.magnetization)),
            ("Energy per Spin".into(), format!("{:+.3}", self.energy)),
            ("Susceptibility".into(), format!("{:.3}", self.susceptibility)),
            ("Heat Capacity".into(), format!("{:.3}", self.heat_capacity)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Magnetization".into(), self.magnetization))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        if width == 0 || height == 0 {
            return false;
        }
        let cx = width as f32 * 0.5;
        let cy = height as f32 * 0.5;
        let sc = width.min(height) as f32 * 0.075;
        let (ca, sa) = (self.angle.cos(), self.angle.sin());
        let tilt = 0.42f32;
        let (ct, st) = (tilt.cos(), tilt.sin());
        let mut pts: Vec<(f32, f32, f32, f32, [f32; 3], f32)> = Vec::with_capacity(N3);
        for z in 0..L {
            for y in 0..L {
                for x in 0..L {
                    let px = x as f32 - 4.5;
                    let py = y as f32 - 4.5;
                    let pz = z as f32 - 4.5;
                    let rx = px * ca - pz * sa;
                    let rz = px * sa + pz * ca;
                    let ry = py * ct - rz * st;
                    let depth = py * st + rz * ct;
                    let persp = 26.0 / (26.0 + depth);
                    let sx = cx + rx * sc * persp;
                    let sy = cy + ry * sc * persp;
                    let radius = (0.42 * sc * persp).max(1.2);
                    let dn = ((persp - 0.77) / 0.65).clamp(0.0, 1.0);
                    let alpha = (0.32 + 0.60 * dn).clamp(0.25, 0.95);
                    let shade = 0.60 + 0.40 * dn;
                    let col = if self.spins[Self::site(x, y, z)] > 0 {
                        [0.95 * shade, 0.60 * shade, 0.28 * shade]
                    } else {
                        [0.22 * shade, 0.72 * shade, 0.92 * shade]
                    };
                    pts.push((depth, sx, sy, radius, col, alpha));
                }
            }
        }
        pts.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, sx, sy, r, col, alpha) in pts {
            dl.circle(sx, sy, r, col, alpha);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_temp_stays_ordered() {
        let mut s = Ising3dSim::new(800, 600, 1337);
        s.apply_preset("ferromagnetic");
        s.set_param("temperature", ParamValue::Float(1.0));
        s.set_param("coupling", ParamValue::Float(1.0));
        s.set_param("field", ParamValue::Float(0.0));
        for _ in 0..15 {
            s.step(1.0 / 60.0);
        }
        assert!(s.magnetization.abs() > 0.8, "low T should stay ordered: m={}", s.magnetization);
    }

    #[test]
    fn high_temp_disorders() {
        let mut s = Ising3dSim::new(800, 600, 42);
        s.apply_preset("paramagnetic");
        s.set_param("temperature", ParamValue::Float(8.0));
        s.set_param("coupling", ParamValue::Float(1.0));
        s.set_param("field", ParamValue::Float(0.0));
        for _ in 0..30 {
            s.step(1.0 / 60.0);
        }
        assert!(s.magnetization.abs() < 0.25, "high T should be disordered: m={}", s.magnetization);
        assert!(s.susceptibility.is_finite() && s.heat_capacity.is_finite());
    }

    #[test]
    fn render_presets_and_pointer() {
        let mut s = Ising3dSim::new(800, 600, 7);
        for p in ["ferromagnetic", "critical", "paramagnetic", "domain_wall", "quench"] {
            s.apply_preset(p);
            for _ in 0..4 {
                s.step(1.0 / 60.0);
            }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert_eq!(dl.circles.len(), N3 * 7);
            assert!(dl.circles.iter().all(|v| v.is_finite()));
        }
        let before = s.spins.clone();
        s.pointer(PointerKind::Down, 400.0, 300.0, 1);
        assert_ne!(before, s.spins, "pointer down should flip spins");
        let keys: Vec<String> = s.metrics().into_iter().map(|(k, _)| k).collect();
        for k in ["Magnetization", "Energy per Spin", "Susceptibility", "Heat Capacity", "Steps"] {
            assert!(keys.iter().any(|x| x == k), "missing metric {k}");
        }
        assert_eq!(s.primary_metric().map(|(k, _)| k), Some("Magnetization".into()));
    }
}
