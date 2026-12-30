use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};

const GW: usize = 128;
const GH: usize = 96;
const OMEGA: f32 = 1.85;

const PRESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "dipole", label: "Dipole" },
    SelectOption { value: "capacitor", label: "Capacitor" },
    SelectOption { value: "quadrupole", label: "Quadrupole" },
    SelectOption { value: "faraday_cage", label: "Faraday Cage" },
    SelectOption { value: "point_pair", label: "Point Charge Pair" },
];
const MODE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "potential", label: "Potential" },
    SelectOption { value: "field", label: "Field Magnitude" },
    SelectOption { value: "equipotential", label: "Equipotential Bands" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("preset", "Preset", "dipole", PRESET_OPTIONS),
    ParamSpec::range("charge_strength", "Charge Strength", 0.2, 5.0, 0.1, 1.5),
    ParamSpec::select("potential_mode", "Display Mode", "potential", MODE_OPTIONS),
    ParamSpec::range_unit("solver_iterations", "SOR Iterations/Step", 1.0, 120.0, 1.0, 20.0, "sweeps"),
    ParamSpec::toggle("show_vectors", "Field Vectors", true),
    ParamSpec::toggle("symmetry", "Mirror Symmetry", false),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "dipole", name: "Dipole" },
    PresetSpec { id: "capacitor", name: "Capacitor" },
    PresetSpec { id: "quadrupole", name: "Quadrupole" },
    PresetSpec { id: "faraday_cage", name: "Faraday Cage" },
    PresetSpec { id: "point_pair", name: "Point Charge Pair" },
];

#[derive(Clone, Copy)]
struct Charge {
    x: f32,
    y: f32,
    q: f32,
}

pub struct ElectrostaticSim {
    width: u32,
    height: u32,
    seed: u64,
    phi: Vec<f32>,
    rho: Vec<f32>,
    fixed: Vec<f32>,
    charges: Vec<Charge>,
    preset: String,
    charge_strength: f64,
    field_mode: String,
    solver_iterations: i64,
    show_vectors: bool,
    symmetry: bool,
    drag_idx: Option<usize>,
    residual: f64,
    energy: f64,
    max_potential: f64,
    steps: u64,
    scratch: Vec<f32>,
}

impl ElectrostaticSim {
    pub const META: SimMeta = SimMeta {
        id: "electrostatic",
        name: "2D Electrostatics",
        category: "Electromagnetism",
        description: "2D Poisson/Laplace solver with SOR relaxation. Place or drag charges with left-click, right-click toggles grounded conductor cells. Explore dipoles, capacitors, quadrupoles, and Faraday cages.",
        equation: "∇²φ = -ρ/ε₀,  E = -∇φ,  U = ½∫|E|² dA",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "coolwarm",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let n = GW * GH;
        let mut sim = Self {
            width: width.max(64),
            height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed },
            phi: vec![0.0; n],
            rho: vec![0.0; n],
            fixed: vec![f32::NAN; n],
            charges: Vec::new(),
            preset: "dipole".into(),
            charge_strength: 1.5,
            field_mode: "potential".into(),
            solver_iterations: 20,
            show_vectors: true,
            symmetry: false,
            drag_idx: None,
            residual: 0.0,
            energy: 0.0,
            max_potential: 0.0,
            steps: 0,
            scratch: vec![0.0; n],
        };
        sim.reset();
        sim
    }

    fn idx(x: usize, y: usize) -> usize {
        y * GW + x
    }

    fn deposit(&mut self) {
        self.rho.fill(0.0);
        let mut qs: Vec<Charge> = self.charges.clone();
        if self.symmetry {
            let mirror: Vec<Charge> = self
                .charges
                .iter()
                .map(|c| Charge { x: (GW as f32 - 1.0) - c.x, y: c.y, q: c.q })
                .collect();
            qs.extend(mirror);
        }
        let scale = self.charge_strength as f32 * 8.0;
        for c in qs {
            let x = c.x.clamp(1.0, GW as f32 - 2.0);
            let y = c.y.clamp(1.0, GH as f32 - 2.0);
            let x0 = x.floor() as usize;
            let y0 = y.floor() as usize;
            let fx = x - x0 as f32;
            let fy = y - y0 as f32;
            for (dy, wy) in [(0usize, 1.0 - fy), (1, fy)] {
                for (dx, wx) in [(0usize, 1.0 - fx), (1, fx)] {
                    let i = Self::idx(x0 + dx, y0 + dy);
                    if self.fixed[i].is_nan() {
                        self.rho[i] += c.q * scale * wx * wy;
                    }
                }
            }
        }
    }

    fn set_conductor_rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, v: f32) {
        for y in y0..=y1.min(GH - 1) {
            for x in x0..=x1.min(GW - 1) {
                let i = Self::idx(x, y);
                self.fixed[i] = v;
                self.phi[i] = v;
            }
        }
    }

    fn rebuild_preset(&mut self) {
        let (cx, cy) = ((GW as f32 - 1.0) * 0.5, (GH as f32 - 1.0) * 0.5);
        let q = 1.0f32;
        self.charges.clear();
        self.fixed.fill(f32::NAN);
        self.phi.fill(0.0);
        match self.preset.as_str() {
            "capacitor" => {
                let v = 0.6;
                let xl = (GW / 3) as usize;
                let xr = (GW * 2 / 3) as usize;
                let y0 = GH / 5;
                let y1 = GH * 4 / 5;
                self.set_conductor_rect(xl - 1, y0, xl + 1, y1, v);
                self.set_conductor_rect(xr - 1, y0, xr + 1, y1, -v);
            }
            "quadrupole" => {
                let d = 14.0;
                for (sx, sy, sign) in [(-1.0, -1.0, 1.0), (1.0, -1.0, -1.0), (-1.0, 1.0, -1.0), (1.0, 1.0, 1.0)] {
                    self.charges.push(Charge { x: cx + sx * d, y: cy + sy * d, q: q * sign });
                }
            }
            "faraday_cage" => {
                let x0 = (GW / 2 - 24) as usize;
                let x1 = (GW / 2 + 24) as usize;
                let y0 = (GH / 2 - 22) as usize;
                let y1 = (GH / 2 + 22) as usize;
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        if x <= x0 + 1 || x >= x1 - 1 || y <= y0 + 1 || y >= y1 - 1 {
                            self.set_conductor_rect(x, y, x, y, 0.0);
                        }
                    }
                }
                self.charges.push(Charge { x: cx, y: cy, q: q });
            }
            "point_pair" => {
                self.charges.push(Charge { x: cx - 16.0, y: cy, q: q });
                self.charges.push(Charge { x: cx + 16.0, y: cy, q: q });
            }
            _ => {
                let d = 20.0;
                self.charges.push(Charge { x: cx - d, y: cy, q: q });
                self.charges.push(Charge { x: cx + d, y: cy, q: -q });
            }
        }
        self.deposit();
    }

    fn relax_sweeps(&mut self, sweeps: usize) {
        let mut last_delta = 0.0f32;
        for _ in 0..sweeps {
            let mut max_delta = 0.0f32;
            for y in 1..(GH - 1) {
                let row = y * GW;
                for x in 1..(GW - 1) {
                    let i = row + x;
                    if !self.fixed[i].is_nan() {
                        continue;
                    }
                    let avg = 0.25
                        * (self.phi[i - 1] + self.phi[i + 1] + self.phi[i - GW] + self.phi[i + GW] + self.rho[i]);
                    let d = OMEGA * (avg - self.phi[i]);
                    self.phi[i] += d;
                    let ad = d.abs();
                    if ad > max_delta {
                        max_delta = ad;
                    }
                }
            }
            last_delta = max_delta;
        }
        self.residual = last_delta as f64;
    }

    fn update_diagnostics(&mut self) {
        let mut energy = 0.0f64;
        let mut max_pot = 0.0f64;
        for y in 1..(GH - 1) {
            for x in 1..(GW - 1) {
                let i = Self::idx(x, y);
                let p = self.phi[i] as f64;
                if p.abs() > max_pot {
                    max_pot = p.abs();
                }
                if self.fixed[i].is_nan() {
                    let ex = (self.phi[i + 1] - self.phi[i - 1]) as f64 * 0.5;
                    let ey = (self.phi[i + GW] - self.phi[i - GW]) as f64 * 0.5;
                    energy += 0.5 * (ex * ex + ey * ey);
                }
            }
        }
        self.energy = energy;
        self.max_potential = max_pot;
    }
}

impl Simulation for ElectrostaticSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        self.steps = 0;
        self.residual = 0.0;
        self.drag_idx = None;
        self.rebuild_preset();
        self.relax_sweeps(30);
        self.update_diagnostics();
    }

    fn step(&mut self, _dt: f32) {
        let sweeps = self.solver_iterations.clamp(1, 200) as usize;
        self.relax_sweeps(sweeps);
        self.update_diagnostics();
        self.steps += 1;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => {
                if let Some(s) = value.as_str() {
                    self.apply_preset(s);
                }
            }
            "charge_strength" => {
                if let Some(v) = value.as_f64() {
                    self.charge_strength = v.clamp(0.2, 5.0);
                    self.deposit();
                }
            }
            "potential_mode" => {
                if let Some(s) = value.as_str() {
                    self.field_mode = s.to_string();
                }
            }
            "solver_iterations" => {
                if let Some(v) = value.as_i64() {
                    self.solver_iterations = v.clamp(1, 120);
                }
            }
            "show_vectors" => {
                if let Some(v) = value.as_bool() {
                    self.show_vectors = v;
                }
            }
            "symmetry" => {
                if let Some(v) = value.as_bool() {
                    self.symmetry = v;
                    self.deposit();
                }
            }
            "seed" => {
                if let Some(v) = value.as_i64() {
                    self.seed = v.max(0) as u64;
                }
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "charge_strength" => ParamValue::Float(self.charge_strength),
            "potential_mode" => ParamValue::Str(self.field_mode.clone()),
            "solver_iterations" => ParamValue::Int(self.solver_iterations),
            "show_vectors" => ParamValue::Bool(self.show_vectors),
            "symmetry" => ParamValue::Bool(self.symmetry),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        if PRESETS.iter().any(|p| p.id == preset_id) {
            self.preset = preset_id.to_string();
        } else {
            self.preset = "dipole".into();
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let gx = (x / self.width as f32 * GW as f32).clamp(1.0, GW as f32 - 2.0);
        let gy = (y / self.height as f32 * GH as f32).clamp(1.0, GH as f32 - 2.0);
        match kind {
            PointerKind::Down => {
                if buttons & 2 != 0 {
                    let ix = gx.round() as usize;
                    let iy = gy.round() as usize;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let cx = (ix + dx).min(GW - 2);
                            let cy = (iy + dy).min(GH - 2);
                            let i = Self::idx(cx, cy);
                            self.fixed[i] = if self.fixed[i].is_nan() { 0.0 } else { f32::NAN };
                            if self.fixed[i].is_nan() {
                                self.phi[i] = 0.0;
                            }
                        }
                    }
                    self.deposit();
                } else {
                    let mut best: Option<(usize, f32)> = None;
                    for (i, c) in self.charges.iter().enumerate() {
                        let d = (c.x - gx).powi(2) + (c.y - gy).powi(2);
                        if d < 36.0 && best.map_or(true, |(_, bd)| d < bd) {
                            best = Some((i, d));
                        }
                    }
                    if let Some((i, _)) = best {
                        self.drag_idx = Some(i);
                    } else {
                        let q = if buttons & 4 != 0 { -1.0 } else { 1.0 };
                        self.charges.push(Charge { x: gx, y: gy, q });
                        self.drag_idx = Some(self.charges.len() - 1);
                        self.deposit();
                    }
                }
            }
            PointerKind::Move => {
                if let Some(i) = self.drag_idx {
                    if let Some(c) = self.charges.get_mut(i) {
                        c.x = gx;
                        c.y = gy;
                        self.deposit();
                    }
                }
            }
            PointerKind::Up => {
                self.drag_idx = None;
            }
            PointerKind::Wheel => {}
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Total Field Energy".into(), format!("{:.4}", self.energy)),
            ("Max |Potential|".into(), format!("{:.3}", self.max_potential)),
            ("Charge Count".into(), format!("{}", self.charges.len())),
            ("Solver Residual".into(), format!("{:.2e}", self.residual)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Field Energy".into(), self.energy))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 || out.len() < w * h * 4 {
            return false;
        }
        let vmax = (self.max_potential as f32).max(0.1);
        let mut emax = 0.0f32;
        let n = GW * GH;
        match self.field_mode.as_str() {
            "field" => {
                for y in 1..(GH - 1) {
                    for x in 1..(GW - 1) {
                        let i = Self::idx(x, y);
                        let ex = (self.phi[i + 1] - self.phi[i - 1]) * 0.5;
                        let ey = (self.phi[i + GW] - self.phi[i - GW]) * 0.5;
                        let mag = (ex * ex + ey * ey).sqrt();
                        self.scratch[i] = mag;
                        if mag > emax {
                            emax = mag;
                        }
                    }
                }
                let emax = emax.max(1e-4);
                write_field(&self.scratch, GW, GH, out, colormap, 0.0, emax);
            }
            "equipotential" => {
                let band = (vmax / 8.0).max(1e-3);
                for i in 0..n {
                    self.scratch[i] = (self.phi[i] / band).round();
                }
                write_field(&self.scratch, GW, GH, out, colormap, -8.0, 8.0);
            }
            _ => {
                write_field(&self.phi, GW, GH, out, colormap, -vmax, vmax);
            }
        }
        // Resample grid-sized image to output resolution if needed.
        if w != GW || h != GH {
            let mut tmp = vec![0u8; GW * GH * 4];
            tmp.copy_from_slice(&out[..GW * GH * 4]);
            for y in 0..h {
                let sy = (y * GH / h).min(GH - 1);
                for x in 0..w {
                    let sx = (x * GW / w).min(GW - 1);
                    let s = (sy * GW + sx) * 4;
                    let d = (y * w + x) * 4;
                    out[d..d + 4].copy_from_slice(&tmp[s..s + 4]);
                }
            }
        }
        // Mark conductor cells.
        for y in 0..GH {
            for x in 0..GW {
                let i = Self::idx(x, y);
                if !self.fixed[i].is_nan() {
                    let px = (x * w / GW).min(w - 1);
                    let py = (y * h / GH).min(h - 1);
                    let o = (py * w + px) * 4;
                    let v = if self.fixed[i] > 0.0 { 235u8 } else { 45u8 };
                    out[o] = v;
                    out[o + 1] = v;
                    out[o + 2] = v;
                    out[o + 3] = 255;
                }
            }
        }
        if self.show_vectors {
            let step = 8usize;
            for y in (step / 2..GH - 1).step_by(step) {
                for x in (step / 2..GW - 1).step_by(step) {
                    let i = Self::idx(x, y);
                    if !self.fixed[i].is_nan() {
                        continue;
                    }
                    let ex = -(self.phi[i + 1] - self.phi[i - 1]) * 0.5;
                    let ey = -(self.phi[i + GW] - self.phi[i - GW]) * 0.5;
                    let mag = (ex * ex + ey * ey).sqrt();
                    if mag < 1e-4 {
                        continue;
                    }
                    let scale = 3.5 / mag.max(1e-3);
                    let (ux, uy) = (ex * scale, ey * scale);
                    let x0 = (x * w / GW) as f32;
                    let y0 = (y * h / GH) as f32;
                    let x1 = x0 + ux * w as f32 / GW as f32 * 2.0;
                    let y1 = y0 + uy * h as f32 / GH as f32 * 2.0;
                    let seg = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt().ceil().max(1.0) as usize;
                    for k in 0..=seg.min(10) {
                        let t = k as f32 / seg.min(10) as f32;
                        let px = (x0 + (x1 - x0) * t).round() as isize;
                        let py = (y0 + (y1 - y0) * t).round() as isize;
                        if px >= 0 && px < w as isize && py >= 0 && py < h as isize {
                            let o = (py as usize * w + px as usize) * 4;
                            out[o] = 255;
                            out[o + 1] = 245;
                            out[o + 2] = 180;
                            out[o + 3] = 255;
                        }
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn potential_satisfies_laplace_in_charge_free_region() {
        let mut sim = ElectrostaticSim::new(256, 192, 1);
        sim.apply_preset("point_pair");
        for _ in 0..40 {
            sim.step(1.0 / 60.0);
        }
        let x = 32usize;
        let y = 48usize;
        let i = ElectrostaticSim::idx(x, y);
        let lap = sim.phi[i - 1] + sim.phi[i + 1] + sim.phi[i - GW] + sim.phi[i + GW] - 4.0 * sim.phi[i];
        assert!(lap.abs() < 1e-3, "Laplace residual too large: {lap}");
    }

    #[test]
    fn dipole_has_antisymmetric_potential() {
        let mut sim = ElectrostaticSim::new(256, 192, 2);
        sim.apply_preset("dipole");
        for _ in 0..40 {
            sim.step(1.0 / 60.0);
        }
        let cy = GH / 2;
        for dx in [20usize, 30, 40, 50] {
            let a = sim.phi[ElectrostaticSim::idx(GW / 2 - dx, cy)];
            let b = sim.phi[ElectrostaticSim::idx(GW / 2 + dx, cy)];
            let scale = a.abs().max(b.abs()).max(1.0);
            assert!((a + b).abs() < 0.15 * scale, "dipole asymmetry at dx={dx}: {a} vs {b}");
        }
    }

    #[test]
    fn solver_residual_and_energy_converge() {
        let mut sim = ElectrostaticSim::new(200, 150, 3);
        sim.set_param("solver_iterations", ParamValue::Int(40));
        sim.apply_preset("quadrupole");
        let r0 = sim.residual;
        for _ in 0..10 {
            sim.step(1.0 / 60.0);
        }
        let r1 = sim.residual;
        assert!(r1 < r0, "residual should decrease: {r0} -> {r1}");
        let e1 = sim.energy;
        for _ in 0..10 {
            sim.step(1.0 / 60.0);
        }
        assert!(sim.energy.is_finite() && sim.energy > 0.0);
        assert!((sim.energy - e1).abs() / e1.max(1e-9) < 0.1, "energy should converge");
    }

    #[test]
    fn presets_pointer_and_render_work() {
        let mut sim = ElectrostaticSim::new(160, 120, 7);
        for preset in ["dipole", "capacitor", "quadrupole", "faraday_cage", "point_pair"] {
            sim.apply_preset(preset);
            for _ in 0..5 {
                sim.step(1.0 / 60.0);
            }
            assert!(sim.primary_metric().is_some());
            assert!(sim.metrics().len() >= 5);
        }
        let before = sim.charges.len();
        sim.pointer(PointerKind::Down, 40.0, 40.0, 1);
        sim.pointer(PointerKind::Move, 50.0, 45.0, 1);
        sim.pointer(PointerKind::Up, 50.0, 45.0, 0);
        assert_eq!(sim.charges.len(), before + 1);
        sim.pointer(PointerKind::Down, 80.0, 60.0, 2);
        assert!(sim.fixed.iter().any(|v| !v.is_nan()));
        for mode in ["potential", "field", "equipotential"] {
            sim.set_param("potential_mode", ParamValue::Str(mode.into()));
            let mut buf = vec![0u8; 160 * 120 * 4];
            assert!(sim.render_field(&mut buf, 160, 120, "coolwarm"));
            assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
            assert!(buf.chunks_exact(4).any(|px| px[0] != buf[0] || px[1] != buf[1]));
        }
    }
}
