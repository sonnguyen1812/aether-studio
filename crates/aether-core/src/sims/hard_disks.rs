use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const SUBSTEPS: usize = 4;
const BINS: usize = 24;
const STAGE_BG: [f32; 3] = [0.043, 0.055, 0.067];
const WALL_COL: [f32; 3] = [0.42, 0.56, 0.66];
const COPPER: [f32; 3] = [0.82, 0.541, 0.271];
const CYAN: [f32; 3] = [0.435, 0.702, 0.784];
const SAGE: [f32; 3] = [0.498, 0.714, 0.522];
const PARCHMENT: [f32; 3] = [0.945, 0.885, 0.760];
const SCATTER_R: f64 = 0.032;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("particle_count", "Particles", 10.0, 300.0, 10.0, 120.0),
    ParamSpec::range("radius", "Disk Radius", 0.008, 0.04, 0.002, 0.018),
    ParamSpec::range("temperature", "Temperature", 0.1, 5.0, 0.1, 1.0),
    ParamSpec::toggle("show_mb_curve", "Show MB Curve", true),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset"),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "gas_equilibrium", name: "Gas Equilibrium" },
    PresetSpec { id: "heating", name: "Heating" },
    PresetSpec { id: "cooling", name: "Cooling" },
    PresetSpec { id: "piston", name: "Piston Compression" },
    PresetSpec { id: "lorentz", name: "Lorentz Gas" },
];

fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn speed_rgb(t: f32) -> [f32; 3] {
    if t < 0.5 { lerp_rgb(CYAN, SAGE, t * 2.0) } else { lerp_rgb(SAGE, COPPER, (t - 0.5) * 2.0) }
}

fn lorentz_scatterers() -> Vec<[f64; 2]> {
    let mut v = Vec::new();
    for gy in 0..4 {
        for gx in 0..5 {
            let x = 0.14 + gx as f64 * 0.175 + if gy % 2 == 1 { 0.0875 } else { 0.0 };
            let y = 0.14 + gy as f64 * 0.24;
            if x < 0.95 { v.push([x, y]); }
        }
    }
    v
}

pub struct HardDisksSim {
    width: u32, height: u32, particle_count: usize, radius: f64, temperature: f64,
    show_mb_curve: bool, time_scale: f64, seed: u64,
    pos: Vec<[f64; 2]>, vel: Vec<[f64; 2]>, fixed: Vec<[f64; 2]>,
    piston_amp: f64, piston_x: f64, phase: f64, collisions: u64, time: f64,
}

impl HardDisksSim {
    pub const META: SimMeta = SimMeta {
        id: "hard_disks", name: "Hard-Disk Molecular Dynamics", category: "Statistical",
        description: "2D hard-disk gas with elastic disk-disk and wall collisions, velocity rescaling thermostat, and speed histogram compared against the 2D Maxwell-Boltzmann distribution.",
        equation: "m v' = m v + 2(v·n)n  (elastic),  T = ⟨v²⟩/2,  f(v) = (v/T) e^{−v²/2T}",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), particle_count: 120, radius: 0.018,
            temperature: 1.0, show_mb_curve: true, time_scale: 1.0,
            seed: if seed == 0 { 1337 } else { seed },
            pos: Vec::new(), vel: Vec::new(), fixed: Vec::new(),
            piston_amp: 0.0, piston_x: 1.0, phase: 0.0, collisions: 0, time: 0.0,
        };
        s.reset();
        s
    }

    /// Equal-mass elastic disk-disk collision; returns true if a contact impulse was applied.
    fn collide_pair(pos: &mut [[f64; 2]], vel: &mut [[f64; 2]], i: usize, j: usize, r: f64) -> bool {
        let (dx, dy) = (pos[j][0] - pos[i][0], pos[j][1] - pos[i][1]);
        let d2 = dx * dx + dy * dy;
        let min = 2.0 * r;
        if d2 >= min * min || d2 < 1e-18 { return false; }
        let d = d2.sqrt();
        let (nx, ny) = (dx / d, dy / d);
        let push = 0.5 * (min - d + 1e-9);
        pos[i][0] -= nx * push; pos[i][1] -= ny * push;
        pos[j][0] += nx * push; pos[j][1] += ny * push;
        let rel = (vel[i][0] - vel[j][0]) * nx + (vel[i][1] - vel[j][1]) * ny;
        if rel > 0.0 {
            vel[i][0] -= rel * nx; vel[i][1] -= rel * ny;
            vel[j][0] += rel * nx; vel[j][1] += rel * ny;
        }
        true
    }

    fn stats(&self) -> (f64, f64, f64) {
        let n = self.pos.len();
        if n == 0 { return (0.0, 0.0, 0.0); }
        let (mut v2, mut sp) = (0.0, 0.0);
        for v in &self.vel {
            let s2 = v[0] * v[0] + v[1] * v[1];
            v2 += s2; sp += s2.sqrt();
        }
        (v2 / (2.0 * n as f64), 0.5 * v2, sp / n as f64)
    }

    fn rescale_to(&mut self, target: f64) {
        self.temperature = target;
        let (t, _, _) = self.stats();
        if t > 1e-12 {
            let k = (target / t).sqrt();
            for v in &mut self.vel { v[0] *= k; v[1] *= k; }
        } else {
            let sig = target.sqrt();
            let mut rng = Rng::new(self.seed ^ 0xA5A5);
            for v in &mut self.vel { v[0] = rng.gaussian(0.0, sig); v[1] = rng.gaussian(0.0, sig); }
        }
    }
}

impl Simulation for HardDisksSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }

    fn reset(&mut self) {
        let mut rng = Rng::new(self.seed);
        let r = self.radius;
        let right = if self.piston_amp > 0.0 { 0.98 } else { 1.0 };
        self.pos.clear(); self.vel.clear();
        for _ in 0..self.particle_count {
            let mut placed = [0.5, 0.5];
            for _ in 0..400 {
                let cand = [rng.range(r * 1.1, right - r * 1.1), rng.range(r * 1.1, 1.0 - r * 1.1)];
                let ok = self.pos.iter().all(|p| (p[0] - cand[0]).hypot(p[1] - cand[1]) >= 2.0 * r * 1.02)
                    && self.fixed.iter().all(|s| (s[0] - cand[0]).hypot(s[1] - cand[1]) >= r + SCATTER_R + 0.004);
                if ok { placed = cand; break; }
            }
            self.pos.push(placed);
            let sig = self.temperature.max(0.1).sqrt();
            self.vel.push([rng.gaussian(0.0, sig), rng.gaussian(0.0, sig)]);
        }
        self.collisions = 0; self.time = 0.0; self.phase = 0.0;
        self.piston_x = if self.piston_amp > 0.0 { 0.75 } else { 1.0 };
        self.rescale_to(self.temperature);
    }

    fn step(&mut self, dt: f32) {
        let total = (dt as f64).clamp(1e-4, 0.05) * self.time_scale;
        let h = total / SUBSTEPS as f64;
        for _ in 0..SUBSTEPS {
            let mut wall_u = 0.0;
            if self.piston_amp > 0.0 {
                self.phase += h * 1.2;
                self.piston_x = (0.75 + self.piston_amp * self.phase.sin()).clamp(0.45, 0.98);
                wall_u = self.piston_amp * 1.2 * self.phase.cos();
            } else { self.piston_x = 1.0; }
            let (r, right, n) = (self.radius, self.piston_x, self.pos.len());
            for i in 0..n {
                self.pos[i][0] += self.vel[i][0] * h;
                self.pos[i][1] += self.vel[i][1] * h;
            }
            let mut colls = 0u64;
            for i in 0..n {
                let (mut vx, mut vy) = (self.vel[i][0], self.vel[i][1]);
                let mut hit = false;
                if self.pos[i][0] < r { self.pos[i][0] = r; if vx < 0.0 { vx = -vx; hit = true; } }
                if self.pos[i][0] > right - r {
                    self.pos[i][0] = right - r;
                    if vx > wall_u { vx = 2.0 * wall_u - vx; hit = true; }
                }
                if self.pos[i][1] < r { self.pos[i][1] = r; if vy < 0.0 { vy = -vy; hit = true; } }
                if self.pos[i][1] > 1.0 - r { self.pos[i][1] = 1.0 - r; if vy > 0.0 { vy = -vy; hit = true; } }
                self.vel[i][0] = vx; self.vel[i][1] = vy;
                if hit { colls += 1; }
                for &[sx, sy] in &self.fixed {
                    let (dx, dy) = (self.pos[i][0] - sx, self.pos[i][1] - sy);
                    let d2 = dx * dx + dy * dy;
                    let min = r + SCATTER_R;
                    if d2 < min * min && d2 > 1e-18 {
                        let d = d2.sqrt();
                        let (nx, ny) = (dx / d, dy / d);
                        self.pos[i][0] = sx + nx * (min + 1e-9);
                        self.pos[i][1] = sy + ny * (min + 1e-9);
                        let vn = self.vel[i][0] * nx + self.vel[i][1] * ny;
                        if vn < 0.0 {
                            self.vel[i][0] -= 2.0 * vn * nx; self.vel[i][1] -= 2.0 * vn * ny;
                            colls += 1;
                        }
                    }
                }
            }
            for i in 0..n {
                for j in (i + 1)..n {
                    if Self::collide_pair(&mut self.pos, &mut self.vel, i, j, r) { colls += 1; }
                }
            }
            self.collisions += colls;
        }
        self.time += total;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "particle_count" => if let Some(v) = value.as_i64() {
                let n = v.clamp(10, 300) as usize;
                if n != self.particle_count { self.particle_count = n; self.reset(); }
            },
            "radius" => if let Some(v) = value.as_f64() {
                let r = v.clamp(0.008, 0.04);
                if (r - self.radius).abs() > 1e-9 { self.radius = r; self.reset(); }
            },
            "temperature" => if let Some(v) = value.as_f64() { self.rescale_to(v.clamp(0.1, 5.0)); },
            "show_mb_curve" => if let Some(v) = value.as_bool() { self.show_mb_curve = v; },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 4.0); },
            "seed" => if let Some(v) = value.as_i64() {
                let s = v.clamp(1, 9999) as u64;
                if s != self.seed { self.seed = s; self.reset(); }
            },
            "reset" => self.reset(),
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "particle_count" => ParamValue::Int(self.particle_count as i64),
            "radius" => ParamValue::Float(self.radius),
            "temperature" => ParamValue::Float(self.temperature),
            "show_mb_curve" => ParamValue::Bool(self.show_mb_curve),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.particle_count = 120; self.radius = 0.018; self.temperature = 1.0;
        self.piston_amp = 0.0; self.fixed.clear(); self.show_mb_curve = true;
        match preset_id {
            "heating" => { self.temperature = 2.8; }
            "cooling" => { self.temperature = 0.35; }
            "piston" => { self.particle_count = 100; self.radius = 0.016; self.piston_amp = 0.2; }
            "lorentz" => { self.particle_count = 10; self.radius = 0.012; self.fixed = lorentz_scatterers(); }
            _ => {}
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if !matches!(kind, PointerKind::Down | PointerKind::Move) || (kind == PointerKind::Move && buttons == 0) { return; }
        let (w, h) = (self.width as f32, self.height as f32);
        let (x0, y0, bw, bh) = (18.0, 18.0, (w - 36.0).max(1.0), (h - 36.0).max(1.0));
        let wx = ((x - x0) / bw).clamp(0.0, 1.0) as f64;
        let wy = (1.0 - (y - y0) / bh).clamp(0.0, 1.0) as f64;
        for (p, v) in self.pos.iter().zip(self.vel.iter_mut()) {
            let (dx, dy) = (p[0] - wx, p[1] - wy);
            let d = dx.hypot(dy);
            if d < 0.18 {
                let k = 1.4 * (1.0 - d / 0.18);
                let (nx, ny) = if d > 1e-9 { (dx / d, dy / d) } else { (0.0, 1.0) };
                v[0] += nx * k; v[1] += ny * k;
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let (t, ke, mean) = self.stats();
        let area = ((self.piston_x - 0.02).max(0.1)) * 0.96;
        let pressure = self.pos.len() as f64 * t / area;
        vec![
            ("Temperature".into(), format!("{:.3}", t)),
            ("Kinetic Energy".into(), format!("{:.3}", ke)),
            ("Pressure".into(), format!("{:.3}", pressure)),
            ("Collisions".into(), format!("{}", self.collisions)),
            ("Mean Speed".into(), format!("{:.3}", mean)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Temperature".into(), self.stats().0)) }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        dl.background = STAGE_BG;
        let w = if width > 0 { width } else { self.width } as f32;
        let h = if height > 0 { height } else { self.height } as f32;
        let (x0, y0, bw, bh) = (18.0_f32, 18.0_f32, (w - 36.0).max(1.0), (h - 36.0).max(1.0));
        let map = |nx: f32, ny: f32| (x0 + nx * bw, y0 + (1.0 - ny) * bh);
        let scale = bw.min(bh);
        let (tl, br) = (map(0.0, 1.0), map(1.0, 0.0));
        dl.line(tl.0, tl.1, br.0, tl.1, WALL_COL, 0.85);
        dl.line(br.0, tl.1, br.0, br.1, WALL_COL, 0.85);
        dl.line(br.0, br.1, tl.0, br.1, WALL_COL, 0.85);
        dl.line(tl.0, br.1, tl.0, tl.1, WALL_COL, 0.85);
        if self.piston_amp > 0.0 {
            let (px, top) = (map(self.piston_x as f32, 1.0).0, map(self.piston_x as f32, 0.0));
            dl.line(px, top.1, px, top.1 + bh, COPPER, 0.95);
        }
        let (t, _, _) = self.stats();
        let vref = (3.0 * t.max(0.05).sqrt()) as f32;
        for &[sx, sy] in &self.fixed {
            let (mx, my) = map(sx as f32, sy as f32);
            dl.circle(mx, my, (SCATTER_R as f32 * scale).max(2.0), WALL_COL, 0.75);
        }
        for (p, v) in self.pos.iter().zip(self.vel.iter()) {
            let (mx, my) = map(p[0] as f32, p[1] as f32);
            let sp = v[0].hypot(v[1]) as f32;
            let rgb = speed_rgb((sp / vref).clamp(0.0, 1.0));
            dl.circle(mx, my, (self.radius as f32 * scale).max(1.8), rgb, 0.9);
        }
        if self.show_mb_curve && self.pos.len() > 1 && t > 1e-6 {
            let isz = (w * 0.26).min(h * 0.30).max(90.0);
            let (ix, iy) = (x0 + bw - isz - 8.0, y0 + bh - isz - 8.0);
            let (ix1, iy1) = (ix + isz, iy + isz);
            for (a, b) in [((ix, iy), (ix1, iy)), ((ix1, iy), (ix1, iy1)), ((ix1, iy1), (ix, iy1)), ((ix, iy1), (ix, iy))] {
                dl.line(a.0, a.1, b.0, b.1, WALL_COL, 0.45);
            }
            let vmax = (4.0 * t.sqrt()).max(1.0);
            let dv = vmax / BINS as f64;
            let mut counts = [0usize; BINS];
            for v in &self.vel {
                let sp = v[0].hypot(v[1]);
                let b = (sp / dv) as usize;
                if b < BINS { counts[b] += 1; }
            }
            let peak = (-0.5_f64).exp() / t.sqrt();
            let ymax = 2.0 * peak;
            let n = self.pos.len() as f64;
            for (b, &c) in counts.iter().enumerate() {
                let dens = c as f64 / (n * dv);
                let hgt = (dens / ymax).clamp(0.0, 1.0) as f32;
                let sx = ix + (b as f32 + 0.5) / BINS as f32 * isz;
                dl.line(sx, iy1, sx, iy1 - hgt * isz, CYAN, 0.65);
            }
            let pts = 40usize;
            let mut prev = (ix, iy1);
            for k in 1..=pts {
                let v = k as f64 / pts as f64 * vmax;
                let f = (v / t) * (-v * v / (2.0 * t)).exp();
                let cur = (ix + k as f32 / pts as f32 * isz, iy1 - (f / ymax).clamp(0.0, 1.0) as f32 * isz);
                dl.line(prev.0, prev.1, cur.0, cur.1, PARCHMENT, 0.95);
                prev = cur;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elastic_collision_conserves_momentum_and_ke() {
        let mut pos: [[f64; 2]; 2] = [[0.4, 0.5], [0.42, 0.5]];
        let mut vel: [[f64; 2]; 2] = [[1.2, 0.3], [-0.4, -0.2]];
        let (px0, py0) = (vel[0][0] + vel[1][0], vel[0][1] + vel[1][1]);
        let ke0 = 0.5 * (vel[0][0].powi(2) + vel[0][1].powi(2) + vel[1][0].powi(2) + vel[1][1].powi(2));
        assert!(HardDisksSim::collide_pair(&mut pos, &mut vel, 0, 1, 0.02));
        let (px1, py1) = (vel[0][0] + vel[1][0], vel[0][1] + vel[1][1]);
        let ke1 = 0.5 * (vel[0][0].powi(2) + vel[0][1].powi(2) + vel[1][0].powi(2) + vel[1][1].powi(2));
        assert!((px0 - px1).abs() < 1e-12 && (py0 - py1).abs() < 1e-12, "momentum not conserved");
        assert!((ke0 - ke1).abs() < 1e-12, "KE not conserved: {ke0} vs {ke1}");
        let d = (pos[1][0] - pos[0][0]).hypot(pos[1][1] - pos[0][1]);
        assert!(d >= 0.04 - 1e-9, "disks still overlapping: {d}");
    }

    #[test]
    fn speeds_and_positions_stay_bounded() {
        for preset in ["gas_equilibrium", "heating", "cooling", "piston", "lorentz"] {
            let mut sim = HardDisksSim::new(800, 600, 1337);
            sim.apply_preset(preset);
            for _ in 0..120 { sim.step(1.0 / 60.0); }
            for (p, v) in sim.pos.iter().zip(sim.vel.iter()) {
                let sp = v[0].hypot(v[1]);
                assert!(sp.is_finite() && sp < 25.0, "{preset}: unbounded speed {sp}");
                assert!(p[0] >= -1e-6 && p[0] <= 1.0 + 1e-6 && p[1] >= -1e-6 && p[1] <= 1.0 + 1e-6, "{preset}: escaped {p:?}");
            }
            assert!(sim.collisions > 0, "{preset}: no collisions");
        }
    }

    #[test]
    fn render_emits_circles_and_segments() {
        let mut sim = HardDisksSim::new(800, 600, 42);
        for _ in 0..30 { sim.step(1.0 / 60.0); }
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(dl.circles.len() >= sim.pos.len() * 7, "missing disk circles");
        assert!(dl.segments.len() >= 4 * 8, "missing wall/curve segments");
        for c in dl.circles.chunks_exact(7) {
            assert!(c[0].is_finite() && c[1].is_finite() && c[2] > 0.0 && c[6] >= 0.0 && c[6] <= 1.0);
        }
        for s in dl.segments.chunks_exact(8) {
            assert!(s[0].is_finite() && s[1].is_finite() && s[2].is_finite() && s[3].is_finite());
            assert!(s[7] >= 0.0 && s[7] <= 1.0);
        }
        let m = sim.metrics();
        assert_eq!(m.len(), 5);
        assert!(m.iter().any(|(k, _)| k == "Pressure"));
    }
}
