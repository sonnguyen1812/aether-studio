use crate::engine::colormaps::write_field_rgba;
use crate::engine::{
    ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const SHAPE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "mandelbulb", label: "Mandelbulb" },
    SelectOption { value: "mandelbox", label: "Mandelbox" },
    SelectOption { value: "menger", label: "Menger Sponge" },
    SelectOption { value: "gyroid", label: "Gyroid" },
    SelectOption { value: "torusknot", label: "Torus Knot" },
    SelectOption { value: "sphere", label: "Sphere" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("shape", "Shape", "mandelbulb", SHAPE_OPTIONS),
    ParamSpec::range("power", "Power", 2.0, 12.0, 0.25, 8.0),
    ParamSpec::range("scale", "Scale / Fold", 0.5, 3.0, 0.05, 1.0),
    ParamSpec::range("detail_steps", "Detail Steps", 16.0, 96.0, 4.0, 36.0),
    ParamSpec::range("camera_yaw", "Camera Yaw", -3.1416, 3.1416, 0.02, 0.7),
    ParamSpec::range("camera_pitch", "Camera Pitch", -1.4, 1.4, 0.02, 0.35),
    ParamSpec::range("zoom", "Zoom", 0.4, 3.0, 0.05, 1.0),
    ParamSpec::range("light_intensity", "Light Intensity", 0.2, 2.5, 0.05, 1.2),
    ParamSpec::range("time_scale", "Time Scale", 0.0, 3.0, 0.05, 0.6),
    ParamSpec::toggle("auto_rotate", "Auto Rotate", true),
    ParamSpec::range("seed", "Seed", 1.0, 999.0, 1.0, 42.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "mandelbulb", name: "Mandelbulb" },
    PresetSpec { id: "mandelbox", name: "Mandelbox" },
    PresetSpec { id: "menger", name: "Menger Sponge" },
    PresetSpec { id: "gyroid", name: "Gyroid" },
    PresetSpec { id: "torusknot", name: "Torus Knot" },
];

#[inline] fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline] fn mul(a: [f32; 3], s: f32) -> [f32; 3] { [a[0] * s, a[1] * s, a[2] * s] }
#[inline] fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline] fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
#[inline] fn len(a: [f32; 3]) -> f32 { dot(a, a).sqrt() }
#[inline] fn norm(a: [f32; 3]) -> [f32; 3] { let l = len(a).max(1e-6); mul(a, 1.0 / l) }

fn shape_id(name: &str) -> u8 {
    match name {
        "mandelbox" => 1,
        "menger" => 2,
        "gyroid" => 3,
        "torusknot" => 4,
        "sphere" => 5,
        _ => 0,
    }
}

fn shape_label(id: u8) -> &'static str {
    match id {
        1 => "Mandelbox",
        2 => "Menger Sponge",
        3 => "Gyroid",
        4 => "Torus Knot",
        5 => "Sphere",
        _ => "Mandelbulb",
    }
}

#[derive(Clone, Copy)]
struct Scene {
    shape: u8,
    power: f32,
    scale: f32,
    time: f32,
}

impl Scene {
    fn eval(&self, p: [f32; 3]) -> f32 {
        let sc = self.scale.max(0.2);
        let q = mul(p, 1.0 / sc);
        let d = match self.shape {
            0 => {
                let mut z = q;
                let mut dr = 1.0f32;
                let mut r = 0.0f32;
                let n = self.power.clamp(2.0, 12.0);
                for _ in 0..5 {
                    r = len(z);
                    if r * r > 4.0 { break; }
                    let theta = (z[2] / r.max(1e-6)).clamp(-1.0, 1.0).acos();
                    let phi = z[1].atan2(z[0]);
                    dr = r.powf(n - 1.0) * n * dr + 1.0;
                    let rp = r.powf(n);
                    let (th, ph) = (theta * n, phi * n);
                    z = [
                        rp * th.sin() * ph.cos() + q[0],
                        rp * th.sin() * ph.sin() + q[1],
                        rp * th.cos() + q[2],
                    ];
                }
                0.5 * r.max(1e-5).ln() * r / dr.max(1e-5)
            }
            1 => {
                let mut z = q;
                let mut dr = 1.0f32;
                let s = -(1.5 + 0.5 * sc);
                for _ in 0..5 {
                    for i in 0..3 { z[i] = z[i].clamp(-1.0, 1.0) * 2.0 - z[i]; }
                    let r2 = dot(z, z);
                    if r2 < 0.25 { z = mul(z, 4.0); dr *= 4.0; }
                    else if r2 < 1.0 { let inv = 1.0 / r2; z = mul(z, inv); dr *= inv; }
                    z = add(mul(z, s), q);
                    dr = dr * s.abs() + 1.0;
                }
                len(z) / dr.max(1e-5) * 0.9
            }
            2 => {
                let mut d = q[0].abs().max(q[1].abs()).max(q[2].abs()) - 1.0;
                let mut s = 1.0f32;
                for _ in 0..3 {
                    let a = [
                        (q[0] * s).rem_euclid(2.0) - 1.0,
                        (q[1] * s).rem_euclid(2.0) - 1.0,
                        (q[2] * s).rem_euclid(2.0) - 1.0,
                    ];
                    s *= 3.0;
                    let r = [
                        (1.0 - 3.0 * a[0].abs()).abs(),
                        (1.0 - 3.0 * a[1].abs()).abs(),
                        (1.0 - 3.0 * a[2].abs()).abs(),
                    ];
                    let c = (r[0].max(r[1]).min(r[1].max(r[2])).min(r[2].max(r[0])) - 1.0) / s;
                    d = d.max(c);
                }
                d
            }
            3 => {
                let (sa, ca) = (self.time * 0.5).sin_cos();
                let p2 = [q[0] * ca + q[2] * sa, q[1], -q[0] * sa + q[2] * ca];
                let (x, y, z) = (p2[0] * 1.7, p2[1] * 1.7, p2[2] * 1.7);
                let g = x.sin() * y.cos() + y.sin() * z.cos() + z.sin() * x.cos();
                (g.abs() - 0.32) * 0.42
            }
            4 => {
                let (sa, ca) = (self.time * 0.5).sin_cos();
                let qr = [q[0] * ca + q[2] * sa, q[1], -q[0] * sa + q[2] * ca];
                let rho = (qr[0] * qr[0] + qr[1] * qr[1]).sqrt();
                let k = 3.0 * qr[1].atan2(qr[0]);
                let dr = rho - (0.72 + 0.3 * k.cos());
                let dz = qr[2] - 0.3 * k.sin();
                ((dr * dr + dz * dz).sqrt() - 0.17) * 0.65
            }
            _ => len(q) - 0.95,
        };
        d * sc
    }

    fn normal(&self, p: [f32; 3]) -> [f32; 3] {
        let e = 0.002;
        let k = [[1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, 1.0]];
        let mut n = [0.0f32; 3];
        for c in k {
            let d = self.eval([p[0] + c[0] * e, p[1] + c[1] * e, p[2] + c[2] * e]);
            n[0] += c[0] * d; n[1] += c[1] * d; n[2] += c[2] * d;
        }
        norm(n)
    }

    fn shadow(&self, p: [f32; 3], l: [f32; 3]) -> f32 {
        let mut res = 1.0f32;
        let mut t = 0.02f32;
        for _ in 0..10 {
            let h = self.eval(add(p, mul(l, t)));
            if h < 0.002 { return 0.0; }
            res = res.min(8.0 * h / t);
            t += h.clamp(0.02, 0.25);
            if t > 3.0 { break; }
        }
        res.clamp(0.0, 1.0)
    }

    fn ao(&self, p: [f32; 3], n: [f32; 3]) -> f32 {
        let mut occ = 0.0f32;
        let mut w = 1.0f32;
        for i in 1..=3 {
            let h = 0.02 * i as f32 * i as f32;
            let d = self.eval(add(p, mul(n, h)));
            occ += (h - d).max(0.0) * w;
            w *= 0.55;
        }
        (1.0 - 2.2 * occ).clamp(0.0, 1.0)
    }
}

pub struct Raymarch3dSim {
    width: u32, height: u32, seed: i64,
    shape: u8, power: f32, scale: f32, detail_steps: usize,
    camera_yaw: f32, camera_pitch: f32, zoom: f32,
    light_intensity: f32, time_scale: f32, auto_rotate: bool,
    time: f32, step_count: u64, dragging: bool, last_x: f32, last_y: f32,
    field: Vec<f32>, rgba: Vec<u8>,
    avg_steps: f32, avg_distance: f32,
}

impl Raymarch3dSim {
    pub const META: SimMeta = SimMeta {
        id: "raymarch3d",
        name: "3D Raymarched Fractals",
        category: "Fractals",
        description: "Sphere-traced 3D SDF studio with Mandelbulb, Mandelbox, Menger sponge, Gyroid and Torus Knot, soft shadows, ambient occlusion and orbit camera. Drag to orbit, scroll to zoom.",
        equation: "p_{k+1} = p_k^n + c;  d(p) ≈ 0.5 ln(r) r / dr",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let s = if seed == 0 { 42 } else { seed.clamp(1, 999) as i64 };
        Self {
            width: width.max(64), height: height.max(64), seed: s,
            shape: 0, power: 8.0, scale: 1.0, detail_steps: 36,
            camera_yaw: 0.7, camera_pitch: 0.35, zoom: 1.0,
            light_intensity: 1.2, time_scale: 0.6, auto_rotate: true,
            time: 0.0, step_count: 0, dragging: false, last_x: 0.0, last_y: 0.0,
            field: Vec::new(), rgba: Vec::new(),
            avg_steps: 0.0, avg_distance: 0.0,
        }
    }
}

impl Simulation for Raymarch3dSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64); self.height = height.max(64);
    }

    fn reset(&mut self) {
        self.shape = 0; self.power = 8.0; self.scale = 1.0; self.detail_steps = 36;
        self.camera_yaw = 0.7; self.camera_pitch = 0.35; self.zoom = 1.0;
        self.light_intensity = 1.2; self.time_scale = 0.6; self.auto_rotate = true;
        self.time = 0.0; self.step_count = 0; self.dragging = false;
    }

    fn step(&mut self, dt: f32) {
        let dt = dt.max(0.0);
        if self.auto_rotate {
            self.camera_yaw = (self.camera_yaw + 0.25 * dt) % std::f32::consts::TAU;
        }
        self.time += dt * self.time_scale;
        self.step_count += 1;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "shape" => if let Some(s) = value.as_str() { self.shape = shape_id(s); },
            "power" => if let Some(v) = value.as_f64() { self.power = (v as f32).clamp(2.0, 12.0); },
            "scale" => if let Some(v) = value.as_f64() { self.scale = (v as f32).clamp(0.5, 3.0); },
            "detail_steps" => if let Some(v) = value.as_i64() { self.detail_steps = v.clamp(16, 96) as usize; },
            "camera_yaw" => if let Some(v) = value.as_f64() { self.camera_yaw = v as f32; },
            "camera_pitch" => if let Some(v) = value.as_f64() { self.camera_pitch = (v as f32).clamp(-1.4, 1.4); },
            "zoom" => if let Some(v) = value.as_f64() { self.zoom = (v as f32).clamp(0.4, 3.0); },
            "light_intensity" => if let Some(v) = value.as_f64() { self.light_intensity = (v as f32).clamp(0.2,2.5); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = (v as f32).clamp(0.0, 3.0); },
            "auto_rotate" => if let Some(v) = value.as_bool() { self.auto_rotate = v; },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.clamp(1, 999); },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "shape" => ParamValue::Str(match self.shape {
                1 => "mandelbox".into(), 2 => "menger".into(), 3 => "gyroid".into(),
                4 => "torusknot".into(), 5 => "sphere".into(), _ => "mandelbulb".into(),
            }),
            "power" => ParamValue::Float(self.power as f64),
            "scale" => ParamValue::Float(self.scale as f64),
            "detail_steps" => ParamValue::Int(self.detail_steps as i64),
            "camera_yaw" => ParamValue::Float(self.camera_yaw as f64),
            "camera_pitch" => ParamValue::Float(self.camera_pitch as f64),
            "zoom" => ParamValue::Float(self.zoom as f64),
            "light_intensity" => ParamValue::Float(self.light_intensity as f64),
            "time_scale" => ParamValue::Float(self.time_scale as f64),
            "auto_rotate" => ParamValue::Bool(self.auto_rotate),
            "seed" => ParamValue::Int(self.seed),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, id: &str) {
        self.reset();
        self.shape = shape_id(id);
        match id {
            "mandelbox" => { self.scale = 1.0; self.detail_steps = 40; self.camera_yaw = 0.9; self.camera_pitch = 0.3; }
            "menger" => { self.detail_steps = 38; self.camera_yaw = 0.6; self.camera_pitch = 0.45; self.light_intensity = 1.25; }
            "gyroid" => { self.detail_steps = 34; self.camera_yaw = 0.5; self.camera_pitch = 0.25; self.light_intensity = 1.3; }
            "torusknot" => { self.detail_steps = 38; self.camera_yaw = 0.8; self.camera_pitch = 0.5; self.light_intensity = 1.25; }
            _ => { self.power = 8.0; self.scale = 1.0; self.detail_steps = 36; self.camera_yaw = 0.7; self.camera_pitch = 0.35; }
        }
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                if buttons != 0 { self.dragging = true; self.last_x = x; self.last_y = y; }
            }
            PointerKind::Move if self.dragging => {
                let (dx, dy) = (x - self.last_x, y - self.last_y);
                self.camera_yaw = (self.camera_yaw + dx * 0.01) % std::f32::consts::TAU;
                self.camera_pitch = (self.camera_pitch + dy * 0.01).clamp(-1.4, 1.4);
                self.last_x = x; self.last_y = y;
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                let factor = if buttons != 0 { 0.9 } else { 1.1 };
                self.zoom = (self.zoom * factor).clamp(0.4, 3.0);
            }
            _ => {}
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Shape".into(), shape_label(self.shape).into()),
            ("Raymarch Steps Avg".into(), format!("{:.1}", self.avg_steps)),
            ("Distance".into(), format!("{:.2}", self.avg_distance)),
            ("Camera Yaw".into(), format!("{:.2} rad", self.camera_yaw)),
            ("Camera Pitch".into(), format!("{:.2} rad", self.camera_pitch)),
            ("Steps".into(), format!("{}", self.step_count)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Raymarch Steps Avg".into(), self.avg_steps as f64))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let max_w = 180usize;
        let scale = (max_w as f32 / width as f32).min(1.0);
        let rw = ((width as f32 * scale).round() as usize).clamp(1, max_w);
        let rh = ((height as f32 * scale).round() as usize).clamp(1, max_w);
        let n = rw * rh;
        if self.field.len() != n { self.field.resize(n, 0.0); }
        if self.rgba.len() != n * 4 { self.rgba.resize(n * 4, 0); }
        if out.len() < (width as usize) * (height as usize) * 4 { return false; }

        let scene = Scene { shape: self.shape, power: self.power, scale: self.scale, time: self.time };
        let aspect = width as f32 / height as f32;
        let dist = 3.4 / self.zoom.clamp(0.2, 4.0);
        let (sy, cy) = self.camera_yaw.sin_cos();
        let (sp, cp) = self.camera_pitch.sin_cos();
        let ro = [dist * cp * sy, dist * sp, dist * cp * cy];
        let fwd = norm(mul(ro, -1.0));
        let right = norm(cross(fwd, [0.0, 1.0, 0.0]));
        let up = cross(right, fwd);
        let light = norm([0.55, 0.78, 0.35]);
        let max_steps = self.detail_steps.clamp(16, 96);
        let light_i = self.light_intensity;
        let mut steps_sum = 0usize;
        let mut hit_dist_sum = 0.0f32;
        let mut hits = 0usize;

        for py in 0..rh {
            for px in 0..rw {
                let u = ((px as f32 + 0.5) / rw as f32 * 2.0 - 1.0) * aspect;
                let v = 1.0 - (py as f32 + 0.5) / rh as f32 * 2.0;
                let rd = norm(add(add(fwd, mul(right, u * 0.72)), mul(up, v * 0.72)));
                let mut t = 0.0f32;
                let mut hit = false;
                let mut used = 0usize;
                for s in 0..max_steps {
                    used = s + 1;
                    let d = scene.eval(add(ro, mul(rd, t)));
                    if d < 0.0015 { hit = true; break; }
                    t += d * 0.78;
                    if t > 6.5 { break; }
                }
                steps_sum += used;
                let val = if hit {
                    hits += 1;
                    hit_dist_sum += t;
                    let p = add(ro, mul(rd, t));
                    let nrm = scene.normal(p);
                    let sh = scene.shadow(add(p, mul(nrm, 0.01)), light);
                    let ao = scene.ao(p, nrm);
                    let diff = dot(nrm, light).max(0.0);
                    let refl = add(mul(nrm, 2.0 * diff), mul(light, -1.0));
                    let spec = dot(refl, mul(rd, -1.0)).max(0.0).powi(20);
                    let rim = (1.0 - dot(nrm, mul(rd, -1.0)).abs()).powi(3);
                    let shade = (0.10 + 0.85 * diff * sh + 0.30 * ao + 0.22 * rim) * light_i
                        + 0.25 * spec * sh;
                    let depth_tint = 0.85 + 0.15 * (t * 0.35).sin();
                    (shade * depth_tint).clamp(0.0, 1.5)
                } else {
                    let bg = 0.05 + 0.10 * (1.0 - py as f32 / rh as f32);
                    bg
                };
                self.field[py * rw + px] = val;
            }
        }

        write_field_rgba(&self.field, rw, rh, &mut self.rgba, colormap, 0.0, 1.5);
        let (w, h) = (width as usize, height as usize);
        for y in 0..h {
            let sy_i = (y * rh / h).min(rh - 1);
            for x in 0..w {
                let sx_i = (x * rw / w).min(rw - 1);
                let si = (sy_i * rw + sx_i) * 4;
                let di = (y * w + x) * 4;
                out[di..di + 4].copy_from_slice(&self.rgba[si..si + 4]);
            }
        }
        self.avg_steps = steps_sum as f32 / n.max(1) as f32;
        self.avg_distance = if hits > 0 { hit_dist_sum / hits as f32 } else { dist };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(sim: &mut Raymarch3dSim, w: u32, h: u32, cmap: &str) -> Vec<u8> {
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
        assert!(max_l > min_l + 15, "{label} render must be non-uniform");
    }

    #[test]
    fn sphere_and_mandelbulb_render_non_uniform_finite() {
        let mut sim = Raymarch3dSim::new(96, 72, 1);
        sim.set_param("shape", ParamValue::Str("sphere".into()));
        sim.set_param("detail_steps", ParamValue::Int(24));
        let buf = render(&mut sim, 96, 72, "copper");
        assert_non_uniform(&buf, "sphere");
        assert!(sim.field.iter().all(|v| v.is_finite()));

        let mut mb = Raymarch3dSim::new(96, 72, 1);
        mb.apply_preset("mandelbulb");
        mb.set_param("detail_steps", ParamValue::Int(28));
        let buf2 = render(&mut mb, 96, 72, "cyanotype");
        assert_non_uniform(&buf2, "mandelbulb");
        assert!(mb.field.iter().all(|v| v.is_finite()));
        assert!(!mb.metrics().is_empty());
    }

    #[test]
    fn pointer_rotates_camera_and_wheel_zooms() {
        let mut sim = Raymarch3dSim::new(800, 600, 1337);
        let yaw0 = sim.camera_yaw;
        let pitch0 = sim.camera_pitch;
        sim.pointer(PointerKind::Down, 100.0, 100.0, 1);
        sim.pointer(PointerKind::Move, 160.0, 140.0, 1);
        assert!((sim.camera_yaw - yaw0).abs() > 0.1);
        assert!((sim.camera_pitch - pitch0).abs() > 0.1);
        sim.pointer(PointerKind::Up, 160.0, 140.0, 0);
        assert!(!sim.dragging);
        let z0 = sim.zoom;
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        assert!(sim.zoom > z0);
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 1);
        assert!(sim.zoom < z0 * 1.1);
    }

    #[test]
    fn presets_apply_and_render() {
        assert_eq!(PRESETS.len(), 5);
        let mut sim = Raymarch3dSim::new(96, 72, 7);
        for preset in ["mandelbulb", "mandelbox", "menger", "gyroid", "torusknot"] {
            sim.apply_preset(preset);
            sim.set_param("detail_steps", ParamValue::Int(24));
            assert_eq!(sim.param("shape"), Some(ParamValue::Str(preset.into())));
            let buf = render(&mut sim, 96, 72, "copper");
            assert_non_uniform(&buf, preset);
            assert!(sim.field.iter().all(|v| v.is_finite()));
            assert!(sim.avg_steps > 0.0);
        }
    }
}
