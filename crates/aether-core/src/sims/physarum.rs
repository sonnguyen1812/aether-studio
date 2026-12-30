use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation,
};
use crate::math::Rng;

const GW: usize = 160;
const GH: usize = 120;
const N_CELLS: usize = GW * GH;
const TAU: f32 = std::f32::consts::TAU;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("agent_count", "Agents", 200.0, 12000.0, 200.0, 4000.0),
    ParamSpec::range_unit("sensor_angle_deg", "Sensor Angle", 5.0, 90.0, 1.0, 22.5, "°"),
    ParamSpec::range_unit("sensor_offset", "Sensor Offset", 2.0, 30.0, 0.5, 9.0, "cells"),
    ParamSpec::range_unit("turn_angle_deg", "Turn Angle", 5.0, 90.0, 1.0, 30.0, "°"),
    ParamSpec::range("move_speed", "Move Speed", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("deposit_amount", "Deposit", 0.05, 5.0, 0.05, 1.0),
    ParamSpec::range("decay_rate", "Decay Rate", 0.0, 0.2, 0.005, 0.04),
    ParamSpec::range("diffusion_rate", "Diffusion", 0.0, 1.0, 0.05, 0.5),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "network", name: "Network" },
    PresetSpec { id: "aggregation", name: "Aggregation" },
    PresetSpec { id: "maze", name: "Maze Solver" },
    PresetSpec { id: "swirl", name: "Swirl" },
    PresetSpec { id: "two_blobs", name: "Two Blobs" },
];

#[derive(Clone, Copy, Default)]
struct Agent {
    x: f32,
    y: f32,
    angle: f32,
}

pub struct PhysarumSim {
    width: f32,
    height: f32,
    seed: u64,
    rng: Rng,
    preset: String,
    agent_count: usize,
    sensor_angle_deg: f64,
    sensor_offset: f64,
    turn_angle_deg: f64,
    move_speed: f64,
    deposit_amount: f64,
    decay_rate: f64,
    diffusion_rate: f64,
    agents: Vec<Agent>,
    trail: Vec<f32>,
    trail_next: Vec<f32>,
    render_buf: Vec<f32>,
    pointer_x: f32,
    pointer_y: f32,
    pointer_active: bool,
    pointer_down: bool,
    pointer_repel: bool,
    pointer_strength: f32,
    total_mass: f64,
    heading_entropy: f64,
    steps: u64,
}

impl PhysarumSim {
    pub const META: SimMeta = SimMeta {
        id: "physarum",
        name: "Physarum Slime Mold",
        category: "Emergence",
        description: "Thousands of slime-mold agents sense chemoattractant at three angles, steer toward the strongest trail, deposit pheromone, and diffuse on a toroidal grid.",
        equation: "∂Φ/∂t = D∇²Φ − δΦ + Σ q·δ(x−x_i),  θ' = θ + Δθ·sign(Φ_R − Φ_L)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64) as f32,
            height: height.max(64) as f32,
            seed: if seed == 0 { 1337 } else { seed },
            rng: Rng::new(seed),
            preset: "network".into(),
            agent_count: 4000,
            sensor_angle_deg: 22.5,
            sensor_offset: 9.0,
            turn_angle_deg: 30.0,
            move_speed: 1.0,
            deposit_amount: 1.0,
            decay_rate: 0.04,
            diffusion_rate: 0.5,
            agents: Vec::new(),
            trail: vec![0.0; N_CELLS],
            trail_next: vec![0.0; N_CELLS],
            render_buf: Vec::new(),
            pointer_x: 0.0,
            pointer_y: 0.0,
            pointer_active: false,
            pointer_down: false,
            pointer_repel: false,
            pointer_strength: 1.0,
            total_mass: 0.0,
            heading_entropy: 0.0,
            steps: 0,
        };
        sim.reset();
        sim
    }

    #[inline]
    fn cell_idx(x: f32, y: f32) -> usize {
        let gx = (x.rem_euclid(GW as f32) as usize).min(GW - 1);
        let gy = (y.rem_euclid(GH as f32) as usize).min(GH - 1);
        gy * GW + gx
    }

    fn sample_trail(&self, x: f32, y: f32) -> f32 {
        self.trail[Self::cell_idx(x, y)]
    }

    fn stamp_blob(trail: &mut [f32], cx: f32, cy: f32, radius: f32, amount: f32) {
        let r = radius.max(1.0);
        let r2 = r * r;
        let (gx0, gy0) = (cx.floor() as i32, cy.floor() as i32);
        let ir = r.ceil() as i32;
        for dy in -ir..=ir {
            let py = gy0 + dy;
            let wy = py as f32 + 0.5 - cy;
            for dx in -ir..=ir {
                let px = gx0 + dx;
                let wx = px as f32 + 0.5 - cx;
                let d2 = wx * wx + wy * wy;
                if d2 <= r2 {
                    let w = 1.0 - d2 / r2;
                    let gx = px.rem_euclid(GW as i32) as usize;
                    let gy = py.rem_euclid(GH as i32) as usize;
                    trail[gy * GW + gx] += amount * w;
                }
            }
        }
    }

    fn update_stats(&mut self) {
        let mut mass = 0.0f64;
        for &v in &self.trail {
            if v.is_finite() && v > 0.0 {
                mass += v as f64;
            }
        }
        self.total_mass = mass;
        let n = self.agents.len();
        if n == 0 {
            self.heading_entropy = 0.0;
            return;
        }
        const BINS: usize = 12;
        let mut hist = [0u32; BINS];
        for a in &self.agents {
            let norm = a.angle.rem_euclid(TAU) / TAU;
            let b = ((norm * BINS as f32) as usize).min(BINS - 1);
            hist[b] += 1;
        }
        let mut h = 0.0f64;
        let inv_n = 1.0 / n as f64;
        for &c in &hist {
            if c > 0 {
                let p = c as f64 * inv_n;
                h -= p * p.ln();
            }
        }
        self.heading_entropy = (h / (BINS as f64).ln()).clamp(0.0, 1.0);
    }

    fn step_agents(&mut self) {
        let (gw, gh) = (GW as f32, GH as f32);
        let sa = (self.sensor_angle_deg as f32).to_radians();
        let so = self.sensor_offset as f32;
        let turn = (self.turn_angle_deg as f32).to_radians();
        let speed = self.move_speed as f32;
        let deposit = self.deposit_amount as f32;
        let trail = &self.trail;
        let pointer_active = self.pointer_active;
        let (px, py, repel, prad, pstr) = (
            self.pointer_x,
            self.pointer_y,
            self.pointer_repel,
            (8.0 * self.pointer_strength.sqrt()).clamp(3.0, 24.0),
            self.pointer_strength,
        );
        let rng = &mut self.rng;
        let mut deposits: Vec<(usize, f32)> = Vec::with_capacity(self.agents.len());
        for a in &mut self.agents {
            let sense = |ang: f32| -> f32 {
                let sx = a.x + ang.cos() * so;
                let sy = a.y + ang.sin() * so;
                trail[Self::cell_idx(sx, sy)]
            };
            let f = sense(a.angle);
            let l = sense(a.angle - sa);
            let r = sense(a.angle + sa);
            if f >= l && f >= r {
                // continue straight
            } else if l > r {
                a.angle -= turn;
            } else if r > l {
                a.angle += turn;
            } else {
                a.angle += (rng.next_f32() - 0.5) * turn * 0.5;
            }
            if pointer_active {
                let mut dx = px - a.x;
                let mut dy = py - a.y;
                dx -= (dx / gw).round() * gw;
                dy -= (dy / gh).round() * gh;
                let d2 = dx * dx + dy * dy;
                if d2 < prad * prad && d2 > 1e-4 {
                    let target = dy.atan2(dx) + if repel { std::f32::consts::PI } else { 0.0 };
                    let diff = (target - a.angle + std::f32::consts::PI).rem_euclid(TAU)
                        - std::f32::consts::PI;
                    a.angle += diff * (0.25 * pstr).min(0.8);
                }
            }
            a.x = (a.x + a.angle.cos() * speed).rem_euclid(gw);
            a.y = (a.y + a.angle.sin() * speed).rem_euclid(gh);
            deposits.push((Self::cell_idx(a.x, a.y), deposit));
        }
        for (idx, amount) in deposits {
            self.trail[idx] = (self.trail[idx] + amount).min(1e4);
        }
    }

    fn diffuse_and_decay(&mut self) {
        let diff = self.diffusion_rate as f32;
        let keep = (1.0 - self.decay_rate as f32).max(0.0);
        let old = &self.trail;
        let next = &mut self.trail_next;
        for y in 0..GH {
            let ym = if y == 0 { GH - 1 } else { y - 1 };
            let yp = if y + 1 == GH { 0 } else { y + 1 };
            for x in 0..GW {
                let xm = if x == 0 { GW - 1 } else { x - 1 };
                let xp = if x + 1 == GW { 0 } else { x + 1 };
                let c = old[y * GW + x];
                let n = old[ym * GW + x];
                let s = old[yp * GW + x];
                let w = old[y * GW + xm];
                let e = old[y * GW + xp];
                let nw = old[ym * GW + xm];
                let ne = old[ym * GW + xp];
                let sw = old[yp * GW + xm];
                let se = old[yp * GW + xp];
                let blurred = (4.0 * c + 2.0 * (n + s + w + e) + (nw + ne + sw + se)) * 0.0625;
                let mixed = c * (1.0 - diff) + blurred * diff;
                next[y * GW + x] = (mixed * keep).max(0.0);
            }
        }
        std::mem::swap(&mut self.trail, &mut self.trail_next);
    }

    fn apply_pointer_food(&mut self) {
        if !self.pointer_active || self.pointer_repel {
            return;
        }
        let r = (5.0 * self.pointer_strength.sqrt()).clamp(2.0, 14.0);
        Self::stamp_blob(&mut self.trail, self.pointer_x, self.pointer_y, r, 2.0);
    }
}

impl Simulation for PhysarumSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64) as f32;
        self.height = height.max(64) as f32;
    }

    fn reset(&mut self) {
        self.rng = Rng::new(self.seed);
        self.trail.clear();
        self.trail.resize(N_CELLS, 0.0);
        self.trail_next.clear();
        self.trail_next.resize(N_CELLS, 0.0);
        self.agents.clear();
        self.agents.reserve(self.agent_count);
        self.steps = 0;
        self.pointer_active = false;
        self.pointer_down = false;
        let (gw, gh) = (GW as f32, GH as f32);
        match self.preset.as_str() {
            "aggregation" => {
                Self::stamp_blob(&mut self.trail, gw * 0.5, gh * 0.5, 12.0, 2.0);
                for _ in 0..self.agent_count {
                    let a = self.rng.range(0.0, TAU as f64) as f32;
                    let r = self.rng.gaussian(0.0, 22.0) as f32;
                    self.agents.push(Agent {
                        x: (gw * 0.5 + a.cos() * r).rem_euclid(gw),
                        y: (gh * 0.5 + a.sin() * r).rem_euclid(gh),
                        angle: a,
                    });
                }
            }
            "maze" => {
                Self::stamp_blob(&mut self.trail, gw * 0.2, gh * 0.5, 9.0, 4.0);
                Self::stamp_blob(&mut self.trail, gw * 0.8, gh * 0.5, 9.0, 4.0);
                for _ in 0..self.agent_count {
                    let x = self.rng.range(0.0, gw as f64) as f32;
                    let y = self.rng.range(0.0, gh as f64) as f32;
                    let angle = if x < gw * 0.5 { 0.0 } else { std::f32::consts::PI }
                        + self.rng.range(-0.8, 0.8) as f32;
                    self.agents.push(Agent { x, y, angle });
                }
            }
            "swirl" => {
                let r_ring = gh * 0.32;
                for i in 0..24 {
                    let a = i as f32 / 24.0 * TAU;
                    Self::stamp_blob(
                        &mut self.trail,
                        gw * 0.5 + a.cos() * r_ring,
                        gh * 0.5 + a.sin() * r_ring,
                        6.0,
                        1.2,
                    );
                }
                for _ in 0..self.agent_count {
                    let a = self.rng.range(0.0, TAU as f64) as f32;
                    let r = r_ring + self.rng.gaussian(0.0, 10.0) as f32;
                    self.agents.push(Agent {
                        x: (gw * 0.5 + a.cos() * r).rem_euclid(gw),
                        y: (gh * 0.5 + a.sin() * r).rem_euclid(gh),
                        angle: a + std::f32::consts::FRAC_PI_2,
                    });
                }
            }
            "two_blobs" => {
                let blobs = [(gw * 0.25, gh * 0.5), (gw * 0.75, gh * 0.5)];
                for &(bx, by) in &blobs {
                    Self::stamp_blob(&mut self.trail, bx, by, 11.0, 2.5);
                }
                for i in 0..self.agent_count {
                    let (bx, by) = blobs[i % 2];
                    let a = self.rng.range(0.0, TAU as f64) as f32;
                    let r = self.rng.gaussian(0.0, 16.0) as f32;
                    self.agents.push(Agent {
                        x: (bx + a.cos() * r).rem_euclid(gw),
                        y: (by + a.sin() * r).rem_euclid(gh),
                        angle: a,
                    });
                }
            }
            _ => {
                for _ in 0..4 {
                    let cx = self.rng.range(gw as f64 * 0.2, gw as f64 * 0.8) as f32;
                    let cy = self.rng.range(gh as f64 * 0.2, gh as f64 * 0.8) as f32;
                    Self::stamp_blob(&mut self.trail, cx, cy, 6.0, 1.5);
                }
                for _ in 0..self.agent_count {
                    self.agents.push(Agent {
                        x: self.rng.range(0.0, gw as f64) as f32,
                        y: self.rng.range(0.0, gh as f64) as f32,
                        angle: self.rng.range(0.0, TAU as f64) as f32,
                    });
                }
            }
        }
        self.update_stats();
    }

    fn step(&mut self, _dt: f32) {
        self.steps = self.steps.saturating_add(1);
        self.apply_pointer_food();
        self.step_agents();
        self.diffuse_and_decay();
        self.update_stats();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "agent_count" => {
                if let Some(v) = value.as_i64() {
                    self.agent_count = v.clamp(200, 12000) as usize;
                    self.reset();
                }
            }
            "sensor_angle_deg" => {
                if let Some(v) = value.as_f64() {
                    self.sensor_angle_deg = v.clamp(5.0, 90.0);
                }
            }
            "sensor_offset" => {
                if let Some(v) = value.as_f64() {
                    self.sensor_offset = v.clamp(2.0, 30.0);
                }
            }
            "turn_angle_deg" => {
                if let Some(v) = value.as_f64() {
                    self.turn_angle_deg = v.clamp(5.0, 90.0);
                }
            }
            "move_speed" => {
                if let Some(v) = value.as_f64() {
                    self.move_speed = v.clamp(0.1, 3.0);
                }
            }
            "deposit_amount" => {
                if let Some(v) = value.as_f64() {
                    self.deposit_amount = v.clamp(0.05, 5.0);
                }
            }
            "decay_rate" => {
                if let Some(v) = value.as_f64() {
                    self.decay_rate = v.clamp(0.0, 0.2);
                }
            }
            "diffusion_rate" => {
                if let Some(v) = value.as_f64() {
                    self.diffusion_rate = v.clamp(0.0, 1.0);
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "agent_count" => ParamValue::Int(self.agent_count as i64),
            "sensor_angle_deg" => ParamValue::Float(self.sensor_angle_deg),
            "sensor_offset" => ParamValue::Float(self.sensor_offset),
            "turn_angle_deg" => ParamValue::Float(self.turn_angle_deg),
            "move_speed" => ParamValue::Float(self.move_speed),
            "deposit_amount" => ParamValue::Float(self.deposit_amount),
            "decay_rate" => ParamValue::Float(self.decay_rate),
            "diffusion_rate" => ParamValue::Float(self.diffusion_rate),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "aggregation" => {
                self.preset = "aggregation".into();
                self.agent_count = 5000;
                self.sensor_angle_deg = 18.0;
                self.sensor_offset = 8.0;
                self.turn_angle_deg = 28.0;
                self.move_speed = 0.9;
                self.deposit_amount = 1.4;
                self.decay_rate = 0.025;
                self.diffusion_rate = 0.45;
            }
            "maze" | "maze_solver" => {
                self.preset = "maze".into();
                self.agent_count = 4500;
                self.sensor_angle_deg = 35.0;
                self.sensor_offset = 14.0;
                self.turn_angle_deg = 35.0;
                self.move_speed = 0.85;
                self.deposit_amount = 1.2;
                self.decay_rate = 0.03;
                self.diffusion_rate = 0.55;
            }
            "swirl" => {
                self.preset = "swirl".into();
                self.agent_count = 4000;
                self.sensor_angle_deg = 42.0;
                self.sensor_offset = 11.0;
                self.turn_angle_deg = 40.0;
                self.move_speed = 1.25;
                self.deposit_amount = 1.1;
                self.decay_rate = 0.035;
                self.diffusion_rate = 0.5;
            }
            "two_blobs" | "two-blobs" => {
                self.preset = "two_blobs".into();
                self.agent_count = 4000;
                self.sensor_angle_deg = 24.0;
                self.sensor_offset = 10.0;
                self.turn_angle_deg = 30.0;
                self.move_speed = 1.0;
                self.deposit_amount = 1.2;
                self.decay_rate = 0.04;
                self.diffusion_rate = 0.5;
            }
            _ => {
                self.preset = "network".into();
                self.agent_count = 4000;
                self.sensor_angle_deg = 22.5;
                self.sensor_offset = 9.0;
                self.turn_angle_deg = 30.0;
                self.move_speed = 1.0;
                self.deposit_amount = 1.0;
                self.decay_rate = 0.04;
                self.diffusion_rate = 0.5;
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if x.is_finite() && y.is_finite() {
            let gx = (x / self.width.max(1.0) * GW as f32).rem_euclid(GW as f32);
            let gy = (y / self.height.max(1.0) * GH as f32).rem_euclid(GH as f32);
            self.pointer_x = gx;
            self.pointer_y = gy;
        }
        match kind {
            PointerKind::Down => {
                self.pointer_active = true;
                self.pointer_down = true;
                self.pointer_repel = (buttons & 2) != 0;
            }
            PointerKind::Move => {
                self.pointer_repel = (buttons & 2) != 0;
                if self.pointer_down || buttons != 0 {
                    self.pointer_active = true;
                }
            }
            PointerKind::Up => {
                self.pointer_active = false;
                self.pointer_down = false;
            }
            PointerKind::Wheel => {
                let factor = if buttons != 0 { 0.85 } else { 1.15 };
                self.pointer_strength = (self.pointer_strength * factor).clamp(0.25, 4.0);
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Agents".into(), format!("{}", self.agents.len())),
            ("Total Trail Mass".into(), format!("{:.1}", self.total_mass)),
            ("Mean Speed".into(), format!("{:.2} c/step", self.move_speed)),
            ("Heading Entropy".into(), format!("{:.3}", self.heading_entropy)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Total Trail Mass".into(), self.total_mass))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (rw, rh) = (width as usize, height as usize);
        if rw == 0 || rh == 0 || out.len() < rw * rh * 4 {
            return false;
        }
        let mut max_v = 0.0f32;
        for &v in &self.trail {
            if v.is_finite() && v > max_v {
                max_v = v;
            }
        }
        let max_v = max_v.max(0.05);
        if rw == GW && rh == GH {
            write_field(&self.trail, GW, GH, out, colormap, 0.0, max_v);
        } else {
            self.render_buf.clear();
            self.render_buf.resize(rw * rh, 0.0);
            for y in 0..rh {
                let gy = (y * GH / rh).min(GH - 1);
                for x in 0..rw {
                    let gx = (x * GW / rw).min(GW - 1);
                    self.render_buf[y * rw + x] = self.trail[gy * GW + gx];
                }
            }
            write_field(&self.render_buf, rw, rh, out, colormap, 0.0, max_v);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn trail_mass_changes_with_steps() {
        let mut sim = PhysarumSim::new(GW as u32, GH as u32, 42);
        let initial = sim.total_mass;
        for _ in 0..30 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.total_mass > 0.0, "trail mass must be positive after stepping");
        assert!((sim.total_mass - initial).abs() > 1e-6, "trail mass must change");
        assert_eq!(sim.steps, 30);
    }

    #[test]
    fn agents_stay_bounded_toroidal() {
        let mut sim = PhysarumSim::new(GW as u32, GH as u32, 7);
        sim.set_param("agent_count", ParamValue::Int(600));
        for _ in 0..40 {
            sim.step(1.0 / 60.0);
        }
        for a in &sim.agents {
            assert!(a.x.is_finite() && a.y.is_finite() && a.angle.is_finite());
            assert!(a.x >= 0.0 && a.x < GW as f32, "x out of torus: {}", a.x);
            assert!(a.y >= 0.0 && a.y < GH as f32, "y out of torus: {}", a.y);
        }
    }

    #[test]
    fn render_field_is_non_uniform() {
        let mut sim = PhysarumSim::new(GW as u32, GH as u32, 1337);
        sim.set_param("agent_count", ParamValue::Int(800));
        for _ in 0..15 {
            sim.step(1.0 / 60.0);
        }
        let mut buf = vec![0u8; GW * GH * 4];
        assert!(sim.render_field(&mut buf, GW as u32, GH as u32, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        let distinct: HashSet<_> = buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
        assert!(distinct.len() >= 2, "expected non-uniform render, got {}", distinct.len());
        let mut scaled = vec![0u8; 64 * 64 * 4];
        assert!(sim.render_field(&mut scaled, 64, 64, "copper"));
    }

    #[test]
    fn presets_apply_and_run() {
        for preset in ["network", "aggregation", "maze", "swirl", "two_blobs"] {
            let mut sim = PhysarumSim::new(GW as u32, GH as u32, 99);
            sim.apply_preset(preset);
            assert!(sim.agents.len() >= 200);
            for _ in 0..10 {
                sim.step(1.0 / 60.0);
            }
            let m = sim.metrics();
            assert_eq!(m.len(), 5);
            for (k, v) in &m {
                assert!(!v.is_empty(), "{preset} empty metric {k}");
            }
            let pm = sim.primary_metric().expect("primary metric");
            assert!(pm.1.is_finite() && pm.1 > 0.0, "{preset} trail mass");
            assert!(sim.heading_entropy.is_finite() && sim.heading_entropy >= 0.0);
            let mut buf = vec![0u8; GW * GH * 4];
            assert!(sim.render_field(&mut buf, GW as u32, GH as u32, "copper"));
        }
    }
}
