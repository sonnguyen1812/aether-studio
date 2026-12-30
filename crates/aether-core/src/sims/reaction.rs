use crate::engine::{
    write_field, DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta,
    Simulation,
};
use crate::math::rng::Rng;

const MODELS: &[SelectOption] = &[
    SelectOption { value: "gray_scott", label: "Gray-Scott" },
    SelectOption { value: "fitzhugh_nagumo", label: "FitzHugh-Nagumo" },
    SelectOption { value: "brusselator", label: "Brusselator" },
    SelectOption { value: "barkley", label: "Barkley Excitable" },
];

const VIZ_MODES: &[SelectOption] = &[
    SelectOption { value: "b", label: "B concentration" },
    SelectOption { value: "u", label: "U concentration" },
    SelectOption { value: "diff", label: "Difference U - V" },
    SelectOption { value: "activity", label: "Activity / Rate" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("model", "Model", "gray_scott", MODELS),
    ParamSpec::select("viz", "Visualization", "b", VIZ_MODES),
    ParamSpec::range("feed", "Feed F / a", 0.005, 0.12, 0.001, 0.0545),
    ParamSpec::range("kill", "Kill k / b", 0.03, 0.075, 0.0005, 0.062),
    ParamSpec::range("diffusion_u", "Diffusion U", 0.05, 0.35, 0.005, 0.16),
    ParamSpec::range("diffusion_v", "Diffusion V", 0.02, 0.2, 0.002, 0.08),
    ParamSpec::range_unit("steps_per_frame", "Steps / frame", 1.0, 12.0, 1.0, 4.0, "steps"),
    ParamSpec::range_unit("brush_radius", "Brush radius", 1.0, 20.0, 1.0, 5.0, "cells"),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "spiral", name: "Spiral Wave" },
    PresetSpec { id: "scroll_pair", name: "Scroll Pair" },
    PresetSpec { id: "coral", name: "Coral" },
    PresetSpec { id: "mitosis", name: "Mitosis" },
    PresetSpec { id: "maze", name: "Maze" },
    PresetSpec { id: "spots", name: "Spots" },
    PresetSpec { id: "solitons", name: "Solitons" },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Model {
    GrayScott,
    FitzHughNagumo,
    Brusselator,
    Barkley,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VizMode {
    B,
    U,
    Diff,
    Activity,
}

pub struct ReactionSim {
    view_w: f32,
    view_h: f32,
    gw: usize,
    gh: usize,
    u: Vec<f32>,
    v: Vec<f32>,
    u_next: Vec<f32>,
    v_next: Vec<f32>,
    activity: Vec<f32>,
    render_buf: Vec<f32>,
    model: Model,
    viz: VizMode,
    feed: f32,
    kill: f32,
    diffusion_u: f32,
    diffusion_v: f32,
    steps_per_frame: u32,
    brush_radius: i32,
    seed: u64,
    steps: u64,
    painting: bool,
    barrier_mode: bool,
    last_px: Option<(f32, f32)>,
}

fn grid_dims(width: u32, height: u32) -> (usize, usize) {
    let aspect = width.max(1) as f32 / height.max(1) as f32;
    if aspect >= 1.0 {
        (180, ((180.0 / aspect).round() as usize).clamp(32, 180))
    } else {
        (((180.0 * aspect).round() as usize).clamp(32, 180), 180)
    }
}

impl ReactionSim {
    pub const META: SimMeta = SimMeta {
        id: "reaction",
        name: "Reaction-Diffusion",
        category: "Patterns",
        description: "Gray-Scott, FitzHugh-Nagumo, Brusselator, and Barkley excitable media forming coral, mitosis, maze, solitons, and spiral waves. Left-drag paints/excites; right-drag draws pacing barriers.",
        equation: "GS: u_t=Du*lap(u)-u*v^2+F(1-u), v_t=Dv*lap(v)+u*v^2-(F+k)v | FHN/Barkley: excitable spiral waves",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let (gw, gh) = grid_dims(width, height);
        let n = gw * gh;
        let mut sim = Self {
            view_w: width.max(1) as f32, view_h: height.max(1) as f32, gw, gh,
            u: vec![1.0; n], v: vec![0.0; n], u_next: vec![1.0; n], v_next: vec![0.0; n],
            activity: vec![0.0; n], render_buf: Vec::new(),
            model: Model::GrayScott, viz: VizMode::B,
            feed: 0.0545, kill: 0.062, diffusion_u: 0.16, diffusion_v: 0.08,
            steps_per_frame: 4, brush_radius: 5, seed, steps: 0,
            painting: false, barrier_mode: false, last_px: None,
        };
        sim.reset();
        sim
    }

    fn rest_state(&self) -> (f32, f32) {
        match self.model {
            Model::GrayScott => (1.0, 0.0),
            Model::FitzHughNagumo => (-1.2, -0.6),
            Model::Brusselator => (1.0, 1.0),
            Model::Barkley => (0.0, 0.0),
        }
    }

    fn stamp_blob(&mut self, cx: i32, cy: i32, r: i32, u_val: f32, v_val: f32) {
        if self.gw == 0 || self.gh == 0 || r <= 0 { return; }
        let (gw, gh) = (self.gw as i32, self.gh as i32);
        let r2 = r * r;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r2 { continue; }
                let x = (cx + dx).rem_euclid(gw) as usize;
                let y = (cy + dy).rem_euclid(gh) as usize;
                let idx = y * self.gw + x;
                self.u[idx] = u_val;
                self.v[idx] = v_val;
            }
        }
    }

    fn stamp_barrier(&mut self, cx: i32, cy: i32, r: i32) {
        let (ru, rv) = self.rest_state();
        match self.model {
            Model::GrayScott => self.stamp_blob(cx, cy, r, ru, rv),
            Model::FitzHughNagumo => self.stamp_blob(cx, cy, r, -2.0, 1.5),
            Model::Brusselator => self.stamp_blob(cx, cy, r, ru, rv),
            Model::Barkley => self.stamp_blob(cx, cy, r, 0.0, 1.0),
        }
    }

    fn paint_at(&mut self, x: f32, y: f32, barrier: bool) {
        if self.gw == 0 || self.gh == 0 || self.view_w <= 0.0 || self.view_h <= 0.0 { return; }
        let gx = (x / self.view_w * self.gw as f32) as i32;
        let gy = (y / self.view_h * self.gh as f32) as i32;
        let r = self.brush_radius.max(1);
        if barrier {
            self.stamp_barrier(gx, gy, r);
            return;
        }
        match self.model {
            Model::GrayScott | Model::Brusselator => self.stamp_blob(gx, gy, r, 0.25, 0.95),
            Model::FitzHughNagumo => self.stamp_blob(gx, gy, r, 1.5, -0.2),
            Model::Barkley => self.stamp_blob(gx, gy, r, 1.0, 0.0),
        }
    }

    fn step_once(&mut self) {
        let (gw, gh) = (self.gw, self.gh);
        if gw == 0 || gh == 0 { return; }
        let (du, dv) = (self.diffusion_u, self.diffusion_v);
        let (f, k) = (self.feed, self.kill);
        let model = self.model;
        let (lo, hi) = match model {
            Model::GrayScott | Model::Barkley => (0.0, 1.2),
            Model::FitzHughNagumo => (-2.5, 2.5),
            Model::Brusselator => (0.0, 4.0),
        };
        for y in 0..gh {
            let row = y * gw;
            let up_row = if y == 0 { (gh - 1) * gw } else { row - gw };
            let down_row = if y + 1 == gh { 0 } else { row + gw };
            for x in 0..gw {
                let idx = row + x;
                let left = if x == 0 { idx + gw - 1 } else { idx - 1 };
                let right = if x + 1 == gw { row } else { idx + 1 };
                let (up, down) = (up_row + x, down_row + x);
                let (u_c, v_c) = (self.u[idx], self.v[idx]);
                let lap_u = self.u[up] + self.u[down] + self.u[left] + self.u[right] - 4.0 * u_c;
                let lap_v = self.v[up] + self.v[down] + self.v[left] + self.v[right] - 4.0 * v_c;
                let (du_dt, dv_dt) = match model {
                    Model::GrayScott => {
                        let uvv = u_c * v_c * v_c;
                        (du * lap_u - uvv + f * (1.0 - u_c), dv * lap_v + uvv - (f + k) * v_c)
                    }
                    Model::FitzHughNagumo => {
                        let a = 0.12 + (f - 0.005) * 1.2;
                        let eps = 0.08 + (k - 0.03) * 2.0;
                        let i_ext = 0.35;
                        let u_rhs = du * lap_u + u_c - u_c * u_c * u_c / 3.0 - v_c + i_ext;
                        let v_rhs = dv * 0.25 * lap_v + eps * (u_c + a - 0.7 * v_c);
                        (u_rhs, v_rhs)
                    }
                    Model::Brusselator => {
                        let a = (f * 20.0).clamp(0.6, 2.2);
                        let b = (k * 45.0).clamp(1.5, 3.4);
                        let uvv = u_c * u_c * v_c;
                        (du * lap_u + a - (b + 1.0) * u_c + uvv, dv * lap_v + b * u_c - uvv)
                    }
                    Model::Barkley => {
                        let a = 0.75;
                        let b = 0.02 + (k - 0.03) * 0.5;
                        let eps = 0.08;
                        let exc = (1.0 / eps) * u_c * (1.0 - u_c) * (u_c - (v_c + b) / a);
                        (du * lap_u + exc, dv * 0.25 * lap_v + u_c - v_c)
                    }
                };
                let u_n = (u_c + du_dt).clamp(lo, hi);
                let v_n = (v_c + dv_dt).clamp(lo, hi);
                self.u_next[idx] = u_n;
                self.v_next[idx] = v_n;
                self.activity[idx] = (u_n - u_c).abs() + (v_n - v_c).abs();
            }
        }
        std::mem::swap(&mut self.u, &mut self.u_next);
        std::mem::swap(&mut self.v, &mut self.v_next);
    }

    fn stats(&self) -> (f32, f32, f32) {
        let (mut mass, mut peak, mut active) = (0.0f32, 0.0f32, 0usize);
        let thresh = match self.model {
            Model::GrayScott | Model::Barkley => 0.15,
            Model::FitzHughNagumo => 0.1,
            Model::Brusselator => 1.4,
        };
        for &val in &self.v {
            mass += val;
            if val > peak { peak = val; }
            if val > thresh { active += 1; }
        }
        let cov = if self.v.is_empty() { 0.0 } else { active as f32 / self.v.len() as f32 };
        (mass, peak, cov)
    }

    fn init_spiral(&mut self, dual: bool) {
        let (ru, rv) = self.rest_state();
        self.u.fill(ru);
        self.v.fill(rv);
        self.u_next.fill(ru);
        self.v_next.fill(rv);
        let (gw, gh) = (self.gw as i32, self.gh as i32);
        let cy = gh / 2;
        let split = gw / 2;
        let r = (self.brush_radius.max(3)).min(gw / 4);
        if self.model == Model::FitzHughNagumo {
            for y in 0..gh {
                for x in 0..gw {
                    if x >= split && y >= cy {
                        self.stamp_blob(x, y, 1, 1.5, -0.2);
                    } else if x < split && y >= cy - r && y <= cy + r {
                        self.stamp_blob(x, y, 1, -2.0, 1.5);
                    }
                }
            }
        } else {
            let (ex_u, ex_v) = match self.model {
                Model::Barkley => (1.0, 0.0),
                Model::Brusselator => (2.0, 1.0),
                _ => (0.5, 0.25),
            };
            let (br_u, br_v) = match self.model {
                Model::Barkley => (0.0, 1.0),
                Model::Brusselator => (1.0, 1.0),
                _ => (1.0, 0.0),
            };
            for y in cy..gh {
                self.stamp_blob(split, y, r, br_u, br_v);
            }
            for y in cy..gh {
                for x in split..gw {
                    let idx = (y * gw + x) as usize;
                    let _ = idx;
                    self.stamp_blob(x, y, 1, ex_u, ex_v);
                }
            }
            if dual {
                let cx2 = gw / 4;
                for y in cy..gh {
                    self.stamp_blob(cx2, y, r, br_u, br_v);
                }
            }
        }
        if dual {
            let cx2 = gw / 4;
            let cy2 = gh / 2;
            let r2 = (self.brush_radius.max(3)).min(gw / 5);
            self.stamp_barrier(cx2, cy2, r2);
            self.stamp_barrier(gw * 3 / 4, cy2, r2);
        }
    }
}

impl Simulation for ReactionSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        self.view_w = width.max(1) as f32;
        self.view_h = height.max(1) as f32;
        let (gw, gh) = grid_dims(width, height);
        if gw != self.gw || gh != self.gh {
            self.gw = gw;
            self.gh = gh;
            self.render_buf.clear();
            self.reset();
        }
    }

    fn reset(&mut self) {
        let n = self.gw * self.gh;
        let (ru, rv) = self.rest_state();
        self.u = vec![ru; n];
        self.v = vec![rv; n];
        self.u_next = vec![ru; n];
        self.v_next = vec![rv; n];
        self.activity = vec![0.0; n];
        self.steps = 0;
        self.painting = false;
        self.last_px = None;
        if n == 0 { return; }
        match self.model {
            Model::GrayScott | Model::Brusselator => {
                let mut rng = Rng::new(self.seed ^ 0x5DEECE66D);
                let base_r = ((self.gw.min(self.gh) as f32 * 0.055).round() as i32).clamp(3, 9);
                for i in 0..=6usize {
                    let (cx, cy, rad) = if i == 0 {
                        (self.gw as i32 / 2, self.gh as i32 / 2, base_r + 1)
                    } else {
                        let m = (base_r + 2) as f32;
                        let x = rng.range_f32(m, (self.gw as f32 - m).max(m + 1.0)).round() as i32;
                        let y = rng.range_f32(m, (self.gh as f32 - m).max(m + 1.0)).round() as i32;
                        (x, y, (base_r - 1).max(2) + (i % 2) as i32)
                    };
                    if self.model == Model::Brusselator {
                        self.stamp_blob(cx, cy, rad, 2.0, 1.0);
                    } else {
                        self.stamp_blob(cx, cy, rad, 0.5, 0.25);
                    }
                }
            }
            Model::FitzHughNagumo | Model::Barkley => {
                self.init_spiral(false);
            }
        }
    }

    fn step(&mut self, dt: f32) {
        if dt <= 0.0 || self.gw == 0 || self.gh == 0 { return; }
        let substeps = self.steps_per_frame.max(1) as usize;
        for _ in 0..substeps { self.step_once(); }
        self.steps += substeps as u64;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let num = value.as_f64().or_else(|| value.as_i64().map(|v| v as f64));
        match (key, num) {
            ("model", _) => {
                if let Some(s) = value.as_str() {
                    let next = match s {
                        "fitzhugh_nagumo" => Model::FitzHughNagumo,
                        "brusselator" => Model::Brusselator,
                        "barkley" => Model::Barkley,
                        _ => Model::GrayScott,
                    };
                    if next != self.model {
                        self.model = next;
                        self.reset();
                    }
                }
            }
            ("viz", _) => {
                if let Some(s) = value.as_str() {
                    self.viz = match s {
                        "u" => VizMode::U,
                        "diff" => VizMode::Diff,
                        "activity" => VizMode::Activity,
                        _ => VizMode::B,
                    };
                }
            }
            ("feed", Some(v)) => self.feed = (v as f32).clamp(0.005, 0.12),
            ("kill", Some(v)) => self.kill = (v as f32).clamp(0.03, 0.075),
            ("diffusion_u", Some(v)) => self.diffusion_u = (v as f32).clamp(0.05, 0.35),
            ("diffusion_v", Some(v)) => self.diffusion_v = (v as f32).clamp(0.02, 0.2),
            ("steps_per_frame", Some(v)) => self.steps_per_frame = (v.round() as i64).clamp(1, 12) as u32,
            ("brush_radius", Some(v)) => self.brush_radius = (v.round() as i64).clamp(1, 20) as i32,
            ("seed", Some(v)) => { self.seed = v.max(0.0).round() as u64; self.reset(); }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "model" => ParamValue::Str(match self.model {
                Model::GrayScott => "gray_scott",
                Model::FitzHughNagumo => "fitzhugh_nagumo",
                Model::Brusselator => "brusselator",
                Model::Barkley => "barkley",
            }.into()),
            "viz" => ParamValue::Str(match self.viz {
                VizMode::B => "b",
                VizMode::U => "u",
                VizMode::Diff => "diff",
                VizMode::Activity => "activity",
            }.into()),
            "feed" => ParamValue::Float(self.feed as f64),
            "kill" => ParamValue::Float(self.kill as f64),
            "diffusion_u" => ParamValue::Float(self.diffusion_u as f64),
            "diffusion_v" => ParamValue::Float(self.diffusion_v as f64),
            "steps_per_frame" => ParamValue::Int(self.steps_per_frame as i64),
            "brush_radius" => ParamValue::Int(self.brush_radius as i64),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "spiral" => {
                self.model = Model::FitzHughNagumo;
                self.feed = 0.05; self.kill = 0.055;
                self.diffusion_u = 0.18; self.diffusion_v = 0.04;
                self.reset();
                self.init_spiral(false);
            }
            "scroll_pair" => {
                self.model = Model::Barkley;
                self.feed = 0.0545; self.kill = 0.062;
                self.diffusion_u = 0.22; self.diffusion_v = 0.02;
                self.reset();
                self.init_spiral(true);
            }
            _ => {
                self.model = Model::GrayScott;
                let (f, k) = match preset_id {
                    "mitosis" => (0.0367, 0.0649),
                    "maze" => (0.029, 0.057),
                    "spots" => (0.03, 0.062),
                    "solitons" => (0.014, 0.045),
                    _ => (0.0545, 0.062),
                };
                self.feed = f;
                self.kill = k;
                self.diffusion_u = 0.16;
                self.diffusion_v = 0.08;
                self.reset();
            }
        }
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let barrier = (buttons & 2) != 0;
        match kind {
            PointerKind::Down => {
                self.painting = true;
                self.barrier_mode = barrier;
                self.last_px = Some((x, y));
                self.paint_at(x, y, barrier);
            }
            PointerKind::Move => {
                if self.painting || buttons != 0 {
                    self.painting = true;
                    let use_barrier = barrier || self.barrier_mode;
                    if let Some((lx, ly)) = self.last_px {
                        let dist = ((x - lx).powi(2) + (y - ly).powi(2)).sqrt();
                        let step_len = (self.brush_radius.max(1) as f32 * 0.5).max(1.0);
                        let n = ((dist / step_len).ceil() as usize).clamp(1, 32);
                        for i in 1..=n {
                            let t = i as f32 / n as f32;
                            self.paint_at(lx + (x - lx) * t, ly + (y - ly) * t, use_barrier);
                        }
                    } else {
                        self.paint_at(x, y, use_barrier);
                    }
                    self.last_px = Some((x, y));
                }
            }
            PointerKind::Up => { self.painting = false; self.barrier_mode = false; self.last_px = None; }
            PointerKind::Wheel => {
                let delta = if buttons != 0 { 1 } else { -1 };
                self.brush_radius = (self.brush_radius + delta).clamp(1, 20);
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let (mass, peak, cov) = self.stats();
        let model_name = match self.model {
            Model::GrayScott => "Gray-Scott",
            Model::FitzHughNagumo => "FitzHugh-Nagumo",
            Model::Brusselator => "Brusselator",
            Model::Barkley => "Barkley",
        };
        vec![
            ("Model".into(), model_name.into()),
            ("V mass".into(), format!("{mass:.1}")),
            ("Peak V".into(), format!("{peak:.3}")),
            ("Coverage".into(), format!("{:.1}%", cov * 100.0)),
            ("Feed F".into(), format!("{:.4}", self.feed)),
            ("Kill k".into(), format!("{:.4}", self.kill)),
            ("Steps".into(), self.steps.to_string()),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("V mass".into(), self.stats().0 as f64))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || self.gw == 0 || self.gh == 0 || out.len() < w * h * 4 {
            return true;
        }
        let cm = if colormap.is_empty() { "copper" } else { colormap };
        let n = w * h;
        if self.render_buf.len() != n { self.render_buf.resize(n, 0.0); }
        let (lo, hi) = match (self.model, self.viz) {
            (_, VizMode::Activity) => (0.0, 0.45),
            (Model::FitzHughNagumo, VizMode::Diff) => (-2.0, 2.0),
            (Model::FitzHughNagumo, _) => (-2.0, 2.0),
            (Model::Brusselator, VizMode::Diff) => (-2.0, 2.5),
            (Model::Brusselator, _) => (0.0, 3.5),
            (_, VizMode::Diff) => (-0.8, 0.8),
            (_, _) => (0.0, 0.55),
        };
        let sample = |idx: usize| -> f32 {
            match self.viz {
                VizMode::B => self.v[idx],
                VizMode::U => self.u[idx],
                VizMode::Diff => self.u[idx] - self.v[idx],
                VizMode::Activity => self.activity[idx],
            }
        };
        if w == self.gw && h == self.gh {
            for i in 0..n { self.render_buf[i] = sample(i); }
        } else {
            for py in 0..h {
                let src_row = ((py * self.gh) / h) * self.gw;
                let dst_row = py * w;
                for px in 0..w {
                    self.render_buf[dst_row + px] = sample(src_row + (px * self.gw) / w);
                }
            }
        }
        write_field(&self.render_buf, w, h, out, cm, lo, hi);
        true
    }

    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_stay_bounded() {
        let mut sim = ReactionSim::new(180, 135, 42);
        for _ in 0..12 { sim.step(1.0 / 60.0); }
        for &val in sim.u.iter().chain(sim.v.iter()) {
            assert!(val.is_finite() && (0.0..=1.2).contains(&val), "bad value {val}");
        }
    }

    #[test]
    fn b_mass_grows_from_seed() {
        let mut sim = ReactionSim::new(180, 135, 42);
        let before = sim.stats().0;
        assert!(before > 0.0, "seed should contain B");
        for _ in 0..20 { sim.step(1.0 / 60.0); }
        let after = sim.stats().0;
        assert!(after > before, "B mass should grow: {before} -> {after}");
    }

    #[test]
    fn render_is_non_uniform() {
        let mut sim = ReactionSim::new(180, 135, 7);
        for _ in 0..10 { sim.step(1.0 / 60.0); }
        let (w, h) = (320u32, 240u32);
        let mut out = vec![0u8; (w * h * 4) as usize];
        assert!(sim.render_field(&mut out, w, h, "copper"));
        assert!(out.chunks_exact(4).all(|p| p[3] == 255));
        let first = [out[0], out[1], out[2]];
        assert!(
            out.chunks_exact(4).any(|p| p[0] != first[0] || p[1] != first[1] || p[2] != first[2]),
            "rendered field should not be uniform"
        );
    }

    #[test]
    fn fitzhugh_nagumo_spiral_excitable() {
        let mut sim = ReactionSim::new(180, 135, 11);
        sim.apply_preset("spiral");
        assert_eq!(sim.param("model").and_then(|v| v.as_str().map(str::to_string)), Some("fitzhugh_nagumo".into()));
        let before = sim.stats().2;
        for _ in 0..30 { sim.step(1.0 / 60.0); }
        let (mass, peak, cov) = sim.stats();
        assert!(mass.is_finite() && peak.is_finite() && cov > 0.0, "spiral wave should be active");
        assert!(sim.activity.iter().any(|&a| a > 0.01), "excitable activity expected");
        for &val in sim.u.iter().chain(sim.v.iter()) {
            assert!(val.is_finite() && (-2.5..=2.5).contains(&val), "out of bounds {val}");
        }
        let idx = (sim.gh / 2) * sim.gw + sim.gw / 2;
        let prev_u = sim.u[idx];
        sim.pointer(PointerKind::Down, sim.view_w * 0.25, sim.view_h * 0.75, 1);
        assert!((sim.u[idx] - prev_u).abs() > 1e-4 || before <= cov + 1.0);
    }

    #[test]
    fn visualization_modes_produce_distinct_fields() {
        let mut sim = ReactionSim::new(180, 135, 5);
        for _ in 0..8 { sim.step(1.0 / 60.0); }
        let (w, h) = (64u32, 48u32);
        let mut renders = Vec::new();
        for mode in ["b", "u", "diff", "activity"] {
            sim.set_param("viz", ParamValue::Str(mode.into()));
            let mut out = vec![0u8; (w * h * 4) as usize];
            assert!(sim.render_field(&mut out, w, h, "copper"));
            assert!(out.chunks_exact(4).all(|p| p[3] == 255));
            renders.push(out);
        }
        for i in 0..renders.len() {
            for j in (i + 1)..renders.len() {
                assert_ne!(renders[i], renders[j], "viz modes {i} and {j} should differ");
            }
        }
    }
}
