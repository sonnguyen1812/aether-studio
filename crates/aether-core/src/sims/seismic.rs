use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "earthquake", label: "Earthquake Point Source" },
    SelectOption { value: "layered", label: "Layered Crust" },
    SelectOption { value: "basin", label: "Basin Amplification" },
    SelectOption { value: "fault", label: "Fault Rupture" },
    SelectOption { value: "lamb", label: "Lamb's Problem" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Preset", "earthquake", PRESET_OPTIONS),
    ParamSpec::range("source_strength", "Source Strength", 0.2, 5.0, 0.1, 1.5),
    ParamSpec::range_unit("vp", "P-Wave Speed", 60.0, 240.0, 5.0, 140.0, "cell/s"),
    ParamSpec::range_unit("vs", "S-Wave Speed", 35.0, 150.0, 5.0, 80.0, "cell/s"),
    ParamSpec::range("layer_depth", "Layer Depth", 0.15, 0.85, 0.02, 0.45),
    ParamSpec::range("layer_contrast", "Layer Contrast", 0.4, 2.2, 0.05, 1.7),
    ParamSpec::range_unit("damping", "Damping", 0.0, 1.5, 0.02, 0.08, "1/s"),
    ParamSpec::range_unit("dt", "Substep dt", 0.0005, 0.005, 0.0005, 0.002, "s"),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "earthquake", name: "Earthquake Point Source" },
    PresetSpec { id: "layered", name: "Layered Crust" },
    PresetSpec { id: "basin", name: "Basin Amplification" },
    PresetSpec { id: "fault", name: "Fault Rupture" },
    PresetSpec { id: "lamb", name: "Lamb's Problem" },
];

pub struct SeismicSim {
    width: u32, height: u32, seed: u64, preset: String,
    source_strength: f64, vp: f64, vs: f64, layer_depth: f64, layer_contrast: f64,
    damping: f64, dt: f64, time_scale: f64,
    vx: Vec<f32>, vy: Vec<f32>, sxx: Vec<f32>, syy: Vec<f32>, sxy: Vec<f32>,
    lam: Vec<f32>, mu: Vec<f32>, sponge: Vec<f32>, render_buf: Vec<f32>,
    time: f64, step_count: u64, energy: f64, peak: f64, display_peak: f64,
    layer_count: u32, vp_eff: f64, vs_eff: f64,
}

impl SeismicSim {
    pub const META: SimMeta = SimMeta {
        id: "seismic", name: "2D Seismic Elastic Waves", category: "Geophysics",
        description: "2D P-SV velocity-stress staggered-grid FDTD elastic wave propagation with free surface, layered crust, basin amplification, fault rupture, and Lamb's problem.",
        equation: "ρ ∂v/∂t = ∇·σ,  ∂σ/∂t = λ(∇·v)I + μ(∇v + ∇vᵀ)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let (w, h) = (width.max(64), height.max(64));
        let n = (w as usize) * (h as usize);
        let mut sim = Self {
            width: w, height: h, seed: if seed == 0 { 1337 } else { seed },
            preset: "earthquake".into(), source_strength: 1.5, vp: 140.0, vs: 80.0,
            layer_depth: 0.45, layer_contrast: 1.7, damping: 0.08, dt: 0.002, time_scale: 1.0,
            vx: vec![0.0; n], vy: vec![0.0; n], sxx: vec![0.0; n], syy: vec![0.0; n],
            sxy: vec![0.0; n], lam: vec![0.0; n], mu: vec![0.0; n], sponge: vec![0.0; n],
            render_buf: vec![0.0; n], time: 0.0, step_count: 0, energy: 0.0, peak: 0.0,
            display_peak: 1.0, layer_count: 1, vp_eff: 140.0, vs_eff: 80.0,
        };
        sim.build_material();
        sim.reset();
        sim
    }
    fn build_material(&mut self) {
        let (w, h) = (self.width as usize, self.height as usize);
        let (vp0, vs0) = (self.vp, self.vs.clamp(self.vp * 0.35, self.vp * 0.68));
        let y_layer = self.layer_depth * h as f64;
        let (basin, homog) = (self.preset == "basin", matches!(self.preset.as_str(), "lamb" | "earthquake"));
        let (mut has_lower, mut has_basin, mut vp_sum, mut vs_sum) = (false, false, 0.0, 0.0);
        let (cx, cy, rx, ry) = (w as f64 * 0.5, h as f64 * 0.24, w as f64 * 0.23, h as f64 * 0.22);
        for j in 0..h {
            let y = j as f64;
            for i in 0..w {
                let idx = j * w + i;
                let (mut vpc, mut vsc) = if homog { (vp0, vs0) } else if y >= y_layer {
                    has_lower = true;
                    (vp0 * self.layer_contrast, vs0 * self.layer_contrast)
                } else { (vp0, vs0) };
                if basin && y < y_layer {
                    let (dx, dy) = ((i as f64 - cx) / rx, (y - cy) / ry);
                    if dx * dx + dy * dy <= 1.0 { vpc = vp0 * 0.42; vsc = vs0 * 0.42; has_basin = true; }
                }
                let mu_c = vsc * vsc;
                self.mu[idx] = mu_c as f32;
                self.lam[idx] = (vpc * vpc - 2.0 * mu_c).max(0.0) as f32;
                vp_sum += vpc; vs_sum += vsc;
            }
        }
        self.layer_count = 1 + has_lower as u32 + has_basin as u32;
        let n = (w * h).max(1) as f64;
        self.vp_eff = vp_sum / n; self.vs_eff = vs_sum / n;
        let margin = (w.min(h) / 10).clamp(10, 24);
        let sigma_max = 10.0 * (self.vp_eff * self.layer_contrast.max(1.0)) / margin as f64;
        for j in 0..h {
            for i in 0..w {
                let d = i.min(w - 1 - i).min(h - 1 - j);
                let t = if d < margin { (margin - d) as f64 / margin as f64 } else { 0.0 };
                self.sponge[j * w + i] = if d < margin { (sigma_max * t * t) as f32 } else { 0.0 };
            }
        }
    }
    fn inject_pulse(&mut self, cx: f32, cy: f32, radius: f32, amp: f32, shear: f32) {
        let (w, h) = (self.width as usize, self.height as usize);
        let sigma = radius.max(2.5);
        let rc = (sigma * 3.0).ceil() as isize;
        let (ix, iy) = (cx.round() as isize, cy.round() as isize);
        let inv = 0.5 / (sigma * sigma);
        let (x0, x1) = ((ix - rc).max(1) as usize, (ix + rc).min(w as isize - 2) as usize);
        let (y0, y1) = ((iy - rc).max(1) as usize, (iy + rc).min(h as isize - 2) as usize);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                let g = (-(dx * dx + dy * dy) * inv).exp() * amp;
                let idx = y * w + x;
                self.sxx[idx] += g; self.syy[idx] += g; self.sxy[idx] += g * shear;
            }
        }
    }
    fn inject_source(&mut self) {
        let (w, h) = (self.width as f32, self.height as f32);
        let off = ((self.seed % 17) as f32 / 17.0 - 0.5) * 0.06;
        let (amp, r) = ((self.source_strength * 1.2) as f32, (w.min(h) * 0.025).max(5.0));
        let (sx, sy, shear) = match self.preset.as_str() {
            "lamb" => (w * 0.5, 3.0, 0.4),
            "basin" => (w * (0.18 + off * 0.3), h * 0.24, 0.8),
            "fault" => {
                let fx = w * (0.5 + off);
                for k in 0..=20 {
                    let t = k as f32 / 20.0;
                    self.inject_pulse(fx + (t - 0.5) * h * 0.08, h * (0.08 + 0.42 * t), r * 0.9, amp * 0.45, 1.2);
                }
                (fx, h * 0.29, 0.8)
            }
            "layered" => (w * 0.5, h * 0.28, 0.8),
            _ => (w * (0.5 + off), h * 0.48, 0.85),
        };
        self.inject_pulse(sx, sy, r, amp, shear);
    }
    fn step_sub(&mut self, sub_dt: f64) {
        let (w, h) = (self.width as usize, self.height as usize);
        let dt = sub_dt as f32;
        let damp = (1.0 / (1.0 + self.damping * sub_dt)) as f32;
        for j in 0..h {
            for i in 1..w - 1 {
                let idx = j * w + i;
                let dsxx = self.sxx[idx] - self.sxx[idx - 1];
                let dsxy = if j + 1 < h { self.sxy[idx + w] - self.sxy[idx] } else { 0.0 };
                self.vx[idx] = (self.vx[idx] + dt * (dsxx + dsxy)) * damp;
            }
        }
        for j in 0..h - 1 {
            for i in 0..w - 1 {
                let idx = j * w + i;
                let dsxy = self.sxy[idx + 1] - self.sxy[idx];
                let dsyy = if j == 0 { 2.0 * self.syy[idx] } else { self.syy[idx] - self.syy[idx - w] };
                self.vy[idx] = (self.vy[idx] + dt * (dsxy + dsyy)) * damp;
            }
        }
        for j in 0..h - 1 {
            for i in 1..w - 1 {
                let idx = j * w + i;
                let (dvx, dvy) = (self.vx[idx + 1] - self.vx[idx], self.vy[idx + w] - self.vy[idx]);
                let (l, m) = (self.lam[idx], self.mu[idx]);
                self.sxx[idx] += dt * ((l + 2.0 * m) * dvx + l * dvy);
                self.syy[idx] += dt * (l * dvx + (l + 2.0 * m) * dvy);
            }
        }
        for j in 1..h - 1 {
            for i in 1..w - 1 {
                let idx = j * w + i;
                let (dvx, dvy) = (self.vx[idx] - self.vx[idx - w], self.vy[idx] - self.vy[idx - 1]);
                let m = 0.25 * (self.mu[idx] + self.mu[idx - 1] + self.mu[idx - w] + self.mu[idx - w - 1]);
                self.sxy[idx] += dt * m * (dvx + dvy);
            }
        }
        for i in 0..w { self.sxy[i] = 0.0; }
        for idx in 0..w * h {
            let s = self.sponge[idx];
            if s > 0.0 {
                let f = 1.0 / (1.0 + s * dt);
                self.vx[idx] *= f; self.vy[idx] *= f;
                self.sxx[idx] *= f; self.syy[idx] *= f; self.sxy[idx] *= f;
            }
        }
    }
    fn update_diagnostics(&mut self) {
        let (mut sum_sq, mut peak) = (0.0f64, 0.0f64);
        for i in 0..self.vx.len() {
            let (vx, vy) = (self.vx[i] as f64, self.vy[i] as f64);
            peak = peak.max((vx * vx + vy * vy).sqrt());
            let (sx, sy, sxy) = (self.sxx[i] as f64, self.syy[i] as f64, self.sxy[i] as f64);
            sum_sq += 0.5 * (vx * vx + vy * vy) + 0.005 * (sx * sx + sy * sy + 2.0 * sxy * sxy);
        }
        self.energy = sum_sq / self.vx.len().max(1) as f64;
        self.peak = peak;
        self.display_peak = self.display_peak * 0.92 + peak.max(0.2) * 0.08;
    }
}

impl Simulation for SeismicSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        let (w, h) = (width.max(64), height.max(64));
        if w == self.width && h == self.height { return; }
        self.width = w; self.height = h;
        let n = (w as usize) * (h as usize);
        for v in [&mut self.vx, &mut self.vy, &mut self.sxx, &mut self.syy, &mut self.sxy, &mut self.lam, &mut self.mu, &mut self.sponge] { v.resize(n, 0.0); }
        self.build_material();
        self.reset();
    }
    fn reset(&mut self) {
        self.vx.fill(0.0); self.vy.fill(0.0); self.sxx.fill(0.0); self.syy.fill(0.0); self.sxy.fill(0.0);
        self.time = 0.0; self.step_count = 0; self.energy = 0.0; self.peak = 0.0; self.display_peak = 1.0;
        self.build_material();
        self.inject_source();
        self.update_diagnostics();
    }
    fn step(&mut self, dt_arg: f32) {
        if !dt_arg.is_finite() || dt_arg <= 0.0 { return; }
        let total_dt_req = (dt_arg.clamp(0.0, 0.05) as f64) * self.time_scale;
        if total_dt_req <= 0.0 { return; }
        let vp_max = (self.vp * self.layer_contrast.max(1.0)).max(self.vp_eff);
        let cfl = 0.55 / (vp_max * std::f64::consts::SQRT_2);
        let sub_dt = self.dt.clamp(0.0001, 0.01).min(cfl);
        let n_sub = (total_dt_req / sub_dt).ceil().clamp(1.0, 8.0) as usize;
        let total_dt = (n_sub as f64 * sub_dt).min(total_dt_req);
        for _ in 0..n_sub { self.step_sub(total_dt / n_sub as f64); }
        self.time += total_dt; self.step_count += n_sub as u64;
        self.update_diagnostics();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            "source_strength" => if let Some(v) = value.as_f64() { self.source_strength = v.clamp(0.2, 5.0); },
            "vp" => if let Some(v) = value.as_f64() { self.vp = v.clamp(60.0, 240.0); self.build_material(); },
            "vs" => if let Some(v) = value.as_f64() { self.vs = v.clamp(35.0, 150.0); self.build_material(); },
            "layer_depth" => if let Some(v) = value.as_f64() { self.layer_depth = v.clamp(0.15, 0.85); self.build_material(); },
            "layer_contrast" => if let Some(v) = value.as_f64() { self.layer_contrast = v.clamp(0.4, 2.2); self.build_material(); },
            "damping" => if let Some(v) = value.as_f64() { self.damping = v.clamp(0.0, 1.5); },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.0005, 0.005); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; self.reset(); },
            "reset" => self.reset(),
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "source_strength" => ParamValue::Float(self.source_strength),
            "vp" => ParamValue::Float(self.vp), "vs" => ParamValue::Float(self.vs),
            "layer_depth" => ParamValue::Float(self.layer_depth),
            "layer_contrast" => ParamValue::Float(self.layer_contrast),
            "damping" => ParamValue::Float(self.damping), "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "layered" => { self.source_strength = 1.5; self.vp = 140.0; self.vs = 80.0; self.layer_depth = 0.45; self.layer_contrast = 1.7; self.damping = 0.06; }
            "basin" => { self.source_strength = 1.8; self.vp = 150.0; self.vs = 86.0; self.layer_depth = 0.6; self.layer_contrast = 1.8; self.damping = 0.04; }
            "fault" => { self.source_strength = 1.7; self.vp = 140.0; self.vs = 80.0; self.layer_depth = 0.5; self.layer_contrast = 1.6; self.damping = 0.05; }
            "lamb" => { self.source_strength = 1.6; self.vp = 140.0; self.vs = 80.0; self.layer_depth = 0.45; self.layer_contrast = 1.0; self.damping = 0.02; }
            _ => { self.preset = "earthquake".into(); self.source_strength = 1.5; self.vp = 140.0; self.vs = 80.0; self.layer_depth = 0.45; self.layer_contrast = 1.7; self.damping = 0.08; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let (px, py) = (x.clamp(2.0, (self.width - 3) as f32), y.clamp(3.0, (self.height - 3) as f32));
        let base_r = (self.width.min(self.height) as f32 * 0.025).max(5.0);
        match kind {
            PointerKind::Down => { self.inject_pulse(px, py, base_r, (self.source_strength * 1.4) as f32, 0.9); }
            PointerKind::Move => if buttons > 0 { self.inject_pulse(px, py, base_r * 0.8, (self.source_strength * 0.7) as f32, 0.8); },
            PointerKind::Wheel => { self.source_strength = (self.source_strength + if buttons > 0 { -0.1 } else { 0.1 }).clamp(0.2, 5.0); }
            PointerKind::Up => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let diag = ((self.width as f64).powi(2) + (self.height as f64).powi(2)).sqrt() * 0.5;
        vec![
            ("Max Amplitude".into(), format!("{:.4}", self.peak)),
            ("Energy".into(), format!("{:.5}", self.energy)),
            ("P Front Radius".into(), format!("{:.1} cell", (self.vp_eff * self.time).min(diag))),
            ("S Front Radius".into(), format!("{:.1} cell", (self.vs_eff * self.time).min(diag))),
            ("Layers".into(), format!("{}", self.layer_count)),
            ("Steps".into(), format!("{}", self.step_count)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Energy".into(), self.energy)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h, sw, sh) = (width as usize, height as usize, self.width as usize, self.height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let mut peak = 0.0f32;
        for i in 0..self.vx.len() {
            let v = (self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i]).sqrt();
            if v > peak { peak = v; }
        }
        let vmax = peak.max(1e-6);
        if w == sw && h == sh {
            for i in 0..self.vx.len() {
                let v = (self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i]).sqrt();
                self.render_buf[i] = (v / vmax).sqrt();
            }
            write_field(&self.render_buf, w, h, out, colormap, 0.0, 1.0);
            return true;
        }
        self.render_buf.resize(w * h, 0.0);
        for y in 0..h {
            let sy = (y * sh / h).min(sh - 1);
            for x in 0..w {
                let idx = sy * sw + (x * sw / w).min(sw - 1);
                let v = (self.vx[idx] * self.vx[idx] + self.vy[idx] * self.vy[idx]).sqrt();
                self.render_buf[y * w + x] = (v / vmax).sqrt();
            }
        }
        write_field(&self.render_buf, w, h, out, colormap, 0.0, 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wave_propagates_outward_at_expected_speed() {
        let mut sim = SeismicSim::new(240, 160, 1);
        sim.apply_preset("lamb");
        sim.set_param("vp", ParamValue::Float(120.0));
        sim.set_param("vs", ParamValue::Float(70.0));
        sim.set_param("damping", ParamValue::Float(0.0));
        sim.reset();
        let (w, cy, cx) = (sim.width as usize, (sim.height as usize * 6) / 10, 40usize);
        sim.inject_pulse(cx as f32, cy as f32, 4.0, 3.0, 0.5);
        let t_total = 0.28;
        for _ in 0..28 { sim.step((t_total / 28.0) as f32); }
        let mut front_x = cx;
        for x in cx..w - 20 {
            if sim.vx[cy * w + x].abs() > 0.015 || sim.syy[cy * w + x].abs() > 0.05 { front_x = x; }
        }
        let err = (front_x as f64 - (cx as f64 + 120.0 * t_total)).abs();
        assert!(err < 12.0, "P front at {front_x}, err {err}");
    }
    #[test]
    fn energy_stays_finite_and_bounded() {
        let mut sim = SeismicSim::new(160, 120, 7);
        sim.apply_preset("basin");
        sim.set_param("damping", ParamValue::Float(0.9));
        sim.reset();
        let mut max_peak = 0.0f64;
        for _ in 0..180 {
            sim.step(1.0 / 60.0);
            assert!(sim.energy.is_finite() && sim.vx.iter().all(|v| v.is_finite()) && sim.sxx.iter().all(|v| v.is_finite()));
            max_peak = max_peak.max(sim.peak);
        }
        assert!(max_peak < 20.0 && sim.energy >= 0.0, "peak {max_peak}, energy {}", sim.energy);
    }
    #[test]
    fn layered_interface_reflects_wave() {
        let mut sim = SeismicSim::new(160, 120, 3);
        sim.apply_preset("layered");
        sim.set_param("vp", ParamValue::Float(120.0));
        sim.set_param("vs", ParamValue::Float(70.0));
        sim.set_param("layer_depth", ParamValue::Float(0.5));
        sim.set_param("layer_contrast", ParamValue::Float(1.8));
        sim.set_param("damping", ParamValue::Float(0.0));
        sim.reset();
        for v in [&mut sim.vx, &mut sim.vy, &mut sim.sxx, &mut sim.syy, &mut sim.sxy] { v.fill(0.0); }
        let (w, cx) = (sim.width as usize, sim.width as usize / 2);
        sim.inject_pulse(cx as f32, 35.0, 4.0, 2.5, 0.5);
        for _ in 0..18 { sim.step(0.016); }
        let (probe, mut max_ref) = (50 * w + cx, 0.0f32);
        for _ in 0..16 {
            sim.step(0.016);
            max_ref = max_ref.max(sim.vx[probe].abs()).max(sim.syy[probe].abs());
        }
        assert!(max_ref > 0.02, "no reflected wave observed: {max_ref}");
    }
    #[test]
    fn presets_controls_pointer_and_render_work() {
        let mut sim = SeismicSim::new(160, 120, 42);
        for preset in ["earthquake", "layered", "basin", "fault", "lamb"] {
            sim.apply_preset(preset);
            assert_eq!(sim.param("preset").and_then(|v| v.as_str().map(str::to_string)), Some(preset.to_string()));
            for _ in 0..8 { sim.step(1.0 / 60.0); }
            assert!(sim.primary_metric().is_some() && sim.metrics().len() >= 6);
        }
        sim.pointer(PointerKind::Down, 50.0, 40.0, 1);
        sim.pointer(PointerKind::Move, 65.0, 45.0, 1);
        sim.pointer(PointerKind::Up, 65.0, 45.0, 0);
        sim.step(1.0 / 60.0);
        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut buf, 160, 120, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        assert!(buf.chunks_exact(4).any(|px| px[0] != buf[0] || px[1] != buf[1] || px[2] != buf[2]));
    }
}
