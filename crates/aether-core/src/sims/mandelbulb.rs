//! Mandelbulb 3D fractal raymarcher using spherical-coordinate distance estimation.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "shaded", label: "Shaded" },
    SelectOption { value: "orbit", label: "Orbit Trap" },
    SelectOption { value: "depth", label: "Iteration Depth" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("power", "Mandelbulb Power", 2.0, 12.0, 0.1, 8.0),
    ParamSpec::range("iterations", "Iterations", 3.0, 14.0, 1.0, 8.0),
    ParamSpec::range("zoom", "Zoom", 0.5, 4.0, 0.05, 1.6),
    ParamSpec::range("rotation_speed", "Rotation Speed", 0.0, 1.0, 0.02, 0.15),
    ParamSpec::range("light_angle", "Light Angle", 0.0, 360.0, 5.0, 45.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "shaded", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "classic", name: "Classic Mandelbulb" },
    PresetSpec { id: "power3", name: "Cubic Bulb" },
    PresetSpec { id: "detail", name: "High Detail" },
    PresetSpec { id: "zoom", name: "Close-Up Zoom" },
    PresetSpec { id: "satellite", name: "Satellite Bulb" },
];

const RW: usize = 160;
const RH: usize = 120;
const MAX_STEPS: usize = 40;

#[inline] fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline] fn mul(a: [f32; 3], s: f32) -> [f32; 3] { [a[0] * s, a[1] * s, a[2] * s] }
#[inline] fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline] fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline] fn norm(a: [f32; 3]) -> [f32; 3] { let l = dot(a, a).sqrt().max(1e-6); mul(a, 1.0 / l) }

/// Distance estimator for z <- z^p + c in spherical coordinates.
/// Returns (distance, iterations used, minimum orbit radius).
#[inline]
fn de(p: [f32; 3], power: f32, max_iter: usize) -> (f32, usize, f32) {
    let mut z = p;
    let mut dr = 1.0f32;
    let mut r = 0.0f32;
    let mut trap = 1e9f32;
    let mut iter = 0usize;
    let mut escaped = false;
    for i in 0..max_iter {
        r = dot(z, z).sqrt();
        if r > 2.0 { escaped = true; break; }
        let theta = (z[2] / r.max(1e-6)).clamp(-1.0, 1.0).acos();
        let phi = z[1].atan2(z[0]);
        let rp = r.powf(power);
        dr = (rp / r.max(1e-6)) * power * dr + 1.0;
        let (th, ph) = (theta * power, phi * power);
        let (st, ct) = th.sin_cos();
        let (sp, cp) = ph.sin_cos();
        z = [rp * st * cp + p[0], rp * st * sp + p[1], rp * ct + p[2]];
        trap = trap.min(r);
        iter = i + 1;
    }
    if !escaped {
        return (0.0, max_iter, trap.min(r));
    }
    let d = 0.5 * r.max(1e-5).ln() * r / dr.max(1e-5);
    (d.max(0.0), iter, trap)
}

/// Surface normal from forward differences of the DE gradient.
fn normal(p: [f32; 3], power: f32, max_iter: usize) -> [f32; 3] {
    let e = 0.0025f32;
    let gx = de([p[0] + e, p[1], p[2]], power, max_iter).0;
    let gy = de([p[0], p[1] + e, p[2]], power, max_iter).0;
    let gz = de([p[0], p[1], p[2] + e], power, max_iter).0;
    norm([gx, gy, gz])
}

pub struct MandelbulbSim {
    width: u32, height: u32, seed: u64, preset: String, view_mode: String,
    power: f64, iterations: usize, zoom: f64, rotation_speed: f64, light_angle: f64, time_scale: f64,
    yaw: f32, pitch: f32, dragging: bool, last_x: f32, last_y: f32,
    field: Vec<f32>, rgba: Vec<u8>, steps: u64, mean_iter: f64, surface_frac: f64,
}

impl MandelbulbSim {
    pub const META: SimMeta = SimMeta {
        id: "mandelbulb", name: "Mandelbulb Fractal", category: "Fractals",
        description: "Raymarched 3D Mandelbulb: spherical-coordinate iteration z ← z^p + c with distance-estimator shading and orbit-trap colouring.",
        equation: "z_{n+1} = z_n^p + c  (p = 8, spherical coordinates),  DE = ½ |z| ln|z| / |dz|",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, preset: "classic".into(), view_mode: "shaded".into(),
            power: 8.0, iterations: 8, zoom: 1.6, rotation_speed: 0.15, light_angle: 45.0, time_scale: 1.0,
            yaw: 0.0, pitch: 0.3, dragging: false, last_x: 0.0, last_y: 0.0,
            field: Vec::new(), rgba: Vec::new(), steps: 0, mean_iter: 0.0, surface_frac: 0.0,
        };
        s.reset();
        s
    }
}

impl Simulation for MandelbulbSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) { self.yaw = 0.0; self.pitch = 0.3; self.steps = 0; self.dragging = false; }
    fn step(&mut self, dt: f32) {
        self.yaw += dt * 60.0 * self.time_scale as f32 * 0.01 * self.rotation_speed as f32;
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "power" => self.power = value.as_f64().unwrap_or(8.0).clamp(2.0, 12.0),
            "iterations" => self.iterations = (value.as_f64().unwrap_or(8.0) as usize).clamp(3, 14),
            "zoom" => self.zoom = value.as_f64().unwrap_or(1.6).clamp(0.5, 4.0),
            "rotation_speed" => self.rotation_speed = value.as_f64().unwrap_or(0.15).clamp(0.0, 1.0),
            "light_angle" => self.light_angle = value.as_f64().unwrap_or(45.0).clamp(0.0, 360.0),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("shaded").to_string(),
            "seed" => self.seed = value.as_f64().unwrap_or(1337.0) as u64,
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "power" => ParamValue::Float(self.power), "iterations" => ParamValue::Float(self.iterations as f64),
            "zoom" => ParamValue::Float(self.zoom), "rotation_speed" => ParamValue::Float(self.rotation_speed),
            "light_angle" => ParamValue::Float(self.light_angle), "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()), "seed" => ParamValue::Float(self.seed as f64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "classic" | "power3" | "detail" | "zoom" | "satellite" => id.to_string(), _ => "classic".into() };
        match self.preset.as_str() {
            "power3" => { self.power = 3.0; self.iterations = 9; self.zoom = 1.8; }
            "detail" => { self.power = 8.0; self.iterations = 12; self.zoom = 1.7; }
            "zoom" => { self.power = 8.0; self.iterations = 10; self.zoom = 3.0; }
            "satellite" => { self.power = 9.0; self.iterations = 10; self.zoom = 2.2; }
            _ => { self.power = 8.0; self.iterations = 8; self.zoom = 1.6; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.last_x = x; self.last_y = y; }
            PointerKind::Move if self.dragging || buttons != 0 => {
                let (dx, dy) = (x - self.last_x, y - self.last_y);
                self.yaw += dx * 0.01;
                self.pitch = (self.pitch + dy * 0.01).clamp(-1.3, 1.3);
                self.last_x = x; self.last_y = y;
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                let f = if buttons != 0 { 0.9 } else { 1.1 };
                self.zoom = (self.zoom * f).clamp(0.5, 4.0);
            }
            _ => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Power".into(), format!("{:.1}", self.power)),
            ("Mean Iterations".into(), format!("{:.2}", self.mean_iter)),
            ("Surface Fraction".into(), format!("{:.3}", self.surface_frac)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Mean Iterations".into(), self.mean_iter)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let n = RW * RH;
        if self.field.len() != n { self.field.resize(n, 0.0); }
        if self.rgba.len() != n * 4 { self.rgba.resize(n * 4, 0); }

        let power = self.power as f32;
        let max_iter = self.iterations.clamp(3, 14);
        let aspect = w as f32 / h as f32;
        let dist = 3.2 / (self.zoom as f32).clamp(0.5, 4.0);
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let ro = [dist * cp * sy, dist * sp, dist * cp * cy];
        let fwd = norm(mul(ro, -1.0));
        let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
        let up = cross(right, fwd);
        let la = (self.light_angle as f32).to_radians();
        let light = norm([la.cos() * 0.8, 0.75, la.sin() * 0.8]);
        let mode = match self.view_mode.as_str() { "orbit" => 1u8, "depth" => 2u8, _ => 0u8 };
        let mut iter_sum = 0.0f64;
        let mut hits = 0usize;

        for py in 0..RH {
            for px in 0..RW {
                let u = ((px as f32 + 0.5) / RW as f32 * 2.0 - 1.0) * aspect;
                let v = 1.0 - (py as f32 + 0.5) / RH as f32 * 2.0;
                let rd = norm(add(add(fwd, mul(right, u * 0.72)), mul(up, v * 0.72)));
                let mut t = 0.0f32;
                let mut hit = false;
                let mut hit_iter = 0usize;
                let mut hit_trap = 1.0f32;
                for _ in 0..MAX_STEPS {
                    let p = add(ro, mul(rd, t));
                    let (d, it, trap) = de(p, power, max_iter);
                    if d < 0.0025 { hit = true; hit_iter = it; hit_trap = trap; break; }
                    t += d;
                    if t > 5.5 { break; }
                }
                let val = if hit {
                    hits += 1;
                    iter_sum += hit_iter as f64;
                    let p = add(ro, mul(rd, t));
                    let nrm = normal(p, power, max_iter);
                    let diff = dot(nrm, light).max(0.0);
                    let rim = (1.0 - dot(nrm, mul(rd, -1.0)).abs()).clamp(0.0, 1.0).powi(3);
                    let shade = (0.14 + 0.78 * diff + 0.22 * rim).clamp(0.0, 1.0);
                    match mode {
                        1 => {
                            let ot = if hit_trap > 1e8 { 0.5 } else { (hit_trap / 1.4).clamp(0.0, 1.0) };
                            (0.2 + 0.8 * ot) * (0.55 + 0.45 * shade)
                        }
                        2 => (0.15 + 0.85 * (hit_iter as f32 / max_iter as f32)) * (0.6 + 0.4 * shade),
                        _ => shade,
                    }
                } else {
                    let bg = 0.04 + 0.12 * (1.0 - py as f32 / RH as f32);
                    if mode == 2 { 0.0 } else { bg }
                };
                self.field[py * RW + px] = val.clamp(0.0, 1.0);
            }
        }

        write_field(&self.field, RW, RH, &mut self.rgba, colormap, 0.0, 1.0);
        for y in 0..h {
            let sy_i = (y * RH / h).min(RH - 1);
            for x in 0..w {
                let sx_i = (x * RW / w).min(RW - 1);
                let si = (sy_i * RW + sx_i) * 4;
                let di = (y * w + x) * 4;
                out[di..di + 4].copy_from_slice(&self.rgba[si..si + 4]);
            }
        }
        self.mean_iter = iter_sum / n as f64;
        self.surface_frac = hits as f64 / n as f64;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(sim: &mut MandelbulbSim, w: u32, h: u32, cmap: &str) -> Vec<u8> {
        let mut buf = vec![0u8; (w * h * 4) as usize];
        assert!(sim.render_field(&mut buf, w, h, cmap));
        buf
    }

    fn assert_non_uniform(buf: &[u8], label: &str) {
        let mut min_l = u8::MAX;
        let mut max_l = 0u8;
        for px in buf.chunks_exact(4) {
            let l = px[0].max(px[1]).max(px[2]);
            min_l = min_l.min(l);
            max_l = max_l.max(l);
        }
        assert!(max_l > min_l + 15, "{label} render must be non-uniform (min={min_l}, max={max_l})");
    }

    #[test]
    fn render_non_uniform_finite() {
        let mut sim = MandelbulbSim::new(96, 72, 1);
        let buf = render(&mut sim, 96, 72, "copper");
        assert_non_uniform(&buf, "classic");
        assert!(sim.field.iter().all(|v| v.is_finite()));
        assert!(sim.field.iter().all(|v| *v >= 0.0 && *v <= 1.0));
        assert!(buf.chunks_exact(4).all(|p| p[3] == 255));
        assert!(sim.surface_frac > 0.0 && sim.mean_iter > 0.0);
    }

    #[test]
    fn power_changes_output() {
        let mut a = MandelbulbSim::new(96, 72, 1);
        a.set_param("power", ParamValue::Float(8.0));
        let buf_a = render(&mut a, 96, 72, "copper");
        let mut b = MandelbulbSim::new(96, 72, 1);
        b.set_param("power", ParamValue::Float(3.0));
        let buf_b = render(&mut b, 96, 72, "copper");
        assert_non_uniform(&buf_b, "power3");
        assert_ne!(buf_a, buf_b, "changing power must change the rendered image");
    }

    #[test]
    fn presets_pointer_and_metrics() {
        let mut sim = MandelbulbSim::new(800, 600, 1337);
        for preset in ["classic", "power3", "detail", "zoom", "satellite"] {
            sim.apply_preset(preset);
            sim.step(1.0 / 60.0);
            let buf = render(&mut sim, 80, 60, "copper");
            assert_non_uniform(&buf, preset);
            assert!(sim.mean_iter.is_finite() && sim.surface_frac.is_finite());
            let m = sim.metrics();
            assert!(!m.is_empty());
            let (_, pv) = sim.primary_metric().unwrap();
            assert!(pv.is_finite());
        }
        let yaw0 = sim.yaw;
        let pitch0 = sim.pitch;
        sim.pointer(PointerKind::Down, 100.0, 100.0, 1);
        sim.pointer(PointerKind::Move, 160.0, 140.0, 1);
        assert!((sim.yaw - yaw0).abs() > 0.1);
        assert!((sim.pitch - pitch0).abs() > 0.1);
        sim.pointer(PointerKind::Up, 160.0, 140.0, 0);
        let z0 = sim.zoom;
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        assert!(sim.zoom > z0);
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 1);
        assert!(sim.zoom < z0 * 1.1);
        for mode in ["orbit", "depth"] {
            sim.set_param("view_mode", ParamValue::Str(mode.into()));
            let buf = render(&mut sim, 80, 60, "copper");
            assert_non_uniform(&buf, mode);
        }
    }
}
