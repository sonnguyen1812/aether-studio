//! 2D Rayleigh–Bénard convection: Boussinesq vorticity–streamfunction solver with free-slip top/bottom plates.
use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const GX: usize = 64;
const GY: usize = 40;
const N: usize = GX * GY;
const DX: f32 = 1.0 / GY as f32;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "temp", label: "Temperature" },
    SelectOption { value: "vorticity", label: "Vorticity" },
    SelectOption { value: "speed", label: "Speed" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("rayleigh", "Rayleigh Number", 500.0, 50000.0, 500.0, 8000.0),
    ParamSpec::range("prandtl", "Prandtl Number", 0.1, 20.0, 0.1, 1.0),
    ParamSpec::range("buoyancy", "Buoyancy", 0.1, 5.0, 0.1, 1.0),
    ParamSpec::range("viscosity", "Viscosity", 0.01, 0.5, 0.01, 0.1),
    ParamSpec::range("diffusion", "Thermal Diffusion", 0.01, 0.5, 0.01, 0.1),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "temp", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "conduction", name: "Conduction" },
    PresetSpec { id: "onset", name: "Onset of Convection" },
    PresetSpec { id: "rolls", name: "Convection Rolls" },
    PresetSpec { id: "plumes", name: "Thermal Plumes" },
    PresetSpec { id: "turbulent", name: "Turbulent Convection" },
];

pub struct RayleighBenardSim {
    width: u32,
    height: u32,
    seed: u64,
    rng_state: u64,
    preset: String,
    view_mode: String,
    temp: Vec<f32>,
    vort: Vec<f32>,
    psi: Vec<f32>,
    nt: Vec<f32>,
    nv: Vec<f32>,
    field: Vec<f32>,
    rayleigh: f64,
    prandtl: f64,
    buoyancy: f64,
    viscosity: f64,
    diffusion: f64,
    time_scale: f64,
    steps: u64,
    nusselt: f64,
    max_speed: f64,
    kinetic: f64,
}

impl RayleighBenardSim {
    pub const META: SimMeta = SimMeta {
        id: "rayleigh_benard",
        name: "Rayleigh–Bénard Convection",
        category: "Fluid",
        description: "2D Boussinesq thermal convection between a hot bottom plate and cold top plate: conduction gives way to rising plumes and convection rolls above the critical Rayleigh number.",
        equation: "∂ω/∂t + u·∇ω = ν∇²ω + Ra·∂T/∂x,  ∂T/∂t + u·∇T = κ∇²T,  u = ∇×ψ, ∇²ψ = −ω",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "inferno",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width,
            height,
            seed,
            rng_state: seed.max(1),
            preset: "rolls".into(),
            view_mode: "temp".into(),
            temp: vec![0.0; N],
            vort: vec![0.0; N],
            psi: vec![0.0; N],
            nt: vec![0.0; N],
            nv: vec![0.0; N],
            field: Vec::new(),
            rayleigh: 8000.0,
            prandtl: 1.0,
            buoyancy: 1.0,
            viscosity: 0.1,
            diffusion: 0.1,
            time_scale: 1.0,
            steps: 0,
            nusselt: 1.0,
            max_speed: 0.0,
            kinetic: 0.0,
        };
        s.reset();
        s
    }

    fn rnd(&mut self) -> f64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 11) as f64) / ((1u64 << 53) as f64)
    }

    #[inline]
    fn idx(x: usize, y: usize) -> usize {
        y * GX + x
    }

    fn step_dynamics(&mut self, h: f32) {
        let ra = (self.rayleigh * self.buoyancy).max(100.0) as f32;
        let pr = self.prandtl.max(0.05) as f32;
        let nu = (pr / ra).sqrt() * (self.viscosity as f32 * 10.0).max(0.1);
        let kappa = (1.0 / (pr * ra)).sqrt() * (self.diffusion as f32 * 10.0).max(0.1);
        let inv2dx = 0.5 / DX;
        // Streamfunction from vorticity: ∇²ψ = -ω, ψ=0 at plates, periodic in x (SOR).
        for _ in 0..10 {
            for y in 1..GY - 1 {
                for x in 0..GX {
                    let xm = (x + GX - 1) % GX;
                    let xp = (x + 1) % GX;
                    let i = Self::idx(x, y);
                    let target = 0.25 * (self.psi[Self::idx(xm, y)] + self.psi[Self::idx(xp, y)]
                        + self.psi[Self::idx(x, y - 1)] + self.psi[Self::idx(x, y + 1)]
                        + self.vort[i] * DX * DX);
                    self.psi[i] += 1.7 * (target - self.psi[i]);
                }
            }
        }
        let mut max_sp = 0.0f32;
        let mut ke = 0.0f64;
        for y in 0..GY {
            for x in 0..GX {
                let xm = (x + GX - 1) % GX;
                let xp = (x + 1) % GX;
                let i = Self::idx(x, y);
                let ym = if y > 0 { y - 1 } else { 0 };
                let yp = if y + 1 < GY { y + 1 } else { GY - 1 };
                let u = (self.psi[Self::idx(x, yp)] - self.psi[Self::idx(x, ym)]) * inv2dx;
                let v = -(self.psi[Self::idx(xp, y)] - self.psi[Self::idx(xm, y)]) * inv2dx;
                let sp = (u * u + v * v).sqrt();
                max_sp = max_sp.max(sp);
                ke += 0.5 * (u * u + v * v) as f64;
                if y == 0 || y == GY - 1 {
                    self.nt[i] = if y == 0 { 1.0 } else { 0.0 };
                    self.nv[i] = 0.0;
                    continue;
                }
                let vv = self.vort[i];
                let tt = self.temp[i];
                let lv = (self.vort[Self::idx(xm, y)] + self.vort[Self::idx(xp, y)]
                    + self.vort[Self::idx(x, y - 1)] + self.vort[Self::idx(x, y + 1)] - 4.0 * vv) / (DX * DX);
                let lt = (self.temp[Self::idx(xm, y)] + self.temp[Self::idx(xp, y)]
                    + self.temp[Self::idx(x, y - 1)] + self.temp[Self::idx(x, y + 1)] - 4.0 * tt) / (DX * DX);
                // Upwind advection.
                let dvx = if u > 0.0 { vv - self.vort[Self::idx(xm, y)] } else { self.vort[Self::idx(xp, y)] - vv };
                let dvy = if v > 0.0 { vv - self.vort[Self::idx(x, y - 1)] } else { self.vort[Self::idx(x, y + 1)] - vv };
                let dtx = if u > 0.0 { tt - self.temp[Self::idx(xm, y)] } else { self.temp[Self::idx(xp, y)] - tt };
                let dty = if v > 0.0 { tt - self.temp[Self::idx(x, y - 1)] } else { self.temp[Self::idx(x, y + 1)] - tt };
                let dtdx = (self.temp[Self::idx(xp, y)] - self.temp[Self::idx(xm, y)]) * inv2dx;
                let adv_w = u * dvx / DX + v * dvy / DX;
                let adv_t = u * dtx / DX + v * dty / DX;
                let nw = vv + h * (nu * lv - adv_w + dtdx);
                let n_t = tt + h * (kappa * lt - adv_t);
                self.nv[i] = nw.clamp(-200.0, 200.0);
                self.nt[i] = n_t.clamp(-0.2, 1.2);
            }
        }
        std::mem::swap(&mut self.vort, &mut self.nv);
        std::mem::swap(&mut self.temp, &mut self.nt);
        // Nusselt number: ratio of bottom heat flux to the conductive flux 1/H.
        let mut grad = 0.0f64;
        for x in 0..GX {
            grad += ((self.temp[Self::idx(x, 0)] - self.temp[Self::idx(x, 1)]) / DX) as f64;
        }
        self.nusselt = (grad / GX as f64).clamp(0.0, 50.0);
        self.max_speed = max_sp as f64;
        self.kinetic = ke / N as f64;
    }
}

impl Simulation for RayleighBenardSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
    fn reset(&mut self) {
        self.rng_state = self.seed.wrapping_add(1);
        self.steps = 0;
        let amp = if self.preset == "turbulent" { 0.15 } else { 0.04 };
        let k = if self.preset == "rolls" { 1.0 } else { 2.0 };
        for y in 0..GY {
            for x in 0..GX {
                let i = Self::idx(x, y);
                let yf = y as f32 / (GY - 1) as f32;
                let xf = x as f32 / GX as f32;
                let noise = (self.rnd() as f32 - 0.5) * 0.01;
                let pert = amp * (std::f32::consts::TAU * k * xf).cos() * (std::f32::consts::PI * yf).sin();
                self.temp[i] = (1.0 - yf + pert + noise).clamp(0.0, 1.0);
                self.vort[i] = 0.0;
                self.psi[i] = 0.0;
                self.nt[i] = self.temp[i];
                self.nv[i] = 0.0;
            }
        }
        self.nusselt = 1.0;
        self.max_speed = 0.0;
        self.kinetic = 0.0;
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 0.4;
        if !total.is_finite() || total <= 0.0 {
            return;
        }
        let ra = (self.rayleigh * self.buoyancy).max(100.0);
        let pr = self.prandtl.max(0.05);
        let nu = (pr / ra).sqrt() * (self.viscosity * 10.0).max(0.1);
        let h_max = (0.18 * (DX as f64) * (DX as f64) / nu.max(1e-4)).min(0.02);
        let substeps = (total / h_max).ceil().clamp(1.0, 64.0) as usize;
        let h = (total / substeps as f64) as f32;
        for _ in 0..substeps {
            self.step_dynamics(h);
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "rayleigh" => self.rayleigh = value.as_f64().unwrap_or(8000.0).clamp(500.0, 50000.0),
            "prandtl" => self.prandtl = value.as_f64().unwrap_or(1.0).clamp(0.1, 20.0),
            "buoyancy" => self.buoyancy = value.as_f64().unwrap_or(1.0).clamp(0.1, 5.0),
            "viscosity" => self.viscosity = value.as_f64().unwrap_or(0.1).clamp(0.01, 0.5),
            "diffusion" => self.diffusion = value.as_f64().unwrap_or(0.1).clamp(0.01, 0.5),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("temp").to_string(),
            "seed" => {
                self.seed = value.as_f64().unwrap_or(1337.0) as u64;
                self.reset();
            }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "rayleigh" => ParamValue::Float(self.rayleigh),
            "prandtl" => ParamValue::Float(self.prandtl),
            "buoyancy" => ParamValue::Float(self.buoyancy),
            "viscosity" => ParamValue::Float(self.viscosity),
            "diffusion" => ParamValue::Float(self.diffusion),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "conduction" | "onset" | "rolls" | "plumes" | "turbulent" => id.to_string(),
            _ => "rolls".into(),
        };
        match self.preset.as_str() {
            "conduction" => {
                self.rayleigh = 1000.0;
                self.buoyancy = 0.5;
                self.viscosity = 0.1;
                self.diffusion = 0.1;
            }
            "onset" => {
                self.rayleigh = 1800.0;
                self.buoyancy = 1.0;
                self.viscosity = 0.1;
                self.diffusion = 0.1;
            }
            "plumes" => {
                self.rayleigh = 15000.0;
                self.buoyancy = 1.0;
                self.viscosity = 0.08;
                self.diffusion = 0.1;
            }
            "turbulent" => {
                self.rayleigh = 40000.0;
                self.buoyancy = 1.0;
                self.viscosity = 0.05;
                self.diffusion = 0.08;
            }
            _ => {
                self.rayleigh = 8000.0;
                self.buoyancy = 1.0;
                self.viscosity = 0.1;
                self.diffusion = 0.1;
            }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move {
            return;
        }
        let gx = ((x / self.width.max(1) as f32) * GX as f32).clamp(1.0, GX as f32 - 2.0) as usize;
        let gy = ((y / self.height.max(1) as f32) * GY as f32).clamp(1.0, GY as f32 - 2.0) as usize;
        for dy in 0..4 {
            for dx in 0..4 {
                let px = (gx + dx).min(GX - 1);
                let py = (gy + dy).clamp(1, GY - 2);
                let i = Self::idx(px, py);
                if buttons & 2 != 0 {
                    self.temp[i] = 0.0;
                } else {
                    self.temp[i] = 1.0;
                    self.vort[i] += if px % 2 == 0 { 3.0 } else { -3.0 };
                }
            }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Nusselt Number".into(), format!("{:.3}", self.nusselt)),
            ("Max Speed".into(), format!("{:.3}", self.max_speed)),
            ("Kinetic Energy".into(), format!("{:.6}", self.kinetic)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Nusselt Number".into(), self.nusselt))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 {
            return false;
        }
        self.field.resize(w * h, 0.0);
        let mode = self.view_mode.clone();
        let mut mx = 1e-6f32;
        for py in 0..h {
            for px in 0..w {
                let gx = (px * GX / w).min(GX - 1);
                let gy = (py * GY / h).min(GY - 1);
                let i = Self::idx(gx, gy);
                let v = match mode.as_str() {
                    "vorticity" => self.vort[i] * 0.25 + 0.5,
                    "speed" => {
                        let xm = (gx + GX - 1) % GX;
                        let xp = (gx + 1) % GX;
                        let ym = gy.saturating_sub(1);
                        let yp = (gy + 1).min(GY - 1);
                        let u = (self.psi[Self::idx(gx, yp)] - self.psi[Self::idx(gx, ym)]) / (2.0 * DX);
                        let vv = -(self.psi[Self::idx(xp, gy)] - self.psi[Self::idx(xm, gy)]) / (2.0 * DX);
                        (u * u + vv * vv).sqrt()
                    }
                    _ => self.temp[i],
                };
                self.field[py * w + px] = v;
                mx = mx.max(v.abs());
            }
        }
        match mode.as_str() {
            "temp" => write_field(&self.field, w, h, out, colormap, -0.1, 1.1),
            "vorticity" => write_field(&self.field, w, h, out, colormap, 0.0, 2.0),
            _ => write_field(&self.field, w, h, out, colormap, 0.0, mx.max(0.5)),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_render_finite() {
        let mut s = RayleighBenardSim::new(800, 600, 1);
        for p in ["conduction", "onset", "rolls", "plumes", "turbulent"] {
            s.apply_preset(p);
            for _ in 0..6 {
                s.step(1.0 / 60.0);
            }
            let mut out = vec![0u8; 48 * 32 * 4];
            assert!(s.render_field(&mut out, 48, 32, "inferno"));
            assert!(s.metrics().iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")));
        }
    }
    #[test]
    fn rolls_enhance_heat_transport() {
        let mut s = RayleighBenardSim::new(800, 600, 1);
        s.apply_preset("rolls");
        for _ in 0..80 {
            s.step(1.0 / 60.0);
        }
        assert!(s.nusselt > 1.0, "rolls Nusselt {}", s.nusselt);
        assert!(s.kinetic > 0.0, "rolls kinetic {}", s.kinetic);
        s.apply_preset("conduction");
        for _ in 0..80 {
            s.step(1.0 / 60.0);
        }
        assert!(s.nusselt.is_finite() && s.nusselt > 0.0 && s.nusselt < 3.0, "conduction Nusselt {}", s.nusselt);
    }
}
