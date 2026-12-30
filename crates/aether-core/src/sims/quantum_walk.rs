//! Discrete-time quantum walk on a 1D lattice — ballistic spreading from coin interference.
use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;

const N: usize = 256;
const TAU: f32 = std::f32::consts::PI * 2.0;
const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "probability", label: "Probability" },
    SelectOption { value: "phase", label: "Phase" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("coin_angle", "Coin Angle", 0.0, 1.57, 0.01, 0.785),
    ParamSpec::range("decoherence", "Decoherence", 0.0, 0.3, 0.005, 0.0),
    ParamSpec::range("initial_width", "Initial Width", 0.0, 20.0, 0.5, 0.0),
    ParamSpec::range("time_scale", "Time Scale", 0.25, 4.0, 0.25, 1.0),
    ParamSpec::select("view_mode", "View Mode", "probability", VIEW_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "hadamard_ballistic", name: "Hadamard Ballistic" },
    PresetSpec { id: "grover_coin", name: "Grover Coin" },
    PresetSpec { id: "localized", name: "Localized (Zeno-like)" },
    PresetSpec { id: "decoherent", name: "Dephased / Classical-like" },
    PresetSpec { id: "wide_packet", name: "Wide Gaussian Packet" },
];

fn prob_color(t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        let u = t * 2.0;
        [0.12 + 0.08 * u, 0.30 + 0.50 * u, 0.85 - 0.15 * u]
    } else {
        let u = (t - 0.5) * 2.0;
        [0.20 + 0.78 * u, 0.80 + 0.08 * u, 0.70 - 0.45 * u]
    }
}

fn phase_color(phase: f32) -> [f32; 3] {
    let h = ((phase + std::f32::consts::PI) / TAU).clamp(0.0, 0.999) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let (s, v) = (0.72f32, 0.95f32);
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

pub struct QuantumWalkSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String, view_mode: String,
    coin_angle: f64, decoherence: f64, initial_width: f64, time_scale: f64, center: usize,
    l_re: Vec<f32>, l_im: Vec<f32>, r_re: Vec<f32>, r_im: Vec<f32>,
    nl_re: Vec<f32>, nl_im: Vec<f32>, nr_re: Vec<f32>, nr_im: Vec<f32>,
    steps: u64, norm: f64, spread: f64, mean_x: f64, peak: f64, ipr: f64, entropy: f64,
}

impl QuantumWalkSim {
    pub const META: SimMeta = SimMeta {
        id: "quantum_walk",
        name: "Discrete Quantum Walk",
        category: "Quantum",
        description: "One-dimensional discrete-time quantum walk with a tunable coin: interference gives ballistic spreading (σ ∝ t) instead of the diffusive classical random walk (σ ∝ √t), while dephasing restores diffusive behavior.",
        equation: "|ψ(t+1)⟩ = S · (I ⊗ C(θ)) |ψ(t)⟩,  C(θ)=[[cosθ, sinθ],[sinθ, −cosθ]],  S|x,L⟩=|x−1,L⟩, S|x,R⟩=|x+1,R⟩",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "viridis",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, rng: Rng::new(seed.max(1)),
            preset: "hadamard_ballistic".into(), view_mode: "probability".into(),
            coin_angle: std::f64::consts::FRAC_PI_4, decoherence: 0.0, initial_width: 0.0,
            time_scale: 1.0, center: N / 2,
            l_re: vec![0.0; N], l_im: vec![0.0; N], r_re: vec![0.0; N], r_im: vec![0.0; N],
            nl_re: vec![0.0; N], nl_im: vec![0.0; N], nr_re: vec![0.0; N], nr_im: vec![0.0; N],
            steps: 0, norm: 1.0, spread: 0.0, mean_x: N as f64 * 0.5, peak: 1.0, ipr: 1.0, entropy: 0.0,
        };
        s.reset();
        s
    }

    #[inline]
    fn prob_at(&self, x: usize) -> f32 {
        self.l_re[x] * self.l_re[x] + self.l_im[x] * self.l_im[x]
            + self.r_re[x] * self.r_re[x] + self.r_im[x] * self.r_im[x]
    }

    fn measure(&mut self) {
        let (mut norm, mut mean, mut peak, mut ipr) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for x in 0..N {
            let p = self.prob_at(x) as f64;
            norm += p; mean += p * x as f64; ipr += p * p;
            if p > peak { peak = p; }
        }
        let mean_x = if norm > 1e-12 { mean / norm } else { self.center as f64 };
        let inv = 1.0 / norm.max(1e-12);
        let (mut var, mut ent) = (0.0f64, 0.0f64);
        for x in 0..N {
            let p = self.prob_at(x) as f64 * inv;
            var += p * (x as f64 - mean_x) * (x as f64 - mean_x);
            if p > 1e-12 { ent -= p * p.ln(); }
        }
        self.norm = norm; self.mean_x = mean_x; self.spread = var.max(0.0).sqrt();
        self.peak = peak; self.ipr = if norm > 1e-12 { ipr * inv * inv } else { 1.0 }; self.entropy = ent;
    }

    fn discrete_step(&mut self) {
        let c = self.coin_angle as f32;
        let (ct, st) = (c.cos(), c.sin());
        // Coin: L' = cosθ L + sinθ R, R' = sinθ L − cosθ R.
        for x in 0..N {
            let (lr, li, rr, ri) = (self.l_re[x], self.l_im[x], self.r_re[x], self.r_im[x]);
            self.nl_re[x] = ct * lr + st * rr; self.nl_im[x] = ct * li + st * ri;
            self.nr_re[x] = st * lr - ct * rr; self.nr_im[x] = st * li - ct * ri;
        }
        // Shift: L moves left, R moves right; absorbing zero boundaries.
        for y in 0..N {
            if y + 1 < N { self.l_re[y] = self.nl_re[y + 1]; self.l_im[y] = self.nl_im[y + 1]; }
            else { self.l_re[y] = 0.0; self.l_im[y] = 0.0; }
            if y > 0 { self.r_re[y] = self.nr_re[y - 1]; self.r_im[y] = self.nr_im[y - 1]; }
            else { self.r_re[y] = 0.0; self.r_im[y] = 0.0; }
        }
        // Dephasing: per-site random phase kick -> ballistic/diffusive crossover.
        if self.decoherence > 0.0 {
            let strength = self.decoherence as f32 * std::f32::consts::PI * 2.5;
            for x in 0..N {
                let phi = (self.rng.next_f32() * 2.0 - 1.0) * strength;
                let (sp, cp) = phi.sin_cos();
                let (lr, li) = (self.l_re[x], self.l_im[x]);
                self.l_re[x] = lr * cp - li * sp; self.l_im[x] = lr * sp + li * cp;
                let (rr, ri) = (self.r_re[x], self.r_im[x]);
                self.r_re[x] = rr * cp - ri * sp; self.r_im[x] = rr * sp + ri * cp;
            }
        }
    }
}

impl Simulation for QuantumWalkSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }

    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1));
        self.steps = 0;
        let (sigma, inv_sqrt2) = (self.initial_width as f32, std::f32::consts::FRAC_1_SQRT_2);
        let c = self.center.clamp(2, N - 3);
        let mut norm = 0.0f32;
        for x in 0..N {
            let g = if sigma > 0.05 {
                let d = x as f32 - c as f32;
                (-d * d / (4.0 * sigma * sigma)).exp()
            } else if x == c { 1.0 } else { 0.0 };
            // Normalized initial coin state (|L⟩ + i|R⟩)/√2.
            self.l_re[x] = inv_sqrt2 * g; self.l_im[x] = 0.0;
            self.r_re[x] = 0.0; self.r_im[x] = inv_sqrt2 * g;
            norm += g * g;
        }
        if norm > 0.0 {
            let s = 1.0 / norm.sqrt();
            for x in 0..N { self.l_re[x] *= s; self.r_im[x] *= s; }
        }
        self.measure();
    }

    fn step(&mut self, dt: f32) {
        let n = ((dt * 60.0 * self.time_scale as f32).round() as usize).clamp(1, 8);
        for _ in 0..n {
            self.discrete_step();
            self.steps += 1;
        }
        self.measure();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "coin_angle" => self.coin_angle = value.as_f64().unwrap_or(0.785).clamp(0.0, 1.57),
            "decoherence" => self.decoherence = value.as_f64().unwrap_or(0.0).clamp(0.0, 0.3),
            "initial_width" => {
                self.initial_width = value.as_f64().unwrap_or(0.0).clamp(0.0, 20.0);
                self.reset();
            }
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.25, 4.0),
            "view_mode" => self.view_mode = value.as_str().unwrap_or("probability").to_string(),
            "seed" => {
                self.seed = value.as_f64().unwrap_or(1337.0) as u64;
                self.reset();
            }
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "coin_angle" => ParamValue::Float(self.coin_angle),
            "decoherence" => ParamValue::Float(self.decoherence),
            "initial_width" => ParamValue::Float(self.initial_width),
            "time_scale" => ParamValue::Float(self.time_scale),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, id: &str) {
        let (theta, dec, width) = match id {
            "grover_coin" => (1.57, 0.0, 0.0),
            "localized" => (0.001, 0.0, 0.0),
            "decoherent" => (std::f64::consts::FRAC_PI_4, 0.15, 0.0),
            "wide_packet" => (std::f64::consts::FRAC_PI_4, 0.0, 8.0),
            _ => (std::f64::consts::FRAC_PI_4, 0.0, 0.0),
        };
        self.preset = match id {
            "hadamard_ballistic" | "grover_coin" | "localized" | "decoherent" | "wide_packet" => {
                id.to_string()
            }
            _ => "hadamard_ballistic".into(),
        };
        self.coin_angle = theta;
        self.decoherence = dec;
        self.initial_width = width;
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let nx = ((x / self.width.max(1) as f32) * N as f32).round() as usize;
        self.center = nx.clamp(4, N - 5);
        self.reset();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Spread (σ)".into(), format!("{:.2}", self.spread)),
            ("Mean Position".into(), format!("{:.1}", self.mean_x)),
            ("Norm".into(), format!("{:.4}", self.norm)),
            ("Peak Probability".into(), format!("{:.4}", self.peak)),
            ("Inverse IPR".into(), format!("{:.1}", if self.ipr > 1e-9 { 1.0 / self.ipr } else { 0.0 })),
            ("Entropy".into(), format!("{:.3}", self.entropy)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Spread (σ)".into(), self.spread))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width.max(1) as f32, height.max(1) as f32);
        dl.background = [0.035, 0.045, 0.065];
        let margin = w * 0.05;
        let (base_y, max_h) = (h * 0.86, h * 0.68);
        let dx = (w - 2.0 * margin) / (N - 1) as f32;
        let phase_mode = self.view_mode.as_str() == "phase";
        let mut probs = [0.0f32; N];
        let mut pmax = 1e-9f32;
        for x in 0..N {
            let p = self.prob_at(x);
            probs[x] = p;
            if p > pmax { pmax = p; }
        }
        // Faint classical random-walk reference: Gaussian with σ_c = sqrt(σ₀² + t).
        let sig0 = self.initial_width as f32;
        let sig_c = (sig0 * sig0 + self.steps.max(1) as f32).sqrt().max(1.0);
        let norm_c = 1.0 / (TAU.sqrt() * sig_c);
        let c = self.center as f32;
        let env_col = [0.95, 0.62, 0.34];
        let mut prev: Option<(f32, f32)> = None;
        for x in 0..N {
            let d = x as f32 - c;
            let pc = norm_c * (-0.5 * (d / sig_c) * (d / sig_c)).exp();
            let y = base_y - (pc / pmax).min(1.15) * max_h;
            let px = margin + x as f32 * dx;
            if let Some((qx, qy)) = prev { dl.line(qx, qy, px, y, env_col, 0.35); }
            prev = Some((px, y));
        }
        dl.line(margin, base_y, w - margin, base_y, [0.25, 0.28, 0.35], 0.9);
        // Probability bars (height ∝ sqrt(p)) with peak dots.
        for x in 0..N {
            let p = probs[x];
            let bar_h = (p / pmax).sqrt() * max_h;
            let px = margin + x as f32 * dx;
            let col = if phase_mode {
                let (re, im) = (self.l_re[x] + self.r_re[x], self.l_im[x] + self.r_im[x]);
                let (pr, pi) = if re * re + im * im > 1e-12 { (re, im) } else { (self.l_re[x], self.l_im[x]) };
                phase_color(pi.atan2(pr))
            } else {
                prob_color(p / pmax)
            };
            dl.line(px, base_y, px, base_y - bar_h, col, 0.95);
            if p > pmax * 0.30 {
                dl.circle(px, base_y - bar_h, 1.2 + 2.6 * (p / pmax), col, 0.95);
            }
        }
        // Mean-position marker.
        let mx = margin + (self.mean_x.clamp(0.0, (N - 1) as f64) as f32) * dx;
        dl.line(mx, base_y - max_h, mx, base_y + 7.0, [0.96, 0.96, 1.0], 0.45);
        dl.circle(mx, base_y + 7.0, 2.6, [0.96, 0.96, 1.0], 0.85);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(id: &str, steps: usize) -> QuantumWalkSim {
        let mut s = QuantumWalkSim::new(800, 600, 1);
        s.apply_preset(id);
        for _ in 0..steps { s.step(1.0 / 60.0); }
        s
    }

    #[test]
    fn norm_is_conserved() {
        let s = run("hadamard_ballistic", 80);
        assert!((s.norm - 1.0).abs() < 0.05, "norm drift {}", s.norm);
        let d = run("decoherent", 80);
        assert!((d.norm - 1.0).abs() < 0.05, "decoherent norm drift {}", d.norm);
    }

    #[test]
    fn hadamard_is_ballistic() {
        let s = run("hadamard_ballistic", 80);
        assert!(s.spread > 5.0, "quantum walk should spread, got {}", s.spread);
    }

    #[test]
    fn decoherence_suppresses_spread() {
        let q = run("hadamard_ballistic", 80);
        let c = run("decoherent", 80);
        assert!(c.spread < q.spread * 0.75, "dephased spread {} should trail ballistic {}", c.spread, q.spread);
    }

    #[test]
    fn presets_render_and_are_distinct() {
        let mut s = QuantumWalkSim::new(800, 600, 1);
        let mut seen: Vec<(i64, i64, i64)> = Vec::new();
        for p in ["hadamard_ballistic", "grover_coin", "localized", "decoherent", "wide_packet"] {
            s.apply_preset(p);
            let key = ((s.coin_angle * 1000.0) as i64, (s.decoherence * 1000.0) as i64, (s.initial_width * 1000.0) as i64);
            assert!(!seen.contains(&key), "preset {p} duplicates parameters");
            seen.push(key);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.segments.is_empty() && dl.segments.len() < 20000);
            assert!(!dl.circles.is_empty(), "peak dots missing for {p}");
        }
        s.set_param("view_mode", ParamValue::Str("phase".into()));
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert!(!dl.circles.is_empty());
    }
}
