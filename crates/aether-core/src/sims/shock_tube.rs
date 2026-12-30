use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const N: usize = 256;
const L: f64 = 1.0;
const DX: f64 = L / N as f64;
const HIST: usize = 192;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("left_rho", "Left Density", 0.05, 10.0, 0.05, 1.0),
    ParamSpec::range("left_p", "Left Pressure", 0.01, 100.0, 0.5, 1.0),
    ParamSpec::range("right_rho", "Right Density", 0.05, 10.0, 0.05, 0.125),
    ParamSpec::range("right_p", "Right Pressure", 0.01, 100.0, 0.1, 0.1),
    ParamSpec::range("gamma", "Gamma", 1.1, 1.67, 0.01, 1.4),
    ParamSpec::range("dt", "Time Step", 0.0002, 0.005, 0.0002, 0.001),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "sod", name: "Sod Shock Tube" },
    PresetSpec { id: "blast_wave", name: "Blast Wave" },
    PresetSpec { id: "shu_osher", name: "Shu-Osher" },
    PresetSpec { id: "strong_shock", name: "Strong Shock" },
    PresetSpec { id: "contact_discontinuity", name: "Contact Discontinuity" },
];

fn prim(u: &[f64], i: usize, g: f64) -> ([f64; 3], f64, f64, f64) {
    let rho = u[3 * i].max(1e-8);
    let m = u[3 * i + 1];
    let e = u[3 * i + 2].max(1e-8);
    let v = m / rho;
    let p = ((g - 1.0) * (e - 0.5 * m * v)).max(1e-8);
    let c = (g * p / rho).sqrt();
    ([rho, m, e], v, p, c)
}

fn phys_flux(q: [f64; 3], v: f64, p: f64) -> [f64; 3] {
    [q[1], q[1] * v + p, (q[2] + p) * v]
}

fn hll_flux(l: ([f64; 3], f64, f64, f64), r: ([f64; 3], f64, f64, f64)) -> [f64; 3] {
    let (ql, vl, pl, cl) = l;
    let (qr, vr, pr, cr) = r;
    let fl = phys_flux(ql, vl, pl);
    let fr = phys_flux(qr, vr, pr);
    let sl = (vl - cl).min(vr - cr);
    let sr = (vl + cl).max(vr + cr);
    if sl >= 0.0 { return fl; }
    if sr <= 0.0 { return fr; }
    let mut f = [0.0; 3];
    for k in 0..3 { f[k] = (sr * fl[k] - sl * fr[k] + sl * sr * (qr[k] - ql[k])) / (sr - sl); }
    f
}

pub struct ShockTubeSim {
    width: u32, height: u32, seed: u64, preset: String,
    left_rho: f64, left_p: f64, right_rho: f64, right_p: f64,
    gamma: f64, dt: f64, time_scale: f64,
    u: Vec<f64>, hist: Vec<f32>, hist_head: usize, field: Vec<f32>,
    steps: u64, time: f64, max_rho: f64, max_p: f64, shock_speed: f64, cfl: f64, dragging: bool,
}

impl ShockTubeSim {
    pub const META: SimMeta = SimMeta {
        id: "shock_tube",
        name: "1D Euler Shock Tube",
        category: "Fluid",
        description: "1D compressible Euler equations (rho, rho*u, E) with HLL finite-volume flux and CFL substepping. Left/right states evolve into shocks, contacts and rarefactions, shown as a density kymograph with a bottom density waveform.",
        equation: "∂U/∂t + ∂F(U)/∂x = 0,  U = [ρ, ρu, E],  F = [ρu, ρu² + p, u(E + p)],  p = (γ-1)(E - ρu²/2)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width: width.max(64), height: height.max(64), seed: if seed == 0 { 42 } else { seed },
            preset: "sod".into(), left_rho: 1.0, left_p: 1.0, right_rho: 0.125, right_p: 0.1,
            gamma: 1.4, dt: 0.001, time_scale: 1.0,
            u: vec![0.0; 3 * N], hist: vec![0.0; HIST * N], hist_head: 0, field: Vec::new(),
            steps: 0, time: 0.0, max_rho: 0.0, max_p: 0.0, shock_speed: 0.0, cfl: 0.0, dragging: false,
        };
        s.reset();
        s
    }

    fn build_initial(&mut self) {
        for i in 0..N {
            let (r, p) = if i < N / 2 { (self.left_rho, self.left_p) } else { (self.right_rho, self.right_p) };
            self.u[3 * i] = r; self.u[3 * i + 1] = 0.0; self.u[3 * i + 2] = p / (self.gamma - 1.0);
        }
    }

    fn max_speed(&self) -> f64 {
        let mut m = 1e-6f64;
        for i in 0..N { let (_, v, _, c) = prim(&self.u, i, self.gamma); m = m.max(v.abs() + c); }
        m
    }

    fn substep(&mut self, h: f64) {
        let g = self.gamma;
        let mut f = [[0.0f64; 3]; N + 1];
        for i in 0..=N {
            let li = i.saturating_sub(1).min(N - 1);
            let ri = i.min(N - 1);
            f[i] = hll_flux(prim(&self.u, li, g), prim(&self.u, ri, g));
        }
        let c = h / DX;
        for i in 0..N {
            let mut rho = self.u[3 * i] - c * (f[i + 1][0] - f[i][0]);
            let mom = self.u[3 * i + 1] - c * (f[i + 1][1] - f[i][1]);
            let mut e = self.u[3 * i + 2] - c * (f[i + 1][2] - f[i][2]);
            rho = rho.max(1e-8);
            e = e.max(0.5 * mom * mom / rho + 1e-8);
            self.u[3 * i] = rho; self.u[3 * i + 1] = mom; self.u[3 * i + 2] = e;
        }
        self.steps += 1;
    }

    fn record_history(&mut self) {
        let row = self.hist_head * N;
        for i in 0..N { self.hist[row + i] = self.u[3 * i] as f32; }
        self.hist_head = (self.hist_head + 1) % HIST;
    }

    fn update_metrics(&mut self) {
        let (mut mr, mut mp) = (0.0f64, 0.0f64);
        for i in 0..N {
            let (q, _, p, _) = prim(&self.u, i, self.gamma);
            mr = mr.max(q[0]); mp = mp.max(p);
        }
        self.max_rho = mr; self.max_p = mp;
        let mut speed = 0.0;
        if self.time > 1e-6 {
            let thresh = 0.015 * mr;
            let mut idx = N / 2;
            for i in (N / 2..N - 1).rev() {
                if (self.u[3 * (i + 1)] - self.u[3 * i]).abs() > thresh { idx = i; break; }
            }
            speed = ((idx as f64 * DX) - 0.5 * L) / self.time;
        }
        self.shock_speed = speed.max(0.0);
    }

    fn inject_pressure(&mut self, cx: f64, amp: f64) {
        for i in 0..N {
            let d = (i as f64 - cx) / 6.0;
            let dp = amp * (-0.5 * d * d).exp();
            self.u[3 * i + 2] += dp / (self.gamma - 1.0);
        }
        self.update_metrics();
        self.record_history();
    }
}

impl Simulation for ShockTubeSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) {
        self.steps = 0; self.time = 0.0; self.cfl = 0.0; self.hist_head = 0; self.dragging = false;
        self.build_initial();
        let row: Vec<f32> = (0..N).map(|i| self.u[3 * i] as f32).collect();
        for r in 0..HIST { self.hist[r * N..(r + 1) * N].copy_from_slice(&row); }
        self.update_metrics();
    }
    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 { return; }
        let n_sub = ((dt as f64 * 60.0 * self.time_scale).round() as usize).clamp(1, 8);
        for _ in 0..n_sub {
            let h_cfl = 0.4 * DX / self.max_speed().max(1e-6);
            let h = self.dt.min(h_cfl);
            let n = ((self.dt / h).ceil() as usize).clamp(1, 16);
            let hs = self.dt / n as f64;
            for _ in 0..n { self.substep(hs); }
            self.cfl = self.max_speed() * hs / DX;
            self.time += self.dt;
        }
        self.record_history();
        self.update_metrics();
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "preset" => if let Some(s) = value.as_str() { self.apply_preset(s); },
            "left_rho" => if let Some(v) = value.as_f64() { self.left_rho = v.clamp(0.05, 10.0); self.reset(); },
            "left_p" => if let Some(v) = value.as_f64() { self.left_p = v.clamp(0.01, 100.0); self.reset(); },
            "right_rho" => if let Some(v) = value.as_f64() { self.right_rho = v.clamp(0.05, 10.0); self.reset(); },
            "right_p" => if let Some(v) = value.as_f64() { self.right_p = v.clamp(0.01, 100.0); self.reset(); },
            "gamma" => if let Some(v) = value.as_f64() { self.gamma = v.clamp(1.1, 1.67); self.reset(); },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(0.0002, 0.005); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 3.0); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; self.reset(); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "preset" => ParamValue::Str(self.preset.clone()),
            "left_rho" => ParamValue::Float(self.left_rho), "left_p" => ParamValue::Float(self.left_p),
            "right_rho" => ParamValue::Float(self.right_rho), "right_p" => ParamValue::Float(self.right_p),
            "gamma" => ParamValue::Float(self.gamma), "dt" => ParamValue::Float(self.dt),
            "time_scale" => ParamValue::Float(self.time_scale), "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        self.gamma = 1.4; self.dt = 0.001; self.time_scale = 1.0;
        self.left_rho = 1.0; self.left_p = 1.0; self.right_rho = 0.125; self.right_p = 0.1;
        self.preset = preset_id.to_string();
        match preset_id {
            "blast_wave" => { self.left_p = 50.0; self.right_rho = 1.0; self.right_p = 0.1; }
            "shu_osher" => { self.left_rho = 3.857143; self.left_p = 10.33333; self.right_rho = 1.0; self.right_p = 1.0; }
            "strong_shock" => { self.left_rho = 4.0; self.left_p = 100.0; self.right_p = 0.01; }
            "contact_discontinuity" => { self.left_rho = 5.0; self.right_rho = 1.0; self.left_p = 1.0; self.right_p = 1.0; }
            "sod" => {}
            _ => { self.preset = "sod".into(); }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        if !x.is_finite() { return; }
        let cx = (x.clamp(0.0, self.width as f32) / self.width.max(1) as f32) * N as f32;
        match kind {
            PointerKind::Down => { self.dragging = true; self.inject_pressure(cx as f64, 0.5 * self.max_p.max(1.0)); }
            PointerKind::Move => if self.dragging { self.inject_pressure(cx as f64, 0.25 * self.max_p.max(1.0)); },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Max Density".into(), format!("{:.4}", self.max_rho)),
            ("Max Pressure".into(), format!("{:.4}", self.max_p)),
            ("Shock Speed".into(), format!("{:.4}", self.shock_speed)),
            ("CFL".into(), format!("{:.3}", self.cfl)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Max Density".into(), self.max_rho)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        if self.field.len() != w * h { self.field.resize(w * h, 0.0); }
        let kh = (h * 2 / 3).max(1);
        let peak = (self.max_rho as f32 * 1.05).max(0.5);
        for y in 0..kh {
            let age = ((kh - 1 - y) * HIST / kh).min(HIST - 1);
            let row = (self.hist_head + HIST - 1 - age) % HIST;
            for x in 0..w {
                let gx = (x * N / w).min(N - 1);
                self.field[y * w + x] = self.hist[row * N + gx];
            }
        }
        for y in kh..h {
            let vy = (y - kh) as f32 / (h - kh).max(1) as f32;
            for x in 0..w {
                let gx = (x * N / w).min(N - 1);
                let rho = self.u[3 * gx] as f32;
                let level = (rho / peak).clamp(0.0, 1.0);
                self.field[y * w + x] = if vy >= 1.0 - level { rho } else { 0.0 };
            }
        }
        write_field(&self.field, w, h, out, colormap, 0.0, peak);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sod_preserves_positivity_and_forms_shock_contact_rarefaction() {
        let mut s = ShockTubeSim::new(320, 240, 42);
        s.apply_preset("sod");
        for _ in 0..150 { s.step(1.0 / 60.0); }
        for i in 0..N {
            let (q, _, p, _) = prim(&s.u, i, s.gamma);
            assert!(q[0].is_finite() && q[0] > 0.0 && p.is_finite() && p > 0.0, "bad state at {i}");
        }
        let i_rare = (N as f64 * 0.40) as usize;
        let rho_rare = s.u[3 * i_rare];
        assert!(rho_rare < 0.95 * s.left_rho && rho_rare > s.right_rho, "rarefaction missing: {rho_rare}");
        let jump = |i: usize| (s.u[3 * (i + 1)] - s.u[3 * i]).abs();
        let shock_i = (N / 2..N - 1).max_by(|&a, &b| jump(a).partial_cmp(&jump(b)).unwrap()).unwrap();
        let jump_sum: f64 = (shock_i.saturating_sub(4)..=(shock_i + 4).min(N - 2)).map(jump).sum();
        assert!(shock_i > N / 2 + 8 && jump_sum > 0.1, "shock missing at {shock_i}, jump_sum {jump_sum}");
        let contact_i = (N / 2..shock_i).max_by(|&a, &b| jump(a).partial_cmp(&jump(b)).unwrap()).unwrap();
        assert!(contact_i > N / 2, "contact missing at {contact_i}");
        assert!(s.shock_speed > 1.0 && s.shock_speed < 2.6, "sod shock speed {}", s.shock_speed);
    }

    #[test]
    fn strong_shock_moves_faster_than_sod() {
        let mut sod = ShockTubeSim::new(320, 240, 42);
        sod.apply_preset("sod");
        let mut strong = ShockTubeSim::new(320, 240, 42);
        strong.apply_preset("strong_shock");
        for _ in 0..30 { sod.step(1.0 / 60.0); strong.step(1.0 / 60.0); }
        assert!(strong.u.iter().all(|v| v.is_finite()) && sod.u.iter().all(|v| v.is_finite()));
        assert!(strong.shock_speed > sod.shock_speed * 1.5, "strong {} vs sod {}", strong.shock_speed, sod.shock_speed);
        assert!(strong.max_rho > sod.max_rho);
    }

    #[test]
    fn presets_render_and_controls_work() {
        for preset in ["sod", "blast_wave", "shu_osher", "strong_shock", "contact_discontinuity"] {
            let mut s = ShockTubeSim::new(240, 160, 1337);
            s.apply_preset(preset);
            for _ in 0..12 { s.step(1.0 / 60.0); }
            assert!(s.u.iter().all(|v| v.is_finite()), "{preset} blew up");
            for i in 0..N {
                let (q, _, p, _) = prim(&s.u, i, s.gamma);
                assert!(q[0] > 0.0 && p > 0.0, "{preset} non-positive at {i}");
            }
            assert!(s.metrics().len() >= 5 && s.primary_metric().is_some());
            let mut buf = vec![0u8; 160 * 120 * 4];
            assert!(s.render_field(&mut buf, 160, 120, "copper"), "{preset} render failed");
            assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
            let first = (buf[0], buf[1], buf[2]);
            assert!(buf.chunks_exact(4).any(|px| (px[0], px[1], px[2]) != first), "{preset} render too uniform");
        }
        let mut s = ShockTubeSim::new(320, 240, 7);
        s.set_param("left_rho", ParamValue::Float(2.0));
        s.set_param("left_p", ParamValue::Float(3.0));
        s.set_param("right_rho", ParamValue::Float(0.2));
        s.set_param("right_p", ParamValue::Float(0.2));
        s.set_param("gamma", ParamValue::Float(1.5));
        s.set_param("dt", ParamValue::Float(0.0006));
        s.set_param("time_scale", ParamValue::Float(2.0));
        s.set_param("seed", ParamValue::Int(99));
        assert_eq!(s.param("gamma").and_then(|v| v.as_f64()), Some(1.5));
        assert_eq!(s.param("seed").and_then(|v| v.as_i64()), Some(99));
        assert!(s.param("nope").is_none());
        let p0 = s.max_p;
        s.pointer(PointerKind::Down, 120.0, 0.0, 1);
        assert!(s.max_p > p0, "pointer pressure pulse should raise pressure");
        s.step(1.0 / 60.0);
        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(s.render_field(&mut buf, 160, 120, "copper"));
    }
}
