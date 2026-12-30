use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
const SOURCE_MODES: &[SelectOption] = &[
    SelectOption { value: "pulse", label: "Gaussian Pulse" }, SelectOption { value: "continuous", label: "Continuous Wave" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("source_mode", "Source", "pulse", SOURCE_MODES),
    ParamSpec::range("pulse_freq", "Pulse Freq", 0.01, 0.15, 0.005, 0.04),
    ParamSpec::range("pulse_width", "Pulse Width", 4.0, 40.0, 1.0, 12.0),
    ParamSpec::range("n_dielectric", "Index n", 1.0, 4.0, 0.1, 2.0),
    ParamSpec::range("slab_width", "Slab Width", 0.0, 200.0, 5.0, 60.0),
    ParamSpec::range("damping", "Damping", 0.0, 0.02, 0.0005, 0.0005),
    ParamSpec::range("dt", "CFL dt", 0.1, 0.9, 0.05, 0.5),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "vacuum_pulse", name: "Vacuum Pulse" },
    PresetSpec { id: "dielectric_slab", name: "Dielectric Slab" },
    PresetSpec { id: "fabry_perot", name: "Fabry-Perot Cavity" },
    PresetSpec { id: "standing_wave", name: "Standing Wave" },
    PresetSpec { id: "impedance_mismatch", name: "Impedance Mismatch" },
];
const NX: usize = 400; const HIST: usize = 160; const SRC_X: usize = 24;
pub struct EmWaveSim {
    width: u32, height: u32, seed: u64, source_mode: String,
    pulse_freq: f64, pulse_width: f64, n_dielectric: f64, slab_width: f64,
    damping: f64, cfl: f64, time_scale: f64, reflective: bool,
    e: Vec<f64>, b: Vec<f64>, eps: Vec<f64>, hist: Vec<f32>, hist_head: usize,
    t: f64, steps: u64, e_energy: f64, b_energy: f64, refl: f64, trans: f64,
    render_buf: Vec<f32>, dragging: bool,
}
impl EmWaveSim {
    pub const META: SimMeta = SimMeta {
        id: "em_wave", name: "1D Maxwell EM Waves", category: "Electromagnetism",
        description: "1D FDTD Maxwell solver (Yee grid for E_y and B_z) with Mur absorbing boundaries, dielectric slab reflection/transmission, Fabry-Perot cavity, and standing waves.",
        equation: "∂B_z/∂t = -∂E_y/∂x,  ∂E_y/∂t = -(1/ε) ∂B_z/∂x,  ε = n²",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), seed: if seed == 0 { 1337 } else { seed },
            source_mode: "pulse".into(), pulse_freq: 0.04, pulse_width: 12.0, n_dielectric: 2.0, slab_width: 60.0,
            damping: 0.0005, cfl: 0.5, time_scale: 1.0, reflective: false,
            e: vec![0.0; NX], b: vec![0.0; NX], eps: vec![1.0; NX], hist: vec![0.0; HIST * NX], hist_head: 0,
            t: 0.0, steps: 0, e_energy: 0.0, b_energy: 0.0, refl: 0.0, trans: 0.0, render_buf: Vec::new(), dragging: false,
        };
        s.rebuild_eps(); s.reset(); s
    }
    fn slab_range(&self) -> (usize, usize) {
        let sw = self.slab_width.round().clamp(0.0, (NX - 80) as f64) as usize;
        if sw == 0 { return (NX / 2, NX / 2); }
        let start = NX / 2 - sw / 2; (start, start + sw)
    }
    fn rebuild_eps(&mut self) {
        let eps_d = self.n_dielectric * self.n_dielectric; let (a, b) = self.slab_range();
        for i in 0..NX { self.eps[i] = if i >= a && i < b { eps_d } else { 1.0 }; }
    }
    fn inject_pulse_at(&mut self, cx: f32, amp: f64) {
        let sigma = self.pulse_width.max(1.0);
        for i in 1..NX - 1 { let d = (i as f64 - cx as f64) / sigma; self.e[i] += amp * (-0.5 * d * d).exp(); }
    }
    fn record_history(&mut self) {
        let row = self.hist_head * NX;
        for i in 0..NX { self.hist[row + i] = self.e[i] as f32; }
        self.hist_head = (self.hist_head + 1) % HIST;
    }
    fn step_yee(&mut self) {
        let s = self.cfl.clamp(0.05, 0.95);
        let (e0_old, e1_old, en_old, enm_old) = (self.e[0], self.e[1], self.e[NX - 1], self.e[NX - 2]);
        for i in 0..NX - 1 { self.b[i] -= s * (self.e[i + 1] - self.e[i]); }
        for i in 1..NX - 1 { self.e[i] -= (s / self.eps[i]) * (self.b[i] - self.b[i - 1]); }
        if self.reflective { self.e[0] = 0.0; self.e[NX - 1] = 0.0; } else {
            let mur = (s - 1.0) / (s + 1.0);
            self.e[0] = e1_old + mur * (self.e[1] - e0_old); self.e[NX - 1] = enm_old + mur * (self.e[NX - 2] - en_old);
        }
        if self.source_mode == "continuous" { self.e[SRC_X] += 0.4 * (std::f64::consts::TAU * self.pulse_freq * self.t).sin() * s; }
        let damp = (1.0 - self.damping).clamp(0.0, 1.0);
        if damp < 1.0 { for v in self.e.iter_mut() { *v *= damp; } for v in self.b.iter_mut() { *v *= damp; } }
        self.t += s; self.steps += 1;
    }
    fn update_diagnostics(&mut self) {
        let (sa, sb) = self.slab_range(); let (mut ee, mut be, mut left, mut right) = (0.0, 0.0, 0.0, 0.0);
        for i in 0..NX {
            let ev = self.e[i] * self.e[i]; let bv = if i < NX - 1 { self.b[i] * self.b[i] } else { 0.0 };
            ee += ev; be += bv;
            if i < sa { left += ev + bv; } else if i >= sb { right += ev + bv; }
        }
        self.e_energy = 0.5 * ee; self.b_energy = 0.5 * be; let tot = left + right;
        self.refl = if tot > 1e-12 { left / tot } else { 0.0 }; self.trans = if tot > 1e-12 { right / tot } else { 0.0 };
    }
}
impl Simulation for EmWaveSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) {
        self.e.fill(0.0); self.b.fill(0.0); self.hist.fill(0.0);
        self.hist_head = 0; self.t = 0.0; self.steps = 0; self.dragging = false; self.rebuild_eps();
        if self.source_mode == "pulse" { let shift = ((self.seed % 7) as f64 - 3.0) * 0.5; self.inject_pulse_at(SRC_X as f32 + shift as f32, 1.0); }
        self.record_history(); self.update_diagnostics();
    }
    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 { return; }
        let sub = ((dt as f64 * 60.0 * self.time_scale).round() as usize).clamp(1, 4);
        for _ in 0..sub { self.step_yee(); }
        self.record_history(); self.update_diagnostics();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "source_mode" => if let Some(s) = value.as_str() { self.source_mode = s.to_string(); },
            "pulse_freq" => if let Some(v) = value.as_f64() { self.pulse_freq = v.clamp(0.01, 0.15); },
            "pulse_width" => if let Some(v) = value.as_f64() { self.pulse_width = v.clamp(4.0, 40.0); },
            "n_dielectric" => if let Some(v) = value.as_f64() { self.n_dielectric = v.clamp(1.0, 4.0); self.rebuild_eps(); },
            "slab_width" => if let Some(v) = value.as_f64() { self.slab_width = v.clamp(0.0, 200.0); self.rebuild_eps(); },
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 0.02); },
            "dt" => if let Some(v) = value.as_f64() { self.cfl = v.clamp(0.1, 0.9); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); },
            "seed" => if let Some(v) = value.as_f64() { self.seed = v.round().max(1.0) as u64; },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "source_mode" => ParamValue::Str(self.source_mode.clone()),
            "pulse_freq" => ParamValue::Float(self.pulse_freq), "pulse_width" => ParamValue::Float(self.pulse_width),
            "n_dielectric" => ParamValue::Float(self.n_dielectric), "slab_width" => ParamValue::Float(self.slab_width),
            "damping" => ParamValue::Float(self.damping), "dt" => ParamValue::Float(self.cfl),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.source_mode = "pulse".into(); self.pulse_freq = 0.04; self.pulse_width = 12.0;
        self.n_dielectric = 2.0; self.slab_width = 60.0; self.damping = 0.0005; self.cfl = 0.5; self.time_scale = 1.0; self.reflective = false;
        match preset_id {
            "vacuum_pulse" => { self.n_dielectric = 1.0; self.slab_width = 0.0; self.damping = 0.0002; }
            "dielectric_slab" => { self.n_dielectric = 2.0; self.slab_width = 60.0; }
            "fabry_perot" => { self.n_dielectric = 2.5; self.slab_width = 90.0; self.source_mode = "continuous".into(); self.pulse_freq = 0.035; self.damping = 0.0001; }
            "standing_wave" => { self.n_dielectric = 1.0; self.slab_width = 0.0; self.source_mode = "continuous".into(); self.pulse_freq = 0.02; self.reflective = true; self.damping = 0.0; }
            "impedance_mismatch" => { self.n_dielectric = 3.5; self.slab_width = 30.0; self.pulse_width = 10.0; }
            _ => {}
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        let cx = (x.clamp(0.0, (self.width - 1) as f32) / self.width.max(1) as f32) * NX as f32;
        match kind {
            PointerKind::Down => { self.dragging = true; self.inject_pulse_at(cx, 1.0); }
            PointerKind::Move => if self.dragging { self.inject_pulse_at(cx, 0.5); },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("E Energy".into(), format!("{:.4}", self.e_energy)), ("B Energy".into(), format!("{:.4}", self.b_energy)),
            ("Total Energy".into(), format!("{:.4}", self.e_energy + self.b_energy)), ("Reflection".into(), format!("{:.3}", self.refl)),
            ("Transmission".into(), format!("{:.3}", self.trans)), ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Total Energy".into(), self.e_energy + self.b_energy)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        self.render_buf.resize(w * h, 0.0); let kh = (h * 2 / 3).max(1); let (sa, sb) = self.slab_range();
        let mut peak = 0.0f32; for v in &self.e { peak = peak.max(v.abs() as f32); } let scale = peak.max(0.2);
        for y in 0..kh {
            let age = ((kh - 1 - y) * HIST / kh).min(HIST - 1); let row = (self.hist_head + HIST - 1 - age) % HIST;
            for x in 0..w { let cx = (x * NX / w).min(NX - 1); self.render_buf[y * w + x] = self.hist[row * NX + cx]; }
        }
        for y in kh..h {
            let vy = (y - kh) as f32 / (h - kh).max(1) as f32;
            for x in 0..w {
                let cx = (x * NX / w).min(NX - 1);
                let ev = self.e[cx] as f32; let bv = if cx < NX - 1 { self.b[cx] as f32 } else { 0.0 };
                let wave = (ev + 0.5 * bv) / scale;
                let band = if cx >= sa && cx < sb { 0.35 + 0.25 * (vy - 0.5).abs() } else { 0.0 };
                self.render_buf[y * w + x] = wave * 1.2 + band;
            }
        }
        write_field(&self.render_buf, w, h, out, colormap, -scale * 1.4, scale * 1.4);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn make_sim() -> EmWaveSim {
        let mut s = EmWaveSim::new(320, 240, 42);
        s.set_param("source_mode", ParamValue::Str("pulse".into())); s.set_param("damping", ParamValue::Float(0.0)); s.set_param("dt", ParamValue::Float(0.5)); s
    }
    #[test]
    fn cfl_stability_finite_energy() {
        let mut s = make_sim(); s.set_param("n_dielectric", ParamValue::Float(3.0)); s.set_param("slab_width", ParamValue::Float(80.0)); s.set_param("dt", ParamValue::Float(0.9)); s.reset();
        for _ in 0..200 { s.step(1.0 / 60.0); assert!(s.e.iter().all(|v| v.is_finite()) && s.b.iter().all(|v| v.is_finite())); }
        let e = s.e_energy + s.b_energy; assert!(e.is_finite() && e > 0.0 && e < 100.0, "energy out of bounds: {e}");
    }
    #[test]
    fn pulse_propagates_at_c() {
        let mut s = make_sim(); s.set_param("slab_width", ParamValue::Float(0.0)); s.reset(); for _ in 0..60 { s.step_yee(); }
        let expected_x = SRC_X as f64 + 60.0 * 0.5; let (mut peak_x, mut peak_v) = (0usize, 0.0f64);
        for i in 0..NX { if s.e[i].abs() > peak_v { peak_v = s.e[i].abs(); peak_x = i; } }
        assert!((peak_x as f64 - expected_x).abs() < 10.0, "peak at {peak_x}, expected ~{expected_x}");
    }
    #[test]
    fn dielectric_reflection_and_transmission() {
        let mut s = make_sim(); s.set_param("n_dielectric", ParamValue::Float(2.0)); s.set_param("slab_width", ParamValue::Float(40.0)); s.reset();
        for _ in 0..560 { s.step_yee(); } s.update_diagnostics();
        let (sa, sb) = s.slab_range();
        assert!(s.refl > 0.0 && s.trans > 0.0, "refl {} trans {}", s.refl, s.trans);
        assert!(s.e[..sa].iter().any(|v| v.abs() > 1e-4), "no reflected wave left of slab");
        assert!(s.e[sb..].iter().any(|v| v.abs() > 1e-4), "no transmitted wave right of slab");
    }
    #[test]
    fn render_non_uniform() {
        let mut s = make_sim(); s.set_param("slab_width", ParamValue::Float(60.0)); s.reset(); for _ in 0..20 { s.step(1.0 / 60.0); }
        let mut buf = vec![0u8; 160 * 120 * 4]; assert!(s.render_field(&mut buf, 160, 120, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        let first = (buf[0], buf[1], buf[2]); assert!(buf.chunks_exact(4).any(|px| (px[0], px[1], px[2]) != first));
        assert!(s.metrics().len() >= 6 && s.primary_metric().is_some());
    }
}
