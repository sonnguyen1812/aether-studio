//! Hopfield network associative memory.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const MAXN: usize = 100;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("neurons", "Neurons (k×k)", 25.0, 100.0, 1.0, 64.0),
    ParamSpec::range("patterns", "Stored Patterns", 1.0, 10.0, 1.0, 3.0),
    ParamSpec::range("noise", "Input Noise", 0.0, 0.6, 0.02, 0.2),
    ParamSpec::range("temperature", "Temperature", 0.001, 2.0, 0.05, 0.1),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "letter_A", name: "Recall Letter A" },
    PresetSpec { id: "letter_X", name: "Recall Letter X" },
    PresetSpec { id: "noisy_recall", name: "Noisy Recall" },
    PresetSpec { id: "crosstalk", name: "Crosstalk" },
    PresetSpec { id: "energy_descent", name: "Energy Descent" },
];
// 5x5 glyphs resampled onto the k×k grid: A, X, T, H, O, C, L, U, Z, E.
const GLYPHS: &[&[&str; 5]] = &[
    &[".###.", "#...#", "#...#", "#####", "#...#"],
    &["#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
    &["#####", "..#..", "..#..", "..#..", "..#.."],
    &["#...#", "#...#", "#####", "#...#", "#...#"],
    &[".###.", "#...#", "#...#", "#...#", ".###."],
    &[".####", "#....", "#....", "#....", ".####"],
    &["#....", "#....", "#....", "#....", "#####"],
    &["#...#", "#...#", "#...#", "#...#", ".###."],
    &["#####", "...#.", "..#..", ".#...", "#####"],
    &["#####", "#....", "####.", "#....", "#####"],
];
pub struct HopfieldSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String,
    n: usize, k: usize, pattern_count: usize, noise: f64, temperature: f64, time_scale: f64,
    steps: u64, acc: f64, weights: Vec<f64>, patterns: Vec<Vec<f64>>, state: Vec<f64>,
    target: usize, energy: f64, overlap: f64, accuracy: f64,
}
impl HopfieldSim {
    pub const META: SimMeta = SimMeta {
        id: "hopfield", name: "Hopfield Network Memory", category: "Complex Systems",
        description: "Hopfield associative memory: Hebbian weights store pixel patterns and asynchronous update descends the energy landscape to recall a corrupted pattern.",
        equation: "w_ij = (1/N) Σ_μ ξ_i^μ ξ_j^μ (i≠j),  E = −½ Σ w_ij s_i s_j,  s_i ← sign(Σ_j w_ij s_j)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed: seed.max(1), rng: Rng::new(seed.max(1)), preset: "letter_A".into(),
            n: 64, k: 8, pattern_count: 3, noise: 0.2, temperature: 0.1, time_scale: 1.0,
            steps: 0, acc: 0.0, weights: vec![0.0; MAXN * MAXN], patterns: Vec::new(),
            state: vec![-1.0; MAXN], target: 0, energy: 0.0, overlap: 0.0, accuracy: 0.0,
        };
        s.reset();
        s
    }
    fn draw_letter(&self, idx: usize, k: usize) -> Vec<f64> {
        let glyph = GLYPHS[idx % GLYPHS.len()];
        let mut p = vec![-1.0; k * k];
        for y in 0..k {
            let ty = (y * 5 / k).min(4);
            for x in 0..k {
                if glyph[ty].as_bytes()[(x * 5 / k).min(4)] == b'#' { p[y * k + x] = 1.0; }
            }
        }
        p
    }
    fn compute(&mut self) {
        let n = self.n;
        if n == 0 || self.patterns.is_empty() { self.energy = 0.0; self.overlap = 0.0; self.accuracy = 0.0; return; }
        let (mut ov, mut matches) = (0.0, 0usize);
        let pat = &self.patterns[self.target % self.patterns.len()];
        for i in 0..n {
            let prod = self.state[i] * pat[i];
            ov += prod;
            if prod > 0.0 { matches += 1; }
        }
        let mut e = 0.0;
        for i in 0..n {
            let row = i * MAXN;
            for j in 0..n {
                if i != j { e -= 0.5 * self.weights[row + j] * self.state[i] * self.state[j]; }
            }
        }
        self.energy = e;
        self.overlap = ov / n as f64;
        self.accuracy = matches as f64 / n as f64;
    }
    fn update_once(&mut self) {
        let n = self.n;
        if n == 0 || self.patterns.is_empty() { return; }
        let i = (self.rng.range(0.0, n as f64) as usize).min(n - 1);
        let row = i * MAXN;
        let mut h = 0.0;
        for j in 0..n { h += self.weights[row + j] * self.state[j]; }
        let p = 1.0 / (1.0 + (-2.0 * h / self.temperature.max(1e-3)).exp());
        self.state[i] = if self.rng.range(0.0, 1.0) < p { 1.0 } else { -1.0 };
        self.compute();
        self.steps += 1;
    }
    fn grid_layout(&self, width: f32, height: f32) -> (f32, f32, f32) {
        let k = self.k.max(1) as f32;
        let cell = width.min(height) * 0.64 / k;
        (width * 0.5 - cell * k * 0.5, height * 0.5 - cell * k * 0.5, cell)
    }
}
impl Simulation for HopfieldSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(1); self.height = height.max(1); }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1));
        self.k = ((self.n as f64).sqrt().round() as usize).clamp(5, 10);
        self.n = self.k * self.k;
        self.steps = 0; self.acc = 0.0;
        self.pattern_count = self.pattern_count.clamp(1, GLYPHS.len());
        self.patterns.clear();
        for m in 0..self.pattern_count { self.patterns.push(self.draw_letter(m, self.k)); }
        self.weights.fill(0.0);
        let (n, inv_n) = (self.n, 1.0 / self.n as f64);
        for i in 0..n {
            for j in 0..n {
                if i == j { continue; }
                let mut w = 0.0;
                for p in &self.patterns { w += p[i] * p[j]; }
                self.weights[i * MAXN + j] = w * inv_n;
            }
        }
        let pat = self.patterns[self.target % self.patterns.len()].clone();
        for i in 0..n {
            self.state[i] = if self.rng.range(0.0, 1.0) < self.noise { -pat[i] } else { pat[i] };
        }
        self.compute();
    }
    fn step(&mut self, dt: f32) {
        if self.n == 0 { return; }
        let dt = if dt.is_finite() && dt > 0.0 { dt as f64 } else { 1.0 / 60.0 };
        self.acc += self.time_scale * dt * 60.0;
        let updates = (self.acc.floor() as usize).min(16);
        self.acc -= updates as f64;
        for _ in 0..updates { self.update_once(); }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().filter(|v| v.is_finite());
        match key {
            "neurons" => { self.n = (f.unwrap_or(64.0).round() as usize).clamp(25, 100); self.reset(); }
            "patterns" => { self.pattern_count = (f.unwrap_or(3.0).round() as usize).clamp(1, 10); self.reset(); }
            "noise" => { self.noise = f.unwrap_or(0.2).clamp(0.0, 0.6); self.reset(); }
            "temperature" => self.temperature = f.unwrap_or(0.1).clamp(0.001, 2.0),
            "time_scale" => self.time_scale = f.unwrap_or(1.0).clamp(0.1, 3.0),
            "seed" => { self.seed = f.unwrap_or(1337.0).max(1.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "neurons" => ParamValue::Float(self.n as f64),
            "patterns" => ParamValue::Float(self.pattern_count as f64),
            "noise" => ParamValue::Float(self.noise),
            "temperature" => ParamValue::Float(self.temperature),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Float(self.seed as f64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id {
            "letter_A" | "letter_X" | "noisy_recall" | "crosstalk" | "energy_descent" => id.to_string(),
            _ => "letter_A".into(),
        };
        match self.preset.as_str() {
            "letter_X" => { self.target = 1; self.pattern_count = 3; self.noise = 0.15; self.temperature = 0.05; }
            "noisy_recall" => { self.target = 0; self.pattern_count = 3; self.noise = 0.35; self.temperature = 0.1; }
            "crosstalk" => { self.target = 0; self.pattern_count = 8; self.noise = 0.25; self.temperature = 0.4; }
            "energy_descent" => { self.target = 2; self.pattern_count = 3; self.noise = 0.3; self.temperature = 0.01; }
            _ => { self.target = 0; self.pattern_count = 3; self.noise = 0.2; self.temperature = 0.1; }
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let (x0, y0, cell) = self.grid_layout(self.width.max(1) as f32, self.height.max(1) as f32);
        if cell <= 0.0 { return; }
        let (fx, fy) = ((x - x0) / cell, (y - y0) / cell);
        if fx < 0.0 || fy < 0.0 { return; }
        let (gx, gy) = (fx.floor() as usize, fy.floor() as usize);
        if gx < self.k && gy < self.k {
            let i = gy * self.k + gx;
            if i < self.n { self.state[i] = -self.state[i]; self.compute(); }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Overlap".into(), format!("{:+.3}", self.overlap)),
            ("Recall Accuracy".into(), format!("{:.1}%", self.accuracy * 100.0)),
            ("Energy".into(), format!("{:+.3}", self.energy)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Overlap".into(), self.overlap)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let k = self.k.max(1);
        let (x0, y0, cell) = self.grid_layout(width as f32, height as f32);
        if cell <= 0.0 { return false; }
        let pat_idx = self.target % self.patterns.len().max(1);
        if let Some(pat) = self.patterns.get(pat_idx) {
            for i in 0..self.n {
                if pat[i] > 0.0 {
                    let (gx, gy) = ((i % k) as f32, (i / k) as f32);
                    dl.circle(x0 + (gx + 0.5) * cell, y0 + (gy + 0.5) * cell, cell * 0.48, [0.45, 0.32, 0.20], 0.35);
                }
            }
        }
        for i in 0..self.n {
            let (gx, gy) = ((i % k) as f32, (i / k) as f32);
            let col = if self.state[i] > 0.0 { [0.86, 0.62, 0.34] } else { [0.18, 0.22, 0.26] };
            dl.circle(x0 + (gx + 0.5) * cell, y0 + (gy + 0.5) * cell, cell * 0.38, col, 0.95);
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noisy_recall_converges() {
        let mut s = HopfieldSim::new(800, 600, 7);
        s.apply_preset("noisy_recall");
        let m0 = s.overlap;
        assert!(m0 < 0.6, "initial overlap should be noisy: {m0}");
        for _ in 0..400 { s.update_once(); }
        assert!(s.overlap > 0.8, "overlap should converge: m0={m0}, m={}", s.overlap);
        assert!(s.overlap > m0 && s.accuracy > 0.9, "recall should increase accuracy: {}", s.accuracy);
    }
    #[test]
    fn energy_decreases_at_low_temperature() {
        let mut s = HopfieldSim::new(800, 600, 7);
        s.apply_preset("energy_descent");
        s.set_param("temperature", ParamValue::Float(0.001));
        let e0 = s.energy;
        let mut delta_sum = 0.0;
        for _ in 0..300 {
            let before = s.energy;
            s.update_once();
            delta_sum += s.energy - before;
        }
        let avg_delta = delta_sum / 300.0;
        assert!(avg_delta <= 1e-6, "energy should decrease on average: avg_delta={avg_delta}");
        assert!(s.energy < e0 - 1.0, "energy should drop substantially: e0={e0}, e={}", s.energy);
    }
    #[test]
    fn render_presets_and_pointer() {
        let mut s = HopfieldSim::new(800, 600, 3);
        for p in ["letter_A", "letter_X", "noisy_recall", "crosstalk", "energy_descent"] {
            s.apply_preset(p);
            for _ in 0..10 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert_eq!(dl.circles.len() % 7, 0, "circles buffer must be 7 floats per circle");
            assert!(dl.circles.len() / 7 >= s.k * s.k, "must emit at least k*k circles");
        }
        s.apply_preset("letter_A");
        let before = s.state[0];
        let (x0, y0, cell) = s.grid_layout(s.width as f32, s.height as f32);
        s.pointer(PointerKind::Down, x0 + 0.5 * cell, y0 + 0.5 * cell, 1);
        assert_eq!(s.state[0], -before, "pointer should flip clicked neuron");
        let keys: Vec<String> = s.metrics().into_iter().map(|(k, _)| k).collect();
        assert!(["Overlap", "Recall Accuracy", "Energy", "Steps"].iter().all(|k| keys.iter().any(|x| x == k)));
        assert_eq!(s.primary_metric().map(|(k, _)| k), Some("Overlap".to_string()));
        assert_eq!(s.param("neurons"), Some(ParamValue::Float(64.0)));
    }
}
