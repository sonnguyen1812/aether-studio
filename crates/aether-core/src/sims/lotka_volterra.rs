//! Lotka–Volterra predator–prey — RK4 phase portrait & time-series inset.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("alpha", "Prey Growth α", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::range("beta", "Predation β", 0.05, 2.0, 0.05, 0.4),
    ParamSpec::range("gamma", "Predator Death γ", 0.05, 2.0, 0.05, 0.5),
    ParamSpec::range("delta", "Predator Growth δ", 0.02, 1.5, 0.02, 0.2),
    ParamSpec::range("prey0", "Initial Prey", 0.5, 30.0, 0.5, 10.0),
    ParamSpec::range("pred0", "Initial Predators", 0.5, 30.0, 0.5, 5.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "classic", name: "Classic Cycles" },
    PresetSpec { id: "stable", name: "Stable Equilibrium" },
    PresetSpec { id: "damped", name: "Damped Spiral" },
    PresetSpec { id: "outbreak", name: "Prey Outbreak" },
    PresetSpec { id: "harvest", name: "Harvesting" },
];

pub struct LotkaVolterraSim {
    width: u32,
    height: u32,
    seed: u64,
    preset: String,
    alpha: f64,
    beta: f64,
    gamma: f64,
    delta: f64,
    prey: f64,
    pred: f64,
    time_scale: f64,
    steps: u64,
    trail: Vec<(f32, f32)>,
    prey_hist: Vec<f32>,
    pred_hist: Vec<f32>,
    prey0: f64,
    pred0: f64,
}

impl LotkaVolterraSim {
    pub const META: SimMeta = SimMeta {
        id: "lotka_volterra",
        name: "Lotka–Volterra Predator–Prey",
        category: "Complex Systems",
        description: "Coupled predator–prey population dynamics with closed orbits in phase space and delayed out-of-phase oscillations in time.",
        equation: "dx/dt = αx − βxy,  dy/dt = δxy − γy",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width,
            height,
            seed,
            preset: "classic".into(),
            alpha: 1.0,
            beta: 0.4,
            gamma: 0.5,
            delta: 0.2,
            prey: 10.0,
            pred: 5.0,
            time_scale: 1.0,
            steps: 0,
            trail: Vec::new(),
            prey_hist: Vec::new(),
            pred_hist: Vec::new(),
            prey0: 10.0,
            pred0: 5.0,
        };
        s.reset();
        s
    }

    fn deriv(&self, x: f64, y: f64) -> (f64, f64) {
        let x = x.max(0.0);
        let y = y.max(0.0);
        let damp = if self.preset == "damped" { 0.08 * x } else { 0.0 };
        let allee = if self.preset == "outbreak" { 0.03 * x * x / (x + 1.0) } else { 0.0 };
        let harvest = if self.preset == "harvest" { 0.55 } else { 0.0 };
        (
            self.alpha * x - self.beta * x * y - damp - allee - harvest,
            self.delta * x * y - self.gamma * y,
        )
    }

    fn mean(v: &[f32]) -> f64 {
        if v.is_empty() {
            return 0.0;
        }
        v.iter().map(|&x| x as f64).sum::<f64>() / v.len() as f64
    }
}

impl Simulation for LotkaVolterraSim {
    fn meta(&self) -> &'static SimMeta {
        &Self::META
    }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }

    fn reset(&mut self) {
        self.prey = self.prey0.max(0.1);
        self.pred = self.pred0.max(0.1);
        if self.preset == "stable" {
            self.prey *= 1.002;
            self.pred *= 0.998;
        }
        self.steps = 0;
        self.trail.clear();
        self.prey_hist.clear();
        self.pred_hist.clear();
    }

    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 2.0;
        if total <= 0.0 {
            return;
        }
        let h = (total / 8.0).min(0.02);
        for _ in 0..8 {
            let (dx1, dy1) = self.deriv(self.prey, self.pred);
            let (dx2, dy2) = self.deriv(self.prey + 0.5 * h * dx1, self.pred + 0.5 * h * dy1);
            let (dx3, dy3) = self.deriv(self.prey + 0.5 * h * dx2, self.pred + 0.5 * h * dy2);
            let (dx4, dy4) = self.deriv(self.prey + h * dx3, self.pred + h * dy3);
            self.prey = (self.prey + h * (dx1 + 2.0 * dx2 + 2.0 * dx3 + dx4) / 6.0).clamp(0.01, 200.0);
            self.pred = (self.pred + h * (dy1 + 2.0 * dy2 + 2.0 * dy3 + dy4) / 6.0).clamp(0.01, 200.0);
        }
        self.trail.push((self.prey as f32, self.pred as f32));
        if self.trail.len() > 1500 {
            self.trail.drain(..500);
        }
        self.prey_hist.push(self.prey as f32);
        self.pred_hist.push(self.pred as f32);
        if self.prey_hist.len() > 240 {
            self.prey_hist.drain(..80);
            self.pred_hist.drain(..80);
        }
        self.steps += 1;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        match key {
            "alpha" => self.alpha = f.clamp(0.1, 3.0),
            "beta" => self.beta = f.clamp(0.05, 2.0),
            "gamma" => self.gamma = f.clamp(0.05, 2.0),
            "delta" => self.delta = f.clamp(0.02, 1.5),
            "prey0" => {
                self.prey0 = f.clamp(0.5, 30.0);
                self.reset();
            }
            "pred0" => {
                self.pred0 = f.clamp(0.5, 30.0);
                self.reset();
            }
            "time_scale" => self.time_scale = f.clamp(0.1, 3.0),
            "seed" => self.seed = f.max(1.0) as u64,
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "alpha" => self.alpha,
            "beta" => self.beta,
            "gamma" => self.gamma,
            "delta" => self.delta,
            "prey0" => self.prey0,
            "pred0" => self.pred0,
            "time_scale" => self.time_scale,
            "seed" => self.seed as f64,
            _ => return None,
        }))
    }

    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "classic" | "stable" | "damped" | "outbreak" | "harvest" => id.to_string(),
            _ => "classic".into(),
        };
        match self.preset.as_str() {
            "classic" => {
                self.alpha = 1.0;
                self.beta = 0.4;
                self.gamma = 0.5;
                self.delta = 0.2;
                self.prey0 = 10.0;
                self.pred0 = 5.0;
            }
            "stable" => {
                self.alpha = 1.0;
                self.beta = 0.4;
                self.gamma = 0.5;
                self.delta = 0.2;
                self.prey0 = self.gamma / self.delta;
                self.pred0 = self.alpha / self.beta;
            }
            "damped" => {
                self.alpha = 1.0;
                self.beta = 0.4;
                self.gamma = 0.5;
                self.delta = 0.2;
                self.prey0 = 12.0;
                self.pred0 = 6.0;
            }
            "outbreak" => {
                self.alpha = 1.2;
                self.beta = 0.4;
                self.gamma = 0.5;
                self.delta = 0.2;
                self.prey0 = 24.0;
                self.pred0 = 1.0;
            }
            "harvest" => {
                self.alpha = 1.0;
                self.beta = 0.4;
                self.gamma = 0.5;
                self.delta = 0.2;
                self.prey0 = 14.0;
                self.pred0 = 4.0;
            }
            _ => {}
        }
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down {
            return;
        }
        let w = self.width.max(1) as f32;
        let h = self.height.max(1) as f32;
        let nx = ((x / w - 0.08) / 0.84).clamp(0.0, 1.0);
        let ny = ((0.9 - y / h) / 0.8).clamp(0.0, 1.0);
        self.prey = (nx * 30.0).max(0.5) as f64;
        self.pred = (ny * 30.0).max(0.5) as f64;
        self.trail.clear();
        self.prey_hist.clear();
        self.pred_hist.clear();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Prey".into(), format!("{:.2}", self.prey)),
            ("Predators".into(), format!("{:.2}", self.pred)),
            ("Mean Prey (window)".into(), format!("{:.2}", Self::mean(&self.prey_hist))),
            ("Mean Predators (window)".into(), format!("{:.2}", Self::mean(&self.pred_hist))),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Prey".into(), self.prey))
    }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width as f32, height as f32);
        let (px, py, pw, ph) = (w * 0.08, h * 0.9, w * 0.84, h * 0.8);
        let map = |x: f32, y: f32| -> (f32, f32) {
            (px + pw * (x / 30.0).clamp(0.0, 1.0), py - ph * (y / 30.0).clamp(0.0, 1.0))
        };
        dl.line(px, py, px + pw, py, [0.4, 0.45, 0.5], 0.8);
        dl.line(px, py, px, py - ph, [0.4, 0.45, 0.5], 0.8);
        let n = self.trail.len();
        for (i, pair) in self.trail.windows(2).enumerate() {
            let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 1.0 };
            let (x1, y1) = map(pair[0].0, pair[0].1);
            let (x2, y2) = map(pair[1].0, pair[1].1);
            let col = [0.25 + 0.7 * t, 0.15 + 0.55 * t, 0.05 + 0.35 * t];
            dl.line(x1, y1, x2, y2, col, 1.2);
        }
        let (cx, cy) = map(self.prey as f32, self.pred as f32);
        dl.circle(cx, cy, 5.0, [0.98, 0.85, 0.55], 1.0);

        let (ix, iy, iw, ih) = (w * 0.58, h * 0.06, w * 0.36, h * 0.26);
        dl.line(ix, iy + ih, ix + iw, iy + ih, [0.35, 0.4, 0.45], 0.7);
        dl.line(ix, iy + ih, ix, iy, [0.35, 0.4, 0.45], 0.7);
        let len = self.prey_hist.len().min(self.pred_hist.len());
        if len >= 2 {
            let max_v = self
                .prey_hist
                .iter()
                .chain(self.pred_hist.iter())
                .fold(1.0_f32, |m, &v| m.max(v));
            let dx = iw / (len - 1) as f32;
            for i in 0..len - 1 {
                let x0 = ix + dx * i as f32;
                let x1 = x0 + dx;
                let y0p = iy + ih - ih * (self.prey_hist[i] / max_v).clamp(0.0, 1.0);
                let y1p = iy + ih - ih * (self.prey_hist[i + 1] / max_v).clamp(0.0, 1.0);
                let y0d = iy + ih - ih * (self.pred_hist[i] / max_v).clamp(0.0, 1.0);
                let y1d = iy + ih - ih * (self.pred_hist[i + 1] / max_v).clamp(0.0, 1.0);
                dl.line(x0, y0p, x1, y1p, [0.95, 0.62, 0.25], 1.2);
                dl.line(x0, y0d, x1, y1d, [0.25, 0.85, 0.95], 1.2);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equilibrium_fixed_point() {
        let mut s = LotkaVolterraSim::new(800, 600, 1);
        s.apply_preset("stable");
        let (xe, ye) = (s.gamma / s.delta, s.alpha / s.beta);
        s.prey = xe;
        s.pred = ye;
        for _ in 0..100 {
            s.step(1.0 / 60.0);
        }
        assert!((s.prey - xe).abs() < 1e-6);
        assert!((s.pred - ye).abs() < 1e-6);
    }

    #[test]
    fn classic_conserved_quantity() {
        let mut s = LotkaVolterraSim::new(800, 600, 1);
        s.apply_preset("classic");
        let (al, be, ga, de) = (s.alpha, s.beta, s.gamma, s.delta);
        let h_fn = |x: f64, y: f64| {
            de * x - ga * x.ln() + be * y - al * y.ln()
        };
        let h0 = h_fn(s.prey, s.pred);
        for _ in 0..100 {
            s.step(1.0 / 60.0);
        }
        let h1 = h_fn(s.prey, s.pred);
        assert!((h1 - h0).abs() < 1e-2);
    }

    #[test]
    fn render_presets_and_pointer() {
        let mut s = LotkaVolterraSim::new(800, 600, 1);
        for p in ["classic", "stable", "damped", "outbreak", "harvest"] {
            s.apply_preset(p);
            for _ in 0..5 {
                s.step(1.0 / 60.0);
            }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
        }
        s.pointer(PointerKind::Down, 400.0, 300.0, 1);
        assert!(s.prey.is_finite() && s.pred.is_finite());
        assert!(s.metrics().len() == 5);
    }
}
