use crate::engine::{write_field, DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
use crate::math::{fft::fft2d, rng::Rng};
const N: usize = 64;
const NN: usize = N * N;
const VIEW_MODES: &[SelectOption] = &[SelectOption { value: "c", label: "Composition c" }, SelectOption { value: "mu", label: "Chemical potential" }];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("mobility", "Mobility M", 0.1, 4.0, 0.05, 1.0), ParamSpec::range("kappa", "Interface kappa", 0.25, 4.0, 0.05, 1.0),
    ParamSpec::range("mean_c", "Mean composition", -0.8, 0.8, 0.05, 0.0), ParamSpec::range("noise", "Noise amplitude", 0.0, 0.6, 0.01, 0.2),
    ParamSpec::range("dt", "Time step", 0.01, 0.2, 0.01, 0.1), ParamSpec::range("time_scale", "Time scale", 0.25, 4.0, 0.25, 1.0),
    ParamSpec::select("view_mode", "View", "c", VIEW_MODES), ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "spinodal", name: "Spinodal Decomposition" }, PresetSpec { id: "droplets", name: "Droplets" },
    PresetSpec { id: "bicontinuous", name: "Bicontinuous" }, PresetSpec { id: "coarsening", name: "Coarsening" },
    PresetSpec { id: "wetting", name: "Wetting Film" },
];
#[derive(Clone, Copy, PartialEq, Eq)]
enum Preset { Spinodal, Droplets, Bicontinuous, Coarsening, Wetting }
pub struct CahnHilliardSim {
    view_w: f32, view_h: f32, c: Vec<f64>, re: Vec<f64>, im: Vec<f64>, nr: Vec<f64>, ni: Vec<f64>, k2: Vec<f64>,
    render_buf: Vec<f32>, mu_buf: Vec<f64>, mobility: f64, kappa: f64, mean_c: f64, noise: f64, dt: f64,
    time_scale: f64, view_mode: u8, seed: u64, steps: u64, preset: Preset, painting: bool, erase: bool,
}
fn nb(x: i32, y: i32) -> usize { (y.rem_euclid(N as i32) as usize) * N + x.rem_euclid(N as i32) as usize }
fn domain_count(c: &[f64]) -> usize {
    let (mut vis, mut st, mut cnt) = (vec![false; NN], Vec::new(), 0);
    for s in 0..NN {
        if vis[s] || c[s] <= 0.0 { continue; }
        cnt += 1; vis[s] = true; st.push(s);
        while let Some(i) = st.pop() {
            let (x, y) = ((i % N) as i32, (i / N) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let j = nb(x + dx, y + dy);
                if !vis[j] && c[j] > 0.0 { vis[j] = true; st.push(j); }
            }
        }
    }
    cnt
}
impl CahnHilliardSim {
    pub const META: SimMeta = SimMeta {
        id: "cahn_hilliard", name: "Cahn-Hilliard Phase Separation", category: "Patterns",
        description: "Spinodal decomposition and coarsening of a binary mixture on a periodic 64x64 grid. Left-drag adds phase, right-drag removes it.",
        equation: "dc/dt = M*lap(mu), mu = c^3 - c - kappa*lap(c)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let wk = |i: usize| std::f64::consts::TAU * if i <= N / 2 { i as f64 } else { i as f64 - N as f64 } / N as f64;
        let mut k2 = vec![0.0; NN];
        for y in 0..N { for x in 0..N { let (kx, ky) = (wk(x), wk(y)); k2[y * N + x] = kx * kx + ky * ky; } }
        let mut sim = Self {
            view_w: width.max(1) as f32, view_h: height.max(1) as f32,
            c: vec![0.0; NN], re: vec![0.0; NN], im: vec![0.0; NN], nr: vec![0.0; NN], ni: vec![0.0; NN],
            k2, render_buf: Vec::new(), mu_buf: vec![0.0; NN], mobility: 1.0, kappa: 1.0, mean_c: 0.0,
            noise: 0.2, dt: 0.1, time_scale: 1.0, view_mode: 0, seed, steps: 0, preset: Preset::Spinodal,
            painting: false, erase: false,
        };
        sim.reset(); sim
    }
    fn smooth_noise(&mut self, rng: &mut Rng, amp: f64) {
        let mut buf = vec![0.0; NN];
        for v in self.c.iter_mut() { *v = rng.next_f64() * 2.0 - 1.0; }
        for _ in 0..5 {
            for y in 0..N { for x in 0..N {
                let (i, x, y) = (y * N + x, x as i32, y as i32);
                buf[i] = 0.5 * self.c[i] + 0.125 * (self.c[nb(x - 1, y)] + self.c[nb(x + 1, y)] + self.c[nb(x, y - 1)] + self.c[nb(x, y + 1)]);
            } }
            self.c.copy_from_slice(&buf);
        }
        let mean = self.c.iter().sum::<f64>() / NN as f64;
        let rms = (self.c.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / NN as f64).sqrt().max(1e-12);
        for v in self.c.iter_mut() { *v = (*v - mean) / rms * amp; }
    }
    fn init_field(&mut self) {
        let mut rng = Rng::new(self.seed);
        match self.preset {
            Preset::Droplets => {
                self.c.fill(-0.8);
                for _ in 0..7 {
                    let (cx, cy, rad) = (rng.range(0.0, N as f64), rng.range(0.0, N as f64), rng.range(4.0, 7.0));
                    for y in 0..N { for x in 0..N {
                        let (mut dx, mut dy) = ((x as f64 - cx).rem_euclid(N as f64), (y as f64 - cy).rem_euclid(N as f64));
                        dx = dx.min(N as f64 - dx); dy = dy.min(N as f64 - dy);
                        if dx * dx + dy * dy < rad * rad { self.c[y * N + x] = 0.8; }
                    } }
                }
            }
            Preset::Wetting => for y in 0..N { for x in 0..N { self.c[y * N + x] = if y < 4 || y >= N - 4 { 0.8 } else { -0.8 }; } },
            _ => self.smooth_noise(&mut rng, 1.0),
        }
        let patterned = matches!(self.preset, Preset::Droplets | Preset::Wetting);
        if patterned && self.noise > 0.0 {
            let mut tmp = vec![0.0; NN];
            std::mem::swap(&mut self.c, &mut tmp);
            self.smooth_noise(&mut rng, self.noise);
            for i in 0..NN { self.c[i] += tmp[i]; }
        } else if !patterned {
            if self.noise == 0.0 { self.c.fill(self.mean_c); } else { for v in self.c.iter_mut() { *v *= self.noise; } }
        }
        let shift = self.mean_c - self.c.iter().sum::<f64>() / NN as f64;
        for v in self.c.iter_mut() { *v += shift; }
        self.steps = 0;
    }
    fn compute_mu(&mut self) {
        let kappa = self.kappa;
        for y in 0..N { for x in 0..N {
            let (i, x, y) = (y * N + x, x as i32, y as i32);
            let c = self.c[i];
            let lap = self.c[nb(x + 1, y)] + self.c[nb(x - 1, y)] + self.c[nb(x, y + 1)] + self.c[nb(x, y - 1)] - 4.0 * c;
            self.mu_buf[i] = c * c * c - c - kappa * lap;
        } }
    }
    fn stats(&self) -> (f64, f64, f64) {
        let (mut fe, mut tv, kappa) = (0.0, 0.0, self.kappa);
        for y in 0..N { for x in 0..N {
            let (i, x, y) = (y * N + x, x as i32, y as i32);
            let c = self.c[i];
            let gx = 0.5 * (self.c[nb(x + 1, y)] - self.c[nb(x - 1, y)]);
            let gy = 0.5 * (self.c[nb(x, y + 1)] - self.c[nb(x, y - 1)]);
            fe += 0.25 * (c * c - 1.0).powi(2) + 0.5 * kappa * (gx * gx + gy * gy);
            tv += (gx * gx + gy * gy).sqrt();
        } }
        (fe, tv * 0.5, self.c.iter().sum::<f64>() / NN as f64)
    }
    fn advance(&mut self) {
        let dt_sim = (self.dt * self.time_scale).clamp(1e-4, 0.5);
        let (m, kappa) = (self.mobility, self.kappa);
        for i in 0..NN {
            let c = self.c[i];
            self.re[i] = c; self.im[i] = 0.0; self.nr[i] = c * c * c - 2.0 * c; self.ni[i] = 0.0;
        }
        fft2d(&mut self.re, &mut self.im, N, N, false);
        fft2d(&mut self.nr, &mut self.ni, N, N, false);
        for i in 0..NN {
            let a = dt_sim * m * self.k2[i];
            let den = 1.0 + a * (1.0 + kappa * self.k2[i]);
            self.re[i] = (self.re[i] - a * self.nr[i]) / den;
            self.im[i] = (self.im[i] - a * self.ni[i]) / den;
        }
        fft2d(&mut self.re, &mut self.im, N, N, true);
        for i in 0..NN { self.c[i] = self.re[i]; }
        self.steps += 1;
    }
}
impl Simulation for CahnHilliardSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, w: u32, h: u32) { self.view_w = w.max(1) as f32; self.view_h = h.max(1) as f32; }
    fn reset(&mut self) { self.init_field(); }
    fn step(&mut self, _dt: f32) { self.advance(); }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "mobility" => if let Some(v) = value.as_f64() { self.mobility = v.clamp(0.05, 10.0); },
            "kappa" => if let Some(v) = value.as_f64() { self.kappa = v.clamp(0.05, 10.0); },
            "mean_c" => if let Some(v) = value.as_f64() { self.mean_c = v.clamp(-0.95, 0.95); },
            "noise" => if let Some(v) = value.as_f64() { self.noise = v.clamp(0.0, 1.0); },
            "dt" => if let Some(v) = value.as_f64() { self.dt = v.clamp(1e-4, 0.5); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.05, 8.0); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(0) as u64; },
            "view_mode" => if let Some(v) = value.as_str() { self.view_mode = u8::from(v == "mu"); },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "mobility" => ParamValue::Float(self.mobility), "kappa" => ParamValue::Float(self.kappa),
            "mean_c" => ParamValue::Float(self.mean_c), "noise" => ParamValue::Float(self.noise),
            "dt" => ParamValue::Float(self.dt), "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            "view_mode" => ParamValue::Str(if self.view_mode == 1 { "mu".into() } else { "c".into() }),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        let (p, mc, ns, kp, dt, ts) = match id {
            "droplets" => (Preset::Droplets, -0.35, 0.04, 1.0, 0.1, 1.0),
            "bicontinuous" => (Preset::Bicontinuous, 0.0, 0.15, 1.5, 0.1, 1.0),
            "coarsening" => (Preset::Coarsening, 0.0, 0.2, 2.0, 0.15, 2.0),
            "wetting" => (Preset::Wetting, -0.5, 0.05, 1.0, 0.1, 1.0),
            _ => (Preset::Spinodal, 0.0, 0.2, 1.0, 0.1, 1.0),
        };
        self.preset = p; self.mean_c = mc; self.noise = ns; self.kappa = kp; self.mobility = 1.0; self.dt = dt; self.time_scale = ts;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down | PointerKind::Move if buttons != 0 => { self.painting = true; self.erase = buttons & 2 != 0 && buttons & 1 == 0; }
            PointerKind::Up => { self.painting = false; return; }
            PointerKind::Wheel => return,
            _ => {}
        }
        if !self.painting || self.view_w <= 0.0 || self.view_h <= 0.0 { return; }
        let (gx, gy) = (x / self.view_w * N as f32, y / self.view_h * N as f32);
        let target = if self.erase { -1.0 } else { 1.0 };
        for dy in -4i32..=4 { for dx in -4i32..=4 {
            let d2 = (dx * dx + dy * dy) as f32;
            if d2 > 9.0 { continue; }
            let i = nb((gx + dx as f32) as i32, (gy + dy as f32) as i32);
            let w = (-d2 / 3.0).exp() as f64;
            self.c[i] = self.c[i] * (1.0 - w) + target * w;
        } }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let (fe, len, mean) = self.stats();
        vec![
            ("Free Energy".into(), format!("{fe:.4}")), ("Interface Length".into(), format!("{len:.2}")),
            ("Mean Composition".into(), format!("{mean:.4}")), ("Domain Count".into(), format!("{}", domain_count(&self.c))),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Free Energy".into(), self.stats().0)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return true; }
        let (lo, hi) = if self.view_mode == 1 {
            self.compute_mu();
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for &v in &self.mu_buf { lo = lo.min(v); hi = hi.max(v); }
            if (hi - lo).abs() < 1e-6 { (-1.0f32, 1.0f32) } else { (lo as f32, hi as f32) }
        } else { (-1.0f32, 1.0f32) };
        let n = w * h;
        if self.render_buf.len() != n { self.render_buf.resize(n, 0.0); }
        for py in 0..h {
            let src = ((py * N) / h) * N;
            for px in 0..w {
                let si = src + (px * N) / w;
                self.render_buf[py * w + px] = if self.view_mode == 1 { self.mu_buf[si] as f32 } else { self.c[si] as f32 };
            }
        }
        write_field(&self.render_buf, w, h, out, if colormap.is_empty() { "copper" } else { colormap }, lo, hi);
        true
    }
    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool { false }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spinodal_decomposes() {
        let mut sim = CahnHilliardSim::new(256, 256, 42);
        sim.apply_preset("spinodal");
        let (f0, l0) = (sim.stats().0, sim.stats().1);
        for _ in 0..250 { sim.step(1.0 / 60.0); }
        let (f1, l1) = (sim.stats().0, sim.stats().1);
        assert!(f1 < f0, "free energy should decay: {f0} -> {f1}");
        assert!(l1 > l0, "interface length should grow: {l0} -> {l1}");
        assert!(sim.c.iter().all(|v| v.is_finite()));
    }
    #[test]
    fn mean_composition_conserved() {
        let mut sim = CahnHilliardSim::new(256, 256, 7);
        sim.apply_preset("spinodal");
        sim.set_param("mean_c", ParamValue::Float(0.25));
        sim.reset();
        let m0 = sim.stats().2;
        assert!((m0 - 0.25).abs() < 1e-9, "initial mean {m0}");
        for _ in 0..100 { sim.step(1.0 / 60.0); }
        let m1 = sim.stats().2;
        assert!((m1 - m0).abs() < 1e-6, "mean drifted: {m0} -> {m1}");
    }
    #[test]
    fn render_non_uniform_and_presets_work() {
        let mut sim = CahnHilliardSim::new(256, 256, 11);
        for preset in ["spinodal", "droplets", "bicontinuous", "coarsening", "wetting"] {
            sim.apply_preset(preset);
            for _ in 0..5 { sim.step(1.0 / 60.0); }
            for mode in ["c", "mu"] {
                sim.set_param("view_mode", ParamValue::Str(mode.into()));
                let mut out = vec![0u8; 64 * 64 * 4];
                assert!(sim.render_field(&mut out, 64, 64, "copper"));
                assert!(out.chunks_exact(4).all(|p| p[3] == 255));
                let first = [out[0], out[1], out[2]];
                assert!(out.chunks_exact(4).any(|p| [p[0], p[1], p[2]] != first), "uniform render for {preset}/{mode}");
            }
        }
    }
}
