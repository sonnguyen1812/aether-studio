use std::collections::VecDeque;

use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;

const MAX_GHOSTS: usize = 7;
const MAX_TRAIL: usize = 600;
const MAX_SUBSTEP: f64 = 0.004;

const BG: [f32; 3] = [0.043, 0.052, 0.060];
const ROD_COLOR: [f32; 3] = [0.86, 0.82, 0.72];
const BOB1_COLOR: [f32; 3] = [0.84, 0.56, 0.32];
const BOB2_COLOR: [f32; 3] = [0.96, 0.82, 0.52];
const TRAIL_COLOR: [f32; 3] = [0.93, 0.72, 0.40];
const GRID_COLOR: [f32; 3] = [0.55, 0.68, 0.74];
const INSET_COLOR: [f32; 3] = [0.62, 0.70, 0.72];

const GHOST_COLORS: [[f32; 3]; MAX_GHOSTS] = [
    [0.36, 0.68, 0.82],
    [0.55, 0.73, 0.56],
    [0.86, 0.62, 0.36],
    [0.45, 0.62, 0.68],
    [0.84, 0.78, 0.62],
    [0.78, 0.48, 0.34],
    [0.62, 0.74, 0.68],
];

const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "classic", label: "Classic Chaotic" },
    SelectOption { value: "near_periodic", label: "Near-Periodic" },
    SelectOption { value: "high_energy", label: "High Energy" },
    SelectOption { value: "sensitivity", label: "Coupled Pair / Sensitivity" },
    SelectOption { value: "swarm", label: "Swarm of 5" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Preset", "classic", PRESET_OPTIONS),
    ParamSpec::range_unit("m1", "Mass m₁", 0.2, 5.0, 0.1, 1.0, "kg"),
    ParamSpec::range_unit("m2", "Mass m₂", 0.2, 5.0, 0.1, 1.0, "kg"),
    ParamSpec::range_unit("l1", "Length l₁", 0.3, 2.0, 0.05, 1.0, "m"),
    ParamSpec::range_unit("l2", "Length l₂", 0.3, 2.0, 0.05, 1.0, "m"),
    ParamSpec::range_unit("gravity", "Gravity g", 0.5, 20.0, 0.1, 9.81, "m/s²"),
    ParamSpec::range_unit("damping", "Damping", 0.0, 2.0, 0.01, 0.0, "1/s"),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 600.0, 10.0, 260.0),
    ParamSpec::range("sensitivity_ghosts", "Ghost Pendulums", 0.0, 7.0, 1.0, 1.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "classic", name: "Classic Chaotic" },
    PresetSpec { id: "near_periodic", name: "Near-Periodic" },
    PresetSpec { id: "high_energy", name: "High Energy" },
    PresetSpec { id: "sensitivity", name: "Coupled Pair / Sensitivity" },
    PresetSpec { id: "swarm", name: "Swarm of 5" },
];

#[derive(Clone, Copy)]
struct PhysicsParams {
    m1: f64,
    m2: f64,
    l1: f64,
    l2: f64,
    gravity: f64,
    damping: f64,
}

struct PendulumBody {
    /// [theta1, theta2, omega1, omega2]
    state: [f64; 4],
    trail: VecDeque<(f32, f32)>,
    phase: VecDeque<(f32, f32)>,
}

impl PendulumBody {
    fn new(state: [f64; 4]) -> Self {
        Self {
            state,
            trail: VecDeque::new(),
            phase: VecDeque::new(),
        }
    }

    fn clear(&mut self) {
        self.trail.clear();
        self.phase.clear();
    }

    fn record(&mut self, l1: f64, l2: f64, max_len: usize) {
        if max_len == 0 {
            self.clear();
            return;
        }
        let (_, (x2, y2)) = bob_positions(self.state, l1, l2);
        self.trail.push_back((x2 as f32, y2 as f32));
        let th2 = wrap_angle(self.state[1]) as f32;
        let w2 = self.state[3] as f32;
        self.phase.push_back((th2, w2));
        while self.trail.len() > max_len {
            self.trail.pop_front();
        }
        while self.phase.len() > max_len {
            self.phase.pop_front();
        }
    }

    fn trim(&mut self, max_len: usize) {
        while self.trail.len() > max_len {
            self.trail.pop_front();
        }
        while self.phase.len() > max_len {
            self.phase.pop_front();
        }
    }
}

#[inline]
fn wrap_angle(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

#[inline]
fn bob_positions(y: [f64; 4], l1: f64, l2: f64) -> ((f64, f64), (f64, f64)) {
    let (s1, c1) = y[0].sin_cos();
    let (s2, c2) = y[1].sin_cos();
    let x1 = l1 * s1;
    let y1 = -l1 * c1;
    let x2 = x1 + l2 * s2;
    let y2 = y1 - l2 * c2;
    ((x1, y1), (x2, y2))
}

fn deriv(y: [f64; 4], p: &PhysicsParams) -> [f64; 4] {
    let (t1, t2, w1, w2) = (y[0], y[1], y[2], y[3]);
    let delta = t1 - t2;
    let (sd, cd) = delta.sin_cos();
    let a11 = (p.m1 + p.m2) * p.l1 * p.l1;
    let a12 = p.m2 * p.l1 * p.l2 * cd;
    let a22 = p.m2 * p.l2 * p.l2;
    let b1 = -p.m2 * p.l1 * p.l2 * w2 * w2 * sd
        - (p.m1 + p.m2) * p.gravity * p.l1 * t1.sin()
        - p.damping * a11 * w1;
    let b2 = p.m2 * p.l1 * p.l2 * w1 * w1 * sd
        - p.m2 * p.gravity * p.l2 * t2.sin()
        - p.damping * a22 * w2;
    let det = a11 * a22 - a12 * a12;
    let alpha1 = (b1 * a22 - b2 * a12) / det;
    let alpha2 = (a11 * b2 - a12 * b1) / det;
    [w1, w2, alpha1, alpha2]
}

fn rk4_step(y: [f64; 4], h: f64, p: &PhysicsParams) -> [f64; 4] {
    let k1 = deriv(y, p);
    let mut tmp = [0.0; 4];
    for i in 0..4 {
        tmp[i] = y[i] + 0.5 * h * k1[i];
    }
    let k2 = deriv(tmp, p);
    for i in 0..4 {
        tmp[i] = y[i] + 0.5 * h * k2[i];
    }
    let k3 = deriv(tmp, p);
    for i in 0..4 {
        tmp[i] = y[i] + h * k3[i];
    }
    let k4 = deriv(tmp, p);
    let mut out = [0.0; 4];
    for i in 0..4 {
        out[i] = y[i] + (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
    }
    out
}

fn kinetic_energy(y: [f64; 4], p: &PhysicsParams) -> f64 {
    let (w1, w2) = (y[2], y[3]);
    let delta = y[0] - y[1];
    0.5 * (p.m1 + p.m2) * p.l1 * p.l1 * w1 * w1
        + 0.5 * p.m2 * p.l2 * p.l2 * w2 * w2
        + p.m2 * p.l1 * p.l2 * w1 * w2 * delta.cos()
}

fn total_energy(y: [f64; 4], p: &PhysicsParams) -> f64 {
    let kinetic = kinetic_energy(y, p);
    let potential = -(p.m1 + p.m2) * p.gravity * p.l1 * y[0].cos()
        - p.m2 * p.gravity * p.l2 * y[1].cos();
    kinetic + potential
}

pub struct PendulumSim {
    width: u32,
    height: u32,
    seed: u64,
    preset: String,
    m1: f64,
    m2: f64,
    l1: f64,
    l2: f64,
    gravity: f64,
    damping: f64,
    trail_length: usize,
    sensitivity_ghosts: usize,
    perturbation: f64,
    init_state: [f64; 4],
    main: PendulumBody,
    ghosts: Vec<PendulumBody>,
    time: f64,
    step_count: u64,
    initial_energy: f64,
    kinetic: f64,
    total_energy: f64,
    drift_pct: f64,
    initial_divergence: f64,
    max_divergence: f64,
    lyapunov: f64,
    dragging: bool,
    drag_moved: bool,
    drag_start: (f32, f32),
    drag_bob2: bool,
}

impl PendulumSim {
    pub const META: SimMeta = SimMeta {
        id: "pendulum",
        name: "Double Pendulum Chaos",
        category: "Chaos",
        description: "A coupled double pendulum integrated with fourth-order Runge-Kutta. Trace glowing paths, watch a ghost ensemble separate from tiny initial differences, and track energy conservation.",
        equation: "(m₁+m₂)l₁²θ̈₁ + m₂l₁l₂ cos(θ₁−θ₂)θ̈₂ = −m₂l₁l₂θ̇₂² sin(θ₁−θ₂) − (m₁+m₂)g l₁ sin θ₁",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed },
            preset: "classic".into(),
            m1: 1.0,
            m2: 1.0,
            l1: 1.0,
            l2: 1.0,
            gravity: 9.81,
            damping: 0.0,
            trail_length: 260,
            sensitivity_ghosts: 1,
            perturbation: 1e-4,
            init_state: [2.0, 2.5, 0.0, 0.0],
            main: PendulumBody::new([2.0, 2.5, 0.0, 0.0]),
            ghosts: Vec::new(),
            time: 0.0,
            step_count: 0,
            initial_energy: 0.0,
            kinetic: 0.0,
            total_energy: 0.0,
            drift_pct: 0.0,
            initial_divergence: 0.0,
            max_divergence: 0.0,
            lyapunov: 0.0,
            dragging: false,
            drag_moved: false,
            drag_start: (0.0, 0.0),
            drag_bob2: true,
        };
        sim.reset();
        sim
    }

    fn physics(&self) -> PhysicsParams {
        PhysicsParams {
            m1: self.m1,
            m2: self.m2,
            l1: self.l1,
            l2: self.l2,
            gravity: self.gravity,
            damping: self.damping,
        }
    }

    fn spawn_ghosts(&mut self) {
        self.ghosts.clear();
        let base = self.main.state;
        let n = self.sensitivity_ghosts.min(MAX_GHOSTS);
        let mut rng = Rng::new(self.seed);
        let eps = self.perturbation.max(1e-9);
        for i in 0..n {
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            let s1 = 0.6 + 0.4 * rng.next_f64();
            let s2 = 0.5 + 0.5 * rng.next_f64();
            let v1 = 0.4 * rng.next_f64();
            let v2 = 0.3 * rng.next_f64();
            let st = [
                base[0] + eps * sign * s1,
                base[1] - eps * sign * s2,
                base[2] + eps * sign * v1,
                base[3] - eps * sign * v2,
            ];
            self.ghosts.push(PendulumBody::new(st));
        }
    }

    fn update_energy(&mut self) {
        let p = self.physics();
        self.kinetic = kinetic_energy(self.main.state, &p);
        self.total_energy = total_energy(self.main.state, &p);
        let scale = self.initial_energy.abs().max((self.m1 + self.m2) * self.gravity * self.l1 * 1e-3).max(1e-9);
        self.drift_pct = (self.total_energy - self.initial_energy) / scale * 100.0;
    }

    fn refresh_energy_baseline(&mut self) {
        let p = self.physics();
        self.kinetic = kinetic_energy(self.main.state, &p);
        self.total_energy = total_energy(self.main.state, &p);
        self.initial_energy = self.total_energy;
        self.drift_pct = 0.0;
    }

    fn update_divergence(&mut self) {
        if self.ghosts.is_empty() {
            self.initial_divergence = 0.0;
            self.max_divergence = 0.0;
            self.lyapunov = 0.0;
            return;
        }
        let (_, (mx, my)) = bob_positions(self.main.state, self.l1, self.l2);
        let mut dmax = 0.0f64;
        for g in &self.ghosts {
            let (_, (gx, gy)) = bob_positions(g.state, self.l1, self.l2);
            let d = (gx - mx).hypot(gy - my);
            if d > dmax {
                dmax = d;
            }
        }
        self.max_divergence = dmax;
        if self.time > 0.05 && self.initial_divergence > 1e-15 {
            let ratio = (dmax + 1e-12) / (self.initial_divergence + 1e-12);
            self.lyapunov = ratio.ln() / self.time;
        } else {
            self.lyapunov = 0.0;
        }
    }

    fn sync_after_perturb(&mut self) {
        self.time = 0.0;
        self.step_count = 0;
        self.main.clear();
        self.spawn_ghosts();
        self.refresh_energy_baseline();
        self.update_divergence();
        self.initial_divergence = self.max_divergence;
        self.lyapunov = 0.0;
    }

    fn view_transform(&self, width: f32, height: f32) -> (f32, f32, f32) {
        let reach = (self.l1 + self.l2).max(0.25) as f32;
        let scale = (width.min(height) * 0.43) / reach;
        (width * 0.5, height * 0.5, scale)
    }

    fn bob_screen(&self, state: [f64; 4], cx: f32, cy: f32, scale: f32) -> ((f32, f32), (f32, f32)) {
        let ((x1, y1), (x2, y2)) = bob_positions(state, self.l1, self.l2);
        (
            (cx + x1 as f32 * scale, cy - y1 as f32 * scale),
            (cx + x2 as f32 * scale, cy - y2 as f32 * scale),
        )
    }

    fn draw_trail(
        dl: &mut DrawList,
        trail: &VecDeque<(f32, f32)>,
        cx: f32,
        cy: f32,
        scale: f32,
        color: [f32; 3],
        max_alpha: f32,
        glow_step: usize,
    ) {
        let len = trail.len();
        if len < 2 {
            return;
        }
        let mut prev = trail[0];
        let px0 = cx + prev.0 * scale;
        let py0 = cy - prev.1 * scale;
        for i in 1..len {
            let cur = trail[i];
            let px1 = cx + cur.0 * scale;
            let py1 = cy - cur.1 * scale;
            let frac = i as f32 / len as f32;
            let alpha = (0.03 + max_alpha * frac * frac).clamp(0.0, 1.0);
            dl.line(px0, py0, px1, py1, color, alpha);
            if glow_step > 0 && i % glow_step == 0 && frac > 0.35 {
                dl.circle(px1, py1, 2.2, color, alpha * 0.22);
            }
            prev = cur;
            let _ = prev;
        }
    }
}

impl Simulation for PendulumSim {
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
        self.main = PendulumBody::new(self.init_state);
        self.spawn_ghosts();
        let p = self.physics();
        self.kinetic = kinetic_energy(self.main.state, &p);
        self.total_energy = total_energy(self.main.state, &p);
        self.initial_energy = self.total_energy;
        self.drift_pct = 0.0;
        self.update_divergence();
        self.initial_divergence = self.max_divergence;
        self.lyapunov = 0.0;
        self.dragging = false;
        self.drag_moved = false;
    }

    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let dt_f = (dt as f64).clamp(0.0, 0.05);
        if dt_f <= 0.0 {
            return;
        }
        let substeps = ((dt_f / MAX_SUBSTEP).ceil() as usize).clamp(1, 16);
        let h = dt_f / substeps as f64;
        let p = self.physics();
        for _ in 0..substeps {
            self.main.state = rk4_step(self.main.state, h, &p);
            for g in &mut self.ghosts {
                g.state = rk4_step(g.state, h, &p);
            }
        }
        let max_len = self.trail_length;
        self.main.record(self.l1, self.l2, max_len);
        for g in &mut self.ghosts {
            g.record(self.l1, self.l2, max_len);
        }
        self.time += dt_f;
        self.step_count += 1;
        self.update_energy();
        self.update_divergence();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => {
                if let Some(s) = value.as_str() {
                    self.apply_preset(s);
                }
            }
            "m1" => {
                if let Some(v) = value.as_f64() {
                    self.m1 = v.clamp(0.2, 5.0);
                    self.refresh_energy_baseline();
                }
            }
            "m2" => {
                if let Some(v) = value.as_f64() {
                    self.m2 = v.clamp(0.2, 5.0);
                    self.refresh_energy_baseline();
                }
            }
            "l1" => {
                if let Some(v) = value.as_f64() {
                    self.l1 = v.clamp(0.3, 2.0);
                    self.refresh_energy_baseline();
                }
            }
            "l2" => {
                if let Some(v) = value.as_f64() {
                    self.l2 = v.clamp(0.3, 2.0);
                    self.refresh_energy_baseline();
                }
            }
            "gravity" => {
                if let Some(v) = value.as_f64() {
                    self.gravity = v.clamp(0.5, 20.0);
                    self.refresh_energy_baseline();
                }
            }
            "damping" => {
                if let Some(v) = value.as_f64() {
                    self.damping = v.clamp(0.0, 2.0);
                }
            }
            "trail_length" => {
                if let Some(v) = value.as_i64() {
                    self.trail_length = v.clamp(0, MAX_TRAIL as i64) as usize;
                    self.main.trim(self.trail_length);
                    for g in &mut self.ghosts {
                        g.trim(self.trail_length);
                    }
                }
            }
            "sensitivity_ghosts" => {
                if let Some(v) = value.as_i64() {
                    let next = v.clamp(0, MAX_GHOSTS as i64) as usize;
                    if next != self.sensitivity_ghosts {
                        self.sensitivity_ghosts = next;
                        self.reset();
                    }
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "m1" => ParamValue::Float(self.m1),
            "m2" => ParamValue::Float(self.m2),
            "l1" => ParamValue::Float(self.l1),
            "l2" => ParamValue::Float(self.l2),
            "gravity" => ParamValue::Float(self.gravity),
            "damping" => ParamValue::Float(self.damping),
            "trail_length" => ParamValue::Int(self.trail_length as i64),
            "sensitivity_ghosts" => ParamValue::Int(self.sensitivity_ghosts as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "near_periodic" => {
                self.m1 = 1.2;
                self.m2 = 0.8;
                self.l1 = 1.0;
                self.l2 = 0.85;
                self.gravity = 9.81;
                self.damping = 0.0;
                self.trail_length = 360;
                self.sensitivity_ghosts = 1;
                self.perturbation = 1e-4;
                self.init_state = [0.28, 0.34, 0.0, 0.0];
            }
            "high_energy" => {
                self.m1 = 1.0;
                self.m2 = 1.3;
                self.l1 = 0.95;
                self.l2 = 0.85;
                self.gravity = 9.81;
                self.damping = 0.0;
                self.trail_length = 300;
                self.sensitivity_ghosts = 2;
                self.perturbation = 1e-4;
                self.init_state = [2.7, 2.3, 3.2, -2.8];
            }
            "sensitivity" => {
                self.m1 = 1.0;
                self.m2 = 1.0;
                self.l1 = 1.0;
                self.l2 = 1.0;
                self.gravity = 9.81;
                self.damping = 0.0;
                self.trail_length = 240;
                self.sensitivity_ghosts = 4;
                self.perturbation = 1e-4;
                self.init_state = [2.0, 2.5, 0.0, 0.0];
            }
            "swarm" => {
                self.m1 = 1.0;
                self.m2 = 1.0;
                self.l1 = 1.0;
                self.l2 = 1.0;
                self.gravity = 9.81;
                self.damping = 0.0;
                self.trail_length = 200;
                self.sensitivity_ghosts = 4;
                self.perturbation = 1e-3;
                self.init_state = [2.0, 2.5, 0.0, 0.0];
            }
            _ => {
                self.m1 = 1.0;
                self.m2 = 1.0;
                self.l1 = 1.0;
                self.l2 = 1.0;
                self.gravity = 9.81;
                self.damping = 0.0;
                self.trail_length = 260;
                self.sensitivity_ghosts = 1;
                self.perturbation = 1e-4;
                self.init_state = [2.0, 2.5, 0.0, 0.0];
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let (cx, cy, scale) = self.view_transform(self.width as f32, self.height as f32);
        match kind {
            PointerKind::Down => {
                let (b1, b2) = self.bob_screen(self.main.state, cx, cy, scale);
                let d1 = (x - b1.0).hypot(y - b1.1);
                let d2 = (x - b2.0).hypot(y - b2.1);
                self.dragging = true;
                self.drag_moved = false;
                self.drag_start = (x, y);
                self.drag_bob2 = d2 <= d1;
            }
            PointerKind::Move => {
                if !self.dragging {
                    return;
                }
                let moved = (x - self.drag_start.0).hypot(y - self.drag_start.1);
                if moved > 4.0 {
                    self.drag_moved = true;
                }
                if !self.drag_moved && buttons == 0 {
                    return;
                }
                if !self.drag_moved {
                    return;
                }
                let mut state = self.main.state;
                if self.drag_bob2 {
                    let t1 = state[0];
                    let bx = cx + (self.l1 * t1.sin()) as f32 * scale;
                    let by = cy + (self.l1 * t1.cos()) as f32 * scale;
                    state[1] = ((x - bx) as f64).atan2((y - by) as f64);
                } else {
                    state[0] = ((x - cx) as f64).atan2((y - cy) as f64);
                }
                state[2] = 0.0;
                state[3] = 0.0;
                self.main.state = state;
                self.sync_after_perturb();
            }
            PointerKind::Up => {
                if self.dragging {
                    if !self.drag_moved {
                        self.reset();
                    }
                    self.dragging = false;
                }
            }
            PointerKind::Wheel => {}
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let pendulums = 1 + self.ghosts.len();
        vec![
            ("Total Energy".into(), format!("{:.3} J", self.total_energy)),
            ("Energy Drift".into(), format!("{:+.4}%", self.drift_pct)),
            (
                "Max Divergence".into(),
                if self.ghosts.is_empty() {
                    "—".into()
                } else {
                    format!("{:.3e} m", self.max_divergence)
                },
            ),
            (
                "Lyapunov λ".into(),
                if self.ghosts.is_empty() {
                    "—".into()
                } else {
                    format!("{:.2} s⁻¹", self.lyapunov)
                },
            ),
            ("Pendulums".into(), format!("{pendulums}")),
            ("Time".into(), format!("{:.2} s", self.time)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Max Divergence".into(), self.max_divergence))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let w = width as f32;
        let h = height as f32;
        let (cx, cy, scale) = self.view_transform(w, h);
        dl.background = BG;

        // Faint instrument rings and axes.
        let r1 = self.l1 as f32 * scale;
        let r2 = (self.l1 + self.l2) as f32 * scale;
        for &radius in &[r1, r2] {
            let segs = 56;
            let mut prev = (cx + radius, cy);
            for k in 1..=segs {
                let a = std::f32::consts::TAU * k as f32 / segs as f32;
                let cur = (cx + radius * a.cos(), cy + radius * a.sin());
                dl.line(prev.0, prev.1, cur.0, cur.1, GRID_COLOR, 0.055);
                prev = cur;
            }
        }
        dl.line(cx - r2 * 0.85, cy, cx + r2 * 0.85, cy, GRID_COLOR, 0.07);
        dl.line(cx, cy - r2 * 0.85, cx, cy + r2 * 0.85, GRID_COLOR, 0.07);

        // Ghost trails, rods, and bobs.
        for (gi, g) in self.ghosts.iter().enumerate() {
            let col = GHOST_COLORS[gi % GHOST_COLORS.len()];
            Self::draw_trail(dl, &g.trail, cx, cy, scale, col, 0.34, 6);
            let (b1, b2) = self.bob_screen(g.state, cx, cy, scale);
            dl.line(cx, cy, b1.0, b1.1, col, 0.30);
            dl.line(b1.0, b1.1, b2.0, b2.1, col, 0.30);
            dl.circle(b1.0, b1.1, 2.6, col, 0.42);
            dl.circle(b2.0, b2.1, 3.4, col, 0.55);
        }

        // Primary trail and glow.
        Self::draw_trail(dl, &self.main.trail, cx, cy, scale, TRAIL_COLOR, 0.72, 4);

        // Primary rods and bobs.
        let (b1, b2) = self.bob_screen(self.main.state, cx, cy, scale);
        dl.line(cx, cy, b1.0, b1.1, ROD_COLOR, 0.88);
        dl.line(b1.0, b1.1, b2.0, b2.1, ROD_COLOR, 0.88);

        dl.circle(cx, cy, 5.0, ROD_COLOR, 0.95);
        dl.circle(cx, cy, 2.4, BG, 1.0);

        let r_bob1 = 6.5;
        dl.circle(b1.0, b1.1, r_bob1 * 2.4, BOB1_COLOR, 0.12);
        dl.circle(b1.0, b1.1, r_bob1, BOB1_COLOR, 0.95);

        let r_bob2 = 8.0;
        dl.circle(b2.0, b2.1, r_bob2 * 2.8, BOB2_COLOR, 0.13);
        dl.circle(b2.0, b2.1, r_bob2 * 1.7, BOB2_COLOR, 0.22);
        dl.circle(b2.0, b2.1, r_bob2, BOB2_COLOR, 0.98);

        // Phase-space inset (theta2, omega2) in the lower-right corner.
        let inset_w = (w * 0.22).clamp(96.0, 170.0);
        let inset_h = (h * 0.20).clamp(72.0, 118.0);
        let margin = 16.0;
        let ix = w - inset_w - margin;
        let iy = h - inset_h - margin;
        if ix > 40.0 && iy > 40.0 {
            dl.line(ix, iy, ix + inset_w, iy, INSET_COLOR, 0.28);
            dl.line(ix + inset_w, iy, ix + inset_w, iy + inset_h, INSET_COLOR, 0.28);
            dl.line(ix + inset_w, iy + inset_h, ix, iy + inset_h, INSET_COLOR, 0.28);
            dl.line(ix, iy + inset_h, ix, iy, INSET_COLOR, 0.28);
            dl.line(ix + inset_w * 0.5, iy, ix + inset_w * 0.5, iy + inset_h, INSET_COLOR, 0.12);
            dl.line(ix, iy + inset_h * 0.5, ix + inset_w, iy + inset_h * 0.5, INSET_COLOR, 0.12);

            let mut max_w = 6.0f32;
            for (th, om) in self.main.phase.iter() {
                let _ = th;
                max_w = max_w.max(om.abs());
            }
            for g in &self.ghosts {
                for (th, om) in g.phase.iter() {
                    let _ = th;
                    max_w = max_w.max(om.abs());
                }
            }
            let max_w = (max_w * 1.08).max(6.0);
            let map_phase = |th: f32, om: f32| -> (f32, f32) {
                let u = ((th + std::f32::consts::PI) / std::f32::consts::TAU).clamp(0.0, 1.0);
                let v = (0.5 - om / (2.0 * max_w)).clamp(0.0, 1.0);
                (ix + u * inset_w, iy + v * inset_h)
            };
            for (gi, g) in self.ghosts.iter().enumerate() {
                let col = GHOST_COLORS[gi % GHOST_COLORS.len()];
                let len = g.phase.len();
                if len < 2 {
                    continue;
                }
                let mut prev = map_phase(g.phase[0].0, g.phase[0].1);
                for i in 1..len {
                    let cur = map_phase(g.phase[i].0, g.phase[i].1);
                    let alpha = 0.04 + 0.24 * (i as f32 / len as f32);
                    dl.line(prev.0, prev.1, cur.0, cur.1, col, alpha);
                    prev = cur;
                }
            }
            let len = self.main.phase.len();
            if len >= 2 {
                let mut prev = map_phase(self.main.phase[0].0, self.main.phase[0].1);
                for i in 1..len {
                    let cur = map_phase(self.main.phase[i].0, self.main.phase[i].1);
                    let alpha = 0.08 + 0.60 * (i as f32 / len as f32);
                    dl.line(prev.0, prev.1, cur.0, cur.1, TRAIL_COLOR, alpha);
                    prev = cur;
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bob2_distance(a: [f64; 4], b: [f64; 4], l1: f64, l2: f64) -> f64 {
        let (_, (ax, ay)) = bob_positions(a, l1, l2);
        let (_, (bx, by)) = bob_positions(b, l1, l2);
        (ax - bx).hypot(ay - by)
    }

    #[test]
    fn energy_conserved_over_1000_steps() {
        let mut sim = PendulumSim::new(800, 600, 1337);
        sim.apply_preset("classic");
        let p = sim.physics();
        let e0 = total_energy(sim.main.state, &p);
        for _ in 0..1000 {
            sim.step(1.0 / 60.0);
        }
        let e1 = total_energy(sim.main.state, &p);
        let rel = (e1 - e0).abs() / e0.abs().max(1.0);
        assert!(rel < 1e-4, "energy drift too high: {rel}");
        assert!(sim.main.state.iter().all(|v| v.is_finite()));
        assert!(sim.drift_pct.abs() < 1e-2);
    }

    #[test]
    fn nearby_initial_conditions_diverge() {
        let mut sim = PendulumSim::new(800, 600, 1337);
        sim.apply_preset("classic");
        sim.set_param("sensitivity_ghosts", ParamValue::Int(1));
        assert_eq!(sim.ghosts.len(), 1);
        let d0 = bob2_distance(sim.main.state, sim.ghosts[0].state, sim.l1, sim.l2);
        assert!(d0 > 0.0 && d0 < 1e-3, "initial perturbation should be tiny: {d0}");
        for _ in 0..700 {
            sim.step(1.0 / 60.0);
        }
        let d1 = bob2_distance(sim.main.state, sim.ghosts[0].state, sim.l1, sim.l2);
        assert!(d1 > 0.1, "nearby trajectories should diverge: {d1}");
        assert!(sim.max_divergence >= d1 - 1e-12);
        assert!(sim.lyapunov > 0.0);
    }

    #[test]
    fn render_emits_segments_and_circles() {
        let mut sim = PendulumSim::new(800, 600, 42);
        sim.apply_preset("swarm");
        assert_eq!(sim.ghosts.len(), 4);
        for _ in 0..40 {
            sim.step(1.0 / 60.0);
        }
        let mut dl = DrawList::default();
        dl.clear([0.0, 0.0, 0.0]);
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.segments.is_empty());
        assert!(!dl.circles.is_empty());
        assert_eq!(dl.segments.len() % 8, 0);
        assert_eq!(dl.circles.len() % 7, 0);
        assert!(dl.segments.iter().all(|v| v.is_finite()));
        assert!(dl.circles.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn damping_dissipates_energy_and_pointer_perturbs() {
        let mut sim = PendulumSim::new(800, 600, 7);
        sim.apply_preset("classic");
        let e0 = sim.total_energy;
        sim.set_param("damping", ParamValue::Float(0.6));
        for _ in 0..300 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.total_energy < e0, "damping should dissipate energy");

        sim.pointer(PointerKind::Down, 400.0, 450.0, 1);
        sim.pointer(PointerKind::Move, 520.0, 460.0, 1);
        sim.pointer(PointerKind::Up, 520.0, 460.0, 0);
        assert!(sim.main.state[2] == 0.0 && sim.main.state[3] == 0.0);
        assert_eq!(sim.step_count, 0);
        let dragged = sim.main.state;

        sim.pointer(PointerKind::Down, 400.0, 300.0, 1);
        sim.pointer(PointerKind::Up, 400.0, 300.0, 0);
        assert_eq!(sim.main.state, sim.init_state);
        assert_ne!(sim.main.state, dragged);
    }
}
