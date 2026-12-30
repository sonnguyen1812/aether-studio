use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;

const STAR_COLORS: [[f32; 3]; 6] = [
    [0.43, 0.72, 0.82],
    [0.83, 0.62, 0.38],
    [0.93, 0.86, 0.72],
    [0.62, 0.76, 0.58],
    [0.85, 0.52, 0.42],
    [0.95, 0.78, 0.42],
];

const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "galaxy_collision", label: "Galaxy Collision" },
    SelectOption { value: "solar_system", label: "Solar System" },
    SelectOption { value: "figure_eight", label: "Figure-8 Three-Body" },
    SelectOption { value: "binary_planets", label: "Binary Star Disk" },
    SelectOption { value: "cluster", label: "Cluster Collapse" },
    SelectOption { value: "plummer_cluster", label: "Plummer Cluster" },
    SelectOption { value: "galactic_merger", label: "Galactic Merger" },
    SelectOption { value: "three_body_chaos", label: "Three-Body Chaos" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Scenario", "galaxy_collision", PRESET_OPTIONS),
    ParamSpec::range("count", "Bodies", 3.0, 600.0, 1.0, 260.0),
    ParamSpec::range("gravity", "Gravity G", 0.1, 5.0, 0.05, 1.0),
    ParamSpec::range("softening", "Softening ε", 0.01, 2.0, 0.01, 0.25),
    ParamSpec::range("theta", "Barnes-Hut θ", 0.1, 1.2, 0.05, 0.55),
    ParamSpec::range("dt", "Time Step", 0.001, 0.04, 0.001, 0.008),
    ParamSpec::range("time_scale", "Speed", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 160.0, 5.0, 45.0),
    ParamSpec::toggle("show_vectors", "Velocity Vectors", false),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::range("zoom", "Zoom", 0.4, 3.0, 0.05, 1.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "galaxy_collision", name: "Galaxy Collision" },
    PresetSpec { id: "solar_system", name: "Solar System" },
    PresetSpec { id: "figure_eight", name: "Figure-8 Choreography" },
    PresetSpec { id: "binary_planets", name: "Binary Star Disk" },
    PresetSpec { id: "cluster", name: "Cluster Collapse" },
    PresetSpec { id: "plummer_cluster", name: "Plummer Cluster" },
    PresetSpec { id: "galactic_merger", name: "Galactic Merger" },
    PresetSpec { id: "three_body_chaos", name: "Three-Body Chaos" },
];

struct Body {
    mass: f64,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    ax: f64,
    ay: f64,
    radius: f32,
    color: usize,
    trail: Vec<(f32, f32)>,
}

const NO_CHILD: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct QuadNode {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    mass: f64,
    cx: f64,
    cy: f64,
    body: Option<usize>,
    first_child: u32,
}

impl QuadNode {
    fn leaf(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            x,
            y,
            w,
            h,
            mass: 0.0,
            cx: 0.0,
            cy: 0.0,
            body: None,
            first_child: NO_CHILD,
        }
    }
}

struct QuadTree {
    nodes: Vec<QuadNode>,
    stack: Vec<usize>,
}

impl QuadTree {
    fn new() -> Self {
        Self {
            nodes: Vec::with_capacity(1024),
            stack: Vec::with_capacity(128),
        }
    }

    fn build(&mut self, bodies: &[Body]) {
        self.nodes.clear();
        if bodies.is_empty() {
            return;
        }
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for b in bodies {
            min_x = min_x.min(b.x);
            max_x = max_x.max(b.x);
            min_y = min_y.min(b.y);
            max_y = max_y.max(b.y);
        }
        let span = (max_x - min_x).max(max_y - min_y).max(1.0) * 1.05;
        let cx = (min_x + max_x) * 0.5;
        let cy = (min_y + max_y) * 0.5;
        self.nodes.push(QuadNode::leaf(cx - span * 0.5, cy - span * 0.5, span, span));
        for i in 0..bodies.len() {
            self.insert_one(bodies, i, 0, 0);
        }
        self.compute_mass(bodies);
    }

    fn insert_one(&mut self, bodies: &[Body], idx: usize, mut node_idx: usize, mut depth: usize) {
        loop {
            let node = self.nodes[node_idx];
            if node.first_child == NO_CHILD {
                match node.body {
                    None => {
                        self.nodes[node_idx].body = Some(idx);
                        return;
                    }
                    Some(existing) if existing == idx => return,
                    Some(existing) => {
                        if depth >= 28 || node.w < 1e-9 {
                            return;
                        }
                        let hw = node.w * 0.5;
                        let hh = node.h * 0.5;
                        let base = self.nodes.len();
                        self.nodes.push(QuadNode::leaf(node.x, node.y, hw, hh));
                        self.nodes.push(QuadNode::leaf(node.x + hw, node.y, hw, hh));
                        self.nodes.push(QuadNode::leaf(node.x, node.y + hh, hw, hh));
                        self.nodes.push(QuadNode::leaf(node.x + hw, node.y + hh, hw, hh));
                        self.nodes[node_idx].body = None;
                        self.nodes[node_idx].first_child = base as u32;
                        let slot = |b: &Body| -> usize {
                            let right = if b.x >= node.x + hw { 1 } else { 0 };
                            let bottom = if b.y >= node.y + hh { 2 } else { 0 };
                            (bottom + right) as usize
                        };
                        let se = slot(&bodies[existing]);
                        let si = slot(&bodies[idx]);
                        self.insert_one(bodies, existing, base + se, depth + 1);
                        self.insert_one(bodies, idx, base + si, depth + 1);
                        return;
                    }
                }
            } else {
                let hw = node.w * 0.5;
                let hh = node.h * 0.5;
                let right = if bodies[idx].x >= node.x + hw { 1 } else { 0 };
                let bottom = if bodies[idx].y >= node.y + hh { 2 } else { 0 };
                node_idx = node.first_child as usize + (bottom + right) as usize;
                depth += 1;
            }
        }
    }

    fn compute_mass(&mut self, bodies: &[Body]) {
        for i in (0..self.nodes.len()).rev() {
            let node = self.nodes[i];
            if node.first_child == NO_CHILD {
                if let Some(bi) = node.body {
                    let b = &bodies[bi];
                    self.nodes[i].mass = b.mass;
                    self.nodes[i].cx = b.x;
                    self.nodes[i].cy = b.y;
                } else {
                    self.nodes[i].mass = 0.0;
                    self.nodes[i].cx = 0.0;
                    self.nodes[i].cy = 0.0;
                }
            } else {
                let fc = node.first_child as usize;
                let mut m = 0.0;
                let mut mx = 0.0;
                let mut my = 0.0;
                for c in fc..fc + 4 {
                    let ch = self.nodes[c];
                    if ch.mass > 0.0 {
                        m += ch.mass;
                        mx += ch.mass * ch.cx;
                        my += ch.mass * ch.cy;
                    }
                }
                self.nodes[i].mass = m;
                self.nodes[i].cx = if m > 0.0 { mx / m } else { 0.0 };
                self.nodes[i].cy = if m > 0.0 { my / m } else { 0.0 };
            }
        }
    }

    fn accumulate_force(
        &mut self,
        bodies: &[Body],
        idx: usize,
        g: f64,
        eps2: f64,
        theta2: f64,
    ) -> (f64, f64) {
        let bx = bodies[idx].x;
        let by = bodies[idx].y;
        let mut ax = 0.0;
        let mut ay = 0.0;
        self.stack.clear();
        self.stack.push(0);
        while let Some(ni) = self.stack.pop() {
            let node = self.nodes[ni];
            if node.mass <= 0.0 {
                continue;
            }
            if let Some(bi) = node.body {
                if bi == idx {
                    continue;
                }
                let b = &bodies[bi];
                let dx = b.x - bx;
                let dy = b.y - by;
                let r2 = dx * dx + dy * dy + eps2;
                let inv_r = 1.0 / r2.sqrt();
                let inv_r3 = inv_r * inv_r * inv_r;
                let f = g * b.mass * inv_r3;
                ax += dx * f;
                ay += dy * f;
                continue;
            }
            let dx = node.cx - bx;
            let dy = node.cy - by;
            let r2 = dx * dx + dy * dy;
            if node.w * node.w < theta2 * r2 {
                let r2s = r2 + eps2;
                let inv_r = 1.0 / r2s.sqrt();
                let inv_r3 = inv_r * inv_r * inv_r;
                let f = g * node.mass * inv_r3;
                ax += dx * f;
                ay += dy * f;
                continue;
            }
            if node.first_child != NO_CHILD {
                let fc = node.first_child as usize;
                self.stack.push(fc);
                self.stack.push(fc + 1);
                self.stack.push(fc + 2);
                self.stack.push(fc + 3);
            }
        }
        (ax, ay)
    }
}

pub struct NBodySim {
    width: u32,
    height: u32,
    seed: u64,
    preset: String,
    count: usize,
    gravity: f64,
    softening: f64,
    theta: f64,
    dt: f64,
    time_scale: f64,
    trail_length: usize,
    show_vectors: bool,
    cam_x: f32,
    cam_y: f32,
    cam_zoom: f32,
    dragging: bool,
    last_pointer: (f32, f32),
    quadtree: QuadTree,
    bodies: Vec<Body>,
    time: f64,
    step_count: u64,
    initial_energy: f64,
    kinetic: f64,
    potential: f64,
    total_energy: f64,
    drift_pct: f64,
    initial_com_x: f64,
    initial_com_y: f64,
    virial_ratio: f64,
    com_drift: f64,
    momentum_mag: f64,
}

impl NBodySim {
    pub const META: SimMeta = SimMeta {
        id: "nbody",
        name: "N-Body Gravity",
        category: "Gravity",
        description: "Barnes-Hut quadtree gravity integrated with a symplectic leapfrog step. Watch galaxies collide, figure-8 choreographies hold their shape, and planetary systems conserve energy.",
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
            preset: "galaxy_collision".into(),
            count: 260,
            gravity: 1.0,
            softening: 0.25,
            theta: 0.55,
            dt: 0.008,
            time_scale: 1.0,
            trail_length: 45,
            show_vectors: false,
            cam_x: 0.0,
            cam_y: 0.0,
            cam_zoom: 1.0,
            dragging: false,
            last_pointer: (0.0, 0.0),
            quadtree: QuadTree::new(),
            bodies: Vec::new(),
            time: 0.0,
            step_count: 0,
            initial_energy: 0.0,
            kinetic: 0.0,
            potential: 0.0,
            total_energy: 0.0,
            drift_pct: 0.0,
            initial_com_x: 0.0,
            initial_com_y: 0.0,
            virial_ratio: 0.0,
            com_drift: 0.0,
            momentum_mag: 0.0,
        };
        sim.reset();
        sim
    }

    fn compute_accelerations(&mut self) {
        let n = self.bodies.len();
        for b in &mut self.bodies {
            b.ax = 0.0;
            b.ay = 0.0;
        }
        if n == 0 {
            return;
        }
        if n <= 32 {
            for i in 0..n {
                for j in (i + 1)..n {
                    let dx = self.bodies[j].x - self.bodies[i].x;
                    let dy = self.bodies[j].y - self.bodies[i].y;
                    let r2 = dx * dx + dy * dy + self.softening * self.softening;
                    let inv_r = 1.0 / r2.sqrt();
                    let inv_r3 = inv_r * inv_r * inv_r;
                    let f = self.gravity * inv_r3;
                    let mi = self.bodies[i].mass;
                    let mj = self.bodies[j].mass;
                    self.bodies[i].ax += dx * mj * f;
                    self.bodies[i].ay += dy * mj * f;
                    self.bodies[j].ax -= dx * mi * f;
                    self.bodies[j].ay -= dy * mi * f;
                }
            }
            return;
        }
        self.quadtree.build(&self.bodies);
        let eps2 = self.softening * self.softening;
        let theta2 = self.theta * self.theta;
        for i in 0..n {
            let (ax, ay) = self.quadtree.accumulate_force(&self.bodies, i, self.gravity, eps2, theta2);
            self.bodies[i].ax = ax;
            self.bodies[i].ay = ay;
        }
    }

    pub fn compute_energy(&self) -> (f64, f64, f64) {
        let mut kinetic = 0.0;
        for b in &self.bodies {
            kinetic += 0.5 * b.mass * (b.vx * b.vx + b.vy * b.vy);
        }
        let mut potential = 0.0;
        let eps2 = self.softening * self.softening;
        for i in 0..self.bodies.len() {
            for j in (i + 1)..self.bodies.len() {
                let a = &self.bodies[i];
                let b = &self.bodies[j];
                let dx = b.x - a.x;
                let dy = b.y - a.y;
                potential -= (self.gravity * a.mass * b.mass) / (dx * dx + dy * dy + eps2).sqrt();
            }
        }
        (kinetic, potential, kinetic + potential)
    }

    fn update_diagnostics(&mut self) {
        let (k, p, t) = self.compute_energy();
        self.kinetic = k;
        self.potential = p;
        self.total_energy = t;
        self.drift_pct = if self.initial_energy.abs() > 1e-9 {
            (t - self.initial_energy) / self.initial_energy.abs() * 100.0
        } else {
            0.0
        };
        self.virial_ratio = if p.abs() > 1e-9 { 2.0 * k / p.abs() } else { 0.0 };
        let mut m_tot = 0.0;
        let mut cx = 0.0;
        let mut cy = 0.0;
        let mut px = 0.0;
        let mut py = 0.0;
        for b in &self.bodies {
            m_tot += b.mass;
            cx += b.mass * b.x;
            cy += b.mass * b.y;
            px += b.mass * b.vx;
            py += b.mass * b.vy;
        }
        if m_tot > 0.0 {
            cx /= m_tot;
            cy /= m_tot;
        }
        self.com_drift = (cx - self.initial_com_x).hypot(cy - self.initial_com_y);
        self.momentum_mag = px.hypot(py);
    }

    pub fn body_positions(&self) -> Vec<(f64, f64)> {
        self.bodies.iter().map(|b| (b.x, b.y)).collect()
    }
}

impl Simulation for NBodySim {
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
        self.bodies.clear();
        self.cam_x = 0.0;
        self.cam_y = 0.0;
        self.cam_zoom = 1.0;
        self.dragging = false;
        let mut rng = Rng::new(self.seed);
        match self.preset.as_str() {
            "figure_eight" => {
                let scale: f64 = 80.0;
                let v_scale = scale.sqrt();
                let mk = |x: f64, y: f64, vx: f64, vy: f64, color: usize| Body {
                    mass: 1.0,
                    x: x * scale,
                    y: y * scale,
                    vx: vx * v_scale,
                    vy: vy * v_scale,
                    ax: 0.0,
                    ay: 0.0,
                    radius: 6.0,
                    color,
                    trail: Vec::new(),
                };
                self.bodies.push(mk(-0.97000436, 0.24308753, 0.466203685, 0.43236573, 0));
                self.bodies.push(mk(0.97000436, -0.24308753, 0.466203685, 0.43236573, 1));
                self.bodies.push(mk(0.0, 0.0, -0.93240737, -0.86473146, 4));
            }
            "solar_system" => {
                let sun_mass = 2400.0;
                self.bodies.push(Body {
                    mass: sun_mass,
                    x: 0.0,
                    y: 0.0,
                    vx: 0.0,
                    vy: 0.0,
                    ax: 0.0,
                    ay: 0.0,
                    radius: 14.0,
                    color: 5,
                    trail: Vec::new(),
                });
                let planet_count = (self.count / 6).max(4);
                for i in 0..planet_count {
                    let r = 32.0 + i as f64 * 24.0 + rng.range(-5.0, 5.0);
                    let theta = rng.range(0.0, std::f64::consts::TAU);
                    let m = 1.0 + rng.range(0.0, 4.0);
                    let v = (self.gravity * sun_mass / r).sqrt();
                    self.bodies.push(Body {
                        mass: m,
                        x: theta.cos() * r,
                        y: theta.sin() * r,
                        vx: -theta.sin() * v,
                        vy: theta.cos() * v,
                        ax: 0.0,
                        ay: 0.0,
                        radius: 3.0 + (m + 1.0).log2() as f32 * 1.4,
                        color: i % 5,
                        trail: Vec::new(),
                    });
                }
                let extra = (self.count / 8).min(30);
                let planet_len = self.bodies.len();
                for i in 0..extra {
                    let pi = 1 + (rng.next_u64() as usize) % (planet_len - 1);
                    let (px, py, pvx, pvy, pm) = {
                        let p = &self.bodies[pi];
                        (p.x, p.y, p.vx, p.vy, p.mass)
                    };
                    let mr = 3.0 + rng.range(0.0, 4.0);
                    let ma = rng.range(0.0, std::f64::consts::TAU);
                    let mv = (self.gravity * pm / mr).sqrt() * 0.7;
                    self.bodies.push(Body {
                        mass: 0.05,
                        x: px + ma.cos() * mr,
                        y: py + ma.sin() * mr,
                        vx: pvx - ma.sin() * mv,
                        vy: pvy + ma.cos() * mv,
                        ax: 0.0,
                        ay: 0.0,
                        radius: 1.8,
                        color: (i + 3) % 6,
                        trail: Vec::new(),
                    });
                }
            }
            "binary_planets" => {
                let m1 = 900.0;
                let m2 = 700.0;
                let sep = 70.0;
                let omega = (self.gravity * (m1 + m2) / (sep * sep * sep)).sqrt();
                let r1 = sep * m2 / (m1 + m2);
                let r2 = sep * m1 / (m1 + m2);
                self.bodies.push(Body {
                    mass: m1,
                    x: -r1,
                    y: 0.0,
                    vx: 0.0,
                    vy: -omega * r1,
                    ax: 0.0,
                    ay: 0.0,
                    radius: 11.0,
                    color: 5,
                    trail: Vec::new(),
                });
                self.bodies.push(Body {
                    mass: m2,
                    x: r2,
                    y: 0.0,
                    vx: 0.0,
                    vy: omega * r2,
                    ax: 0.0,
                    ay: 0.0,
                    radius: 10.0,
                    color: 0,
                    trail: Vec::new(),
                });
                let disk_count = self.count.saturating_sub(2).max(10);
                for i in 0..disk_count {
                    let r = 120.0 + rng.next_f64() * 210.0;
                    let theta = rng.range(0.0, std::f64::consts::TAU);
                    let v = (self.gravity * (m1 + m2) / r).sqrt() * (0.96 + rng.next_f64() * 0.08);
                    self.bodies.push(Body {
                        mass: 0.15 + rng.next_f64() * 0.4,
                        x: theta.cos() * r,
                        y: theta.sin() * r,
                        vx: -theta.sin() * v,
                        vy: theta.cos() * v,
                        ax: 0.0,
                        ay: 0.0,
                        radius: 1.4 + rng.next_f32() * 1.4,
                        color: i % 6,
                        trail: Vec::new(),
                    });
                }
            }
            "cluster" => {
                let n = self.count.max(3);
                for i in 0..n {
                    let r = rng.next_f64().powf(0.6) * 230.0;
                    let theta = rng.range(0.0, std::f64::consts::TAU);
                    self.bodies.push(Body {
                        mass: 0.5 + rng.next_f64() * 2.5,
                        x: theta.cos() * r,
                        y: theta.sin() * r,
                        vx: rng.range(-6.0, 6.0),
                        vy: rng.range(-6.0, 6.0),
                        ax: 0.0,
                        ay: 0.0,
                        radius: 1.6 + rng.next_f32() * 2.4,
                        color: i % 6,
                        trail: Vec::new(),
                    });
                }
            }
            "plummer_cluster" => {
                let n = self.count.max(10);
                let a = 80.0;
                for i in 0..n {
                    let u = rng.next_f64().clamp(1e-4, 1.0 - 1e-4);
                    let r = (a / (u.powf(-2.0 / 3.0) - 1.0).sqrt()).min(360.0);
                    let theta = rng.range(0.0, std::f64::consts::TAU);
                    let m = 0.5 + rng.next_f64() * 2.0;
                    let vc = (self.gravity * (n as f64) * 0.15 / (r + 20.0)).sqrt() * 0.7;
                    let vr = rng.range(-0.3, 0.3) * vc;
                    self.bodies.push(Body {
                        mass: m,
                        x: theta.cos() * r,
                        y: theta.sin() * r,
                        vx: -theta.sin() * vc + theta.cos() * vr,
                        vy: theta.cos() * vc + theta.sin() * vr,
                        ax: 0.0,
                        ay: 0.0,
                        radius: 1.5 + rng.next_f32() * 2.0,
                        color: i % 6,
                        trail: Vec::new(),
                    });
                }
            }
            "galactic_merger" => {
                let total = self.count.max(20);
                let half = (total - 2) / 2;
                let make_disk = |bodies: &mut Vec<Body>, rng: &mut Rng, cx: f64, cy: f64, vx: f64, vy: f64, n: usize, core_mass: f64, dir: f64, offset: usize| {
                    bodies.push(Body {
                        mass: core_mass,
                        x: cx,
                        y: cy,
                        vx,
                        vy,
                        ax: 0.0,
                        ay: 0.0,
                        radius: 8.0,
                        color: 5,
                        trail: Vec::new(),
                    });
                    for i in 0..n {
                        let r = 18.0 + rng.next_f64().powf(0.7) * 110.0;
                        let a = rng.range(0.0, std::f64::consts::TAU);
                        let m = 0.2 + rng.next_f64() * 1.0;
                        let speed = (self.gravity * core_mass / r).sqrt() * dir;
                        bodies.push(Body {
                            mass: m,
                            x: cx + a.cos() * r,
                            y: cy + a.sin() * r,
                            vx: vx - a.sin() * speed,
                            vy: vy + a.cos() * speed,
                            ax: 0.0,
                            ay: 0.0,
                            radius: 1.4 + rng.next_f32() * 1.6,
                            color: (offset + i) % 6,
                            trail: Vec::new(),
                        });
                    }
                };
                let sep = 120.0;
                let v_orb = 9.0;
                make_disk(&mut self.bodies, &mut rng, -sep, -25.0, 4.0, v_orb, half, 420.0, 1.0, 0);
                make_disk(&mut self.bodies, &mut rng, sep, 25.0, -4.0, -v_orb, total - 2 - half, 380.0, -1.0, half);
            }
            "three_body_chaos" => {
                let masses = [120.0, 85.0, 55.0];
                let pos = [(-45.0, 10.0), (55.0, -20.0), (5.0, 65.0)];
                let vel = [(0.5, 0.4), (-0.6, -0.3), (-0.1636, -0.4091)];
                for i in 0..3 {
                    self.bodies.push(Body {
                        mass: masses[i],
                        x: pos[i].0,
                        y: pos[i].1,
                        vx: vel[i].0,
                        vy: vel[i].1,
                        ax: 0.0,
                        ay: 0.0,
                        radius: 7.0 + (masses[i] / 40.0) as f32,
                        color: i * 2,
                        trail: Vec::new(),
                    });
                }
            }
            _ => {
                let total = self.count.max(20);
                let star_count = total.saturating_sub(2);
                let half = star_count / 2;
                let make_disk = |bodies: &mut Vec<Body>, rng: &mut Rng, cx: f64, cy: f64, vx: f64, vy: f64, n: usize, radius: f64, dir: f64, offset: usize| {
                    let core_mass = 600.0;
                    bodies.push(Body {
                        mass: core_mass,
                        x: cx,
                        y: cy,
                        vx,
                        vy,
                        ax: 0.0,
                        ay: 0.0,
                        radius: 8.0,
                        color: 5,
                        trail: Vec::new(),
                    });
                    for i in 0..n {
                        let r = 15.0 + rng.next_f64().powf(0.75) * radius;
                        let a = rng.range(0.0, std::f64::consts::TAU);
                        let m = 0.2 + rng.next_f64() * 1.2;
                        let speed = (self.gravity * core_mass / r).sqrt() * dir;
                        let spread = 0.92 + rng.next_f64() * 0.14;
                        bodies.push(Body {
                            mass: m,
                            x: cx + a.cos() * r,
                            y: cy + a.sin() * r * 0.82,
                            vx: vx - a.sin() * speed * spread,
                            vy: vy + a.cos() * speed * spread,
                            ax: 0.0,
                            ay: 0.0,
                            radius: 1.3 + rng.next_f32() * 1.8,
                            color: (offset + i) % 6,
                            trail: Vec::new(),
                        });
                    }
                };
                make_disk(&mut self.bodies, &mut rng, -140.0, -35.0, 14.0, 5.0, half, 130.0, 1.0, 0);
                make_disk(&mut self.bodies, &mut rng, 140.0, 35.0, -14.0, -5.0, star_count - half, 130.0, -1.0, half);
                let mut mt = 0.0;
                let mut px = 0.0;
                let mut py = 0.0;
                for b in &self.bodies {
                    mt += b.mass;
                    px += b.mass * b.vx;
                    py += b.mass * b.vy;
                }
                for b in &mut self.bodies {
                    b.vx -= px / mt;
                    b.vy -= py / mt;
                }
            }
        }
        self.compute_accelerations();
        let (k, p, t) = self.compute_energy();
        self.initial_energy = t;
        self.kinetic = k;
        self.potential = p;
        self.total_energy = t;
        self.drift_pct = 0.0;
        let mut m_tot = 0.0;
        let mut cx = 0.0;
        let mut cy = 0.0;
        for b in &self.bodies {
            m_tot += b.mass;
            cx += b.mass * b.x;
            cy += b.mass * b.y;
        }
        if m_tot > 0.0 {
            cx /= m_tot;
            cy /= m_tot;
        }
        self.initial_com_x = cx;
        self.initial_com_y = cy;
        self.update_diagnostics();
    }

    fn step(&mut self, _dt: f32) {
        let dt = self.dt * self.time_scale;
        let half = 0.5 * dt;
        for b in &mut self.bodies {
            b.vx += b.ax * half;
            b.vy += b.ay * half;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
        }
        self.compute_accelerations();
        let trail_len = self.trail_length;
        for b in &mut self.bodies {
            b.vx += b.ax * half;
            b.vy += b.ay * half;
            if trail_len > 0 {
                b.trail.push((b.x as f32, b.y as f32));
                if b.trail.len() > trail_len {
                    b.trail.remove(0);
                }
            } else if !b.trail.is_empty() {
                b.trail.clear();
            }
        }
        self.time += dt;
        self.step_count += 1;
        if self.step_count % 6 == 0 {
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
                    self.count = v.clamp(3, 600) as usize;
                    self.reset();
                }
            }
            "gravity" => {
                if let Some(v) = value.as_f64() {
                    self.gravity = v.clamp(0.1, 5.0);
                }
            }
            "softening" => {
                if let Some(v) = value.as_f64() {
                    self.softening = v.clamp(0.01, 2.0);
                }
            }
            "theta" => {
                if let Some(v) = value.as_f64() {
                    self.theta = v.clamp(0.1, 1.2);
                }
            }
            "dt" => {
                if let Some(v) = value.as_f64() {
                    self.dt = v.clamp(0.001, 0.04);
                }
            }
            "time_scale" => {
                if let Some(v) = value.as_f64() {
                    self.time_scale = v.clamp(0.1, 4.0);
                }
            }
            "trail_length" => {
                if let Some(v) = value.as_i64() {
                    self.trail_length = v.clamp(0, 160) as usize;
                }
            }
            "show_vectors" => {
                if let Some(v) = value.as_bool() {
                    self.show_vectors = v;
                }
            }
            "seed" => {
                if let Some(v) = value.as_i64() {
                    self.seed = v.clamp(1, 9999) as u64;
                    self.reset();
                }
            }
            "zoom" => {
                if let Some(v) = value.as_f64() {
                    self.cam_zoom = (v as f32).clamp(0.4, 3.0);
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
            "theta" => ParamValue::Float(self.theta),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "trail_length" => ParamValue::Int(self.trail_length as i64),
            "show_vectors" => ParamValue::Bool(self.show_vectors),
            "seed" => ParamValue::Int(self.seed as i64),
            "zoom" => ParamValue::Float(self.cam_zoom as f64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "figure_eight" => {
                self.softening = 0.1;
                self.dt = 0.004;
                self.trail_length = 140;
            }
            "solar_system" => {
                self.count = 60;
                self.softening = 0.15;
                self.dt = 0.008;
                self.trail_length = 80;
            }
            "binary_planets" => {
                self.count = 180;
                self.softening = 0.2;
                self.dt = 0.008;
                self.trail_length = 40;
            }
            "cluster" => {
                self.count = 220;
                self.softening = 0.4;
                self.dt = 0.008;
                self.trail_length = 30;
            }
            "plummer_cluster" => {
                self.count = 240;
                self.softening = 0.3;
                self.dt = 0.008;
                self.trail_length = 35;
            }
            "galactic_merger" => {
                self.count = 240;
                self.softening = 0.25;
                self.dt = 0.008;
                self.trail_length = 45;
            }
            "three_body_chaos" => {
                self.count = 3;
                self.softening = 0.1;
                self.dt = 0.004;
                self.trail_length = 140;
            }
            _ => {
                self.count = 260;
                self.softening = 0.25;
                self.dt = 0.008;
                self.trail_length = 45;
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                if (buttons & 2) != 0 || buttons != 0 {
                    self.dragging = true;
                    self.last_pointer = (x, y);
                }
            }
            PointerKind::Move => {
                if self.dragging || (buttons & 2) != 0 {
                    if !self.dragging {
                        self.dragging = true;
                        self.last_pointer = (x, y);
                    } else {
                        let dx = x - self.last_pointer.0;
                        let dy = y - self.last_pointer.1;
                        self.cam_x += dx;
                        self.cam_y += dy;
                        self.last_pointer = (x, y);
                    }
                }
            }
            PointerKind::Up => {
                self.dragging = false;
            }
            PointerKind::Wheel => {
                let factor = if buttons != 0 { 0.9 } else { 1.1 };
                self.cam_zoom = (self.cam_zoom * factor).clamp(0.85, 3.0);
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Bodies".into(), format!("{}", self.bodies.len())),
            ("Kinetic E".into(), format!("{:.3e}", self.kinetic)),
            ("Potential E".into(), format!("{:.3e}", self.potential)),
            ("Total E".into(), format!("{:.3e}", self.total_energy)),
            ("Energy Drift".into(), format!("{:.3}%", self.drift_pct)),
            ("Virial Ratio".into(), format!("{:.3}", self.virial_ratio)),
            ("COM Drift".into(), format!("{:.4}", self.com_drift)),
            ("Momentum".into(), format!("{:.4}", self.momentum_mag)),
            ("Steps".into(), format!("{}", self.step_count)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Energy Drift %".into(), self.drift_pct))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let w = width as f32;
        let h = height as f32;
        let zoom = self.cam_zoom.clamp(0.4, 3.0);
        let scale = (w / 700.0).min(h / 520.0).max(0.3) * zoom;
        let cx = w * 0.5 + self.cam_x;
        let cy = h * 0.5 + self.cam_y;
        let tx = |x: f64| cx + x as f32 * scale;
        let ty = |y: f64| cy + y as f32 * scale;

        if self.trail_length > 0 {
            for b in &self.bodies {
                let col = STAR_COLORS[b.color % STAR_COLORS.len()];
                let len = b.trail.len();
                for i in 1..len {
                    let a = 0.06 + 0.22 * (i as f32 / len as f32);
                    let p0 = b.trail[i - 1];
                    let p1 = b.trail[i];
                    dl.line(tx(p0.0 as f64), ty(p0.1 as f64), tx(p1.0 as f64), ty(p1.1 as f64), col, a);
                }
            }
        }

        for b in &self.bodies {
            let col = STAR_COLORS[b.color % STAR_COLORS.len()];
            let sx = tx(b.x);
            let sy = ty(b.y);
            let r = (b.radius * (scale * 1.2).min(1.4)).max(1.2);
            dl.circle(sx, sy, r * 2.6, col, 0.16);
            dl.circle(sx, sy, r, col, 0.95);
            if self.show_vectors {
                dl.line(
                    sx,
                    sy,
                    sx + b.vx as f32 * scale * 0.18,
                    sy + b.vy as f32 * scale * 0.18,
                    [0.43, 0.72, 0.82],
                    0.6,
                );
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figure_eight_conserves_energy_and_stays_bounded() {
        let mut sim = NBodySim::new(800, 600, 1337);
        sim.apply_preset("figure_eight");
        assert_eq!(sim.bodies.len(), 3);
        let e0 = sim.total_energy;
        for _ in 0..600 {
            sim.step(1.0 / 60.0);
        }
        let (_, _, e1) = sim.compute_energy();
        let drift = ((e1 - e0) / e0).abs();
        assert!(drift < 0.02, "energy drift too high: {drift}");
        for b in &sim.bodies {
            assert!(b.x.hypot(b.y) < 200.0, "body escaped: {}, {}", b.x, b.y);
        }
    }

    #[test]
    fn solar_system_conserves_energy() {
        let mut sim = NBodySim::new(800, 600, 1337);
        sim.apply_preset("solar_system");
        let e0 = sim.total_energy;
        for _ in 0..100 {
            sim.step(1.0 / 60.0);
        }
        let (_, _, e1) = sim.compute_energy();
        let drift = ((e1 - e0) / e0).abs();
        assert!(drift < 0.05, "solar drift too high: {drift}");
    }

    #[test]
    fn galaxy_collision_matches_count_and_renders() {
        let mut sim = NBodySim::new(800, 600, 42);
        sim.set_param("count", ParamValue::Int(80));
        sim.apply_preset("galaxy_collision");
        sim.set_param("count", ParamValue::Int(80));
        assert_eq!(sim.bodies.len(), 80);
        sim.step(1.0 / 60.0);
        sim.step(1.0 / 60.0);
        let mut dl = DrawList::default();
        dl.clear([0.04, 0.05, 0.06]);
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.circles.is_empty());
        assert!(!dl.segments.is_empty());
    }

    #[test]
    fn arena_quadtree_matches_direct_sum() {
        let mut sim = NBodySim::new(800, 600, 1337);
        sim.apply_preset("cluster");
        sim.set_param("count", ParamValue::Int(64));
        assert_eq!(sim.bodies.len(), 64);
        sim.quadtree.build(&sim.bodies);
        let g = sim.gravity;
        let eps2 = sim.softening * sim.softening;
        let n = sim.bodies.len();
        for i in 0..n {
            let (ax, ay) = sim.quadtree.accumulate_force(&sim.bodies, i, g, eps2, 0.0);
            let (mut dax, mut day) = (0.0, 0.0);
            for j in 0..n {
                if i == j {
                    continue;
                }
                let dx = sim.bodies[j].x - sim.bodies[i].x;
                let dy = sim.bodies[j].y - sim.bodies[i].y;
                let r2 = dx * dx + dy * dy + eps2;
                let inv_r = 1.0 / r2.sqrt();
                let inv_r3 = inv_r * inv_r * inv_r;
                let f = g * sim.bodies[j].mass * inv_r3;
                dax += dx * f;
                day += dy * f;
            }
            let err = (ax - dax).hypot(ay - day);
            assert!(err < 1e-9, "body {i} force mismatch: {err}");
        }
    }

    #[test]
    fn camera_pointer_zoom_and_new_presets() {
        assert_eq!(PRESETS.len(), 8);
        assert_eq!(PRESET_OPTIONS.len(), 8);
        let mut sim = NBodySim::new(800, 600, 1337);
        for preset in ["plummer_cluster", "galactic_merger", "three_body_chaos"] {
            sim.apply_preset(preset);
            assert!(!sim.bodies.is_empty(), "preset {preset} produced no bodies");
            for _ in 0..12 {
                sim.step(1.0 / 60.0);
            }
            let mut dl = DrawList::default();
            dl.clear([0.04, 0.05, 0.06]);
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.circles.is_empty());
        }
        let keys: Vec<String> = sim.metrics().into_iter().map(|(k, _)| k).collect();
        assert!(keys.iter().any(|k| k == "Virial Ratio"));
        assert!(keys.iter().any(|k| k == "COM Drift"));
        assert!(keys.iter().any(|k| k == "Momentum"));

        sim.reset();
        assert_eq!(sim.cam_x, 0.0);
        assert_eq!(sim.cam_y, 0.0);
        assert_eq!(sim.cam_zoom, 1.0);
        sim.pointer(PointerKind::Down, 100.0, 100.0, 2);
        sim.pointer(PointerKind::Move, 130.0, 90.0, 2);
        assert!(sim.cam_x > 0.0);
        assert!(sim.cam_y < 0.0);
        sim.pointer(PointerKind::Up, 130.0, 90.0, 0);
        assert!(!sim.dragging);
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        assert!(sim.cam_zoom > 1.0);
        for _ in 0..40 {
            sim.pointer(PointerKind::Wheel, 0.0, 0.0, 1);
        }
        assert!((sim.cam_zoom - 0.85).abs() < 1e-5);
        sim.set_param("zoom", ParamValue::Float(1.5));
        assert_eq!(sim.param("zoom"), Some(ParamValue::Float(1.5)));
        sim.reset();
        assert_eq!(sim.cam_x, 0.0);
        assert_eq!(sim.cam_y, 0.0);
        assert_eq!(sim.cam_zoom, 1.0);
    }
}
