use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const VIEW_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "curl", label: "Vorticity (Curl)" },
    SelectOption { value: "speed", label: "Speed" },
    SelectOption { value: "density", label: "Density" },
    SelectOption { value: "dye", label: "Dye" },
    SelectOption { value: "pressure", label: "Pressure" },
];
const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "karman", label: "Karman Vortex Street" },
    SelectOption { value: "plume", label: "Thermal Plume" },
    SelectOption { value: "dam_break", label: "Dam Break" },
    SelectOption { value: "jet", label: "Jet" },
    SelectOption { value: "swirl", label: "Swirl" },
    SelectOption { value: "cavity", label: "Lid-Driven Cavity" },
    SelectOption { value: "rayleigh_taylor", label: "Rayleigh-Taylor" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Scenario", "karman", PRESET_OPTIONS),
    ParamSpec::range("omega", "Relaxation ω (1/τ)", 0.6, 1.9, 0.01, 1.72),
    ParamSpec::range("buoyancy", "Buoyancy", -0.02, 0.04, 0.001, 0.0),
    ParamSpec::range("force", "Pointer Force", 0.0, 0.4, 0.01, 0.16),
    ParamSpec::toggle("barrier", "Obstacle / Barrier", true),
    ParamSpec::toggle("paint_solid", "Obstacle Brush (Drag)", false),
    ParamSpec::range("dye", "Dye Injection", 0.0, 1.0, 0.05, 0.6),
    ParamSpec::select("view", "Field View", "curl", VIEW_OPTIONS),
    ParamSpec::range("time_scale", "Time Scale", 0.25, 2.0, 0.05, 1.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "karman", name: "Karman Vortex Street" },
    PresetSpec { id: "plume", name: "Thermal Plume" },
    PresetSpec { id: "dam_break", name: "Dam Break" },
    PresetSpec { id: "jet", name: "Jet" },
    PresetSpec { id: "swirl", name: "Swirl" },
    PresetSpec { id: "cavity", name: "Lid-Driven Cavity" },
    PresetSpec { id: "rayleigh_taylor", name: "Rayleigh-Taylor" },
];
const DX: [i32; 9] = [0, 1, 0, -1, 0, 1, -1, -1, 1];
const DY: [i32; 9] = [0, 0, 1, 0, -1, 1, 1, -1, -1];
const DXF: [f32; 9] = [0.0, 1.0, 0.0, -1.0, 0.0, 1.0, -1.0, -1.0, 1.0];
const DYF: [f32; 9] = [0.0, 0.0, 1.0, 0.0, -1.0, 1.0, 1.0, -1.0, -1.0];
const W: [f32; 9] = [4.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0];
const OPP: [usize; 9] = [0, 3, 4, 1, 2, 7, 8, 5, 6];

#[inline]
fn feq(i: usize, rho: f32, ux: f32, uy: f32) -> f32 {
    let cu = 3.0 * (DXF[i] * ux + DYF[i] * uy);
    W[i] * rho * (1.0 + cu + 0.5 * cu * cu - 1.5 * (ux * ux + uy * uy))
}

pub struct FluidSim {
    width: u32, height: u32, nx: usize, ny: usize,
    preset: String, omega: f64, buoyancy: f64, force: f64, barrier: bool, paint_solid: bool,
    dye_amt: f64, view: String, time_scale: f64,
    f: Vec<f32>, f_next: Vec<f32>, solid: Vec<u8>, dye: Vec<f32>, dye_next: Vec<f32>,
    inflow: Option<(f32, f32)>, inflow_y0: usize, inflow_y1: usize, emitter: Option<(usize, usize)>,
    lid_ux: f32,
    dragging: bool, last_x: f32, last_y: f32, brush: f32,
    field: Vec<f32>, rgba: Vec<u8>, steps: u64,
}

impl FluidSim {
    pub const META: SimMeta = SimMeta {
        id: "fluid", name: "Lattice Boltzmann Fluid", category: "Fluid",
        description: "2D D2Q9 lattice Boltzmann fluid with BGK collision, bounce-back obstacles, dye advection, thermal buoyancy, and interactive drag forcing.",
        equation: "f_i(x+c_i,t+1) = f_i - ω(f_i - f_i^eq(ρ,u)),  ν = (1/ω - 1/2)/3",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let _ = seed; let (w, h) = (width.max(64), height.max(64));
        let scale = ((w.max(h) as f32) / 160.0).ceil().max(1.0) as u32;
        let (nx, ny) = (((w / scale) as usize).clamp(32, 200), ((h / scale) as usize).clamp(32, 160));
        let n = nx * ny;
        let mut sim = Self {
            width: w, height: h, nx, ny, preset: "karman".into(), omega: 1.72, buoyancy: 0.0,
            force: 0.16, barrier: true, paint_solid: false, dye_amt: 0.6, view: "curl".into(), time_scale: 1.0,
            f: vec![0.0; n * 9], f_next: vec![0.0; n * 9], solid: vec![0; n], dye: vec![0.0; n],
            dye_next: vec![0.0; n], inflow: None, inflow_y0: 0, inflow_y1: 0, emitter: None, lid_ux: 0.0,
            dragging: false, last_x: 0.0, last_y: 0.0, brush: 6.0,
            field: vec![0.0; n], rgba: vec![0; n * 4], steps: 0,
        };
        sim.reset(); sim
    }

    #[inline]
    fn cell_u(&self, idx: usize) -> (f32, f32, f32) {
        let b = idx * 9;
        let f = &self.f[b..b + 9];
        let rho = f[0] + f[1] + f[2] + f[3] + f[4] + f[5] + f[6] + f[7] + f[8];
        if rho < 1e-5 { return (1.0, 0.0, 0.0); }
        let ux = f[1] - f[3] + f[5] - f[6] - f[7] + f[8];
        let uy = f[2] - f[4] + f[5] + f[6] - f[7] - f[8];
        (rho, ux / rho, uy / rho)
    }

    fn set_rest(&mut self) {
        for idx in 0..self.nx * self.ny { let b = idx * 9; self.f[b..b + 9].copy_from_slice(&W); }
    }

    fn paint_obstacle(&mut self, px: f32, py: f32, solid: u8) {
        let (nx, ny) = (self.nx, self.ny);
        let (cx, cy) = ((px / self.width as f32 * nx as f32) as isize, (py / self.height as f32 * ny as f32) as isize);
        let r = self.brush.ceil() as isize;
        for y in (cy - r).max(1)..=(cy + r).min(ny as isize - 2) {
            for x in (cx - r).max(1)..=(cx + r).min(nx as isize - 2) {
                let dx = (x - cx) as f32; let dy = (y - cy) as f32;
                if dx * dx + dy * dy > self.brush * self.brush { continue; }
                let idx = y as usize * nx + x as usize;
                self.solid[idx] = solid;
                if solid != 0 { let b = idx * 9; self.f[b..b + 9].copy_from_slice(&W); self.dye[idx] = 0.0; }
            }
        }
    }

    fn splash(&mut self, px: f32, py: f32, vx: f32, vy: f32, dye_add: f32) {
        let (nx, ny) = (self.nx, self.ny);
        let (cx, cy) = ((px / self.width as f32 * nx as f32) as isize, (py / self.height as f32 * ny as f32) as isize);
        let (r, ri) = (self.brush, self.brush.ceil() as isize);
        for y in (cy - ri).max(1)..=(cy + ri).min(ny as isize - 2) {
            for x in (cx - ri).max(1)..=(cx + ri).min(nx as isize - 2) {
                let dx = (x - cx) as f32; let dy = (y - cy) as f32;
                let d = (dx * dx + dy * dy).sqrt();
                let idx = y as usize * nx + x as usize;
                if d > r || self.solid[idx] != 0 { continue; }
                let fall = (1.0 - d / r).clamp(0.0, 1.0);
                let (rho, ux, uy) = self.cell_u(idx);
                let (nux, nuy) = ((ux + vx * fall).clamp(-0.35, 0.35), (uy + vy * fall).clamp(-0.35, 0.35));
                let b = idx * 9;
                for i in 0..9 { self.f[b + i] = feq(i, rho.clamp(0.5, 1.5), nux, nuy); }
                self.dye[idx] = (self.dye[idx] + dye_add * fall).clamp(0.0, 1.5);
            }
        }
    }

    fn lbm_step(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        let (omega, buoy, emitter, lid_ux) = (self.omega as f32, self.buoyancy as f32, self.emitter, self.lid_ux);
        let solid = &self.solid; let dye = &self.dye;
        let f = &mut self.f;
        let mut f_next = std::mem::take(&mut self.f_next);
        // Pass 1: in-place BGK collision with fused velocity moments.
        for y in 1..ny - 1 {
            let row = y * nx;
            for x in 1..nx - 1 {
                let idx = row + x;
                if solid[idx] != 0 { continue; }
                let b = idx * 9;
                let (mut rho, mut ux, mut uy) = (0.0f32, 0.0f32, 0.0f32);
                for i in 0..9 {
                    let v = f[b + i];
                    rho += v; ux += v * DXF[i]; uy += v * DYF[i];
                }
                if rho < 1e-4 { rho = 1.0; ux = 0.0; uy = 0.0; }
                let (ux, uy) = if lid_ux != 0.0 && y == ny - 2 {
                    (lid_ux, 0.0)
                } else {
                    let mut ux = (ux / rho).clamp(-0.3, 0.3);
                    let mut uy = (uy / rho - buoy * dye[idx] * 0.5).clamp(-0.3, 0.3);
                    if let Some((ex, ey)) = emitter {
                        if x.abs_diff(ex) <= 2 && y.abs_diff(ey) <= 1 { uy -= 0.02 * dye[idx].max(0.4); }
                    }
                    ux = ux.clamp(-0.3, 0.3); uy = uy.clamp(-0.3, 0.3);
                    (ux, uy)
                };
                let u2 = ux * ux + uy * uy;
                for i in 0..9 {
                    let cu = 3.0 * (DXF[i] * ux + DYF[i] * uy);
                    let eq = W[i] * rho * (1.0 + cu + 0.5 * cu * cu - 1.5 * u2);
                    let fi = f[b + i];
                    f[b + i] = fi + omega * (eq - fi);
                }
            }
        }
        // Pass 2: pull streaming with bounce-back and solid rest-state reset in one pass.
        for y in 0..ny {
            let row = y * nx;
            for x in 0..nx {
                let idx = row + x;
                let b = idx * 9;
                if solid[idx] != 0 || x == 0 || y == 0 || x == nx - 1 || y == ny - 1 {
                    f_next[b..b + 9].copy_from_slice(&W);
                    continue;
                }
                for i in 0..9 {
                    let (sx, sy) = (x as isize - DX[i] as isize, y as isize - DY[i] as isize);
                    f_next[b + i] = if solid[sy as usize * nx + sx as usize] != 0 {
                        f[b + OPP[i]]
                    } else {
                        f[(sy as usize * nx + sx as usize) * 9 + i]
                    };
                }
            }
        }
        self.f_next = f_next;
        std::mem::swap(&mut self.f, &mut self.f_next);
        if let Some((ux, uy)) = self.inflow {
            for y in self.inflow_y0..self.inflow_y1.min(ny - 1) {
                for x in 0..3 {
                    let idx = y * nx + x;
                    if self.solid[idx] != 0 { continue; }
                    let b = idx * 9;
                    for i in 0..9 { self.f[b + i] = feq(i, 1.0, ux, uy); }
                    if self.dye_amt > 0.0 { self.dye[idx] = self.dye[idx].max(self.dye_amt as f32 * 0.9); }
                }
            }
            for y in 1..ny - 1 {
                let (dst, src) = ((y * nx + nx - 1) * 9, (y * nx + nx - 2) * 9);
                self.f.copy_within(src..src + 9, dst);
                self.dye[y * nx + nx - 1] = self.dye[y * nx + nx - 2];
            }
        }
        for y in 1..ny - 1 {
            let row = y * nx;
            for x in 1..nx - 1 {
                let idx = row + x;
                if self.solid[idx] != 0 { self.dye_next[idx] = 0.0; continue; }
                let (_, ux, uy) = self.cell_u(idx);
                let px = (x as f32 - ux * 2.0).clamp(1.0, (nx - 2) as f32);
                let py = (y as f32 - uy * 2.0).clamp(1.0, (ny - 2) as f32);
                let (ix, iy) = (px as usize, py as usize);
                let (fx, fy) = (px - ix as f32, py - iy as f32);
                let i00 = iy * nx + ix;
                let d = (1.0 - fx) * (1.0 - fy) * self.dye[i00] + fx * (1.0 - fy) * self.dye[i00 + 1]
                    + (1.0 - fx) * fy * self.dye[i00 + nx] + fx * fy * self.dye[i00 + nx + 1];
                self.dye_next[idx] = d * 0.999;
            }
        }
        std::mem::swap(&mut self.dye, &mut self.dye_next);
        if let Some((ex, ey)) = emitter { let idx = ey * nx + ex; self.dye[idx] = self.dye[idx].max(self.dye_amt as f32); }
        self.steps += 1;
    }

    fn field_stats(&self) -> (f32, f32, f32, f32) {
        let (nx, ny) = (self.nx, self.ny);
        let (mut max_s, mut sum_s, mut count, mut dye_sum) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for y in 1..ny - 1 { for x in 1..nx - 1 {
                let idx = y * nx + x;
                if self.solid[idx] != 0 { continue; }
                let (_, ux, uy) = self.cell_u(idx);
                let s = (ux * ux + uy * uy).sqrt();
                if s.is_finite() { max_s = max_s.max(s); sum_s += s; }
                count += 1.0; dye_sum += self.dye[idx].max(0.0);
            }
        }
        (max_s, sum_s / count.max(1.0), dye_sum, count)
    }

    #[allow(dead_code)]
    fn total_mass(&self) -> f64 {
        let mut m = 0.0f64;
        for idx in 0..self.nx * self.ny { if self.solid[idx] != 0 { continue; } let b = idx * 9; for i in 0..9 { m += self.f[b + i] as f64; } }
        m
    }

    fn build_preset(&mut self) {
        let (nx, ny) = (self.nx, self.ny);
        self.solid.fill(0); self.dye.fill(0.0); self.dye_next.fill(0.0);
        self.inflow = None; self.inflow_y0 = 0; self.inflow_y1 = 0; self.emitter = None; self.lid_ux = 0.0;
        self.set_rest();
        for x in 0..nx { self.solid[x] = 1; self.solid[(ny - 1) * nx + x] = 1; }
        for y in 0..ny { self.solid[y * nx] = 1; self.solid[y * nx + nx - 1] = 1; }
        match self.preset.as_str() {
            "karman" => {
                self.omega = 1.72; self.buoyancy = 0.0; self.barrier = true; self.view = "curl".into();
                let (cx, cy, r) = ((nx as f32 * 0.22) as isize, (ny / 2) as isize, ((ny as f32 * 0.09) as isize).max(3));
                if self.barrier {
                    for y in 1..ny - 1 { for x in 1..nx - 1 {
                        let dx = x as isize - cx; let dy = y as isize - cy;
                        if dx * dx + dy * dy <= r * r { self.solid[y * nx + x] = 1; }
                    } }
                }
                self.inflow = Some((0.10, 0.0));
                self.inflow_y0 = (ny / 2 - ny / 6).max(1); self.inflow_y1 = (ny / 2 + ny / 6).min(ny - 1);
                for y in 1..ny - 1 { self.solid[y * nx + nx - 1] = 0; }
            }
            "plume" => {
                self.omega = 1.80; self.buoyancy = 0.02; self.barrier = false; self.view = "dye".into();
                self.emitter = Some((nx / 2, ny - 3));
                self.dye[(ny - 3) * nx + nx / 2] = 0.8;
            }
            "dam_break" => {
                self.omega = 1.70; self.buoyancy = -0.012; self.barrier = false; self.view = "dye".into();
                let col = (nx as f32 * 0.28) as usize;
                for y in 2..ny - 2 { for x in 2..col { self.dye[y * nx + x] = 1.0; } }
            }
            "jet" => {
                self.omega = 1.78; self.buoyancy = 0.0; self.barrier = false; self.view = "curl".into();
                self.inflow = Some((0.13, 0.0));
                self.inflow_y0 = (ny / 2 - ny / 14).max(1); self.inflow_y1 = (ny / 2 + ny / 14).min(ny - 1);
                for y in 1..ny - 1 { self.solid[y * nx + nx - 1] = 0; }
            }
            "swirl" => {
                self.omega = 1.65; self.buoyancy = 0.0; self.barrier = false; self.view = "curl".into();
                let (cx1, cy1, cx2, cy2) = (nx as f32 * 0.36, ny as f32 * 0.5, nx as f32 * 0.64, ny as f32 * 0.5);
                let sigma = (ny as f32 * 0.14).max(4.0);
                for y in 1..ny - 1 { for x in 1..nx - 1 {
                    let idx = y * nx + x;
                    if self.solid[idx] != 0 { continue; }
                    let (dx1, dy1, dx2, dy2) = (x as f32 - cx1, y as f32 - cy1, x as f32 - cx2, y as f32 - cy2);
                    let (g1, g2) = ((-(dx1 * dx1 + dy1 * dy1) / (2.0 * sigma * sigma)).exp(), (-(dx2 * dx2 + dy2 * dy2) / (2.0 * sigma * sigma)).exp());
                    let ux = ((-dy1 * g1 + dy2 * g2) * 0.12 / sigma).clamp(-0.25, 0.25);
                    let uy = ((dx1 * g1 - dx2 * g2) * 0.12 / sigma).clamp(-0.25, 0.25);
                    let b = idx * 9;
                    for i in 0..9 { self.f[b + i] = feq(i, 1.0, ux, uy); }
                    self.dye[idx] = (g1 + g2).clamp(0.0, 1.0) * 0.7;
                } }
            }
            "cavity" => {
                self.omega = 1.80; self.buoyancy = 0.0; self.barrier = false; self.view = "speed".into();
                self.lid_ux = 0.12;
                for y in 2..ny - 2 { for x in 2..nx - 2 {
                    let idx = y * nx + x;
                    self.dye[idx] = (y as f32 / ny as f32) * 0.6 + (x as f32 / nx as f32) * 0.2;
                } }
            }
            "rayleigh_taylor" => {
                self.omega = 1.75; self.buoyancy = -0.018; self.barrier = false; self.view = "density".into();
                let mid = ny / 2;
                for y in 2..mid {
                    for x in 2..nx - 2 {
                        let wave = ((x as f32 / nx as f32) * std::f32::consts::TAU * 4.0).sin() * 3.0;
                        if (y as f32) < mid as f32 + wave { self.dye[y * nx + x] = 1.0; }
                    }
                }
            }
            _ => {}
        }
        self.steps = 0;
    }
}

impl Simulation for FluidSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        let (w, h) = (width.max(64), height.max(64));
        if w == self.width && h == self.height { return; }
        self.width = w; self.height = h;
        let scale = ((w.max(h) as f32) / 160.0).ceil().max(1.0) as u32;
        self.nx = ((w / scale) as usize).clamp(32, 200); self.ny = ((h / scale) as usize).clamp(32, 160);
        let n = self.nx * self.ny;
        self.f = vec![0.0; n * 9]; self.f_next = vec![0.0; n * 9]; self.solid = vec![0; n];
        self.dye = vec![0.0; n]; self.dye_next = vec![0.0; n]; self.field = vec![0.0; n]; self.rgba = vec![0; n * 4];
        self.reset();
    }

    fn reset(&mut self) { self.build_preset(); }
    fn step(&mut self, _dt: f32) { for _ in 0..(self.time_scale.round().clamp(1.0, 2.0) as usize) { self.lbm_step(); } }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            "omega" => if let Some(v) = value.as_f64() { self.omega = v.clamp(0.6, 1.9); },
            "buoyancy" => if let Some(v) = value.as_f64() { self.buoyancy = v.clamp(-0.02, 0.04); },
            "force" => if let Some(v) = value.as_f64() { self.force = v.clamp(0.0, 0.4); },
            "barrier" => if let Some(v) = value.as_bool() { self.barrier = v; self.build_preset(); },
            "paint_solid" => if let Some(v) = value.as_bool() { self.paint_solid = v; },
            "dye" => if let Some(v) = value.as_f64() { self.dye_amt = v.clamp(0.0, 1.0); },
            "view" => if let Some(s) = value.as_str() { self.view = s.to_string(); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.25, 2.0); },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "omega" => ParamValue::Float(self.omega),
            "buoyancy" => ParamValue::Float(self.buoyancy),
            "force" => ParamValue::Float(self.force),
            "barrier" => ParamValue::Bool(self.barrier),
            "paint_solid" => ParamValue::Bool(self.paint_solid),
            "dye" => ParamValue::Float(self.dye_amt),
            "view" => ParamValue::Str(self.view.clone()),
            "time_scale" => ParamValue::Float(self.time_scale),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        if PRESETS.iter().any(|p| p.id == preset_id) { self.preset = preset_id.to_string(); }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let (px, py) = (x.clamp(0.0, (self.width - 1) as f32), y.clamp(0.0, (self.height - 1) as f32));
        let fscale = self.force as f32;
        if (self.paint_solid || (buttons & 2) != 0) && matches!(kind, PointerKind::Down | PointerKind::Move) {
            if kind == PointerKind::Down { self.last_x = px; self.last_y = py; }
            self.paint_obstacle(px, py, if buttons & 2 != 0 { 0 } else { 1 });
            return;
        }
        match kind {
            PointerKind::Down => { self.dragging = true; self.last_x = px; self.last_y = py; self.splash(px, py, 0.0, 0.0, 0.35); }
            PointerKind::Move => if self.dragging || buttons != 0 {
                self.dragging = true;
                let (vx, vy) = (((px - self.last_x) / (self.width as f32 * 0.08)).clamp(-1.0, 1.0) * fscale, ((py - self.last_y) / (self.height as f32 * 0.08)).clamp(-1.0, 1.0) * fscale);
                self.splash(px, py, vx, vy, 0.25);
                self.last_x = px; self.last_y = py;
            },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => { self.brush = (self.brush + if buttons > 0 { -1.0 } else { 1.0 }).clamp(2.0, 20.0); }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let nu = (1.0 / self.omega - 0.5) / 3.0; let (max_s, mean_s, dye_sum, _) = self.field_stats();
        let re = if nu > 1e-4 { 0.1 * self.ny as f64 / nu } else { 0.0 };
        vec![
            ("Viscosity ν".into(), format!("{nu:.4}")), ("Max Speed".into(), format!("{max_s:.3}")),
            ("Mean Speed".into(), format!("{mean_s:.4}")), ("Reynolds Re".into(), format!("{re:.0}")),
            ("Total Dye".into(), format!("{dye_sum:.1}")), ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Mean Speed".into(), self.field_stats().1 as f64)) }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (nx, ny) = (self.nx, self.ny);
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        let view = self.view.as_str();
        for y in 0..ny { for x in 0..nx {
            let idx = y * nx + x;
            if self.solid[idx] != 0 { self.field[idx] = 0.0; continue; }
            let val = match view {
                "speed" => { let (_, ux, uy) = self.cell_u(idx); (ux * ux + uy * uy).sqrt() }
                "density" => { let (rho, _, _) = self.cell_u(idx); rho }
                "pressure" => { let (rho, _, _) = self.cell_u(idx); (rho - 1.0) / 3.0 }
                "dye" => self.dye[idx].max(0.0),
                _ => {
                    if x == 0 || y == 0 || x == nx - 1 || y == ny - 1 { 0.0 } else {
                        let (ur, ul) = (self.cell_u(idx + 1).2, self.cell_u(idx - 1).2);
                        let (ud, uu) = (self.cell_u(idx + nx).1, self.cell_u(idx - nx).1);
                        0.5 * ((ur - ul) - (ud - uu))
                    }
                }
            };
            let v = if val.is_finite() { val } else { 0.0 };
            self.field[idx] = v; lo = lo.min(v); hi = hi.max(v);
        } }
        if !lo.is_finite() || !hi.is_finite() { lo = 0.0; hi = 1.0; }
        match view {
            "curl" | "pressure" => { let m = lo.abs().max(hi.abs()).max(1e-3); lo = -m; hi = m; }
            "density" => { lo = (lo.min(1.0) - 0.05).max(0.5); hi = (hi.max(1.0) + 0.05).min(1.5); }
            _ => { lo = 0.0; hi = hi.max(0.05); }
        }
        write_field(&self.field, nx, ny, &mut self.rgba, colormap, lo, hi);
        let (w, h) = (width as usize, height as usize);
        if out.len() < w * h * 4 { return true; }
        for oy in 0..h { for ox in 0..w {
            let s = ((oy * ny / h) * nx + ox * nx / w) * 4;
            let d = (oy * w + ox) * 4;
            out[d..d + 4].copy_from_slice(&[self.rgba[s], self.rgba[s + 1], self.rgba[s + 2], 255]);
        } }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mass_is_conserved_with_closed_walls() {
        let mut sim = FluidSim::new(128, 128, 7); sim.apply_preset("swirl");
        let m0 = sim.total_mass();
        for _ in 0..20 { sim.step(1.0 / 60.0); }
        let drift = (sim.total_mass() - m0).abs() / m0.max(1e-9);
        assert!(drift < 0.02, "mass drift too large: {drift}");
    }

    #[test]
    fn velocities_finite_and_curl_nonzero() {
        let mut sim = FluidSim::new(128, 128, 11); sim.apply_preset("karman");
        for _ in 0..30 { sim.step(1.0 / 60.0); }
        let (max_s, mean_s, _, count) = sim.field_stats();
        assert!(max_s.is_finite() && mean_s.is_finite() && count > 0.0);
        assert!(max_s > 1e-4, "flow should be moving: {max_s}");
        let mut out = vec![0u8; 128 * 128 * 4]; assert!(sim.render_field(&mut out, 128, 128, "copper"));
        assert!(sim.field.iter().any(|v| v.abs() > 1e-5), "curl field should be non-zero");
    }

    #[test]
    fn render_field_writes_pixels() {
        let mut sim = FluidSim::new(128, 128, 3);
        for _ in 0..10 { sim.step(1.0 / 60.0); }
        let mut out = vec![0u8; 128 * 128 * 4]; assert!(sim.render_field(&mut out, 128, 128, "cyanotype"));
        assert!(out.chunks_exact(4).all(|p| p[3] == 255));
        let first = [out[0], out[1], out[2]]; assert!(out.chunks_exact(4).any(|p| p[0..3] != first[..]));
    }

    #[test]
    fn new_views_render_nonzero_and_finite() {
        let mut sim = FluidSim::new(128, 128, 13);
        sim.apply_preset("cavity");
        for _ in 0..25 { sim.step(1.0 / 60.0); }
        for view in ["density", "pressure", "speed", "dye"] {
            sim.set_param("view", ParamValue::Str(view.into()));
            let mut out = vec![0u8; 128 * 128 * 4];
            assert!(sim.render_field(&mut out, 128, 128, "copper"));
            assert!(sim.field.iter().all(|v| v.is_finite()), "view {view} produced non-finite field");
            assert!(sim.field.iter().any(|v| v.abs() > 1e-5), "view {view} should be non-zero");
        }
    }

    #[test]
    fn cavity_and_rayleigh_taylor_presets_evolve() {
        let mut cavity = FluidSim::new(128, 128, 17);
        cavity.apply_preset("cavity");
        for _ in 0..20 { cavity.step(1.0 / 60.0); }
        assert!(cavity.field_stats().0 > 1e-4, "cavity lid should drive flow");

        let mut rt = FluidSim::new(128, 128, 19);
        rt.apply_preset("rayleigh_taylor");
        let dye0: f32 = rt.dye.iter().sum();
        for _ in 0..20 { rt.step(1.0 / 60.0); }
        let (max_s, mean_s, _, _) = rt.field_stats();
        assert!(max_s.is_finite() && mean_s.is_finite() && max_s > 1e-4, "rayleigh-taylor should move");
        assert!((rt.dye.iter().sum::<f32>() - dye0).abs() / dye0.max(1.0) < 0.05);
    }

    #[test]
    fn obstacle_brush_paints_and_right_click_erases() {
        let mut sim = FluidSim::new(128, 128, 23);
        sim.set_param("paint_solid", ParamValue::Bool(true));
        let solids0 = sim.solid.iter().filter(|&&s| s != 0).count();
        sim.pointer(PointerKind::Down, 64.0, 64.0, 1);
        sim.pointer(PointerKind::Up, 64.0, 64.0, 0);
        let solids1 = sim.solid.iter().filter(|&&s| s != 0).count();
        assert!(solids1 > solids0, "left drag should paint solid cells");
        sim.pointer(PointerKind::Down, 64.0, 64.0, 2);
        sim.pointer(PointerKind::Up, 64.0, 64.0, 0);
        let solids2 = sim.solid.iter().filter(|&&s| s != 0).count();
        assert!(solids2 < solids1, "right click should erase solid cells");
    }
}
