use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use std::f64::consts::PI;

const TOPO_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "all", label: "All-to-All" },
    SelectOption { value: "ring", label: "Ring" },
    SelectOption { value: "random", label: "Random Graph" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("count", "Oscillators", 4.0, 200.0, 1.0, 80.0),
    ParamSpec::range("coupling", "Coupling K", 0.0, 12.0, 0.05, 2.0),
    ParamSpec::range("freq_spread", "Freq Spread", 0.0, 3.0, 0.01, 1.0),
    ParamSpec::select("topology", "Topology", "all", TOPO_OPTIONS),
    ParamSpec::range("dt", "Timestep", 0.001, 0.1, 0.001, 0.02),
    ParamSpec::toggle("trail", "Show Phase Ribbon", true),
    ParamSpec::toggle("show_phase", "Show Phase Pointers", true),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "desync", name: "Desynchronized" },
    PresetSpec { id: "critical", name: "Critical Transition" },
    PresetSpec { id: "sync", name: "Synchronized" },
    PresetSpec { id: "traveling", name: "Traveling Wave" },
    PresetSpec { id: "chimera", name: "Chimera-like" },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Topology { All, Ring, Random }

pub struct KuramotoSim {
    width: u32,
    height: u32,
    seed: u64,
    count: usize,
    coupling: f64,
    freq_spread: f64,
    topology: Topology,
    dt: f64,
    trail: bool,
    show_phase: bool,
    phases: Vec<f64>,
    omegas: Vec<f64>,
    neighbors: Vec<Vec<usize>>,
    rng: u64,
    steps: u64,
    order_r: f64,
    mean_phase: f64,
    phase_spread: f64,
}

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E3779B97F4A7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

fn rand_unit(state: &mut u64) -> f64 {
    (splitmix(state) >> 11) as f64 / (1u64 << 53) as f64
}

fn wrap_angle(a: f64) -> f64 {
    let mut x = (a + PI).rem_euclid(2.0 * PI) - PI;
    if x <= -PI { x += 2.0 * PI; }
    x
}

fn phase_color(p: f64) -> [f32; 3] {
    let h = ((p + PI) / (2.0 * PI)).rem_euclid(1.0);
    let (r, g, b) = (
        0.5 + 0.5 * (2.0 * PI * (h + 0.0)).cos(),
        0.5 + 0.5 * (2.0 * PI * (h + 0.3333)).cos(),
        0.5 + 0.5 * (2.0 * PI * (h + 0.6667)).cos(),
    );
    [r as f32, g as f32, b as f32]
}

impl KuramotoSim {
    pub const META: SimMeta = SimMeta {
        id: "kuramoto",
        name: "Kuramoto Synchronization",
        category: "Emergence",
        description: "Phase oscillators coupled on a circle; spontaneous synchronization and order parameter dynamics.",
        equation: "dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j - θ_i)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed,
            count: 80, coupling: 2.0, freq_spread: 1.0,
            topology: Topology::All, dt: 0.02,
            trail: true, show_phase: true,
            phases: Vec::new(), omegas: Vec::new(), neighbors: Vec::new(),
            rng: seed.wrapping_add(1),
            steps: 0, order_r: 0.0, mean_phase: 0.0, phase_spread: 0.0,
        };
        s.reset();
        s
    }

    fn build_neighbors(&mut self) {
        let n = self.count;
        self.neighbors = vec![Vec::new(); n];
        match self.topology {
            Topology::All => {
                for i in 0..n {
                    for j in 0..n {
                        if i != j { self.neighbors[i].push(j); }
                    }
                }
            }
            Topology::Ring => {
                for i in 0..n {
                    let prev = (i + n - 1) % n;
                    let next = (i + 1) % n;
                    self.neighbors[i].push(prev);
                    if next != prev { self.neighbors[i].push(next); }
                }
            }
            Topology::Random => {
                for i in 0..n {
                    let deg = 4usize.min(n.saturating_sub(1));
                    let mut added = 0;
                    let mut tries = 0;
                    while added < deg && tries < deg * 8 {
                        tries += 1;
                        let j = (splitmix(&mut self.rng) as usize) % n;
                        if j != i && !self.neighbors[i].contains(&j) {
                            self.neighbors[i].push(j);
                            added += 1;
                        }
                    }
                }
            }
        }
    }

    fn compute_order(&mut self) {
        let n = self.phases.len().max(1) as f64;
        let mut sx = 0.0;
        let mut sy = 0.0;
        for &p in &self.phases {
            sx += p.cos();
            sy += p.sin();
        }
        sx /= n;
        sy /= n;
        self.order_r = (sx * sx + sy * sy).sqrt().clamp(0.0, 1.0);
        self.mean_phase = sy.atan2(sx);
        let mut var = 0.0;
        for &p in &self.phases {
            let d = wrap_angle(p - self.mean_phase);
            var += d * d;
        }
        self.phase_spread = (var / n).sqrt();
    }

    fn reinit_oscillators(&mut self) {
        let n = self.count;
        self.phases.clear();
        self.omegas.clear();
        self.phases.reserve(n);
        self.omegas.reserve(n);
        for _ in 0..n {
            self.phases.push(rand_unit(&mut self.rng) * 2.0 * PI - PI);
            self.omegas.push((rand_unit(&mut self.rng) * 2.0 - 1.0) * self.freq_spread);
        }
        self.build_neighbors();
        self.compute_order();
    }

    fn sync_param_fields(&mut self) {}
}

impl Simulation for KuramotoSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }

    fn reset(&mut self) {
        self.rng = self.seed.wrapping_add(1);
        self.steps = 0;
        self.reinit_oscillators();
    }

    fn step(&mut self, dt: f32) {
        let _ = dt;
        let n = self.phases.len();
        if n == 0 { return; }
        let h = self.dt.clamp(0.0005, 0.1);
        let mut deltas = vec![0.0; n];
        for i in 0..n {
            let mut sum = 0.0;
            for &j in &self.neighbors[i] {
                sum += (self.phases[j] - self.phases[i]).sin();
            }
            let deg = self.neighbors[i].len().max(1) as f64;
            deltas[i] = self.omegas[i] + (self.coupling / deg) * sum;
        }
        for i in 0..n {
            self.phases[i] = wrap_angle(self.phases[i] + h * deltas[i]);
        }
        self.steps += 1;
        self.compute_order();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "count" => {
                if let Some(v) = value.as_i64() {
                    let n = (v as usize).clamp(4, 200);
                    if n != self.count {
                        self.count = n;
                        self.reinit_oscillators();
                    }
                }
            }
            "coupling" => { if let Some(v) = value.as_f64() { self.coupling = v.clamp(0.0, 12.0); } }
            "freq_spread" => {
                if let Some(v) = value.as_f64() {
                    self.freq_spread = v.clamp(0.0, 3.0);
                    let scale = self.freq_spread;
                    let mut r = self.seed.wrapping_add(1);
                    for w in self.omegas.iter_mut() {
                        let base = rand_unit(&mut r) * 2.0 - 1.0;
                        *w = base * scale;
                    }
                }
            }
            "topology" => {
                if let Some(s) = value.as_str() {
                    let t = match s {
                        "ring" => Topology::Ring,
                        "random" => Topology::Random,
                        _ => Topology::All,
                    };
                    if t != self.topology {
                        self.topology = t;
                        self.build_neighbors();
                    }
                }
            }
            "dt" => { if let Some(v) = value.as_f64() { self.dt = v.clamp(0.001, 0.1); } }
            "trail" => { if let Some(v) = value.as_bool() { self.trail = v; } }
            "show_phase" => { if let Some(v) = value.as_bool() { self.show_phase = v; } }
            "seed" => {
                if let Some(v) = value.as_i64() {
                    self.seed = v.max(1) as u64;
                    self.reset();
                }
            }
            _ => {}
        }
        self.sync_param_fields();
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        match key {
            "count" => Some(ParamValue::Int(self.count as i64)),
            "coupling" => Some(ParamValue::Float(self.coupling)),
            "freq_spread" => Some(ParamValue::Float(self.freq_spread)),
            "topology" => Some(ParamValue::Str(match self.topology {
                Topology::All => "all".into(),
                Topology::Ring => "ring".into(),
                Topology::Random => "random".into(),
            })),
            "dt" => Some(ParamValue::Float(self.dt)),
            "trail" => Some(ParamValue::Bool(self.trail)),
            "show_phase" => Some(ParamValue::Bool(self.show_phase)),
            "seed" => Some(ParamValue::Int(self.seed as i64)),
            _ => None,
        }
    }

    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "desync" => {
                self.count = 100; self.coupling = 0.2; self.freq_spread = 1.5;
                self.topology = Topology::All; self.dt = 0.02;
            }
            "critical" => {
                self.count = 120; self.coupling = 2.0; self.freq_spread = 1.0;
                self.topology = Topology::All; self.dt = 0.02;
            }
            "sync" => {
                self.count = 80; self.coupling = 8.0; self.freq_spread = 0.5;
                self.topology = Topology::All; self.dt = 0.02;
            }
            "traveling" => {
                self.count = 100; self.coupling = 4.0; self.freq_spread = 0.4;
                self.topology = Topology::Ring; self.dt = 0.02;
            }
            "chimera" => {
                self.count = 140; self.coupling = 3.5; self.freq_spread = 1.0;
                self.topology = Topology::Ring; self.dt = 0.02;
            }
            _ => return,
        }
        self.rng = self.seed.wrapping_add(1);
        self.steps = 0;
        self.reinit_oscillators();
        if preset_id == "chimera" {
            let n = self.count;
            for i in 0..n {
                if i < n / 2 {
                    self.phases[i] = 0.0 + (i as f64 * 0.05).sin() * 0.15;
                    self.omegas[i] = 0.0;
                } else {
                    self.phases[i] = (i as f64) * 0.7;
                    self.omegas[i] = (rand_unit(&mut self.rng) * 2.0 - 1.0) * 1.2;
                }
            }
            self.compute_order();
        } else if preset_id == "traveling" {
            let n = self.count;
            for i in 0..n {
                self.phases[i] = 2.0 * PI * (i as f64) / (n as f64);
                self.omegas[i] = 0.5;
            }
            self.compute_order();
        }
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind == PointerKind::Up { return; }
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        let cx = w * 0.5;
        let cy = h * 0.5;
        let radius = (w.min(h) * 0.36).max(1.0);
        let target_angle = ((y - cy) as f64).atan2((x - cx) as f64);
        let dist_norm = (((x - cx).powi(2) + (y - cy).powi(2)).sqrt() as f64 / radius as f64)
            .clamp(0.0, 2.0);
        let strength = if kind == PointerKind::Down { 0.8 } else { 0.25 };
        let n = self.phases.len();
        if n == 0 { return; }
        for i in 0..n {
            let osc_angle = 2.0 * PI * (i as f64) / (n as f64) - PI * 0.5;
            let diff = wrap_angle(osc_angle - target_angle);
            let proximity = (1.0 - diff.abs() / PI).max(0.0) * (1.0 - (dist_norm * 0.4).min(0.9));
            if proximity > 0.01 {
                self.phases[i] = wrap_angle(self.phases[i] + strength * proximity * (1.0 - self.phases[i].cos() * 0.0));
            }
        }
        self.compute_order();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Order Parameter r".into(), format!("{:.4}", self.order_r)),
            ("Mean Phase ψ".into(), format!("{:.3} rad", self.mean_phase)),
            ("Phase Spread".into(), format!("{:.3} rad", self.phase_spread)),
            ("Oscillators".into(), format!("{}", self.count)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("order_r".into(), self.order_r))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let w = width as f32;
        let h = height as f32;
        let cx = w * 0.5;
        let cy = h * 0.5;
        let radius = w.min(h) * 0.36;
        let n = self.phases.len();
        if n == 0 { return true; }

        // Outer unit circle reference and inner rings
        let ring_col = [0.22, 0.28, 0.36];
        let segs = 96;
        for k in 0..segs {
            let a0 = 2.0 * PI * (k as f64) / (segs as f64);
            let a1 = 2.0 * PI * ((k + 1) as f64) / (segs as f64);
            dl.line(
                cx + (radius * a0.cos() as f32), cy + (radius * a0.sin() as f32),
                cx + (radius * a1.cos() as f32), cy + (radius * a1.sin() as f32),
                ring_col, 0.9,
            );
        }
        dl.circle(cx, cy, radius, ring_col, 0.0);
        dl.circle(cx, cy, 3.0, [0.4, 0.45, 0.55], 0.8);

        // Trail / phase ribbon: connect oscillator positions by phase order
        if self.trail {
            for i in 0..n {
                let j = (i + 1) % n;
                let ai = 2.0 * PI * (i as f64) / (n as f64) - PI * 0.5;
                let aj = 2.0 * PI * (j as f64) / (n as f64) - PI * 0.5;
                let r_inner = radius * (0.55 + 0.4 * (((self.phases[i] + PI) / (2.0 * PI)) as f32));
                let r_inner_j = radius * (0.55 + 0.4 * (((self.phases[j] + PI) / (2.0 * PI)) as f32));
                let col = phase_color(self.phases[i]);
                dl.line(
                    cx + (r_inner * ai.cos() as f32), cy + (r_inner * ai.sin() as f32),
                    cx + (r_inner_j * aj.cos() as f32), cy + (r_inner_j * aj.sin() as f32),
                    col, 0.35,
                );
            }
        }

        // Oscillators: dot on ring + phase pointer toward center
        for i in 0..n {
            let base = 2.0 * PI * (i as f64) / (n as f64) - PI * 0.5;
            let px = cx + (radius * base.cos() as f32);
            let py = cy + (radius * base.sin() as f32);
            let col = phase_color(self.phases[i]);
            if self.show_phase {
                let inner = radius * 0.72;
                let hx = cx + (inner * self.phases[i].cos() as f32);
                let hy = cy + (inner * self.phases[i].sin() as f32);
                dl.line(px, py, hx, hy, col, 0.75);
            }
            dl.circle(px, py, 3.5, col, 0.95);
            dl.circle(px, py, 1.6, [0.95, 0.97, 1.0], 0.9);
        }

        // Order parameter vector R * e^{i psi}
        let r = self.order_r as f32;
        let psi = self.mean_phase as f32;
        let vx = cx + radius * r * psi.cos();
        let vy = cy + radius * r * psi.sin();
        dl.line(cx, cy, vx, vy, [1.0, 0.85, 0.35], 1.0);
        dl.circle(vx, vy, 5.0, [1.0, 0.85, 0.35], 1.0);
        dl.circle(cx, cy, 4.0, [1.0, 0.85, 0.35], 0.9);

        // Frequency histogram along bottom-right corner
        let hx0 = w * 0.70;
        let hy0 = h * 0.86;
        let hw = w * 0.26;
        let hh = h * 0.10;
        let bins = 24usize;
        let mut counts = vec![0.0f32; bins];
        let range = (self.freq_spread * 1.2).max(0.1);
        for &om in &self.omegas {
            let t = ((om + range) / (2.0 * range)).clamp(0.0, 0.9999);
            let bi = (t * bins as f64) as usize;
            counts[bi] += 1.0;
        }
        let maxc = counts.iter().cloned().fold(1.0f32, f32::max);
        for b in 0..bins {
            let x0 = hx0 + hw * (b as f32) / (bins as f32);
            let x1 = hx0 + hw * ((b + 1) as f32) / (bins as f32) - 1.0;
            let bar_h = hh * (counts[b] / maxc);
            if bar_h > 0.5 {
                dl.line(x0, hy0, x0, hy0 - bar_h, [0.4, 0.75, 1.0], 0.85);
                dl.line(x1, hy0, x1, hy0 - bar_h, [0.4, 0.75, 1.0], 0.85);
            }
        }
        dl.line(hx0, hy0, hx0 + hw, hy0, [0.35, 0.42, 0.5], 0.8);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make() -> KuramotoSim {
        KuramotoSim::new(800, 600, 42)
    }

    #[test]
    fn high_coupling_synchronizes() {
        let mut sim = make();
        sim.set_param("count", ParamValue::Int(80));
        sim.set_param("coupling", ParamValue::Float(10.0));
        sim.set_param("freq_spread", ParamValue::Float(0.5));
        for _ in 0..1500 { sim.step(0.02); }
        assert!(sim.order_r > 0.8, "r = {}", sim.order_r);
    }

    #[test]
    fn zero_coupling_stays_desync() {
        let mut sim = make();
        sim.set_param("count", ParamValue::Int(120));
        sim.set_param("coupling", ParamValue::Float(0.0));
        sim.set_param("freq_spread", ParamValue::Float(1.5));
        for _ in 0..400 { sim.step(0.02); }
        assert!(sim.order_r < 0.5, "r = {}", sim.order_r);
    }

    #[test]
    fn render_emits_primitives() {
        let mut sim = make();
        let mut dl = DrawList::default();
        sim.render_drawlist(&mut dl, 800, 600);
        assert!(dl.circles.len() >= 7);
        assert!(dl.segments.len() >= 8);
    }

    #[test]
    fn values_are_finite() {
        let mut sim = make();
        for _ in 0..50 { sim.step(0.02); }
        let (_, r) = sim.primary_metric().unwrap();
        assert!(r.is_finite() && (0.0..=1.0).contains(&r));
        assert!(sim.mean_phase.is_finite());
        assert!(sim.phase_spread.is_finite());
    }
}
