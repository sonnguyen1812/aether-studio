//! Kelvin–Helmholtz vortex sheet roll-up: Biot–Savart point vortices, RK2 advection, tracer particles.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::Rng;

const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "vorticity", label: "Vorticity" },
    SelectOption { value: "particles", label: "Particles" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("vortex_count", "Vortex Count", 64.0, 600.0, 16.0, 240.0),
    ParamSpec::range("shear", "Shear Strength", 0.2, 3.0, 0.05, 1.0),
    ParamSpec::range("perturbation", "Perturbation", 0.0, 0.5, 0.01, 0.08),
    ParamSpec::range("viscosity", "Viscosity", 0.0, 0.2, 0.005, 0.02),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "vorticity", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "classic", name: "Classic Roll-Up" },
    PresetSpec { id: "double_shear", name: "Double Shear" },
    PresetSpec { id: "strong_shear", name: "Strong Shear" },
    PresetSpec { id: "low_noise", name: "Low Noise" },
    PresetSpec { id: "turbulent", name: "Turbulent" },
];

#[derive(Clone, Copy)]
struct Vortex { x: f32, y: f32, g: f32 }
#[derive(Clone, Copy)]
struct Tracer { x: f32, y: f32, px: f32, py: f32 }

pub struct KelvinHelmholtzSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String, view_mode: String,
    vortices: Vec<Vortex>, tracers: Vec<Tracer>, vortex_count: usize, shear: f64, perturbation: f64,
    viscosity: f64, time_scale: f64, steps: u64, enstrophy: f64, circulation: f64, max_vorticity: f64,
}

impl KelvinHelmholtzSim {
    pub const META: SimMeta = SimMeta {
        id: "kelvin_helmholtz", name: "Kelvin–Helmholtz Instability", category: "Fluid",
        description: "2D shear layer of discrete point vortices: the Kelvin–Helmholtz instability rolls the vortex sheet into billows and merges vortices.",
        equation: "dx_i/dt = −(1/2π) Σ_{j≠i} Γ_j (y_i−y_j)/r²_{ij},  dy_i/dt = (1/2π) Σ_{j≠i} Γ_j (x_i−x_j)/r²_{ij}",
        controls: CONTROLS, presets: PRESETS, default_colormap: "coolwarm",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, rng: Rng::new(seed.max(1)), preset: "classic".into(), view_mode: "vorticity".into(),
            vortices: Vec::new(), tracers: Vec::new(), vortex_count: 240, shear: 1.0, perturbation: 0.08, viscosity: 0.02, time_scale: 1.0, steps: 0, enstrophy: 0.0, circulation: 0.0, max_vorticity: 0.0 };
        s.reset(); s
    }
    fn rngf(&mut self) -> f64 { self.rng.range(0.0, 1.0) }
    fn eps2(&self) -> f32 { 0.002 + (self.viscosity as f32) * 0.02 }

    fn pair_vel(pos: &[(f32, f32)], g: &[f32], eps2: f32, out: &mut [(f32, f32)]) {
        let n = pos.len();
        for o in out.iter_mut().take(n) { *o = (0.0, 0.0); }
        let k = 1.0 / std::f32::consts::TAU;
        for i in 0..n {
            let (xi, yi, gi) = (pos[i].0, pos[i].1, g[i]);
            for j in (i + 1)..n {
                let rx = xi - pos[j].0;
                let ry = yi - pos[j].1;
                let inv = k / (rx * rx + ry * ry + eps2);
                let (ux, uy, gj) = (ry * inv, rx * inv, g[j]);
                out[i].0 -= gj * ux; out[i].1 += gj * uy;
                out[j].0 += gi * ux; out[j].1 -= gi * uy;
            }
        }
    }
    fn point_vel(vortices: &[Vortex], px: f32, py: f32, eps2: f32) -> (f32, f32) {
        let (mut vx, mut vy) = (0.0f32, 0.0f32);
        let k = 1.0 / std::f32::consts::TAU;
        for v in vortices {
            let rx = px - v.x; let ry = py - v.y;
            let inv = k / (rx * rx + ry * ry + eps2);
            vx -= v.g * ry * inv; vy += v.g * rx * inv;
        }
        (vx, vy)
    }
    fn update_stats(&mut self) {
        let eps2 = self.eps2().max(1e-6);
        let (mut en, mut circ, mut max_g) = (0.0f64, 0.0f64, 0.0f64);
        for v in &self.vortices {
            let g = v.g as f64;
            en += g * g; circ += g.abs();
            if g.abs() > max_g { max_g = g.abs(); }
        }
        self.enstrophy = en; self.circulation = circ;
        self.max_vorticity = max_g / (std::f64::consts::PI * eps2 as f64);
    }
}

impl Simulation for KelvinHelmholtzSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.vortices.clear(); self.tracers.clear(); self.steps = 0;
        let n = self.vortex_count.clamp(64, 600);
        let g = self.shear / (n as f64 * 0.5);
        let amp = self.perturbation;
        for i in 0..n {
            let x = (i as f64 / n as f64 - 0.5) * 1.6;
            let y = amp * (std::f64::consts::TAU * x / 0.8).sin() + (self.rngf() - 0.5) * amp * 0.5;
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            self.vortices.push(Vortex { x: x as f32, y: y as f32, g: (sign * g) as f32 });
        }
        if self.preset == "double_shear" {
            let n2 = (n / 2).max(8);
            for i in 0..n2 {
                let x = (i as f64 / n2 as f64 - 0.5) * 1.6;
                let y = 0.7 + amp * (std::f64::consts::TAU * x / 0.8).sin();
                let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
                self.vortices.push(Vortex { x: x as f32, y: y as f32, g: (-sign * g) as f32 });
            }
        }
        for _ in 0..120 {
            let x = (self.rngf() - 0.5) * 1.4;
            let y = (self.rngf() - 0.5) * 1.2;
            self.tracers.push(Tracer { x: x as f32, y: y as f32, px: x as f32, py: y as f32 });
        }
        self.update_stats();
    }
    fn step(&mut self, dt: f32) {
        let h = (dt as f64 * self.time_scale) as f32;
        if h <= 0.0 || self.vortices.is_empty() { return; }
        let eps2 = self.eps2();
        let n = self.vortices.len();
        let g: Vec<f32> = self.vortices.iter().map(|v| v.g).collect();
        let p1: Vec<(f32, f32)> = self.vortices.iter().map(|v| (v.x, v.y)).collect();
        let mut k1 = vec![(0.0f32, 0.0f32); n];
        Self::pair_vel(&p1, &g, eps2, &mut k1);
        let mid: Vec<(f32, f32)> = (0..n).map(|i| (p1[i].0 + 0.5 * h * k1[i].0, p1[i].1 + 0.5 * h * k1[i].1)).collect();
        let mut k2 = vec![(0.0f32, 0.0f32); n];
        Self::pair_vel(&mid, &g, eps2, &mut k2);
        for i in 0..n {
            let dx = (h * k2[i].0).clamp(-0.15, 0.15);
            let dy = (h * k2[i].1).clamp(-0.15, 0.15);
            self.vortices[i].x = (p1[i].0 + dx).clamp(-1.5, 1.5);
            self.vortices[i].y = (p1[i].1 + dy).clamp(-1.5, 1.5);
        }
        for t in &mut self.tracers {
            t.px = t.x; t.py = t.y;
            let (vx1, vy1) = Self::point_vel(&self.vortices, t.x, t.y, eps2);
            let (vx2, vy2) = Self::point_vel(&self.vortices, t.x + 0.5 * h * vx1, t.y + 0.5 * h * vy1, eps2);
            t.x = (t.x + h * vx2).clamp(-1.5, 1.5);
            t.y = (t.y + h * vy2).clamp(-1.5, 1.5);
        }
        self.update_stats();
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "vortex_count" => { self.vortex_count = (value.as_f64().unwrap_or(240.0) as usize).clamp(64, 600); self.reset(); }
            "shear" => self.shear = value.as_f64().unwrap_or(1.0).clamp(0.2, 3.0),
            "perturbation" => self.perturbation = value.as_f64().unwrap_or(0.08).clamp(0.0, 0.5),
            "viscosity" => self.viscosity = value.as_f64().unwrap_or(0.02).clamp(0.0, 0.2),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("vorticity").to_string(),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0) as u64; self.rng = Rng::new(self.seed.max(1)); self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "vortex_count" => ParamValue::Float(self.vortex_count as f64), "shear" => ParamValue::Float(self.shear),
            "perturbation" => ParamValue::Float(self.perturbation), "viscosity" => ParamValue::Float(self.viscosity),
            "time_scale" => ParamValue::Float(self.time_scale), "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "classic" | "double_shear" | "strong_shear" | "low_noise" | "turbulent" => id.to_string(), _ => "classic".into() };
        match self.preset.as_str() {
            "strong_shear" => { self.shear = 2.0; self.perturbation = 0.12; self.viscosity = 0.02; }
            "low_noise" => { self.shear = 1.0; self.perturbation = 0.02; self.viscosity = 0.02; }
            "turbulent" => { self.shear = 1.2; self.perturbation = 0.25; self.viscosity = 0.01; }
            _ => { self.shear = 1.0; self.perturbation = 0.08; self.viscosity = 0.02; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let wx = (x / self.width.max(1) as f32 - 0.5) * 1.6;
        let wy = (0.5 - y / self.height.max(1) as f32) * 1.6;
        let g = (0.05 * self.shear) as f32;
        self.vortices.push(Vortex { x: wx, y: wy, g });
        self.vortices.push(Vortex { x: wx + 0.04, y: wy, g: -g });
        self.update_stats();
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Enstrophy".into(), format!("{:.3}", self.enstrophy)),
            ("Circulation".into(), format!("{:.3}", self.circulation)),
            ("Max Vorticity".into(), format!("{:.3}", self.max_vorticity)),
            ("Vortex Count".into(), format!("{}", self.vortices.len())),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Enstrophy".into(), self.enstrophy)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = width.min(height) as f32 * 0.55 / 0.85;
        if self.view_mode == "particles" {
            let eps2 = self.eps2();
            for t in &self.tracers {
                let mut vort = 0.0f32;
                for v in &self.vortices {
                    let rx = t.x - v.x; let ry = t.y - v.y;
                    vort += v.g / (rx * rx + ry * ry + eps2 * 4.0);
                }
                let col = if vort >= 0.0 { [0.95, 0.35, 0.28] } else { [0.28, 0.55, 0.95] };
                let x0 = cx + t.px * sc; let y0 = cy - t.py * sc;
                let dx = (t.x - t.px) * sc * 6.0; let dy = -(t.y - t.py) * sc * 6.0;
                dl.line(x0, y0, x0 + dx, y0 + dy, col, 0.85);
            }
        } else {
            for v in &self.vortices {
                let col = if v.g >= 0.0 { [0.95, 0.35, 0.28] } else { [0.28, 0.55, 0.95] };
                let r = 2.0 + (v.g.abs() * 90.0).min(4.0);
                dl.circle(cx + v.x * sc, cy - v.y * sc, r, col, 0.75);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_and_render_work() {
        let mut s = KelvinHelmholtzSim::new(800, 600, 5);
        for p in ["classic", "double_shear", "strong_shear", "low_noise", "turbulent"] {
            s.apply_preset(p); for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default(); assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.circles.is_empty() && dl.circles.iter().all(|v| v.is_finite()));
        }
    }
    #[test]
    fn counter_rotating_pair_translates() {
        let mut s = KelvinHelmholtzSim::new(800, 600, 1);
        s.time_scale = 1.0; s.viscosity = 0.0;
        s.vortices.clear();
        let (d, gamma) = (0.5f32, 1.0f32);
        s.vortices.push(Vortex { x: -0.5 * d, y: 0.0, g: gamma });
        s.vortices.push(Vortex { x: 0.5 * d, y: 0.0, g: -gamma });
        let t = 0.5f64;
        for _ in 0..10 { s.step((t / 10.0) as f32); }
        let expected = (gamma as f64) / (std::f64::consts::TAU * d as f64);
        let v0 = s.vortices[0].y as f64 / t;
        let v1 = s.vortices[1].y as f64 / t;
        assert!((v0 - expected).abs() / expected < 0.15, "v0={v0} expected={expected}");
        assert!((v1 - expected).abs() / expected < 0.15, "v1={v1} expected={expected}");
    }
    #[test]
    fn enstrophy_finite_and_positions_bounded() {
        let mut s = KelvinHelmholtzSim::new(800, 600, 42);
        s.apply_preset("turbulent");
        for _ in 0..60 { s.step(1.0 / 60.0); }
        assert!(s.enstrophy.is_finite() && s.enstrophy >= 0.0);
        assert!(s.metrics().len() == 5);
        for v in &s.vortices {
            assert!(v.x.is_finite() && v.y.is_finite());
            assert!(v.x.abs() <= 1.5 && v.y.abs() <= 1.5);
        }
        for t in &s.tracers {
            assert!(t.x.is_finite() && t.y.is_finite());
            assert!(t.x.abs() <= 1.5 && t.y.abs() <= 1.5);
        }
    }
}
