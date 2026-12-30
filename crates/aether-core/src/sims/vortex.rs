use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;
const CYANOTYPE: [f32; 3] = [0.35, 0.62, 0.78];
const COPPER: [f32; 3] = [0.84, 0.55, 0.30];
const PARCHMENT: [f32; 3] = [0.92, 0.87, 0.75];
const STIR_RADIUS: f64 = 140.0; const STIR_ANGLE: f64 = 0.12;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("vortex_count", "Vortices", 2.0, 64.0, 1.0, 24.0),
    ParamSpec::range("circulation", "Circulation Γ", 10.0, 500.0, 5.0, 120.0),
    ParamSpec::range("softening", "Core Softening", 0.0, 20.0, 0.5, 3.0),
    ParamSpec::range("dt", "Time Step", 0.001, 0.05, 0.001, 0.016),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 80.0, 1.0, 28.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "dipole", name: "Vortex Dipole" }, PresetSpec { id: "karman", name: "Karman Street" },
    PresetSpec { id: "ring", name: "Ring Collapse" }, PresetSpec { id: "turbulence", name: "Random Turbulence" },
    PresetSpec { id: "merger", name: "Merger Pair" },
];
struct Vortex { x: f64, y: f64, gamma: f64, trail: Vec<(f32, f32)> }
pub struct VortexSim {
    width: f64, height: f64, seed: u64, preset: String,
    vortex_count: usize, circulation: f64, softening: f64, dt: f64, trail_length: usize, time_scale: f64,
    vortices: Vec<Vortex>, steps: u64, pointer_active: bool, pointer_x: f64, pointer_y: f64,
    total_circulation: f64, energy: f64, momentum: f64, max_speed: f64,
}
impl VortexSim {
    pub const META: SimMeta = SimMeta {
        id: "vortex", name: "Point Vortex Dynamics", category: "Fluid",
        description: "Hamiltonian 2D ideal point vortices with softened cores, sign-coloured circulation, dipole and Karman street presets.",
        equation: "dx_i/dt = Σ_j Γ_j (y_i−y_j)/r²,  dy_i/dt = −Σ_j Γ_j (x_i−x_j)/r²,  H = −Σ_{i<j} Γ_i Γ_j ln r_ij",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64) as f64, height: height.max(64) as f64, seed,
            preset: "dipole".into(), vortex_count: 24, circulation: 120.0, softening: 3.0,
            dt: 0.016, trail_length: 28, time_scale: 1.0, vortices: Vec::new(), steps: 0,
            pointer_active: false, pointer_x: 0.0, pointer_y: 0.0,
            total_circulation: 0.0, energy: 0.0, momentum: 0.0, max_speed: 0.0,
        };
        sim.reset(); sim
    }
    fn velocities(&self, pos: &[(f64, f64)]) -> Vec<(f64, f64)> {
        let (n, eps2) = (pos.len(), self.softening * self.softening);
        let mut vel = vec![(0.0, 0.0); n];
        for i in 0..n {
            let (xi, yi) = pos[i];
            let (mut vx, mut vy) = (0.0, 0.0);
            for j in 0..n {
                if i == j { continue; }
                let (dx, dy) = (xi - pos[j].0, yi - pos[j].1);
                let r2 = dx * dx + dy * dy + eps2;
                if r2 < 1e-12 { continue; }
                let g = self.vortices[j].gamma / r2;
                vx += g * dy; vy -= g * dx;
            }
            vel[i] = (vx, vy);
        }
        vel
    }
    fn compute_stats(&mut self) {
        let n = self.vortices.len();
        let pos: Vec<(f64, f64)> = self.vortices.iter().map(|v| (v.x, v.y)).collect();
        let vel = self.velocities(&pos);
        let eps2 = self.softening * self.softening;
        self.total_circulation = self.vortices.iter().map(|v| v.gamma).sum();
        let mut h = 0.0;
        for i in 0..n {
            for j in (i + 1)..n {
                let (dx, dy) = (self.vortices[i].x - self.vortices[j].x, self.vortices[i].y - self.vortices[j].y);
                h -= self.vortices[i].gamma * self.vortices[j].gamma * 0.5 * (dx * dx + dy * dy + eps2).ln();
            }
        }
        self.energy = h;
        let (mut px, mut py) = (0.0, 0.0);
        for v in &self.vortices { px -= v.gamma * v.y; py += v.gamma * v.x; }
        self.momentum = (px * px + py * py).sqrt();
        self.max_speed = vel.iter().map(|(vx, vy)| (vx * vx + vy * vy).sqrt()).fold(0.0, f64::max);
    }
    fn add_vortex(&mut self, x: f64, y: f64, gamma: f64) {
        self.vortices.push(Vortex { x, y, gamma, trail: Vec::new() });
    }
}
impl Simulation for VortexSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64) as f64; self.height = height.max(64) as f64;
        for v in &mut self.vortices { v.x = v.x.clamp(0.0, self.width); v.y = v.y.clamp(0.0, self.height); }
    }
    fn reset(&mut self) {
        let mut rng = Rng::new(self.seed);
        let (w, h, g) = (self.width, self.height, self.circulation);
        self.vortices.clear(); self.steps = 0;
        match self.preset.as_str() {
            "dipole" => {
                let d = h * 0.09;
                self.add_vortex(w * 0.5, h * 0.5 - d, g);
                self.add_vortex(w * 0.5, h * 0.5 + d, -g);
            }
            "karman" => {
                let n = self.vortex_count.clamp(2, 64);
                let (spacing, row) = (w * 0.75 / n as f64, h * 0.08);
                for i in 0..n {
                    let y = if i % 2 == 0 { h * 0.5 - row } else { h * 0.5 + row };
                    self.add_vortex(w * 0.12 + i as f64 * spacing, y, if i % 2 == 0 { g } else { -g });
                }
            }
            "ring" => {
                let n = self.vortex_count.clamp(3, 64);
                let (cx, cy, r) = (w * 0.5, h * 0.5, w.min(h) * 0.3);
                for i in 0..n {
                    let a = i as f64 / n as f64 * std::f64::consts::TAU;
                    self.add_vortex(cx + r * a.cos(), cy + r * a.sin(), g);
                }
            }
            "merger" => {
                let d = h * 0.05;
                self.add_vortex(w * 0.45, h * 0.5, g); self.add_vortex(w * 0.45 + d * 1.4, h * 0.5 + d * 0.6, g);
                self.add_vortex(w * 0.55, h * 0.5 + h * 0.15, -g * 0.6); self.add_vortex(w * 0.55 - d, h * 0.5 - h * 0.15, -g * 0.6);
            }
            _ => {
                self.preset = "turbulence".into();
                for _ in 0..self.vortex_count.clamp(2, 64) {
                    let sign = if rng.next_f64() < 0.5 { 1.0 } else { -1.0 };
                    self.add_vortex(rng.range(w * 0.1, w * 0.9), rng.range(h * 0.1, h * 0.9), sign * g);
                }
            }
        }
        self.pointer_active = false; self.compute_stats();
    }
    fn step(&mut self, _dt: f32) {
        let n = self.vortices.len();
        if n == 0 { return; }
        let dt_eff = (self.dt * self.time_scale).clamp(0.0005, 0.08);
        let substeps = ((dt_eff / 0.01).ceil() as usize).clamp(1, 16);
        let h = dt_eff / substeps as f64;
        let mut pos: Vec<(f64, f64)> = self.vortices.iter().map(|v| (v.x, v.y)).collect();
        for _ in 0..substeps {
            let k1 = self.velocities(&pos);
            let mid: Vec<(f64, f64)> = pos.iter().zip(&k1).map(|(p, k)| (p.0 + 0.5 * h * k.0, p.1 + 0.5 * h * k.1)).collect();
            let k2 = self.velocities(&mid);
            for i in 0..n { pos[i].0 += h * k2[i].0; pos[i].1 += h * k2[i].1; }
        }
        let trail_len = self.trail_length;
        for (i, v) in self.vortices.iter_mut().enumerate() {
            v.x = pos[i].0.clamp(-self.width, self.width * 2.0);
            v.y = pos[i].1.clamp(-self.height, self.height * 2.0);
            if trail_len > 0 {
                v.trail.push((v.x as f32, v.y as f32));
                if v.trail.len() > trail_len { let drop = v.trail.len() - trail_len; v.trail.drain(0..drop); }
            } else if !v.trail.is_empty() { v.trail.clear(); }
        }
        self.steps += 1; self.compute_stats();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "vortex_count" => if let Some(v) = value.as_i64() { self.vortex_count = v.clamp(2, 64) as usize; self.reset(); }
            "circulation" => if let Some(v) = value.as_f64() { self.circulation = v.clamp(10.0, 500.0); }
            "softening" => if let Some(v) = value.as_f64() { self.softening = v.clamp(0.0, 20.0); self.compute_stats(); }
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.001, 0.05); }
            "trail_length" => if let Some(v) = value.as_i64() {
                self.trail_length = v.clamp(0, 80) as usize;
                if self.trail_length == 0 { for vtx in &mut self.vortices { vtx.trail.clear(); } }
            }
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 4.0); }
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; self.reset(); }
            "reset" => self.reset(),
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "vortex_count" => ParamValue::Int(self.vortex_count as i64),
            "circulation" => ParamValue::Float(self.circulation), "softening" => ParamValue::Float(self.softening),
            "dt" => ParamValue::Float(self.dt), "trail_length" => ParamValue::Int(self.trail_length as i64),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = match preset_id {
            "dipole" | "karman" | "ring" | "turbulence" | "merger" => preset_id.to_string(),
            _ => "dipole".into(),
        };
        if self.preset == "karman" || self.preset == "ring" { self.vortex_count = self.vortex_count.clamp(6, 32).max(8); }
        if self.preset == "turbulence" { self.vortex_count = self.vortex_count.clamp(8, 64); }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        self.pointer_x = x.clamp(0.0, self.width as f32) as f64;
        self.pointer_y = y.clamp(0.0, self.height as f32) as f64;
        match kind {
            PointerKind::Down => {
                self.pointer_active = true;
                let sign = if (buttons & 2) != 0 { -1.0 } else { 1.0 };
                self.add_vortex(self.pointer_x, self.pointer_y, sign * self.circulation);
                self.compute_stats();
            }
            PointerKind::Move => {
                if buttons != 0 {
                    self.pointer_active = true;
                    let (px, py) = (self.pointer_x, self.pointer_y);
                    for v in &mut self.vortices {
                        let (dx, dy) = (v.x - px, v.y - py);
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < STIR_RADIUS && d > 1e-3 {
                            let w = 1.0 - d / STIR_RADIUS;
                            let (c, s) = ((STIR_ANGLE * w).cos(), (STIR_ANGLE * w).sin());
                            v.x = px + dx * c - dy * s; v.y = py + dx * s + dy * c;
                        }
                    }
                }
            }
            PointerKind::Up => self.pointer_active = false,
            PointerKind::Wheel => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Total Circulation".into(), format!("{:.1}", self.total_circulation)),
            ("Hamiltonian Energy".into(), format!("{:.2}", self.energy)),
            ("Momentum".into(), format!("{:.1}", self.momentum)),
            ("Max Speed".into(), format!("{:.1} px/s", self.max_speed)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Hamiltonian Energy".into(), self.energy)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let sx = (width as f64 / self.width.max(1.0)) as f32;
        let sy = (height as f64 / self.height.max(1.0)) as f32;
        let scale = sx.min(sy);
        for v in &self.vortices {
            let col = if v.gamma >= 0.0 { COPPER } else { CYANOTYPE };
            let len = v.trail.len();
            for i in 1..len {
                let (p0, p1) = (v.trail[i - 1], v.trail[i]);
                let a = 0.05 + 0.35 * (i as f32 / len as f32);
                dl.line(p0.0 * sx, p0.1 * sy, p1.0 * sx, p1.1 * sy, col, a);
            }
            let strength = (v.gamma.abs() / self.circulation.max(1.0)).sqrt().clamp(0.4, 2.5) as f32;
            let (x, y) = (v.x as f32 * sx, v.y as f32 * sy);
            dl.circle(x, y, (7.0 * strength * scale).max(2.0), col, 0.85);
            dl.circle(x, y, (2.2 * scale).max(1.0), PARCHMENT, 0.75);
        }
        if self.pointer_active {
            let (px, py) = (self.pointer_x as f32 * sx, self.pointer_y as f32 * sy);
            dl.circle(px, py, (STIR_RADIUS as f32) * scale, PARCHMENT, 0.18);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dipole_translates_at_expected_speed() {
        let mut sim = VortexSim::new(800, 600, 7);
        sim.apply_preset("dipole");
        sim.set_param("softening", ParamValue::Float(0.0));
        sim.set_param("dt", ParamValue::Float(0.005));
        sim.set_param("time_scale", ParamValue::Float(1.0));
        let d = (sim.vortices[1].y - sim.vortices[0].y) * 0.5;
        let expected_dx = sim.circulation / (2.0 * d);
        let x0 = sim.vortices[0].x;
        for _ in 0..200 { sim.step(1.0 / 60.0); }
        let dx = sim.vortices[0].x - x0;
        assert!((dx - expected_dx).abs() / expected_dx < 0.02, "dipole moved {dx}, expected {expected_dx}");
    }
    #[test]
    fn opposite_sign_pair_conserves_momentum() {
        let mut sim = VortexSim::new(800, 600, 11); sim.apply_preset("dipole");
        let p0 = sim.momentum;
        for _ in 0..120 { sim.step(1.0 / 60.0); }
        let rel = (sim.momentum - p0).abs() / p0.max(1e-9);
        assert!(rel < 0.05, "momentum drifted: {p0} -> {}", sim.momentum);
    }
    #[test]
    fn energy_stays_finite_and_bounded() {
        let mut sim = VortexSim::new(800, 600, 1337); sim.apply_preset("turbulence");
        let h0 = sim.energy;
        for _ in 0..120 { sim.step(1.0 / 60.0); }
        assert!(sim.energy.is_finite() && sim.energy.abs() < h0.abs() * 3.0 + 1e3, "energy blew up: {h0} -> {}", sim.energy);
        assert!(sim.max_speed.is_finite());
    }
    #[test]
    fn render_emits_circles_and_segments() {
        let mut sim = VortexSim::new(800, 600, 42); sim.apply_preset("karman");
        for _ in 0..5 { sim.step(1.0 / 60.0); }
        let mut dl = DrawList::default(); dl.clear([0.043, 0.055, 0.067]);
        assert!(sim.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.circles.is_empty() && dl.circles.len() % 7 == 0 && dl.circles.iter().all(|v| v.is_finite()));
        assert!(!dl.segments.is_empty() && dl.segments.len() % 8 == 0 && dl.segments.iter().all(|v| v.is_finite()));
    }
}
