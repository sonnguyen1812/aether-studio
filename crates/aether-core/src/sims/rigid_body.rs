use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("inertia1", "Inertia I1", 0.2, 6.0, 0.05, 1.0),
    ParamSpec::range("inertia2", "Inertia I2", 0.2, 6.0, 0.05, 2.5),
    ParamSpec::range("inertia3", "Inertia I3", 0.2, 6.0, 0.05, 3.5),
    ParamSpec::range("spin1", "Spin ω1", -8.0, 8.0, 0.05, 0.25),
    ParamSpec::range("spin2", "Spin ω2", -8.0, 8.0, 0.05, 3.0),
    ParamSpec::range("spin3", "Spin ω3", -8.0, 8.0, 0.05, 0.05),
    ParamSpec::range("damping", "Damping", 0.0, 0.5, 0.005, 0.0),
    ParamSpec::range("gravity_torque", "Gravity Torque", 0.0, 5.0, 0.05, 0.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::toggle("auto_rotate", "Auto Rotate", true),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "dzhanibekov", name: "Dzhanibekov Flip" },
    PresetSpec { id: "stable_spin", name: "Stable Spin" },
    PresetSpec { id: "tumbling_box", name: "Tumbling Box" },
    PresetSpec { id: "asymmetric_top", name: "Asymmetric Top" },
    PresetSpec { id: "precessing_gyro", name: "Precessing Gyro" },
];

#[derive(Clone, Copy, Debug, Default)]
struct Vec3 { x: f64, y: f64, z: f64 }
impl Vec3 {
    fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    fn mul(self, s: f64) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    fn dot(self, o: Self) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    fn len(self) -> f64 { self.dot(self).sqrt() }
}

#[derive(Clone, Copy, Debug)]
struct Quat { w: f64, x: f64, y: f64, z: f64 }
impl Quat {
    fn new(w: f64, x: f64, y: f64, z: f64) -> Self { Self { w, x, y, z } }
    fn conj(self) -> Self { Self::new(self.w, -self.x, -self.y, -self.z) }
    fn add(self, o: Self) -> Self { Self::new(self.w + o.w, self.x + o.x, self.y + o.y, self.z + o.z) }
    fn scale(self, s: f64) -> Self { Self::new(self.w * s, self.x * s, self.y * s, self.z * s) }
    fn mul(self, o: Self) -> Self {
        Self::new(
            self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
            self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
        )
    }
    fn norm(self) -> f64 { (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
    fn normalize(self) -> Self {
        let n = self.norm();
        if n > 1e-12 { self.scale(1.0 / n) } else { Self::new(1.0, 0.0, 0.0, 0.0) }
    }
    fn rotate(self, v: Vec3) -> Vec3 {
        let r = self.mul(Self::new(0.0, v.x, v.y, v.z)).mul(self.conj());
        Vec3::new(r.x, r.y, r.z)
    }
}

fn deriv(i: [f64; 3], damping: f64, grav: f64, w: Vec3, q: Quat) -> (Vec3, Quat) {
    let tau = if grav != 0.0 {
        let down = q.conj().rotate(Vec3::new(0.0, -1.0, 0.0));
        Vec3::new(0.0, 0.0, 1.0).cross(down).mul(grav)
    } else {
        Vec3::default()
    };
    let dw = Vec3::new(
        ((i[1] - i[2]) * w.y * w.z - damping * w.x + tau.x) / i[0],
        ((i[2] - i[0]) * w.z * w.x - damping * w.y + tau.y) / i[1],
        ((i[0] - i[1]) * w.x * w.y - damping * w.z + tau.z) / i[2],
    );
    let dq = q.mul(Quat::new(0.0, w.x, w.y, w.z)).scale(0.5);
    (dw, dq)
}

pub struct RigidBodySim {
    #[allow(dead_code)]
    width: u32,
    #[allow(dead_code)]
    height: u32,
    i: [f64; 3],
    w: Vec3,
    q: Quat,
    damping: f64,
    gravity_torque: f64,
    time_scale: f64,
    auto_rotate: bool,
    seed: u64,
    view_yaw: f64,
    view_pitch: f64,
    zoom: f64,
    dragging: bool,
    last_x: f32,
    last_y: f32,
    steps: u64,
}

impl RigidBodySim {
    pub const META: SimMeta = SimMeta {
        id: "rigid_body",
        name: "Rigid Body Dynamics",
        category: "Mechanics",
        description: "Torque-free 3D Euler equations with quaternion orientation, Dzhanibekov flip, principal axes and energy/angular momentum diagnostics.",
        equation: "I₁ω̇₁ = (I₂−I₃)ω₂ω₃ + τ₁, q̇ = ½ q ⊗ (0, ω)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, i: [1.0, 2.5, 3.5], w: Vec3::new(0.25, 3.0, 0.05),
            q: Quat::new(1.0, 0.0, 0.0, 0.0), damping: 0.0, gravity_torque: 0.0,
            time_scale: 1.0, auto_rotate: true, seed, view_yaw: 0.55, view_pitch: 0.35,
            zoom: 1.0, dragging: false, last_x: 0.0, last_y: 0.0, steps: 0,
        };
        s.apply_preset("dzhanibekov");
        s.seed = seed;
        s
    }
    fn energy(&self) -> f64 {
        0.5 * (self.i[0] * self.w.x * self.w.x + self.i[1] * self.w.y * self.w.y + self.i[2] * self.w.z * self.w.z)
    }
    fn angular_momentum(&self) -> f64 {
        let l1 = self.i[0] * self.w.x;
        let l2 = self.i[1] * self.w.y;
        let l3 = self.i[2] * self.w.z;
        (l1 * l1 + l2 * l2 + l3 * l3).sqrt()
    }
    fn project(&self, p: Vec3, w: f64, h: f64) -> (f32, f32) {
        let (cy, sy) = (self.view_yaw.cos(), self.view_yaw.sin());
        let (cp, sp) = (self.view_pitch.cos(), self.view_pitch.sin());
        let x1 = cy * p.x + sy * p.z;
        let z1 = -sy * p.x + cy * p.z;
        let y2 = cp * p.y - sp * z1;
        let z2 = sp * p.y + cp * z1;
        let dist = 4.2;
        let scale = (dist / (dist + z2).max(0.6)) * w.min(h) * 0.24 * self.zoom;
        ((w * 0.5 + x1 * scale) as f32, (h * 0.5 - y2 * scale) as f32)
    }
}

impl Simulation for RigidBodySim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.q = Quat::new(1.0, 0.0, 0.0, 0.0);
        self.steps = 0;
        self.view_yaw = 0.55;
        self.view_pitch = 0.35;
        self.zoom = 1.0;
        self.dragging = false;
    }
    fn step(&mut self, dt: f32) {
        if dt <= 0.0 { return; }
        let total = (dt as f64).min(0.05) * self.time_scale;
        let sub = 4;
        let h = total / sub as f64;
        for _ in 0..sub {
            let (k1w, k1q) = deriv(self.i, self.damping, self.gravity_torque, self.w, self.q);
            let (k2w, k2q) = deriv(self.i, self.damping, self.gravity_torque, self.w.add(k1w.mul(h * 0.5)), self.q.add(k1q.scale(h * 0.5)));
            let (k3w, k3q) = deriv(self.i, self.damping, self.gravity_torque, self.w.add(k2w.mul(h * 0.5)), self.q.add(k2q.scale(h * 0.5)));
            let (k4w, k4q) = deriv(self.i, self.damping, self.gravity_torque, self.w.add(k3w.mul(h)), self.q.add(k3q.scale(h)));
            self.w = self.w.add(k1w.add(k2w.mul(2.0)).add(k3w.mul(2.0)).add(k4w).mul(h / 6.0));
            self.q = self.q.add(k1q.add(k2q.scale(2.0)).add(k3q.scale(2.0)).add(k4q).scale(h / 6.0)).normalize();
        }
        self.steps += 1;
        if self.auto_rotate && !self.dragging {
            self.view_yaw += dt as f64 * 0.35;
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "inertia1" => self.i[0] = value.as_f64().unwrap_or(1.0).clamp(0.05, 50.0),
            "inertia2" => self.i[1] = value.as_f64().unwrap_or(2.5).clamp(0.05, 50.0),
            "inertia3" => self.i[2] = value.as_f64().unwrap_or(3.5).clamp(0.05, 50.0),
            "spin1" => self.w.x = value.as_f64().unwrap_or(0.0).clamp(-50.0, 50.0),
            "spin2" => self.w.y = value.as_f64().unwrap_or(0.0).clamp(-50.0, 50.0),
            "spin3" => self.w.z = value.as_f64().unwrap_or(0.0).clamp(-50.0, 50.0),
            "damping" => self.damping = value.as_f64().unwrap_or(0.0).clamp(0.0, 10.0),
            "gravity_torque" => self.gravity_torque = value.as_f64().unwrap_or(0.0).clamp(0.0, 20.0),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.05, 5.0),
            "auto_rotate" => self.auto_rotate = value.as_bool().unwrap_or(true),
            "seed" => self.seed = value.as_i64().unwrap_or(1337).max(1) as u64,
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "inertia1" => ParamValue::Float(self.i[0]),
            "inertia2" => ParamValue::Float(self.i[1]),
            "inertia3" => ParamValue::Float(self.i[2]),
            "spin1" => ParamValue::Float(self.w.x),
            "spin2" => ParamValue::Float(self.w.y),
            "spin3" => ParamValue::Float(self.w.z),
            "damping" => ParamValue::Float(self.damping),
            "gravity_torque" => ParamValue::Float(self.gravity_torque),
            "time_scale" => ParamValue::Float(self.time_scale),
            "auto_rotate" => ParamValue::Bool(self.auto_rotate),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.damping = 0.0;
        self.gravity_torque = 0.0;
        self.time_scale = 1.0;
        self.auto_rotate = true;
        match preset_id {
            "stable_spin" => { self.i = [1.0, 2.0, 3.0]; self.w = Vec3::new(0.0, 0.0, 4.0); }
            "tumbling_box" => { self.i = [1.2, 2.4, 3.8]; self.w = Vec3::new(1.5, 2.0, 0.8); self.damping = 0.02; }
            "asymmetric_top" => { self.i = [1.5, 3.0, 2.2]; self.w = Vec3::new(0.4, 1.2, 3.5); self.damping = 0.01; }
            "precessing_gyro" => { self.i = [1.0, 2.0, 1.2]; self.w = Vec3::new(0.0, 0.0, 5.0); self.gravity_torque = 1.5; }
            _ => { self.i = [1.0, 2.5, 3.5]; self.w = Vec3::new(0.25, 3.0, 0.05); }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.last_x = x; self.last_y = y; }
            PointerKind::Move if self.dragging => {
                let dx = (x - self.last_x) as f64;
                let dy = (y - self.last_y) as f64;
                if buttons & 2 != 0 {
                    self.w.x = (self.w.x + dx * 0.02).clamp(-50.0, 50.0);
                    self.w.y = (self.w.y + dy * 0.02).clamp(-50.0, 50.0);
                } else {
                    self.view_yaw += dx * 0.01;
                    self.view_pitch = (self.view_pitch + dy * 0.01).clamp(-1.4, 1.4);
                }
                self.last_x = x; self.last_y = y;
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => self.zoom = (self.zoom * (-(y as f64) * 0.001).exp()).clamp(0.35, 3.5),
            _ => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("|ω|".into(), format!("{:.3}", self.w.len())),
            ("Rotational energy".into(), format!("{:.4}", self.energy())),
            ("Angular momentum L".into(), format!("{:.4}", self.angular_momentum())),
            ("Quat norm error".into(), format!("{:.2e}", (self.q.norm() - 1.0).abs())),
            ("Steps".into(), self.steps.to_string()),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Rotational energy".into(), self.energy())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (wf, hf) = (width as f64, height as f64);
        let copper = [0.92, 0.56, 0.28];
        let cyan = [0.25, 0.88, 0.98];
        let white = [0.96, 0.97, 0.99];
        let (hx, hy, hz) = (0.9, 0.55, 0.38);
        let corners: [(f64, f64, f64); 8] = [
            (-hx, -hy, -hz), (hx, -hy, -hz), (-hx, hy, -hz), (hx, hy, -hz),
            (-hx, -hy, hz), (hx, -hy, hz), (-hx, hy, hz), (hx, hy, hz),
        ];
        let pts: Vec<(f32, f32)> = corners.iter()
            .map(|&(x, y, z)| self.project(self.q.rotate(Vec3::new(x, y, z)), wf, hf))
            .collect();
        let edges = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
        for &(a, b) in &edges {
            dl.line(pts[a].0, pts[a].1, pts[b].0, pts[b].1, copper, 0.9);
        }
        let vr = (4.5 * self.zoom) as f32;
        for &(px, py) in &pts {
            dl.circle(px, py, vr, copper, 1.0);
        }
        let origin = self.project(Vec3::default(), wf, hf);
        let axes = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
        for axis in axes {
            let tip = self.project(self.q.rotate(axis.mul(1.55)), wf, hf);
            dl.line(origin.0, origin.1, tip.0, tip.1, cyan, 0.85);
            dl.circle(tip.0, tip.1, (3.2 * self.zoom) as f32, cyan, 0.9);
        }
        let w_mag = self.w.len();
        if w_mag > 1e-6 {
            let w_scale = (0.8 + 0.15 * w_mag).min(1.7) / w_mag;
            let tip = self.project(self.q.rotate(self.w.mul(w_scale)), wf, hf);
            dl.line(origin.0, origin.1, tip.0, tip.1, white, 1.0);
            dl.circle(tip.0, tip.1, (5.0 * self.zoom) as f32, white, 1.0);
        }
        dl.circle(origin.0, origin.1, (4.0 * self.zoom) as f32, white, 0.95);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make() -> RigidBodySim { RigidBodySim::new(800, 600, 1337) }

    #[test]
    fn torque_free_conserves_l_and_energy() {
        let mut s = make();
        s.apply_preset("dzhanibekov");
        let (e0, l0) = (s.energy(), s.angular_momentum());
        for _ in 0..240 { s.step(1.0 / 60.0); }
        assert!((s.energy() - e0).abs() / e0 < 1e-4);
        assert!((s.angular_momentum() - l0).abs() / l0 < 1e-4);
    }

    #[test]
    fn intermediate_axis_spin_flips() {
        let mut s = make();
        s.apply_preset("dzhanibekov");
        let mut min_w2 = s.w.y;
        for _ in 0..400 {
            s.step(1.0 / 60.0);
            min_w2 = min_w2.min(s.w.y);
        }
        assert!(min_w2 < -0.5, "expected w2 to flip sign, min={min_w2}");
    }

    #[test]
    fn quaternion_stays_normalized() {
        let mut s = make();
        s.apply_preset("tumbling_box");
        for _ in 0..300 { s.step(1.0 / 60.0); }
        assert!((s.q.norm() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn render_emits_segments_and_circles() {
        let mut s = make();
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.segments.is_empty());
        assert!(!dl.circles.is_empty());
        assert!(dl.segments.iter().all(|v| v.is_finite()));
        assert!(dl.circles.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn presets_are_finite() {
        for p in PRESETS {
            let mut s = make();
            s.apply_preset(p.id);
            for _ in 0..30 { s.step(1.0 / 60.0); }
            assert!(s.w.x.is_finite() && s.w.y.is_finite() && s.w.z.is_finite());
            assert!(s.q.w.is_finite() && s.q.x.is_finite() && s.q.y.is_finite() && s.q.z.is_finite());
            assert!(s.energy().is_finite() && s.angular_momentum().is_finite());
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
        }
    }
}
