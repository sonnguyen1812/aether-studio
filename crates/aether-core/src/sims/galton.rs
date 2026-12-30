use crate::engine::{
    DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;
const MODE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "galton", label: "Galton Board" },
    SelectOption { value: "monte_carlo_pi", label: "Monte Carlo Pi" },
    SelectOption { value: "random_walk", label: "2D Random Walk" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("rows", "Rows", 4.0, 16.0, 1.0, 10.0),
    ParamSpec::range("balls_per_frame", "Balls / Frame", 1.0, 24.0, 1.0, 6.0),
    ParamSpec::range("bias", "Right Bias", 0.0, 1.0, 0.01, 0.5),
    ParamSpec::range("speed", "Speed", 0.25, 3.0, 0.05, 1.0),
    ParamSpec::toggle("show_curve", "Normal Curve", true),
    ParamSpec::select("mode", "Mode", "galton", MODE_OPTIONS),
    ParamSpec::range("seed", "Seed", 1.0, 99999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "fair", name: "Fair Galton" }, PresetSpec { id: "biased", name: "Biased Board" },
    PresetSpec { id: "wide", name: "Wide Board" }, PresetSpec { id: "gaussian", name: "Gaussian Fit" },
    PresetSpec { id: "monte_carlo_pi", name: "Monte Carlo Pi" },
];
const STAGE_BG: [f32; 3] = [0.043, 0.055, 0.067]; const COPPER: [f32; 3] = [0.82, 0.541, 0.271];
const CYANOTYPE: [f32; 3] = [0.435, 0.702, 0.784]; const PARCHMENT: [f32; 3] = [0.925, 0.906, 0.863];
const PEG_COLOR: [f32; 3] = [0.46, 0.56, 0.66];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode { Galton, MonteCarloPi, RandomWalk }
impl Mode {
    fn from_id(s: &str) -> Self { match s { "monte_carlo_pi" => Self::MonteCarloPi, "random_walk" => Self::RandomWalk, _ => Self::Galton } }
    fn id(self) -> &'static str { match self { Self::Galton => "galton", Self::MonteCarloPi => "monte_carlo_pi", Self::RandomWalk => "random_walk" } }
}
#[derive(Clone, Copy)]
struct Ball { y: f64, row: usize, k: usize, x_from: f64, x_to: f64 }
pub struct GaltonSim {
    width: u32, height: u32, seed: u64, rng: Rng,
    rows: usize, balls_per_frame: usize, bias: f64, speed: f64, show_curve: bool, mode: Mode,
    balls: Vec<Ball>, bins: Vec<u64>, landed: u64, spawn_acc: f64,
    mc_points: Vec<(f32, f32, bool)>, mc_inside: u64, mc_total: u64,
    walkers: Vec<(f64, f64)>, walk_trail: Vec<(f32, f32, f32, f32)>, walk_steps: u64,
}
fn normal_pdf(x: f64, mu: f64, sd: f64) -> f64 {
    let z = (x - mu) / sd;
    (-0.5 * z * z).exp() / (sd * std::f64::consts::TAU.sqrt())
}
impl GaltonSim {
    pub const META: SimMeta = SimMeta {
        id: "galton", name: "Galton Board & Monte Carlo", category: "Statistical",
        description: "Balls cascade through a triangular peg grid with biased left/right deflections, collecting into a binomial histogram overlaid with the theoretical normal curve; includes Monte Carlo Pi and 2D random walk modes.",
        equation: "B(k) = C(n,k) p^k (1-p)^(n-k),  N(x) ~ exp(-(x-np)^2 / 2np(1-p))",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed: if seed == 0 { 1337 } else { seed }, rng: Rng::new(seed),
            rows: 10, balls_per_frame: 6, bias: 0.5, speed: 1.0, show_curve: true, mode: Mode::Galton,
            balls: Vec::new(), bins: vec![0; 11], landed: 0, spawn_acc: 0.0,
            mc_points: Vec::new(), mc_inside: 0, mc_total: 0, walkers: Vec::new(), walk_trail: Vec::new(), walk_steps: 0,
        };
        sim.reset_state(); sim
    }
    fn ball_x(b: &Ball) -> f64 {
        if b.row == 0 { 0.0 } else {
            let f = (b.y - (b.row as f64 - 1.0)).clamp(0.0, 1.0);
            b.x_from + (b.x_to - b.x_from) * f
        }
    }
    fn mean_bin(&self) -> f64 {
        if self.landed == 0 { return self.rows as f64 * 0.5; }
        self.bins.iter().enumerate().map(|(k, &c)| k as f64 * c as f64).sum::<f64>() / self.landed as f64
    }
    fn std_dev(&self) -> f64 {
        if self.landed == 0 { return 0.0; }
        let m = self.mean_bin();
        let v: f64 = self.bins.iter().enumerate().map(|(k, &c)| { let d = k as f64 - m; d * d * c as f64 }).sum();
        (v / self.landed as f64).sqrt()
    }
    fn max_bin(&self) -> u64 { self.bins.iter().copied().max().unwrap_or(0) }
    fn mean_radius(&self) -> f64 {
        if self.walkers.is_empty() { 0.0 } else { self.walkers.iter().map(|&(x, y)| (x * x + y * y).sqrt()).sum::<f64>() / self.walkers.len() as f64 }
    }
    fn chi_square(&self) -> f64 {
        if self.landed == 0 { return 0.0; }
        let p = self.bias.clamp(0.01, 0.99);
        let (mu, sd) = (self.rows as f64 * p, (self.rows as f64 * p * (1.0 - p)).sqrt().max(1e-6));
        let w: Vec<f64> = (0..=self.rows).map(|k| normal_pdf(k as f64, mu, sd)).collect();
        let ws: f64 = w.iter().sum();
        let (mut chi2, mut df) = (0.0, 0usize);
        for (k, &wk) in w.iter().enumerate() {
            let e = self.landed as f64 * wk / ws.max(1e-12);
            if e > 0.5 { let d = self.bins[k] as f64 - e; chi2 += d * d / e; df += 1; }
        }
        if df == 0 { 0.0 } else { chi2 / df as f64 }
    }
    fn pi_estimate(&self) -> f64 { if self.mc_total == 0 { 0.0 } else { 4.0 * self.mc_inside as f64 / self.mc_total as f64 } }
    fn reset_state(&mut self) {
        self.rng = Rng::new(self.seed); self.bins = vec![0; self.rows + 1];
        self.balls.clear(); self.landed = 0; self.spawn_acc = 0.0;
        self.mc_points.clear(); self.mc_inside = 0; self.mc_total = 0;
        self.walkers.clear(); self.walk_trail.clear(); self.walk_steps = 0;
        for _ in 0..8 { self.walkers.push((self.rng.range(-0.1, 0.1), self.rng.range(-0.1, 0.1))); }
    }
    fn step_galton(&mut self, dt: f64) {
        self.spawn_acc += self.balls_per_frame as f64 * (dt * 60.0).clamp(0.0, 3.0);
        let spawn = (self.spawn_acc.floor() as usize).min(64); self.spawn_acc -= spawn as f64;
        for _ in 0..spawn { if self.balls.len() < 600 { self.balls.push(Ball { y: -1.0, row: 0, k: 0, x_from: 0.0, x_to: 0.0 }); } }
        let fall = 10.0 * self.speed * dt;
        let mut kept = Vec::with_capacity(self.balls.len());
        for mut b in std::mem::take(&mut self.balls) {
            b.y += fall;
            while b.row < self.rows && b.y >= b.row as f64 {
                let prev = b.x_to;
                if self.rng.next_f64() < self.bias { b.k += 1; b.x_to += 0.5; } else { b.x_to -= 0.5; }
                b.x_from = prev; b.row += 1;
            }
            if b.row >= self.rows && b.y >= self.rows as f64 { if b.k <= self.rows { self.bins[b.k] += 1; self.landed += 1; } } else { kept.push(b); }
        }
        self.balls = kept;
    }
    fn step_monte_carlo(&mut self, dt: f64) {
        let n = ((self.balls_per_frame as f64 * 4.0 * (dt * 60.0).max(0.5)).round() as usize).clamp(1, 160);
        for _ in 0..n {
            let (x, y) = (self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
            let inside = x * x + y * y <= 1.0;
            self.mc_total += 1; if inside { self.mc_inside += 1; }
            self.mc_points.push((x as f32, y as f32, inside));
        }
        if self.mc_points.len() > 2600 { self.mc_points.drain(0..1300); }
    }
    fn step_random_walk(&mut self, dt: f64) {
        let steps = ((self.balls_per_frame as f64 * 0.25 * (dt * 60.0).max(1.0)).round() as usize).clamp(1, 16);
        for w in &mut self.walkers {
            for _ in 0..steps {
                let a = self.rng.range(0.0, std::f64::consts::TAU);
                let (nx, ny) = (w.0 + 0.035 * a.cos(), w.1 + 0.035 * a.sin());
                self.walk_trail.push((w.0 as f32, w.1 as f32, nx as f32, ny as f32));
                w.0 = nx.clamp(-1.15, 1.15); w.1 = ny.clamp(-1.15, 1.15); self.walk_steps += 1;
            }
        }
        if self.walk_trail.len() > 3200 { self.walk_trail.drain(0..1600); }
    }
    fn render_galton(&self, dl: &mut DrawList, w: f32, h: f32) {
        let rows = self.rows;
        let (cx, margin) = (w * 0.5, w * 0.06);
        let sx = (w - 2.0 * margin) / (rows as f32 + 1.0);
        let (btop, bbot) = (h * 0.05, h * 0.64);
        let sy = (bbot - btop) / (rows as f32 + 1.0);
        let (mx, my) = (|lx: f32| cx + lx * sx, |ly: f32| btop + (ly + 1.0) * sy);
        let peg_r = (sx * 0.11).clamp(1.4, 3.4);
        for r in 0..rows { for k in 0..=r { dl.circle(mx(k as f32 - r as f32 * 0.5), my(r as f32), peg_r, PEG_COLOR, 0.85); } }
        dl.line(margin, h * 0.68, w - margin, h * 0.68, CYANOTYPE, 0.18);
        let br = (sx * 0.14).clamp(1.6, 4.2);
        for b in &self.balls { dl.circle(mx(Self::ball_x(b) as f32), my(b.y as f32), br, COPPER, 0.95); }
        let (hbot, hh) = (h * 0.95, h * 0.23);
        let max_c = self.max_bin().max(1) as f32;
        for (k, &count) in self.bins.iter().enumerate() {
            let lx = k as f32 - rows as f32 * 0.5;
            let (x0, x1) = (mx(lx) - sx * 0.38, mx(lx) + sx * 0.38);
            let top = hbot - (count as f32 / max_c).clamp(0.0, 1.0) * hh;
            let mut x = x0;
            while x <= x1 { dl.line(x, hbot, x, top, COPPER, 0.85); x += 1.0; }
            if count > 0 { dl.line(x0, top, x1, top, PARCHMENT, 0.55); }
        }
        if self.show_curve && self.landed > 0 {
            let p = self.bias.clamp(0.01, 0.99);
            let (mu, sd) = (rows as f64 * p, (rows as f64 * p * (1.0 - p)).sqrt().max(1e-6));
            let mut prev: Option<(f32, f32)> = None;
            for i in 0..=80 {
                let k = -0.5 + (rows as f64 + 1.0) * i as f64 / 80.0;
                let exp = self.landed as f64 * normal_pdf(k, mu, sd);
                let (px, py) = (mx(k as f32), hbot - (exp as f32 / max_c).clamp(0.0, 1.15) * hh);
                if let Some((ox, oy)) = prev { dl.line(ox, oy, px, py, CYANOTYPE, 0.95); }
                prev = Some((px, py));
            }
        }
    }
    fn render_monte_carlo(&self, dl: &mut DrawList, w: f32, h: f32) {
        let (cx, cy, side) = (w * 0.5, h * 0.5, w.min(h) * 0.82);
        let (half, x0, y0) = (side * 0.5, cx - side * 0.5, cy - side * 0.5);
        for (a, b, c, d) in [(x0, y0, x0 + side, y0), (x0 + side, y0, x0 + side, y0 + side), (x0 + side, y0 + side, x0, y0 + side), (x0, y0 + side, x0, y0)] {
            dl.line(a, b, c, d, CYANOTYPE, 0.7);
        }
        let mut prev = (cx + half, cy);
        for i in 1..=64 {
            let a = std::f32::consts::TAU * i as f32 / 64.0;
            let cur = (cx + half * a.cos(), cy + half * a.sin());
            dl.line(prev.0, prev.1, cur.0, cur.1, PARCHMENT, 0.55); prev = cur;
        }
        for &(x, y, inside) in &self.mc_points {
            dl.circle(cx + x * half, cy - y * half, 2.0, if inside { CYANOTYPE } else { COPPER }, 0.75);
        }
    }
    fn render_random_walk(&self, dl: &mut DrawList, w: f32, h: f32) {
        let (cx, cy, s) = (w * 0.5, h * 0.5, w.min(h) * 0.42);
        dl.line(cx - s, cy, cx + s, cy, CYANOTYPE, 0.15); dl.line(cx, cy - s, cx, cy + s, CYANOTYPE, 0.15);
        for &(x0, y0, x1, y1) in &self.walk_trail { dl.line(cx + x0 * s, cy - y0 * s, cx + x1 * s, cy - y1 * s, CYANOTYPE, 0.35); }
        for &(x, y) in &self.walkers { dl.circle(cx + x as f32 * s, cy - y as f32 * s, 4.0, COPPER, 0.95); }
    }
}
impl Simulation for GaltonSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) { self.reset_state(); }
    fn step(&mut self, dt: f32) {
        let dt = (dt as f64).clamp(0.0, 0.25); if dt <= 0.0 { return; }
        match self.mode { Mode::Galton => self.step_galton(dt), Mode::MonteCarloPi => self.step_monte_carlo(dt), Mode::RandomWalk => self.step_random_walk(dt) }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "rows" => { let r = value.as_i64().unwrap_or(self.rows as i64).clamp(4, 16) as usize; if r != self.rows { self.rows = r; self.reset_state(); } }
            "balls_per_frame" => { self.balls_per_frame = value.as_i64().unwrap_or(self.balls_per_frame as i64).clamp(1, 24) as usize; }
            "bias" => { self.bias = value.as_f64().unwrap_or(self.bias).clamp(0.0, 1.0); }
            "speed" => { self.speed = value.as_f64().unwrap_or(self.speed).clamp(0.25, 3.0); }
            "show_curve" => { self.show_curve = value.as_bool().unwrap_or(self.show_curve); }
            "mode" => { let m = Mode::from_id(value.as_str().unwrap_or("galton")); if m != self.mode { self.mode = m; self.reset_state(); } }
            "seed" => { let s = value.as_i64().unwrap_or(self.seed as i64).max(1) as u64; if s != self.seed { self.seed = s; self.reset_state(); } }
            "reset" => { self.reset_state(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "rows" => ParamValue::Int(self.rows as i64), "balls_per_frame" => ParamValue::Int(self.balls_per_frame as i64),
            "bias" => ParamValue::Float(self.bias), "speed" => ParamValue::Float(self.speed),
            "show_curve" => ParamValue::Bool(self.show_curve), "mode" => ParamValue::Str(self.mode.id().into()),
            "seed" => ParamValue::Int(self.seed as i64), _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        let (m, r, bpf, bias, sp, sc) = match id {
            "biased" => (Mode::Galton, 10, 6, 0.68, 1.0, true),
            "wide" => (Mode::Galton, 16, 12, 0.5, 1.5, true),
            "gaussian" => (Mode::Galton, 14, 10, 0.5, 1.0, true),
            "monte_carlo_pi" => (Mode::MonteCarloPi, 10, 12, 0.5, 1.0, false),
            _ => (Mode::Galton, 10, 6, 0.5, 1.0, true),
        };
        self.mode = m; self.rows = r; self.balls_per_frame = bpf; self.bias = bias; self.speed = sp; self.show_curve = sc;
        self.reset_state();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if kind != PointerKind::Down || buttons == 0 || self.mode != Mode::MonteCarloPi { return; }
        let (nx, ny) = ((x / self.width as f32 * 2.0 - 1.0).clamp(-1.0, 1.0) as f64, (1.0 - y / self.height as f32 * 2.0).clamp(-1.0, 1.0) as f64);
        for _ in 0..40 {
            let (px, py) = ((nx + self.rng.range(-0.08, 0.08)).clamp(-1.0, 1.0), (ny + self.rng.range(-0.08, 0.08)).clamp(-1.0, 1.0));
            let inside = px * px + py * py <= 1.0;
            self.mc_total += 1; if inside { self.mc_inside += 1; }
            self.mc_points.push((px as f32, py as f32, inside));
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        match self.mode {
            Mode::Galton => vec![
                ("Balls Landed".into(), self.landed.to_string()),
                ("Mean Bin".into(), format!("{:.2}", self.mean_bin())),
                ("Std Dev".into(), format!("{:.2}", self.std_dev())),
                ("Max Bin".into(), self.max_bin().to_string()),
                ("Chi² Error".into(), format!("{:.3}", self.chi_square())),
            ],
            Mode::MonteCarloPi => {
                let pi = self.pi_estimate();
                vec![("Pi Estimate".into(), format!("{:.5}", pi)), ("Abs Error".into(), format!("{:.5}", (pi - std::f64::consts::PI).abs())),
                    ("Points Inside".into(), self.mc_inside.to_string()), ("Total Points".into(), self.mc_total.to_string())]
            }
            Mode::RandomWalk => vec![("Walkers".into(), self.walkers.len().to_string()), ("Total Steps".into(), self.walk_steps.to_string()),
                ("Mean Radius".into(), format!("{:.3}", self.mean_radius()))],
        }
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        match self.mode {
            Mode::Galton => Some(("mean_bin".into(), self.mean_bin())),
            Mode::MonteCarloPi => Some(("pi_estimate".into(), self.pi_estimate())),
            Mode::RandomWalk => Some(("mean_radius".into(), self.mean_radius())),
        }
    }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        dl.clear(STAGE_BG);
        let (w, h) = (width.max(64) as f32, height.max(64) as f32);
        match self.mode { Mode::Galton => self.render_galton(dl, w, h), Mode::MonteCarloPi => self.render_monte_carlo(dl, w, h), Mode::RandomWalk => self.render_random_walk(dl, w, h) }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run_galton(seed: u64, bias: f64, steps: usize) -> GaltonSim {
        let mut sim = GaltonSim::new(800, 600, seed);
        sim.set_param("rows", ParamValue::Int(10)); sim.set_param("balls_per_frame", ParamValue::Int(24)); sim.set_param("bias", ParamValue::Float(bias));
        for _ in 0..steps { sim.step(1.0 / 60.0); }
        sim
    }
    #[test]
    fn fair_board_symmetric_mean_near_center() {
        let sim = run_galton(1337, 0.5, 700);
        assert!(sim.landed > 500, "too few landed: {}", sim.landed);
        assert!((sim.mean_bin() - 5.0).abs() < 0.25, "fair mean not centered: {}", sim.mean_bin());
        assert!(sim.std_dev() > 0.8 && sim.std_dev() < 2.5 && sim.chi_square().is_finite());
    }
    #[test]
    fn bias_shifts_mean() {
        let (fair, biased) = (run_galton(1337, 0.5, 700), run_galton(1337, 0.75, 700));
        assert!(biased.landed > 500 && biased.mean_bin() > fair.mean_bin() + 1.5 && (biased.mean_bin() - 7.5).abs() < 0.35);
    }
    #[test]
    fn render_emits_circles_and_segments() {
        let mut sim = run_galton(42, 0.5, 120);
        let mut dl = DrawList::default();
        assert!(sim.render_drawlist(&mut dl, 800, 600) && dl.circles.len() >= 70 && dl.segments.len() >= 80);
        for c in dl.circles.chunks_exact(7) { assert!(c[0].is_finite() && c[1].is_finite() && c[2] > 0.0 && (0.0..=1.0).contains(&c[6])); }
        for s in dl.segments.chunks_exact(8) { assert!(s[0].is_finite() && s[1].is_finite() && s[2].is_finite() && s[3].is_finite() && (0.0..=1.0).contains(&s[7])); }
        sim.apply_preset("monte_carlo_pi"); for _ in 0..20 { sim.step(1.0 / 60.0); }
        dl.clear(STAGE_BG);
        assert!(sim.render_drawlist(&mut dl, 800, 600) && dl.circles.len() >= 140 && dl.segments.len() >= 32);
    }
    #[test]
    fn deterministic_with_seed() {
        let (a, b) = (run_galton(2024, 0.5, 200), run_galton(2024, 0.5, 200));
        assert_eq!((&a.bins, a.landed, a.mean_bin()), (&b.bins, b.landed, b.mean_bin()));
        let c = run_galton(9999, 0.5, 200);
        assert!(a.bins != c.bins || a.mean_bin() != c.mean_bin());
    }
    #[test]
    fn presets_and_metrics_work() {
        for id in ["fair", "biased", "wide", "gaussian", "monte_carlo_pi"] {
            let mut sim = GaltonSim::new(800, 600, 1337);
            sim.apply_preset(id); for _ in 0..120 { sim.step(1.0 / 60.0); }
            assert!(sim.metrics().len() >= 3 && sim.primary_metric().expect("primary").1.is_finite(), "{id} bad metrics");
            let mut dl = DrawList::default();
            assert!(sim.render_drawlist(&mut dl, 800, 600) && !dl.circles.is_empty() && !dl.segments.is_empty(), "{id} empty drawlist");
        }
        let mut mc = GaltonSim::new(800, 600, 7); mc.apply_preset("monte_carlo_pi");
        for _ in 0..60 { mc.step(1.0 / 60.0); }
        assert!((mc.pi_estimate() - std::f64::consts::PI).abs() < 0.25);
    }
}
