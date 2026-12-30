use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
const TAU: f64 = std::f64::consts::TAU;
const GR_BINS: usize = 48;
const FMAX: f64 = 450.0;
const THERM_OPTS: &[SelectOption] = &[
    SelectOption { value: "berendsen", label: "Berendsen" },
    SelectOption { value: "langevin", label: "Langevin" },
    SelectOption { value: "none", label: "None" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("particle_count", "Particles", 16.0, 400.0, 1.0, 140.0),
    ParamSpec::range_unit("temperature", "Temperature", 0.02, 4.0, 0.02, 0.9, "T"),
    ParamSpec::range("density", "Density", 0.03, 1.2, 0.01, 0.72),
    ParamSpec::select("thermostat", "Thermostat", "berendsen", THERM_OPTS),
    ParamSpec::range_unit("cutoff", "Cutoff", 1.8, 4.0, 0.1, 2.5, "sigma"),
    ParamSpec::range("dt", "Timestep", 0.001, 0.015, 0.0005, 0.004),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.5),
    ParamSpec::toggle("show_gr", "Show g(r)", true),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "gas", name: "Gas" }, PresetSpec { id: "liquid", name: "Liquid" },
    PresetSpec { id: "crystal", name: "Crystal" }, PresetSpec { id: "coexistence", name: "Coexistence" },
    PresetSpec { id: "cluster_collapse", name: "Cluster Collapse" },
];
pub struct MolecularDynamicsSim {
    w: u32, h: u32, n: usize, l: f64, inv_l: f64,
    pos: Vec<[f64; 2]>, vel: Vec<[f64; 2]>, force: Vec<[f64; 2]>,
    temp: f64, density: f64, thermostat: String, cutoff: f64, dt: f64, time_scale: f64,
    show_gr: bool, seed: u64, layout: u8, accum: f64, steps: u64,
    pe: f64, ke: f64, t_inst: f64, pressure: f64, rng: u64, dragged: Option<usize>,
    gr: Vec<f32>, gr_max: f32,
}
impl MolecularDynamicsSim {
    pub const META: SimMeta = SimMeta {
        id: "molecular_dynamics", name: "Lennard-Jones Molecular Dynamics", category: "Statistical",
        description: "2D Lennard-Jones fluid with velocity Verlet, thermostat, and radial distribution g(r).",
        equation: "U(r)=4*eps*((sigma/r)^12-(sigma/r)^6), F=24*eps*(2*(sigma/r)^12-(sigma/r)^6)/r^2*dr",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            w: width.max(64), h: height.max(64), n: 140, l: 1.0, inv_l: 1.0,
            pos: Vec::new(), vel: Vec::new(), force: Vec::new(),
            temp: 0.9, density: 0.72, thermostat: "berendsen".into(), cutoff: 2.5,
            dt: 0.004, time_scale: 1.5, show_gr: true, seed: seed.max(1), layout: 0,
            accum: 0.0, steps: 0, pe: 0.0, ke: 0.0, t_inst: 0.9, pressure: 0.0,
            rng: seed.max(1), dragged: None, gr: vec![0.0; GR_BINS], gr_max: 1.0,
        };
        s.reset(); s
    }
    #[inline] fn rand_f64(&mut self) -> f64 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 7; self.rng ^= self.rng << 17;
        (self.rng >> 11) as f64 * (1.0 / 9007199254740992.0)
    }
    fn rand_gauss(&mut self) -> f64 {
        let (u1, u2) = (self.rand_f64().max(1e-12), self.rand_f64());
        (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }
    fn compute_forces(&mut self) -> (f64, f64) {
        let n = self.n;
        for f in &mut self.force { *f = [0.0, 0.0]; }
        let rc2 = self.cutoff.max(1.2).powi(2);
        let sr6c = 1.0 / (rc2 * rc2 * rc2);
        let u_cut = 4.0 * (sr6c * sr6c - sr6c);
        let (inv_l, mut pe, mut virial) = (self.inv_l, 0.0, 0.0);
        for i in 0..n {
            let (xi, yi) = (self.pos[i][0], self.pos[i][1]);
            for j in (i + 1)..n {
                let mut dx = xi - self.pos[j][0]; let mut dy = yi - self.pos[j][1];
                dx -= self.l * (dx * inv_l).round(); dy -= self.l * (dy * inv_l).round();
                let r2 = dx * dx + dy * dy;
                if r2 >= rc2 || r2 < 1e-12 { continue; }
                let inv_r2 = 1.0 / r2.max(0.36);
                let sr6 = inv_r2 * inv_r2 * inv_r2; let sr12 = sr6 * sr6;
                pe += 4.0 * (sr12 - sr6) - u_cut;
                let f_or = 24.0 * (2.0 * sr12 - sr6) * inv_r2;
                let (mut fx, mut fy) = (f_or * dx, f_or * dy);
                let f2 = fx * fx + fy * fy;
                if f2 > FMAX * FMAX { let s = FMAX / f2.sqrt(); fx *= s; fy *= s; }
                self.force[i][0] += fx; self.force[i][1] += fy;
                self.force[j][0] -= fx; self.force[j][1] -= fy;
                virial += fx * dx + fy * dy;
            }
        }
        (pe, virial)
    }
    fn step_verlet(&mut self, h: f64) {
        let n = self.n;
        for i in 0..n {
            self.vel[i][0] += 0.5 * h * self.force[i][0]; self.vel[i][1] += 0.5 * h * self.force[i][1];
            self.pos[i][0] = (self.pos[i][0] + h * self.vel[i][0]).rem_euclid(self.l);
            self.pos[i][1] = (self.pos[i][1] + h * self.vel[i][1]).rem_euclid(self.l);
        }
        let (pe, virial) = self.compute_forces();
        let mut ke = 0.0;
        for i in 0..n {
            self.vel[i][0] += 0.5 * h * self.force[i][0]; self.vel[i][1] += 0.5 * h * self.force[i][1];
            let v2 = self.vel[i][0].powi(2) + self.vel[i][1].powi(2);
            if !v2.is_finite() || v2 > 4e4 { let c = 200.0 / v2.max(1.0).sqrt(); self.vel[i][0] *= c; self.vel[i][1] *= c; }
            ke += 0.5 * (self.vel[i][0].powi(2) + self.vel[i][1].powi(2));
        }
        self.apply_thermostat(h, (ke / n as f64).max(0.0));
        let ke2: f64 = self.vel.iter().map(|v| 0.5 * (v[0] * v[0] + v[1] * v[1])).sum();
        self.ke = ke2; self.t_inst = ke2 / n as f64; self.pe = pe;
        self.pressure = (2.0 * ke2 + virial) / (2.0 * self.l * self.l);
        self.steps += 1; self.update_gr();
    }
    fn apply_thermostat(&mut self, h: f64, t_inst: f64) {
        match self.thermostat.as_str() {
            "none" => {}
            "langevin" => {
                let c1 = (-2.5 * h).exp();
                let c2 = ((1.0 - c1 * c1).max(0.0) * self.temp).sqrt();
                let mut gs = Vec::with_capacity(self.vel.len() * 2);
                for _ in 0..self.vel.len() * 2 { gs.push(self.rand_gauss()); }
                for (i, v) in self.vel.iter_mut().enumerate() {
                    v[0] = v[0] * c1 + c2 * gs[2 * i];
                    v[1] = v[1] * c1 + c2 * gs[2 * i + 1];
                }
            }
            _ => {
                let ratio = if t_inst > 1e-8 { self.temp / t_inst } else { 1.0 };
                let lam = (1.0 + (h / 0.18) * (ratio - 1.0)).max(0.05).sqrt().clamp(0.7, 1.3);
                for v in &mut self.vel { v[0] *= lam; v[1] *= lam; }
            }
        }
    }
    fn update_gr(&mut self) {
        if !self.show_gr { return; }
        let n = self.n;
        let rmax = self.cutoff.max(1.5).min(self.l * 0.5);
        let dr = rmax / GR_BINS as f64;
        if dr <= 0.0 { return; }
        for b in &mut self.gr { *b = 0.0; }
        let inv_l = self.inv_l;
        for i in 0..n {
            for j in (i + 1)..n {
                let mut dx = self.pos[i][0] - self.pos[j][0]; let mut dy = self.pos[i][1] - self.pos[j][1];
                dx -= self.l * (dx * inv_l).round(); dy -= self.l * (dy * inv_l).round();
                let r = (dx * dx + dy * dy).sqrt();
                if r < rmax { let b = (r / dr) as usize; if b < GR_BINS { self.gr[b] += 2.0; } }
            }
        }
        let rho = n as f64 / (self.l * self.l);
        let norm = if rho > 0.0 { 1.0 / (n as f64 * rho * TAU * dr) } else { 0.0 };
        let mut gmax = 1.0f32;
        for (bi, val) in self.gr.iter_mut().enumerate() {
            let rmid = (bi as f64 + 0.5) * dr;
            let ideal = TAU * rmid * dr * norm;
            *val = if ideal > 0.0 { (0.5 * (*val as f64) / ideal) as f32 } else { 0.0 };
            gmax = gmax.max(*val);
        }
        self.gr_max = gmax;
    }
    fn box_rect(&self, w: u32, h: u32) -> (f64, f64, f64) {
        let size = (w.min(h) as f64 - 36.0).max(20.0);
        ((w as f64 - size) * 0.5, (h as f64 - size) * 0.5, size / self.l.max(1e-6))
    }
    fn rescale_vel(&mut self, target_t: f64) {
        let (mut mx, mut my) = (0.0, 0.0);
        for v in &self.vel { mx += v[0]; my += v[1]; }
        if self.n > 0 { mx /= self.n as f64; my /= self.n as f64; }
        for v in &mut self.vel { v[0] -= mx; v[1] -= my; }
        let s2: f64 = self.vel.iter().map(|v| v[0] * v[0] + v[1] * v[1]).sum();
        let t = target_t.max(0.0);
        if s2 > 1e-12 {
            let sc = (2.0 * self.n as f64 * t / s2).sqrt();
            for v in &mut self.vel { v[0] *= sc; v[1] *= sc; }
        } else {
            let mut vals = Vec::with_capacity(self.vel.len());
            for _ in 0..self.vel.len() {
                let a = (self.rand_f64() - 0.5) * 2.0 * t.sqrt();
                let b = (self.rand_f64() - 0.5) * 2.0 * t.sqrt();
                vals.push([a, b]);
            }
            for (v, nv) in self.vel.iter_mut().zip(vals) { *v = nv; }
        }
    }
}
impl Simulation for MolecularDynamicsSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.w = width.max(64); self.h = height.max(64); }
    fn reset(&mut self) {
        self.l = (self.n as f64 / self.density).sqrt().max(3.0); self.inv_l = 1.0 / self.l;
        self.rng = self.seed.max(1).wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let (n, l) = (self.n, self.l);
        self.pos = vec![[0.0; 2]; n]; self.vel = vec![[0.0; 2]; n]; self.force = vec![[0.0; 2]; n];
        self.accum = 0.0; self.steps = 0; self.dragged = None;
        if self.layout == 1 {
            let a = (2.0 / (3.0_f64.sqrt() * self.density.max(0.05))).sqrt().min(l / 4.0);
            let (rows, cols) = ((l / (a * 0.8660254)).ceil().max(1.0) as usize, (l / a).ceil().max(1.0) as usize);
            let mut idx = 0;
            'outer: for r in 0..rows {
                for c in 0..cols {
                    if idx >= n { break 'outer; }
                    let x = (c as f64 + 0.5 + if r % 2 == 1 { 0.5 } else { 0.0 }) * a;
                    let y = (r as f64 + 0.5) * a * 0.8660254;
                    self.pos[idx] = [x.rem_euclid(l), y.rem_euclid(l)]; idx += 1;
                }
            }
            for i in idx..n { self.pos[i] = [self.rand_f64() * l, self.rand_f64() * l]; }
        } else if self.layout == 3 {
            let r0 = ((n as f64 * 0.75 / std::f64::consts::PI).sqrt()).min(l * 0.28).max(0.5);
            for i in 0..n {
                let rr = r0 * ((i as f64 + 0.5) / n as f64).sqrt();
                let th = i as f64 * 2.399963229728653;
                self.pos[i] = [(l * 0.5 + rr * th.cos()).rem_euclid(l), (l * 0.5 + rr * th.sin()).rem_euclid(l)];
            }
        } else {
            let half = n / 2;
            let nx = (half as f64).sqrt().ceil().max(1.0) as usize;
            let xw = if self.layout == 2 { l * 0.5 } else { l };
            let (cw, ch) = (xw / nx as f64, l / nx as f64);
            let mut cells: Vec<(usize, usize)> = (0..nx).flat_map(|r| (0..nx).map(move |c| (c, r))).collect();
            for i in (1..cells.len()).rev() {
                let j = (self.rand_f64() * (i + 1) as f64) as usize % (i + 1);
                cells.swap(i, j);
            }
            for i in 0..n {
                if self.layout == 2 && i >= half {
                    self.pos[i] = [(l * 0.5 + self.rand_f64() * l * 0.5).min(l - 1e-3), self.rand_f64() * l];
                } else {
                    let (c, r) = cells[i % cells.len()];
                    let jx = (self.rand_f64() - 0.5) * 0.6 * cw; let jy = (self.rand_f64() - 0.5) * 0.6 * ch;
                    self.pos[i] = [((c as f64 + 0.5) * cw + jx).rem_euclid(l), ((r as f64 + 0.5) * ch + jy).rem_euclid(l)];
                }
            }
        }
        self.rescale_vel(self.temp);
        let (pe, virial) = self.compute_forces();
        self.pe = pe;
        let ke: f64 = self.vel.iter().map(|v| 0.5 * (v[0] * v[0] + v[1] * v[1])).sum();
        self.ke = ke; self.t_inst = ke / n as f64;
        self.pressure = (2.0 * ke + virial) / (2.0 * l * l);
        self.update_gr();
    }
    fn step(&mut self, dt: f32) {
        let d = dt as f64;
        if !d.is_finite() || d <= 0.0 { return; }
        self.accum += d * self.time_scale;
        let h = self.dt.max(0.0005);
        let mut nsub = 0;
        while self.accum >= h && nsub < 12 { self.accum -= h; self.step_verlet(h); nsub += 1; }
        if self.accum > h * 12.0 { self.accum = 0.0; }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "particle_count" => if let Some(v) = value.as_i64() { let n = v.clamp(16, 400) as usize; if n != self.n { self.n = n; self.reset(); } },
            "temperature" => if let Some(v) = value.as_f64() { self.temp = v.clamp(0.0, 8.0); },
            "density" => if let Some(v) = value.as_f64() { let d = v.clamp(0.02, 1.4); if (d - self.density).abs() > 1e-6 { self.density = d; self.reset(); } },
            "thermostat" => {
                if let Some(s) = value.as_str() { self.thermostat = s.to_string(); }
                else if let Some(b) = value.as_bool() { self.thermostat = if b { "berendsen".into() } else { "none".into() }; }
            }
            "cutoff" => if let Some(v) = value.as_f64() { self.cutoff = v.clamp(1.2, 5.0); },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.0005, 0.02); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.05, 8.0); },
            "show_gr" => {
                if let Some(b) = value.as_bool() { self.show_gr = b; }
                else if let Some(v) = value.as_f64() { self.show_gr = v > 0.5; }
            }
            "seed" => if let Some(v) = value.as_i64() { let s = v.max(1) as u64; if s != self.seed { self.seed = s; self.reset(); } },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "particle_count" => ParamValue::Int(self.n as i64),
            "temperature" => ParamValue::Float(self.temp),
            "density" => ParamValue::Float(self.density),
            "thermostat" => ParamValue::Str(self.thermostat.clone()),
            "cutoff" => ParamValue::Float(self.cutoff),
            "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale),
            "show_gr" => ParamValue::Bool(self.show_gr),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.thermostat = "berendsen".into();
        match preset_id {
            "gas" => { self.density = 0.08; self.temp = 1.8; self.layout = 0; self.reset(); }
            "liquid" => { self.density = 0.72; self.temp = 0.9; self.layout = 0; self.reset(); }
            "crystal" => { self.density = 0.85; self.temp = 0.15; self.layout = 1; self.reset(); }
            "coexistence" => { self.density = 0.45; self.temp = 0.75; self.layout = 2; self.reset(); }
            "cluster_collapse" => { self.density = 0.12; self.temp = 0.25; self.layout = 3; self.reset(); }
            _ => {}
        }
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let (ox, oy, scale) = self.box_rect(self.w, self.h);
        let (wx, wy) = ((x as f64 - ox) / scale, (y as f64 - oy) / scale);
        match kind {
            PointerKind::Up => { self.dragged = None; }
            PointerKind::Down => {
                let (mut best, mut best_d) = (None, 2.2 * 2.2);
                for (i, p) in self.pos.iter().enumerate() {
                    let mut dx = p[0] - wx; let mut dy = p[1] - wy;
                    dx -= self.l * (dx * self.inv_l).round(); dy -= self.l * (dy * self.inv_l).round();
                    let d2 = dx * dx + dy * dy;
                    if d2 < best_d { best_d = d2; best = Some(i); }
                }
                if buttons & 2 != 0 || best.is_none() {
                    let rad = 4.0;
                    for i in 0..self.n {
                        let mut dx = self.pos[i][0] - wx; let mut dy = self.pos[i][1] - wy;
                        dx -= self.l * (dx * self.inv_l).round(); dy -= self.l * (dy * self.inv_l).round();
                        let d = (dx * dx + dy * dy).sqrt();
                        if d < rad && d > 1e-4 { let imp = 5.0 * (1.0 - d / rad) / d; self.vel[i][0] += dx * imp; self.vel[i][1] += dy * imp; }
                    }
                    self.dragged = None;
                } else { self.dragged = best; }
            }
            PointerKind::Move => {
                if buttons & 1 == 0 { self.dragged = None; return; }
                if let Some(i) = self.dragged {
                    if i >= self.n { self.dragged = None; return; }
                    let mut dx = wx - self.pos[i][0]; let mut dy = wy - self.pos[i][1];
                    dx -= self.l * (dx * self.inv_l).round(); dy -= self.l * (dy * self.inv_l).round();
                    let (vx, vy) = (dx * 12.0, dy * 12.0);
                    let s = (vx * vx + vy * vy).sqrt();
                    let cap = if s > 14.0 { 14.0 / s } else { 1.0 };
                    self.vel[i][0] = vx * cap; self.vel[i][1] = vy * cap;
                    self.pos[i][0] = wx.rem_euclid(self.l); self.pos[i][1] = wy.rem_euclid(self.l);
                }
            }
            PointerKind::Wheel => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Temperature".into(), format!("{:.3}", self.t_inst)),
            ("Potential Energy".into(), format!("{:.2}", self.pe)),
            ("Kinetic Energy".into(), format!("{:.2}", self.ke)),
            ("Total Energy".into(), format!("{:.2}", self.pe + self.ke)),
            ("Pressure".into(), format!("{:.3}", self.pressure)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Temperature".into(), self.t_inst)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        self.w = width.max(64); self.h = height.max(64);
        let (ox, oy, scale) = self.box_rect(self.w, self.h);
        let bp = self.l * scale; let border = [0.32, 0.42, 0.5];
        dl.line(ox as f32, oy as f32, (ox + bp) as f32, oy as f32, border, 0.9);
        dl.line((ox + bp) as f32, oy as f32, (ox + bp) as f32, (oy + bp) as f32, border, 0.9);
        dl.line((ox + bp) as f32, (oy + bp) as f32, ox as f32, (oy + bp) as f32, border, 0.9);
        dl.line(ox as f32, (oy + bp) as f32, ox as f32, oy as f32, border, 0.9);
        let v_scale = (2.0 * self.temp.max(0.05)).sqrt().max(0.4);
        let mut xs = Vec::with_capacity(self.n); let mut ys = Vec::with_capacity(self.n);
        for i in 0..self.n {
            let px = (ox + self.pos[i][0] * scale) as f32; let py = (oy + self.pos[i][1] * scale) as f32;
            xs.push(px); ys.push(py);
            let sp = (self.vel[i][0].powi(2) + self.vel[i][1].powi(2)).sqrt();
            let t = ((sp / v_scale) as f32).clamp(0.0, 1.0);
            dl.circle(px, py, 3.2, [0.25 + 0.95 * t, 0.62 + 0.18 * t, 0.72 + 0.25 * (1.0 - t)], 0.95);
        }
        if self.show_gr && self.l > 2.0 {
            let rc = self.cutoff.max(1.5).min(self.l * 0.5);
            let nr2 = (1.6_f64 * 1.6).min(rc * rc);
            let (mut lines, max_lines) = (0, 600);
            'nbr: for i in 0..self.n {
                for j in (i + 1)..self.n {
                    if lines >= max_lines { break 'nbr; }
                    let mut dx = self.pos[i][0] - self.pos[j][0]; let mut dy = self.pos[i][1] - self.pos[j][1];
                    dx -= self.l * (dx * self.inv_l).round(); dy -= self.l * (dy * self.inv_l).round();
                    let d2 = dx * dx + dy * dy;
                    if d2 < nr2 && d2 > 1e-6 {
                        let alpha = (0.32 * (1.0 - d2.sqrt() / nr2.sqrt())) as f32;
                        dl.line(xs[i], ys[i], xs[j], ys[j], [0.55, 0.75, 0.88], alpha); lines += 1;
                    }
                }
            }
            let (gw, gh) = (128.0f32, 84.0f32);
            let (gx, gy) = ((self.w as f32 - gw - 14.0).max(4.0), 14.0f32);
            let axis = [0.4, 0.5, 0.58];
            dl.line(gx, gy, gx + gw, gy, axis, 0.7); dl.line(gx, gy, gx, gy + gh, axis, 0.7);
            dl.line(gx, gy + gh, gx + gw, gy + gh, axis, 0.7);
            let bins = self.gr.len(); let denom = self.gr_max.max(1.0);
            let mut prev = None;
            for bi in 0..bins {
                let v = (self.gr[bi] / denom).clamp(0.0, 1.0);
                let x1 = gx + (bi as f32 / (bins - 1).max(1) as f32) * gw;
                let y1 = gy + gh - v * (gh - 4.0);
                if let Some((px, py)) = prev { dl.line(px, py, x1, y1, [1.0, 0.72, 0.35], 0.95); }
                prev = Some((x1, y1));
            }
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crystal_ordered_gas_finite() {
        let mut sim = MolecularDynamicsSim::new(800, 600, 1337);
        sim.apply_preset("crystal");
        let p0 = sim.pos.clone();
        for _ in 0..120 { sim.step(0.01); }
        let mut sum_d = 0.0;
        for (a, b) in p0.iter().zip(sim.pos.iter()) {
            let mut dx = a[0] - b[0]; let mut dy = a[1] - b[1];
            dx -= sim.l * (dx / sim.l).round(); dy -= sim.l * (dy / sim.l).round();
            sum_d += (dx * dx + dy * dy).sqrt();
        }
        assert!(sum_d / (sim.n as f64) < 1.2, "crystal disordered: {}", sum_d / sim.n as f64);
        assert!(sim.pe.is_finite() && sim.ke.is_finite() && sim.t_inst.is_finite());
        let mut gas = MolecularDynamicsSim::new(800, 600, 42);
        gas.apply_preset("gas");
        for _ in 0..200 { gas.step(0.02); }
        assert!(gas.pe.is_finite() && gas.ke.is_finite() && gas.t_inst.is_finite());
        assert!(gas.t_inst < 50.0 && gas.t_inst >= 0.0);
        for p in &gas.pos {
            assert!(p[0].is_finite() && p[1].is_finite());
            assert!(p[0] >= 0.0 && p[0] <= gas.l && p[1] >= 0.0 && p[1] <= gas.l);
        }
    }
    #[test]
    fn temperature_regulated_near_target() {
        let mut sim = MolecularDynamicsSim::new(800, 600, 7);
        sim.apply_preset("liquid");
        sim.set_param("temperature", ParamValue::Float(1.3));
        sim.set_param("thermostat", ParamValue::Str("berendsen".into()));
        for _ in 0..400 { sim.step(0.01); }
        assert!((sim.t_inst - 1.3).abs() < 0.35, "berendsen T={}", sim.t_inst);
        sim.set_param("thermostat", ParamValue::Str("langevin".into()));
        sim.set_param("temperature", ParamValue::Float(0.6));
        for _ in 0..400 { sim.step(0.01); }
        assert!((sim.t_inst - 0.6).abs() < 0.35, "langevin T={}", sim.t_inst);
    }
    #[test]
    fn render_finite_and_presets_work() {
        let mut sim = MolecularDynamicsSim::new(800, 600, 1337);
        for preset in ["gas", "liquid", "crystal", "coexistence", "cluster_collapse"] {
            sim.apply_preset(preset);
            for _ in 0..20 { sim.step(0.01); }
            let mut dl = DrawList::default();
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.circles.is_empty() && !dl.segments.is_empty());
            assert!(dl.segments.iter().all(|v| v.is_finite()));
            assert!(dl.circles.iter().all(|v| v.is_finite()));
            assert_eq!(sim.metrics().len(), 6);
            assert!(sim.param("particle_count").is_some() && sim.param("show_gr").is_some());
            sim.pointer(PointerKind::Down, 400.0, 300.0, 1);
            sim.pointer(PointerKind::Move, 420.0, 310.0, 1);
            sim.pointer(PointerKind::Up, 420.0, 310.0, 0);
            sim.step(0.01);
            assert!(sim.t_inst.is_finite() && sim.pressure.is_finite());
        }
    }
}
