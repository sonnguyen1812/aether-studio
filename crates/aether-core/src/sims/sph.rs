use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::Rng;

const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "dam_break", label: "Dam Break" },
    SelectOption { value: "droplet_impact", label: "Droplet Impact" },
    SelectOption { value: "fountain", label: "Fountain" },
    SelectOption { value: "wave_pool", label: "Wave Pool" },
    SelectOption { value: "two_cluster", label: "Two Cluster Collision" },
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "dam_break", name: "Dam Break" },
    PresetSpec { id: "droplet_impact", name: "Droplet Impact" },
    PresetSpec { id: "fountain", name: "Fountain" },
    PresetSpec { id: "wave_pool", name: "Wave Pool" },
    PresetSpec { id: "two_cluster", name: "Two Cluster Collision" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Scenario", "dam_break", PRESET_OPTIONS),
    ParamSpec::range("particle_count", "Particles", 80.0, 1400.0, 20.0, 500.0),
    ParamSpec::range("smoothing_radius", "Smoothing h", 8.0, 40.0, 0.5, 16.0),
    ParamSpec::range("stiffness", "Stiffness", 50.0, 1200.0, 10.0, 450.0),
    ParamSpec::range("viscosity", "Viscosity", 0.0, 60.0, 0.5, 8.0),
    ParamSpec::range("gravity", "Gravity", 0.0, 900.0, 10.0, 300.0),
    ParamSpec::range("dt", "Time Step", 0.0005, 0.008, 0.0005, 0.003),
    ParamSpec::range("time_scale", "Speed", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("damping", "Damping", 0.0, 0.1, 0.001, 0.004),
];

#[derive(Clone, Copy)]
struct P { x: f64, y: f64, vx: f64, vy: f64, rho: f64, pres: f64, ax: f64, ay: f64 }

pub struct SphSim {
    w: f64, h: f64, seed: u64, preset: String,
    count: usize, h_rad: f64, stiffness: f64, viscosity: f64, gravity: f64,
    dt: f64, time_scale: f64, damping: f64,
    particles: Vec<P>, steps: u64, stir: Option<(f64, f64, f64, f64)>,
    grid: Vec<Vec<usize>>, gw: usize, gh: usize, cell: f64,
}

impl SphSim {
    pub const META: SimMeta = SimMeta {
        id: "sph", name: "SPH Fluid Particles", category: "Fluid",
        description: "2D Smoothed Particle Hydrodynamics with Poly6 density, Spiky pressure and viscosity over a spatial hash grid.",
        equation: "ρ_i = Σ m W_poly6(r,h),  a_i = -Σ m (P_i/ρ_i² + P_j/ρ_j²) ∇W_spiky + μ Σ m (v_j-v_i)/ρ_j ∇²W",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            w: width.max(64) as f64, h: height.max(64) as f64, seed: if seed == 0 { 1337 } else { seed },
            preset: "dam_break".into(), count: 500, h_rad: 16.0, stiffness: 450.0, viscosity: 8.0,
            gravity: 300.0, dt: 0.003, time_scale: 1.0, damping: 0.004,
            particles: Vec::new(), steps: 0, stir: None, grid: Vec::new(), gw: 1, gh: 1, cell: 16.0,
        };
        s.reset();
        s
    }
    fn add(&mut self, x: f64, y: f64, vx: f64, vy: f64) {
        self.particles.push(P { x: x.clamp(4.0, self.w - 4.0), y: y.clamp(4.0, self.h - 4.0), vx, vy, rho: 1.0, pres: 0.0, ax: 0.0, ay: 0.0 });
    }
    fn fill_block(&mut self, x0: f64, y0: f64, cols: usize, rows: usize, dx: f64, vx: f64, vy: f64) {
        for r in 0..rows { for c in 0..cols {
            self.add(x0 + c as f64 * dx, y0 + r as f64 * dx, vx, vy);
        }}
    }
    fn build_grid(&mut self) {
        self.cell = self.h_rad.max(4.0);
        self.gw = (self.w / self.cell).ceil() as usize + 1;
        self.gh = (self.h / self.cell).ceil() as usize + 1;
        self.grid.clear();
        self.grid.resize(self.gw * self.gh, Vec::new());
        for (i, p) in self.particles.iter().enumerate() {
            let cx = (p.x / self.cell).floor().clamp(0.0, (self.gw - 1) as f64) as usize;
            let cy = (p.y / self.cell).floor().clamp(0.0, (self.gh - 1) as f64) as usize;
            self.grid[cy * self.gw + cx].push(i);
        }
    }
    fn step_physics(&mut self, dt: f64) {
        let n = self.particles.len();
        if n == 0 { return; }
        let h = self.h_rad.max(1.0);
        let h2 = h * h;
        let poly = 4.0 / (std::f64::consts::PI * h.powi(8));
        let spiky = 30.0 / (std::f64::consts::PI * h.powi(5));
        let mass = 1.0;
        self.build_grid();
        for p in &mut self.particles { p.rho = 0.0; }
        let mut pairs: Vec<(usize, usize, f64, f64, f64)> = Vec::with_capacity(n * 8);
        for cy in 0..self.gh { for cx in 0..self.gw {
            let ci = cy * self.gw + cx;
            if self.grid[ci].is_empty() { continue; }
            for oy in -1isize..=1 { for ox in -1isize..=1 {
                let nx = cx as isize + ox; let ny = cy as isize + oy;
                if nx < 0 || ny < 0 || nx >= self.gw as isize || ny >= self.gh as isize { continue; }
                let cj = ny as usize * self.gw + nx as usize;
                for &i in &self.grid[ci] { for &j in &self.grid[cj] {
                    if j <= i { continue; }
                    let dx = self.particles[j].x - self.particles[i].x;
                    let dy = self.particles[j].y - self.particles[i].y;
                    let r2 = dx * dx + dy * dy;
                    if r2 >= h2 || r2 < 1e-9 { continue; }
                    let w = poly * (h2 - r2).powi(3);
                    self.particles[i].rho += mass * w;
                    self.particles[j].rho += mass * w;
                    pairs.push((i, j, dx, dy, r2.sqrt()));
                }}
            }}
        }}
        let mean_rho = self.particles.iter().map(|p| p.rho).sum::<f64>() / n as f64;
        let rho0 = (mean_rho * 0.6).max(1e-5);
        let k = self.stiffness;
        for p in &mut self.particles {
            p.rho = p.rho.max(rho0 * 0.25);
            p.pres = (k * 250.0 * (p.rho - rho0)).max(0.0);
            p.ax = 0.0; p.ay = 0.0;
            if let Some((sx, sy, svx, svy)) = self.stir {
                let dx = p.x - sx; let dy = p.y - sy;
                let d2 = dx * dx + dy * dy;
                if d2 < (h * 3.0).powi(2) {
                    let fall = 1.0 - (d2.sqrt() / (h * 3.0)).min(1.0);
                    p.ax += svx * fall * 0.08; p.ay += svy * fall * 0.08;
                }
            }
        }
        let mu = self.viscosity;
        for &(i, j, dx, dy, r) in &pairs {
            let ri = self.particles[i].rho; let rj = self.particles[j].rho;
            let pi = self.particles[i].pres; let pj = self.particles[j].pres;
            let grad = spiky * (h - r).powi(2) / r.max(1e-6);
            let f = mass * (pi / (ri * ri) + pj / (rj * rj)) * grad;
            let vdx = self.particles[j].vx - self.particles[i].vx;
            let vdy = self.particles[j].vy - self.particles[i].vy;
            let visc = mu * mass * ((h - r).max(0.0) / (h * r.max(1e-6) * (0.5 * (ri + rj)))).min(4.0) * 0.05;
            let fx = dx * f - vdx * visc;
            let fy = dy * f - vdy * visc;
            self.particles[i].ax -= fx; self.particles[i].ay -= fy;
            self.particles[j].ax += fx; self.particles[j].ay += fy;
        }
        let damp = (1.0 - self.damping * 60.0 * dt).clamp(0.0, 1.0);
        let g = self.gravity;
        for p in &mut self.particles {
            p.vx = (p.vx + p.ax * dt) * damp;
            p.vy = (p.vy + (p.ay + g) * dt) * damp;
            let sp = p.vx.hypot(p.vy);
            let max_v = 900.0;
            if sp > max_v { p.vx *= max_v / sp; p.vy *= max_v / sp; }
            p.x += p.vx * dt; p.y += p.vy * dt;
            let pad = 5.0;
            if p.x < pad { p.x = pad; p.vx = p.vx.abs() * 0.35; }
            if p.x > self.w - pad { p.x = self.w - pad; p.vx = -p.vx.abs() * 0.35; }
            if p.y < pad { p.y = pad; p.vy = p.vy.abs() * 0.35; }
            if p.y > self.h - pad { p.y = self.h - pad; p.vy = -p.vy.abs() * 0.35; }
            if !p.x.is_finite() || !p.y.is_finite() { p.x = self.w * 0.5; p.y = self.h * 0.5; p.vx = 0.0; p.vy = 0.0; }
        }
    }
}

impl Simulation for SphSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.w = width.max(64) as f64; self.h = height.max(64) as f64;
        for p in &mut self.particles { p.x = p.x.clamp(5.0, self.w - 5.0); p.y = p.y.clamp(5.0, self.h - 5.0); }
    }
    fn reset(&mut self) {
        self.particles.clear(); self.steps = 0; self.stir = None;
        let mut rng = Rng::new(self.seed);
        let dx = (self.h_rad * 0.55).max(6.0);
        let (w, h) = (self.w, self.h);
        match self.preset.as_str() {
            "droplet_impact" => {
                let cols = ((self.count as f64 * 0.35).sqrt()).ceil() as usize;
                let cx = w * 0.5; let cy = h * 0.25;
                for r in 0..cols { for c in 0..cols {
                    let ox = (c as f64 - cols as f64 * 0.5) * dx;
                    let oy = (r as f64 - cols as f64 * 0.5) * dx;
                    if ox * ox + oy * oy <= (cols as f64 * dx * 0.55).powi(2) { self.add(cx + ox, cy + oy, 0.0, 180.0); }
                }}
                self.fill_block(8.0, h - (h * 0.2), (self.count / 3).max(8), 5, dx, 0.0, 0.0);
            }
            "fountain" => {
                let cols = (self.count as f64).sqrt().ceil() as usize;
                self.fill_block(w * 0.5 - cols as f64 * dx * 0.5, h - 8.0 - cols as f64 * dx, cols, cols, dx, 0.0, -220.0);
            }
            "wave_pool" => {
                let cols = (self.count as f64 * 1.6).sqrt().ceil() as usize;
                self.fill_block(8.0, h * 0.45, cols, (self.count / cols).max(2), dx, 80.0, 0.0);
            }
            "two_cluster" => {
                let half = self.count / 2;
                let cols = ((half as f64).sqrt().ceil()) as usize;
                self.fill_block(w * 0.12, h * 0.35, cols, (half / cols).max(2), dx, 140.0, 0.0);
                self.fill_block(w * 0.68, h * 0.35, cols, (half / cols).max(2), dx, -140.0, 0.0);
            }
            _ => {
                let cols = ((self.count as f64 * 0.7).sqrt()).ceil() as usize;
                let rows = (self.count / cols).max(2);
                self.fill_block(10.0, h - 10.0 - rows as f64 * dx, cols, rows, dx, 0.0, 0.0);
            }
        }
        for p in &mut self.particles {
            p.x += rng.range(-0.5, 0.5); p.y += rng.range(-0.5, 0.5);
        }
        if !self.particles.is_empty() { self.step_physics(0.0); }
    }
    fn step(&mut self, _dt: f32) {
        let dt = (self.dt * self.time_scale).clamp(0.0001, 0.02);
        self.step_physics(dt);
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => if let Some(s) = value.as_str() { self.preset = s.to_string(); self.reset(); },
            "particle_count" => if let Some(v) = value.as_i64() { self.count = v.clamp(80, 1400) as usize; self.reset(); },
            "smoothing_radius" => if let Some(v) = value.as_f64() { self.h_rad = v.clamp(8.0, 40.0); },
            "stiffness" => if let Some(v) = value.as_f64() { self.stiffness = v.clamp(50.0, 1200.0); },
            "viscosity" => if let Some(v) = value.as_f64() { self.viscosity = v.clamp(0.0, 60.0); },
            "gravity" => if let Some(v) = value.as_f64() { self.gravity = v.clamp(0.0, 900.0); },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.0005, 0.008); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); },
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 0.1); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "particle_count" => ParamValue::Int(self.count as i64),
            "smoothing_radius" => ParamValue::Float(self.h_rad),
            "stiffness" => ParamValue::Float(self.stiffness),
            "viscosity" => ParamValue::Float(self.viscosity),
            "gravity" => ParamValue::Float(self.gravity),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "damping" => ParamValue::Float(self.damping),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "droplet_impact" => { self.count = 520; self.gravity = 420.0; self.viscosity = 6.0; self.stiffness = 520.0; }
            "fountain" => { self.count = 360; self.gravity = 480.0; self.viscosity = 4.0; self.stiffness = 420.0; }
            "wave_pool" => { self.count = 600; self.gravity = 280.0; self.viscosity = 10.0; self.stiffness = 380.0; }
            "two_cluster" => { self.count = 460; self.gravity = 120.0; self.viscosity = 8.0; self.stiffness = 460.0; }
            _ => { self.count = 500; self.gravity = 300.0; self.viscosity = 8.0; self.stiffness = 450.0; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => self.stir = Some((x as f64, y as f64, 0.0, 0.0)),
            PointerKind::Move => if let Some((_, _, _, _)) = self.stir {
                let (px, py) = self.stir.map(|s| (s.0, s.1)).unwrap_or((x as f64, y as f64));
                let (nx, ny) = (x as f64, y as f64);
                self.stir = Some((nx, ny, (nx - px) * 25.0, (ny - py) * 25.0));
                for p in &mut self.particles {
                    let d2 = (p.x - nx).powi(2) + (p.y - ny).powi(2);
                    if d2 < (self.h_rad * 2.5).powi(2) {
                        p.vx += (nx - px) * 18.0; p.vy += (ny - py) * 18.0;
                    }
                }
            },
            PointerKind::Up => self.stir = None,
            PointerKind::Wheel => if buttons == 0 { self.gravity = (self.gravity * 1.08).min(900.0); } else { self.gravity = (self.gravity * 0.92).max(0.0); },
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mut ke = 0.0; let mut sum_v = 0.0;
        let mut dmin = f64::INFINITY; let mut dmax = 0.0f64;
        for p in &self.particles {
            let s2 = p.vx * p.vx + p.vy * p.vy;
            ke += 0.5 * s2; sum_v += s2.sqrt();
            dmin = dmin.min(p.rho); dmax = dmax.max(p.rho);
        }
        let n = self.particles.len().max(1);
        if !dmin.is_finite() { dmin = 0.0; }
        vec![
            ("Particles".into(), format!("{}", self.particles.len())),
            ("Kinetic E".into(), format!("{:.1}", ke)),
            ("Mean Speed".into(), format!("{:.1}", sum_v / n as f64)),
            ("Density Min".into(), format!("{:.2}", dmin)),
            ("Density Max".into(), format!("{:.2}", dmax)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        let n = self.particles.len().max(1) as f64;
        let ke: f64 = self.particles.iter().map(|p| 0.5 * (p.vx * p.vx + p.vy * p.vy)).sum();
        Some(("Kinetic E".into(), ke / n))
    }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let sx = width as f64 / self.w;
        let sy = height as f64 / self.h;
        let border = [0.24, 0.42, 0.55];
        let (wf, hf) = (width as f32 - 1.0, height as f32 - 1.0);
        dl.line(0.5, 0.5, wf, 0.5, border, 0.7);
        dl.line(wf, 0.5, wf, hf, border, 0.7);
        dl.line(wf, hf, 0.5, hf, border, 0.7);
        dl.line(0.5, hf, 0.5, 0.5, border, 0.7);
        let mut dmax = 1e-6f64;
        for p in &self.particles { dmax = dmax.max(p.rho); }
        let r = ((self.h_rad * 0.42) * sx.min(sy)) as f32;
        for p in &self.particles {
            let speed = (p.vx.hypot(p.vy) / 350.0).min(1.0) as f32;
            let dens = (p.rho / dmax).clamp(0.0, 1.0) as f32;
            let col = [0.15 + 0.75 * speed, 0.35 + 0.45 * dens, 0.85 - 0.55 * speed];
            dl.circle((p.x * sx) as f32, (p.y * sy) as f32, r.max(1.5), col, 0.88);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn particles_finite_and_bounded() {
        let mut sim = SphSim::new(800, 600, 1337);
        for _ in 0..20 { sim.step(1.0 / 60.0); }
        assert!(!sim.particles.is_empty());
        for p in &sim.particles {
            assert!(p.x.is_finite() && p.y.is_finite() && p.vx.is_finite() && p.vy.is_finite());
            assert!(p.x >= 0.0 && p.x <= sim.w && p.y >= 0.0 && p.y <= sim.h);
        }
    }
    #[test]
    fn dam_break_spreads() {
        let mut sim = SphSim::new(800, 600, 1337);
        sim.apply_preset("dam_break");
        let x0: f64 = sim.particles.iter().map(|p| p.x).sum::<f64>() / sim.particles.len() as f64;
        for _ in 0..250 { sim.step(1.0 / 60.0); }
        let x1: f64 = sim.particles.iter().map(|p| p.x).sum::<f64>() / sim.particles.len() as f64;
        assert!(x1 > x0 + 5.0, "dam break did not spread: {x0} -> {x1}");
    }
    #[test]
    fn render_emits_circles() {
        let mut sim = SphSim::new(800, 600, 42);
        for _ in 0..5 { sim.step(1.0 / 60.0); }
        let mut dl = DrawList::default();
        dl.clear([0.04, 0.05, 0.06]);
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.circles.is_empty());
        assert!(!dl.segments.is_empty());
    }
}
