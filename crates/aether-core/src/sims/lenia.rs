use crate::engine::{
    write_field, DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta,
    Simulation,
};
use crate::math::rng::Rng;

const INIT_MODES: &[SelectOption] = &[
    SelectOption { value: "orbium", label: "Orbium" },
    SelectOption { value: "glider", label: "Glider" },
    SelectOption { value: "multi", label: "Multi-Orbium" },
    SelectOption { value: "rings", label: "Rings" },
    SelectOption { value: "bubbles", label: "Bubbles" },
    SelectOption { value: "maze", label: "Maze" },
    SelectOption { value: "blobs", label: "Random Blobs" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("mu", "Growth Center μ", 0.02, 0.5, 0.005, 0.10),
    ParamSpec::range("sigma", "Growth Width σ", 0.005, 0.08, 0.001, 0.035),
    ParamSpec::range_unit("kernel_radius", "Kernel Radius R", 4.0, 20.0, 1.0, 13.0, "cells"),
    ParamSpec::range("dt", "Timestep dt", 0.02, 0.25, 0.005, 0.1),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::select("init_mode", "Seed Pattern", "orbium", INIT_MODES),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
    ParamSpec::range_unit("brush_radius", "Brush Radius", 2.0, 28.0, 1.0, 8.0, "cells"),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "orbium", name: "Orbium" },
    PresetSpec { id: "glider", name: "Glider" },
    PresetSpec { id: "multi_orbium", name: "Multi-Orbium" },
    PresetSpec { id: "rings", name: "Rings" },
    PresetSpec { id: "bubbles", name: "Bubbles" },
    PresetSpec { id: "maze", name: "Maze" },
];

pub struct LeniaSim {
    view_w: f32,
    view_h: f32,
    gw: usize,
    gh: usize,
    a: Vec<f32>,
    next: Vec<f32>,
    render_buf: Vec<f32>,
    kernel: Vec<(i32, i32, f32)>,
    kernel_r: i32,
    mu: f32,
    sigma: f32,
    kernel_radius: i32,
    dt: f32,
    time_scale: f32,
    seed: u64,
    init_mode: String,
    brush_radius: i32,
    step_accum: f32,
    steps: u64,
    painting: bool,
    last_px: Option<(f32, f32)>,
}

fn grid_dims(width: u32, height: u32) -> (usize, usize) {
    let aspect = width.max(1) as f32 / height.max(1) as f32;
    if aspect >= 1.0 {
        (150, ((150.0 / aspect).round() as usize).clamp(32, 150))
    } else {
        (((150.0 * aspect).round() as usize).clamp(32, 150), 150)
    }
}

impl LeniaSim {
    pub const META: SimMeta = SimMeta {
        id: "lenia",
        name: "Lenia Continuous Automata",
        category: "Patterns",
        description: "2D Lenia continuous cellular automata. A normalized radial ring kernel is convolved with the life field under toroidal boundaries, and a Gaussian growth function drives smooth self-organizing patterns. Paint life with the pointer.",
        equation: "A(t+1) = clamp(A + dt * (2*exp(-((K*A - mu)/sigma)^2) - 1), 0, 1)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let (gw, gh) = grid_dims(width, height);
        let n = gw * gh;
        let mut sim = Self {
            view_w: width.max(1) as f32,
            view_h: height.max(1) as f32,
            gw,
            gh,
            a: vec![0.0; n],
            next: vec![0.0; n],
            render_buf: Vec::new(),
            kernel: Vec::new(),
            kernel_r: 0,
            mu: 0.10,
            sigma: 0.035,
            kernel_radius: 13,
            dt: 0.1,
            time_scale: 1.0,
            seed,
            init_mode: "orbium".into(),
            brush_radius: 8,
            step_accum: 0.0,
            steps: 0,
            painting: false,
            last_px: None,
        };
        sim.rebuild_kernel();
        sim.reset();
        sim
    }

    fn rebuild_kernel(&mut self) {
        let r = self.kernel_radius.clamp(4, 20);
        if r == self.kernel_r && !self.kernel.is_empty() {
            return;
        }
        self.kernel_r = r;
        let rf = r as f32;
        let peak = rf * 0.5;
        let width = (rf * 0.15).max(0.8);
        let mut raw: Vec<(i32, i32, f32)> = Vec::new();
        let mut sum = 0.0f32;
        for dy in -r..=r {
            for dx in -r..=r {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d > rf {
                    continue;
                }
                let t = (d - peak) / width;
                let w = (-t * t).exp();
                if w > 1e-4 {
                    raw.push((dx, dy, w));
                    sum += w;
                }
            }
        }
        if sum <= 0.0 {
            raw.push((0, 0, 1.0));
            sum = 1.0;
        }
        for item in &mut raw {
            item.2 /= sum;
        }
        self.kernel = raw;
    }

    fn stamp_disk(&mut self, cx: i32, cy: i32, radius: f32, value: f32) {
        if self.gw == 0 || self.gh == 0 || radius <= 0.0 {
            return;
        }
        let r = radius.ceil() as i32;
        let r2 = radius * radius;
        let (gw, gh) = (self.gw as i32, self.gh as i32);
        for dy in -r..=r {
            for dx in -r..=r {
                let d2 = (dx * dx + dy * dy) as f32;
                if d2 > r2 {
                    continue;
                }
                let x = (cx + dx).rem_euclid(gw) as usize;
                let y = (cy + dy).rem_euclid(gh) as usize;
                let idx = y * self.gw + x;
                let falloff = 1.0 - 0.35 * (d2 / r2);
                self.a[idx] = (self.a[idx] + value * falloff).clamp(0.0, 1.0);
            }
        }
    }

    fn stamp_ring(&mut self, cx: i32, cy: i32, mid_r: f32, thick: f32, mod_amp: f32, phase: f32) {
        if self.gw == 0 || self.gh == 0 || mid_r <= 0.0 {
            return;
        }
        let outer = (mid_r + thick + 1.0).ceil() as i32;
        let inner = (mid_r - thick - 1.0).max(0.0);
        let (gw, gh) = (self.gw as i32, self.gh as i32);
        for dy in -outer..=outer {
            for dx in -outer..=outer {
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d < inner || d > mid_r + thick {
                    continue;
                }
                let theta = (dy as f32).atan2(dx as f32);
                let target = mid_r * (1.0 + mod_amp * (theta + phase).cos());
                let diff = (d - target) / thick.max(0.8);
                let val = (-diff * diff).exp();
                if val < 0.05 {
                    continue;
                }
                let x = (cx + dx).rem_euclid(gw) as usize;
                let y = (cy + dy).rem_euclid(gh) as usize;
                let idx = y * self.gw + x;
                self.a[idx] = (self.a[idx] + val).clamp(0.0, 1.0);
            }
        }
    }

    fn seed_layout(&mut self) {
        let n = self.gw * self.gh;
        self.a.clear();
        self.a.resize(n, 0.0);
        self.next.clear();
        self.next.resize(n, 0.0);
        self.step_accum = 0.0;
        self.steps = 0;
        self.painting = false;
        self.last_px = None;
        if n == 0 {
            return;
        }
        let (gw, gh) = (self.gw as i32, self.gh as i32);
        let r = self.kernel_radius as f32;
        let base = (r * 0.5).clamp(2.0, 14.0);
        let thick = (r * 0.22).clamp(1.1, 3.5);
        let mut rng = Rng::new(self.seed ^ 0x4C454E4941);
        match self.init_mode.as_str() {
            "glider" => {
                self.stamp_ring(gw / 2, gh / 2, base * 1.05, thick, 0.22, 0.0);
                self.stamp_disk(gw / 2 + (base * 0.55) as i32, gh / 2, thick * 1.4, 0.85);
            }
            "multi" => {
                let count = 5;
                for i in 0..count {
                    let fx = 0.18 + 0.64 * (i as f32 / (count - 1) as f32);
                    let fy = if i % 2 == 0 { 0.35 } else { 0.65 };
                    let cx = (gw as f32 * fx).round() as i32 + rng.range_f32(-4.0, 4.0) as i32;
                    let cy = (gh as f32 * fy).round() as i32 + rng.range_f32(-4.0, 4.0) as i32;
                    let phase = rng.range_f32(0.0, std::f32::consts::TAU);
                    self.stamp_ring(cx, cy, base, thick, 0.18, phase);
                }
            }
            "rings" => {
                let mut rad = base * 0.75;
                for i in 0..4 {
                    let cx = gw / 2 + (i as f32 * 1.7).sin() as i32 * 3;
                    let cy = gh / 2 + (i as f32 * 2.3).cos() as i32 * 3;
                    self.stamp_ring(cx, cy, rad, thick, 0.12, i as f32 * 1.3);
                    rad += base * 0.75;
                }
            }
            "bubbles" => {
                let count = 14;
                for _ in 0..count {
                    let cx = rng.range_f32(0.1, 0.9) as f32 * gw as f32;
                    let cy = rng.range_f32(0.1, 0.9) as f32 * gh as f32;
                    let rad = base * rng.range_f32(0.35, 0.85);
                    self.stamp_disk(cx as i32, cy as i32, rad, 0.9);
                }
            }
            "maze" => {
                let step = (r * 1.15).round().max(5.0) as i32;
                let stroke = (r * 0.28).round().clamp(1.5, 3.5) as i32;
                let mut y = gh / 6;
                let mut row = 0;
                while y < gh - gh / 6 {
                    if row % 2 == 0 {
                        for x in (gw / 8)..(gw - gw / 8) {
                            for oy in -stroke..=stroke {
                                let yy = (y + oy).rem_euclid(gh) as usize;
                                self.a[yy * self.gw + x as usize] = 1.0;
                            }
                        }
                    } else {
                        let x0 = gw / 8;
                        let x1 = gw - gw / 8;
                        for x in (x0..x1).step_by(2) {
                            if rng.next_f32() > 0.22 {
                                for oy in -stroke..=stroke {
                                    let yy = (y + oy).rem_euclid(gh) as usize;
                                    self.a[yy * self.gw + x as usize] = 1.0;
                                }
                            }
                        }
                    }
                    y += step;
                    row += 1;
                }
            }
            "blobs" => {
                let count = 8;
                for _ in 0..count {
                    let cx = rng.range_f32(0.12, 0.88) * gw as f32;
                    let cy = rng.range_f32(0.12, 0.88) * gh as f32;
                    let rad = base * rng.range_f32(0.45, 0.9);
                    if rng.next_f32() < 0.5 {
                        self.stamp_ring(cx as i32, cy as i32, rad, thick, 0.15, rng.range_f32(0.0, 6.28));
                    } else {
                        self.stamp_disk(cx as i32, cy as i32, rad, 0.95);
                    }
                }
            }
            _ => {
                self.stamp_ring(gw / 2, gh / 2, base, thick, 0.16, 0.0);
            }
        }
    }

    fn step_once(&mut self) {
        let (gw, gh) = (self.gw, self.gh);
        if gw == 0 || gh == 0 || self.kernel.is_empty() {
            return;
        }
        let (mu, sigma, dt) = (self.mu, self.sigma.max(1e-4), self.dt);
        let inv_sigma = 1.0 / sigma;
        let (gwi, ghi) = (gw as i32, gh as i32);
        for y in 0..gh {
            let row = y * gw;
            for x in 0..gw {
                let mut u = 0.0f32;
                for &(dx, dy, w) in &self.kernel {
                    let sx = (x as i32 + dx).rem_euclid(gwi) as usize;
                    let sy = (y as i32 + dy).rem_euclid(ghi) as usize;
                    u += w * self.a[sy * gw + sx];
                }
                let t = (u - mu) * inv_sigma;
                let growth = 2.0 * (-t * t).exp() - 1.0;
                let val = self.a[row + x] + dt * growth;
                self.next[row + x] = val.clamp(0.0, 1.0);
            }
        }
        std::mem::swap(&mut self.a, &mut self.next);
    }

    fn paint_at(&mut self, x: f32, y: f32) {
        if self.gw == 0 || self.gh == 0 || self.view_w <= 0.0 || self.view_h <= 0.0 {
            return;
        }
        let gx = (x / self.view_w * self.gw as f32) as i32;
        let gy = (y / self.view_h * self.gh as f32) as i32;
        let rad = self.brush_radius.max(1) as f32;
        self.stamp_disk(gx, gy, rad, 1.0);
    }

    fn stats(&self) -> (f64, f32, f32, f32, f32, f32) {
        let (mut mass, mut peak, mut active) = (0.0f64, 0.0f32, 0usize);
        let (mut sum_x, mut sum_y) = (0.0f64, 0.0f64);
        let (gw, gh) = (self.gw.max(1), self.gh.max(1));
        for y in 0..self.gh {
            let row = y * self.gw;
            for x in 0..self.gw {
                let v = self.a[row + x];
                mass += v as f64;
                if v > peak {
                    peak = v;
                }
                if v > 0.1 {
                    active += 1;
                }
                sum_x += x as f64 * v as f64;
                sum_y += y as f64 * v as f64;
            }
        }
        let frac = if self.a.is_empty() {
            0.0
        } else {
            active as f32 / self.a.len() as f32
        };
        let (cx, cy) = if mass > 1e-9 {
            ((sum_x / mass / gw as f64) as f32, (sum_y / mass / gh as f64) as f32)
        } else {
            (0.5, 0.5)
        };
        let mut entropy = 0.0f32;
        if mass > 1e-9 {
            for &v in &self.a {
                if v > 1e-6 {
                    let p = v as f64 / mass;
                    entropy -= (p * p.ln()) as f32;
                }
            }
        }
        (mass, peak, frac, cx, cy, entropy)
    }
}

impl Simulation for LeniaSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.view_w = width.max(1) as f32;
        self.view_h = height.max(1) as f32;
        let (gw, gh) = grid_dims(width, height);
        if gw != self.gw || gh != self.gh {
            self.gw = gw;
            self.gh = gh;
            self.render_buf.clear();
            self.seed_layout();
        }
    }

    fn reset(&mut self) {
        self.seed_layout();
    }

    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 || self.gw == 0 || self.gh == 0 {
            return;
        }
        self.step_accum += (dt.clamp(0.0, 0.05) * 60.0) * self.time_scale;
        let substeps = (self.step_accum.floor() as i64).clamp(0, 8) as usize;
        self.step_accum -= substeps as f32;
        if self.step_accum > 2.0 {
            self.step_accum = 2.0;
        }
        for _ in 0..substeps {
            self.step_once();
        }
        self.steps += substeps as u64;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "mu" => {
                if let Some(v) = value.as_f64() {
                    self.mu = (v as f32).clamp(0.02, 0.5);
                }
            }
            "sigma" => {
                if let Some(v) = value.as_f64() {
                    self.sigma = (v as f32).clamp(0.005, 0.08);
                }
            }
            "kernel_radius" => {
                if let Some(v) = value.as_f64() {
                    let r = (v.round() as i64).clamp(4, 20) as i32;
                    if r != self.kernel_radius {
                        self.kernel_radius = r;
                        self.rebuild_kernel();
                    }
                }
            }
            "dt" => {
                if let Some(v) = value.as_f64() {
                    self.dt = (v as f32).clamp(0.02, 0.25);
                }
            }
            "time_scale" => {
                if let Some(v) = value.as_f64() {
                    self.time_scale = (v as f32).clamp(0.1, 4.0);
                }
            }
            "seed" => {
                if let Some(v) = value.as_f64() {
                    self.seed = v.max(0.0).round() as u64;
                    self.seed_layout();
                }
            }
            "init_mode" => {
                if let Some(s) = value.as_str() {
                    self.init_mode = s.to_string();
                    self.seed_layout();
                }
            }
            "brush_radius" => {
                if let Some(v) = value.as_f64() {
                    self.brush_radius = (v.round() as i64).clamp(2, 28) as i32;
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "mu" => ParamValue::Float(self.mu as f64),
            "sigma" => ParamValue::Float(self.sigma as f64),
            "kernel_radius" => ParamValue::Int(self.kernel_radius as i64),
            "dt" => ParamValue::Float(self.dt as f64),
            "time_scale" => ParamValue::Float(self.time_scale as f64),
            "seed" => ParamValue::Int(self.seed as i64),
            "init_mode" => ParamValue::Str(self.init_mode.clone()),
            "brush_radius" => ParamValue::Int(self.brush_radius as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.mu = 0.10;
        self.sigma = 0.035;
        self.kernel_radius = 13;
        self.dt = 0.1;
        self.time_scale = 1.0;
        self.brush_radius = 8;
        self.init_mode = match preset_id {
            "glider" => {
                self.mu = 0.11;
                self.sigma = 0.035;
                self.dt = 0.1;
                "glider"
            }
            "multi_orbium" => "multi",
            "rings" => {
                self.mu = 0.10;
                self.sigma = 0.04;
                self.kernel_radius = 12;
                "rings"
            }
            "bubbles" => {
                self.mu = 0.11;
                self.sigma = 0.04;
                self.kernel_radius = 11;
                self.dt = 0.12;
                "bubbles"
            }
            "maze" => {
                self.mu = 0.12;
                self.sigma = 0.04;
                self.kernel_radius = 9;
                self.dt = 0.12;
                "maze"
            }
            _ => "orbium",
        }
        .to_string();
        self.rebuild_kernel();
        self.seed_layout();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                self.painting = true;
                self.last_px = Some((x, y));
                self.paint_at(x, y);
            }
            PointerKind::Move => {
                if self.painting || buttons != 0 {
                    self.painting = true;
                    if let Some((lx, ly)) = self.last_px {
                        let dist = ((x - lx).powi(2) + (y - ly).powi(2)).sqrt();
                        let step_len = (self.brush_radius.max(1) as f32 * 0.5).max(1.0);
                        let n = ((dist / step_len).ceil() as usize).clamp(1, 32);
                        for i in 1..=n {
                            let t = i as f32 / n as f32;
                            self.paint_at(lx + (x - lx) * t, ly + (y - ly) * t);
                        }
                    } else {
                        self.paint_at(x, y);
                    }
                    self.last_px = Some((x, y));
                }
            }
            PointerKind::Up => {
                self.painting = false;
                self.last_px = None;
            }
            PointerKind::Wheel => {
                let delta = if buttons != 0 { 1 } else { -1 };
                self.brush_radius = (self.brush_radius + delta).clamp(2, 28);
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let (mass, peak, frac, cx, cy, entropy) = self.stats();
        vec![
            ("Biomass".into(), format!("{mass:.1}")),
            ("Max Value".into(), format!("{peak:.3}")),
            ("Active".into(), format!("{:.1}%", frac * 100.0)),
            ("Entropy".into(), format!("{entropy:.2}")),
            ("Center of Mass".into(), format!("({:.2}, {:.2})", cx, cy)),
            ("Kernel R".into(), format!("{}", self.kernel_radius)),
            ("Steps".into(), self.steps.to_string()),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Biomass".into(), self.stats().0))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || self.gw == 0 || self.gh == 0 || out.len() < w * h * 4 {
            return true;
        }
        let cm = if colormap.is_empty() { "copper" } else { colormap };
        if w == self.gw && h == self.gh {
            write_field(&self.a, w, h, out, cm, 0.0, 1.0);
        } else {
            let n = w * h;
            if self.render_buf.len() != n {
                self.render_buf.resize(n, 0.0);
            }
            for py in 0..h {
                let src_row = ((py * self.gh) / h) * self.gw;
                let dst_row = py * w;
                for px in 0..w {
                    self.render_buf[dst_row + px] = self.a[src_row + (px * self.gw) / w];
                }
            }
            write_field(&self.render_buf, w, h, out, cm, 0.0, 1.0);
        }
        true
    }

    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn biomass_stays_bounded() {
        let mut sim = LeniaSim::new(150, 120, 42);
        for _ in 0..60 {
            sim.step(1.0 / 60.0);
            for &v in &sim.a {
                assert!(v.is_finite() && (0.0..=2.0).contains(&v), "bad value {v}");
            }
        }
        assert!(sim.stats().0 > 0.0);
    }

    #[test]
    fn pattern_persists_and_moves_from_seed() {
        let mut sim = LeniaSim::new(150, 120, 7);
        let before_mass = sim.stats().0;
        let (cx0, cy0) = (sim.stats().3, sim.stats().4);
        assert!(before_mass > 10.0, "seed should contain life");
        for _ in 0..40 {
            sim.step(1.0 / 60.0);
        }
        let after_mass = sim.stats().0;
        let (cx1, cy1) = (sim.stats().3, sim.stats().4);
        assert!(after_mass > before_mass * 0.2, "pattern died out: {before_mass} -> {after_mass}");
        let moved = (cx1 - cx0).abs() + (cy1 - cy0).abs();
        assert!(moved > 1e-4, "center of mass should shift: {moved}");
    }

    #[test]
    fn render_is_non_uniform() {
        let mut sim = LeniaSim::new(150, 120, 9);
        for _ in 0..10 {
            sim.step(1.0 / 60.0);
        }
        let (w, h) = (300u32, 240u32);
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
    fn presets_and_controls_apply() {
        let mut sim = LeniaSim::new(150, 120, 42);
        for preset in ["orbium", "glider", "multi_orbium", "rings", "bubbles", "maze"] {
            sim.apply_preset(preset);
            for _ in 0..5 {
                sim.step(1.0 / 60.0);
            }
            assert!(sim.stats().0 > 0.0, "preset {preset} has no biomass");
            assert!(sim.primary_metric().is_some());
            assert!(sim.metrics().len() >= 4);
        }
        sim.set_param("mu", ParamValue::Float(0.2));
        sim.set_param("sigma", ParamValue::Float(0.02));
        sim.set_param("kernel_radius", ParamValue::Float(11.0));
        sim.set_param("dt", ParamValue::Float(0.08));
        sim.set_param("time_scale", ParamValue::Float(1.5));
        sim.set_param("brush_radius", ParamValue::Float(10.0));
        sim.set_param("init_mode", ParamValue::Str("blobs".into()));
        sim.set_param("seed", ParamValue::Float(99.0));
        assert_eq!(sim.param("kernel_radius"), Some(ParamValue::Int(11)));
        assert_eq!(sim.param("init_mode"), Some(ParamValue::Str("blobs".into())));
        sim.pointer(PointerKind::Down, 60.0, 60.0, 1);
        sim.pointer(PointerKind::Move, 90.0, 70.0, 1);
        sim.pointer(PointerKind::Up, 90.0, 70.0, 0);
        sim.step(1.0 / 60.0);
    }
}
