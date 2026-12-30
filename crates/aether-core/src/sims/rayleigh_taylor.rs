//! Rayleigh–Taylor instability — stub to be expanded.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::Rng;

const GX: usize = 96;
const GY: usize = 64;
const N: usize = GX * GY;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "density", label: "Density" },
    SelectOption { value: "vorticity", label: "Vorticity" },
    SelectOption { value: "speed", label: "Speed" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("atwood", "Atwood Number", 0.1, 0.95, 0.05, 0.6),
    ParamSpec::range("gravity", "Gravity", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("viscosity", "Viscosity", 0.005, 0.2, 0.005, 0.02),
    ParamSpec::range("diffusion", "Diffusion", 0.001, 0.05, 0.001, 0.005),
    ParamSpec::range("perturbation", "Perturbation", 0.0, 0.3, 0.01, 0.05),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "density", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "single_mode", name: "Single-Mode Mushroom" },
    PresetSpec { id: "multi_mode", name: "Multi-Mode Fingers" },
    PresetSpec { id: "bubble_spike", name: "Bubble & Spike" },
    PresetSpec { id: "weak_gravity", name: "Weak Gravity" },
    PresetSpec { id: "turbulent", name: "Turbulent Mixing" },
];

pub struct RayleighTaylorSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String, view_mode: String,
    rho: Vec<f32>, vort: Vec<f32>, psi: Vec<f32>, rn: Vec<f32>, vn: Vec<f32>, field: Vec<f32>,
    atwood: f64, gravity: f64, viscosity: f64, diffusion: f64, perturbation: f64, time_scale: f64, steps: u64, mixing: f64,
}

impl RayleighTaylorSim {
    pub const META: SimMeta = SimMeta {
        id: "rayleigh_taylor", name: "Rayleigh–Taylor Instability", category: "Fluid",
        description: "Heavy fluid resting above light fluid in gravity: a perturbed interface rolls up into rising bubbles and falling spikes, mixing the two fluids.",
        equation: "∂ω/∂t + u·∇ω = ν∇²ω − g A ∂ρ/∂x,  ∂ρ/∂t + u·∇ρ = κ∇²ρ,  ∇²ψ = −ω",
        controls: CONTROLS, presets: PRESETS, default_colormap: "coolwarm",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, rng: Rng::new(seed.max(1)), preset: "single_mode".into(), view_mode: "density".into(), rho: vec![0.0; N], vort: vec![0.0; N], psi: vec![0.0; N], rn: vec![0.0; N], vn: vec![0.0; N], field: Vec::new(), atwood: 0.6, gravity: 1.0, viscosity: 0.02, diffusion: 0.005, perturbation: 0.05, time_scale: 1.0, steps: 0, mixing: 0.0 };
        s.reset(); s
    }
    #[inline]
    fn idx(x: usize, y: usize) -> usize { y * GX + x }
}

impl Simulation for RayleighTaylorSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1)); self.steps = 0;
        for y in 0..GY { for x in 0..GX {
            let i = Self::idx(x, y);
            let yf = y as f32 / (GY - 1) as f32;
            let xf = x as f32 / GX as f32;
            let iface = 0.35 + (self.perturbation as f32) * (std::f32::consts::TAU * xf).cos() * 0.5;
            self.rho[i] = if yf < iface { 1.0 } else { 0.0 };
            self.vort[i] = 0.0; self.psi[i] = 0.0;
        } }
    }
    fn step(&mut self, dt: f32) {
        let h = ((dt as f64) * self.time_scale * 2.0).min(0.2) as f32;
        if h <= 0.0 { return; }
        let g = self.gravity as f32 * self.atwood as f32;
        let nu = self.viscosity as f32; let kap = self.diffusion as f32;
        for y in 1..GY - 1 { for x in 0..GX {
            let i = Self::idx(x, y);
            let xm = (x + GX - 1) % GX; let xp = (x + 1) % GX;
            let d1 = self.rho[Self::idx(xp, y)] - self.rho[Self::idx(xm, y)];
            let lv = self.vort[Self::idx(xm, y)] + self.vort[Self::idx(xp, y)] + self.vort[i - GX] + self.vort[i + GX] - 4.0 * self.vort[i];
            let lr = self.rho[Self::idx(xm, y)] + self.rho[Self::idx(xp, y)] + self.rho[i - GX] + self.rho[i + GX] - 4.0 * self.rho[i];
            self.vn[i] = (self.vort[i] + h * (nu * lv - g * d1)).clamp(-80.0, 80.0);
            self.rn[i] = (self.rho[i] + h * kap * lr).clamp(0.0, 1.0);
        } }
        for y in 0..GY { self.vn[Self::idx(0, y)] = 0.0; self.vn[Self::idx(GX - 1, y)] = 0.0; }
        self.vort = self.vn.clone(); self.rho = self.rn.clone(); self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "atwood" => self.atwood = value.as_f64().unwrap_or(0.6).clamp(0.1, 0.95),
            "gravity" => self.gravity = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "viscosity" => self.viscosity = value.as_f64().unwrap_or(0.02).clamp(0.005, 0.2),
            "diffusion" => self.diffusion = value.as_f64().unwrap_or(0.005).clamp(0.001, 0.05),
            "perturbation" => { self.perturbation = value.as_f64().unwrap_or(0.05).clamp(0.0, 0.3); self.reset(); }
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("density").to_string(),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "atwood" => ParamValue::Float(self.atwood), "gravity" => ParamValue::Float(self.gravity),
            "viscosity" => ParamValue::Float(self.viscosity), "diffusion" => ParamValue::Float(self.diffusion),
            "perturbation" => ParamValue::Float(self.perturbation), "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()), "seed" => ParamValue::Float(self.seed as f64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "single_mode" | "multi_mode" | "bubble_spike" | "weak_gravity" | "turbulent" => id.to_string(), _ => "single_mode".into() };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let gx = ((x / self.width.max(1) as f32) * GX as f32).clamp(1.0, GX as f32 - 2.0) as usize;
        let gy = ((y / self.height.max(1) as f32) * GY as f32).clamp(1.0, GY as f32 - 2.0) as usize;
        for dy in 0..5 { for dx in 0..5 {
            let i = Self::idx((gx + dx).min(GX - 1), (gy + dy).min(GY - 1));
            self.rho[i] = 1.0 - self.rho[i]; self.vort[i] += 3.0;
        } }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mut mix = 0.0f64;
        for &r in &self.rho { if r > 0.2 && r < 0.8 { mix += 1.0; } }
        vec![("Mixing Fraction".into(), format!("{:.3}", mix / N as f64)), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        let mix = self.rho.iter().filter(|&&r| r > 0.2 && r < 0.8).count() as f64 / N as f64;
        Some(("Mixing Fraction".into(), mix))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        self.field.resize(w * h, 0.0);
        for py in 0..h { for px in 0..w {
            let i = Self::idx((px * GX / w).min(GX - 1), (py * GY / h).min(GY - 1));
            self.field[py * w + px] = match self.view_mode.as_str() { "vorticity" => self.vort[i] * 0.1 + 0.5, _ => self.rho[i] };
        } }
        write_field(&self.field, w, h, out, colormap, 0.0, 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_render() {
        let mut s = RayleighTaylorSim::new(800, 600, 1);
        for p in ["single_mode", "multi_mode", "bubble_spike", "weak_gravity", "turbulent"] {
            s.apply_preset(p); for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut out = vec![0u8; 48 * 32 * 4]; assert!(s.render_field(&mut out, 48, 32, "coolwarm"));
        }
    }
}
