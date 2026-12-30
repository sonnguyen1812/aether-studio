use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use std::f64::consts::{FRAC_PI_2, TAU};

const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "strain", label: "Quadrupole Strain" },
    SelectOption { value: "chirp", label: "Chirp Waveform" },
    SelectOption { value: "ringdown", label: "Ringdown" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("mass1", "Primary Mass", 0.2, 3.0, 0.05, 0.6),
    ParamSpec::range("mass2", "Secondary Mass", 0.2, 3.0, 0.05, 0.5),
    ParamSpec::range("eccentricity", "Eccentricity", 0.0, 0.85, 0.01, 0.1),
    ParamSpec::range("distance", "Distance", 0.25, 3.0, 0.05, 1.0),
    ParamSpec::range("frequency_scale", "Frequency Scale", 0.2, 3.0, 0.05, 1.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.05, 1.0),
    ParamSpec::select("view_mode", "View Mode", "strain", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "binary_inspiral", name: "Binary Inspiral" },
    PresetSpec { id: "chirp", name: "Chirp" },
    PresetSpec { id: "ringdown", name: "Ringdown" },
    PresetSpec { id: "circular_orbit", name: "Circular Orbit" },
    PresetSpec { id: "extreme_mass_ratio", name: "Extreme Mass Ratio" },
];
static META_DEF: SimMeta = SimMeta {
    id: "grav_wave", name: "Gravitational Wave Chirp", category: "Astrophysics",
    description: "Compact binary inspiral emitting quadrupole gravitational waves with chirping frequency.",
    equation: "f_orb = sqrt(GM/a^3), h ~ (M/a)/D, da/dt = -(64/5) m1 m2 M / a^3",
    controls: CONTROLS, presets: PRESETS, default_colormap: "plasma",
};

pub struct GravWaveSim {
    w: u32, h: u32,
    mass1: f64, mass2: f64, ecc: f64, distance: f64, freq_scale: f64, time_scale: f64,
    view_mode: String, seed: i64,
    a: f64, a_init: f64, phi: f64, t: f64, ringdown: f64, steps: u64,
}

impl GravWaveSim {
    pub const META: SimMeta = META_DEF;
    pub fn new(w: u32, h: u32, seed: u64) -> Self {
        let mut s = Self {
            w: w.max(64), h: h.max(64), mass1: 0.6, mass2: 0.5, ecc: 0.1, distance: 1.0,
            freq_scale: 1.0, time_scale: 1.0, view_mode: "strain".into(), seed: seed as i64,
            a: 1.4, a_init: 1.4, phi: 0.0, t: 0.0, ringdown: 0.0, steps: 0,
        };
        s.reset();
        s
    }
    fn total_mass(&self) -> f64 { (self.mass1 + self.mass2).max(1e-3) }
    fn f_orb(&self) -> f64 { (self.total_mass() / self.a.powi(3)).sqrt() * self.freq_scale }
    fn gw_freq(&self) -> f64 { 2.0 * self.f_orb() }
    fn strain(&self) -> f64 {
        let base = (0.25 * self.total_mass() / self.a) / self.distance.max(0.05);
        let ecc_f = 1.0 / (1.0 - self.ecc * self.ecc).max(0.05);
        let rd = if self.ringdown > 0.0 { (-self.ringdown * 2.5).exp() } else { 1.0 };
        base * ecc_f * rd
    }
    fn da_dt(&self) -> f64 {
        let e2 = (1.0 - self.ecc * self.ecc).max(0.04);
        0.015 * (64.0 / 5.0) * self.mass1 * self.mass2 * self.total_mass() / (self.a.powi(3) * e2.powf(3.5)) * self.time_scale
    }
    fn chirp_rate(&self) -> f64 { 1.5 * self.gw_freq() * self.da_dt() / self.a.max(0.05) }
}

impl Simulation for GravWaveSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.w = width.max(64); self.h = height.max(64); }
    fn reset(&mut self) {
        self.a = 1.4; self.a_init = 1.4; self.phi = 0.0; self.t = 0.0; self.ringdown = 0.0; self.steps = 0;
    }
    fn step(&mut self, dt: f32) {
        let dt = (dt as f64).clamp(0.0, 0.1);
        if self.ringdown > 0.0 {
            self.ringdown += dt; self.t += dt; self.steps += 1;
            self.phi = (self.phi + self.f_orb() * dt * 4.0) % TAU;
            if self.ringdown > 3.0 { self.reset(); }
            return;
        }
        self.a -= self.da_dt() * dt;
        if self.a <= 0.28 { self.a = 0.28; self.ringdown = 1e-4; }
        self.phi = (self.phi + self.f_orb() * dt * 4.0) % TAU;
        self.t += dt; self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "mass1" => if let Some(v) = value.as_f64() { self.mass1 = v.clamp(0.1, 5.0); },
            "mass2" => if let Some(v) = value.as_f64() { self.mass2 = v.clamp(0.1, 5.0); },
            "eccentricity" => if let Some(v) = value.as_f64() { self.ecc = v.clamp(0.0, 0.95); },
            "distance" => if let Some(v) = value.as_f64() { self.distance = v.clamp(0.1, 10.0); },
            "frequency_scale" => if let Some(v) = value.as_f64() { self.freq_scale = v.clamp(0.05, 10.0); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.0, 10.0); },
            "seed" => if let Some(v) = value.as_f64() { self.seed = v as i64; },
            "view_mode" => if let Some(s) = value.as_str() { self.view_mode = s.to_string(); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "mass1" => ParamValue::Float(self.mass1), "mass2" => ParamValue::Float(self.mass2),
            "eccentricity" => ParamValue::Float(self.ecc), "distance" => ParamValue::Float(self.distance),
            "frequency_scale" => ParamValue::Float(self.freq_scale), "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed), "view_mode" => ParamValue::Str(self.view_mode.clone()),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.reset();
        let (m1, m2, e, d, fs, ts, mode, a, rd) = match preset_id {
            "chirp" => (0.8, 0.7, 0.0, 0.8, 1.5, 2.0, "chirp", 0.95, 0.0),
            "ringdown" => (0.7, 0.6, 0.0, 1.0, 1.2, 1.0, "ringdown", 0.32, 0.15),
            "circular_orbit" => (0.6, 0.5, 0.0, 1.0, 0.7, 0.25, "strain", 1.15, 0.0),
            "extreme_mass_ratio" => (1.8, 0.2, 0.2, 1.2, 1.0, 1.0, "strain", 1.5, 0.0),
            _ => (0.6, 0.5, 0.1, 1.0, 1.0, 1.0, "strain", 1.4, 0.0),
        };
        self.mass1 = m1; self.mass2 = m2; self.ecc = e; self.distance = d;
        self.freq_scale = fs; self.time_scale = ts; self.view_mode = mode.into();
        self.a = a; self.ringdown = rd; self.a_init = a.max(0.4);
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind == PointerKind::Up || kind == PointerKind::Wheel { return; }
        let nx = (x / self.w.max(1) as f32).clamp(0.0, 1.0) as f64;
        let ny = (y / self.h.max(1) as f32).clamp(0.0, 1.0) as f64;
        self.phi = nx * TAU;
        self.a = (0.25 + (1.0 - ny) * 1.75).clamp(0.25, 2.0);
        self.ringdown = 0.0;
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("GW Frequency".into(), format!("{:.3} Hz", self.gw_freq())),
            ("Strain Amplitude".into(), format!("{:.4}", self.strain())),
            ("Chirp Rate".into(), format!("{:.4} Hz/s", self.chirp_rate())),
            ("Separation".into(), format!("{:.3} R", self.a)),
            ("Steps".into(), self.steps.to_string()),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("GW Frequency".into(), self.gw_freq())) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width.max(1) as usize, height.max(1) as usize);
        if out.len() < w * h * 4 { return false; }
        let mut field = vec![0.0f32; w * h];
        let strip = (h / 5).clamp(16, h / 2);
        let play_h = h - strip;
        let (cx, cy) = (w as f64 * 0.5, play_h as f64 * 0.5);
        let scale = (w.min(play_h) as f64 * 0.44) / 2.2;
        let (m, a, f_gw, amp, phi, mode) = (self.total_mass(), self.a, self.gw_freq(), self.strain(), self.phi, self.view_mode.as_str());
        let k = TAU * f_gw / 1.4;
        let (r1, r2) = (a * self.mass2 / m, a * self.mass1 / m);
        let (p1x, p1y) = (cx - r1 * phi.cos() * scale, cy - r1 * phi.sin() * scale);
        let (p2x, p2y) = (cx + r2 * phi.cos() * scale, cy + r2 * phi.sin() * scale);
        for py in 0..play_h {
            for px in 0..w {
                let (x, y) = ((px as f64 - cx) / scale, (cy - py as f64) / scale);
                let (r, theta) = ((x * x + y * y).sqrt().max(1e-4), y.atan2(x));
                let env = amp * (a / (r + 0.35)) * (-0.45 * r).exp();
                let dphi = 2.0 * (theta - phi) + k * r;
                let near = (2.0 * theta - 2.0 * phi).cos() * amp * a / (r * r + 0.18);
                let mut v = match mode {
                    "chirp" => 0.55 * dphi.cos() * env + 0.35 * near,
                    "ringdown" => 0.7 * (2.0 * theta).cos() * (0.85 * dphi).cos() * env + 0.3 * near,
                    _ => (0.75 * dphi.cos() + 0.45 * (dphi + FRAC_PI_2).cos()) * env + 0.45 * near,
                };
                let d1 = ((px as f64 - p1x).powi(2) + (py as f64 - p1y).powi(2)).sqrt();
                let d2 = ((px as f64 - p2x).powi(2) + (py as f64 - p2y).powi(2)).sqrt();
                if d1 < 3.5 || d2 < 3.5 { v = 1.2; }
                field[py * w + px] = v.clamp(-1.2, 1.2) as f32;
            }
        }
        let progress = (1.0 - (a - 0.28) / (self.a_init - 0.28).max(0.1)).clamp(0.0, 1.0);
        let (f0, sweep) = (f_gw * (0.35 + 0.3 * progress), 10.0 + 26.0 * progress);
        for py in play_h..h {
            let yc = (py - play_h) as f64 / strip as f64 - 0.5;
            let band = (1.0 - (yc.abs() * 2.2)).clamp(0.0, 1.0);
            for px in 0..w {
                let u = px as f64 / w as f64;
                let env_u = (0.12 + 0.88 * u * u) * amp.min(1.2);
                let phase = TAU * f0 * (u * 2.2) + sweep * u * u * (0.4 + 0.8 * progress);
                let wave = env_u * (phase + self.t * 2.0).sin();
                let line = if (yc - wave * 0.36).abs() < 0.09 { 0.95 } else { 0.0 };
                field[py * w + px] = (line * band + wave * 0.25 * band).clamp(-1.2, 1.2) as f32;
            }
        }
        write_field(&field, w, h, out, colormap, -1.0, 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chirp_frequency_increases() {
        let mut s = GravWaveSim::new(128, 96, 7);
        let f0 = s.gw_freq();
        for _ in 0..60 { s.step(1.0 / 60.0); }
        assert!(s.gw_freq() > f0 && s.chirp_rate() > 0.0);
    }
    #[test]
    fn strain_finite_and_decays_with_distance() {
        let mut s = GravWaveSim::new(128, 96, 7);
        s.set_param("distance", ParamValue::Float(1.0));
        let h1 = s.strain();
        s.set_param("distance", ParamValue::Float(2.0));
        let h2 = s.strain();
        assert!(h1.is_finite() && h2.is_finite() && h1 > 0.0 && h2 < h1);
    }
    #[test]
    fn render_non_uniform_and_presets() {
        let mut s = GravWaveSim::new(96, 64, 3);
        s.step(0.016);
        let mut buf = vec![0u8; 96 * 64 * 4];
        assert!(s.render_field(&mut buf, 96, 64, "plasma"));
        assert!(buf.chunks(4).all(|p| p[3] == 255));
        let first = &buf[0..3];
        assert!(buf.chunks(4).any(|p| &p[0..3] != first));
        for p in PRESETS { s.apply_preset(p.id); assert!(s.metrics().len() >= 5); }
    }
}
