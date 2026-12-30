//! Fermi–Pasta–Ulam–Tsingou (FPU) chain — 1D nonlinear lattice with fixed ends.
use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;

const N: usize = 128;
const M_MODES: usize = 32;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "displacement", label: "Displacement" },
    SelectOption { value: "velocity", label: "Velocity" },
    SelectOption { value: "energy", label: "Energy Density" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("alpha", "Quadratic Nonlinearity", 0.0, 1.0, 0.01, 0.25),
    ParamSpec::range("beta", "Quartic Nonlinearity", 0.0, 1.0, 0.01, 0.0),
    ParamSpec::range("damping", "Damping", 0.0, 0.05, 0.001, 0.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::select("view_mode", "View Mode", "displacement", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "alpha_chain", name: "Alpha FPU" },
    PresetSpec { id: "beta_chain", name: "Beta FPU" },
    PresetSpec { id: "localized_packet", name: "Localized Wavepacket" },
    PresetSpec { id: "thermal", name: "Thermalized Bath" },
    PresetSpec { id: "recurrence", name: "Fermi Recurrence" },
];

pub struct FpuChainSim {
    width: u32,
    height: u32,
    seed: u64,
    rng: Rng,
    preset: String,
    view_mode: String,
    q: Vec<f32>,
    v: Vec<f32>,
    acc: Vec<f32>,
    q0: Vec<f32>,
    mode_basis: Vec<f32>,
    mode_omega2: Vec<f32>,
    mode_energy: Vec<f32>,
    alpha: f64,
    beta: f64,
    damping: f64,
    time_scale: f64,
    steps: u64,
    energy0: f64,
    kinetic: f64,
    potential: f64,
    recurrence: f64,
    mode_spread: f32,
    max_disp: f64,
}

impl FpuChainSim {
    pub const META: SimMeta = SimMeta {
        id: "fpu_chain",
        name: "FPU Nonlinear Chain",
        category: "Mechanics",
        description: "Fermi–Pasta–Ulam–Tsingou lattice of 128 masses with quadratic and quartic springs: energy injected into one mode spreads and, for weak nonlinearity, nearly returns (Fermi's recurrence).",
        equation: "q̈ᵢ = (qᵢ₊₁ − 2qᵢ + qᵢ₋₁) + α[(qᵢ₊₁−qᵢ)² − (qᵢ−qᵢ₋₁)²] + β[(qᵢ₊₁−qᵢ)³ − (qᵢ−qᵢ₋₁)³]",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "inferno",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut mode_basis = vec![0.0f32; M_MODES * N];
        let mut mode_omega2 = vec![0.0f32; M_MODES];
        let norm = (2.0 / (N - 1) as f64).sqrt();
        let pi = std::f64::consts::PI;
        for k in 1..=M_MODES {
            let omega = 2.0 * (pi * k as f64 / (2.0 * (N - 1) as f64)).sin();
            mode_omega2[k - 1] = (omega * omega) as f32;
            let row = &mut mode_basis[(k - 1) * N..k * N];
            for i in 1..N - 1 {
                row[i] = (norm * (pi * k as f64 * i as f64 / (N - 1) as f64).sin()) as f32;
            }
        }
        let mut s = Self {
            width,
            height,
            seed,
            rng: Rng::new(seed.max(1)),
            preset: "alpha_chain".into(),
            view_mode: "displacement".into(),
            q: vec![0.0; N],
            v: vec![0.0; N],
            acc: vec![0.0; N],
            q0: vec![0.0; N],
            mode_basis,
            mode_omega2,
            mode_energy: vec![0.0; M_MODES],
            alpha: 0.25,
            beta: 0.0,
            damping: 0.0,
            time_scale: 1.0,
            steps: 0,
            energy0: 0.0,
            kinetic: 0.0,
            potential: 0.0,
            recurrence: 1.0,
            mode_spread: 0.0,
            max_disp: 0.0,
        };
        s.reset();
        s
    }

    #[inline]
    fn force_at(&self, i: usize) -> f32 {
        let al = self.alpha as f32;
        let be = self.beta as f32;
        let dl = self.q[i] - self.q[i - 1];
        let dr = self.q[i + 1] - self.q[i];
        let f = dr - dl + al * (dr * dr - dl * dl) + be * (dr * dr * dr - dl * dl * dl);
        if f.is_finite() { f.clamp(-400.0, 400.0) } else { 0.0 }
    }

    fn compute_acc(&mut self) {
        self.acc[0] = 0.0;
        self.acc[N - 1] = 0.0;
        for i in 1..N - 1 {
            self.acc[i] = self.force_at(i);
        }
    }

    fn measure(&mut self) {
        let al = self.alpha as f64;
        let be = self.beta as f64;
        let mut ke = 0.0f64;
        let mut pe = 0.0f64;
        let mut maxd = 0.0f64;
        let mut dot = 0.0f64;
        let mut nq = 0.0f64;
        let mut nq0 = 0.0f64;
        for i in 0..N {
            let vi = self.v[i] as f64;
            ke += 0.5 * vi * vi;
            let qi = self.q[i] as f64;
            if qi.abs() > maxd {
                maxd = qi.abs();
            }
            dot += qi * self.q0[i] as f64;
            nq += qi * qi;
            nq0 += (self.q0[i] as f64) * (self.q0[i] as f64);
        }
        for i in 0..N - 1 {
            let dr = (self.q[i + 1] - self.q[i]) as f64;
            let dr2 = dr * dr;
            pe += 0.5 * dr2 + al / 3.0 * dr2 * dr + be / 4.0 * dr2 * dr2;
        }
        let mut mode_sum = 0.0f64;
        let mut mode_max = 0.0f64;
        for k in 0..M_MODES {
            let row = &self.mode_basis[k * N..(k + 1) * N];
            let mut pq = 0.0f64;
            let mut pv = 0.0f64;
            for i in 1..N - 1 {
                let phi = row[i] as f64;
                pq += self.q[i] as f64 * phi;
                pv += self.v[i] as f64 * phi;
            }
            let ek = 0.5 * pv * pv + 0.5 * self.mode_omega2[k] as f64 * pq * pq;
            self.mode_energy[k] = ek as f32;
            mode_sum += ek;
            if ek > mode_max {
                mode_max = ek;
            }
        }
        self.kinetic = ke;
        self.potential = pe;
        self.max_disp = maxd;
        self.recurrence = if nq * nq0 > 1e-18 {
            (dot / (nq * nq0).sqrt()).clamp(-1.0, 1.0)
        } else {
            1.0
        };
        self.mode_spread = if mode_sum > 1e-12 {
            (1.0 - mode_max / mode_sum).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        if self.energy0 == 0.0 && self.steps == 0 {
            self.energy0 = (ke + pe).max(1e-9);
        }
    }
}

#[inline]
fn heat_color(t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    let r = (0.12 + 0.88 * (t * 1.4).min(1.0)).min(1.0);
    let g = (0.08 + 0.75 * t * t).min(1.0);
    let b = (0.35 * (1.0 - t) + 0.22 * (1.0 - (2.0 * t - 1.0).abs())).clamp(0.0, 1.0);
    [r, g, b]
}

#[inline]
fn signed_color(s: f32) -> [f32; 3] {
    let s = s.clamp(-1.0, 1.0);
    if s >= 0.0 {
        [0.35 + 0.62 * s, 0.42 + 0.38 * s, 0.72 - 0.5 * s]
    } else {
        let a = -s;
        [0.28 - 0.1 * a, 0.58 + 0.2 * a, 0.88 + 0.08 * a]
    }
}

impl Simulation for FpuChainSim {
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
        self.energy0 = 0.0;
        for x in self.q.iter_mut() {
            *x = 0.0;
        }
        for x in self.v.iter_mut() {
            *x = 0.0;
        }
        let pi = std::f32::consts::PI;
        match self.preset.as_str() {
            "beta_chain" => {
                self.alpha = 0.0;
                self.beta = 0.3;
                for i in 1..N - 1 {
                    self.q[i] = (pi * i as f32 / (N - 1) as f32).sin() * 0.6;
                }
            }
            "localized_packet" => {
                self.alpha = 0.25;
                self.beta = 0.05;
                let c = N as f32 * 0.5;
                for i in 1..N - 1 {
                    let d = i as f32 - c;
                    let g = (-d * d / 50.0).exp();
                    self.q[i] = 0.35 * g;
                    self.v[i] = 0.6 * g;
                }
            }
            "thermal" => {
                self.alpha = 0.25;
                self.beta = 0.1;
                for i in 1..N - 1 {
                    self.q[i] = self.rng.gaussian(0.0, 0.14) as f32;
                    self.v[i] = self.rng.gaussian(0.0, 0.14) as f32;
                }
            }
            "recurrence" => {
                self.alpha = 0.25;
                self.beta = 0.15;
                for i in 1..N - 1 {
                    self.q[i] = (pi * i as f32 / (N - 1) as f32).sin() * 0.35;
                }
            }
            _ => {
                self.alpha = 1.0;
                self.beta = 0.0;
                for i in 1..N - 1 {
                    self.q[i] = (pi * i as f32 / (N - 1) as f32).sin() * 5.0;
                }
            }
        }
        self.q[0] = 0.0;
        self.q[N - 1] = 0.0;
        self.v[0] = 0.0;
        self.v[N - 1] = 0.0;
        self.q0.copy_from_slice(&self.q);
        self.compute_acc();
        self.measure();
    }

    fn step(&mut self, dt: f32) {
        let h_total = (dt as f64 * self.time_scale * 60.0).max(0.0);
        if h_total <= 0.0 {
            return;
        }
        let nsub = ((h_total / 0.015).ceil() as usize).clamp(1, 220);
        let h = (h_total / nsub as f64) as f32;
        let damp = (1.0 - self.damping as f32 * h).clamp(0.0, 1.0);
        for _ in 0..nsub {
            for i in 1..N - 1 {
                self.v[i] = (self.v[i] + 0.5 * h * self.acc[i]) * damp;
                self.q[i] += h * self.v[i];
                if !self.v[i].is_finite() { self.v[i] = 0.0; } else { self.v[i] = self.v[i].clamp(-60.0, 60.0); }
                if !self.q[i].is_finite() { self.q[i] = 0.0; } else { self.q[i] = self.q[i].clamp(-60.0, 60.0); }
            }
            self.compute_acc();
            for i in 1..N - 1 {
                self.v[i] += 0.5 * h * self.acc[i];
                if !self.v[i].is_finite() { self.v[i] = 0.0; } else { self.v[i] = self.v[i].clamp(-60.0, 60.0); }
            }
        }
        self.steps += 1;
        self.measure();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "alpha" => {
                self.alpha = value.as_f64().unwrap_or(0.25).clamp(0.0, 1.0);
                self.compute_acc();
                self.measure();
            }
            "beta" => {
                self.beta = value.as_f64().unwrap_or(0.0).clamp(0.0, 1.0);
                self.compute_acc();
                self.measure();
            }
            "damping" => self.damping = value.as_f64().unwrap_or(0.0).clamp(0.0, 0.05),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("displacement").to_string(),
            "seed" => {
                self.seed = value.as_f64().unwrap_or(1337.0) as u64;
                self.reset();
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "alpha" => ParamValue::Float(self.alpha),
            "beta" => ParamValue::Float(self.beta),
            "damping" => ParamValue::Float(self.damping),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "alpha_chain" | "beta_chain" | "localized_packet" | "thermal" | "recurrence" => {
                id.to_string()
            }
            _ => "alpha_chain".into(),
        };
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down {
            return;
        }
        if x < 0.0 || x > self.width.max(1) as f32 {
            return;
        }
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        let i = ((x / w) * (N - 2) as f32).round() as usize + 1;
        let i = i.clamp(1, N - 2);
        let kick = (0.5 - (y / h).clamp(0.0, 1.0)) * 2.4;
        for j in 1..N - 1 {
            let d = j as f32 - i as f32;
            let g = (-d * d / 10.0).exp();
            self.v[j] += kick * g;
        }
        self.v[0] = 0.0;
        self.v[N - 1] = 0.0;
        self.measure();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let total = self.kinetic + self.potential;
        let drift = if self.energy0 > 0.0 {
            (total - self.energy0) / self.energy0
        } else {
            0.0
        };
        vec![
            ("Total Energy".into(), format!("{:.3}", total)),
            ("Kinetic Energy".into(), format!("{:.3}", self.kinetic)),
            ("Potential Energy".into(), format!("{:.3}", self.potential)),
            ("Energy Drift".into(), format!("{:.3}%", drift * 100.0)),
            ("Recurrence".into(), format!("{:.3}", self.recurrence)),
            ("Mode Energy Spread".into(), format!("{:.3}", self.mode_spread)),
            ("Max Displacement".into(), format!("{:.3}", self.max_disp)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Recurrence".into(), self.recurrence))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        dl.background = [0.04, 0.05, 0.07];
        let margin = w * 0.05;
        let baseline = h * 0.48;
        let amp = h * 0.24;
        let max_disp = if self.max_disp.is_finite() { self.max_disp.clamp(0.35, 60.0) } else { 0.35 };
        let scale = amp / max_disp as f32;
        let dx = (w - 2.0 * margin) / (N - 1) as f32;
        let vmax = self.v.iter().fold(0.05f32, |m, x| if x.is_finite() { m.max(x.abs().min(60.0)) } else { m });
        let vmax = if vmax.is_finite() && vmax > 1e-4 { vmax } else { 0.05 };
        let mut px = margin;
        let mut py = baseline;
        for i in 0..N {
            let x = margin + i as f32 * dx;
            let q = if self.q[i].is_finite() { self.q[i].clamp(-60.0, 60.0) } else { 0.0 };
            let y = baseline - q * scale;
            let dl_q = if i > 0 { (q - self.q[i - 1]).abs() } else { 0.0 };
            let dr = if i + 1 < N { (self.q[i + 1] - q).abs() } else { 0.0 };
            let strain = 0.5 * (dl_q + dr);
            let e_norm = (strain * strain * 35.0 + self.v[i] * self.v[i] * 1.8).clamp(0.0, 1.0);
            let col = match self.view_mode.as_str() {
                "velocity" => signed_color(self.v[i] / vmax),
                "energy" => heat_color(e_norm.sqrt()),
                _ => signed_color(q * scale / amp),
            };
            if i > 0 {
                let mid_e = (0.5 * (e_norm + ((strain * 2.0).clamp(0.0, 1.0)))).clamp(0.0, 1.0);
                let sc = if self.view_mode == "energy" {
                    heat_color(mid_e)
                } else {
                    [col[0] * 0.72, col[1] * 0.72, col[2] * 0.85]
                };
                dl.line(px, py, x, y, sc, 0.85);
            }
            if i == 0 || i == N - 1 {
                dl.circle(x, y, 4.0, [0.62, 0.68, 0.78], 0.95);
                dl.line(x, baseline - amp - 6.0, x, baseline + amp + 6.0, [0.35, 0.4, 0.5], 0.6);
            } else {
                let rad = 1.5 + 1.8 * e_norm.sqrt();
                dl.circle(x, y, rad, col, 0.95);
            }
            px = x;
            py = y;
        }
        // Compact modal energy spectrum strip
        let strip_top = h * 0.77;
        let strip_h = h * 0.14;
        let strip_w = w - 2.0 * margin;
        dl.line(margin, strip_top + strip_h, w - margin, strip_top + strip_h, [0.22, 0.25, 0.32], 0.7);
        let e_max = self.mode_energy.iter().copied().fold(1e-6f32, f32::max);
        let bar_dx = strip_w / M_MODES as f32;
        for k in 0..M_MODES {
            let norm = (self.mode_energy[k] / e_max).clamp(0.0, 1.0).sqrt();
            let bx = margin + (k as f32 + 0.5) * bar_dx;
            let bh = strip_h * norm;
            let col = heat_color(0.2 + 0.8 * norm);
            dl.line(bx, strip_top + strip_h, bx, strip_top + strip_h - bh, col, 0.9);
            if norm > 0.05 {
                dl.circle(bx, strip_top + strip_h - bh, 1.4, col, 0.85);
            }
        }
        // Kinetic / Potential split bar
        let bar_y = h * 0.94;
        let total = (self.kinetic + self.potential).max(1e-6) as f32;
        let kfrac = (self.kinetic as f32 / total).clamp(0.0, 1.0);
        dl.line(margin, bar_y, w - margin, bar_y, [0.22, 0.24, 0.3], 0.8);
        dl.line(margin, bar_y, margin + strip_w * kfrac, bar_y, [0.95, 0.62, 0.25], 0.95);
        dl.line(margin + strip_w * kfrac, bar_y, w - margin, bar_y, [0.4, 0.72, 0.95], 0.95);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_render() {
        let mut s = FpuChainSim::new(800, 600, 1);
        for p in ["alpha_chain", "beta_chain", "localized_packet", "thermal", "recurrence"] {
            s.apply_preset(p);
            for _ in 0..5 {
                s.step(1.0 / 60.0);
            }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.segments.is_empty() && !dl.circles.is_empty());
            assert!(dl.segments.iter().all(|x| x.is_finite()));
            assert!(dl.circles.iter().all(|x| x.is_finite()));
        }
    }

    #[test]
    fn energy_is_conserved() {
        let mut s = FpuChainSim::new(800, 600, 1);
        s.apply_preset("recurrence");
        let e0 = s.kinetic + s.potential;
        for _ in 0..120 {
            s.step(1.0 / 60.0);
        }
        let e1 = s.kinetic + s.potential;
        assert!((e1 - e0).abs() / e0.max(1e-9) < 0.02, "energy drift: {e0} -> {e1}");
    }

    #[test]
    fn recurrence_and_energy_transfer() {
        let mut s = FpuChainSim::new(800, 600, 1);
        s.apply_preset("alpha_chain");
        assert!(s.recurrence > 0.999);
        assert!(s.mode_spread < 0.01, "initial spread {}", s.mode_spread);
        for _ in 0..240 {
            s.step(1.0 / 60.0);
        }
        assert!(s.mode_spread > 0.02, "expected modal energy transfer, spread={}", s.mode_spread);
        let metrics = s.metrics();
        assert!(metrics.iter().any(|(k, _)| k == "Mode Energy Spread"));
        assert_eq!(s.primary_metric().unwrap().0, "Recurrence");

        s.apply_preset("localized_packet");
        assert!(s.mode_spread > 0.2, "wavepacket should populate many modes");
        s.pointer(PointerKind::Down, 400.0, 100.0, 1);
        assert!(s.kinetic > 0.0);
        s.set_param("beta", ParamValue::Float(0.5));
        assert!((s.param("beta").unwrap().as_f64().unwrap() - 0.5).abs() < 1e-9);
    }
}
