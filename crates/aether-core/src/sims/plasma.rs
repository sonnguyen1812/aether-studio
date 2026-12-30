use std::collections::VecDeque;
use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;

const COPPER: [f32; 3] = [0.84, 0.56, 0.32];
const CYAN: [f32; 3] = [0.36, 0.68, 0.82];
const SAGE: [f32; 3] = [0.55, 0.73, 0.56];
const TERRACOTTA: [f32; 3] = [0.78, 0.48, 0.34];
const PARCHMENT: [f32; 3] = [0.86, 0.82, 0.72];
const GRID: [f32; 3] = [0.22, 0.28, 0.32];
const COLORS: [[f32; 3]; 5] = [COPPER, CYAN, SAGE, TERRACOTTA, PARCHMENT];

const MODE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "exb", label: "Uniform B + E (ExB Drift)" },
    SelectOption { value: "mirror", label: "Magnetic Mirror Bottle" },
    SelectOption { value: "penning", label: "Penning Trap" },
    SelectOption { value: "dipole", label: "Current-Wire Dipole" },
    SelectOption { value: "coulomb", label: "Two-Body Coulomb" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("field_mode", "Field Mode", "exb", MODE_OPTIONS),
    ParamSpec::range_unit("b_strength", "Magnetic Field B", 0.0, 3.0, 0.05, 1.0, "T"),
    ParamSpec::range_unit("e_strength", "Electric Field E", 0.0, 2.0, 0.05, 0.6, "V/m"),
    ParamSpec::range("charge", "Charge q/m", -2.0, 2.0, 0.25, 1.0),
    ParamSpec::range_unit("dt", "Step dt", 0.002, 0.04, 0.001, 0.01, "s"),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 300.0, 10.0, 110.0),
    ParamSpec::range("particle_count", "Particles", 1.0, 48.0, 1.0, 18.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "exb", name: "ExB Drift" },
    PresetSpec { id: "mirror", name: "Magnetic Mirror" },
    PresetSpec { id: "penning", name: "Penning Trap" },
    PresetSpec { id: "dipole", name: "Dipole Loop" },
    PresetSpec { id: "coulomb", name: "Coulomb Orbit" },
];

#[derive(Clone)]
struct Particle {
    pos: [f64; 3],
    vel: [f64; 3],
    trail: VecDeque<(f32, f32)>,
}

pub struct PlasmaSim {
    width: u32,
    height: u32,
    seed: u64,
    field_mode: String,
    b_strength: f64,
    e_strength: f64,
    charge: f64,
    dt: f64,
    trail_length: usize,
    particle_count: usize,
    time_scale: f64,
    zoom: f32,
    time: f64,
    particles: Vec<Particle>,
    pointer_pos: Option<(f32, f32)>,
    dragging: bool,
    pulse: f32,
}

#[inline]
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn field_at(mode: &str, b: f64, e: f64, p: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let (x, y, z) = (p[0], p[1], p[2]);
    match mode {
        "mirror" => (
            [b * (1.0 + 0.12 * x * x), -0.12 * b * x * y, -0.12 * b * x * z],
            [0.0; 3],
        ),
        "penning" => ([0.0, 0.0, b], [-0.35 * e * x, -0.35 * e * y, 0.0]),
        "dipole" => {
            let r2 = x * x + y * y;
            ([0.0, 0.0, b * 64.0 * (32.0 - r2) / (2.0 * (16.0 + r2).powf(2.5))], [0.0; 3])
        }
        "coulomb" => {
            let r2 = x * x + y * y + z * z + 0.25;
            let f = 10.0 * e / (r2 * r2.sqrt());
            ([0.0; 3], [f * x, f * y, f * z])
        }
        _ => ([0.0, 0.0, b], [e, 0.0, 0.0]),
    }
}

fn boris_push(qm: f64, p: &mut Particle, h: f64, b: [f64; 3], e: [f64; 3]) {
    let mut v = p.vel;
    for k in 0..3 { v[k] += 0.5 * h * qm * e[k]; }
    let t = [0.5 * h * qm * b[0], 0.5 * h * qm * b[1], 0.5 * h * qm * b[2]];
    let inv = 1.0 / (1.0 + t[0] * t[0] + t[1] * t[1] + t[2] * t[2]);
    let s = [2.0 * t[0] * inv, 2.0 * t[1] * inv, 2.0 * t[2] * inv];
    let vp = cross(v, t);
    let vpp = cross([v[0] + vp[0], v[1] + vp[1], v[2] + vp[2]], s);
    let mut vn = [v[0] + vpp[0], v[1] + vpp[1], v[2] + vpp[2]];
    for k in 0..3 {
        vn[k] += 0.5 * h * qm * e[k];
        p.pos[k] += vn[k] * h;
    }
    p.vel = vn;
}

impl PlasmaSim {
    pub const META: SimMeta = SimMeta {
        id: "plasma",
        name: "Charged Particle Plasma",
        category: "Electromagnetism",
        description: "Boris-pushed charged particles in electric and magnetic fields: ExB drift, magnetic mirror, Penning trap, dipole and Coulomb orbits.",
        equation: "m dv/dt = q (E + v x B),  dx/dt = v",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), seed,
            field_mode: "exb".into(), b_strength: 1.0, e_strength: 0.6, charge: 1.0,
            dt: 0.01, trail_length: 110, particle_count: 18, time_scale: 1.0,
            zoom: 1.0, time: 0.0, particles: Vec::new(), pointer_pos: None,
            dragging: false, pulse: 0.0,
        };
        s.reset();
        s
    }

    fn spawn_particle(mode: &str, e: f64, q: f64, cap: usize, i: usize, rng: &mut Rng) -> Particle {
        use std::f64::consts::{FRAC_PI_2, TAU};
        let (pos, vel) = match mode {
            "mirror" => {
                let (vp, ang) = (rng.range(0.5, 1.0), rng.range(0.0, TAU));
                let ratio = rng.range(0.8, 1.7) * if i % 2 == 0 { 1.0 } else { -1.0 };
                ([rng.range(-1.5, 1.5), rng.range(-2.5, 2.5), rng.range(-2.5, 2.5)],
                 [vp * ratio, vp * ang.cos(), vp * ang.sin()])
            }
            "penning" | "dipole" => {
                let (rmin, rmax, vmin, vmax, jit) = if mode == "penning" {
                    (0.5, 4.0, 0.15, 0.7, 0.5)
                } else { (1.5, 9.5, 0.5, 1.5, 0.7) };
                let (r, a, v) = (rng.range(rmin, rmax), rng.range(0.0, TAU), rng.range(vmin, vmax));
                let va = a + FRAC_PI_2 + rng.range(-jit, jit);
                ([r * a.cos(), r * a.sin(), 0.0], [v * va.cos(), v * va.sin(), 0.0])
            }
            "coulomb" => {
                let (r, a) = (rng.range(2.0, 8.0), rng.range(0.0, TAU));
                let v = (10.0 * e.max(0.05) * q.abs().max(0.1) / r).sqrt() * rng.range(0.75, 1.15);
                let va = a + FRAC_PI_2 * if q < 0.0 { 1.0 } else { -1.0 };
                ([r * a.cos(), r * a.sin(), 0.0], [v * va.cos(), v * va.sin(), 0.0])
            }
            _ => {
                let (v, a) = (rng.range(0.6, 1.4), rng.range(0.0, TAU));
                ([rng.range(-8.0, 8.0), rng.range(-7.0, 7.0), 0.0], [v * a.cos(), v * a.sin(), 0.0])
            }
        };
        Particle { pos, vel, trail: VecDeque::with_capacity(cap.min(300)) }
    }

    fn ppu(&self) -> f64 { (self.height as f64 / 20.0) * self.zoom as f64 }

    fn world_extents(&self) -> (f64, f64) {
        let p = self.ppu();
        (self.width as f64 * 0.5 / p, self.height as f64 * 0.5 / p)
    }

    fn screen_to_world(&self, x: f32, y: f32) -> (f64, f64) {
        let p = self.ppu();
        ((x as f64 - self.width as f64 * 0.5) / p, (self.height as f64 * 0.5 - y as f64) / p)
    }

    fn apply_pulse(&mut self, wx: f64, wy: f64, strength: f64) {
        for p in &mut self.particles {
            let (dx, dy) = (p.pos[0] - wx, p.pos[1] - wy);
            let d = (dx * dx + dy * dy).sqrt();
            if d < 3.2 && d > 1e-6 {
                let f = strength * (1.0 - d / 3.2) / (0.25 + d * 0.4);
                p.vel[0] += f * dx / d;
                p.vel[1] += f * dy / d;
            }
        }
        self.pulse = 1.0;
    }
}

impl Simulation for PlasmaSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        let mut rng = Rng::new(self.seed);
        self.time = 0.0;
        self.pulse = 0.0;
        self.particles.clear();
        for i in 0..self.particle_count.max(1) {
            let mut p = Self::spawn_particle(&self.field_mode, self.e_strength, self.charge, self.trail_length, i, &mut rng);
            if self.trail_length > 0 {
                p.trail.push_back((p.pos[0] as f32, p.pos[1] as f32));
            }
            self.particles.push(p);
        }
    }

    fn step(&mut self, dt: f32) {
        let total = (dt as f64).max(0.0) * self.time_scale;
        if total <= 0.0 { return; }
        let n = ((total / self.dt.clamp(0.001, 0.04)).ceil() as usize).clamp(1, 32);
        let h = total / n as f64;
        let (hw, hh) = self.world_extents();
        let max_trail = self.trail_length.min(300);
        let is_exb = self.field_mode == "exb";
        let (mode_key, b_key, e_key, q_key) = (self.field_mode.clone(), self.b_strength, self.e_strength, self.charge);
        let mut rng = Rng::new(self.seed ^ self.time.to_bits().wrapping_mul(0x9e3779b97f4a7c15));
        for p in &mut self.particles {
            for _ in 0..n {
                let (b, e) = field_at(&mode_key, b_key, e_key, p.pos);
                boris_push(q_key, p, h, b, e);
            }
            if is_exb {
                for (k, lim) in [(0, hw), (1, hh)] {
                    if p.pos[k] > lim { p.pos[k] -= 2.0 * lim; p.trail.clear(); }
                    else if p.pos[k] < -lim { p.pos[k] += 2.0 * lim; p.trail.clear(); }
                }
            } else {
                let r2 = p.pos[0] * p.pos[0] + p.pos[1] * p.pos[1] + p.pos[2] * p.pos[2];
                if !r2.is_finite() || r2 > 2500.0 {
                    let fresh = Self::spawn_particle(&mode_key, e_key, q_key, max_trail, p.trail.len() % 5, &mut rng);
                    p.pos = fresh.pos;
                    p.vel = fresh.vel;
                    p.trail.clear();
                }
            }
            if max_trail > 0 {
                p.trail.push_back((p.pos[0] as f32, p.pos[1] as f32));
                while p.trail.len() > max_trail { p.trail.pop_front(); }
            } else { p.trail.clear(); }
        }
        self.time += total;
        self.pulse = (self.pulse - (total as f32) * 2.5).max(0.0);
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let num = |cur: f64| value.as_f64().unwrap_or(cur);
        match key {
            "field_mode" => {
                if let Some(s) = value.as_str() {
                    if MODE_OPTIONS.iter().any(|o| o.value == s) {
                        self.field_mode = s.to_string();
                        self.reset();
                    }
                }
            }
            "b_strength" => self.b_strength = num(self.b_strength).clamp(0.0, 3.0),
            "e_strength" => self.e_strength = num(self.e_strength).clamp(0.0, 2.0),
            "charge" => self.charge = num(self.charge).clamp(-2.0, 2.0),
            "dt" => self.dt = num(self.dt).clamp(0.002, 0.04),
            "trail_length" => {
                self.trail_length = num(self.trail_length as f64).round().clamp(0.0, 300.0) as usize;
                for p in &mut self.particles {
                    while p.trail.len() > self.trail_length { p.trail.pop_front(); }
                }
            }
            "particle_count" => {
                let n = num(self.particle_count as f64).round().clamp(1.0, 48.0) as usize;
                if n != self.particle_count { self.particle_count = n; self.reset(); }
            }
            "time_scale" => self.time_scale = num(self.time_scale).clamp(0.1, 4.0),
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "field_mode" => ParamValue::Str(self.field_mode.clone()),
            "b_strength" => ParamValue::Float(self.b_strength),
            "e_strength" => ParamValue::Float(self.e_strength),
            "charge" => ParamValue::Float(self.charge),
            "dt" => ParamValue::Float(self.dt),
            "trail_length" => ParamValue::Int(self.trail_length as i64),
            "particle_count" => ParamValue::Int(self.particle_count as i64),
            "time_scale" => ParamValue::Float(self.time_scale),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        let (mode, b, e, q, n, trail) = match preset_id {
            "mirror" => ("mirror", 1.2, 0.0, 1.0, 18, 120),
            "penning" => ("penning", 1.6, 0.8, 1.0, 20, 140),
            "dipole" => ("dipole", 1.2, 0.0, 1.0, 20, 120),
            "coulomb" => ("coulomb", 0.0, 1.0, -1.0, 20, 120),
            _ => ("exb", 1.0, 0.6, 1.0, 20, 120),
        };
        self.field_mode = mode.into();
        (self.b_strength, self.e_strength, self.charge) = (b, e, q);
        (self.particle_count, self.trail_length, self.zoom) = (n, trail, 1.0);
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                let (wx, wy) = self.screen_to_world(x, y);
                self.dragging = true;
                self.pointer_pos = Some((wx as f32, wy as f32));
                self.apply_pulse(wx, wy, 2.8);
            }
            PointerKind::Move => {
                let (wx, wy) = self.screen_to_world(x, y);
                self.pointer_pos = Some((wx as f32, wy as f32));
                if self.dragging && (buttons & 1) != 0 { self.apply_pulse(wx, wy, 0.35); }
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                self.zoom = (self.zoom * if buttons > 0 { 0.9 } else { 1.1 }).clamp(0.4, 3.0);
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let n = self.particles.len().max(1) as f64;
        let (v_sum, v2_sum) = self.particles.iter().fold((0.0, 0.0), |(vs, v2), p| {
            let v = (p.vel[0] * p.vel[0] + p.vel[1] * p.vel[1] + p.vel[2] * p.vel[2]).sqrt();
            (vs + v, v2 + v * v)
        });
        let (v_avg, ke) = (v_sum / n, 0.5 * v2_sum / n);
        let (b_eff, q_eff) = (self.b_strength.abs().max(1e-6), self.charge.abs().max(1e-6));
        vec![
            ("Mode".into(), self.field_mode.clone()),
            ("Particles".into(), format!("{}", self.particles.len())),
            ("Avg Speed".into(), format!("{v_avg:.3}")),
            ("Cyclotron r_c".into(), format!("{:.3}", v_avg / (q_eff * b_eff))),
            ("Cyclotron ω_c".into(), format!("{:.3} rad/s", q_eff * b_eff)),
            ("Mean Kinetic E".into(), format!("{ke:.4}")),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        let n = self.particles.len().max(1) as f64;
        let ke = self.particles.iter()
            .map(|p| 0.5 * (p.vel[0] * p.vel[0] + p.vel[1] * p.vel[1] + p.vel[2] * p.vel[2]))
            .sum::<f64>() / n;
        Some(("Mean Kinetic E".into(), ke))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width as f32, height as f32);
        let (cx, cy) = (w * 0.5, h * 0.5);
        let ppu = (h / 20.0) * self.zoom;
        let tx = |x: f32| cx + x * ppu;
        let ty = |y: f32| cy - y * ppu;
        for g in (-10..=10).step_by(5) {
            let (x, y) = (tx(g as f32), ty(g as f32));
            dl.line(x, 0.0, x, h, GRID, 0.18);
            dl.line(0.0, y, w, y, GRID, 0.18);
        }
        match self.field_mode.as_str() {
            "exb" => {
                for i in 0..6 {
                    let y = ty(-7.5 + i as f32 * 3.0);
                    let (x1, x2) = (tx(-11.0), tx(-9.0));
                    dl.line(x1, y, x2, y, CYAN, 0.35);
                    dl.line(x2, y, x2 - 8.0, y - 4.0, CYAN, 0.35);
                    dl.line(x2, y, x2 - 8.0, y + 4.0, CYAN, 0.35);
                }
            }
            "mirror" => {
                dl.line(tx(-9.0), ty(0.0), tx(9.0), ty(0.0), GRID, 0.5);
                for side in [-7.0_f32, 7.0] {
                    let x = tx(side);
                    dl.line(x, ty(-4.5), x, ty(4.5), COPPER, 0.7);
                    dl.circle(x, ty(-4.5), 3.5, COPPER, 0.6);
                    dl.circle(x, ty(4.5), 3.5, COPPER, 0.6);
                }
            }
            "penning" => {
                dl.circle(cx, cy, 7.0 * ppu, SAGE, 0.35);
                dl.line(cx - 8.0, cy, cx + 8.0, cy, PARCHMENT, 0.4);
                dl.line(cx, cy - 8.0, cx, cy + 8.0, PARCHMENT, 0.4);
            }
            "dipole" => {
                dl.circle(cx, cy, 4.0 * ppu, COPPER, 0.75);
                dl.circle(cx, cy, 5.66 * ppu, CYAN, 0.22);
                dl.circle(cx, cy, 3.0, TERRACOTTA, 0.8);
            }
            "coulomb" => {
                dl.circle(cx, cy, 8.0 * ppu, GRID, 0.45);
                dl.circle(cx, cy, 14.0 * ppu, GRID, 0.28);
                dl.circle(cx, cy, 6.0, TERRACOTTA, 0.95);
            }
            _ => {}
        }
        if self.trail_length > 0 {
            for (pi, p) in self.particles.iter().enumerate() {
                let col = COLORS[pi % COLORS.len()];
                let len = p.trail.len();
                for j in 1..len {
                    let (x1, y1) = p.trail[j - 1];
                    let (x2, y2) = p.trail[j];
                    let (sx1, sy1, sx2, sy2) = (tx(x1), ty(y1), tx(x2), ty(y2));
                    if (sx2 - sx1).abs() < w * 0.5 && (sy2 - sy1).abs() < h * 0.5 {
                        let t = j as f32 / len as f32;
                        dl.line(sx1, sy1, sx2, sy2, col, 0.08 + 0.72 * t * t);
                    }
                }
            }
        }
        for (pi, p) in self.particles.iter().enumerate() {
            let col = COLORS[pi % COLORS.len()];
            let (sx, sy) = (tx(p.pos[0] as f32), ty(p.pos[1] as f32));
            let spd = (p.vel[0] * p.vel[0] + p.vel[1] * p.vel[1] + p.vel[2] * p.vel[2]).sqrt() as f32;
            dl.circle(sx, sy, 2.4 + spd.min(2.0) * 0.8, col, 0.95);
            dl.circle(sx, sy, 6.0 + spd.min(2.0) * 1.5, col, 0.14);
        }
        if let Some((px, py)) = self.pointer_pos {
            let (sx, sy) = (tx(px), ty(py));
            dl.circle(sx, sy, 12.0 + self.pulse * 18.0, PARCHMENT, 0.35 + self.pulse * 0.4);
            if self.dragging { dl.circle(sx, sy, 3.2 * ppu, CYAN, 0.18); }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn single_particle_sim(mode: &str, b: f64, e: f64, q: f64, vel: [f64; 3]) -> PlasmaSim {
        let mut sim = PlasmaSim::new(800, 600, 42);
        sim.field_mode = mode.into();
        (sim.b_strength, sim.e_strength, sim.charge) = (b, e, q);
        (sim.dt, sim.time_scale, sim.trail_length) = (0.005, 1.0, 10);
        sim.particles.clear();
        sim.particles.push(Particle { pos: [0.0; 3], vel, trail: VecDeque::new() });
        sim
    }

    #[test]
    fn cyclotron_radius_and_period() {
        // B=1 along z, q=1, v=(1,0,0): r_c = v/(qB) = 1, T = 2*pi/(qB), centre (0,-1).
        let mut sim = single_particle_sim("exb", 1.0, 0.0, 1.0, [1.0, 0.0, 0.0]);
        let dt = 0.005_f64;
        let steps = (std::f64::consts::TAU / dt).round() as usize;
        let mut max_r = 0.0_f64;
        for _ in 0..steps {
            sim.step(dt as f32);
            let p = &sim.particles[0];
            let r = (p.pos[0] * p.pos[0] + (p.pos[1] + 1.0) * (p.pos[1] + 1.0)).sqrt();
            max_r = max_r.max(r);
        }
        let p = &sim.particles[0];
        let back = (p.pos[0] * p.pos[0] + p.pos[1] * p.pos[1]).sqrt();
        assert!((max_r - 1.0).abs() < 0.02, "cyclotron radius {max_r} != 1");
        assert!(back < 0.05, "did not return after one period: {back}");
        assert!((p.vel[0] - 1.0).abs() < 0.02 && p.vel[1].abs() < 0.02);
    }

    #[test]
    fn energy_conserved_in_static_b() {
        let mut sim = single_particle_sim("exb", 1.5, 0.0, 1.0, [0.8, 0.6, 0.0]);
        let ke0 = 0.5 * (0.8_f64 * 0.8 + 0.6 * 0.6);
        for _ in 0..400 { sim.step(0.01); }
        let p = &sim.particles[0];
        let ke1 = 0.5 * (p.vel[0] * p.vel[0] + p.vel[1] * p.vel[1] + p.vel[2] * p.vel[2]);
        assert!((ke1 - ke0).abs() < 1e-9, "kinetic energy drift: {ke0} -> {ke1}");
        let mut mir = single_particle_sim("mirror", 1.2, 0.0, 1.0, [1.0, 0.6, 0.4]);
        let e0 = 0.5 * (1.0_f64 + 0.36 + 0.16);
        for _ in 0..200 { mir.step(0.01); }
        let pm = &mir.particles[0];
        let e1 = 0.5 * (pm.vel[0] * pm.vel[0] + pm.vel[1] * pm.vel[1] + pm.vel[2] * pm.vel[2]);
        assert!((e1 - e0).abs() < 0.01, "mirror energy drift: {e0} -> {e1}");
    }

    #[test]
    fn render_emits_segments_and_circles() {
        let mut sim = PlasmaSim::new(800, 600, 7);
        for _ in 0..10 { sim.step(0.016); }
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.segments.is_empty(), "expected trail/field segments");
        assert!(!dl.circles.is_empty(), "expected particle/marker circles");
        assert!(dl.segments.len() % 8 == 0);
        assert!(dl.circles.len() % 7 == 0);
    }
}
