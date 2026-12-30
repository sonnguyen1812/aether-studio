use std::collections::VecDeque;
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::Rng;

const SUBSTEPS: usize = 16;
const MAX_SECTION: usize = 360;
const STAGE_BG: [f32; 3] = [0.043, 0.055, 0.067];
const WALL_COL: [f32; 3] = [0.42, 0.56, 0.66];
const OBSTACLE_COL: [f32; 3] = [0.82, 0.36, 0.28];
const COPPER: [f32; 3] = [0.82, 0.541, 0.271];
const PARCHMENT: [f32; 3] = [0.945, 0.885, 0.760];
const CYAN: [f32; 3] = [0.435, 0.702, 0.784];
const SAGE: [f32; 3] = [0.498, 0.714, 0.522];
const TRAIL_TAIL: [f32; 3] = [0.19, 0.32, 0.44];
const BALL_R: f64 = 0.014;
const PAIR_EPS: f64 = 1.0e-5;

const TABLE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "sinai", label: "Sinai Square" },
    SelectOption { value: "stadium", label: "Bunimovich Stadium" },
    SelectOption { value: "circular", label: "Circular" },
    SelectOption { value: "mushroom", label: "Mushroom" },
    SelectOption { value: "triangle", label: "Sinai Triangular" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("table", "Table", "sinai", TABLE_OPTIONS),
    ParamSpec::range("ball_speed", "Ball Speed", 0.2, 4.0, 0.05, 1.2),
    ParamSpec::range("obstacle_radius", "Obstacle Radius", 0.05, 0.35, 0.01, 0.18),
    ParamSpec::range("trail_length", "Trail Length", 50.0, 1500.0, 50.0, 500.0),
    ParamSpec::toggle("show_pair", "Show Lyapunov Pair", true),
    ParamSpec::toggle("show_section", "Show Poincaré Section", true),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "sinai", name: "Sinai Billiard" },
    PresetSpec { id: "stadium", name: "Stadium (Bunimovich)" },
    PresetSpec { id: "circular", name: "Circular (Integrable)" },
    PresetSpec { id: "mushroom", name: "Mushroom" },
    PresetSpec { id: "lyapunov_pair", name: "Lyapunov Pair" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Table { Sinai, Stadium, Circular, Mushroom, Triangle }

impl Table {
    fn from_id(id: &str) -> Self {
        match id { "stadium" => Self::Stadium, "circular" => Self::Circular, "mushroom" => Self::Mushroom, "triangle" => Self::Triangle, _ => Self::Sinai }
    }
    fn id(self) -> &'static str {
        match self { Self::Sinai => "sinai", Self::Stadium => "stadium", Self::Circular => "circular", Self::Mushroom => "mushroom", Self::Triangle => "triangle" }
    }
    fn label(self) -> &'static str {
        match self { Self::Sinai => "Sinai Square", Self::Stadium => "Bunimovich Stadium", Self::Circular => "Circular", Self::Mushroom => "Mushroom", Self::Triangle => "Sinai Triangular" }
    }
}

fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub struct BilliardsSim {
    width: u32, height: u32, table: Table,
    ball_speed: f64, obstacle_radius: f64, trail_length: usize,
    show_pair: bool, show_section: bool, time_scale: f64, seed: u64,
    pos: [f64; 2], vel: [f64; 2], pos2: [f64; 2], vel2: [f64; 2],
    trail: VecDeque<[f32; 2]>, trail2: VecDeque<[f32; 2]>, section: VecDeque<[f32; 2]>,
    bounces: u64, wall_hits: u64, obs_hits: u64, time: f64,
    lyap_sum: f64, lyap_time: f64, lyapunov: f64, d_prev: f64, dragging: bool,
}

impl BilliardsSim {
    pub const META: SimMeta = SimMeta {
        id: "billiards", name: "Chaotic Billiards", category: "Chaos",
        description: "2D chaotic billiards across Sinai square, Bunimovich stadium, circular, mushroom, and Sinai triangular tables. Elastic reflections conserve speed while nearby trajectories diverge exponentially.",
        equation: "p(t+dt) = p + v dt,  v' = v − 2(v·n)n  (|v| conserved)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), table: Table::Sinai,
            ball_speed: 1.2, obstacle_radius: 0.18, trail_length: 500,
            show_pair: true, show_section: true, time_scale: 1.0,
            seed: if seed == 0 { 1337 } else { seed },
            pos: [0.2, 0.2], vel: [0.0, 0.0], pos2: [0.2, 0.2], vel2: [0.0, 0.0],
            trail: VecDeque::with_capacity(500), trail2: VecDeque::with_capacity(500),
            section: VecDeque::with_capacity(MAX_SECTION),
            bounces: 0, wall_hits: 0, obs_hits: 0, time: 0.0,
            lyap_sum: 0.0, lyap_time: 0.0, lyapunov: 0.0, d_prev: PAIR_EPS, dragging: false,
        };
        s.reset();
        s
    }

    fn obstacle_center(&self) -> Option<[f64; 2]> {
        match self.table { Table::Sinai => Some([0.0, 0.0]), Table::Triangle => Some([0.0, -0.12]), _ => None }
    }

    fn inside(&self, p: [f64; 2]) -> bool {
        let (x, y) = (p[0], p[1]);
        match self.table {
            Table::Sinai => x.abs() <= 0.85 - BALL_R && y.abs() <= 0.85 - BALL_R,
            Table::Triangle => y >= -0.62 + BALL_R && y <= 0.88 - BALL_R && x.abs() <= (0.88 - y) * 0.52 - BALL_R,
            Table::Stadium => {
                let r = 0.45 - BALL_R;
                y.abs() <= r && (x.abs() <= 0.55 || (x.abs() - 0.55).hypot(y) <= r)
            }
            Table::Circular => x.hypot(y) <= 0.9 - BALL_R,
            Table::Mushroom => {
                let (cap_r, stem_hw, cap_y) = (0.55 - BALL_R, 0.3 - BALL_R, 0.2);
                (x.hypot(y - cap_y) <= cap_r && (y >= cap_y || x.abs() <= stem_hw))
                    || (x.abs() <= stem_hw && y >= -0.78 + BALL_R && y <= cap_y)
            }
        }
    }

    fn resolve(&mut self, idx: usize, hit_obs: &mut bool, hit_wall: &mut bool, sec_s: &mut f64, sec_v: &mut f64) {
        let r = BALL_R;
        let mut p = if idx == 0 { self.pos } else { self.pos2 };
        let mut v = if idx == 0 { self.vel } else { self.vel2 };
        let mut hit = false;
        if let Some(c) = self.obstacle_center() {
            let (dx, dy) = (p[0] - c[0], p[1] - c[1]);
            let d = dx.hypot(dy);
            if d < self.obstacle_radius + r && d > 1e-12 {
                let (nx, ny) = (dx / d, dy / d);
                p = [c[0] + nx * (self.obstacle_radius + r + 1e-6), c[1] + ny * (self.obstacle_radius + r + 1e-6)];
                let vn = v[0] * nx + v[1] * ny;
                if vn < 0.0 { v[0] -= 2.0 * vn * nx; v[1] -= 2.0 * vn * ny; }
                hit = true; *hit_obs = true;
                *sec_s = ((dy.atan2(dx) / std::f64::consts::TAU) + 0.5).clamp(0.0, 1.0);
            }
        }
        let reflect = |v: &mut [f64; 2], n: [f64; 2], outward: bool| {
            let vn = v[0] * n[0] + v[1] * n[1];
            if (outward && vn > 0.0) || (!outward && vn < 0.0) {
                v[0] -= 2.0 * vn * n[0]; v[1] -= 2.0 * vn * n[1];
            }
        };
        match self.table {
            Table::Sinai => {
                let lim = 0.85 - r;
                if p[0] < -lim { p[0] = -lim; reflect(&mut v, [-1.0, 0.0], false); hit = true; *sec_s = 0.1; }
                if p[0] > lim { p[0] = lim; reflect(&mut v, [1.0, 0.0], false); hit = true; *sec_s = 0.35; }
                if p[1] < -lim { p[1] = -lim; reflect(&mut v, [0.0, -1.0], false); hit = true; *sec_s = 0.6; }
                if p[1] > lim { p[1] = lim; reflect(&mut v, [0.0, 1.0], false); hit = true; *sec_s = 0.85; }
            }
            Table::Triangle => {
                let bottom = -0.62 + r;
                if p[1] < bottom { p[1] = bottom; reflect(&mut v, [0.0, -1.0], false); hit = true; *sec_s = 0.1; }
                let nlen = 0.52_f64.hypot(1.0);
                for side in [-1.0_f64, 1.0_f64] {
                    let lim = (0.88 - p[1]) * 0.52 - r;
                    if side * p[0] > lim {
                        let n = [side * 0.52 / nlen, 1.0 / nlen];
                        p[0] -= side * (side * p[0] - lim);
                        reflect(&mut v, n, true);
                        hit = true; *sec_s = if side < 0.0 { 0.35 } else { 0.75 };
                    }
                }
            }
            Table::Stadium => {
                let cap_r = 0.45 - r;
                if p[0].abs() <= 0.55 {
                    if p[1] < -cap_r { p[1] = -cap_r; reflect(&mut v, [0.0, -1.0], false); hit = true; *sec_s = 0.25; }
                    if p[1] > cap_r { p[1] = cap_r; reflect(&mut v, [0.0, 1.0], false); hit = true; *sec_s = 0.75; }
                } else {
                    let sx = p[0].signum();
                    let (dx, dy) = (p[0] - sx * 0.55, p[1]);
                    let d = dx.hypot(dy);
                    if d > cap_r && d > 1e-12 {
                        let (nx, ny) = (dx / d, dy / d);
                        p = [sx * 0.55 + nx * cap_r, ny * cap_r];
                        reflect(&mut v, [nx, ny], true);
                        hit = true; *sec_s = if sx > 0.0 { 0.5 } else { 0.0 };
                    }
                }
            }
            Table::Circular => {
                let rad = 0.9 - r;
                let d = p[0].hypot(p[1]);
                if d > rad && d > 1e-12 {
                    let (nx, ny) = (p[0] / d, p[1] / d);
                    p = [nx * rad, ny * rad];
                    reflect(&mut v, [nx, ny], true);
                    hit = true;
                    *sec_s = ((p[1].atan2(p[0]) / std::f64::consts::TAU) + 0.5).clamp(0.0, 1.0);
                }
            }
            Table::Mushroom => {
                let (cap_r, stem_hw, cap_y) = (0.55 - r, 0.3 - r, 0.2);
                if p[1] < -0.78 + r { p[1] = -0.78 + r; reflect(&mut v, [0.0, -1.0], false); hit = true; *sec_s = 0.15; }
                if p[1] < cap_y {
                    if p[0] < -stem_hw { p[0] = -stem_hw; reflect(&mut v, [-1.0, 0.0], false); hit = true; *sec_s = 0.4; }
                    if p[0] > stem_hw { p[0] = stem_hw; reflect(&mut v, [1.0, 0.0], false); hit = true; *sec_s = 0.6; }
                }
                let (dx, dy) = (p[0], p[1] - cap_y);
                let d = dx.hypot(dy);
                if d > cap_r && d > 1e-12 && (p[1] >= cap_y || p[0].abs() > stem_hw) {
                    let (nx, ny) = (dx / d, dy / d);
                    p = [nx * cap_r, cap_y + ny * cap_r];
                    reflect(&mut v, [nx, ny], true);
                    hit = true; *sec_s = 0.85;
                }
            }
        }
        if hit {
            if idx == 0 {
                self.bounces += 1;
                if *hit_obs { self.obs_hits += 1; } else if *hit_wall { self.wall_hits += 1; }
                if self.show_section {
                    let speed = v[0].hypot(v[1]).max(1e-12);
                    if self.section.len() >= MAX_SECTION { self.section.pop_front(); }
                    self.section.push_back([*sec_s as f32, (0.5 + 0.5 * (*sec_v / speed).clamp(-1.0, 1.0)) as f32]);
                }
            }
        }
        if idx == 0 { self.pos = p; self.vel = v; } else { self.pos2 = p; self.vel2 = v; }
    }

    fn push_trail(&mut self) {
        while self.trail.len() >= self.trail_length { self.trail.pop_front(); }
        self.trail.push_back([self.pos[0] as f32, self.pos[1] as f32]);
        if self.show_pair {
            while self.trail2.len() >= self.trail_length { self.trail2.pop_front(); }
            self.trail2.push_back([self.pos2[0] as f32, self.pos2[1] as f32]);
        }
    }

    fn map_xy(&self, p: [f32; 2], w: f32, h: f32) -> (f32, f32) {
        let s = w.min(h) * 0.42;
        (w * 0.5 + p[0] * s, h * 0.5 - p[1] * s)
    }

    fn unmap_xy(&self, sx: f32, sy: f32, w: f32, h: f32) -> [f64; 2] {
        let s = w.min(h) * 0.42;
        [((sx - w * 0.5) / s) as f64, -((sy - h * 0.5) / s) as f64]
    }
}

impl Simulation for BilliardsSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }

    fn reset(&mut self) {
        let mut rng = Rng::new(self.seed);
        let ang = rng.range(0.0, std::f64::consts::TAU);
        let (vx, vy) = (ang.cos() * self.ball_speed, ang.sin() * self.ball_speed);
        self.vel = [vx, vy];
        let (c, s) = (1e-5_f64.cos(), 1e-5_f64.sin());
        self.vel2 = [(vx * c - vy * s), (vx * s + vy * c)];
        let mut start = [0.45, 0.45];
        for _ in 0..64 {
            let cand = [rng.range(-0.6, 0.6), rng.range(-0.6, 0.6)];
            if self.inside(cand) { start = cand; break; }
        }
        self.pos = start;
        let p2 = [start[0] + PAIR_EPS, start[1] + PAIR_EPS * 0.5];
        self.pos2 = if self.inside(p2) { p2 } else { start };
        self.trail.clear(); self.trail2.clear(); self.section.clear();
        self.bounces = 0; self.wall_hits = 0; self.obs_hits = 0; self.time = 0.0;
        self.lyap_sum = 0.0; self.lyap_time = 0.0; self.lyapunov = 0.0;
        self.d_prev = PAIR_EPS; self.dragging = false;
        self.push_trail();
    }

    fn step(&mut self, dt: f32) {
        let total = (dt as f64).clamp(1e-4, 0.05) * self.time_scale;
        let h = total / SUBSTEPS as f64;
        for _ in 0..SUBSTEPS {
            let mut hit_obs = false; let mut hit_wall = false;
            let mut sec_s = 0.0; let mut sec_v = 0.0;
            self.pos[0] += self.vel[0] * h; self.pos[1] += self.vel[1] * h;
            let v1 = self.vel;
            self.resolve(0, &mut hit_obs, &mut hit_wall, &mut sec_s, &mut sec_v);
            let _ = v1;
            if self.show_pair {
                self.pos2[0] += self.vel2[0] * h; self.pos2[1] += self.vel2[1] * h;
                let mut a = false; let mut b = false; let mut ss = 0.0; let mut sv = 0.0;
                self.resolve(1, &mut a, &mut b, &mut ss, &mut sv);
            }
        }
        self.push_trail();
        self.time += total;
        if self.show_pair {
            let (dx, dy) = (self.pos2[0] - self.pos[0], self.pos2[1] - self.pos[1]);
            let d = dx.hypot(dy);
            if d > 1e-12 && self.d_prev > 1e-12 {
                self.lyap_sum += (d / self.d_prev).ln();
                self.lyap_time += total;
            }
            if d > 0.05 {
                let k = PAIR_EPS / d;
                self.pos2 = [self.pos[0] + dx * k, self.pos[1] + dy * k];
                self.d_prev = PAIR_EPS;
            } else {
                self.d_prev = d.max(1e-12);
            }
            if self.lyap_time > 1e-6 {
                self.lyapunov = (self.lyap_sum / self.lyap_time).clamp(-50.0, 50.0);
            }
        }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "table" => if let Some(s) = value.as_str() {
                let t = Table::from_id(s);
                if t != self.table { self.table = t; self.reset(); }
            },
            "ball_speed" => if let Some(v) = value.as_f64() {
                self.ball_speed = v.clamp(0.2, 4.0);
                for vel in [&mut self.vel, &mut self.vel2] {
                    let sp = vel[0].hypot(vel[1]).max(1e-12);
                    vel[0] *= self.ball_speed / sp; vel[1] *= self.ball_speed / sp;
                }
            },
            "obstacle_radius" => if let Some(v) = value.as_f64() { self.obstacle_radius = v.clamp(0.05, 0.35); },
            "trail_length" => if let Some(v) = value.as_i64() {
                self.trail_length = v.clamp(50, 1500) as usize;
                while self.trail.len() > self.trail_length { self.trail.pop_front(); }
                while self.trail2.len() > self.trail_length { self.trail2.pop_front(); }
            },
            "show_pair" => if let Some(v) = value.as_bool() { self.show_pair = v; if v { self.trail2.clear(); } },
            "show_section" => if let Some(v) = value.as_bool() { self.show_section = v; },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 4.0); },
            "seed" => if let Some(v) = value.as_i64() {
                let s = v.clamp(1, 9999) as u64;
                if s != self.seed { self.seed = s; self.reset(); }
            },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "table" => ParamValue::Str(self.table.id().to_string()),
            "ball_speed" => ParamValue::Float(self.ball_speed),
            "obstacle_radius" => ParamValue::Float(self.obstacle_radius),
            "trail_length" => ParamValue::Int(self.trail_length as i64),
            "show_pair" => ParamValue::Bool(self.show_pair),
            "show_section" => ParamValue::Bool(self.show_section),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "stadium" => { self.table = Table::Stadium; self.ball_speed = 1.3; self.show_pair = true; }
            "circular" => { self.table = Table::Circular; self.ball_speed = 1.1; self.show_pair = true; }
            "mushroom" => { self.table = Table::Mushroom; self.ball_speed = 1.2; self.show_pair = true; }
            "lyapunov_pair" => { self.table = Table::Sinai; self.ball_speed = 1.4; self.show_pair = true; self.show_section = true; }
            _ => { self.table = Table::Sinai; self.ball_speed = 1.2; self.obstacle_radius = 0.18; self.show_pair = true; }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let (w, h) = (self.width as f32, self.height as f32);
        let world = self.unmap_xy(x, y, w, h);
        match kind {
            PointerKind::Down => {
                self.dragging = true;
                if self.inside(world) {
                    self.pos = world;
                    self.pos2 = if self.inside([world[0] + PAIR_EPS, world[1]]) { [world[0] + PAIR_EPS, world[1]] } else { world };
                    self.trail.clear(); self.trail2.clear();
                    self.d_prev = PAIR_EPS; self.lyap_sum = 0.0; self.lyap_time = 0.0; self.lyapunov = 0.0;
                }
            }
            PointerKind::Move => if self.dragging {
                let (dx, dy) = (world[0] - self.pos[0], world[1] - self.pos[1]);
                let d = dx.hypot(dy).max(1e-6);
                self.vel = [dx / d * self.ball_speed, dy / d * self.ball_speed];
                let (c, s) = (1e-5_f64.cos(), 1e-5_f64.sin());
                self.vel2 = [self.vel[0] * c - self.vel[1] * s, self.vel[0] * s + self.vel[1] * c];
            },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                self.ball_speed = (self.ball_speed * if buttons != 0 { 0.9 } else { 1.1 }).clamp(0.2, 4.0);
                for vel in [&mut self.vel, &mut self.vel2] {
                    let sp = vel[0].hypot(vel[1]).max(1e-12);
                    vel[0] *= self.ball_speed / sp; vel[1] *= self.ball_speed / sp;
                }
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let speed = self.vel[0].hypot(self.vel[1]);
        let sep = (self.pos2[0] - self.pos[0]).hypot(self.pos2[1] - self.pos[1]);
        vec![
            ("Table".into(), self.table.label().into()),
            ("Speed |v|".into(), format!("{:.3}", speed)),
            ("Bounces".into(), format!("{}", self.bounces)),
            ("Wall Hits".into(), format!("{} / {}", self.wall_hits, self.obs_hits)),
            ("Divergence".into(), format!("{:.3e}", sep)),
            ("Lyapunov λ".into(), format!("{:+.3}", self.lyapunov)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Lyapunov λ".into(), self.lyapunov)) }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        dl.background = STAGE_BG;
        let w = if width > 0 { width } else { self.width } as f32;
        let h = if height > 0 { height } else { self.height } as f32;
        let map = |p: [f32; 2]| self.map_xy(p, w, h);
        match self.table {
            Table::Sinai => {
                let a = map([-0.85, 0.85]); let b = map([0.85, -0.85]);
                dl.line(a.0, a.1, b.0, a.1, WALL_COL, 0.85);
                dl.line(b.0, a.1, b.0, b.1, WALL_COL, 0.85);
                dl.line(b.0, b.1, a.0, b.1, WALL_COL, 0.85);
                dl.line(a.0, b.1, a.0, a.1, WALL_COL, 0.85);
            }
            Table::Triangle => {
                let v = [map([0.0, 0.88]), map([-0.88, -0.62]), map([0.88, -0.62])];
                for i in 0..3 { let (p, q) = (v[i], v[(i + 1) % 3]); dl.line(p.0, p.1, q.0, q.1, WALL_COL, 0.85); }
            }
            Table::Stadium => {
                let mut prev = map([-0.55, 0.45]);
                for i in 1..=24 {
                    let ang = std::f32::consts::FRAC_PI_2 - i as f32 / 24.0 * std::f32::consts::PI;
                    let cur = map([-0.55 + 0.45 * ang.cos(), 0.45 * ang.sin()]);
                    dl.line(prev.0, prev.1, cur.0, cur.1, WALL_COL, 0.85); prev = cur;
                }
                let tr = map([0.55, -0.45]); dl.line(prev.0, prev.1, tr.0, tr.1, WALL_COL, 0.85); prev = tr;
                for i in 1..=24 {
                    let ang = -std::f32::consts::FRAC_PI_2 - i as f32 / 24.0 * std::f32::consts::PI;
                    let cur = map([0.55 + 0.45 * ang.cos(), 0.45 * ang.sin()]);
                    dl.line(prev.0, prev.1, cur.0, cur.1, WALL_COL, 0.85); prev = cur;
                }
                let tl = map([-0.55, 0.45]); dl.line(prev.0, prev.1, tl.0, tl.1, WALL_COL, 0.85);
            }
            Table::Circular => {
                let mut prev = map([0.9, 0.0]);
                for i in 1..=48 {
                    let ang = i as f32 / 48.0 * std::f32::consts::TAU;
                    let cur = map([0.9 * ang.cos(), 0.9 * ang.sin()]);
                    dl.line(prev.0, prev.1, cur.0, cur.1, WALL_COL, 0.85); prev = cur;
                }
            }
            Table::Mushroom => {
                let (hw, cy, cr) = (0.3_f32, 0.2_f32, 0.55_f32);
                let (bl, br, tl, tr) = (map([-hw, -0.78]), map([hw, -0.78]), map([-hw, cy]), map([hw, cy]));
                dl.line(bl.0, bl.1, br.0, br.1, WALL_COL, 0.85);
                dl.line(bl.0, bl.1, tl.0, tl.1, WALL_COL, 0.85);
                dl.line(br.0, br.1, tr.0, tr.1, WALL_COL, 0.85);
                let mut prev = map([cr, cy]);
                for i in 1..=36 {
                    let ang = i as f32 / 36.0 * std::f32::consts::PI;
                    let cur = map([cr * ang.cos(), cy + cr * ang.sin()]);
                    dl.line(prev.0, prev.1, cur.0, cur.1, WALL_COL, 0.85); prev = cur;
                }
                let a0 = (hw / cr).acos();
                prev = tr;
                for i in 0..=12 {
                    let ang = (std::f32::consts::PI - a0) + a0 * i as f32 / 12.0;
                    let cur = map([cr * ang.cos(), cy + cr * ang.sin()]);
                    dl.line(prev.0, prev.1, cur.0, cur.1, WALL_COL, 0.85); prev = cur;
                }
                dl.line(prev.0, prev.1, tl.0, tl.1, WALL_COL, 0.85);
            }
        }
        if let Some(c) = self.obstacle_center() {
            let sc = map([c[0] as f32, c[1] as f32]);
            let rad = self.obstacle_radius as f32 * w.min(h) * 0.42;
            dl.circle(sc.0, sc.1, rad, OBSTACLE_COL, 0.85);
            dl.circle(sc.0, sc.1, rad * 1.12, OBSTACLE_COL, 0.18);
        }
        for (trail, tail, head) in [(&self.trail, TRAIL_TAIL, PARCHMENT), (&self.trail2, [0.16, 0.30, 0.34], CYAN)] {
            if trail.is_empty() || (std::ptr::eq(trail, &self.trail2) && !self.show_pair) { continue; }
            let n = trail.len();
            for i in 1..n {
                let (a, b) = (map(trail[i - 1]), map(trail[i]));
                let t = i as f32 / (n - 1) as f32;
                dl.line(a.0, a.1, b.0, b.1, lerp_rgb(tail, head, t), 0.15 + 0.75 * t);
            }
        }
        let p1 = map([self.pos[0] as f32, self.pos[1] as f32]);
        dl.circle(p1.0, p1.1, 9.0, COPPER, 0.16);
        dl.circle(p1.0, p1.1, 5.0, PARCHMENT, 0.95);
        if self.show_pair {
            let p2 = map([self.pos2[0] as f32, self.pos2[1] as f32]);
            dl.circle(p2.0, p2.1, 7.0, CYAN, 0.16);
            dl.circle(p2.0, p2.1, 4.0, CYAN, 0.90);
        }
        if self.show_section && !self.section.is_empty() {
            let bsize = 120.0_f32.min(w * 0.22);
            let (x0, y0) = (w - bsize - 16.0, h - bsize - 16.0);
            dl.line(x0, y0, x0 + bsize, y0, WALL_COL, 0.45);
            dl.line(x0, y0 + bsize, x0 + bsize, y0 + bsize, WALL_COL, 0.45);
            dl.line(x0, y0, x0, y0 + bsize, WALL_COL, 0.45);
            dl.line(x0 + bsize, y0, x0 + bsize, y0 + bsize, WALL_COL, 0.45);
            for pt in &self.section {
                let sx = x0 + pt[0].clamp(0.0, 1.0) * bsize;
                let sy = y0 + (1.0 - pt[1].clamp(0.0, 1.0)) * bsize;
                dl.line(sx, sy, sx + 1.5, sy + 1.5, SAGE, 0.85);
                dl.circle(sx, sy, 1.6, SAGE, 0.85);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_is_conserved() {
        let mut sim = BilliardsSim::new(800, 600, 1337);
        for _ in 0..300 { sim.step(1.0 / 60.0); }
        let speed = sim.vel[0].hypot(sim.vel[1]);
        assert!((speed - sim.ball_speed).abs() < 1e-6, "speed drifted: {speed}");
        assert!(sim.bounces > 0);
    }

    #[test]
    fn ball_stays_inside_all_tables() {
        for preset in ["sinai", "stadium", "circular", "mushroom"] {
            let mut sim = BilliardsSim::new(800, 600, 1337);
            sim.apply_preset(preset);
            for _ in 0..180 { sim.step(1.0 / 60.0); }
            assert!(sim.inside(sim.pos), "{preset}: escaped to {:?}", sim.pos);
            if let Some(c) = sim.obstacle_center() {
                let d = (sim.pos[0] - c[0]).hypot(sim.pos[1] - c[1]);
                assert!(d >= sim.obstacle_radius + BALL_R - 1e-4, "{preset}: inside obstacle");
            }
        }
        let mut tri = BilliardsSim::new(800, 600, 7);
        tri.set_param("table", ParamValue::Str("triangle".into()));
        for _ in 0..180 { tri.step(1.0 / 60.0); }
        assert!(tri.inside(tri.pos), "triangle escaped: {:?}", tri.pos);
    }

    #[test]
    fn chaotic_table_diverges_more_than_circular() {
        let mut sinai = BilliardsSim::new(800, 600, 1337);
        let mut circ = BilliardsSim::new(800, 600, 1337);
        circ.apply_preset("circular");
        let mut max_d = 0.0_f64;
        for _ in 0..600 {
            sinai.step(1.0 / 60.0);
            circ.step(1.0 / 60.0);
            let d = (sinai.pos2[0] - sinai.pos[0]).hypot(sinai.pos2[1] - sinai.pos[1]);
            if d > max_d { max_d = d; }
        }
        assert!(max_d > 1e-5, "sinai did not diverge: max_d={max_d}");
        assert!(sinai.lyapunov > circ.lyapunov - 1e-6, "sinai lyapunov {} vs circular {}", sinai.lyapunov, circ.lyapunov);
    }

    #[test]
    fn render_emits_segments_and_presets_work() {
        for preset in ["sinai", "stadium", "circular", "mushroom", "lyapunov_pair"] {
            let mut sim = BilliardsSim::new(800, 600, 42);
            sim.apply_preset(preset);
            for _ in 0..60 { sim.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            dl.clear(STAGE_BG);
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(dl.segments.len() >= 8 * 20, "{preset}: too few segments");
            assert!(!dl.circles.is_empty(), "{preset}: missing circles");
            for seg in dl.segments.chunks_exact(8) {
                assert!(seg[0].is_finite() && seg[1].is_finite() && seg[2].is_finite() && seg[3].is_finite());
                assert!(seg[7] >= 0.0 && seg[7] <= 1.0);
            }
            assert!(!sim.metrics().is_empty());
        }
    }
}

