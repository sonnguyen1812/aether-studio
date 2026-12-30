use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("particle_count", "Particles", 10.0, 300.0, 1.0, 120.0),
    ParamSpec::range("temperature", "Temperature T", 0.0, 20.0, 0.1, 6.0),
    ParamSpec::range("drag", "Drag γ", 0.1, 4.0, 0.05, 0.6),
    ParamSpec::range("drift_x", "Drift X", -80.0, 80.0, 1.0, 0.0),
    ParamSpec::range("drift_y", "Drift Y", -80.0, 80.0, 1.0, 0.0),
    ParamSpec::range("trap_strength", "Optical trap k", 0.0, 6.0, 0.05, 0.0),
    ParamSpec::range("active_speed", "Active speed", 0.0, 120.0, 1.0, 0.0),
    ParamSpec::range("trail_length", "Trail length", 0.0, 80.0, 1.0, 40.0),
    ParamSpec::range("dt", "Time step", 0.002, 0.05, 0.001, 0.016),
    ParamSpec::range("seed", "Seed", 1.0, 99999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "free_diffusion", name: "Free Diffusion" },
    PresetSpec { id: "optical_trap", name: "Optical Trap" },
    PresetSpec { id: "drift_flow", name: "Drift Flow" },
    PresetSpec { id: "active_matter", name: "Active Matter" },
    PresetSpec { id: "colloid_mix", name: "Colloid Mix" },
];
const COPPER: [f32; 3] = [1.0, 0.62, 0.30];
const CYAN: [f32; 3] = [0.25, 0.85, 0.95];

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f32 { ((self.next_u64() >> 11) as f64 / (1u64 << 53) as f64) as f32 }
    fn normal(&mut self) -> f32 {
        let (u1, u2) = (self.unit().max(1e-7), self.unit());
        (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
    }
}

#[derive(Clone, Copy)]
struct Params { pc: i32, temp: f32, drag: f32, dx: f32, dy: f32, trap: f32, active: f32, trail: i32, dt: f32 }
impl Default for Params {
    fn default() -> Self {
        Self { pc: 120, temp: 6.0, drag: 0.6, dx: 0.0, dy: 0.0, trap: 0.0, active: 0.0, trail: 40, dt: 0.016 }
    }
}

struct Particle { x: f32, y: f32, x0: f32, y0: f32, theta: f32 }

pub struct BrownianSim {
    width: u32, height: u32, seed: u64, rng: Rng, p: Params,
    particles: Vec<Particle>, trails: Vec<Vec<(f32, f32)>>, history: Vec<(f32, f32)>,
    t: f32, steps: u64, msd: f32, mean_speed: f32,
    pointer_down: bool, pointer_x: f32, pointer_y: f32,
}

impl BrownianSim {
    pub const META: SimMeta = SimMeta {
        id: "brownian",
        name: "Brownian Motion & Langevin",
        category: "Statistical",
        description: "Overdamped Langevin particles in 2D with drag, thermal noise, optical trap, drift and self-propulsion; trails plus an MSD(t) vs 4Dt inset.",
        equation: "dx = (v_drift - (k/γ)x + v_active) dt + √(2kT/γ) dW ; MSD(t) = 4Dt, D = kT/γ",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed: seed.max(1), rng: Rng(seed.max(1)),
            p: Params::default(), particles: Vec::new(), trails: Vec::new(), history: Vec::new(),
            t: 0.0, steps: 0, msd: 0.0, mean_speed: 0.0, pointer_down: false, pointer_x: 0.0, pointer_y: 0.0,
        };
        sim.reset();
        sim
    }
    fn spawn_one(&mut self) {
        let (cx, cy) = (self.width as f32 * 0.5, self.height as f32 * 0.5);
        let r = self.width.min(self.height) as f32 * 0.08 * self.rng.unit().sqrt();
        let ang = self.rng.unit() * std::f32::consts::TAU;
        let theta = self.rng.unit() * std::f32::consts::TAU;
        let (x, y) = (cx + r * ang.cos(), cy + r * ang.sin());
        self.particles.push(Particle { x, y, x0: x, y0: y, theta });
        self.trails.push(vec![(x, y)]);
    }
    fn sync_particles(&mut self) {
        let target = self.p.pc.clamp(10, 300) as usize;
        while self.particles.len() < target { self.spawn_one(); }
        while self.particles.len() > target { self.particles.pop(); self.trails.pop(); }
    }
}

impl Simulation for BrownianSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) {
        self.rng = Rng(self.seed.wrapping_mul(0x2545_F491_4F6C_DD1D).wrapping_add(1));
        self.t = 0.0; self.steps = 0; self.msd = 0.0; self.mean_speed = 0.0;
        self.history.clear(); self.history.push((0.0, 0.0));
        self.particles.clear(); self.trails.clear();
        for _ in 0..self.p.pc.clamp(10, 300) { self.spawn_one(); }
    }
    fn step(&mut self, _dt: f32) {
        let dt = self.p.dt;
        let g = self.p.drag.max(0.05);
        let noise_s = (2.0 * self.p.temp / g * dt).sqrt();
        let (k, v0) = (self.p.trap, self.p.active);
        let (cx, cy) = (self.width as f32 * 0.5, self.height as f32 * 0.5);
        let (w, h) = (self.width as f32, self.height as f32);
        let rw = if v0 > 0.0 { (2.0 * (0.4 + 0.015 * v0) * dt).sqrt() } else { 0.0 };
        let cap = self.p.trail.max(0) as usize;
        let n = self.particles.len();
        let (mut msd_sum, mut spd_sum) = (0.0f32, 0.0f32);
        for i in 0..n {
            let mut fx = self.p.dx - (k / g) * (self.particles[i].x - cx);
            let mut fy = self.p.dy - (k / g) * (self.particles[i].y - cy);
            if self.pointer_down {
                let (px, py) = (self.pointer_x - self.particles[i].x, self.pointer_y - self.particles[i].y);
                fx += 2.2 * px - 1.1 * py;
                fy += 2.2 * py + 1.1 * px;
            }
            if v0 > 0.0 {
                let th = self.particles[i].theta + rw * self.rng.normal();
                self.particles[i].theta = th;
                fx += v0 * th.cos();
                fy += v0 * th.sin();
            }
            let p = &mut self.particles[i];
            let nx = (p.x + fx * dt + noise_s * self.rng.normal()).clamp(4.0, w - 4.0);
            let ny = (p.y + fy * dt + noise_s * self.rng.normal()).clamp(4.0, h - 4.0);
            let (ddx, ddy) = (nx - p.x, ny - p.y);
            spd_sum += (ddx * ddx + ddy * ddy).sqrt() / dt;
            p.x = nx; p.y = ny;
            let (ex, ey) = (nx - p.x0, ny - p.y0);
            msd_sum += ex * ex + ey * ey;
            let tr = &mut self.trails[i];
            if cap == 0 { tr.clear(); } else {
                tr.push((nx, ny));
                if tr.len() > cap { tr.remove(0); }
            }
        }
        let nf = n.max(1) as f32;
        self.msd = msd_sum / nf;
        self.mean_speed = 0.9 * self.mean_speed + 0.1 * (spd_sum / nf);
        self.t += dt;
        self.steps += 1;
        if self.steps % 12 == 0 {
            self.history.push((self.t, self.msd));
            if self.history.len() > 240 { self.history.remove(0); }
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let Some(v) = value.as_f64() else { return };
        let f = v as f32;
        match key {
            "particle_count" => { self.p.pc = v.clamp(10.0, 300.0).round() as i32; self.sync_particles(); }
            "temperature" => self.p.temp = f.clamp(0.0, 20.0),
            "drag" => self.p.drag = f.clamp(0.05, 4.0),
            "drift_x" => self.p.dx = f,
            "drift_y" => self.p.dy = f,
            "trap_strength" => self.p.trap = f.clamp(0.0, 6.0),
            "active_speed" => self.p.active = f.clamp(0.0, 120.0),
            "trail_length" => self.p.trail = f.clamp(0.0, 80.0).round() as i32,
            "dt" => self.p.dt = f.clamp(0.001, 0.05),
            "seed" => { self.seed = v.max(1.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        let v = match key {
            "particle_count" => self.p.pc as f64,
            "temperature" => self.p.temp as f64,
            "drag" => self.p.drag as f64,
            "drift_x" => self.p.dx as f64,
            "drift_y" => self.p.dy as f64,
            "trap_strength" => self.p.trap as f64,
            "active_speed" => self.p.active as f64,
            "trail_length" => self.p.trail as f64,
            "dt" => self.p.dt as f64,
            "seed" => self.seed as f64,
            _ => return None,
        };
        Some(ParamValue::Float(v))
    }
    fn apply_preset(&mut self, id: &str) {
        self.p = Params::default();
        match id {
            "optical_trap" => self.p = Params { trap: 3.5, temp: 4.0, drag: 0.8, pc: 100, ..self.p },
            "drift_flow" => self.p = Params { dx: 30.0, temp: 4.0, drag: 0.7, ..self.p },
            "active_matter" => self.p = Params { active: 55.0, temp: 3.0, drag: 0.8, pc: 160, ..self.p },
            "colloid_mix" => self.p = Params { temp: 5.0, drag: 0.9, active: 14.0, trap: 0.35, pc: 200, trail: 50, ..self.p },
            _ => {}
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        self.pointer_x = x; self.pointer_y = y;
        self.pointer_down = match kind {
            PointerKind::Down => true,
            PointerKind::Move => buttons != 0,
            PointerKind::Up => false,
            PointerKind::Wheel => self.pointer_down,
        };
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let n = self.particles.len().max(1) as f32;
        let (cx, cy) = (self.width as f32 * 0.5, self.height as f32 * 0.5);
        let r2 = self.particles.iter().map(|p| (p.x - cx).powi(2) + (p.y - cy).powi(2)).sum::<f32>() / n;
        let d = self.p.temp / self.p.drag.max(0.05);
        vec![
            ("MSD".into(), format!("{:.2} px²", self.msd)),
            ("Diffusion D".into(), format!("{:.3} px²/s", d)),
            ("Mean speed".into(), format!("{:.1} px/s", self.mean_speed)),
            ("Trap energy".into(), format!("{:.2}", 0.5 * self.p.trap * r2)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("MSD".into(), self.msd as f64)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        dl.background = [0.030, 0.036, 0.048];
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        if self.p.trap > 0.0 {
            let r = ((self.p.temp / self.p.trap.max(0.05)).sqrt() * 18.0).max(14.0);
            dl.circle(cx, cy, r, [0.35, 0.55, 0.70], 0.35);
            dl.circle(cx, cy, 2.0, CYAN, 0.8);
        }
        let col = if self.p.active > 0.0 { CYAN } else { COPPER };
        for i in 0..self.particles.len() {
            let tr = &self.trails[i];
            let len = tr.len();
            for j in 1..len {
                let a = 0.55 * (j as f32 / len as f32);
                dl.line(tr[j - 1].0, tr[j - 1].1, tr[j].0, tr[j].1, col, a);
            }
            let p = &self.particles[i];
            dl.circle(p.x, p.y, 2.6, col, 0.95);
            dl.circle(p.x, p.y, 1.1, [1.0, 0.95, 0.85], 0.9);
        }
        let hist = &self.history;
        if hist.len() >= 2 {
            let (bx, by, bw, bh) = (width as f32 - 200.0, 16.0, 180.0, 116.0);
            if bx > 20.0 && by + bh + 12.0 < height as f32 {
                let dim = [0.45, 0.52, 0.60];
                dl.line(bx, by + bh, bx + bw, by + bh, dim, 0.7);
                dl.line(bx, by, bx, by + bh, dim, 0.7);
                let tmax = hist.last().unwrap().0.max(1e-3);
                let theo = 4.0 * (self.p.temp / self.p.drag.max(0.05)) * tmax;
                let mut ymax = theo;
                for &(_, m) in hist { if m > ymax { ymax = m; } }
                let ymax = (ymax * 1.15).max(1.0);
                let ty = by + bh - bh * (theo / ymax).min(1.0);
                dl.line(bx, by + bh, bx + bw, ty, CYAN, 0.65);
                let mut prev = (bx, by + bh);
                for &(t, m) in hist {
                    let (x, y) = (bx + bw * (t / tmax).min(1.0), by + bh - bh * (m / ymax).min(1.0));
                    dl.line(prev.0, prev.1, x, y, COPPER, 0.95);
                    prev = (x, y);
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sim_with(temp: f32, trap: f32, seed: u64) -> BrownianSim {
        let mut s = BrownianSim::new(800, 600, seed);
        for (k, v) in [("particle_count", 200.0), ("temperature", temp as f64), ("drag", 0.6), ("trap_strength", trap as f64), ("dt", 0.01)] {
            s.set_param(k, ParamValue::Float(v));
        }
        s.reset();
        s
    }
    #[test]
    fn msd_grows_linearly_for_free_diffusion() {
        let mut s = sim_with(6.0, 0.0, 42);
        for _ in 0..200 { s.step(0.016); }
        let (t1, msd1) = (s.t, s.msd);
        for _ in 0..200 { s.step(0.016); }
        let (t2, msd2) = (s.t, s.msd);
        let expected1 = 4.0 * (s.p.temp / s.p.drag) * t1;
        assert!((t2 / t1 - 2.0).abs() < 1e-3);
        assert!(msd1 > expected1 * 0.65 && msd1 < expected1 * 1.35, "msd1={msd1} exp={expected1}");
        let ratio = msd2 / msd1;
        assert!(ratio > 1.65 && ratio < 2.35, "ratio={ratio}");
    }
    #[test]
    fn higher_temperature_increases_msd() {
        let (mut lo, mut hi) = (sim_with(3.0, 0.0, 7), sim_with(12.0, 0.0, 7));
        for _ in 0..200 { lo.step(0.016); hi.step(0.016); }
        assert!(hi.msd > lo.msd * 2.5, "lo={} hi={}", lo.msd, hi.msd);
    }
    #[test]
    fn trap_confines_particles() {
        let (mut free, mut trapped) = (sim_with(6.0, 0.0, 99), sim_with(6.0, 3.0, 99));
        for _ in 0..600 { free.step(0.016); trapped.step(0.016); }
        let r2 = |s: &BrownianSim| s.particles.iter().map(|p| (p.x - 400.0).powi(2) + (p.y - 300.0).powi(2)).sum::<f32>() / s.particles.len() as f32;
        let (rt, rf) = (r2(&trapped), r2(&free));
        assert!(rt < 40.0 && rt < rf * 0.4, "trapped={rt} free={rf}");
    }
    #[test]
    fn render_emits_circles_and_segments() {
        let mut s = BrownianSim::new(800, 600, 1337);
        for _ in 0..10 { s.step(0.016); }
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.circles.is_empty() && !dl.segments.is_empty());
        assert_eq!((dl.circles.len() % 7, dl.segments.len() % 8), (0, 0));
    }
    #[test]
    fn presets_and_metrics_work() {
        let mut s = BrownianSim::new(800, 600, 1337);
        for p in PRESETS {
            s.apply_preset(p.id);
            for _ in 0..20 { s.step(0.016); }
            assert_eq!(s.metrics().len(), 5);
            assert!(s.primary_metric().is_some());
        }
    }
}
