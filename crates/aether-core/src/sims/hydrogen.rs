use crate::engine::colormaps::sample_colormap;
use crate::engine::{
    ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const SLICE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "xz", label: "XZ Plane" },
    SelectOption { value: "xy", label: "XY Plane" },
    SelectOption { value: "yz", label: "YZ Plane" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("n", "Principal n", 1.0, 4.0, 1.0, 2.0),
    ParamSpec::range("l", "Angular l", 0.0, 3.0, 1.0, 1.0),
    ParamSpec::range("m", "Magnetic m", 0.0, 3.0, 1.0, 0.0),
    ParamSpec::select("slice", "Cross-Section", "xz", SLICE_OPTIONS),
    ParamSpec::toggle("superposition", "Hybrid Superposition", false),
    ParamSpec::range("phase_mix", "Phase Hue / Contour", 0.0, 1.0, 0.05, 0.35),
    ParamSpec::range("zoom", "Scale / Zoom (a₀)", 4.0, 80.0, 1.0, 18.0),
    ParamSpec::range("resolution", "Resolution", 64.0, 512.0, 32.0, 192.0),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "1s", name: "1s Ground State" },
    PresetSpec { id: "2s", name: "2s" },
    PresetSpec { id: "2p", name: "2p" },
    PresetSpec { id: "3d", name: "3d" },
    PresetSpec { id: "4f", name: "4f" },
    PresetSpec { id: "hybrid", name: "Hybrid Superposition" },
];

fn fact(k: i32) -> f64 {
    let mut f = 1.0;
    for i in 2..=k { f *= i as f64; }
    f
}

fn radial(n: i32, l: i32, r: f64) -> f64 {
    let nf = n as f64;
    let rho = 2.0 * r / nf;
    let k = n - l - 1;
    let alpha = (2 * l + 1) as f64;
    let l0 = 1.0;
    let mut l1 = 1.0 + alpha - rho;
    let lag = if k == 0 { 1.0 } else if k == 1 { l1 } else {
        let mut prev = l0;
        for i in 1..k {
            let next = ((2.0 * i as f64 + 1.0 + alpha - rho) * l1 - (i as f64 + alpha) * prev) / (i as f64 + 1.0);
            prev = l1;
            l1 = next;
        }
        l1
    };
    let norm = ((2.0 / nf).powi(3) * fact(k) / (2.0 * nf * fact(n + l))).sqrt();
    norm * (-0.5 * rho).exp() * rho.powi(l) * lag
}

fn assoc_legendre(l: i32, m: i32, x: f64) -> f64 {
    let m = m.min(l);
    let mut pmm = 1.0;
    if m > 0 {
        let s = (1.0 - x * x).max(0.0).sqrt();
        let mut f = 1.0;
        for _ in 1..=m { pmm *= -f * s; f += 2.0; }
    }
    if l == m { return pmm; }
    let mut pmmp1 = x * (2 * m + 1) as f64 * pmm;
    if l == m + 1 { return pmmp1; }
    let mut pll = 0.0;
    for ll in (m + 2)..=l {
        pll = ((2 * ll - 1) as f64 * x * pmmp1 - (ll + m - 1) as f64 * pmm) / (ll - m) as f64;
        pmm = pmmp1;
        pmmp1 = pll;
    }
    pll
}

fn real_ylm(l: i32, m: i32, theta: f64, phi: f64) -> f64 {
    let m = m.min(l);
    let norm = (((2 * l + 1) as f64 / (4.0 * std::f64::consts::PI)) * fact(l - m) / fact(l + m)
        * if m > 0 { 2.0 } else { 1.0 }).sqrt();
    let ang = if m == 0 { 1.0 } else { (m as f64 * phi).cos() };
    norm * assoc_legendre(l, m, theta.cos()) * ang
}

fn psi_component(n: i32, l: i32, m: i32, x: f64, y: f64, z: f64) -> f64 {
    let r = (x * x + y * y + z * z).sqrt().max(1e-12);
    let theta = (z / r).clamp(-1.0, 1.0).acos();
    radial(n, l, r) * real_ylm(l, m, theta, y.atan2(x))
}

pub struct HydrogenSim {
    width: u32,
    height: u32,
    seed: u64,
    n: i32,
    l: i32,
    m: i32,
    slice: String,
    superposition: bool,
    phase_mix: f64,
    zoom: f64,
    resolution: usize,
    pan_x: f64,
    pan_y: f64,
    dragging: bool,
    last_pointer: (f32, f32),
    mean_radius: f64,
    max_density: f64,
    grid: Vec<f32>,
}

impl HydrogenSim {
    pub const META: SimMeta = SimMeta {
        id: "hydrogen",
        name: "Hydrogen Atom Orbitals",
        category: "Quantum",
        description: "2D cross-sections of hydrogenic wavefunctions |ψ_nlm|² with real spherical harmonics, radial Laguerre polynomials, phase hue and nodal contours. Drag to pan, scroll to zoom, right-click to cycle slice.",
        equation: "ψ_nlm(r,θ,φ) = R_nl(r) Y_lm(θ,φ),  E_n = -13.6 / n² eV",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed },
            n: 2,
            l: 1,
            m: 0,
            slice: "xz".into(),
            superposition: false,
            phase_mix: 0.35,
            zoom: 18.0,
            resolution: 192,
            pan_x: 0.0,
            pan_y: 0.0,
            dragging: false,
            last_pointer: (0.0, 0.0),
            mean_radius: 0.0,
            max_density: 0.0,
            grid: Vec::new(),
        };
        sim.refresh_stats();
        sim
    }

    fn partner(&self) -> (i32, i32, i32) {
        if self.n == 1 { (2, 1, 0) }
        else if self.l + 1 < self.n { (self.n, self.l + 1, 0) }
        else if self.l > 0 { (self.n, self.l - 1, 0) }
        else { (self.n, 1, 0) }
    }

    fn amp_at(&self, wx: f64, wy: f64) -> f64 {
        let (x, y, z) = match self.slice.as_str() {
            "xy" => (wx, wy, 0.0),
            "yz" => (0.0, wx, wy),
            _ => (wx, 0.0, wy),
        };
        let mut amp = psi_component(self.n, self.l, self.m, x, y, z);
        if self.superposition {
            let (n2, l2, m2) = self.partner();
            let w = if self.seed % 2 == 0 { 0.8 } else { -0.8 };
            amp += w * psi_component(n2, l2, m2, x, y, z);
        }
        amp
    }

    fn refresh_stats(&mut self) {
        let mut max_amp = 0.0f64;
        let g = 64usize;
        let half = self.zoom;
        for j in 0..g {
            let wy = self.pan_y + (1.0 - 2.0 * (j as f64 + 0.5) / g as f64) * half;
            for i in 0..g {
                let wx = self.pan_x + (2.0 * (i as f64 + 0.5) / g as f64 - 1.0) * half;
                let a = self.amp_at(wx, wy).abs();
                if a > max_amp { max_amp = a; }
            }
        }
        self.max_density = max_amp * max_amp;
        let nf = self.n as f64;
        let lf = self.l as f64;
        self.mean_radius = 0.5 * (3.0 * nf * nf - lf * (lf + 1.0));
    }
}

impl Simulation for HydrogenSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }
    fn reset(&mut self) {
        self.pan_x = 0.0;
        self.pan_y = 0.0;
        self.dragging = false;
        self.refresh_stats();
    }
    fn step(&mut self, _dt: f32) {}

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => { if let Some(s) = value.as_str() { self.apply_preset(s); } }
            "n" => if let Some(v) = value.as_i64() {
                self.n = v.clamp(1, 4) as i32;
                self.l = self.l.min(self.n - 1);
                self.m = self.m.min(self.l);
                self.refresh_stats();
            },
            "l" => if let Some(v) = value.as_i64() {
                self.l = (v as i32).clamp(0, self.n - 1);
                self.m = self.m.min(self.l);
                self.refresh_stats();
            },
            "m" => if let Some(v) = value.as_i64() {
                self.m = (v as i32).clamp(0, self.l);
                self.refresh_stats();
            },
            "slice" => if let Some(s) = value.as_str() {
                if matches!(s, "xz" | "xy" | "yz") { self.slice = s.into(); }
            },
            "superposition" => if let Some(b) = value.as_bool() {
                self.superposition = b;
                self.refresh_stats();
            },
            "phase_mix" => if let Some(v) = value.as_f64() { self.phase_mix = v.clamp(0.0, 1.0); },
            "zoom" | "scale" => if let Some(v) = value.as_f64() {
                self.zoom = v.clamp(4.0, 80.0);
                self.refresh_stats();
            },
            "resolution" => if let Some(v) = value.as_i64() { self.resolution = v.clamp(32, 512) as usize; },
            "seed" => if let Some(v) = value.as_i64() {
                self.seed = v.max(0) as u64;
                self.refresh_stats();
            },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "n" => ParamValue::Int(self.n as i64),
            "l" => ParamValue::Int(self.l as i64),
            "m" => ParamValue::Int(self.m as i64),
            "slice" => ParamValue::Str(self.slice.clone()),
            "superposition" => ParamValue::Bool(self.superposition),
            "phase_mix" => ParamValue::Float(self.phase_mix),
            "zoom" | "scale" => ParamValue::Float(self.zoom),
            "resolution" => ParamValue::Int(self.resolution as i64),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        self.superposition = false;
        match preset_id {
            "1s" => { self.n = 1; self.l = 0; self.m = 0; self.zoom = 12.0; }
            "2s" => { self.n = 2; self.l = 0; self.m = 0; self.zoom = 24.0; }
            "3d" => { self.n = 3; self.l = 2; self.m = 0; self.zoom = 40.0; }
            "4f" => { self.n = 4; self.l = 3; self.m = 0; self.zoom = 60.0; }
            "hybrid" => { self.n = 2; self.l = 1; self.m = 0; self.zoom = 24.0; self.superposition = true; }
            _ => { self.n = 2; self.l = 1; self.m = 0; self.zoom = 24.0; }
        }
        self.pan_x = 0.0;
        self.pan_y = 0.0;
        self.refresh_stats();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => {
                if buttons & 2 != 0 {
                    self.slice = match self.slice.as_str() {
                        "xz" => "xy".into(), "xy" => "yz".into(), _ => "xz".into(),
                    };
                } else if buttons != 0 {
                    self.dragging = true;
                    self.last_pointer = (x, y);
                }
            }
            PointerKind::Move => if self.dragging && buttons != 0 {
                let dx = x - self.last_pointer.0;
                let dy = y - self.last_pointer.1;
                let scale = 2.0 * self.zoom / self.height.max(1) as f64;
                self.pan_x -= dx as f64 * scale;
                self.pan_y += dy as f64 * scale;
                self.last_pointer = (x, y);
            },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                let factor = if buttons != 0 { 0.88 } else { 1.14 };
                self.zoom = (self.zoom * factor).clamp(4.0, 80.0);
                self.refresh_stats();
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let energy = -13.6 / (self.n as f64 * self.n as f64);
        vec![
            ("n".into(), format!("{}", self.n)),
            ("l".into(), format!("{}", self.l)),
            ("m".into(), format!("{}", self.m)),
            ("Energy Eₙ".into(), format!("{:.4} eV", energy)),
            ("Mean Radius ⟨r⟩".into(), format!("{:.3} a₀", self.mean_radius)),
            ("Max Density |ψ|²".into(), format!("{:.4e}", self.max_density)),
            ("Nodes".into(), format!("{}", self.n - 1)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        let nf = self.n as f64;
        Some(("Energy Eₙ (eV)".into(), -13.6 / (nf * nf)))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let res = self.resolution.clamp(16, 512);
        let aspect = w as f64 / h as f64;
        let rx = self.zoom * aspect.max(1.0);
        let ry = self.zoom * (1.0 / aspect).max(1.0);
        let gw = ((res as f64 * aspect).round() as usize).clamp(16, 1024);
        let gh = res;
        self.grid.clear();
        self.grid.resize(gw * gh, 0.0);
        let mut max_amp = 0.0f32;
        for j in 0..gh {
            let wy = self.pan_y + (1.0 - 2.0 * (j as f64 + 0.5) / gh as f64) * ry;
            for i in 0..gw {
                let wx = self.pan_x + (2.0 * (i as f64 + 0.5) / gw as f64 - 1.0) * rx;
                let a = self.amp_at(wx, wy) as f32;
                self.grid[j * gw + i] = a;
                if a.abs() > max_amp { max_amp = a.abs(); }
            }
        }
        if max_amp > 1e-12 { self.max_density = (max_amp as f64).powi(2); }
        let inv_max = 1.0 / max_amp.max(1e-12);
        let pm = (self.phase_mix as f32).clamp(0.0, 1.0);
        for py in 0..h {
            let gy = (1.0 - (py as f32 + 0.5) / h as f32) * gh as f32 - 0.5;
            let j0 = gy.floor().max(0.0) as usize;
            let j1 = (j0 + 1).min(gh - 1);
            let fy = (gy - j0 as f32).clamp(0.0, 1.0);
            for px in 0..w {
                let gx = ((px as f32 + 0.5) / w as f32) * gw as f32 - 0.5;
                let i0 = gx.floor().max(0.0) as usize;
                let i1 = (i0 + 1).min(gw - 1);
                let fx = (gx - i0 as f32).clamp(0.0, 1.0);
                let a00 = self.grid[j0 * gw + i0];
                let a10 = self.grid[j0 * gw + i1];
                let a01 = self.grid[j1 * gw + i0];
                let a11 = self.grid[j1 * gw + i1];
                let top = a00 + (a10 - a00) * fx;
                let bot = a01 + (a11 - a01) * fx;
                let amp = top + (bot - top) * fy;
                let t = ((amp * inv_max).powi(2)).clamp(0.0, 1.0);
                let mut rgb = sample_colormap(colormap, t);
                if pm > 0.0 {
                    let tint = if amp >= 0.0 { [255.0, 92.0, 72.0] } else { [72.0, 152.0, 255.0] };
                    let a = pm * 0.55 * t.sqrt();
                    for c in 0..3 {
                        rgb[c] = (rgb[c] as f32 * (1.0 - a) + tint[c] * a).round().clamp(0.0, 255.0) as u8;
                    }
                    let mixed = (a00 > 0.0 && a10 < 0.0) || (a00 < 0.0 && a10 > 0.0)
                        || (a00 > 0.0 && a01 < 0.0) || (a00 < 0.0 && a01 > 0.0)
                        || (a10 > 0.0 && a11 < 0.0) || (a10 < 0.0 && a11 > 0.0)
                        || (a01 > 0.0 && a11 < 0.0) || (a01 < 0.0 && a11 > 0.0);
                    if mixed {
                        let k = pm * 0.75;
                        for c in 0..3 { rgb[c] = (rgb[c] as f32 * (1.0 - k) + 245.0 * k).round() as u8; }
                    }
                }
                let o = (py * w + px) * 4;
                out[o] = rgb[0];
                out[o + 1] = rgb[1];
                out[o + 2] = rgb[2];
                out[o + 3] = 255;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s_orbital_symmetric_peak() {
        let mut sim = HydrogenSim::new(800, 600, 1337);
        sim.apply_preset("1s");
        let c = sim.amp_at(0.0, 0.0).abs();
        assert!(c > 0.5, "center amplitude {c}");
        let r1 = sim.amp_at(1.0, 0.0).abs();
        let r2 = sim.amp_at(0.0, 1.0).abs();
        let r3 = sim.amp_at(-1.0, 0.0).abs();
        assert!((r1 - r2).abs() < 1e-9 && (r1 - r3).abs() < 1e-9);
        assert!(r1 < c && r1 > 0.0);
    }

    #[test]
    fn p_orbital_has_angular_node() {
        let mut sim = HydrogenSim::new(800, 600, 1337);
        sim.apply_preset("2p");
        assert!(sim.amp_at(1.5, 0.0).abs() < 1e-9);
        assert!(sim.amp_at(0.0, 2.0).abs() > 1e-3);
    }

    #[test]
    fn energy_matches_formula() {
        for n in 1..=4 {
            let mut sim = HydrogenSim::new(800, 600, 1337);
            sim.set_param("n", ParamValue::Int(n));
            let e = -13.6 / (n * n) as f64;
            let m = sim.metrics();
            assert!(m.iter().any(|(k, v)| k.contains("Energy") && v.contains(&format!("{:.4}", e))));
        }
    }

    #[test]
    fn render_non_uniform_finite() {
        let mut sim = HydrogenSim::new(160, 120, 1337);
        sim.apply_preset("3d");
        sim.set_param("resolution", ParamValue::Float(64.0));
        let mut out = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut out, 160, 120, "copper"));
        let first = out[0..3].to_vec();
        assert!(out.chunks_exact(4).any(|p| p[0..3] != first[..]));
        assert!(sim.max_density.is_finite() && sim.max_density > 0.0);
    }
}
