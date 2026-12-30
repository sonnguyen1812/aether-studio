use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
const MODE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "pressure", label: "Pressure Cp" },
    SelectOption { value: "speed", label: "Speed |V|/U" },
    SelectOption { value: "streamfunction", label: "Streamfunction ψ" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("angle_of_attack", "Angle of Attack", -20.0, 20.0, 0.5, 6.0, "°"),
    ParamSpec::range("camber", "Camber", 0.0, 0.2, 0.005, 0.04),
    ParamSpec::range("thickness", "Thickness", 0.02, 0.25, 0.005, 0.12),
    ParamSpec::range("circulation_boost", "Circulation Boost", 0.0, 2.0, 0.05, 1.0),
    ParamSpec::range("flow_speed", "Flow Speed", 0.5, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "pressure", MODE_OPTIONS),
    ParamSpec::range("resolution", "Resolution", 64.0, 256.0, 32.0, 128.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "symmetric_airfoil", name: "Symmetric Airfoil" },
    PresetSpec { id: "cambered_wing", name: "Cambered Wing" },
    PresetSpec { id: "high_aoa", name: "High AoA" },
    PresetSpec { id: "high_circulation", name: "High Circulation" },
    PresetSpec { id: "flat_plate", name: "Flat Plate" },
];
#[derive(Clone, Copy)]
struct C { re: f32, im: f32 }
impl C {
    fn new(re: f32, im: f32) -> Self { Self { re, im } }
    fn add(self, o: C) -> C { C::new(self.re + o.re, self.im + o.im) }
    fn sub(self, o: C) -> C { C::new(self.re - o.re, self.im - o.im) }
    fn mul(self, o: C) -> C { C::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re) }
    fn div(self, o: C) -> C { let d = o.re * o.re + o.im * o.im; C::new((self.re * o.re + self.im * o.im) / d, (self.im * o.re - self.re * o.im) / d) }
    fn scale(self, s: f32) -> C { C::new(self.re * s, self.im * s) }
    fn norm(self) -> f32 { (self.re * self.re + self.im * self.im).sqrt() }
    fn sqrt(self) -> C {
        let r = self.norm();
        C::new(((r + self.re) * 0.5).max(0.0).sqrt(), ((r - self.re) * 0.5).max(0.0).sqrt() * if self.im < 0.0 { -1.0 } else { 1.0 })
    }
}
struct Geo { a: f32, c: C, r: f32, beta: f32, alpha: f32, u: f32, k: f32 }
pub struct AirfoilSim {
    width: u32, height: u32, seed: u64, alpha: f64, camber: f64, thickness: f64,
    boost: f64, flow_speed: f64, view_mode: String, resolution: i64, time_scale: f64,
    preset: String, steps: u64, dragging: bool, last_y: f32,
}
impl AirfoilSim {
    pub const META: SimMeta = SimMeta {
        id: "airfoil", name: "Joukowski Airfoil Flow", category: "Fluid",
        description: "2D ideal potential flow around a Joukowski airfoil via conformal mapping z = ζ + a²/ζ. Drag vertically to change angle of attack.",
        equation: "z = ζ + a²/ζ,  Γ = 4πRU sin(α+β),  Cp = 1 - |V|²/U²",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), seed: if seed == 0 { 1337 } else { seed },
            alpha: 6.0, camber: 0.04, thickness: 0.12, boost: 1.0, flow_speed: 1.0,
            view_mode: "pressure".into(), resolution: 128, time_scale: 1.0,
            preset: "symmetric_airfoil".into(), steps: 0, dragging: false, last_y: 0.0,
        };
        s.apply_preset("symmetric_airfoil");
        s
    }
    fn geo(&self) -> Geo {
        let a = 1.0f32;
        let (cx, cy) = (-(self.thickness as f32) * a, (self.camber as f32) * a);
        let (c, r) = (C::new(cx, cy), ((a - cx).powi(2) + cy * cy).sqrt());
        let (beta, alpha) = (cy.atan2(a - cx), (self.alpha as f32).to_radians());
        let u = self.flow_speed as f32;
        let k = (self.boost as f32) * 2.0 * r * u * (alpha + beta).sin();
        Geo { a, c, r, beta, alpha, u, k }
    }
    fn chord(g: &Geo) -> f32 {
        let zle = g.c.re - g.r + g.a * g.a / (g.c.re - g.r);
        (2.0 * g.a - zle).abs().max(1e-4)
    }
    fn lift_coeff(&self) -> f64 {
        let g = self.geo();
        (4.0 * std::f64::consts::PI * g.k as f64 / (g.u as f64 * Self::chord(&g) as f64)).clamp(-99.0, 99.0)
    }
    fn inverse(&self, z: C, g: &Geo) -> C {
        let s = z.mul(z).sub(C::new(4.0 * g.a * g.a, 0.0)).sqrt();
        let (z1, z2) = (z.add(s).scale(0.5), z.sub(s).scale(0.5));
        if z1.sub(g.c).norm() >= z2.sub(g.c).norm() { z1 } else { z2 }
    }
    fn sample(&self, g: &Geo, x: f32, y: f32) -> (bool, f32, f32, f32) {
        let zeta = self.inverse(C::new(x, y), g);
        let d = zeta.sub(g.c);
        let dn = d.norm();
        if dn < g.r { return (true, 0.0, 0.0, 0.0); }
        let (ca, sa) = (g.alpha.cos(), g.alpha.sin());
        let (em, ep) = (C::new(ca, -sa), C::new(ca, sa));
        let dwdzeta = em.sub(ep.scale(g.r * g.r).div(d.mul(d))).scale(g.u).add(C::new(0.0, g.k).div(d));
        let dz = C::new(1.0, 0.0).sub(C::new(g.a * g.a, 0.0).div(zeta.mul(zeta)));
        let v = if dz.norm() < 1e-4 { dwdzeta.scale(1e4) } else { dwdzeta.div(dz) };
        let vr = v.norm() / g.u;
        let psi = d.mul(em).add(ep.scale(g.r * g.r).div(d)).scale(g.u).im + g.k * dn.ln();
        (false, 1.0 - vr * vr, vr, psi)
    }
}
impl Simulation for AirfoilSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) { self.steps = 0; self.dragging = false; }
    fn step(&mut self, _dt: f32) { self.steps += 1; }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "angle_of_attack" => if let Some(v) = value.as_f64() { self.alpha = v.clamp(-20.0, 20.0); },
            "camber" => if let Some(v) = value.as_f64() { self.camber = v.clamp(0.0, 0.2); },
            "thickness" => if let Some(v) = value.as_f64() { self.thickness = v.clamp(0.02, 0.25); },
            "circulation_boost" => if let Some(v) = value.as_f64() { self.boost = v.clamp(0.0, 2.0); },
            "flow_speed" => if let Some(v) = value.as_f64() { self.flow_speed = v.clamp(0.5, 3.0); },
            "view_mode" => if let Some(s) = value.as_str() { self.view_mode = s.to_string(); },
            "resolution" => if let Some(v) = value.as_i64() { self.resolution = v.clamp(64, 256); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 4.0); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(0) as u64; },
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "angle_of_attack" => ParamValue::Float(self.alpha),
            "camber" => ParamValue::Float(self.camber),
            "thickness" => ParamValue::Float(self.thickness),
            "circulation_boost" => ParamValue::Float(self.boost),
            "flow_speed" => ParamValue::Float(self.flow_speed),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "resolution" => ParamValue::Int(self.resolution),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        let (a, c, t, b) = match preset_id {
            "cambered_wing" => (4.0, 0.08, 0.12, 1.0),
            "high_aoa" => (15.0, 0.03, 0.10, 1.0),
            "high_circulation" => (8.0, 0.05, 0.12, 1.8),
            "flat_plate" => (6.0, 0.0, 0.02, 1.0),
            _ => (6.0, 0.0, 0.12, 1.0),
        };
        self.preset = PRESETS.iter().find(|p| p.id == preset_id).map(|p| p.id).unwrap_or("symmetric_airfoil").into();
        self.alpha = a; self.camber = c; self.thickness = t; self.boost = b; self.flow_speed = 1.0;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, _x: f32, y: f32, _buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.last_y = y; }
            PointerKind::Move => if self.dragging {
                self.alpha = (self.alpha + (self.last_y - y) as f64 * 0.15).clamp(-20.0, 20.0);
                self.last_y = y;
            },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let g = self.geo();
        let (mut max_speed, mut min_cp) = (0.0f32, 0.0f32);
        let m = (self.resolution / 4).clamp(16, 64);
        for j in 0..m {
            for i in 0..m {
                let x = -2.5 + 5.0 * (i as f32 + 0.5) / m as f32;
                let y = -1.875 + 3.75 * (j as f32 + 0.5) / m as f32;
                let (inside, cp, vr, _) = self.sample(&g, x, y);
                if !inside {
                    if vr > max_speed { max_speed = vr; }
                    if cp < min_cp { min_cp = cp; }
                }
            }
        }
        let stag = (self.alpha + (g.beta as f64).to_degrees() + 180.0).rem_euclid(360.0) - 180.0;
        vec![
            ("Lift Coefficient Cl".into(), format!("{:.4}", self.lift_coeff())),
            ("Stagnation Angle".into(), format!("{:.1}°", stag)),
            ("Max Speed".into(), format!("{:.3}", max_speed)),
            ("Min Cp".into(), format!("{:.3}", min_cp)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Lift Coefficient Cl".into(), self.lift_coeff())) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let g = self.geo();
        let n = w * h;
        let (mut field, mut mask, mut psi_max) = (vec![0.0f32; n], vec![false; n], 1e-3f32);
        for j in 0..h {
            let y = (0.5 - (j as f32 + 0.5) / h as f32) * 3.75;
            for i in 0..w {
                let x = ((i as f32 + 0.5) / w as f32 - 0.5) * 5.0;
                let (inside, cp, vr, psi) = self.sample(&g, x, y);
                let idx = j * w + i;
                mask[idx] = inside;
                field[idx] = match self.view_mode.as_str() { "speed" => vr, "streamfunction" => psi, _ => cp };
                if !inside && psi.abs() > psi_max { psi_max = psi.abs(); }
            }
        }
        let (min, max) = match self.view_mode.as_str() {
            "speed" => (0.0, 2.5),
            "streamfunction" => (-psi_max, psi_max),
            _ => (-2.5, 1.0),
        };
        write_field(&field, w, h, out, colormap, min, max);
        for i in 0..n {
            if mask[i] {
                let o = i * 4;
                out[o..o + 4].copy_from_slice(&[14, 16, 22, 255]);
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kutta_positive_lift_and_thin_foil_slope() {
        let mut sim = AirfoilSim::new(128, 96, 1);
        sim.set_param("camber", ParamValue::Float(0.0));
        sim.set_param("thickness", ParamValue::Float(0.02));
        sim.set_param("circulation_boost", ParamValue::Float(1.0));
        sim.set_param("angle_of_attack", ParamValue::Float(4.0));
        let cl = sim.lift_coeff();
        let expected = 2.0 * std::f64::consts::PI * (4.0f64).to_radians();
        assert!(cl > 0.0, "positive AoA must give positive lift: {cl}");
        assert!((cl - expected).abs() < 0.08, "thin foil Cl ~ 2pi*alpha: got {cl}, expected {expected}");
    }
    #[test]
    fn symmetric_zero_aoa_zero_lift() {
        let mut sim = AirfoilSim::new(128, 96, 2);
        sim.set_param("camber", ParamValue::Float(0.0));
        sim.set_param("angle_of_attack", ParamValue::Float(0.0));
        assert!(sim.lift_coeff().abs() < 1e-6);
        sim.set_param("camber", ParamValue::Float(0.08));
        assert!(sim.lift_coeff() > 0.0, "positive camber must give positive lift at zero AoA");
    }
    #[test]
    fn render_non_uniform_finite_and_presets_work() {
        let mut sim = AirfoilSim::new(128, 96, 3);
        for preset in ["symmetric_airfoil", "cambered_wing", "high_aoa", "high_circulation", "flat_plate"] {
            sim.apply_preset(preset);
            sim.step(1.0 / 60.0);
            assert_eq!(sim.metrics().len(), 5);
            for mode in ["pressure", "speed", "streamfunction"] {
                sim.set_param("view_mode", ParamValue::Str(mode.into()));
                let mut buf = vec![0u8; 128 * 96 * 4];
                assert!(sim.render_field(&mut buf, 128, 96, "copper"));
                assert!(buf.chunks_exact(4).all(|p| p[3] == 255));
                assert!(buf.chunks_exact(4).any(|p| p[0] != buf[0] || p[1] != buf[1]));
            }
        }
    }
}
