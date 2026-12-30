use std::collections::VecDeque;

use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::{Rng, Vec3};

const STEPS_PER_FRAME: usize = 4;
const WARMUP_STEPS: usize = 600;

const STAGE_BG: [f32; 3] = [0.043, 0.055, 0.067];
const COPPER: [f32; 3] = [0.820, 0.541, 0.271];
const CYANOTYPE: [f32; 3] = [0.435, 0.702, 0.784];
const SAGE: [f32; 3] = [0.498, 0.714, 0.522];
const PARCHMENT: [f32; 3] = [0.925, 0.906, 0.863];
const TRAIL_TAIL: [f32; 3] = [0.235, 0.380, 0.470];
const TRAIL_HEAD: [f32; 3] = [0.945, 0.885, 0.760];

const ATTRACTOR_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "lorenz", label: "Lorenz" },
    SelectOption { value: "rossler", label: "Rössler" },
    SelectOption { value: "aizawa", label: "Aizawa" },
    SelectOption { value: "thomas", label: "Thomas" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("attractor", "Attractor", "lorenz", ATTRACTOR_OPTIONS),
    ParamSpec::range("sigma", "σ / a", 0.05, 30.0, 0.05, 10.0),
    ParamSpec::range("rho", "ρ / c / d", 0.1, 80.0, 0.1, 28.0),
    ParamSpec::range("beta", "β / b", 0.05, 8.0, 0.05, 2.6666666666666665),
    ParamSpec::range("dt", "Time Step", 0.0005, 0.02, 0.0005, 0.004),
    ParamSpec::range("trail_length", "Trail Length", 100.0, 6000.0, 100.0, 2200.0),
    ParamSpec::range("zoom", "Zoom", 0.3, 4.0, 0.05, 1.0),
    ParamSpec::toggle("auto_rotate", "Auto Rotate", true),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "lorenz_classic", name: "Lorenz Butterfly" },
    PresetSpec { id: "rossler_spiral", name: "Rössler Spiral" },
    PresetSpec { id: "aizawa_bubble", name: "Aizawa Bubble" },
    PresetSpec { id: "thomas_cyclone", name: "Thomas Cyclone" },
    PresetSpec { id: "lorenz_wide", name: "Lorenz Wide Wing" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Attractor {
    Lorenz,
    Rossler,
    Aizawa,
    Thomas,
}

impl Attractor {
    fn from_id(id: &str) -> Self {
        match id {
            "rossler" => Self::Rossler,
            "aizawa" => Self::Aizawa,
            "thomas" => Self::Thomas,
            _ => Self::Lorenz,
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Lorenz => "lorenz",
            Self::Rossler => "rossler",
            Self::Aizawa => "aizawa",
            Self::Thomas => "thomas",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Lorenz => "Lorenz",
            Self::Rossler => "Rössler",
            Self::Aizawa => "Aizawa",
            Self::Thomas => "Thomas",
        }
    }

    fn defaults(self) -> (f64, f64, f64) {
        match self {
            Self::Lorenz => (10.0, 28.0, 8.0 / 3.0),
            Self::Rossler => (0.2, 5.7, 0.2),
            Self::Aizawa => (0.95, 3.5, 0.7),
            Self::Thomas => (10.0, 28.0, 0.208186),
        }
    }

    fn initial(self, rng: &mut Rng) -> Vec3 {
        let j = |rng: &mut Rng, r: f64| rng.range(-r, r);
        match self {
            Self::Lorenz => Vec3::new(0.1 + j(rng, 0.02), j(rng, 0.02), 0.1 + j(rng, 0.02)),
            Self::Rossler => Vec3::new(1.0 + j(rng, 0.02), 1.0 + j(rng, 0.02), 1.0 + j(rng, 0.02)),
            Self::Aizawa => Vec3::new(0.1 + j(rng, 0.01), j(rng, 0.01), j(rng, 0.01)),
            Self::Thomas => Vec3::new(0.1 + j(rng, 0.02), 0.05 + j(rng, 0.02), j(rng, 0.02)),
        }
    }
}

fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn trail_color(t: f32) -> [f32; 3] {
    if t < 0.55 {
        lerp_rgb(TRAIL_TAIL, COPPER, t / 0.55)
    } else {
        lerp_rgb(COPPER, TRAIL_HEAD, (t - 0.55) / 0.45)
    }
}

pub struct LorenzSim {
    width: u32,
    height: u32,
    seed: u64,
    attractor: Attractor,
    sigma: f64,
    rho: f64,
    beta: f64,
    dt: f64,
    trail_length: usize,
    zoom: f64,
    auto_rotate: bool,
    yaw: f64,
    pitch: f64,
    dragging: bool,
    last_px: f32,
    last_py: f32,
    pos: Vec3,
    tangent: Vec3,
    trail: VecDeque<Vec3>,
    time: f64,
    step_count: u64,
    speed: f64,
    divergence: f64,
    lyapunov: f64,
    lyap_sum: f64,
    lyap_time: f64,
}

impl LorenzSim {
    pub const META: SimMeta = SimMeta {
        id: "lorenz",
        name: "Strange Attractors",
        category: "Chaos",
        description: "Four classical 3D strange attractors integrated with fourth-order Runge-Kutta. Drag to orbit the projection, scroll to zoom, and watch trajectories stretch and fold along the butterfly wings.",
        equation: "Lorenz: dx/dt = σ(y − x), dy/dt = x(ρ − z) − y, dz/dt = xy − βz",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed },
            attractor: Attractor::Lorenz,
            sigma: 10.0,
            rho: 28.0,
            beta: 8.0 / 3.0,
            dt: 0.004,
            trail_length: 2200,
            zoom: 1.0,
            auto_rotate: true,
            yaw: -0.55,
            pitch: 0.32,
            dragging: false,
            last_px: 0.0,
            last_py: 0.0,
            pos: Vec3::zero(),
            tangent: Vec3::new(1.0, 0.0, 0.0),
            trail: VecDeque::with_capacity(2200),
            time: 0.0,
            step_count: 0,
            speed: 0.0,
            divergence: 0.0,
            lyapunov: 0.0,
            lyap_sum: 0.0,
            lyap_time: 0.0,
        };
        sim.reset();
        sim
    }

    fn deriv(&self, p: Vec3) -> Vec3 {
        match self.attractor {
            Attractor::Lorenz => {
                let (s, r, b) = (self.sigma, self.rho, self.beta);
                Vec3::new(
                    s * (p.y - p.x),
                    p.x * (r - p.z) - p.y,
                    p.x * p.y - b * p.z,
                )
            }
            Attractor::Rossler => {
                let (a, c, b) = (self.sigma, self.rho, self.beta);
                Vec3::new(-p.y - p.z, p.x + a * p.y, b + p.z * (p.x - c))
            }
            Attractor::Aizawa => {
                let (a, d, b) = (self.sigma, self.rho, self.beta);
                let (c, e, f) = (0.6, 0.25, 0.1);
                let r2 = p.x * p.x + p.y * p.y;
                Vec3::new(
                    (p.z - b) * p.x - d * p.y,
                    d * p.x + (p.z - b) * p.y,
                    c + a * p.z - p.z * p.z * p.z / 3.0
                        - r2 * (1.0 + e * p.z)
                        + f * p.z * p.x * p.x * p.x,
                )
            }
            Attractor::Thomas => {
                let b = self.beta;
                Vec3::new(
                    p.y.sin() - b * p.x,
                    p.z.sin() - b * p.y,
                    p.x.sin() - b * p.z,
                )
            }
        }
    }

    fn jac_vec(&self, p: Vec3, v: Vec3) -> Vec3 {
        match self.attractor {
            Attractor::Lorenz => {
                let (s, r, b) = (self.sigma, self.rho, self.beta);
                Vec3::new(
                    s * (v.y - v.x),
                    (r - p.z) * v.x - v.y - p.x * v.z,
                    p.y * v.x + p.x * v.y - b * v.z,
                )
            }
            Attractor::Rossler => {
                let (a, c) = (self.sigma, self.rho);
                Vec3::new(-v.y - v.z, v.x + a * v.y, p.z * v.x + (p.x - c) * v.z)
            }
            Attractor::Aizawa => {
                let (a, d, b) = (self.sigma, self.rho, self.beta);
                let (e, f) = (0.25, 0.1);
                let r2 = p.x * p.x + p.y * p.y;
                Vec3::new(
                    (p.z - b) * v.x - d * v.y + p.x * v.z,
                    d * v.x + (p.z - b) * v.y + p.y * v.z,
                    (a - p.z * p.z - e * r2 + f * p.x * p.x * p.x) * v.z
                        - 2.0 * p.x * (1.0 + e * p.z) * v.x
                        - 2.0 * p.y * (1.0 + e * p.z) * v.y
                        + 3.0 * f * p.z * p.x * p.x * v.x,
                )
            }
            Attractor::Thomas => {
                let b = self.beta;
                Vec3::new(
                    p.y.cos() * v.y - b * v.x,
                    p.z.cos() * v.z - b * v.y,
                    p.x.cos() * v.x - b * v.z,
                )
            }
        }
    }

    fn divergence_at(&self, p: Vec3) -> f64 {
        match self.attractor {
            Attractor::Lorenz => -self.sigma - 1.0 - self.beta,
            Attractor::Rossler => self.sigma + p.x - self.rho,
            Attractor::Aizawa => {
                let (a, b) = (self.sigma, self.beta);
                let (e, f) = (0.25, 0.1);
                2.0 * (p.z - b) + a - p.z * p.z - e * (p.x * p.x + p.y * p.y)
                    + f * p.x * p.x * p.x
            }
            Attractor::Thomas => -3.0 * self.beta,
        }
    }

    fn rk4(&self, p: Vec3, v: Vec3, dt: f64) -> (Vec3, Vec3) {
        let half = 0.5 * dt;
        let k1p = self.deriv(p);
        let k1v = self.jac_vec(p, v);

        let p2 = p.add(k1p.scale(half));
        let v2 = v.add(k1v.scale(half));
        let k2p = self.deriv(p2);
        let k2v = self.jac_vec(p2, v2);

        let p3 = p.add(k2p.scale(half));
        let v3 = v.add(k2v.scale(half));
        let k3p = self.deriv(p3);
        let k3v = self.jac_vec(p3, v3);

        let p4 = p.add(k3p.scale(dt));
        let v4 = v.add(k3v.scale(dt));
        let k4p = self.deriv(p4);
        let k4v = self.jac_vec(p4, v4);

        let np = p.add(
            k1p.add(k2p.scale(2.0))
                .add(k3p.scale(2.0))
                .add(k4p)
                .scale(dt / 6.0),
        );
        let nv = v.add(
            k1v.add(k2v.scale(2.0))
                .add(k3v.scale(2.0))
                .add(k4v)
                .scale(dt / 6.0),
        );
        (np, nv)
    }

    fn push_trail(&mut self, p: Vec3) {
        if self.trail_length == 0 {
            self.trail.clear();
            return;
        }
        while self.trail.len() >= self.trail_length {
            self.trail.pop_front();
        }
        self.trail.push_back(p);
    }

    fn is_blown_up(p: Vec3) -> bool {
        !p.x.is_finite()
            || !p.y.is_finite()
            || !p.z.is_finite()
            || p.len_sq() > 1.0e8
    }

    fn normalized(&self, p: Vec3) -> Vec3 {
        match self.attractor {
            Attractor::Lorenz => {
                let span = (self.rho - 1.0).max(8.0);
                let center_z = span * 0.88;
                let inv = 1.0 / (span.sqrt() * 3.2 + 5.0);
                Vec3::new(p.x * inv, p.y * inv, (p.z - center_z) * inv)
            }
            Attractor::Rossler => {
                Vec3::new(p.x / 13.5, p.y / 13.5, (p.z - 11.0) / 13.5)
            }
            Attractor::Aizawa => {
                Vec3::new(p.x / 1.7, p.y / 1.7, (p.z - 0.77) / 1.7)
            }
            Attractor::Thomas => {
                Vec3::new((p.x - 1.35) / 2.6, (p.y - 1.35) / 2.6, (p.z - 1.35) / 2.6)
            }
        }
    }

    fn advance_one(&mut self) {
        let (next_pos, next_tan) = self.rk4(self.pos, self.tangent, self.dt);
        if Self::is_blown_up(next_pos) || Self::is_blown_up(next_tan) {
            self.reset();
            return;
        }
        self.pos = next_pos;
        let tlen = next_tan.len();
        if tlen.is_finite() && tlen > 1.0e-12 {
            self.lyap_sum += tlen.ln();
            self.lyap_time += self.dt;
            self.tangent = next_tan.scale(1.0 / tlen);
        } else {
            self.tangent = Vec3::new(1.0, 0.0, 0.0);
        }
        self.push_trail(self.pos);
        self.time += self.dt;
        self.step_count += 1;
    }
}

impl Simulation for LorenzSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        let mut rng = Rng::new(self.seed);
        self.pos = self.attractor.initial(&mut rng);
        self.tangent = Vec3::new(1.0, 0.0, 0.0);
        self.trail.clear();
        self.time = 0.0;
        self.step_count = 0;
        self.lyap_sum = 0.0;
        self.lyap_time = 0.0;
        self.lyapunov = 0.0;
        self.dragging = false;

        let warmup = self.trail_length.min(WARMUP_STEPS);
        for _ in 0..warmup {
            let (next, _) = self.rk4(self.pos, Vec3::zero(), self.dt);
            if Self::is_blown_up(next) {
                break;
            }
            self.pos = next;
            self.push_trail(self.pos);
        }

        let vel = self.deriv(self.pos);
        self.speed = vel.len();
        self.divergence = self.divergence_at(self.pos);
    }

    fn step(&mut self, _dt: f32) {
        if self.auto_rotate && !self.dragging {
            self.yaw += 0.0035;
        }
        for _ in 0..STEPS_PER_FRAME {
            self.advance_one();
        }
        let vel = self.deriv(self.pos);
        self.speed = vel.len();
        self.divergence = self.divergence_at(self.pos);
        if self.lyap_time > 1.0e-6 {
            self.lyapunov = self.lyap_sum / self.lyap_time;
        }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "attractor" => {
                if let Some(s) = value.as_str() {
                    let next = Attractor::from_id(s);
                    if next != self.attractor {
                        self.attractor = next;
                        let (sigma, rho, beta) = next.defaults();
                        self.sigma = sigma;
                        self.rho = rho;
                        self.beta = beta;
                        self.reset();
                    }
                }
            }
            "sigma" => {
                if let Some(v) = value.as_f64() {
                    self.sigma = v.clamp(0.05, 30.0);
                }
            }
            "rho" => {
                if let Some(v) = value.as_f64() {
                    self.rho = v.clamp(0.1, 80.0);
                }
            }
            "beta" => {
                if let Some(v) = value.as_f64() {
                    self.beta = v.clamp(0.05, 8.0);
                }
            }
            "dt" => {
                if let Some(v) = value.as_f64() {
                    self.dt = v.clamp(0.0005, 0.02);
                }
            }
            "trail_length" => {
                if let Some(v) = value.as_i64() {
                    self.trail_length = v.clamp(0, 6000) as usize;
                    while self.trail.len() > self.trail_length {
                        self.trail.pop_front();
                    }
                }
            }
            "zoom" => {
                if let Some(v) = value.as_f64() {
                    self.zoom = v.clamp(0.3, 4.0);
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
            "attractor" => ParamValue::Str(self.attractor.id().to_string()),
            "sigma" => ParamValue::Float(self.sigma),
            "rho" => ParamValue::Float(self.rho),
            "beta" => ParamValue::Float(self.beta),
            "dt" => ParamValue::Float(self.dt),
            "trail_length" => ParamValue::Int(self.trail_length as i64),
            "zoom" => ParamValue::Float(self.zoom),
            "auto_rotate" => ParamValue::Bool(self.auto_rotate),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "rossler_spiral" => {
                self.attractor = Attractor::Rossler;
                let (s, r, b) = self.attractor.defaults();
                self.sigma = s;
                self.rho = r;
                self.beta = b;
                self.dt = 0.008;
                self.trail_length = 3000;
                self.zoom = 1.0;
                self.auto_rotate = true;
            }
            "aizawa_bubble" => {
                self.attractor = Attractor::Aizawa;
                let (s, r, b) = self.attractor.defaults();
                self.sigma = s;
                self.rho = r;
                self.beta = b;
                self.dt = 0.006;
                self.trail_length = 2600;
                self.zoom = 1.0;
                self.auto_rotate = true;
            }
            "thomas_cyclone" => {
                self.attractor = Attractor::Thomas;
                let (s, r, b) = self.attractor.defaults();
                self.sigma = s;
                self.rho = r;
                self.beta = b;
                self.dt = 0.012;
                self.trail_length = 2600;
                self.zoom = 1.0;
                self.auto_rotate = true;
            }
            "lorenz_wide" => {
                self.attractor = Attractor::Lorenz;
                self.sigma = 16.0;
                self.rho = 45.92;
                self.beta = 4.0;
                self.dt = 0.004;
                self.trail_length = 2400;
                self.zoom = 0.85;
                self.auto_rotate = true;
            }
            _ => {
                self.attractor = Attractor::Lorenz;
                let (s, r, b) = self.attractor.defaults();
                self.sigma = s;
                self.rho = r;
                self.beta = b;
                self.dt = 0.004;
                self.trail_length = 2200;
                self.zoom = 1.0;
                self.auto_rotate = true;
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                if buttons & 1 != 0 {
                    self.dragging = true;
                    self.last_px = x;
                    self.last_py = y;
                }
            }
            PointerKind::Move => {
                if self.dragging && buttons & 1 != 0 {
                    let dx = (x - self.last_px) as f64;
                    let dy = (y - self.last_py) as f64;
                    self.yaw += dx * 0.008;
                    self.pitch = (self.pitch + dy * 0.008).clamp(-1.45, 1.45);
                    self.last_px = x;
                    self.last_py = y;
                } else if self.dragging {
                    self.dragging = false;
                }
            }
            PointerKind::Up => {
                self.dragging = false;
            }
            PointerKind::Wheel => {
                if buttons != 0 {
                    self.zoom = (self.zoom * 0.9).clamp(0.3, 4.0);
                } else {
                    self.zoom = (self.zoom * 1.1).clamp(0.3, 4.0);
                }
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Attractor".into(), self.attractor.label().into()),
            (
                "Position".into(),
                format!("({:.1}, {:.1}, {:.1})", self.pos.x, self.pos.y, self.pos.z),
            ),
            ("Speed |v|".into(), format!("{:.2}", self.speed)),
            ("Divergence".into(), format!("{:+.2}", self.divergence)),
            ("Lyapunov λ".into(), format!("{:+.3}", self.lyapunov)),
            ("Time".into(), format!("{:.2}", self.time)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Lyapunov λ".into(), self.lyapunov))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        dl.background = STAGE_BG;
        let w = if width > 0 { width } else { self.width } as f32;
        let h = if height > 0 { height } else { self.height } as f32;
        let base_scale = w.min(h) * 0.27;
        let scale = base_scale * self.zoom as f32;
        let yaw = self.yaw as f32;
        let pitch = self.pitch as f32;

        // Subtle reference axes for 3D orientation.
        let axis_len = 1.25;
        let axes = [
            (Vec3::new(-axis_len, 0.0, 0.0), Vec3::new(axis_len, 0.0, 0.0), SAGE),
            (Vec3::new(0.0, -axis_len, 0.0), Vec3::new(0.0, axis_len, 0.0), CYANOTYPE),
            (Vec3::new(0.0, 0.0, -axis_len), Vec3::new(0.0, 0.0, axis_len), COPPER),
        ];
        for (a, b, col) in axes {
            let (ax, ay, _) = a.project(w, h, scale, yaw, pitch, 0.0);
            let (bx, by, _) = b.project(w, h, scale, yaw, pitch, 0.0);
            dl.line(ax, ay, bx, by, col, 0.09);
        }

        let n = self.trail.len();
        if n >= 2 {
            let mut prev = self.normalized(self.trail[0]).project(w, h, scale, yaw, pitch, 0.0);
            for i in 1..n {
                let cur = self.normalized(self.trail[i]).project(w, h, scale, yaw, pitch, 0.0);
                let age = i as f32 / (n - 1) as f32;
                let persp = 0.5 * (prev.2 + cur.2);
                let depth = (0.55 + 0.45 * persp).clamp(0.45, 1.35);
                let col = trail_color(age);
                let alpha = ((0.05 + 0.52 * age * age) * depth).clamp(0.0, 0.85);
                dl.line(prev.0, prev.1, cur.0, cur.1, col, alpha);

                // Recent, nearer segments get a subtle parallel stroke to suggest perspective width.
                if age > 0.72 {
                    let width_px = ((persp - 0.9) * 1.4).clamp(0.0, 1.6);
                    if width_px > 0.2 {
                        let dx = cur.0 - prev.0;
                        let dy = cur.1 - prev.1;
                        let len = dx.hypot(dy).max(1.0e-4);
                        let nx = -dy / len * width_px * 0.5;
                        let ny = dx / len * width_px * 0.5;
                        dl.line(prev.0 + nx, prev.1 + ny, cur.0 + nx, cur.1 + ny, col, alpha * 0.5);
                        dl.line(prev.0 - nx, prev.1 - ny, cur.0 - nx, cur.1 - ny, col, alpha * 0.5);
                    }
                }
                prev = cur;
            }
        }

        let head = self.normalized(self.pos).project(w, h, scale, yaw, pitch, 0.0);
        let r = (0.018 * scale * head.2.clamp(0.6, 1.8)).clamp(2.0, 9.0);
        dl.circle(head.0, head.1, r * 4.5, COPPER, 0.08);
        dl.circle(head.0, head.1, r * 2.2, COPPER, 0.20);
        dl.circle(head.0, head.1, r, PARCHMENT, 0.95);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lorenz_orbit_stays_bounded_and_fills_trail() {
        let mut sim = LorenzSim::new(800, 600, 1337);
        assert_eq!(sim.trail.len(), 600);
        for _ in 0..400 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.pos.x.is_finite() && sim.pos.y.is_finite() && sim.pos.z.is_finite());
        assert!(sim.pos.x.abs() < 40.0, "x escaped: {}", sim.pos.x);
        assert!(sim.pos.y.abs() < 45.0, "y escaped: {}", sim.pos.y);
        assert!(sim.pos.z > -5.0 && sim.pos.z < 70.0, "z escaped: {}", sim.pos.z);
        assert!(sim.speed.is_finite() && sim.speed > 0.0);
        assert!(sim.divergence < 0.0);
        assert_eq!(sim.trail.len(), sim.trail_length);
        assert_eq!(sim.step_count, 1600);
    }

    #[test]
    fn rk4_step_matches_fine_reference_on_lorenz() {
        let sim = LorenzSim::new(800, 600, 1337);
        let p0 = Vec3::new(1.0, 1.0, 1.0);
        let dt = 0.004;
        let (p_rk4, _) = sim.rk4(p0, Vec3::zero(), dt);
        let mut p_ref = p0;
        let sub = 200;
        for _ in 0..sub {
            let (next, _) = sim.rk4(p_ref, Vec3::zero(), dt / sub as f64);
            p_ref = next;
        }
        let err = p_rk4.sub(p_ref).len();
        assert!(err < 1.0e-6, "RK4 error too large: {err}");

        let euler = p0.add(sim.deriv(p0).scale(dt));
        let euler_err = euler.sub(p_ref).len();
        assert!(err < euler_err * 1.0e-3, "RK4 should beat Euler by orders of magnitude");
    }

    #[test]
    fn all_attractors_are_bounded_and_render_segments() {
        let presets = ["lorenz_classic", "rossler_spiral", "aizawa_bubble", "thomas_cyclone", "lorenz_wide"];
        for preset in presets {
            let mut sim = LorenzSim::new(800, 600, 42);
            sim.apply_preset(preset);
            for _ in 0..120 {
                sim.step(1.0 / 60.0);
            }
            assert!(sim.pos.x.is_finite() && sim.pos.y.is_finite() && sim.pos.z.is_finite(), "{preset} diverged");
            assert!(sim.pos.len_sq() < 1.0e5, "{preset} escaped: {:?}", sim.pos);
            assert!(sim.speed.is_finite() && sim.speed >= 0.0, "{preset} bad speed");
            assert!(sim.divergence.is_finite(), "{preset} bad divergence");
            assert!(sim.lyapunov.is_finite(), "{preset} bad lyapunov");

            let mut dl = DrawList::default();
            dl.clear(STAGE_BG);
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(dl.segments.len() >= 8 * 100, "{preset} emitted too few segments");
            assert!(dl.circles.len() >= 7 * 3, "{preset} missing head glow circles");
            for seg in dl.segments.chunks_exact(8) {
                assert!(seg[0].is_finite() && seg[1].is_finite() && seg[2].is_finite() && seg[3].is_finite());
                assert!(seg[7] >= 0.0 && seg[7] <= 1.0);
            }
            for c in dl.circles.chunks_exact(7) {
                assert!(c[0].is_finite() && c[1].is_finite() && c[2] > 0.0);
                assert!(c[6] >= 0.0 && c[6] <= 1.0);
            }
        }
    }

    #[test]
    fn lyapunov_estimate_is_positive_for_lorenz() {
        let mut sim = LorenzSim::new(800, 600, 1337);
        sim.set_param("auto_rotate", ParamValue::Bool(false));
        for _ in 0..5000 {
            sim.step(1.0 / 60.0);
        }
        let lyap = sim.lyapunov;
        assert!(lyap.is_finite(), "lyapunov not finite: {lyap}");
        assert!(lyap > 0.2 && lyap < 2.0, "unexpected Lorenz lyapunov: {lyap}");
        let metrics = sim.metrics();
        assert!(metrics.len() >= 4);
        let primary = sim.primary_metric().expect("primary metric present");
        assert!(primary.1.is_finite());
    }

    #[test]
    fn pointer_rotates_zooms_and_presets_apply() {
        let mut sim = LorenzSim::new(800, 600, 1337);
        sim.set_param("auto_rotate", ParamValue::Bool(false));
        let yaw0 = sim.yaw;
        let pitch0 = sim.pitch;
        sim.pointer(PointerKind::Down, 100.0, 100.0, 1);
        sim.pointer(PointerKind::Move, 150.0, 120.0, 1);
        sim.pointer(PointerKind::Up, 150.0, 120.0, 0);
        assert!(sim.yaw > yaw0);
        assert!(sim.pitch > pitch0);

        let zoom0 = sim.zoom;
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        let zoom_in = sim.zoom;
        assert!(zoom_in > zoom0);
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 1);
        assert!(sim.zoom < zoom_in);

        sim.apply_preset("rossler_spiral");
        assert_eq!(
            sim.param("attractor"),
            Some(ParamValue::Str("rossler".into()))
        );
        assert_eq!(sim.time, 0.0);
        assert_eq!(sim.step_count, 0);
        assert!(!sim.trail.is_empty());
    }
}
