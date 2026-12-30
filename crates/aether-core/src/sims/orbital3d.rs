use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::{Rng, Vec3};

const COLORS: [[f32; 3]; 8] = [
    [0.43, 0.72, 0.82],
    [0.93, 0.62, 0.32],
    [0.88, 0.78, 0.42],
    [0.55, 0.82, 0.58],
    [0.90, 0.45, 0.42],
    [0.95, 0.85, 0.58],
    [0.72, 0.56, 0.90],
    [0.50, 0.82, 0.88],
];

const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "solar_system_3d", label: "Solar System 3D" },
    SelectOption { value: "binary_stars", label: "Binary Stars" },
    SelectOption { value: "figure_eight_3d", label: "Figure-8 3D" },
    SelectOption { value: "trojan_asteroids", label: "L4/L5 Trojan Asteroids" },
    SelectOption { value: "inclined_planets", label: "Inclined Planets" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Scenario", "solar_system_3d", PRESET_OPTIONS),
    ParamSpec::range("count", "Planets / Bodies", 3.0, 120.0, 1.0, 8.0),
    ParamSpec::range("gravity", "Gravity G", 0.1, 5.0, 0.05, 1.0),
    ParamSpec::range("softening", "Softening ε", 0.0, 5.0, 0.05, 0.5),
    ParamSpec::range("dt", "Time Step", 0.0005, 0.02, 0.0005, 0.003),
    ParamSpec::range("time_scale", "Speed", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 300.0, 10.0, 120.0),
    ParamSpec::range("yaw", "Camera Yaw", -3.1416, 3.1416, 0.02, 0.6),
    ParamSpec::range("pitch", "Camera Pitch", -1.4, 1.4, 0.02, 0.45),
    ParamSpec::range("zoom", "Camera Zoom", 0.25, 5.0, 0.05, 1.0),
    ParamSpec::toggle("auto_rotate", "Auto Rotate", true),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "solar_system_3d", name: "Solar System 3D" },
    PresetSpec { id: "binary_stars", name: "Binary Stars" },
    PresetSpec { id: "figure_eight_3d", name: "Figure-8 3D" },
    PresetSpec { id: "trojan_asteroids", name: "L4/L5 Trojan Asteroids" },
    PresetSpec { id: "inclined_planets", name: "Inclined Planets" },
];

struct Body {
    mass: f64,
    pos: Vec3,
    vel: Vec3,
    acc: Vec3,
    radius: f32,
    color: usize,
    trail: Vec<Vec3>,
}

pub struct Orbital3dSim {
    width: u32,
    height: u32,
    seed: u64,
    preset: String,
    count: usize,
    gravity: f64,
    softening: f64,
    dt: f64,
    time_scale: f64,
    trail_length: usize,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    auto_rotate: bool,
    dragging: bool,
    last_pointer: (f32, f32),
    bodies: Vec<Body>,
    time: f64,
    step_count: u64,
    initial_energy: f64,
    total_energy: f64,
    drift_pct: f64,
}

impl Orbital3dSim {
    pub const META: SimMeta = SimMeta {
        id: "orbital3d",
        name: "3D Orbital Mechanics",
        category: "Gravity",
        description: "Interactive 3D orbital sandbox with a perspective camera, symplectic leapfrog gravity, and projected 3D orbit trails. Drag to orbit, scroll to zoom.",
        equation: "a_i = Σ_j G m_j (r_j - r_i) / (|r_j - r_i|² + ε²)^{3/2}",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed },
            preset: "solar_system_3d".into(),
            count: 8,
            gravity: 1.0,
            softening: 0.5,
            dt: 0.003,
            time_scale: 1.0,
            trail_length: 120,
            yaw: 0.6,
            pitch: 0.45,
            zoom: 1.0,
            auto_rotate: true,
            dragging: false,
            last_pointer: (0.0, 0.0),
            bodies: Vec::new(),
            time: 0.0,
            step_count: 0,
            initial_energy: 0.0,
            total_energy: 0.0,
            drift_pct: 0.0,
        };
        sim.reset();
        sim
    }

    fn compute_accelerations(&mut self) {
        let n = self.bodies.len();
        for b in &mut self.bodies {
            b.acc = Vec3::zero();
        }
        let eps2 = self.softening * self.softening;
        for i in 0..n {
            for j in (i + 1)..n {
                let d = self.bodies[j].pos.sub(self.bodies[i].pos);
                let r2 = d.len_sq() + eps2;
                let inv_r = 1.0 / r2.sqrt();
                let f = self.gravity * inv_r * inv_r * inv_r;
                let mi = self.bodies[i].mass;
                let mj = self.bodies[j].mass;
                self.bodies[i].acc = self.bodies[i].acc.add(d.scale(mj * f));
                self.bodies[j].acc = self.bodies[j].acc.sub(d.scale(mi * f));
            }
        }
    }

    pub fn compute_energy(&self) -> f64 {
        let mut ke = 0.0;
        for b in &self.bodies {
            ke += 0.5 * b.mass * b.vel.len_sq();
        }
        let eps2 = self.softening * self.softening;
        let mut pe = 0.0;
        for i in 0..self.bodies.len() {
            for j in (i + 1)..self.bodies.len() {
                let a = &self.bodies[i];
                let b = &self.bodies[j];
                let r = (a.pos.sub(b.pos).len_sq() + eps2).sqrt();
                pe -= self.gravity * a.mass * b.mass / r;
            }
        }
        ke + pe
    }

    fn update_diagnostics(&mut self) {
        self.total_energy = self.compute_energy();
        self.drift_pct = if self.initial_energy.abs() > 1e-9 {
            (self.total_energy - self.initial_energy) / self.initial_energy.abs() * 100.0
        } else {
            0.0
        };
    }

    fn add_body(&mut self, mass: f64, pos: Vec3, vel: Vec3, radius: f32, color: usize) {
        self.bodies.push(Body {
            mass,
            pos,
            vel,
            acc: Vec3::zero(),
            radius,
            color,
            trail: Vec::new(),
        });
    }

    fn add_orbit(
        &mut self,
        center: Vec3,
        center_vel: Vec3,
        radius: f64,
        incl: f64,
        phase: f64,
        mass: f64,
        central_mass: f64,
        body_radius: f32,
        color: usize,
    ) {
        let v = (self.gravity * (central_mass + mass) / radius).sqrt();
        let (sp, cp) = incl.sin_cos();
        let (sph, cph) = phase.sin_cos();
        let rel = Vec3::new(radius * cph, radius * sph * cp, radius * sph * sp);
        let vel_rel = Vec3::new(-v * sph, v * cph * cp, v * cph * sp);
        self.add_body(mass, center.add(rel), center_vel.add(vel_rel), body_radius, color);
    }

    fn build_preset(&mut self) {
        self.bodies.clear();
        let mut rng = Rng::new(self.seed);
        let g = self.gravity;
        let tau = std::f64::consts::TAU;
        match self.preset.as_str() {
            "binary_stars" => {
                let m1 = 420.0;
                let m2 = 340.0;
                let sep = 60.0;
                let tilt: f64 = 0.5;
                let omega = (g * (m1 + m2) / (sep * sep * sep)).sqrt();
                let r1 = sep * m2 / (m1 + m2);
                let r2 = sep * m1 / (m1 + m2);
                let (st, ct) = tilt.sin_cos();
                let p1 = Vec3::new(-r1, 0.0, 0.0);
                let p2 = Vec3::new(r2, 0.0, 0.0);
                let v1 = Vec3::new(0.0, -omega * r1 * ct, -omega * r1 * st);
                let v2 = Vec3::new(0.0, omega * r2 * ct, omega * r2 * st);
                self.add_body(m1, p1, v1, 9.0, 5);
                self.add_body(m2, p2, v2, 8.0, 0);
                let extra = self.count.saturating_sub(2).min(24);
                for i in 0..extra {
                    let r = 95.0 + i as f64 * 6.0 + rng.range(-3.0, 3.0);
                    let ph = rng.range(0.0, tau);
                    self.add_orbit(Vec3::zero(), Vec3::zero(), r, tilt + rng.range(-0.12, 0.12), ph, 0.2, m1 + m2, 1.6, (i + 2) % 8);
                }
            }
            "figure_eight_3d" => {
                let scale: f64 = 50.0;
                let vs = scale.sqrt();
                let tilt: f64 = 0.35;
                let (st, ct) = tilt.sin_cos();
                let data = [
                    (-0.97000436, 0.24308753, 0.466203685, 0.43236573, 0usize),
                    (0.97000436, -0.24308753, 0.466203685, 0.43236573, 2),
                    (0.0, 0.0, -0.93240737, -0.86473146, 4),
                ];
                for (x, y, vx, vy, color) in data {
                    let pos = Vec3::new(x * scale, y * scale * ct, y * scale * st);
                    let vel = Vec3::new(vx * vs, vy * vs * ct, vy * vs * st);
                    self.add_body(1.0, pos, vel, 5.0, color);
                }
            }
            "trojan_asteroids" => {
                let sun = 1000.0;
                let jup = 20.0;
                let r = 85.0;
                let omega = (g * (sun + jup) / (r * r * r)).sqrt();
                let incl: f64 = 0.12;
                let (si, ci) = incl.sin_cos();
                let jp = Vec3::new(r, 0.0, 0.0);
                let jv = Vec3::new(0.0, omega * r * ci, omega * r * si);
                self.add_body(sun, Vec3::zero(), Vec3::zero(), 12.0, 5);
                self.add_body(jup, jp, jv, 5.5, 1);
                let n = self.count.clamp(8, 120);
                for i in 0..n {
                    let l4 = i % 2 == 0;
                    let lead = if l4 { 1.0 } else { -1.0 };
                    let base = lead * std::f64::consts::FRAC_PI_3 + rng.range(-0.22, 0.22);
                    let rad = r * (1.0 + rng.range(-0.06, 0.06));
                    let z = rng.range(-4.0, 4.0);
                    let pos = Vec3::new(rad * base.cos(), rad * base.sin() * ci, rad * base.sin() * si + z);
                    let v = omega * rad;
                    let vel = Vec3::new(-v * base.sin(), v * base.cos() * ci, v * base.cos() * si);
                    self.add_body(1e-4, pos, vel, 1.5, if l4 { 3 } else { 6 });
                }
            }
            "inclined_planets" => {
                let sun = 1000.0;
                self.add_body(sun, Vec3::zero(), Vec3::zero(), 11.0, 5);
                let n = self.count.clamp(3, 14);
                for i in 0..n {
                    let r = 28.0 + i as f64 * 13.0;
                    let incl = 0.15 + (i as f64 * 0.55).sin().abs() * 0.85;
                    let ph = rng.range(0.0, tau);
                    let m = 0.5 + rng.range(0.0, 3.0);
                    self.add_orbit(Vec3::zero(), Vec3::zero(), r, incl, ph, m, sun, 2.4 + (m as f32) * 0.7, i % 8);
                }
            }
            _ => {
                let sun = 1000.0;
                self.add_body(sun, Vec3::zero(), Vec3::zero(), 12.0, 5);
                let n = self.count.clamp(4, 14);
                for i in 0..n {
                    let r = 30.0 + i as f64 * 14.0;
                    let incl = 0.04 + i as f64 * 0.025;
                    let ph = rng.range(0.0, tau);
                    let m = 0.4 + rng.range(0.0, 2.4);
                    self.add_orbit(Vec3::zero(), Vec3::zero(), r, incl, ph, m, sun, 2.2 + (m as f32) * 0.6, i % 6);
                }
            }
        }
    }
}

impl Simulation for Orbital3dSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.step_count = 0;
        self.dragging = false;
        self.yaw = 0.6;
        self.pitch = 0.45;
        self.zoom = 1.0;
        self.build_preset();
        self.compute_accelerations();
        self.initial_energy = self.compute_energy();
        self.update_diagnostics();
    }

    fn step(&mut self, dt: f32) {
        let h = self.dt * self.time_scale;
        let half = 0.5 * h;
        for b in &mut self.bodies {
            b.vel = b.vel.add(b.acc.scale(half));
            b.pos = b.pos.add(b.vel.scale(h));
        }
        self.compute_accelerations();
        let trail_len = self.trail_length;
        for b in &mut self.bodies {
            b.vel = b.vel.add(b.acc.scale(half));
            if trail_len > 0 {
                b.trail.push(b.pos);
                if b.trail.len() > trail_len {
                    b.trail.remove(0);
                }
            } else if !b.trail.is_empty() {
                b.trail.clear();
            }
        }
        if self.auto_rotate {
            self.yaw = (self.yaw + 0.22 * dt.max(0.0)) % std::f32::consts::TAU;
        }
        self.time += h;
        self.step_count += 1;
        if self.step_count % 4 == 0 {
            self.update_diagnostics();
        }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => {
                if let Some(s) = value.as_str() {
                    self.preset = s.to_string();
                    self.reset();
                }
            }
            "count" => {
                if let Some(v) = value.as_i64() {
                    self.count = v.clamp(3, 120) as usize;
                    self.reset();
                }
            }
            "gravity" => {
                if let Some(v) = value.as_f64() {
                    self.gravity = v.clamp(0.1, 5.0);
                    self.reset();
                }
            }
            "softening" => {
                if let Some(v) = value.as_f64() {
                    self.softening = v.clamp(0.0, 5.0);
                }
            }
            "dt" => {
                if let Some(v) = value.as_f64() {
                    self.dt = v.clamp(0.0005, 0.02);
                }
            }
            "time_scale" => {
                if let Some(v) = value.as_f64() {
                    self.time_scale = v.clamp(0.1, 4.0);
                }
            }
            "trail_length" => {
                if let Some(v) = value.as_i64() {
                    self.trail_length = v.clamp(0, 300) as usize;
                }
            }
            "yaw" => {
                if let Some(v) = value.as_f64() {
                    self.yaw = v as f32;
                }
            }
            "pitch" => {
                if let Some(v) = value.as_f64() {
                    self.pitch = (v as f32).clamp(-1.4, 1.4);
                }
            }
            "zoom" => {
                if let Some(v) = value.as_f64() {
                    self.zoom = (v as f32).clamp(0.25, 5.0);
                }
            }
            "auto_rotate" => {
                if let Some(v) = value.as_bool() {
                    self.auto_rotate = v;
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "count" => ParamValue::Int(self.count as i64),
            "gravity" => ParamValue::Float(self.gravity),
            "softening" => ParamValue::Float(self.softening),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "trail_length" => ParamValue::Int(self.trail_length as i64),
            "yaw" => ParamValue::Float(self.yaw as f64),
            "pitch" => ParamValue::Float(self.pitch as f64),
            "zoom" => ParamValue::Float(self.zoom as f64),
            "auto_rotate" => ParamValue::Bool(self.auto_rotate),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "binary_stars" => {
                self.count = 14;
                self.softening = 0.4;
                self.dt = 0.002;
                self.trail_length = 140;
            }
            "figure_eight_3d" => {
                self.count = 3;
                self.gravity = 1.0;
                self.softening = 0.05;
                self.dt = 0.002;
                self.trail_length = 220;
            }
            "trojan_asteroids" => {
                self.count = 48;
                self.softening = 0.4;
                self.dt = 0.004;
                self.trail_length = 120;
            }
            "inclined_planets" => {
                self.count = 7;
                self.softening = 0.5;
                self.dt = 0.003;
                self.trail_length = 160;
            }
            _ => {
                self.count = 8;
                self.softening = 0.5;
                self.dt = 0.003;
                self.trail_length = 120;
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                if buttons != 0 {
                    self.dragging = true;
                    self.last_pointer = (x, y);
                }
            }
            PointerKind::Move => {
                if self.dragging {
                    let dx = x - self.last_pointer.0;
                    let dy = y - self.last_pointer.1;
                    self.yaw = (self.yaw + dx * 0.01) % std::f32::consts::TAU;
                    self.pitch = (self.pitch + dy * 0.01).clamp(-1.4, 1.4);
                    self.last_pointer = (x, y);
                }
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                let factor = if buttons != 0 { 0.9 } else { 1.1 };
                self.zoom = (self.zoom * factor).clamp(0.25, 5.0);
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Bodies".into(), format!("{}", self.bodies.len())),
            ("Total Energy".into(), format!("{:.4e}", self.total_energy)),
            ("Energy Drift".into(), format!("{:.4}%", self.drift_pct)),
            ("Camera Yaw".into(), format!("{:.2} rad", self.yaw)),
            ("Camera Pitch".into(), format!("{:.2} rad", self.pitch)),
            ("Steps".into(), format!("{}", self.step_count)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Energy Drift %".into(), self.drift_pct))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let w = width as f32;
        let h = height as f32;
        let proj_scale = (w.min(h) * 0.5 * self.zoom).max(1.0);
        let k = 1.0 / 150.0;
        let yaw = self.yaw;
        let pitch = self.pitch;
        let proj = |p: Vec3| -> (f32, f32, f32) {
            Vec3::new(p.x * k, p.y * k, p.z * k).project(w, h, proj_scale, yaw, pitch, 0.0)
        };
        // Reference axes and orbital rings.
        for axis in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)] {
            let a = proj(axis.scale(-150.0));
            let b = proj(axis.scale(150.0));
            dl.line(a.0, a.1, b.0, b.1, [0.25, 0.32, 0.40], 0.35);
        }
        for (ring_r, tilt) in [(110.0, 0.0), (80.0, 1.1)] {
            let mut prev = proj(Vec3::new(ring_r, 0.0, 0.0).rotate(0.0, tilt, 0.0));
            for s in 1..=40 {
                let ang = s as f64 / 40.0 * std::f64::consts::TAU;
                let pt = Vec3::new(ring_r * ang.cos(), ring_r * ang.sin(), 0.0).rotate(0.0, tilt, 0.0);
                let cur = proj(pt);
                dl.line(prev.0, prev.1, cur.0, cur.1, [0.22, 0.30, 0.38], 0.30);
                prev = cur;
            }
        }
        // 3D trails.
        for b in &self.bodies {
            let col = COLORS[b.color % COLORS.len()];
            let len = b.trail.len();
            if len < 2 {
                continue;
            }
            let mut prev = proj(b.trail[0]);
            for i in 1..len {
                let cur = proj(b.trail[i]);
                let alpha = 0.05 + 0.45 * (i as f32 / len as f32);
                dl.line(prev.0, prev.1, cur.0, cur.1, col, alpha);
                prev = cur;
            }
        }
        // Bodies sorted back-to-front by projected depth (approximate via rotation).
        let mut order: Vec<(f32, usize)> = self
            .bodies
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let r = Vec3::new(b.pos.x * k, b.pos.y * k, b.pos.z * k).rotate(yaw as f64, pitch as f64, 0.0);
                (r.z as f32, i)
            })
            .collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let brightest = self
            .bodies
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.mass.total_cmp(&b.1.mass))
            .map(|(i, _)| i);
        for (depth, i) in order {
            let b = &self.bodies[i];
            let (sx, sy, persp) = proj(b.pos);
            let col = COLORS[b.color % COLORS.len()];
            let base_r = b.radius * persp * (proj_scale / 320.0).clamp(0.55, 2.2);
            if Some(i) == brightest {
                let glow = base_r * (3.2 + 0.4 * (self.time as f32 * 2.0).sin());
                dl.circle(sx, sy, glow, col, 0.12);
                dl.circle(sx, sy, glow * 0.65, col, 0.22);
                dl.circle(sx, sy, base_r * 1.6, [1.0, 0.95, 0.75], 0.45);
            }
            let shade = (0.65 + 0.35 * depth.clamp(-1.0, 1.0)).clamp(0.45, 1.0);
            dl.circle(sx, sy, base_r.max(1.2), [col[0] * shade, col[1] * shade, col[2] * shade], 0.95);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circular_orbit_stays_bounded_and_conserves_energy() {
        let mut sim = Orbital3dSim::new(800, 600, 1337);
        sim.apply_preset("solar_system_3d");
        sim.set_param("softening", ParamValue::Float(0.0));
        sim.set_param("dt", ParamValue::Float(0.001));
        sim.set_param("auto_rotate", ParamValue::Bool(false));
        sim.reset();
        let e0 = sim.initial_energy;
        let r0: Vec<f64> = sim.bodies.iter().map(|b| b.pos.len()).collect();
        for _ in 0..1200 {
            sim.step(1.0 / 60.0);
        }
        let e1 = sim.compute_energy();
        let drift = ((e1 - e0) / e0).abs();
        assert!(drift < 0.01, "energy drift too high: {drift}");
        for (i, b) in sim.bodies.iter().enumerate() {
            let r = b.pos.len();
            assert!(r < r0[i] * 1.5 + 5.0, "body {i} escaped: {r}");
        }
    }

    #[test]
    fn pointer_rotates_camera_and_wheel_zooms() {
        let mut sim = Orbital3dSim::new(800, 600, 1337);
        let yaw0 = sim.yaw;
        let pitch0 = sim.pitch;
        sim.pointer(PointerKind::Down, 100.0, 100.0, 1);
        sim.pointer(PointerKind::Move, 160.0, 140.0, 1);
        assert!((sim.yaw - yaw0).abs() > 0.1);
        assert!((sim.pitch - pitch0).abs() > 0.1);
        sim.pointer(PointerKind::Up, 160.0, 140.0, 0);
        assert!(!sim.dragging);
        let z0 = sim.zoom;
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        assert!(sim.zoom > z0);
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 1);
        assert!(sim.zoom < z0 * 1.1);
    }

    #[test]
    fn render_emits_segments_and_circles() {
        let mut sim = Orbital3dSim::new(800, 600, 1337);
        sim.set_param("auto_rotate", ParamValue::Bool(false));
        for _ in 0..20 {
            sim.step(1.0 / 60.0);
        }
        let mut dl = DrawList::default();
        dl.clear([0.04, 0.05, 0.06]);
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.segments.is_empty());
        assert!(!dl.circles.is_empty());
        let keys: Vec<String> = sim.metrics().into_iter().map(|(k, _)| k).collect();
        for key in ["Bodies", "Total Energy", "Energy Drift", "Camera Yaw", "Camera Pitch"] {
            assert!(keys.iter().any(|k| k == key), "missing metric {key}");
        }
    }

    #[test]
    fn presets_apply_and_produce_bodies() {
        assert_eq!(PRESETS.len(), 5);
        let mut sim = Orbital3dSim::new(800, 600, 1337);
        for preset in ["solar_system_3d", "binary_stars", "figure_eight_3d", "trojan_asteroids", "inclined_planets"] {
            sim.apply_preset(preset);
            assert!(sim.bodies.len() >= 3, "preset {preset} produced too few bodies");
            for _ in 0..15 {
                sim.step(1.0 / 60.0);
            }
            let mut dl = DrawList::default();
            dl.clear([0.04, 0.05, 0.06]);
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.circles.is_empty());
        }
    }
}
