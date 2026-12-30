//! Physarum polycephalum slime mold — accurate four-mode model.
//! 1) foraging: Jones (2010) multi-agent PTS + food/repellent chemotaxis + vein reinforcement.
//! 2) maze: Tero–Nakagaki adaptive conductance network (Poiseuille + Kirchhoff + dD/dt = |Q|^g - mu D).
//! 3) streaming: peristaltic actomyosin oscillators, Kirchhoff pressure solve, Kuramoto phase coupling, shear-stress radius adaptation.
//! 4) memory: bitter-barrier habituation with spontaneous recovery + periodic dry-shock anticipation.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

pub const GW: usize = 160;
pub const GH: usize = 120;
pub const N_CELLS: usize = GW * GH;
const MW: usize = 48;
const MH: usize = 32;
const MN: usize = MW * MH;
const SW: usize = 16;
const SH: usize = 12;
const SN: usize = SW * SH;
const TAU: f64 = std::f64::consts::TAU;

const MODE_OPTS: &[SelectOption] = &[
    SelectOption { value: "foraging", label: "Foraging Network" },
    SelectOption { value: "maze", label: "Maze Solver (Tero)" },
    SelectOption { value: "streaming", label: "Shuttle Streaming" },
    SelectOption { value: "memory", label: "Memory & Habituation" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("behavior_mode", "Behavior Mode", "foraging", MODE_OPTS),
    ParamSpec::range("agents", "Agents", 500.0, 8000.0, 500.0, 3500.0),
    ParamSpec::range_unit("sensor_angle_deg", "Sensor Angle", 5.0, 90.0, 1.0, 22.5, "°"),
    ParamSpec::range_unit("sensor_offset", "Sensor Offset", 2.0, 30.0, 0.5, 9.0, "cells"),
    ParamSpec::range_unit("turn_angle_deg", "Turn Angle", 5.0, 90.0, 1.0, 45.0, "°"),
    ParamSpec::range("decay", "Trail Decay", 0.005, 0.15, 0.005, 0.04),
    ParamSpec::range("diffusion", "Trail Diffusion", 0.0, 1.0, 0.05, 0.35),
    ParamSpec::range("flow_gamma", "Flow Nonlinearity γ", 1.0, 2.5, 0.05, 1.8),
    ParamSpec::range("mortality", "Tube Mortality μ", 0.05, 1.0, 0.05, 0.35),
    ParamSpec::range("stimulus_period", "Stimulus Period", 10.0, 120.0, 5.0, 30.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "foraging_network", name: "Foraging Network" },
    PresetSpec { id: "chemotaxis", name: "Chemotaxis & Aversion" },
    PresetSpec { id: "maze", name: "Maze Shortest Path" },
    PresetSpec { id: "shuttle", name: "Shuttle Streaming" },
    PresetSpec { id: "habituation", name: "Habituation & Memory" },
];

#[derive(Clone, Copy, Default)]
struct Agent {
    x: f32,
    y: f32,
    angle: f32,
}

struct Maze {
    open: Vec<bool>,
    edges: Vec<(u16, u16)>,
    len: Vec<f32>,
    d: Vec<f32>,
    q: Vec<f32>,
    p: Vec<f32>,
    adj: Vec<Vec<(u16, u16)>>,
    src: usize,
    sink: usize,
    shortest: f64,
}

struct Stream {
    edges: Vec<(u16, u16)>,
    adj: Vec<Vec<(u16, u16)>>,
    r: Vec<f32>,
    q: Vec<f32>,
    phi: Vec<f32>,
    omega: Vec<f32>,
    p: Vec<f32>,
}

pub struct SlimeMoldSim {
    width: f32,
    height: f32,
    seed: u64,
    rng_state: u64,
    behavior_mode: String,
    preset: String,
    agents: Vec<Agent>,
    hab: Vec<f32>,
    trail: Vec<f32>,
    trail_next: Vec<f32>,
    food: Vec<f32>,
    repel: Vec<f32>,
    render_buf: Vec<f32>,
    agent_count: usize,
    sensor_angle_deg: f64,
    sensor_offset: f64,
    turn_angle_deg: f64,
    decay: f64,
    diffusion: f64,
    flow_gamma: f64,
    mortality: f64,
    stimulus_period: f64,
    time_scale: f64,
    steps: u64,
    maze: Maze,
    stream: Stream,
    trail_mass: f64,
    food_reached: f64,
    active_veins: f64,
    path_length: f64,
    mean_flow: f64,
    flow_reversal: f64,
    sync_order: f64,
    habituation: f64,
    anticipation: f64,
}

impl SlimeMoldSim {
    pub const META: SimMeta = SimMeta {
        id: "slime_mold",
        name: "Slime Mold (Physarum polycephalum)",
        category: "Biology",
        description: "A plasmodium of Physarum polycephalum: multi-agent chemotactic foraging with vein reinforcement, a Tero–Nakagaki adaptive flow network that solves mazes, peristaltic shuttle streaming, and habituation/anticipation memory.",
        equation: "dD/dt = |Q|^γ − μD,  Q = (D/L)Δp,  ∂Φ/∂t = D∇²Φ − δΦ + deposit,  θ' = θ ± Δθ",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let seed = if seed == 0 { 1337 } else { seed };
        let mut s = Self {
            width: width.max(64) as f32,
            height: height.max(64) as f32,
            seed,
            rng_state: seed,
            behavior_mode: "foraging".into(),
            preset: "foraging_network".into(),
            agents: Vec::new(),
            hab: Vec::new(),
            trail: vec![0.0; N_CELLS],
            trail_next: vec![0.0; N_CELLS],
            food: vec![0.0; N_CELLS],
            repel: vec![0.0; N_CELLS],
            render_buf: Vec::new(),
            agent_count: 3500,
            sensor_angle_deg: 22.5,
            sensor_offset: 9.0,
            turn_angle_deg: 45.0,
            decay: 0.04,
            diffusion: 0.35,
            flow_gamma: 1.8,
            mortality: 0.35,
            stimulus_period: 30.0,
            time_scale: 1.0,
            steps: 0,
            maze: Maze {
                open: vec![false; MN],
                edges: Vec::new(),
                len: Vec::new(),
                d: Vec::new(),
                q: Vec::new(),
                p: vec![0.0; MN],
                adj: vec![Vec::new(); MN],
                src: 0,
                sink: 0,
                shortest: 1.0,
            },
            stream: Stream {
                edges: Vec::new(),
                adj: vec![Vec::new(); SN],
                r: Vec::new(),
                q: Vec::new(),
                phi: vec![0.0; SN],
                omega: vec![0.0; SN],
                p: vec![0.0; SN],
            },
            trail_mass: 0.0,
            food_reached: 0.0,
            active_veins: 0.0,
            path_length: 0.0,
            mean_flow: 0.0,
            flow_reversal: 0.0,
            sync_order: 0.0,
            habituation: 0.0,
            anticipation: 0.0,
        };
        s.reset();
        s
    }

    fn rand(&mut self) -> f64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 11) as f64) / ((1u64 << 53) as f64)
    }

    #[inline]
    fn wrap_idx(x: f32, y: f32) -> usize {
        let gx = (x.rem_euclid(GW as f32) as usize).min(GW - 1);
        let gy = (y.rem_euclid(GH as f32) as usize).min(GH - 1);
        gy * GW + gx
    }

    fn stamp(field: &mut [f32], cx: f32, cy: f32, radius: f32, amount: f32) {
        let r = radius.max(1.0);
        let r2 = r * r;
        for gy in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for gx in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let (dx, dy) = (gx as f32 - cx, gy as f32 - cy);
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 {
                    let w = 1.0 - (d2 / r2).sqrt();
                    let ix = gx.rem_euclid(GW as i32) as usize;
                    let iy = gy.rem_euclid(GH as i32) as usize;
                    let i = iy * GW + ix;
                    field[i] = (field[i] + amount * w).clamp(0.0, 2.0);
                }
            }
        }
    }

    fn spawn_agents(&mut self, cx: f32, cy: f32, radius: f32) {
        self.agents.clear();
        self.hab.clear();
        let n = self.agent_count;
        for i in 0..n {
            let a = i as f32 * 0.6180339;
            let x = (cx + a.cos() * radius).rem_euclid(GW as f32);
            let y = (cy + a.sin() * radius).rem_euclid(GH as f32);
            let angle = self.rand() as f32 * std::f32::consts::TAU;
            self.agents.push(Agent { x, y, angle });
            self.hab.push(0.0);
        }
    }

    // ---------- Mode 1: Foraging (Jones 2010 PTS) ----------
    fn build_foraging(&mut self, chemotaxis: bool) {
        self.trail.fill(0.0);
        self.food.fill(0.0);
        self.repel.fill(0.0);
        Self::stamp(&mut self.food, GW as f32 * 0.22, GH as f32 * 0.28, 7.0, 1.0);
        Self::stamp(&mut self.food, GW as f32 * 0.78, GH as f32 * 0.30, 7.0, 1.0);
        Self::stamp(&mut self.food, GW as f32 * 0.50, GH as f32 * 0.78, 7.0, 1.0);
        if chemotaxis {
            for gy in 0..GH {
                for gx in (GW / 2 - 3)..(GW / 2 + 3) {
                    self.repel[gy * GW + gx] = 1.0;
                }
            }
        }
        self.spawn_agents(GW as f32 * 0.5, GH as f32 * 0.5, 12.0);
    }

    fn step_pts(&mut self, scale: f64, memory: bool) {
        let sa = (self.sensor_angle_deg.to_radians() as f32).max(0.01);
        let so = self.sensor_offset as f32;
        let ta = (self.turn_angle_deg.to_radians() as f32).max(0.01);
        let n = self.agents.len();
        let mut rands = Vec::with_capacity(n);
        for _ in 0..n {
            rands.push(self.rand());
        }
        let period = self.stimulus_period.round().max(5.0) as u64;
        let cycle = self.steps / period;
        let pos = self.steps % period;
        let pulse = memory && cycle < 3 && pos < 4;
        let withheld_window = memory && cycle == 3 && pos >= period.saturating_sub(4);
        let strip_on = if memory {
            let c8 = (self.steps / period) % 8;
            c8 < 6
        } else {
            true
        };
        for i in 0..n {
            let mut a = self.agents[i];
            let h = self.hab[i];
            let repel_eff = 1.0 - 0.9 * h;
            let sense = |s: &Self, x: f32, y: f32, hh: f32| -> f32 {
                let idx = Self::wrap_idx(x, y);
                s.trail[idx] * (1.0 + 2.0 * s.food[idx]) - 3.0 * s.repel[idx] * (1.0 - 0.9 * hh)
            };
            let f = sense(self, a.x + a.angle.cos() * so, a.y + a.angle.sin() * so, h);
            let l = sense(self, a.x + (a.angle - sa).cos() * so, a.y + (a.angle - sa).sin() * so, h);
            let r = sense(self, a.x + (a.angle + sa).cos() * so, a.y + (a.angle + sa).sin() * so, h);
            if f > l && f > r {
                // keep heading
            } else if f < l && f < r {
                a.angle += if rands[i] < 0.5 { -ta } else { ta };
            } else if l > r {
                a.angle -= ta;
            } else if r > l {
                a.angle += ta;
            }
            let defensive = pulse || withheld_window;
            let speed: f32 = if defensive { 0.4 } else { 1.0 };
            let step = scale as f32 * speed;
            a.x = (a.x + a.angle.cos() * step).rem_euclid(GW as f32);
            a.y = (a.y + a.angle.sin() * step).rem_euclid(GH as f32);
            let idx = Self::wrap_idx(a.x, a.y);
            if !defensive {
                self.trail[idx] = (self.trail[idx] + (1.0 + 0.5 * self.food[idx]) as f32 * scale as f32).min(40.0);
            }
            if memory {
                let gx = a.x as i32;
                let in_strip = (gx - (GW / 2) as i32).abs() <= 14;
                let hh = &mut self.hab[i];
                if in_strip && strip_on {
                    *hh = (*hh + 0.006 * scale as f32 * (1.0 - *hh)).clamp(0.0, 1.0);
                } else if !strip_on {
                    *hh = (*hh - 0.002 * scale as f32 * *hh).clamp(0.0, 1.0);
                }
                let _ = repel_eff;
            }
            self.agents[i] = a;
        }
        let diff = self.diffusion.clamp(0.0, 1.0) as f32;
        let keep = (1.0 - self.decay * scale).clamp(0.0, 1.0) as f32;
        for gy in 0..GH {
            for gx in 0..GW {
                let i = gy * GW + gx;
                let l = self.trail[gy * GW + (gx + GW - 1) % GW];
                let r = self.trail[gy * GW + (gx + 1) % GW];
                let u = self.trail[((gy + GH - 1) % GH) * GW + gx];
                let d = self.trail[((gy + 1) % GH) * GW + gx];
                let blur = (self.trail[i] * 4.0 + l + r + u + d) / 8.0;
                self.trail_next[i] = (self.trail[i] * (1.0 - diff) + blur * diff) * keep;
            }
        }
        std::mem::swap(&mut self.trail, &mut self.trail_next);
        if memory {
            self.habituation = if self.hab.is_empty() {
                0.0
            } else {
                self.hab.iter().map(|&v| v as f64).sum::<f64>() / self.hab.len() as f64
            };
            self.anticipation = if withheld_window { 1.0 } else if cycle < 3 { 0.0 } else { self.anticipation * 0.9 };
        }
    }

    // ---------- Mode 2: Maze Solver (Tero–Nakagaki) ----------
    fn build_maze(&mut self) {
        let mut open = vec![false; MN];
        let (cw, ch) = ((MW - 1) / 2, (MH - 1) / 2);
        let mut visited = vec![false; cw * ch];
        let mut stack: Vec<(usize, usize)> = Vec::new();
        visited[0] = true;
        stack.push((0, 0));
        open[1 * MW + 1] = true;
        let dirs = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)];
        while let Some(&(cx, cy)) = stack.last() {
            let mut choices = Vec::new();
            for &(dx, dy) in &dirs {
                let (nx, ny) = (cx as i32 + dx, cy as i32 + dy);
                if nx >= 0 && ny >= 0 && nx < cw as i32 && ny < ch as i32 {
                    let ni = ny as usize * cw + nx as usize;
                    if !visited[ni] {
                        choices.push((nx as usize, ny as usize));
                    }
                }
            }
            if choices.is_empty() {
                stack.pop();
                continue;
            }
            let pick = (self.rand() * choices.len() as f64) as usize;
            let (nx, ny) = choices[pick.min(choices.len() - 1)];
            let (wx, wy) = ((2 * cx + 1 + 2 * nx + 1) / 2, (2 * cy + 1 + 2 * ny + 1) / 2);
            open[wy * MW + wx] = true;
            open[(2 * ny + 1) * MW + (2 * nx + 1)] = true;
            visited[ny * cw + nx] = true;
            stack.push((nx, ny));
        }
        // Braid: remove ~35% of interior walls to create loops and alternate routes.
        for cy in 0..ch {
            for cx in 0..cw {
                if cx + 1 < cw && self.rand() < 0.35 {
                    open[(2 * cy + 1) * MW + (2 * cx + 2)] = true;
                }
                if cy + 1 < ch && self.rand() < 0.35 {
                    open[(2 * cy + 2) * MW + (2 * cx + 1)] = true;
                }
            }
        }
        let mut edges = Vec::new();
        let mut adj = vec![Vec::new(); MN];
        for y in 0..MH {
            for x in 0..MW {
                let u = y * MW + x;
                if !open[u] {
                    continue;
                }
                if x + 1 < MW && open[u + 1] {
                    let e = edges.len() as u16;
                    edges.push((u as u16, (u + 1) as u16));
                    adj[u].push((e, (u + 1) as u16));
                    adj[u + 1].push((e, u as u16));
                }
                if y + 1 < MH && open[u + MW] {
                    let e = edges.len() as u16;
                    edges.push((u as u16, (u + MW) as u16));
                    adj[u].push((e, (u + MW) as u16));
                    adj[u + MW].push((e, u as u16));
                }
            }
        }
        let src = MW + 1;
        let sink = (MH - 3) * MW + (MW - 3);
        let ecount = edges.len();
        let mut len = Vec::with_capacity(ecount);
        for _ in 0..ecount {
            len.push(1.0 + 0.15 * self.rand() as f32);
        }
        self.maze = Maze {
            open,
            edges,
            len,
            d: vec![1.0; ecount],
            q: vec![0.0; ecount],
            p: vec![0.0; MN],
            adj,
            src,
            sink,
            shortest: 1.0,
        };
        self.maze.shortest = self.maze_bfs(false).max(1.0);
        self.trail_mass = 0.0;
    }

    fn maze_bfs(&self, active_only: bool) -> f64 {
        let m = &self.maze;
        let max_d = m.d.iter().cloned().fold(0.0f32, f32::max).max(1e-9);
        let mut dist = vec![-1i32; MN];
        let mut queue = std::collections::VecDeque::new();
        dist[m.src] = 0;
        queue.push_back(m.src);
        while let Some(u) = queue.pop_front() {
            if u == m.sink {
                return dist[u] as f64;
            }
            for &(e, v) in &m.adj[u] {
                if dist[v as usize] >= 0 {
                    continue;
                }
                if active_only && m.d[e as usize] < 0.15 * max_d {
                    continue;
                }
                dist[v as usize] = dist[u] + 1;
                queue.push_back(v as usize);
            }
        }
        -1.0
    }

    fn step_maze(&mut self, scale: f64) {
        let m = &mut self.maze;
        let ecount = m.edges.len();
        if ecount == 0 {
            return;
        }
        let omega = 1.5f32;
        let gamma = self.flow_gamma.clamp(1.0, 3.0) as f32;
        let mu = self.mortality.clamp(0.01, 2.0) as f32;
        for _ in 0..30 {
            for u in 0..MN {
                if !m.open[u] || u == m.sink {
                    continue;
                }
                let mut sum_c = 0.0f32;
                let mut sum_cp = 0.0f32;
                for &(e, v) in &m.adj[u] {
                    let c = m.d[e as usize] / m.len[e as usize];
                    sum_c += c;
                    sum_cp += c * m.p[v as usize];
                }
                if sum_c > 1e-9 {
                    let b = if u == m.src { 1.0 } else { 0.0 };
                    let target = (b + sum_cp) / sum_c;
                    m.p[u] += omega * (target - m.p[u]);
                }
            }
        }
        let mut sum_q = 0.0f32;
        for e in 0..ecount {
            let (u, v) = m.edges[e];
            let q = (m.d[e] / m.len[e as usize]) * (m.p[u as usize] - m.p[v as usize]);
            m.q[e] = q;
            sum_q += q.abs();
        }
        let q_ref = (sum_q / ecount as f32).max(1e-9);
        let rate = 0.08 * scale as f32;
        for e in 0..ecount {
            let qn = m.q[e].abs() / q_ref;
            let gain = qn.powf(gamma).min(50.0);
            m.d[e] = (m.d[e] + rate * (gain - mu * m.d[e])).clamp(1e-4, 200.0);
        }
        let max_d = m.d.iter().cloned().fold(0.0f32, f32::max).max(1e-9);
        let active = m.d.iter().filter(|&&d| d > 0.1 * max_d && d > 1e-3).count() as f64;
        let mut total_d = 0.0f64;
        for &d in &m.d {
            total_d += d as f64;
        }
        self.active_veins = active;
        self.mean_flow = q_ref as f64;
        self.trail_mass = total_d / (ecount as f64);
        let active_len = self.maze_bfs(true);
        self.path_length = if active_len > 0.0 { active_len } else { self.maze.shortest };
    }

    // ---------- Mode 3: Shuttle Streaming ----------
    fn build_stream(&mut self) {
        let mut edges = Vec::new();
        let mut adj = vec![Vec::new(); SN];
        let mut push = |u: usize, v: usize, edges: &mut Vec<(u16, u16)>, adj: &mut Vec<Vec<(u16, u16)>>| {
            let e = edges.len() as u16;
            edges.push((u as u16, v as u16));
            adj[u].push((e, v as u16));
            adj[v].push((e, u as u16));
        };
        for y in 0..SH {
            for x in 0..SW {
                let u = y * SW + x;
                if x + 1 < SW {
                    push(u, u + 1, &mut edges, &mut adj);
                }
                if y + 1 < SH {
                    push(u, u + SW, &mut edges, &mut adj);
                }
            }
        }
        let ecount = edges.len();
        let mut r = Vec::with_capacity(ecount);
        for _ in 0..ecount {
            r.push(0.8f32);
        }
        let mut phi = vec![0.0f32; SN];
        let mut omega = vec![0.0f32; SN];
        for y in 0..SH {
            for x in 0..SW {
                let i = y * SW + x;
                phi[i] = (0.12 * x as f64 + 0.1 * (self.rand() - 0.5)) as f32;
                omega[i] = (TAU / 60.0 * (1.0 + 0.05 * (self.rand() - 0.5))) as f32;
            }
        }
        self.stream = Stream {
            edges,
            adj,
            r,
            q: vec![0.0; ecount],
            phi,
            omega,
            p: vec![0.0; SN],
        };
        self.trail.fill(0.0);
        self.food.fill(0.0);
        self.repel.fill(0.0);
    }

    fn step_stream(&mut self, scale: f64) {
        let st = &mut self.stream;
        let ecount = st.edges.len();
        if ecount == 0 {
            return;
        }
        let v0 = 0.6f32;
        let mut src = vec![0.0f32; SN];
        for i in 0..SN {
            let x = (i % SW) as f32 / (SW - 1) as f32;
            src[i] = -v0 * st.omega[i] * st.phi[i].cos() * (0.4 + 0.6 * x);
        }
        let mut c = vec![0.0f32; ecount];
        for e in 0..ecount {
            c[e] = st.r[e].powi(4);
        }
        for _ in 0..20 {
            for u in 1..SN {
                let mut sum_c = 0.0f32;
                let mut sum_cp = 0.0f32;
                for &(e, v) in &st.adj[u] {
                    sum_c += c[e as usize];
                    sum_cp += c[e as usize] * st.p[v as usize];
                }
                if sum_c > 1e-9 {
                    let target = (src[u] + sum_cp) / sum_c;
                    st.p[u] += 1.4 * (target - st.p[u]);
                }
            }
        }
        st.p[0] = 0.0;
        let mut sum_q = 0.0f32;
        let mut h_net = 0.0f64;
        let mut h_abs = 0.0f64;
        for e in 0..ecount {
            let (u, v) = st.edges[e];
            let q = c[e] * (st.p[u as usize] - st.p[v as usize]);
            st.q[e] = q;
            sum_q += q.abs();
            if (v as usize) == (u as usize) + 1 && (u as usize) % SW + 1 < SW {
                let qd = q as f64;
                if qd.is_finite() {
                    h_net += qd.signum() * qd.abs();
                    h_abs += qd.abs();
                }
            }
            let r = st.r[e];
            let tau = q.abs() / (r * r * r + 0.05);
            st.r[e] = (r + (0.02 * scale) as f32 * (tau - 0.4 * r)).clamp(0.15, 2.2);
        }
        self.flow_reversal = if h_abs > 1e-12 { (h_net / h_abs).clamp(-1.0, 1.0) } else { 0.0 };
        let mut new_phi = st.phi.clone();
        for u in 0..SN {
            let mut couple = 0.0f32;
            let deg = st.adj[u].len().max(1) as f32;
            for &(_, v) in &st.adj[u] {
                couple += (st.phi[v as usize] - st.phi[u]).sin();
            }
            let dphi = st.omega[u] + 0.8 * couple / deg;
            new_phi[u] = (st.phi[u] + (scale as f32) * dphi).rem_euclid(std::f32::consts::TAU);
        }
        st.phi = new_phi;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for i in 0..SN {
            re += (st.phi[i] as f64).cos();
            im += (st.phi[i] as f64).sin();
        }
        self.sync_order = ((re * re + im * im).sqrt() / SN as f64).clamp(0.0, 1.0);
        self.mean_flow = (sum_q / ecount as f32) as f64;
        let mut rsum = 0.0f64;
        for &r in &st.r {
            rsum += r as f64;
        }
        self.trail_mass = rsum / ecount as f64;
    }

    // ---------- Mode 4: Memory & Habituation ----------
    fn build_memory(&mut self) {
        self.trail.fill(0.0);
        self.food.fill(0.0);
        self.repel.fill(0.0);
        Self::stamp(&mut self.food, GW as f32 * 0.85, GH as f32 * 0.5, 8.0, 1.0);
        for gy in 0..GH {
            for gx in (GW / 2 - 4)..=(GW / 2 + 4) {
                self.repel[gy * GW + gx] = 1.0;
            }
        }
        self.spawn_agents(GW as f32 * 0.34, GH as f32 * 0.5, 8.0);
        self.habituation = 0.0;
        self.anticipation = 0.0;
    }

    fn init_layout(&mut self) {
        self.flow_reversal = 0.0;
        let mode = self.behavior_mode.clone();
        match mode.as_str() {
            "maze" => self.build_maze(),
            "streaming" => self.build_stream(),
            "memory" => self.build_memory(),
            _ => self.build_foraging(self.preset == "chemotaxis"),
        }
        self.steps = 0;
    }

    fn update_foraging_metrics(&mut self) {
        let mut mass = 0.0f64;
        let mut covered = 0usize;
        for &v in &self.trail {
            mass += v as f64;
            if v > 0.15 {
                covered += 1;
            }
        }
        self.trail_mass = mass / N_CELLS as f64;
        let mut food_total = 0.0f64;
        let mut food_hit = 0.0f64;
        for i in 0..N_CELLS {
            if self.food[i] > 0.5 {
                food_total += 1.0;
                if self.trail[i] > 0.2 {
                    food_hit += 1.0;
                }
            }
        }
        self.food_reached = if food_total > 0.0 { food_hit / food_total } else { 0.0 };
        self.active_veins = covered as f64;
    }

    fn sample_to_out(&mut self, w: usize, h: usize, out: &mut [u8], colormap: &str, mx: f32) {
        write_field(&self.render_buf, w, h, out, colormap, 0.0, mx.max(1e-3).min(4.0));
    }
}

impl Simulation for SlimeMoldSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64) as f32;
        self.height = height.max(64) as f32;
    }
    fn reset(&mut self) {
        self.rng_state = self.seed.wrapping_add(1);
        self.init_layout();
        if self.behavior_mode == "foraging" || self.behavior_mode == "memory" {
            self.update_foraging_metrics();
        }
    }
    fn step(&mut self, dt: f32) {
        let scale = ((dt as f64) * 60.0).clamp(0.25, 2.0) * self.time_scale;
        match self.behavior_mode.as_str() {
            "maze" => self.step_maze(scale),
            "streaming" => self.step_stream(scale),
            "memory" => {
                self.step_pts(scale, true);
                self.update_foraging_metrics();
            }
            _ => {
                self.step_pts(scale, false);
                self.update_foraging_metrics();
            }
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "behavior_mode" => {
                let v = value.as_str().unwrap_or("foraging").to_string();
                let v = if MODE_OPTS.iter().any(|o| o.value == v) { v } else { "foraging".into() };
                if v != self.behavior_mode {
                    self.behavior_mode = v;
                    self.reset();
                }
            }
            "agents" => {
                self.agent_count = (value.as_f64().unwrap_or(3500.0) as usize).clamp(500, 8000);
                if self.behavior_mode == "foraging" || self.behavior_mode == "memory" {
                    self.reset();
                }
            }
            "sensor_angle_deg" => self.sensor_angle_deg = value.as_f64().unwrap_or(22.5).clamp(5.0, 90.0),
            "sensor_offset" => self.sensor_offset = value.as_f64().unwrap_or(9.0).clamp(2.0, 30.0),
            "turn_angle_deg" => self.turn_angle_deg = value.as_f64().unwrap_or(45.0).clamp(5.0, 90.0),
            "decay" => self.decay = value.as_f64().unwrap_or(0.04).clamp(0.0, 0.5),
            "diffusion" => self.diffusion = value.as_f64().unwrap_or(0.35).clamp(0.0, 1.0),
            "flow_gamma" => self.flow_gamma = value.as_f64().unwrap_or(1.8).clamp(1.0, 2.5),
            "mortality" => self.mortality = value.as_f64().unwrap_or(0.35).clamp(0.05, 1.0),
            "stimulus_period" => self.stimulus_period = value.as_f64().unwrap_or(30.0).clamp(10.0, 120.0),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 4.0),
            "seed" => {
                self.seed = (value.as_f64().unwrap_or(1337.0) as u64).max(1);
                self.reset();
            }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "behavior_mode" => ParamValue::Str(self.behavior_mode.clone()),
            "agents" => ParamValue::Float(self.agent_count as f64),
            "sensor_angle_deg" => ParamValue::Float(self.sensor_angle_deg),
            "sensor_offset" => ParamValue::Float(self.sensor_offset),
            "turn_angle_deg" => ParamValue::Float(self.turn_angle_deg),
            "decay" => ParamValue::Float(self.decay),
            "diffusion" => ParamValue::Float(self.diffusion),
            "flow_gamma" => ParamValue::Float(self.flow_gamma),
            "mortality" => ParamValue::Float(self.mortality),
            "stimulus_period" => ParamValue::Float(self.stimulus_period),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "foraging_network" | "chemotaxis" | "maze" | "shuttle" | "habituation" => id.to_string(),
            _ => "foraging_network".to_string(),
        };
        self.behavior_mode = match self.preset.as_str() {
            "maze" => "maze",
            "shuttle" => "streaming",
            "habituation" => "memory",
            _ => "foraging",
        }
        .to_string();
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move {
            return;
        }
        if self.behavior_mode == "maze" || self.behavior_mode == "streaming" {
            return;
        }
        let gx = x / self.width.max(1.0) * GW as f32;
        let gy = y / self.height.max(1.0) * GH as f32;
        if buttons & 2 != 0 {
            Self::stamp(&mut self.repel, gx, gy, 8.0, 1.0);
        } else if buttons & 1 != 0 {
            Self::stamp(&mut self.food, gx, gy, 8.0, 1.0);
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Mode".into(), self.behavior_mode.clone()),
            ("Trail Mass".into(), format!("{:.3}", self.trail_mass)),
            ("Food Reached".into(), format!("{:.2}", self.food_reached)),
            ("Active Veins".into(), format!("{:.0}", self.active_veins)),
            ("Path Length".into(), format!("{:.0}", self.path_length)),
            ("Mean Flow".into(), format!("{:.4}", self.mean_flow)),
            ("Flow Reversal".into(), format!("{:.3}", self.flow_reversal)),
            ("Sync Order".into(), format!("{:.3}", self.sync_order)),
            ("Habituation".into(), format!("{:.3}", self.habituation)),
            ("Anticipation".into(), format!("{:.2}", self.anticipation)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(match self.behavior_mode.as_str() {
            "maze" => ("Active Veins".into(), self.active_veins),
            "streaming" => ("Mean Flow".into(), self.mean_flow),
            "memory" => ("Habituation".into(), self.habituation),
            _ => ("Trail Mass".into(), self.trail_mass),
        })
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 {
            return false;
        }
        self.render_buf.resize(w * h, 0.0);
        let mode = self.behavior_mode.clone();
        let mut mx = 1e-6f32;
        if mode == "maze" {
            let max_d = self.maze.d.iter().cloned().fold(0.0f32, f32::max).max(1e-6);
            let log_max = (1.0 + max_d).ln();
            let mut node_v = vec![0.0f32; MN];
            for u in 0..MN {
                if !self.maze.open[u] {
                    node_v[u] = 0.04;
                    continue;
                }
                let mut best = 0.0f32;
                for &(e, _) in &self.maze.adj[u] {
                    best = best.max(self.maze.d[e as usize]);
                }
                node_v[u] = (1.0 + best).ln() / log_max;
            }
            node_v[self.maze.src] = 1.25;
            node_v[self.maze.sink] = 1.15;
            let src_x = (self.maze.src % MW) as f32 + 0.5;
            let src_y = (self.maze.src / MW) as f32 + 0.5;
            let sink_x = (self.maze.sink % MW) as f32 + 0.5;
            let sink_y = (self.maze.sink / MW) as f32 + 0.5;
            for py in 0..h {
                for px in 0..w {
                    let gx = (px * MW / w).min(MW - 1);
                    let gy = (py * MH / h).min(MH - 1);
                    let fx = (px as f32 + 0.5) * MW as f32 / w as f32;
                    let fy = (py as f32 + 0.5) * MH as f32 / h as f32;
                    let mut v = node_v[gy * MW + gx];
                    if (fx - src_x).abs() <= 0.75 && (fy - src_y).abs() <= 0.75 {
                        v = 1.25;
                    } else if (fx - sink_x).abs() <= 0.75 && (fy - sink_y).abs() <= 0.75 {
                        v = 1.15;
                    }
                    self.render_buf[py * w + px] = v;
                    if v > mx {
                        mx = v;
                    }
                }
            }
            self.sample_to_out(w, h, out, colormap, mx.max(1.0));
            return true;
        }
        if mode == "streaming" {
            self.trail_next.fill(0.0);
            let st = &self.stream;
            for e in 0..st.edges.len() {
                let (u, v) = st.edges[e];
                let (ux, uy) = ((u as usize % SW) as f32, (u as usize / SW) as f32);
                let (vx, vy) = ((v as usize % SW) as f32, (v as usize / SW) as f32);
                let r = st.r[e];
                let active = ((r - 0.35) / 1.2).clamp(0.0, 1.0);
                let flow_dir = (st.q[e] * 6.0).tanh();
                let raw = (r * (0.85 + 0.65 * active)) * (0.55 + 0.45 * flow_dir);
                let b = if raw.is_finite() { raw.clamp(0.0, 2.5) } else { 0.0 };
                for k in 0..=8 {
                    let t = k as f32 / 8.0;
                    let gx = ((ux + (vx - ux) * t) * (GW - 1) as f32 / (SW - 1) as f32).round() as i32;
                    let gy = ((uy + (vy - uy) * t) * (GH - 1) as f32 / (SH - 1) as f32).round() as i32;
                    if gx >= 0 && gy >= 0 && (gx as usize) < GW && (gy as usize) < GH {
                        let i = gy as usize * GW + gx as usize;
                        self.trail_next[i] = self.trail_next[i].max(b);
                    }
                }
            }
            for py in 0..h {
                for px in 0..w {
                    let i = (py * GH / h).min(GH - 1) * GW + (px * GW / w).min(GW - 1);
                    let v = self.trail_next[i].clamp(0.0, 2.5);
                    self.render_buf[py * w + px] = v;
                    if v > mx {
                        mx = v;
                    }
                }
            }
            self.sample_to_out(w, h, out, colormap, mx.max(0.5));
            return true;
        }
        for py in 0..h {
            for px in 0..w {
                let i = (py * GH / h).min(GH - 1) * GW + (px * GW / w).min(GW - 1);
                let v = (self.trail[i] * 0.45 + 1.6 * self.food[i] - 0.7 * self.repel[i]).max(0.0);
                self.render_buf[py * w + px] = v;
                if v > mx {
                    mx = v;
                }
            }
        }
        self.sample_to_out(w, h, out, colormap, mx.min(4.0));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_controls_render_and_pointer_work() {
        let mut s = SlimeMoldSim::new(800, 600, 7);
        for p in ["foraging_network", "chemotaxis", "maze", "shuttle", "habituation"] {
            s.apply_preset(p);
            for _ in 0..8 {
                s.step(1.0 / 60.0);
            }
            s.pointer(PointerKind::Down, 200.0, 150.0, 1);
            s.pointer(PointerKind::Down, 200.0, 150.0, 2);
            let mut out = vec![0u8; 64 * 48 * 4];
            assert!(s.render_field(&mut out, 64, 48, "copper"));
            assert!(out.iter().any(|&b| b > 0));
            assert!(s.metrics().iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")));
        }
        s.set_param("behavior_mode", ParamValue::Str("maze".into()));
        assert_eq!(s.param("behavior_mode").and_then(|v| v.as_str().map(|x| x.to_string())), Some("maze".to_string()));
    }

    #[test]
    fn foraging_reinforces_trails() {
        let mut s = SlimeMoldSim::new(800, 600, 11);
        s.apply_preset("foraging_network");
        for _ in 0..25 {
            s.step(1.0 / 60.0);
        }
        assert!(s.trail_mass > 0.0 && s.trail_mass.is_finite());
        assert!(s.active_veins > 0.0);
    }

    #[test]
    fn maze_concentrates_conductance() {
        let mut s = SlimeMoldSim::new(800, 600, 42);
        s.apply_preset("maze");
        let d0 = s.maze.d.clone();
        for _ in 0..120 {
            s.step(1.0 / 60.0);
        }
        let max_d = s.maze.d.iter().cloned().fold(0.0f32, f32::max);
        let min_d = s.maze.d.iter().cloned().fold(f32::INFINITY, f32::min);
        assert!(s.active_veins > 0.0 && s.path_length >= 1.0 && s.path_length.is_finite());
        assert!(s.mean_flow.is_finite() && s.mean_flow > 0.0);
        assert!(max_d > min_d * 1.1 || max_d > d0.iter().cloned().fold(0.0f32, f32::max) * 1.1);
        assert!(s.maze_bfs(true) > 0.0, "active veins should connect source to sink");
    }

    #[test]
    fn streaming_flow_reverses() {
        let mut s = SlimeMoldSim::new(800, 600, 5);
        s.apply_preset("shuttle");
        let (mut pos, mut neg) = (false, false);
        for _ in 0..120 {
            s.step(1.0 / 60.0);
            assert!(s.flow_reversal.is_finite());
            if s.flow_reversal > 1e-4 {
                pos = true;
            } else if s.flow_reversal < -1e-4 {
                neg = true;
            }
        }
        assert!(pos && neg, "shuttle flow should reverse sign (pos={pos}, neg={neg})");
    }

    #[test]
    fn streaming_flows_and_synchronizes() {
        let mut s = SlimeMoldSim::new(800, 600, 5);
        s.apply_preset("shuttle");
        let mut max_flow = 0.0f64;
        for _ in 0..60 {
            s.step(1.0 / 60.0);
            max_flow = max_flow.max(s.mean_flow);
        }
        assert!(s.sync_order >= 0.0 && s.sync_order <= 1.0 && s.sync_order.is_finite());
        assert!(max_flow > 0.0 && s.trail_mass > 0.0);
    }
}
