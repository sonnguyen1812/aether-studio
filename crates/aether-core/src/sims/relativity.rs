use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use std::f64::consts::{PI, TAU};

const VIEW_MODES: &[SelectOption] = &[
    SelectOption { value: "wavefronts", label: "Wavefronts" },
    SelectOption { value: "doppler", label: "Doppler Map" },
    SelectOption { value: "aberration", label: "Aberration" },
    SelectOption { value: "clocks", label: "Twin Clocks" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("beta", "Velocity β = v/c", 0.0, 0.95, 0.01, 0.6),
    ParamSpec::range("emit_rate", "Emit Rate", 0.5, 8.0, 0.1, 2.5),
    ParamSpec::range("frequency", "Frequency", 0.2, 4.0, 0.1, 1.0),
    ParamSpec::range("damping", "Damping", 0.0, 1.0, 0.01, 0.25),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "wavefronts", VIEW_MODES),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "doppler_shift", name: "Doppler Shift" },
    PresetSpec { id: "relativistic_jet", name: "Relativistic Jet" },
    PresetSpec { id: "twin_clock", name: "Twin Clock" },
    PresetSpec { id: "aberration_cone", name: "Aberration Cone" },
    PresetSpec { id: "light_cone", name: "Light Cone" },
];
const C: f64 = 0.85;
const LIM: f64 = 0.82;

#[derive(Clone, Copy)]
struct Wavefront { x: f64, y: f64, t_emit: f64, theta_emit: f64 }

pub fn gamma_of(beta: f64) -> f64 {
    let b = beta.clamp(0.0, 0.999999);
    1.0 / (1.0 - b * b).sqrt()
}
pub fn doppler_factor(beta: f64, cos_theta: f64) -> f64 {
    let b = beta.clamp(0.0, 0.999999);
    1.0 / (gamma_of(b) * (1.0 - b * cos_theta.clamp(-1.0, 1.0)))
}
fn doppler_rgb(d: f64) -> [f32; 3] {
    let u = ((d.max(1e-3).ln() * 0.9 + 1.0) * 0.5).clamp(0.0, 1.0) as f32;
    let (r, b) = (1.0 - u, u);
    let g = (0.3 + 0.5 * (1.0 - (2.0 * u - 1.0).abs())).clamp(0.0, 1.0);
    [0.1 + 0.9 * r, g, 0.1 + 0.9 * b]
}

pub struct RelativitySim {
    width: u32, height: u32, seed: u64,
    beta: f64, emit_rate: f64, frequency: f64, damping: f64, time_scale: f64, view_mode: String,
    ex: f64, ey: f64, angle: f64, vx: f64, vy: f64,
    wavefronts: Vec<Wavefront>, t: f64, steps: u64, emit_acc: f64, lab_clock: f64, proper_clock: f64, dragging: bool,
}

impl RelativitySim {
    pub const META: SimMeta = SimMeta {
        id: "relativity", name: "Special Relativity Doppler", category: "Relativity",
        description: "Light wavefronts emitted by a relativistic moving source: Lorentz-contracted wavefront bunching ahead, relativistic Doppler shift, aberration of rays, and time dilation clocks.",
        equation: "D = 1 / (γ (1 − β cos θ)),  γ = 1 / √(1 − β²)", controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width: width.max(64), height: height.max(64), seed: if seed == 0 { 1337 } else { seed },
            beta: 0.6, emit_rate: 2.5, frequency: 1.0, damping: 0.25, time_scale: 1.0, view_mode: "wavefronts".into(),
            ex: -0.35, ey: 0.0, angle: 0.0, vx: 1.0, vy: 0.0, wavefronts: Vec::new(), t: 0.0, steps: 0, emit_acc: 0.0,
            lab_clock: 0.0, proper_clock: 0.0, dragging: false };
        s.reset(); s
    }
    fn sync_velocity(&mut self) { self.vx = self.angle.cos(); self.vy = self.angle.sin(); }
    fn emit(&mut self) { self.wavefronts.push(Wavefront { x: self.ex, y: self.ey, t_emit: self.t, theta_emit: self.angle }); }
    fn to_screen(&self, x: f64, y: f64, w: f32, h: f32) -> (f32, f32) {
        let scale = (w.min(h) * 0.5) as f64;
        ((w as f64 * 0.5 + x * scale) as f32, (h as f64 * 0.5 - y * scale) as f32)
    }
    fn doppler_forward(&self) -> f64 { doppler_factor(self.beta, 1.0) }
}

impl Simulation for RelativitySim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) {
        self.wavefronts.clear();
        self.ex = -0.35; self.ey = 0.0; self.angle = 0.0; self.sync_velocity();
        self.t = 0.0; self.steps = 0; self.emit_acc = 0.0; self.lab_clock = 0.0; self.proper_clock = 0.0; self.dragging = false;
    }
    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 { return; }
        let d = dt as f64 * self.time_scale;
        self.t += d; self.lab_clock += d; self.steps += 1;
        self.proper_clock += d / gamma_of(self.beta);
        self.ex += self.vx * self.beta * C * d;
        self.ey += self.vy * self.beta * C * d;
        if self.ex.abs() > LIM { self.ex = self.ex.clamp(-LIM, LIM); self.angle = PI - self.angle; self.sync_velocity(); }
        if self.ey.abs() > LIM { self.ey = self.ey.clamp(-LIM, LIM); self.angle = -self.angle; self.sync_velocity(); }
        self.emit_acc += d * self.emit_rate;
        while self.emit_acc >= 1.0 { self.emit_acc -= 1.0; self.emit(); }
        let keep = (1.0 / (0.02 + self.damping).max(0.02)).min(3.0);
        let t = self.t;
        self.wavefronts.retain(|wf| t - wf.t_emit < keep);
        if self.wavefronts.len() > 512 { let drop = self.wavefronts.len() - 512; self.wavefronts.drain(..drop); }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "beta" => if let Some(v) = value.as_f64() { self.beta = v.clamp(0.0, 0.95); },
            "emit_rate" => if let Some(v) = value.as_f64() { self.emit_rate = v.clamp(0.5, 8.0); },
            "frequency" => if let Some(v) = value.as_f64() { self.frequency = v.clamp(0.2, 4.0); },
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 1.0); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); },
            "view_mode" => if let Some(s) = value.as_str() {
                if VIEW_MODES.iter().any(|o| o.value == s) { self.view_mode = s.to_string(); }
            },
            "seed" => if let Some(v) = value.as_f64() { self.seed = v.round().max(1.0) as u64; },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "beta" => ParamValue::Float(self.beta), "emit_rate" => ParamValue::Float(self.emit_rate),
            "frequency" => ParamValue::Float(self.frequency), "damping" => ParamValue::Float(self.damping),
            "time_scale" => ParamValue::Float(self.time_scale), "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64), _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.beta = 0.6; self.emit_rate = 2.5; self.frequency = 1.0; self.damping = 0.25; self.time_scale = 1.0;
        self.view_mode = "wavefronts".into();
        match preset_id {
            "doppler_shift" => {}
            "relativistic_jet" => { self.beta = 0.92; self.emit_rate = 4.0; self.frequency = 1.5; self.damping = 0.15; self.time_scale = 0.8; self.view_mode = "doppler".into(); }
            "twin_clock" => { self.beta = 0.8; self.emit_rate = 1.5; self.damping = 0.3; self.view_mode = "clocks".into(); }
            "aberration_cone" => { self.beta = 0.75; self.emit_rate = 2.0; self.view_mode = "aberration".into(); }
            "light_cone" => { self.beta = 0.4; self.emit_rate = 3.5; self.frequency = 1.2; self.damping = 0.1; }
            _ => {}
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        let scale = (self.width.min(self.height) as f64) * 0.5;
        let wx = (x as f64 - self.width as f64 * 0.5) / scale;
        let wy = -(y as f64 - self.height as f64 * 0.5) / scale;
        match kind {
            PointerKind::Down | PointerKind::Move => {
                if kind == PointerKind::Down { self.dragging = true; }
                if !self.dragging { return; }
                self.ex = wx.clamp(-LIM, LIM); self.ey = wy.clamp(-LIM, LIM);
                let r = (wx * wx + wy * wy).sqrt();
                if r > 0.02 { self.angle = wy.atan2(wx); self.sync_velocity(); }
                self.beta = (r / 0.75).clamp(0.05, 0.95);
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => self.beta = (self.beta + 0.03).clamp(0.0, 0.95),
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let g = gamma_of(self.beta);
        let dil = self.lab_clock / self.proper_clock.max(1e-9);
        vec![
            ("Doppler Factor".into(), format!("{:.4}", self.doppler_forward())),
            ("Gamma".into(), format!("{:.4}", g)),
            ("Time Dilation".into(), format!("{:.4}", dil)),
            ("Wavefront Count".into(), format!("{}", self.wavefronts.len())),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Doppler Factor".into(), self.doppler_forward())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width as f32, height as f32);
        if w <= 0.0 || h <= 0.0 { return false; }
        let scale = w.min(h) * 0.5;
        let g = gamma_of(self.beta);
        let (ex, ey) = self.to_screen(self.ex, self.ey, w, h);
        let t = self.t;
        for wf in &self.wavefronts {
            let age = (t - wf.t_emit).max(0.0);
            let r = age * C;
            if r < 0.004 { continue; }
            let fade = (1.0 - (age / 3.0).clamp(0.0, 1.0)) as f32;
            let alpha = (0.25 + 0.75 * fade) * 0.9;
            if self.view_mode == "clocks" {
                let (cx, cy) = self.to_screen(wf.x, wf.y, w, h);
                dl.circle(cx, cy, (r * scale as f64) as f32, [0.45, 0.8, 1.0], alpha * 0.7);
            } else {
                let n = if self.view_mode == "doppler" { 20 } else { 12 };
                let mut prev = self.to_screen(wf.x + r * wf.theta_emit.cos(), wf.y + r * wf.theta_emit.sin(), w, h);
                for k in 1..=n {
                    let phi = wf.theta_emit + TAU * k as f64 / n as f64;
                    let cur = self.to_screen(wf.x + r * phi.cos(), wf.y + r * phi.sin(), w, h);
                    let rgb = doppler_rgb(doppler_factor(self.beta, (phi - wf.theta_emit).cos()));
                    dl.line(prev.0, prev.1, cur.0, cur.1, rgb, alpha);
                    prev = cur;
                }
            }
        }
        if self.view_mode != "clocks" {
            let n_rays = if self.view_mode == "aberration" { 24 } else { 12 };
            let len = if self.view_mode == "aberration" { 0.55 } else { 0.38 };
            for k in 0..n_rays {
                let phi_p = TAU * k as f64 / n_rays as f64;
                let (cp, sp) = (phi_p.cos(), phi_p.sin());
                let denom = 1.0 + self.beta * cp;
                let cos_lab = ((cp + self.beta) / denom).clamp(-1.0, 1.0);
                let sin_lab = sp / (g * denom);
                let lab = self.angle + sin_lab.atan2(cos_lab);
                let (x1, y1) = self.to_screen(self.ex, self.ey, w, h);
                let (x2, y2) = self.to_screen(self.ex + lab.cos() * len, self.ey + lab.sin() * len, w, h);
                dl.line(x1, y1, x2, y2, doppler_rgb(doppler_factor(self.beta, cos_lab)), 0.5);
            }
        }
        let vlen = 0.08 + 0.32 * self.beta;
        let (tx, ty) = (self.ex + self.vx * vlen, self.ey + self.vy * vlen);
        let (vx2, vy2) = self.to_screen(tx, ty, w, h);
        dl.line(ex, ey, vx2, vy2, [1.0, 0.85, 0.25], 0.95);
        for s in [-1.0, 1.0] {
            let a = self.angle + PI + s * 0.45; let (hx, hy) = self.to_screen(tx + a.cos() * 0.06, ty + a.sin() * 0.06, w, h);
            dl.line(vx2, vy2, hx, hy, [1.0, 0.85, 0.25], 0.95);
        }
        let pulse = 1.0 + 0.15 * (self.t * self.frequency * TAU).sin();
        dl.circle(ex, ey, (6.0 * pulse) as f32, [1.0, 1.0, 1.0], 0.95);
        dl.circle(ex, ey, (2.5 * pulse) as f32, [1.0, 0.85, 0.25], 1.0);
        if self.view_mode == "clocks" {
            let r = (w.min(h) * 0.07).max(12.0);
            let (lx, ly) = (r * 1.8, h - r * 1.8);
            let (px, py) = (w - r * 1.8, h - r * 1.8);
            dl.circle(lx, ly, r, [0.6, 0.9, 1.0], 0.9);
            dl.circle(px, py, r, [1.0, 0.65, 0.45], 0.9);
            let a1 = (self.lab_clock * self.frequency * TAU) as f32;
            let a2 = (self.proper_clock * self.frequency * TAU) as f32;
            dl.line(lx, ly, lx + r * 0.8 * a1.sin(), ly - r * 0.8 * a1.cos(), [0.6, 0.9, 1.0], 1.0);
            dl.line(px, py, px + r * 0.8 * a2.sin(), py - r * 0.8 * a2.cos(), [1.0, 0.65, 0.45], 1.0);
        }
        let bar_w = (w * 0.28).max(80.0);
        let (x0, y0, n_leg) = ((w - bar_w) * 0.5, h - 16.0, 24);
        for i in 0..n_leg {
            let u = i as f64 / (n_leg - 1) as f64;
            let rgb = doppler_rgb(0.25 * 16.0f64.powf(u));
            let xa = x0 + bar_w * i as f32 / n_leg as f32;
            let xb = x0 + bar_w * (i + 1) as f32 / n_leg as f32;
            dl.line(xa, y0, xb, y0, rgb, 0.95);
            dl.line(xa, y0 - 4.0, xa, y0 + 4.0, rgb, 0.95);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn doppler_factor_formula() {
        let beta: f64 = 0.6;
        let g = 1.0 / (1.0 - beta * beta).sqrt();
        for deg in [0.0_f64, 45.0, 90.0, 135.0, 180.0] {
            let th = deg.to_radians();
            let expected = 1.0 / (g * (1.0 - beta * th.cos()));
            assert!((doppler_factor(beta, th.cos()) - expected).abs() < 1e-12);
        }
        let fwd = ((1.0 + beta) / (1.0 - beta)).sqrt();
        assert!((doppler_factor(beta, 1.0) - fwd).abs() < 1e-12);
        assert!((doppler_factor(beta, -1.0) - 1.0 / fwd).abs() < 1e-12);
    }
    #[test]
    fn wavefronts_bunch_ahead_at_high_beta() {
        let mut s = RelativitySim::new(320, 240, 42);
        s.set_param("beta", ParamValue::Float(0.75));
        s.set_param("emit_rate", ParamValue::Float(4.0));
        s.set_param("damping", ParamValue::Float(0.0));
        s.reset();
        s.ex = -0.5; s.ey = 0.0; s.angle = 0.0; s.sync_velocity();
        for _ in 0..80 { s.step(1.0 / 60.0); }
        assert!(s.wavefronts.len() >= 4, "only {} wavefronts", s.wavefronts.len());
        let t = s.t;
        let mut ahead: Vec<f64> = s.wavefronts.iter().map(|wf| wf.x + (t - wf.t_emit) * C).collect();
        let mut behind: Vec<f64> = s.wavefronts.iter().map(|wf| wf.x - (t - wf.t_emit) * C).collect();
        ahead.sort_by(|a, b| a.partial_cmp(b).unwrap());
        behind.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let gap_ahead = (ahead[ahead.len() - 1] - ahead[0]) / (ahead.len() - 1) as f64;
        let gap_behind = (behind[behind.len() - 1] - behind[0]) / (behind.len() - 1) as f64;
        assert!(gap_ahead > 0.0 && gap_ahead < gap_behind * 0.5, "ahead {gap_ahead} behind {gap_behind}");
    }
    #[test]
    fn render_and_presets() {
        let mut s = RelativitySim::new(320, 240, 42);
        for p in PRESETS {
            s.apply_preset(p.id);
            for _ in 0..20 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 320, 240));
            assert!(!dl.segments.is_empty() && !dl.circles.is_empty(), "empty drawlist for {}", p.id);
            assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
            assert!(s.metrics().len() >= 5 && s.primary_metric().is_some());
        }
    }
}
