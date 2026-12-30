use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const BG: [f32; 3] = [0.043, 0.055, 0.067];
const PARCHMENT: [f32; 3] = [0.86, 0.82, 0.72];
const COPPER: [f32; 3] = [0.84, 0.56, 0.32];
const CYAN: [f32; 3] = [0.42, 0.68, 0.76];
const SAGE: [f32; 3] = [0.55, 0.73, 0.56];
const TERRA: [f32; 3] = [0.80, 0.45, 0.32];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("cols", "Columns", 4.0, 32.0, 1.0, 16.0),
    ParamSpec::range("rows", "Rows", 4.0, 32.0, 1.0, 12.0),
    ParamSpec::range("stiffness", "Stiffness", 0.05, 1.0, 0.01, 0.55),
    ParamSpec::range_unit("gravity", "Gravity g", 0.0, 25.0, 0.1, 9.81, "m/s²"),
    ParamSpec::range("wind", "Wind", -18.0, 18.0, 0.1, 0.0),
    ParamSpec::range("damping", "Damping", 0.0, 0.4, 0.005, 0.03),
    ParamSpec::range("tear_strength", "Tear Strength", 0.0, 6.0, 0.05, 0.0),
    ParamSpec::range("iterations", "Iterations", 1.0, 12.0, 1.0, 5.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "hanging_curtain", name: "Hanging Curtain" },
    PresetSpec { id: "flag_in_wind", name: "Flag in Wind" },
    PresetSpec { id: "pinned_grid", name: "Pinned Grid" },
    PresetSpec { id: "low_gravity", name: "Low Gravity" },
    PresetSpec { id: "stiff_sheet", name: "Stiff Sheet" },
];

#[derive(Clone, Copy)]
struct Node { x: f64, y: f64, px: f64, py: f64, pinned: bool, alive: bool }

#[derive(Clone, Copy)]
struct Spring { a: usize, b: usize, rest: f64, alive: bool, kind: u8 } // 0 struct, 1 shear, 2 bend

pub struct ClothSim {
    width: f64, height: f64,
    cols: usize, rows: usize,
    stiffness: f64, gravity: f64, wind: f64, damping: f64,
    tear_strength: f64, iterations: usize,
    pin_mode: u8, // 0 top corners, 1 left edge, 2 four corners, 3 top row
    nodes: Vec<Node>, springs: Vec<Spring>,
    time: f64, grabbed: Option<usize>, pointer: (f32, f32), pointer_active: bool, cut_flash: f32, kinetic: f64,
}

impl ClothSim {
    pub const META: SimMeta = SimMeta {
        id: "cloth", name: "Mass-Spring Cloth", category: "Mechanics",
        description: "Verlet mass-spring cloth with structural, shear, and bend springs, gravity, wind, pinning, tearing, and pointer interaction.",
        equation: "x_{t+1} = 2x_t - x_{t-1} + a·Δt²;  F = -k(|p_j - p_i| - L₀)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let _ = seed;
        let mut s = Self {
            width: width.max(64) as f64, height: height.max(64) as f64,
            cols: 16, rows: 12, stiffness: 0.55, gravity: 9.81, wind: 0.0, damping: 0.03,
            tear_strength: 0.0, iterations: 5, pin_mode: 0,
            nodes: Vec::new(), springs: Vec::new(), time: 0.0, grabbed: None,
            pointer: (0.0, 0.0), pointer_active: false, cut_flash: 0.0, kinetic: 0.0,
        };
        s.reset();
        s
    }
    fn idx(&self, c: usize, r: usize) -> usize { r * self.cols + c }
    fn add_spring(&mut self, a: usize, b: usize, kind: u8) {
        let (na, nb) = (self.nodes[a], self.nodes[b]);
        let rest = (na.x - nb.x).hypot(na.y - nb.y).max(1e-3);
        self.springs.push(Spring { a, b, rest, alive: true, kind });
    }
    fn is_pinned_pos(&self, c: usize, r: usize) -> bool {
        let (lc, lr) = (self.cols - 1, self.rows - 1);
        match self.pin_mode {
            0 => r == 0 && (c == 0 || c == lc),
            1 => c == 0 && (r % 2 == 0 || r == lr),
            2 => (r == 0 || r == lr) && (c == 0 || c == lc),
            _ => r == 0,
        }
    }
    fn active_springs(&self) -> usize { self.springs.iter().filter(|s| s.alive).count() }
    fn cut(&mut self, fx: f64, fy: f64, radius: f64) {
        let mut hit = false;
        for s in &mut self.springs {
            if !s.alive { continue; }
            let (a, b) = (self.nodes[s.a], self.nodes[s.b]);
        if ((a.x + b.x) * 0.5 - fx).hypot((a.y + b.y) * 0.5 - fy) < radius { s.alive = false; hit = true; }
        }
        if hit { self.cut_flash = 1.0; }
    }
    fn substep(&mut self, h: f64) {
        self.time += h;
        let damp = (1.0 - self.damping).clamp(0.0, 1.0);
        let (px, py) = (self.pointer.0 as f64, self.pointer.1 as f64);
        let push = self.pointer_active && self.grabbed.is_none();
        let h2 = h * h;
        let cols = self.cols.max(1);
        let gust = (self.time * 2.1).sin() * 0.5 + (self.time * 5.3).sin() * 0.25;
        for (i, node) in self.nodes.iter_mut().enumerate() {
            if node.pinned || !node.alive {
                node.px = node.x; node.py = node.y;
                continue;
            }
            let (vx, vy) = ((node.x - node.px) * damp, (node.y - node.py) * damp);
            node.px = node.x; node.py = node.y;
            let mut ax = self.wind * (1.0 + gust);
            let mut ay = self.gravity * 900.0;
            if push {
                let (dx, dy) = (node.x - px, node.y - py);
                let d = dx.hypot(dy).max(1e-4);
                if d < 80.0 {
                    let f = (1.0 - d / 80.0) * 1600.0 / d;
                    ax += dx * f; ay += dy * f;
                }
            }
            ax += (self.time * 3.0 + (i % cols) as f64 * 0.35).sin() * 12.0;
            node.x += vx + ax * h2;
            node.y += vy + ay * h2;
        }
        let (iterations, stiff, tear) = (self.iterations.max(1), self.stiffness.clamp(0.05, 1.0), self.tear_strength);
        for _ in 0..iterations {
            for si in 0..self.springs.len() {
                let s = self.springs[si];
                if !s.alive { continue; }
                let (a, b) = (self.nodes[s.a], self.nodes[s.b]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let dist = dx.hypot(dy).max(1e-6);
                if tear > 0.0 && ((dist - s.rest).abs() / s.rest) > tear {
                    self.springs[si].alive = false;
                    continue;
                }
                let wa = if a.pinned || !a.alive { 0.0 } else { 1.0 };
                let wb = if b.pinned || !b.alive { 0.0 } else { 1.0 };
                let total = wa + wb;
                if total <= 0.0 { continue; }
                let diff = (dist - s.rest) / dist;
                let (ca, cb) = (diff * stiff * 0.5 * wa / total, diff * stiff * 0.5 * wb / total);
                self.nodes[s.a].x += dx * ca; self.nodes[s.a].y += dy * ca;
                self.nodes[s.b].x -= dx * cb; self.nodes[s.b].y -= dy * cb;
            }
        }
    }
}

impl Simulation for ClothSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64) as f64;
        self.height = height.max(64) as f64;
        self.reset();
    }
    fn reset(&mut self) {
        let (cols, rows) = (self.cols.max(4), self.rows.max(4));
        let (span_w, span_h) = (self.width * 0.62, self.height * 0.60);
        let (x0, y0) = ((self.width - span_w) * 0.5, self.height * 0.12);
        let (dx, dy) = (span_w / (cols - 1) as f64, span_h / (rows - 1) as f64);
        self.nodes.clear();
        self.springs.clear();
        for r in 0..rows {
            for c in 0..cols {
                let (x, y) = (x0 + c as f64 * dx, y0 + r as f64 * dy);
                let pinned = self.is_pinned_pos(c, r);
                self.nodes.push(Node { x, y, px: x, py: y, pinned, alive: true });
            }
        }
        for r in 0..rows {
            for c in 0..cols {
                let i = self.idx(c, r);
                if c + 1 < cols { self.add_spring(i, self.idx(c + 1, r), 0); }
                if r + 1 < rows { self.add_spring(i, self.idx(c, r + 1), 0); }
                if c + 1 < cols && r + 1 < rows {
                    self.add_spring(i, self.idx(c + 1, r + 1), 1);
                    self.add_spring(self.idx(c + 1, r), self.idx(c, r + 1), 1);
                }
                if c + 2 < cols { self.add_spring(i, self.idx(c + 2, r), 2); }
                if r + 2 < rows { self.add_spring(i, self.idx(c, r + 2), 2); }
            }
        }
        self.time = 0.0; self.grabbed = None; self.cut_flash = 0.0; self.kinetic = 0.0;
    }
    fn step(&mut self, dt: f32) {
        if self.nodes.is_empty() { return; }
        let dt = (dt as f64).clamp(1e-4, 0.05);
        let substeps = ((dt / 0.006).ceil() as usize).clamp(1, 8);
        self.cut_flash = (self.cut_flash - dt as f32 * 3.0).max(0.0);
        for _ in 0..substeps { self.substep(dt / substeps as f64); }
        let inv = 1.0 / dt;
        self.kinetic = self.nodes.iter().filter(|n| !n.pinned).map(|n| {
            let (vx, vy) = ((n.x - n.px) * inv, (n.y - n.py) * inv);
            0.5 * (vx * vx + vy * vy)
        }).sum();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "cols" => if let Some(v) = value.as_i64() { self.cols = v.clamp(4, 32) as usize; self.reset(); }
            "rows" => if let Some(v) = value.as_i64() { self.rows = v.clamp(4, 32) as usize; self.reset(); }
            "stiffness" => if let Some(v) = value.as_f64() { self.stiffness = v.clamp(0.05, 1.0); }
            "gravity" => if let Some(v) = value.as_f64() { self.gravity = v.clamp(0.0, 25.0); }
            "wind" => if let Some(v) = value.as_f64() { self.wind = v.clamp(-18.0, 18.0); }
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 0.4); }
            "tear_strength" => if let Some(v) = value.as_f64() { self.tear_strength = v.clamp(0.0, 6.0); }
            "iterations" => if let Some(v) = value.as_i64() { self.iterations = v.clamp(1, 12) as usize; }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        match key {
            "cols" => Some(ParamValue::Int(self.cols as i64)),
            "rows" => Some(ParamValue::Int(self.rows as i64)),
            "stiffness" => Some(ParamValue::Float(self.stiffness)),
            "gravity" => Some(ParamValue::Float(self.gravity)),
            "wind" => Some(ParamValue::Float(self.wind)),
            "damping" => Some(ParamValue::Float(self.damping)),
            "tear_strength" => Some(ParamValue::Float(self.tear_strength)),
            "iterations" => Some(ParamValue::Int(self.iterations as i64)),
            _ => None,
        }
    }
    fn apply_preset(&mut self, preset_id: &str) {
        // cols, rows, stiffness, gravity, wind, damping, tear_strength, iterations, pin_mode
        let (c, r, st, g, w, d, t, it, pm) = match preset_id {
            "hanging_curtain" => (16, 14, 0.60, 9.81, 0.0, 0.030, 0.0, 5, 0),
            "flag_in_wind" => (20, 12, 0.50, 6.0, 9.0, 0.025, 0.0, 6, 1),
            "pinned_grid" => (16, 12, 0.70, 9.81, 2.5, 0.050, 0.0, 6, 2),
            "low_gravity" => (14, 12, 0.45, 1.6, 1.5, 0.015, 0.0, 5, 0),
            "stiff_sheet" => (18, 14, 0.95, 12.0, 4.0, 0.080, 2.2, 10, 3),
            _ => return,
        };
        self.cols = c; self.rows = r; self.stiffness = st; self.gravity = g; self.wind = w;
        self.damping = d; self.tear_strength = t; self.iterations = it; self.pin_mode = pm;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        self.pointer = (x, y);
        let (fx, fy) = (x as f64, y as f64);
        match kind {
            PointerKind::Down if buttons & 2 != 0 => self.cut(fx, fy, 22.0),
            PointerKind::Down => {
                self.pointer_active = true;
                let mut best: Option<(usize, f64)> = None;
                for (i, n) in self.nodes.iter().enumerate() {
                    if !n.alive { continue; }
                    let d = (n.x - fx).hypot(n.y - fy);
                    if d < 36.0 && best.map_or(true, |(_, bd)| d < bd) { best = Some((i, d)); }
                }
                if let Some((i, _)) = best {
                    let n = &mut self.nodes[i];
                    n.pinned = true; n.px = fx; n.py = fy; n.x = fx; n.y = fy;
                    self.grabbed = Some(i);
                }
            }
            PointerKind::Move => {
                if let Some(i) = self.grabbed {
                    let n = &mut self.nodes[i];
                    n.px = n.x; n.py = n.y; n.x = fx; n.y = fy;
                }
            }
            PointerKind::Up => {
                if let Some(i) = self.grabbed.take() {
                    let keep = self.is_pinned_pos(i % self.cols, i / self.cols);
                    self.nodes[i].pinned = keep;
                }
                self.pointer_active = false;
            }
            PointerKind::Wheel => {
                self.wind = (self.wind + if buttons != 0 { -0.6 } else { 0.6 }).clamp(-18.0, 18.0);
            }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let free: Vec<&Node> = self.nodes.iter().filter(|n| n.alive && !n.pinned).collect();
        let mean_y = if free.is_empty() { 0.0 } else { free.iter().map(|n| n.y).sum::<f64>() / free.len() as f64 };
        vec![
            ("Nodes".into(), format!("{}", self.nodes.len())),
            ("Springs".into(), format!("{} / {}", self.active_springs(), self.springs.len())),
            ("Kinetic E".into(), format!("{:.2}", self.kinetic)),
            ("Mean Depth".into(), format!("{:.1} px", mean_y)),
            ("Wind".into(), format!("{:+.1}", self.wind)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Kinetic Energy".into(), self.kinetic))
    }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        dl.clear(BG);
        if self.nodes.is_empty() { return true; }
        let (sx, sy) = (width as f64 / self.width, height as f64 / self.height);
        let (px, py) = (self.pointer.0 as f64, self.pointer.1 as f64);
        for s in &self.springs {
            if !s.alive { continue; }
            let (a, b) = (self.nodes[s.a], self.nodes[s.b]);
            let strain = ((b.x - a.x).hypot(b.y - a.y) - s.rest).abs() / s.rest;
            let col = if strain > 0.18 { TERRA }
                else if self.tear_strength > 0.0 && strain > self.tear_strength * 0.6 { COPPER }
                else { match s.kind { 0 => PARCHMENT, 1 => CYAN, _ => SAGE } };
            let alpha = match s.kind { 0 => 0.82, 1 => 0.30, _ => 0.24 };
            dl.line((a.x * sx) as f32, (a.y * sy) as f32, (b.x * sx) as f32, (b.y * sy) as f32, col, alpha);
        }
        for n in &self.nodes {
            if !n.alive { continue; }
            let (x, y) = ((n.x * sx) as f32, (n.y * sy) as f32);
            if n.pinned {
                dl.circle(x, y, 4.0, COPPER, 0.95);
            } else if self.pointer_active {
                let d = (n.x - px).hypot(n.y - py);
                if d < 70.0 {
                    let t = (1.0 - d / 70.0) as f32;
                    dl.circle(x, y, 2.0 + 3.0 * t, CYAN, 0.25 + 0.5 * t);
                }
            }
        }
        if let Some(i) = self.grabbed {
            let n = self.nodes[i];
            dl.circle((n.x * sx) as f32, (n.y * sy) as f32, 7.0, PARCHMENT, 0.95);
        }
        if self.pointer_active || self.cut_flash > 0.0 {
            let r = if self.grabbed.is_some() { 8.0 } else { 22.0 };
            let c = if self.cut_flash > 0.0 { TERRA } else { CYAN };
            dl.circle(self.pointer.0, self.pointer.1, r, c, 0.6);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make() -> ClothSim { ClothSim::new(640, 480, 42) }
    #[test]
    fn pinned_corners_hold_and_motion_stays_finite() {
        let mut sim = make();
        let pins: Vec<usize> = sim.nodes.iter().enumerate().filter(|(_, n)| n.pinned).map(|(i, _)| i).collect();
        let start: Vec<(f64, f64)> = pins.iter().map(|&i| (sim.nodes[i].x, sim.nodes[i].y)).collect();
        assert_eq!(pins.len(), 2);
        for _ in 0..120 { sim.step(1.0 / 60.0); }
        for (k, &i) in pins.iter().enumerate() {
            assert_eq!((sim.nodes[i].x, sim.nodes[i].y), start[k], "pinned node must hold");
        }
        assert!(sim.nodes.iter().all(|n| n.x.is_finite() && n.y.is_finite() && n.y > -200.0 && n.y < 900.0));
    }
    #[test]
    fn gravity_wind_and_tearing_respond() {
        let mut sim = make();
        sim.set_param("gravity", ParamValue::Float(18.0));
        sim.set_param("wind", ParamValue::Float(12.0));
        for _ in 0..60 { sim.step(1.0 / 60.0); }
        assert!(sim.kinetic > 1.0, "gravity and wind must energize the cloth");
        assert!(sim.primary_metric().is_some() && sim.metrics().len() >= 4);
        let before = sim.active_springs();
        sim.set_param("tear_strength", ParamValue::Float(0.05));
        for _ in 0..120 { sim.step(1.0 / 60.0); }
        assert!(sim.active_springs() < before, "low tear threshold must snap springs");
        assert!(sim.nodes.iter().all(|n| n.x.is_finite() && n.y.is_finite()));
    }
    #[test]
    fn pointer_grab_cut_and_render_emit_geometry() {
        let mut sim = make();
        let target = sim.nodes.iter().enumerate().find(|(_, n)| !n.pinned).map(|(i, _)| i).unwrap();
        let (tx, ty) = (sim.nodes[target].x as f32, sim.nodes[target].y as f32);
        sim.pointer(PointerKind::Down, tx, ty, 1);
        assert_eq!(sim.grabbed, Some(target));
        sim.pointer(PointerKind::Move, tx + 30.0, ty - 20.0, 1);
        sim.step(1.0 / 60.0);
        assert!((sim.nodes[target].x - (tx + 30.0) as f64).abs() < 5.0);
        sim.pointer(PointerKind::Up, tx + 30.0, ty - 20.0, 0);
        assert!(sim.grabbed.is_none());
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 640, 480));
        assert!(dl.segments.len() >= 8 * 20 && dl.circles.len() >= 7 * 2);
        let mut cut = make();
        let before = cut.active_springs();
        cut.pointer(PointerKind::Down, 320.0, 200.0, 2);
        assert!(cut.active_springs() < before, "right-click should cut springs");
        for p in PRESETS {
            let mut s = make(); s.apply_preset(p.id);
            for _ in 0..10 { s.step(1.0 / 60.0); }
            assert!(s.nodes.iter().all(|n| n.x.is_finite() && n.y.is_finite()));
        }
    }
}
