use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const SOURCE_MODE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "double", label: "Double Coherent" },
    SelectOption { value: "single", label: "Single Point" },
    SelectOption { value: "plane", label: "Plane Front" },
    SelectOption { value: "none", label: "Manual Only" },
];

const BOUNDARY_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "absorbing", label: "Absorbing (Open Sea)" },
    SelectOption { value: "reflective", label: "Reflective Walls" },
];

const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "double_slit", label: "Double Slit" },
    SelectOption { value: "ripple_tank", label: "Ripple Tank" },
    SelectOption { value: "standing_modes", label: "Standing Modes" },
    SelectOption { value: "corner_reflection", label: "Corner Reflection" },
    SelectOption { value: "sonic_boom", label: "Sonic Boom" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Scenario", "double_slit", PRESET_OPTIONS),
    ParamSpec::range_unit("wave_speed", "Wave Speed c", 50.0, 260.0, 5.0, 150.0, "cell/s"),
    ParamSpec::range_unit("damping", "Damping γ", 0.0, 1.2, 0.02, 0.22, "1/s"),
    ParamSpec::range_unit("frequency", "Source Freq f", 0.4, 4.0, 0.05, 1.4, "Hz"),
    ParamSpec::range("source_amp", "Source Amp", 0.1, 2.5, 0.05, 1.0),
    ParamSpec::select("source_mode", "Sources", "double", SOURCE_MODE_OPTIONS),
    ParamSpec::toggle("barrier", "Slit Barrier", true),
    ParamSpec::select("boundary", "Boundaries", "absorbing", BOUNDARY_OPTIONS),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "double_slit", name: "Double Slit" },
    PresetSpec { id: "ripple_tank", name: "Ripple Tank" },
    PresetSpec { id: "standing_modes", name: "Standing Modes" },
    PresetSpec { id: "corner_reflection", name: "Corner Reflection" },
    PresetSpec { id: "sonic_boom", name: "Sonic Boom" },
];

const WALL_SOLID: u8 = 1;
const WALL_SPONGE: u8 = 2;

pub struct WaveSim {
    width: u32,
    height: u32,
    seed: u64,
    preset: String,
    wave_speed: f64,
    damping: f64,
    frequency: f64,
    source_amp: f64,
    source_mode: String,
    barrier: bool,
    boundary: String,
    time_scale: f64,
    curr: Vec<f32>,
    prev: Vec<f32>,
    next: Vec<f32>,
    mask: Vec<u8>,
    render_scratch: Vec<f32>,
    time: f64,
    step_count: u64,
    energy: f64,
    peak: f64,
    display_peak: f64,
    dragging: bool,
    last_px: f32,
    last_py: f32,
}

impl WaveSim {
    pub const META: SimMeta = SimMeta {
        id: "wave",
        name: "Wave Interference",
        category: "Waves",
        description: "2D damped wave equation solved with finite differences. Explore Young double-slit interference, ripple-tank point sources, resonant standing modes, reflective corners, and supersonic Mach cones.",
        equation: "∂²u/∂t² + 2γ ∂u/∂t = c² ∇²u + S(x, y, t)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "cyanotype",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let w = width.max(64);
        let h = height.max(64);
        let n = (w as usize) * (h as usize);
        let mut sim = Self {
            width: w,
            height: h,
            seed: if seed == 0 { 1337 } else { seed },
            preset: "double_slit".into(),
            wave_speed: 150.0,
            damping: 0.22,
            frequency: 1.4,
            source_amp: 1.0,
            source_mode: "double".into(),
            barrier: true,
            boundary: "absorbing".into(),
            time_scale: 1.0,
            curr: vec![0.0; n],
            prev: vec![0.0; n],
            next: vec![0.0; n],
            mask: vec![0; n],
            render_scratch: Vec::new(),
            time: 0.0,
            step_count: 0,
            energy: 0.0,
            peak: 0.0,
            display_peak: 1.0,
            dragging: false,
            last_px: 0.0,
            last_py: 0.0,
        };
        sim.rebuild_mask();
        sim.reset();
        sim
    }

    fn rebuild_mask(&mut self) {
        let w = self.width as usize;
        let h = self.height as usize;
        self.mask.fill(0);
        let absorbing = self.boundary != "reflective";
        if absorbing {
            let margin = (w.min(h) / 28).clamp(10, 28);
            for y in 0..h {
                for x in 0..w {
                    let dx = x.min(w - 1 - x);
                    let dy = y.min(h - 1 - y);
                    let d = dx.min(dy);
                    if d == 0 {
                        self.mask[y * w + x] = WALL_SOLID;
                    } else if d < margin {
                        self.mask[y * w + x] = WALL_SPONGE;
                    }
                }
            }
        }
        if self.barrier {
            let bx = ((w as f32) * 0.32).round() as usize;
            let thick = ((w.min(h) as f32) / 180.0).round().max(2.0) as usize;
            let y_top = (h as f32 * 0.10).round() as usize;
            let y_bot = (h as f32 * 0.90).round() as usize;
            let slit_half = ((h as f32) * 0.045).round().max(4.0) as usize;
            let cy1 = (h as f32 * 0.5 - h as f32 * 0.17).round() as usize;
            let cy2 = (h as f32 * 0.5 + h as f32 * 0.17).round() as usize;
            let double = self.source_mode == "double" || self.preset == "double_slit";
            for x in bx.saturating_sub(thick)..=(bx + thick).min(w - 1) {
                for y in y_top..=y_bot.min(h - 1) {
                    let in_slit = if double {
                        y.abs_diff(cy1) <= slit_half || y.abs_diff(cy2) <= slit_half
                    } else {
                        y.abs_diff(h / 2) <= slit_half
                    };
                    if !in_slit {
                        self.mask[y * w + x] = WALL_SOLID;
                    }
                }
            }
        }
    }

    fn inject_gaussian(&mut self, cx: f32, cy: f32, radius: f32, amp: f32) {
        let w = self.width as usize;
        let h = self.height as usize;
        let ix = cx.round() as isize;
        let iy = cy.round() as isize;
        let r = radius.max(2.0);
        let r_ceil = r.ceil() as isize;
        let inv_2s2 = 1.0 / (2.0 * (r * 0.5) * (r * 0.5));
        let x0 = (ix - r_ceil).max(1) as usize;
        let x1 = (ix + r_ceil).min(w as isize - 2) as usize;
        let y0 = (iy - r_ceil).max(1) as usize;
        let y1 = (iy + r_ceil).min(h as isize - 2) as usize;
        if x0 > x1 || y0 > y1 {
            return;
        }
        for y in y0..=y1 {
            let dy = y as f32 - cy;
            let row = y * w;
            for x in x0..=x1 {
                let idx = row + x;
                if self.mask[idx] == WALL_SOLID {
                    continue;
                }
                let dx = x as f32 - cx;
                let d2 = dx * dx + dy * dy;
                let g = (-d2 * inv_2s2).exp() * amp;
                self.curr[idx] += g;
                self.prev[idx] += g * 0.5;
            }
        }
    }

    fn inject_pulse_segment(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, amp: f32) {
        let dist = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        let steps = ((dist / 4.0).ceil() as usize).clamp(1, 48);
        let radius = (self.width.min(self.height) as f32 * 0.022).max(5.0);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            self.inject_gaussian(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, radius, amp);
        }
    }

    fn step_sub(&mut self, sub_dt: f64, t_now: f64) {
        let w = self.width as usize;
        let h = self.height as usize;
        let c2 = self.wave_speed * self.wave_speed;
        let dt2 = sub_dt * sub_dt;
        let c2dt2 = (c2 * dt2) as f32;
        let gamma = self.damping;
        let gdt = (gamma * sub_dt) as f32;
        let inv_damp = 1.0 / (1.0 + gdt);
        let c_prev = (1.0 - gdt) * inv_damp;
        let two = 2.0 * inv_damp;
        let lapl_scale = c2dt2 * inv_damp;

        let reflective = self.boundary == "reflective";

        for y in 1..(h - 1) {
            let row = y * w;
            for x in 1..(w - 1) {
                let idx = row + x;
                let m = self.mask[idx];
                if m == WALL_SOLID {
                    self.next[idx] = 0.0;
                    continue;
                }
                let center = self.curr[idx];
                let l = self.curr[idx - 1];
                let r = self.curr[idx + 1];
                let u = self.curr[idx - w];
                let d = self.curr[idx + w];
                let lap = l + r + u + d - 4.0 * center;
                let mut val = two * center - c_prev * self.prev[idx] + lapl_scale * lap;
                if m == WALL_SPONGE {
                    val *= 0.94;
                }
                self.next[idx] = val;
            }
        }

        // Outer frame: Dirichlet zero for absorbing, Neumann mirror for reflective.
        for x in 0..w {
            let bottom = (h - 1) * w + x;
            if reflective {
                self.next[x] = self.next[w + x];
                self.next[bottom] = self.next[(h - 2) * w + x];
            } else {
                self.next[x] = 0.0;
                self.next[bottom] = 0.0;
            }
        }
        for y in 1..(h - 1) {
            let row = y * w;
            if reflective {
                self.next[row] = self.next[row + 1];
                self.next[row + w - 1] = self.next[row + w - 2];
            } else {
                self.next[row] = 0.0;
                self.next[row + w - 1] = 0.0;
            }
        }

        // Continuous harmonic sources driven on the new state.
        let omega = std::f64::consts::TAU * self.frequency;
        let drive = (self.source_amp * 1.9 * sub_dt * (omega * t_now).sin()) as f32;
        let is_double = self.source_mode == "double";
        let is_single = self.source_mode == "single";
        let is_plane = self.source_mode == "plane";
        if drive != 0.0 {
            if is_double {
                let sx = (w as f32 * 0.16).round() as isize;
                let sy1 = (h as f32 * 0.36).round() as isize;
                let sy2 = (h as f32 * 0.64).round() as isize;
                let rad = (h as f32 * 0.045).max(4.0);
                self.add_source_disk(sx, sy1, rad, drive);
                self.add_source_disk(sx, sy2, rad, drive);
            } else if is_single {
                let sx = (w as f32 * 0.18).round() as isize;
                let sy = (h as f32 * 0.5).round() as isize;
                let rad = (h as f32 * 0.045).max(4.0);
                self.add_source_disk(sx, sy, rad, drive);
            } else if is_plane {
                let sx = (w as f32 * 0.10).round() as isize;
                let band = (h as f32 * 0.012).max(2.0) as isize;
                for y in ((h as f64 * 0.08) as isize)..=((h as f64 * 0.92) as isize) {
                    for x in (sx - band).max(1)..=(sx + band).min(w as isize - 2) {
                        let idx = (y as usize) * w + x as usize;
                        if self.mask[idx] != WALL_SOLID {
                            self.next[idx] += drive * 0.55;
                        }
                    }
                }
            }
        }

        std::mem::swap(&mut self.prev, &mut self.curr);
        std::mem::swap(&mut self.curr, &mut self.next);
    }

    fn add_source_disk(&mut self, cx: isize, cy: isize, radius: f32, amp: f32) {
        let w = self.width as usize;
        let h = self.height as usize;
        let r = radius.ceil() as isize;
        let r2 = radius * radius;
        let x0 = (cx - r).max(1) as usize;
        let x1 = (cx + r).min(w as isize - 2) as usize;
        let y0 = (cy - r).max(1) as usize;
        let y1 = (cy + r).min(h as isize - 2) as usize;
        if x0 > x1 || y0 > y1 {
            return;
        }
        for y in y0..=y1 {
            let dy = (y as isize - cy) as f32;
            let row = y * w;
            for x in x0..=x1 {
                let dx = (x as isize - cx) as f32;
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 {
                    let idx = row + x;
                    if self.mask[idx] != WALL_SOLID {
                        let falloff = 1.0 - d2 / r2;
                        self.next[idx] += amp * falloff;
                    }
                }
            }
        }
    }

    fn update_diagnostics(&mut self) {
        let mut sum_sq = 0.0f64;
        let mut peak = 0.0f64;
        for &v in &self.curr {
            let a = (v as f64).abs();
            if a > peak {
                peak = a;
            }
            sum_sq += (v as f64) * (v as f64);
        }
        let n = self.curr.len().max(1) as f64;
        self.energy = 0.5 * sum_sq / n;
        self.peak = peak;
        let target = peak.max(0.35);
        self.display_peak = self.display_peak * 0.92 + target * 0.08;
    }
}

impl Simulation for WaveSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        let w = width.max(64);
        let h = height.max(64);
        if w == self.width && h == self.height {
            return;
        }
        self.width = w;
        self.height = h;
        let n = (w as usize) * (h as usize);
        self.curr.resize(n, 0.0);
        self.prev.resize(n, 0.0);
        self.next.resize(n, 0.0);
        self.mask.resize(n, 0);
        self.rebuild_mask();
        self.reset();
    }

    fn reset(&mut self) {
        let n = (self.width as usize) * (self.height as usize);
        self.curr.clear();
        self.curr.resize(n, 0.0);
        self.prev.clear();
        self.prev.resize(n, 0.0);
        self.next.clear();
        self.next.resize(n, 0.0);
        self.rebuild_mask();
        self.time = 0.0;
        self.step_count = 0;
        self.energy = 0.0;
        self.peak = 0.0;
        self.display_peak = 1.0;
        self.dragging = false;
        let seed_shift = ((self.seed % 17) as f32 / 17.0 - 0.5) * 0.04;
        if self.preset == "ripple_tank" {
            let cx = self.width as f32 * (0.18 + seed_shift);
            let cy = self.height as f32 * 0.5;
            self.inject_gaussian(cx, cy, 14.0, self.source_amp as f32 * 1.6);
        } else if self.preset == "standing_modes" {
            let w = self.width as f32;
            let h = self.height as f32;
            let cy = h * 0.5;
            for i in 0..=24 {
                let t = i as f32 / 24.0;
                let x = w * (0.08 + 0.84 * t);
                let env = (t * std::f32::consts::PI).sin().powi(2);
                self.inject_gaussian(x, cy, 12.0, self.source_amp as f32 * 1.2 * env);
            }
        } else if self.preset == "corner_reflection" {
            let cx = self.width as f32 * (0.22 + seed_shift);
            let cy = self.height as f32 * 0.28;
            self.inject_gaussian(cx, cy, 12.0, self.source_amp as f32 * 2.0);
        } else if self.preset == "sonic_boom" {
            let w = self.width as f32;
            let h = self.height as f32;
            self.inject_gaussian(w * 0.14, h * 0.5, 10.0, self.source_amp as f32 * 2.0);
        }
    }

    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let total_dt = (dt.clamp(0.0, 0.05) as f64) * self.time_scale;
        if total_dt <= 0.0 {
            return;
        }
        let max_courant = 0.45;
        let raw_steps = (self.wave_speed * total_dt / max_courant).ceil() as usize;
        let n_sub = raw_steps.clamp(1, 64);
        let sub_dt = total_dt / n_sub as f64;
        let t0 = self.time;
        for s in 0..n_sub {
            let t_now = t0 + sub_dt * (s + 1) as f64;
            self.step_sub(sub_dt, t_now);
        }
        self.time = t0 + total_dt;
        self.step_count += n_sub as u64;
        self.update_diagnostics();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => {
                if let Some(s) = value.as_str() {
                    self.apply_preset(s);
                }
            }
            "wave_speed" => {
                if let Some(v) = value.as_f64() {
                    self.wave_speed = v.clamp(50.0, 260.0);
                }
            }
            "damping" => {
                if let Some(v) = value.as_f64() {
                    self.damping = v.clamp(0.0, 1.2);
                }
            }
            "frequency" => {
                if let Some(v) = value.as_f64() {
                    self.frequency = v.clamp(0.4, 4.0);
                }
            }
            "source_amp" => {
                if let Some(v) = value.as_f64() {
                    self.source_amp = v.clamp(0.1, 2.5);
                }
            }
            "source_mode" => {
                if let Some(s) = value.as_str() {
                    self.source_mode = s.to_string();
                    self.rebuild_mask();
                }
            }
            "barrier" => {
                if let Some(v) = value.as_bool() {
                    self.barrier = v;
                    self.rebuild_mask();
                }
            }
            "boundary" => {
                if let Some(s) = value.as_str() {
                    self.boundary = s.to_string();
                    self.rebuild_mask();
                }
            }
            "time_scale" => {
                if let Some(v) = value.as_f64() {
                    self.time_scale = v.clamp(0.1, 3.0);
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "wave_speed" => ParamValue::Float(self.wave_speed),
            "damping" => ParamValue::Float(self.damping),
            "frequency" => ParamValue::Float(self.frequency),
            "source_amp" => ParamValue::Float(self.source_amp),
            "source_mode" => ParamValue::Str(self.source_mode.clone()),
            "barrier" => ParamValue::Bool(self.barrier),
            "boundary" => ParamValue::Str(self.boundary.clone()),
            "time_scale" => ParamValue::Float(self.time_scale),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.preset = preset_id.to_string();
        match preset_id {
            "double_slit" => {
                self.wave_speed = 150.0;
                self.damping = 0.22;
                self.frequency = 1.4;
                self.source_amp = 1.0;
                self.source_mode = "double".into();
                self.barrier = true;
                self.boundary = "absorbing".into();
                self.time_scale = 1.0;
            }
            "ripple_tank" => {
                self.wave_speed = 135.0;
                self.damping = 0.08;
                self.frequency = 1.6;
                self.source_amp = 1.1;
                self.source_mode = "single".into();
                self.barrier = false;
                self.boundary = "reflective".into();
                self.time_scale = 1.0;
            }
            "standing_modes" => {
                self.wave_speed = 175.0;
                self.damping = 0.02;
                self.frequency = 1.8;
                self.source_amp = 0.6;
                self.source_mode = "none".into();
                self.barrier = false;
                self.boundary = "reflective".into();
                self.time_scale = 1.0;
            }
            "corner_reflection" => {
                self.wave_speed = 160.0;
                self.damping = 0.04;
                self.frequency = 1.2;
                self.source_amp = 1.0;
                self.source_mode = "none".into();
                self.barrier = false;
                self.boundary = "reflective".into();
                self.time_scale = 1.0;
            }
            "sonic_boom" => {
                self.wave_speed = 230.0;
                self.damping = 0.14;
                self.frequency = 2.2;
                self.source_amp = 1.4;
                self.source_mode = "plane".into();
                self.barrier = false;
                self.boundary = "absorbing".into();
                self.time_scale = 1.0;
            }
            _ => {
                self.wave_speed = 150.0;
                self.damping = 0.22;
                self.frequency = 1.4;
                self.source_amp = 1.0;
                self.source_mode = "double".into();
                self.barrier = true;
                self.boundary = "absorbing".into();
                self.time_scale = 1.0;
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let px = x.clamp(0.0, (self.width - 1) as f32);
        let py = y.clamp(0.0, (self.height - 1) as f32);
        match kind {
            PointerKind::Down => {
                self.dragging = true;
                self.last_px = px;
                self.last_py = py;
                let amp = self.source_amp as f32 * 1.8;
                self.inject_gaussian(px, py, (self.height as f32 * 0.025).max(6.0), amp);
            }
            PointerKind::Move => {
                if self.dragging {
                    let amp = self.source_amp as f32 * 1.2;
                    self.inject_pulse_segment(self.last_px, self.last_py, px, py, amp);
                    self.last_px = px;
                    self.last_py = py;
                }
            }
            PointerKind::Up => {
                self.dragging = false;
            }
            PointerKind::Wheel => {
                if buttons > 0 {
                    self.frequency = (self.frequency - 0.15).clamp(0.4, 4.0);
                } else {
                    self.frequency = (self.frequency + 0.15).clamp(0.4, 4.0);
                }
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let wavelength = self.wave_speed / self.frequency.max(0.01);
        let active_cells = self.mask.iter().filter(|&&m| m == WALL_SOLID).count();
        vec![
            ("Frequency".into(), format!("{:.2} Hz", self.frequency)),
            ("Wavelength".into(), format!("{:.1} cell", wavelength)),
            ("Peak |u|".into(), format!("{:.3}", self.peak)),
            ("Wave Energy".into(), format!("{:.4}", self.energy)),
            ("Obstacle Cells".into(), format!("{}", active_cells)),
            ("Steps".into(), format!("{}", self.step_count)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Wave Energy".into(), self.energy))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let w = width as usize;
        let h = height as usize;
        let needed = w * h * 4;
        if w == 0 || h == 0 || out.len() < needed {
            return false;
        }
        let vmax = (self.display_peak.max(0.25) * 1.25) as f32;
        if w == self.width as usize && h == self.height as usize {
            write_field(&self.curr, w, h, out, colormap, -vmax, vmax);
            return true;
        }
        let sw = self.width as usize;
        let sh = self.height as usize;
        self.render_scratch.resize(w * h, 0.0);
        for y in 0..h {
            let sy = (y * sh / h).min(sh - 1);
            let srow = sy * sw;
            let drow = y * w;
            for x in 0..w {
                let sx = (x * sw / w).min(sw - 1);
                self.render_scratch[drow + x] = self.curr[srow + sx];
            }
        }
        write_field(&self.render_scratch, w, h, out, colormap, -vmax, vmax);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave_speed_matches_c_on_grid() {
        let mut sim = WaveSim::new(240, 160, 1);
        sim.set_param("boundary", ParamValue::Str("reflective".into()));
        sim.set_param("barrier", ParamValue::Bool(false));
        sim.set_param("source_mode", ParamValue::Str("none".into()));
        sim.set_param("damping", ParamValue::Float(0.0));
        sim.set_param("wave_speed", ParamValue::Float(120.0));
        sim.reset();

        let w = sim.width as usize;
        let cy = sim.height as usize / 2;
        sim.inject_gaussian(40.0, cy as f32, 4.0, 2.0);
        let t_total = 0.25;
        let steps = 30;
        let dt = (t_total / steps as f64) as f32;
        for _ in 0..steps {
            sim.step(dt);
        }
        // Locate rightmost cell on the centerline with significant positive amplitude.
        let mut front_x = 40usize;
        for x in 40..w - 2 {
            if sim.curr[cy * w + x].abs() > 0.05 {
                front_x = x;
            }
        }
        let expected = 40.0 + 120.0 * t_total;
        let measured = front_x as f64;
        let err = (measured - expected).abs();
        assert!(
            err < 10.0,
            "wavefront at {measured}, expected ~{expected} (err {err})"
        );
    }

    #[test]
    fn energy_stays_bounded_and_damped_pulse_decays() {
        let mut sim = WaveSim::new(160, 120, 7);
        sim.set_param("source_mode", ParamValue::Str("none".into()));
        sim.set_param("barrier", ParamValue::Bool(false));
        sim.set_param("boundary", ParamValue::Str("absorbing".into()));
        sim.set_param("damping", ParamValue::Float(1.2));
        sim.set_param("wave_speed", ParamValue::Float(160.0));
        sim.reset();
        sim.inject_gaussian(80.0, 60.0, 8.0, 2.0);

        let mut max_energy = 0.0f64;
        let mut max_peak = 0.0f64;
        for _ in 0..240 {
            sim.step(1.0 / 60.0);
            assert!(sim.energy.is_finite());
            assert!(sim.curr.iter().all(|v| v.is_finite()));
            max_energy = max_energy.max(sim.energy);
            max_peak = max_peak.max(sim.peak);
        }
        assert!(max_peak < 10.0, "wave blew up: peak {max_peak}");
        assert!(sim.peak < 0.05, "damped pulse did not decay: {}", sim.peak);
        assert!(max_energy.is_finite());
    }

    #[test]
    fn pulse_reflects_at_wall_and_reaches_far_side() {
        let mut sim = WaveSim::new(180, 120, 3);
        sim.set_param("boundary", ParamValue::Str("reflective".into()));
        sim.set_param("barrier", ParamValue::Bool(false));
        sim.set_param("source_mode", ParamValue::Str("none".into()));
        sim.set_param("damping", ParamValue::Float(0.02));
        sim.set_param("wave_speed", ParamValue::Float(180.0));
        sim.reset();
        let w = sim.width as usize;
        let cy = sim.height as usize / 2;
        sim.inject_gaussian(25.0, cy as f32, 5.0, 2.0);

        let mut reached_far = false;
        let mut reflected_back = false;
        let far_idx = cy * w + (w - 15);
        let near_idx = cy * w + 25;
        for _ in 0..160 {
            sim.step(1.0 / 60.0);
            if sim.curr[far_idx].abs() > 0.05 {
                reached_far = true;
            }
            if reached_far && sim.curr[near_idx].abs() > 0.03 {
                reflected_back = true;
                break;
            }
        }
        assert!(reached_far, "pulse never reached far boundary");
        assert!(reflected_back, "pulse did not reflect back across grid");
    }

    #[test]
    fn presets_controls_pointer_and_render_work() {
        let mut sim = WaveSim::new(160, 120, 42);
        for preset in ["double_slit", "ripple_tank", "standing_modes", "corner_reflection", "sonic_boom"] {
            sim.apply_preset(preset);
            assert_eq!(sim.param("preset").and_then(|v| v.as_str().map(str::to_string)), Some(preset.to_string()));
            for _ in 0..10 {
                sim.step(1.0 / 60.0);
            }
            assert!(sim.primary_metric().is_some());
            assert!(sim.metrics().len() >= 4);
        }
        sim.pointer(PointerKind::Down, 50.0, 50.0, 1);
        sim.pointer(PointerKind::Move, 70.0, 60.0, 1);
        sim.pointer(PointerKind::Up, 70.0, 60.0, 0);
        sim.step(1.0 / 60.0);

        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut buf, 160, 120, "cyanotype"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        assert!(buf.chunks_exact(4).any(|px| px[0] > 0 || px[1] > 0 || px[2] > 0));
        let non_uniform = buf.chunks_exact(4).any(|px| px[0] != buf[0] || px[1] != buf[1]);
        assert!(non_uniform, "render output should vary across field");
    }
}
