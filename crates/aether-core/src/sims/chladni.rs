use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
const SHAPE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "rect", label: "Rectangular" }, SelectOption { value: "circle", label: "Circular" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("mode_m", "Mode m", 1.0, 12.0, 1.0, 3.0),
    ParamSpec::range("mode_n", "Mode n", 1.0, 12.0, 1.0, 4.0),
    ParamSpec::select("shape", "Plate Shape", "rect", SHAPE_OPTIONS),
    ParamSpec::range_unit("frequency", "Drive Freq", 0.2, 4.0, 0.05, 1.2, "Hz"),
    ParamSpec::range("damping", "Damping", 0.0, 1.0, 0.02, 0.15),
    ParamSpec::range("superposition", "Superposition", 0.0, 1.0, 0.05, 0.0),
    ParamSpec::range("sand_particles", "Sand Particles", 200.0, 6000.0, 100.0, 2400.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "rectangular", name: "Rectangular Modes" },
    PresetSpec { id: "square", name: "Square Symmetry" },
    PresetSpec { id: "circular", name: "Circular Plate" },
    PresetSpec { id: "superposition", name: "Superposition" },
    PresetSpec { id: "high_freq", name: "High-Frequency Sand" },
];
const LUT_N: usize = 512;
#[derive(Clone, Copy)]
struct Sand { x: f32, y: f32, vx: f32, vy: f32 }
fn bessel_j(m: i32, x: f64) -> f64 {
    let (m, half) = (m.max(0), 0.5 * x);
    let mut term = 1.0;
    for i in 1..=m { term *= half / i as f64; }
    let mut sum = term;
    for k in 1..=60 {
        term *= -(half * half) / ((k as f64) * ((m + k) as f64));
        sum += term;
        if term.abs() < 1e-12 * sum.abs().max(1e-12) { break; }
    }
    sum
}
fn bessel_root(m: i32, n: i32) -> f64 {
    let (mf, x) = (m.max(0) as f64, (n.max(1) as f64 + 0.5 * m.max(0) as f64 - 0.25) * std::f64::consts::PI);
    x - (4.0 * mf * mf - 1.0) / (8.0 * x.max(1.0))
}
pub struct ChladniSim {
    width: u32, height: u32, seed: u64, preset: String, mode_m: i32, mode_n: i32, shape: String,
    frequency: f64, damping: f64, superposition: f64, sand_particles: usize, time_scale: f64,
    time: f64, phase: f64, pointer_boost: f64, rng: u64,
    sand: Vec<Sand>, field: Vec<f32>, lut1: Vec<f32>, lut2: Vec<f32>, scratch: Vec<f32>,
}
impl ChladniSim {
    pub const META: SimMeta = SimMeta {
        id: "chladni", name: "Chladni Plate Modes", category: "Acoustics",
        description: "2D vibrating plate eigenmodes with rectangular sin(mπx)sin(nπy) and circular Bessel-like modes, modal superposition, and sand settling on nodal lines via gradient descent.",
        equation: "∇⁴u = k⁴u,  ψ = sin(mπx)sin(nπy) or J_m(kr)cos(mθ)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let s = if seed == 0 { 1337 } else { seed };
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed: s, preset: "rectangular".into(),
            mode_m: 3, mode_n: 4, shape: "rect".into(), frequency: 1.2, damping: 0.15, superposition: 0.0,
            sand_particles: 2400, time_scale: 1.0, time: 0.0, phase: 0.0, pointer_boost: 0.0, rng: s,
            sand: Vec::new(), field: Vec::new(), lut1: vec![0.0; LUT_N], lut2: vec![0.0; LUT_N], scratch: Vec::new(),
        };
        sim.reset(); sim
    }
    fn next_f32(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.rng = x;
        ((x >> 11) as f64 / (1u64 << 53) as f64) as f32
    }
    fn rebuild_field(&mut self) {
        let (m, n) = (self.mode_m.max(1), self.mode_n.max(1));
        let (m2, k1, k2) = ((m + 1).min(14), bessel_root(m, n), bessel_root((m + 1).min(14), n));
        for i in 0..LUT_N {
            let r = i as f64 / (LUT_N - 1) as f64;
            self.lut1[i] = bessel_j(m, k1 * r) as f32; self.lut2[i] = bessel_j(m2, k2 * r) as f32;
        }
        let (w, h) = (self.width as usize, self.height as usize);
        self.field.resize(w * h, 0.0);
        for y in 0..h {
            let py = (y as f32 + 0.5) / h as f32;
            for x in 0..w { self.field[y * w + x] = self.mode_field((x as f32 + 0.5) / w as f32, py); }
        }
    }
    fn mode_field(&self, x: f32, y: f32) -> f32 {
        let (s, norm) = (self.superposition as f32, 1.0 / (1.0 + self.superposition as f32));
        if self.shape == "circle" {
            let (dx, dy, r) = (x - 0.5, y - 0.5, ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt() * 2.0);
            if r >= 1.0 { return 0.0; }
            let (pos, i0) = (r * (LUT_N - 1) as f32, 0usize);
            let i0 = (pos as usize).min(LUT_N - 2).max(i0);
            let f = pos - i0 as f32;
            let (r1, r2) = (self.lut1[i0] * (1.0 - f) + self.lut1[i0 + 1] * f, self.lut2[i0] * (1.0 - f) + self.lut2[i0 + 1] * f);
            let (th, m) = (dy.atan2(dx), self.mode_m.max(1) as f32);
            (r1 * (m * th).cos() + s * r2 * ((m + 1.0) * th).cos()) * norm
        } else {
            let (pi, m, n) = (std::f32::consts::PI, self.mode_m.max(1) as f32, self.mode_n.max(1) as f32);
            let v1 = (m * pi * x).sin() * (n * pi * y).sin();
            if s <= 1e-6 { return v1; }
            (v1 + s * ((m + 1.0).min(14.0) * pi * x).sin() * ((n + 1.0).min(14.0) * pi * y).sin()) * norm
        }
    }
    fn mode_grad(&self, x: f32, y: f32) -> (f32, f32) {
        let e = 0.003;
        ((self.mode_field(x + e, y) - self.mode_field(x - e, y)) / (2.0 * e), (self.mode_field(x, y + e) - self.mode_field(x, y - e)) / (2.0 * e))
    }
    fn respawn_sand(&mut self) {
        let (n, circle) = (self.sand_particles, self.shape == "circle");
        self.sand.clear(); self.sand.reserve(n);
        for _ in 0..n {
            let (mut x, mut y) = (self.next_f32(), self.next_f32());
            if circle {
                let (dx, dy, r) = (x - 0.5, y - 0.5, ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt());
                if r > 0.48 { let sc = 0.48 / r.max(1e-6); x = 0.5 + dx * sc; y = 0.5 + dy * sc; }
            }
            self.sand.push(Sand { x, y, vx: 0.0, vy: 0.0 });
        }
    }
    fn drive_amp(&self) -> f32 {
        let drive = (0.4 + 0.6 * (1.0 - self.damping) + self.pointer_boost).clamp(0.05, 2.5);
        ((0.85 + 0.15 * self.phase.cos()) * drive) as f32
    }
    fn energy(&self) -> f64 {
        let (n, a) = (self.field.len().max(1), self.drive_amp() as f64);
        self.field.iter().map(|&v| (v * v) as f64).sum::<f64>() / n as f64 * a * a
    }
}
impl Simulation for ChladniSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64); self.height = height.max(64); self.rebuild_field();
    }
    fn reset(&mut self) {
        self.time = 0.0; self.phase = 0.0; self.pointer_boost = 0.0;
        self.rng = if self.seed == 0 { 1337 } else { self.seed };
        self.rebuild_field(); self.respawn_sand();
    }
    fn step(&mut self, dt: f32) {
        let (dt, sdt) = ((dt as f64).clamp(0.0, 0.05), (dt as f64).clamp(0.0, 0.05) * self.time_scale);
        self.time += sdt;
        self.phase += 2.0 * std::f64::consts::PI * self.frequency * sdt;
        self.pointer_boost *= (-(0.6 + self.damping * 3.0) * sdt).exp();
        if self.pointer_boost < 1e-4 { self.pointer_boost = 0.0; }
        let gain = (20.0 * (1.0 - 0.65 * self.damping) * (0.5 + 0.5 * self.time_scale)) as f32;
        let damp_v = (0.88 - 0.10 * self.damping as f32).clamp(0.5, 0.95);
        let (dtf, circle) = (dt as f32, self.shape == "circle");
        for i in 0..self.sand.len() {
            let (x, y) = (self.sand[i].x, self.sand[i].y);
            let (u, (gx, gy)) = (self.mode_field(x, y), self.mode_grad(x, y));
            let p = &mut self.sand[i];
            p.vx = (p.vx * damp_v - u * gx * gain * dtf).clamp(-0.22, 0.22);
            p.vy = (p.vy * damp_v - u * gy * gain * dtf).clamp(-0.22, 0.22);
            p.x = (p.x + p.vx * dtf * 3.5).clamp(0.005, 0.995);
            p.y = (p.y + p.vy * dtf * 3.5).clamp(0.005, 0.995);
            if circle {
                let (dx, dy, r) = (p.x - 0.5, p.y - 0.5, ((p.x - 0.5).powi(2) + (p.y - 0.5).powi(2)).sqrt());
                if r > 0.485 { let sc = 0.485 / r.max(1e-6); p.x = 0.5 + dx * sc; p.y = 0.5 + dy * sc; }
            }
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "mode_m" => { self.mode_m = value.as_f64().unwrap_or(3.0).round().clamp(1.0, 12.0) as i32; self.rebuild_field(); }
            "mode_n" => { self.mode_n = value.as_f64().unwrap_or(4.0).round().clamp(1.0, 12.0) as i32; self.rebuild_field(); }
            "shape" => { self.shape = value.as_str().unwrap_or("rect").into(); self.rebuild_field(); self.respawn_sand(); }
            "frequency" => self.frequency = value.as_f64().unwrap_or(1.2).clamp(0.2, 4.0),
            "damping" => self.damping = value.as_f64().unwrap_or(0.15).clamp(0.0, 1.0),
            "superposition" => { self.superposition = value.as_f64().unwrap_or(0.0).clamp(0.0, 1.0); self.rebuild_field(); }
            "sand_particles" => { self.sand_particles = value.as_f64().unwrap_or(2400.0).round().clamp(0.0, 8000.0) as usize; self.respawn_sand(); }
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0).round().max(1.0) as u64; self.reset(); }
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "mode_m" => ParamValue::Int(self.mode_m as i64), "mode_n" => ParamValue::Int(self.mode_n as i64),
            "shape" => ParamValue::Str(self.shape.clone()), "frequency" => ParamValue::Float(self.frequency),
            "damping" => ParamValue::Float(self.damping), "superposition" => ParamValue::Float(self.superposition),
            "sand_particles" => ParamValue::Int(self.sand_particles as i64), "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64), "preset" => ParamValue::Str(self.preset.clone()),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        let (shape, m, n, sup, freq, damp, sand) = match preset_id {
            "square" => ("rect", 4, 4, 0.0, 1.6, 0.12, 2600),
            "circular" => ("circle", 3, 4, 0.0, 1.4, 0.15, 2400),
            "superposition" => ("rect", 3, 5, 0.55, 1.8, 0.10, 3000),
            "high_freq" => ("rect", 7, 9, 0.25, 3.2, 0.08, 5000),
            _ => ("rect", 3, 4, 0.0, 1.2, 0.15, 2400),
        };
        self.shape = shape.into(); self.mode_m = m; self.mode_n = n; self.superposition = sup;
        self.frequency = freq; self.damping = damp; self.sand_particles = sand; self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let (px, py) = ((x / self.width.max(1) as f32).clamp(0.0, 1.0), (y / self.height.max(1) as f32).clamp(0.0, 1.0));
        match kind {
            PointerKind::Down | PointerKind::Move => {
                self.pointer_boost = (self.pointer_boost + 0.8).min(2.0);
                for p in &mut self.sand {
                    let (dx, dy, d2) = (p.x - px, p.y - py, (p.x - px).powi(2) + (p.y - py).powi(2));
                    if d2 < 0.015 {
                        let inv = 0.25 / (d2.sqrt() + 0.02);
                        p.vx = (p.vx + dx * inv).clamp(-0.3, 0.3); p.vy = (p.vy + dy * inv).clamp(-0.3, 0.3);
                    }
                }
            }
            PointerKind::Up => {}
            PointerKind::Wheel => self.frequency = (self.frequency + if buttons > 0 { -0.2 } else { 0.2 }).clamp(0.2, 4.0),
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let (n, nodal) = (self.field.len().max(1), self.field.iter().filter(|&&v| v.abs() < 0.08).count());
        let conc = if self.sand.is_empty() { 0.0 } else {
            self.sand.iter().filter(|p| self.mode_field(p.x, p.y).abs() < 0.18).count() as f64 / self.sand.len() as f64
        };
        let lbl = if self.shape == "circle" { "Circ" } else { "Rect" };
        vec![("Mode".into(), format!("{lbl} ({}, {})", self.mode_m, self.mode_n)), ("Frequency".into(), format!("{:.2} Hz", self.frequency)),
            ("Nodal Fraction".into(), format!("{:.1}%", nodal as f64 / n as f64 * 100.0)),
            ("Sand Concentration".into(), format!("{:.1}%", conc * 100.0)), ("Plate Energy".into(), format!("{:.4}", self.energy()))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Plate Energy".into(), self.energy())) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let vmax = 1.0 / self.drive_amp().max(0.15);
        if w == self.width as usize && h == self.height as usize {
            write_field(&self.field, w, h, out, colormap, -vmax, vmax);
        } else {
            let (sw, sh) = (self.width as usize, self.height as usize);
            self.scratch.resize(w * h, 0.0);
            for y in 0..h { let sy = (y * sh / h).min(sh - 1); for x in 0..w { self.scratch[y * w + x] = self.field[sy * sw + (x * sw / w).min(sw - 1)]; } }
            write_field(&self.scratch, w, h, out, colormap, -vmax, vmax);
        }
        let r = (w.min(h) / 240).max(1) as i32;
        for p in &self.sand {
            let (cx, cy) = ((p.x * w as f32) as i32, (p.y * h as f32) as i32);
            for yy in (cy - r).max(0)..=(cy + r).min(h as i32 - 1) {
                for xx in (cx - r).max(0)..=(cx + r).min(w as i32 - 1) {
                    let o = (yy as usize * w + xx as usize) * 4;
                    out[o..o + 4].copy_from_slice(&[245, 228, 190, 255]);
                }
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nodal_lines_near_zero_amplitude() {
        let mut sim = ChladniSim::new(200, 160, 7);
        sim.set_param("mode_m", ParamValue::Float(3.0)); sim.set_param("mode_n", ParamValue::Float(4.0));
        assert!(sim.mode_field(1.0 / 3.0, 0.25).abs() < 1e-4 && sim.mode_field(0.25, 0.5).abs() < 1e-4 && sim.mode_field(1.0 / 6.0, 1.0 / 8.0).abs() > 0.9);
        sim.set_param("shape", ParamValue::Str("circle".into()));
        assert!(sim.mode_field(0.0, 0.5).abs() < 1e-5 && sim.mode_field(0.5, 0.5).abs() < 1e-4);
    }
    #[test]
    fn sand_moves_toward_nodal_lines() {
        let mut sim = ChladniSim::new(180, 140, 13);
        sim.set_param("mode_m", ParamValue::Float(3.0)); sim.set_param("mode_n", ParamValue::Float(4.0));
        sim.set_param("sand_particles", ParamValue::Float(1200.0)); sim.reset();
        let avg = |s: &ChladniSim| s.sand.iter().map(|p| s.mode_field(p.x, p.y).abs() as f64).sum::<f64>() / s.sand.len() as f64;
        let before = avg(&sim); for _ in 0..180 { sim.step(1.0 / 60.0); } let after = avg(&sim);
        assert!(after < before * 0.65, "before={before:.3} after={after:.3}");
    }
    #[test]
    fn render_non_uniform_finite_and_presets_work() {
        let mut sim = ChladniSim::new(180, 140, 42);
        for preset in ["rectangular", "square", "circular", "superposition", "high_freq"] {
            sim.apply_preset(preset);
            assert_eq!(sim.param("preset").and_then(|v| v.as_str().map(str::to_string)), Some(preset.to_string()));
            for _ in 0..8 { sim.step(1.0 / 60.0); }
            assert!(sim.field.iter().all(|v| v.is_finite()) && sim.primary_metric().is_some() && sim.metrics().len() >= 5);
            let mut buf = vec![0u8; 180 * 140 * 4];
            assert!(sim.render_field(&mut buf, 180, 140, "copper") && buf.chunks_exact(4).all(|px| px[3] == 255) && buf.chunks_exact(4).any(|px| px[0] != buf[0] || px[1] != buf[1]));
        }
        sim.pointer(PointerKind::Down, 60.0, 50.0, 1); sim.pointer(PointerKind::Move, 80.0, 70.0, 1); sim.pointer(PointerKind::Up, 80.0, 70.0, 0); sim.step(1.0 / 60.0);
    }
}
