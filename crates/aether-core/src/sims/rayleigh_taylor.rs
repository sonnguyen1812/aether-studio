//! Rayleigh–Taylor instability: 2D incompressible Boussinesq streamfunction–vorticity solver.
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
    width: u32,
    height: u32,
    seed: u64,
    rng: Rng,
    preset: String,
    view_mode: String,
    rho: Vec<f32>,
    vort: Vec<f32>,
    psi: Vec<f32>,
    rn: Vec<f32>,
    vn: Vec<f32>,
    field: Vec<f32>,
    atwood: f64,
    gravity: f64,
    viscosity: f64,
    diffusion: f64,
    perturbation: f64,
    time_scale: f64,
    steps: u64,
    mixing: f64,
    kinetic: f64,
    interface_thickness: f64,
}

impl RayleighTaylorSim {
    pub const META: SimMeta = SimMeta {
        id: "rayleigh_taylor", name: "Rayleigh–Taylor Instability", category: "Fluid",
        description: "Heavy fluid resting above light fluid in gravity: a perturbed interface rolls up into rising bubbles and falling spikes, mixing the two fluids.",
        equation: "∂ω/∂t + u·∇ω = ν∇²ω − g A ∂ρ/∂x,  ∂ρ/∂t + u·∇ρ = κ∇²ρ,  ∇²ψ = −ω",
        controls: CONTROLS, presets: PRESETS, default_colormap: "coolwarm",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, rng: Rng::new(seed.max(1)), preset: "single_mode".into(), view_mode: "density".into(),
            rho: vec![0.0; N], vort: vec![0.0; N], psi: vec![0.0; N], rn: vec![0.0; N], vn: vec![0.0; N], field: Vec::new(),
            atwood: 0.6, gravity: 1.0, viscosity: 0.02, diffusion: 0.005, perturbation: 0.05, time_scale: 1.0,
            steps: 0, mixing: 0.0, kinetic: 0.0, interface_thickness: 0.0,
        };
        s.reset();
        s
    }

    #[inline]
    fn idx(x: usize, y: usize) -> usize {
        y * GX + x
    }

    fn update_stats(&mut self) {
        let mut mixed = 0usize;
        for &r in &self.rho {
            if r > 0.2 && r < 0.8 {
                mixed += 1;
            }
        }
        self.mixing = mixed as f64 / N as f64;
        self.interface_thickness = mixed as f64 / GX as f64;
        let mut ke = 0.0f64;
        for y in 0..GY {
            for x in 0..GX {
                let (u, v) = self.velocity_at(x, y);
                ke += 0.5 * (u * u + v * v) as f64;
            }
        }
        self.kinetic = ke / N as f64;
    }

    #[inline]
    fn velocity_at(&self, x: usize, y: usize) -> (f32, f32) {
        if y == 0 || y == GY - 1 {
            return (0.0, 0.0);
        }
        let u = 0.5 * (self.psi[Self::idx(x, y + 1)] - self.psi[Self::idx(x, y - 1)]);
        let v = if x == 0 {
            -self.psi[Self::idx(1, y)]
        } else if x == GX - 1 {
            self.psi[Self::idx(GX - 2, y)]
        } else {
            -0.5 * (self.psi[Self::idx(x + 1, y)] - self.psi[Self::idx(x - 1, y)])
        };
        (u, v)
    }

    fn substep(&mut self, h: f32) {
        let nu = self.viscosity as f32;
        let kap = self.diffusion as f32;
        let g_eff = (self.gravity * self.atwood) as f32;
        // SOR solve of ∇²ψ = −ω with ψ = 0 on all walls (Dirichlet).
        for _ in 0..12 {
            for y in 1..GY - 1 {
                for x in 1..GX - 1 {
                    let i = Self::idx(x, y);
                    let target = 0.25 * (self.psi[i - 1] + self.psi[i + 1] + self.psi[i - GX] + self.psi[i + GX] + self.vort[i]);
                    self.psi[i] += 1.75 * (target - self.psi[i]);
                }
            }
        }
        for p in &mut self.psi {
            *p = p.clamp(-500.0, 500.0);
        }
        // Free-slip side walls (ω = 0); no-slip top/bottom walls via Thom's formula.
        for y in 0..GY {
            self.vort[Self::idx(0, y)] = 0.0;
            self.vort[Self::idx(GX - 1, y)] = 0.0;
        }
        for x in 1..GX - 1 {
            self.vort[Self::idx(x, 0)] = (-2.0 * self.psi[Self::idx(x, 1)]).clamp(-60.0, 60.0);
            self.vort[Self::idx(x, GY - 1)] = (-2.0 * self.psi[Self::idx(x, GY - 2)]).clamp(-60.0, 60.0);
        }
        self.vn.copy_from_slice(&self.vort);
        for y in 0..GY {
            for x in 0..GX {
                let i = Self::idx(x, y);
                let (u, v) = self.velocity_at(x, y);
                let xm = if x == 0 { 0 } else { x - 1 };
                let xp = if x == GX - 1 { GX - 1 } else { x + 1 };
                let ym = if y == 0 { 0 } else { y - 1 };
                let yp = if y == GY - 1 { GY - 1 } else { y + 1 };
                // Scalar density: upwind advection + diffusion with no-flux walls.
                let r = self.rho[i];
                let rl = self.rho[Self::idx(xm, y)];
                let rr = self.rho[Self::idx(xp, y)];
                let ru = self.rho[Self::idx(x, ym)];
                let rd = self.rho[Self::idx(x, yp)];
                let lap_r = rl + rr + ru + rd - 4.0 * r;
                let dxr = if u > 0.0 { r - rl } else { rr - r };
                let dyr = if v > 0.0 { r - ru } else { rd - r };
                let nr = r + h * (kap * lap_r - (u * dxr + v * dyr));
                self.rn[i] = if nr.is_finite() { nr.clamp(0.0, 1.0) } else { r };
                // Interior vorticity: advection + viscous diffusion + buoyancy curl.
                if x > 0 && x < GX - 1 && y > 0 && y < GY - 1 {
                    let w = self.vort[i];
                    let wl = self.vort[i - 1];
                    let wr = self.vort[i + 1];
                    let wu = self.vort[i - GX];
                    let wd = self.vort[i + GX];
                    let lap_w = wl + wr + wu + wd - 4.0 * w;
                    let dxw = if u > 0.0 { w - wl } else { wr - w };
                    let dyw = if v > 0.0 { w - wu } else { wd - w };
                    let drho_dx = 0.5 * (self.rho[i + 1] - self.rho[i - 1]);
                    let nw = w + h * (nu * lap_w - (u * dxw + v * dyw) + g_eff * drho_dx);
                    self.vn[i] = if nw.is_finite() { nw.clamp(-60.0, 60.0) } else { w };
                }
            }
        }
        std::mem::swap(&mut self.vort, &mut self.vn);
        std::mem::swap(&mut self.rho, &mut self.rn);
    }
}

impl Simulation for RayleighTaylorSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }

    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1));
        self.steps = 0;
        let preset = self.preset.clone();
        let p = self.perturbation as f32;
        for y in 0..GY {
            let yf = y as f32 / (GY - 1) as f32;
            for x in 0..GX {
                let i = Self::idx(x, y);
                let xf = x as f32 / GX as f32;
                let iface = match preset.as_str() {
                    "multi_mode" => 0.44 + p * (
                        0.45 * (std::f32::consts::TAU * 2.0 * (xf - 0.5)).cos()
                            + 0.30 * (std::f32::consts::TAU * 3.0 * xf + 0.7).cos()
                            + 0.25 * (std::f32::consts::TAU * 5.0 * xf + 1.3).cos()
                    ),
                    "bubble_spike" => {
                        let d1 = (xf - 0.5) / 0.10;
                        let d2 = (xf - 0.5) / 0.26;
                        0.44 + p * (1.8 * (-d1 * d1).exp() - 1.4 * (-d2 * d2).exp())
                    }
                    "weak_gravity" => 0.46 + p * (std::f32::consts::TAU * (xf - 0.5)).cos(),
                    "turbulent" => {
                        let mut sum = 0.0f32;
                        let mut norm = 0.0f32;
                        for k in 1..=8u32 {
                            let phase = self.rng.range(0.0, std::f64::consts::TAU) as f32;
                            let w = 1.0 / (k as f32).sqrt();
                            sum += w * (std::f32::consts::TAU * k as f32 * xf + phase).cos();
                            norm += w;
                        }
                        0.44 + p * 1.2 * (sum / norm)
                    }
                    _ => 0.44 + p * (std::f32::consts::TAU * (xf - 0.5)).cos(),
                };
                self.rho[i] = if yf < iface { 1.0 } else { 0.0 };
                self.rn[i] = self.rho[i];
                self.vort[i] = 0.0;
                self.vn[i] = 0.0;
                self.psi[i] = 0.0;
            }
        }
        self.update_stats();
    }

    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 2.0;
        if !total.is_finite() || total <= 0.0 {
            return;
        }
        let total = total.min(0.2);
        let g_eff = (self.gravity * self.atwood).max(0.05);
        let h_max = (0.045 / (0.5 + g_eff).sqrt()).max(0.015);
        let substeps = (total / h_max).ceil().clamp(1.0, 12.0) as usize;
        let h = (total / substeps as f64) as f32;
        for _ in 0..substeps {
            self.substep(h);
        }
        self.update_stats();
        self.steps += 1;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "atwood" => self.atwood = value.as_f64().unwrap_or(0.6).clamp(0.1, 0.95),
            "gravity" => self.gravity = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "viscosity" => self.viscosity = value.as_f64().unwrap_or(0.02).clamp(0.005, 0.2),
            "diffusion" => self.diffusion = value.as_f64().unwrap_or(0.005).clamp(0.001, 0.05),
            "perturbation" => {
                self.perturbation = value.as_f64().unwrap_or(0.05).clamp(0.0, 0.3);
                self.reset();
            }
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("density").to_string(),
            "seed" => {
                self.seed = value.as_f64().unwrap_or(1337.0) as u64;
                self.reset();
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "atwood" => ParamValue::Float(self.atwood),
            "gravity" => ParamValue::Float(self.gravity),
            "viscosity" => ParamValue::Float(self.viscosity),
            "diffusion" => ParamValue::Float(self.diffusion),
            "perturbation" => ParamValue::Float(self.perturbation),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "single_mode" | "multi_mode" | "bubble_spike" | "weak_gravity" | "turbulent" => id.to_string(),
            _ => "single_mode".into(),
        };
        match self.preset.as_str() {
            "multi_mode" => {
                self.atwood = 0.65; self.gravity = 1.0; self.viscosity = 0.018; self.diffusion = 0.005; self.perturbation = 0.07;
            }
            "bubble_spike" => {
                self.atwood = 0.6; self.gravity = 1.1; self.viscosity = 0.02; self.diffusion = 0.004; self.perturbation = 0.10;
            }
            "weak_gravity" => {
                self.atwood = 0.2; self.gravity = 0.35; self.viscosity = 0.03; self.diffusion = 0.006; self.perturbation = 0.08;
            }
            "turbulent" => {
                self.atwood = 0.75; self.gravity = 1.3; self.viscosity = 0.012; self.diffusion = 0.004; self.perturbation = 0.15;
            }
            _ => {
                self.atwood = 0.6; self.gravity = 1.0; self.viscosity = 0.02; self.diffusion = 0.005; self.perturbation = 0.05;
            }
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move {
            return;
        }
        let gx = ((x / self.width.max(1) as f32) * GX as f32).clamp(2.0, GX as f32 - 3.0) as usize;
        let gy = ((y / self.height.max(1) as f32) * GY as f32).clamp(2.0, GY as f32 - 3.0) as usize;
        let sign = if buttons & 2 != 0 { -1.0 } else { 1.0 };
        for dy in 0..5 {
            for dx in 0..5 {
                let px = (gx + dx).saturating_sub(2).clamp(1, GX - 2);
                let py = (gy + dy).saturating_sub(2).clamp(1, GY - 2);
                let i = Self::idx(px, py);
                self.rho[i] = 1.0 - self.rho[i];
                self.vort[i] = (self.vort[i] + sign * 4.0).clamp(-60.0, 60.0);
            }
        }
        self.update_stats();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Mixing Fraction".into(), format!("{:.3}", self.mixing)),
            ("Interface Thickness".into(), format!("{:.2}", self.interface_thickness)),
            ("Kinetic Energy".into(), format!("{:.5}", self.kinetic)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Mixing Fraction".into(), self.mixing))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 {
            return false;
        }
        self.field.resize(w * h, 0.0);
        let mode = self.view_mode.clone();
        let vmax = self.vort.iter().fold(1e-6f32, |m, &v| m.max(v.abs())).min(20.0);
        let mut max_speed = 1e-6f32;
        for py in 0..h {
            for px in 0..w {
                let gx = (px * GX / w).min(GX - 1);
                let gy = (py * GY / h).min(GY - 1);
                let i = Self::idx(gx, gy);
                let val = match mode.as_str() {
                    "vorticity" => 0.5 + 0.5 * (self.vort[i] / vmax).clamp(-1.0, 1.0),
                    "speed" => {
                        let (u, v) = self.velocity_at(gx, gy);
                        let sp = (u * u + v * v).sqrt();
                        max_speed = max_speed.max(sp);
                        sp
                    }
                    _ => self.rho[i],
                };
                self.field[py * w + px] = val;
            }
        }
        match mode.as_str() {
            "speed" => write_field(&self.field, w, h, out, colormap, 0.0, max_speed.max(0.5)),
            _ => write_field(&self.field, w, h, out, colormap, 0.0, 1.0),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_render_and_stay_bounded() {
        let mut s = RayleighTaylorSim::new(800, 600, 1337);
        for p in ["single_mode", "multi_mode", "bubble_spike", "weak_gravity", "turbulent"] {
            s.apply_preset(p);
            assert_eq!(s.steps, 0);
            for _ in 0..20 {
                s.step(1.0 / 60.0);
            }
            assert_eq!(s.steps, 20);
            assert!(s.mixing.is_finite() && (0.0..=1.0).contains(&s.mixing), "{p}: mixing {}", s.mixing);
            assert!(s.kinetic.is_finite() && s.kinetic >= 0.0, "{p}: kinetic {}", s.kinetic);
            assert!(s.interface_thickness.is_finite() && s.interface_thickness >= 0.0, "{p}: thickness {}", s.interface_thickness);
            assert!(s.primary_metric().unwrap().1.is_finite());
            for view in ["density", "vorticity", "speed"] {
                s.set_param("view_mode", ParamValue::Str(view.into()));
                let mut out = vec![0u8; 48 * 32 * 4];
                assert!(s.render_field(&mut out, 48, 32, "coolwarm"), "{p}/{view}: render failed");
                assert!(out.chunks_exact(4).all(|px| px[3] == 255), "{p}/{view}: non-opaque pixel");
            }
        }
    }

    #[test]
    fn single_mode_mixing_grows() {
        let mut s = RayleighTaylorSim::new(800, 600, 1337);
        s.apply_preset("single_mode");
        let mix0 = s.mixing;
        assert!(mix0.is_finite() && (0.0..=1.0).contains(&mix0));
        for _ in 0..300 {
            s.step(1.0);
            assert!(s.mixing.is_finite() && (0.0..=1.0).contains(&s.mixing));
        }
        assert_eq!(s.steps, 300);
        assert!(s.mixing > mix0 && s.mixing > 0.02, "mixing did not grow: {mix0} -> {}", s.mixing);
        assert!(s.kinetic.is_finite() && s.kinetic > 0.0, "expected kinetic energy: {}", s.kinetic);
        assert!(s.metrics().iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")));
    }

    #[test]
    fn pointer_disturbs_density_and_vorticity() {
        let mut s = RayleighTaylorSim::new(800, 600, 1);
        s.apply_preset("single_mode");
        let before = s.rho.clone();
        s.pointer(PointerKind::Down, 400.0, 300.0, 1);
        assert_ne!(before, s.rho, "pointer should disturb density");
        assert!(s.vort.iter().any(|&v| v.abs() > 0.0), "pointer should inject vorticity");
    }
}
