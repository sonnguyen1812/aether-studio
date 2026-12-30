//! Kelvin–Helmholtz vortex sheet roll-up — stub to be expanded.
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

pub struct KelvinHelmholtzSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String, view_mode: String,
    vortices: Vec<Vortex>, vortex_count: usize, shear: f64, perturbation: f64, viscosity: f64,
    time_scale: f64, steps: u64, enstrophy: f64, energy: f64,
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
            vortices: Vec::new(), vortex_count: 240, shear: 1.0, perturbation: 0.08, viscosity: 0.02, time_scale: 1.0, steps: 0, enstrophy: 0.0, energy: 0.0 };
        s.reset(); s
    }
    fn rngf(&mut self) -> f64 { self.rng.range(0.0, 1.0) }
}

impl Simulation for KelvinHelmholtzSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.vortices.clear(); self.steps = 0;
        let n = self.vortex_count.max(16);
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
                self.vortices.push(Vortex { x: x as f32, y: (0.7 + amp * (x * 8.0).sin()) as f32, g: (-g) as f32 });
            }
        }
    }
    fn step(&mut self, dt: f32) {
        let h = (dt as f64) * self.time_scale * 0.25;
        if h <= 0.0 { return; }
        let n = self.vortices.len();
        let mut dx = vec![0.0f32; n]; let mut dy = vec![0.0f32; n];
        let k = 1.0 / (std::f32::consts::TAU);
        let eps2 = 0.002 + (self.viscosity as f32) * 0.02;
        for i in 0..n {
            let (mut vx, mut vy) = (0.0f32, 0.0f32);
            for j in 0..n {
                if i == j { continue; }
                let (rx, ry) = (self.vortices[i].x - self.vortices[j].x, self.vortices[i].y - self.vortices[j].y);
                let r2 = rx * rx + ry * ry + eps2;
                let f = self.vortices[j].g * k / r2;
                vx -= f * ry; vy += f * rx;
            }
            dx[i] = vx; dy[i] = vy;
        }
        let mut en = 0.0f64;
        for i in 0..n {
            self.vortices[i].x += (dx[i] * h as f32).clamp(-0.2, 0.2);
            self.vortices[i].y += (dy[i] * h as f32).clamp(-0.2, 0.2);
            en += (self.vortices[i].g as f64).powi(2);
        }
        self.enstrophy = en; self.energy = en.sqrt(); self.steps += 1;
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
            "strong_shear" => { self.shear = 2.0; self.perturbation = 0.12; }
            "low_noise" => { self.perturbation = 0.02; }
            "turbulent" => { self.perturbation = 0.25; self.viscosity = 0.01; }
            _ => { self.shear = 1.0; self.perturbation = 0.08; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let wx = (x / self.width.max(1.0) - 0.5) * 1.6;
        let wy = (0.5 - y / self.height.max(1.0)) * 1.6;
        self.vortices.push(Vortex { x: wx, y: wy, g: 0.05 * self.shear as f32 });
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("Enstrophy".into(), format!("{:.3}", self.enstrophy)), ("Circulation".into(), format!("{:.3}", self.energy)), ("Vortices".into(), format!("{}", self.vortices.len())), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Enstrophy".into(), self.enstrophy)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = width.min(height) as f32 * 0.55 / 0.85;
        for v in &self.vortices {
            let pos = v.g >= 0.0;
            let col = if pos { [0.95, 0.55, 0.35] } else { [0.35, 0.72, 0.92] };
            let r = 2.0 + (v.g.abs() * 90.0).min(4.0);
            dl.circle(cx + v.x * sc, cy - v.y * sc, r, col, 0.75);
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
}
