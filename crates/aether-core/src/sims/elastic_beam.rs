use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("stiffness", "Bending Stiffness", 0.1, 12.0, 0.1, 2.5),
    ParamSpec::range("compression", "Compression", 0.0, 0.6, 0.01, 0.0),
    ParamSpec::range("damping", "Damping", 0.0, 0.4, 0.01, 0.04),
    ParamSpec::range("gravity", "Gravity", 0.0, 1500.0, 25.0, 500.0),
    ParamSpec::range("drive_amp", "Drive Amp", 0.0, 60.0, 1.0, 0.0),
    ParamSpec::range("drive_freq", "Drive Freq", 0.2, 4.0, 0.05, 1.0),
    ParamSpec::range("node_count", "Nodes", 12.0, 64.0, 1.0, 36.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 2.5, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset Beam"),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "cantilever_sag", name: "Cantilever Sag" },
    PresetSpec { id: "buckling_column", name: "Buckling Column" },
    PresetSpec { id: "bridge_span", name: "Bridge Span" },
    PresetSpec { id: "driven_oscillator", name: "Driven Oscillator" },
    PresetSpec { id: "snap_arch", name: "Snap Arch" },
];

pub struct ElasticBeamSim {
    width: u32,
    height: u32,
    seed: u64,
    preset: String,
    stiffness: f64,
    compression: f64,
    damping: f64,
    gravity: f64,
    drive_amp: f64,
    drive_freq: f64,
    node_count: usize,
    time_scale: f64,
    pos: Vec<[f64; 2]>,
    prev: Vec<[f64; 2]>,
    initial_pos: Vec<[f64; 2]>,
    accel: Vec<[f64; 2]>,
    rest_len: f64,
    base_anchor: [f64; 2],
    end_anchor: [f64; 2],
    fixed_start: bool,
    fixed_end: bool,
    drag_idx: Option<usize>,
    drag_target: [f64; 2],
    time: f64,
    steps: u64,
}

impl ElasticBeamSim {
    pub const META: SimMeta = SimMeta {
        id: "elastic_beam",
        name: "Elastic Beam Buckling",
        category: "Mechanics",
        description: "Large-deflection discrete elastic rod (elastica) with bending stiffness, inextensible segment constraints, gravity, end compression, base drive and pointer dragging. Shows cantilever sag, Euler buckling, bridge sag and snap-through arches.",
        equation: "ρ A ü = ∂/∂x(EI ∂²u/∂x²) + ρ A g,  |p_{i+1} - p_i| = L0",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed },
            preset: "cantilever_sag".into(),
            stiffness: 2.5,
            compression: 0.0,
            damping: 0.04,
            gravity: 500.0,
            drive_amp: 0.0,
            drive_freq: 1.0,
            node_count: 36,
            time_scale: 1.0,
            pos: Vec::new(),
            prev: Vec::new(),
            initial_pos: Vec::new(),
            accel: Vec::new(),
            rest_len: 15.0,
            base_anchor: [0.0, 0.0],
            end_anchor: [0.0, 0.0],
            fixed_start: true,
            fixed_end: false,
            drag_idx: None,
            drag_target: [0.0, 0.0],
            time: 0.0,
            steps: 0,
        };
        sim.apply_preset("cantilever_sag");
        sim.seed = seed.max(1);
        sim
    }

    fn build_initial(&mut self) {
        let n = self.node_count.clamp(12, 64);
        let w = self.width as f64;
        let h = self.height as f64;
        self.pos.clear();
        self.prev.clear();
        self.initial_pos.clear();
        self.accel.clear();
        self.pos.resize(n, [0.0, 0.0]);
        self.prev.resize(n, [0.0, 0.0]);
        self.accel.resize(n, [0.0, 0.0]);
        self.fixed_start = true;
        self.fixed_end = false;
        match self.preset.as_str() {
            "buckling_column" => {
                let x0 = w * 0.22;
                let y0 = h * 0.5;
                let span0 = w * 0.56;
                self.rest_len = span0 / (n - 1) as f64;
                let span = span0 * (1.0 - self.compression.clamp(0.0, 0.6));
                self.base_anchor = [x0, y0];
                self.end_anchor = [x0 + span, y0];
                self.fixed_end = true;
                let amp = 0.6 + (self.seed % 7) as f64 * 0.1;
                for i in 0..n {
                    let t = i as f64 / (n - 1) as f64;
                    let pert = if i == 0 || i + 1 == n { 0.0 } else { (std::f64::consts::PI * t).sin() * amp };
                    self.pos[i] = [x0 + t * span, y0 + pert];
                }
            }
            "bridge_span" => {
                let x0 = w * 0.18;
                let x1 = w * 0.82;
                let y0 = h * 0.30;
                self.rest_len = (x1 - x0) / (n - 1) as f64;
                self.base_anchor = [x0, y0];
                self.end_anchor = [x1, y0];
                self.fixed_end = true;
                for i in 0..n {
                    let t = i as f64 / (n - 1) as f64;
                    self.pos[i] = [x0 + t * (x1 - x0), y0];
                }
            }
            "snap_arch" => {
                let x0 = w * 0.22;
                let x1 = w * 0.78;
                let y0 = h * 0.72;
                let arch = h * 0.30;
                self.base_anchor = [x0, y0];
                self.end_anchor = [x1, y0];
                self.fixed_end = true;
                let mut len = 0.0;
                let mut prev_p = [x0, y0];
                for i in 0..n {
                    let t = i as f64 / (n - 1) as f64;
                    let p = [x0 + t * (x1 - x0), y0 - arch * (std::f64::consts::PI * t).sin()];
                    if i > 0 { len += ((p[0] - prev_p[0]).powi(2) + (p[1] - prev_p[1]).powi(2)).sqrt(); }
                    prev_p = p;
                    self.pos[i] = p;
                }
                self.rest_len = len / (n - 1) as f64;
            }
            "driven_oscillator" => {
                let x0 = w * 0.18;
                let y0 = h * 0.5;
                let span = w * 0.60;
                self.rest_len = span / (n - 1) as f64;
                self.base_anchor = [x0, y0];
                for i in 0..n { self.pos[i] = [x0 + i as f64 * self.rest_len, y0]; }
            }
            _ => {
                let x0 = w * 0.16;
                let y0 = h * 0.42;
                let span = w * 0.66;
                self.rest_len = span / (n - 1) as f64;
                self.base_anchor = [x0, y0];
                for i in 0..n { self.pos[i] = [x0 + i as f64 * self.rest_len, y0]; }
            }
        }
        self.pos[0] = self.base_anchor;
        if self.fixed_end { self.pos[n - 1] = self.end_anchor; }
        self.prev.copy_from_slice(&self.pos);
        self.initial_pos = self.pos.clone();
        self.time = 0.0;
        self.steps = 0;
        self.drag_idx = None;
    }

    fn substep(&mut self, h: f64) {
        let n = self.pos.len();
        if n < 3 || h <= 0.0 { return; }
        if self.drive_amp > 0.0 {
            let off = self.drive_amp * (std::f64::consts::TAU * self.drive_freq * self.time).sin();
            self.pos[0] = [self.base_anchor[0], self.base_anchor[1] + off];
            self.prev[0] = self.pos[0];
        }
        for a in self.accel.iter_mut() { *a = [0.0, 0.0]; }
        for i in 0..n { self.accel[i][1] += self.gravity; }
        let kb = self.stiffness * 45.0;
        for i in 1..n - 1 {
            let d = [
                self.pos[i - 1][0] - 2.0 * self.pos[i][0] + self.pos[i + 1][0],
                self.pos[i - 1][1] - 2.0 * self.pos[i][1] + self.pos[i + 1][1],
            ];
            self.accel[i][0] += 2.0 * kb * d[0];
            self.accel[i][1] += 2.0 * kb * d[1];
            self.accel[i - 1][0] -= kb * d[0];
            self.accel[i - 1][1] -= kb * d[1];
            self.accel[i + 1][0] -= kb * d[0];
            self.accel[i + 1][1] -= kb * d[1];
        }
        let damp = (1.0 - self.damping * 0.5).clamp(0.5, 1.0);
        let dt2 = h * h;
        for i in 0..n {
            let fixed = (i == 0 && self.fixed_start) || (i + 1 == n && self.fixed_end) || self.drag_idx == Some(i);
            if fixed { continue; }
            let vx = (self.pos[i][0] - self.prev[i][0]) * damp;
            let vy = (self.pos[i][1] - self.prev[i][1]) * damp;
            let nx = (self.pos[i][0] + vx + self.accel[i][0] * dt2).clamp(-40.0, self.width as f64 + 40.0);
            let ny = (self.pos[i][1] + vy + self.accel[i][1] * dt2).clamp(-40.0, self.height as f64 + 40.0);
            self.prev[i] = self.pos[i];
            self.pos[i] = [nx, ny];
        }
        for _ in 0..4 {
            for i in 0..n - 1 {
                let dx = self.pos[i + 1][0] - self.pos[i][0];
                let dy = self.pos[i + 1][1] - self.pos[i][1];
                let len = (dx * dx + dy * dy).sqrt();
                if len < 1e-9 { continue; }
                let diff = (len - self.rest_len) / len;
                let fix0 = (i == 0 && self.fixed_start) || self.drag_idx == Some(i);
                let fix1 = (i + 1 == n - 1 && self.fixed_end) || self.drag_idx == Some(i + 1);
                if fix0 && fix1 { continue; }
                if fix0 {
                    self.pos[i + 1][0] -= dx * diff;
                    self.pos[i + 1][1] -= dy * diff;
                } else if fix1 {
                    self.pos[i][0] += dx * diff;
                    self.pos[i][1] += dy * diff;
                } else {
                    self.pos[i][0] += 0.5 * dx * diff;
                    self.pos[i][1] += 0.5 * dy * diff;
                    self.pos[i + 1][0] -= 0.5 * dx * diff;
                    self.pos[i + 1][1] -= 0.5 * dy * diff;
                }
            }
        }
        self.time += h;
    }

    fn max_deflection(&self) -> f64 {
        let mut m = 0.0f64;
        for (p, q) in self.pos.iter().zip(self.initial_pos.iter()) {
            let d = ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
            if d > m { m = d; }
        }
        m
    }

    fn max_curvature(&self) -> f64 {
        let n = self.pos.len();
        let mut m = 0.0f64;
        for i in 1..n - 1 {
            let dx = self.pos[i - 1][0] - 2.0 * self.pos[i][0] + self.pos[i + 1][0];
            let dy = self.pos[i - 1][1] - 2.0 * self.pos[i][1] + self.pos[i + 1][1];
            let k = (dx * dx + dy * dy).sqrt() / self.rest_len.max(1e-6);
            if k > m { m = k; }
        }
        m
    }

    fn mode_number(&self) -> usize {
        let n = self.pos.len();
        let mut last_sign = 0i32;
        let mut changes = 0usize;
        let thresh = 0.02 * self.rest_len;
        for i in 1..n - 1 {
            let dy = self.pos[i - 1][1] - 2.0 * self.pos[i][1] + self.pos[i + 1][1];
            if dy.abs() < thresh { continue; }
            let s = if dy > 0.0 { 1 } else { -1 };
            if last_sign != 0 && s != last_sign { changes += 1; }
            last_sign = s;
        }
        changes + 1
    }

    fn total_energy(&self) -> f64 {
        let n = self.pos.len();
        let kb = self.stiffness * 45.0;
        let mut e = 0.0f64;
        for i in 1..n - 1 {
            let dx = self.pos[i - 1][0] - 2.0 * self.pos[i][0] + self.pos[i + 1][0];
            let dy = self.pos[i - 1][1] - 2.0 * self.pos[i][1] + self.pos[i + 1][1];
            e += 0.5 * kb * (dx * dx + dy * dy);
        }
        for i in 0..n {
            let vx = self.pos[i][0] - self.prev[i][0];
            let vy = self.pos[i][1] - self.prev[i][1];
            e += 0.5 * (vx * vx + vy * vy) * 3600.0;
        }
        if e.is_finite() { e } else { 0.0 }
    }
}

impl Simulation for ElasticBeamSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
        self.build_initial();
    }
    fn reset(&mut self) { self.build_initial(); }
    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 { return; }
        let total = (dt as f64).clamp(0.0, 0.05) * self.time_scale;
        let sub = 4usize;
        let h = total / sub as f64;
        if h <= 0.0 { return; }
        for _ in 0..sub { self.substep(h); }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            "stiffness" => if let Some(v) = value.as_f64() { self.stiffness = v.clamp(0.1, 12.0); },
            "compression" => if let Some(v) = value.as_f64() {
                self.compression = v.clamp(0.0, 0.6);
                if self.preset == "buckling_column" && self.pos.len() >= 2 {
                    let n = self.pos.len();
                    let span0 = self.width as f64 * 0.56;
                    let span = span0 * (1.0 - self.compression);
                    self.end_anchor[0] = self.base_anchor[0] + span;
                    self.pos[n - 1] = self.end_anchor;
                    self.prev[n - 1] = self.end_anchor;
                }
            },
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 0.4); },
            "gravity" => if let Some(v) = value.as_f64() { self.gravity = v.clamp(0.0, 1500.0); },
            "drive_amp" => if let Some(v) = value.as_f64() { self.drive_amp = v.clamp(0.0, 60.0); },
            "drive_freq" => if let Some(v) = value.as_f64() { self.drive_freq = v.clamp(0.2, 4.0); },
            "node_count" => if let Some(v) = value.as_f64() {
                self.node_count = v.round().clamp(12.0, 64.0) as usize;
                self.build_initial();
            },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 2.5); },
            "seed" => if let Some(v) = value.as_f64() { self.seed = v.round().max(1.0) as u64; self.build_initial(); },
            "reset" => self.build_initial(),
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "stiffness" => ParamValue::Float(self.stiffness),
            "compression" => ParamValue::Float(self.compression),
            "damping" => ParamValue::Float(self.damping),
            "gravity" => ParamValue::Float(self.gravity),
            "drive_amp" => ParamValue::Float(self.drive_amp),
            "drive_freq" => ParamValue::Float(self.drive_freq),
            "node_count" => ParamValue::Int(self.node_count as i64),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.stiffness = 2.5;
        self.compression = 0.0;
        self.damping = 0.04;
        self.gravity = 500.0;
        self.drive_amp = 0.0;
        self.drive_freq = 1.0;
        self.node_count = 36;
        self.time_scale = 1.0;
        self.preset = preset_id.to_string();
        match preset_id {
            "buckling_column" => { self.stiffness = 2.0; self.compression = 0.35; self.damping = 0.02; self.gravity = 0.0; }
            "bridge_span" => { self.stiffness = 3.0; self.damping = 0.05; self.gravity = 700.0; }
            "driven_oscillator" => { self.damping = 0.02; self.gravity = 200.0; self.drive_amp = 18.0; self.drive_freq = 1.2; }
            "snap_arch" => { self.stiffness = 1.6; self.damping = 0.03; self.gravity = 400.0; }
            "cantilever_sag" => {}
            _ => { self.preset = "cantilever_sag".into(); }
        }
        self.build_initial();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if !x.is_finite() || !y.is_finite() { return; }
        match kind {
            PointerKind::Down => {
                let (px, py) = (x as f64, y as f64);
                let mut best: Option<usize> = None;
                let mut best_d = 55.0f64 * 55.0;
                for (i, p) in self.pos.iter().enumerate() {
                    let d = (p[0] - px).powi(2) + (p[1] - py).powi(2);
                    if d < best_d { best_d = d; best = Some(i); }
                }
                if let Some(i) = best {
                    self.drag_idx = Some(i);
                    self.drag_target = [px, py];
                    self.pos[i] = self.drag_target;
                }
            }
            PointerKind::Move => {
                if buttons != 0 {
                    if let Some(i) = self.drag_idx {
                        self.drag_target = [x as f64, y as f64];
                        self.pos[i] = self.drag_target;
                        self.prev[i] = self.drag_target;
                    }
                }
            }
            PointerKind::Up => { self.drag_idx = None; }
            PointerKind::Wheel => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let n = self.pos.len();
        let span0 = self.rest_len * (n.saturating_sub(1)) as f64;
        let span = if n >= 2 {
            ((self.pos[n - 1][0] - self.pos[0][0]).powi(2) + (self.pos[n - 1][1] - self.pos[0][1]).powi(2)).sqrt()
        } else { 0.0 };
        let shortening = (span0 - span).max(0.0);
        vec![
            ("Max Deflection".into(), format!("{:.2} px", self.max_deflection())),
            ("End Shortening".into(), format!("{:.2} px", shortening)),
            ("Max Curvature".into(), format!("{:.3}", self.max_curvature())),
            ("Energy".into(), format!("{:.2}", self.total_energy())),
            ("Mode".into(), format!("{}", self.mode_number())),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Max Deflection".into(), self.max_deflection())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, _width: u32, _height: u32) -> bool {
        dl.background = [0.030, 0.036, 0.048];
        let n = self.pos.len();
        if n < 2 { return false; }
        for i in 0..n - 1 {
            dl.line(
                self.initial_pos[i][0] as f32, self.initial_pos[i][1] as f32,
                self.initial_pos[i + 1][0] as f32, self.initial_pos[i + 1][1] as f32,
                [0.28, 0.38, 0.46], 0.30,
            );
        }
        for i in 0..n - 1 {
            let p0 = self.pos[i];
            let p1 = self.pos[i + 1];
            let k = if i > 0 {
                let dx = self.pos[i - 1][0] - 2.0 * p0[0] + p1[0];
                let dy = self.pos[i - 1][1] - 2.0 * p0[1] + p1[1];
                ((dx * dx + dy * dy).sqrt() / self.rest_len.max(1.0)).min(1.0) as f32
            } else { 0.0 };
            let col = [0.25 + 0.68 * k, 0.84 - 0.38 * k, 0.95 - 0.72 * k];
            dl.line(p0[0] as f32, p0[1] as f32, p1[0] as f32, p1[1] as f32, col, 0.95);
        }
        for i in 0..n {
            let p = self.pos[i];
            let fixed = (i == 0 && self.fixed_start) || (i + 1 == n && self.fixed_end);
            if fixed {
                dl.circle(p[0] as f32, p[1] as f32, 5.0, [0.30, 0.85, 0.95], 1.0);
            } else {
                dl.circle(p[0] as f32, p[1] as f32, 2.2, [0.95, 0.62, 0.30], 0.85);
            }
        }
        if self.fixed_end {
            let (px, py) = (self.pos[n - 1][0] as f32, self.pos[n - 1][1] as f32);
            let c = [0.95, 0.45, 0.35];
            dl.line(px, py, px + 26.0, py, c, 0.8);
            dl.line(px + 26.0, py, px + 20.0, py - 4.0, c, 0.8);
            dl.line(px + 26.0, py, px + 20.0, py + 4.0, c, 0.8);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cantilever_sags_under_gravity_and_stays_finite() {
        let mut sim = ElasticBeamSim::new(800, 600, 42);
        sim.apply_preset("cantilever_sag");
        sim.set_param("gravity", ParamValue::Float(800.0));
        sim.set_param("stiffness", ParamValue::Float(2.5));
        sim.set_param("damping", ParamValue::Float(0.05));
        for _ in 0..180 { sim.step(1.0 / 60.0); }
        assert!(sim.pos.iter().all(|p| p[0].is_finite() && p[1].is_finite()));
        let defl = sim.max_deflection();
        assert!(defl > 10.0, "cantilever should sag: deflection {defl}");
        assert!(sim.total_energy().is_finite() && sim.total_energy() < 1e12);
        assert!(sim.metrics().len() >= 6 && sim.primary_metric().unwrap().1 > 10.0);
    }

    #[test]
    fn compression_past_euler_load_buckles_laterally() {
        let mut straight = ElasticBeamSim::new(800, 600, 7);
        straight.apply_preset("buckling_column");
        straight.set_param("gravity", ParamValue::Float(0.0));
        straight.set_param("stiffness", ParamValue::Float(2.0));
        straight.set_param("compression", ParamValue::Float(0.0));
        straight.set_param("damping", ParamValue::Float(0.05));
        let mut buckled = ElasticBeamSim::new(800, 600, 7);
        buckled.apply_preset("buckling_column");
        buckled.set_param("gravity", ParamValue::Float(0.0));
        buckled.set_param("stiffness", ParamValue::Float(2.0));
        buckled.set_param("compression", ParamValue::Float(0.35));
        buckled.set_param("damping", ParamValue::Float(0.05));
        for _ in 0..240 { straight.step(1.0 / 60.0); buckled.step(1.0 / 60.0); }
        let lat = |s: &ElasticBeamSim| -> f64 {
            let y0 = s.base_anchor[1];
            s.pos.iter().map(|p| (p[1] - y0).abs()).fold(0.0f64, f64::max)
        };
        let ls = lat(&straight);
        let lb = lat(&buckled);
        assert!(lb > 10.0, "compressed column should buckle: lateral {lb}");
        assert!(lb > ls * 5.0 + 2.0, "compression must increase lateral deflection: straight {ls}, buckled {lb}");
        assert!(buckled.mode_number() >= 2, "buckled column should have mode >= 2");
    }

    #[test]
    fn presets_controls_render_pointer_work() {
        for preset in ["cantilever_sag", "buckling_column", "bridge_span", "driven_oscillator", "snap_arch"] {
            let mut sim = ElasticBeamSim::new(640, 480, 1337);
            sim.apply_preset(preset);
            for _ in 0..40 { sim.step(1.0 / 60.0); }
            assert!(sim.pos.iter().all(|p| p[0].is_finite() && p[1].is_finite()), "{preset} non-finite");
            let m = sim.metrics();
            assert!(m.len() >= 6, "{preset} metrics");
            assert!(sim.primary_metric().is_some());
            let mut dl = DrawList::default();
            assert!(sim.render_drawlist(&mut dl, 640, 480), "{preset} render");
            assert!(!dl.segments.is_empty() && dl.segments.len() % 8 == 0);
            assert!(!dl.circles.is_empty() && dl.circles.len() % 7 == 0);
            assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
        }
        let mut sim = ElasticBeamSim::new(800, 600, 99);
        sim.set_param("stiffness", ParamValue::Float(4.0));
        sim.set_param("damping", ParamValue::Float(0.1));
        sim.set_param("gravity", ParamValue::Float(600.0));
        sim.set_param("drive_amp", ParamValue::Float(20.0));
        sim.set_param("drive_freq", ParamValue::Float(1.5));
        sim.set_param("time_scale", ParamValue::Float(1.5));
        sim.set_param("node_count", ParamValue::Float(28.0));
        sim.set_param("seed", ParamValue::Int(55));
        assert_eq!(sim.param("stiffness").and_then(|v| v.as_f64()), Some(4.0));
        assert_eq!(sim.param("node_count").and_then(|v| v.as_i64()), Some(28));
        assert!(sim.param("missing").is_none());
        let mid = sim.pos[sim.pos.len() / 2];
        sim.pointer(PointerKind::Down, mid[0] as f32, mid[1] as f32, 1);
        assert!(sim.drag_idx.is_some(), "pointer should grab nearest node");
        sim.pointer(PointerKind::Move, (mid[0] + 30.0) as f32, (mid[1] + 20.0) as f32, 1);
        sim.step(1.0 / 60.0);
        sim.pointer(PointerKind::Up, 0.0, 0.0, 0);
        assert!(sim.drag_idx.is_none());
        sim.set_param("reset", ParamValue::Int(1));
        assert_eq!(sim.steps, 0);
    }
}
