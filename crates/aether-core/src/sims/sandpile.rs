use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;
use std::collections::VecDeque;

const SOURCE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "center", label: "Central Point" }, SelectOption { value: "random", label: "Random Rain" },
    SelectOption { value: "two", label: "Two Sources" }, SelectOption { value: "inverted", label: "Inverted Ring" },
];
const PATTERN_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "height", label: "Final Height" }, SelectOption { value: "topples", label: "Topple Count" },
];
const RESET_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "empty", label: "Empty" }, SelectOption { value: "noise", label: "Random Prefill" },
    SelectOption { value: "inverted", label: "Inverted Hole" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("source", "Source", "center", SOURCE_OPTIONS),
    ParamSpec::range("add_rate", "Grains / Frame", 1.0, 64.0, 1.0, 12.0),
    ParamSpec::range("threshold", "Topple Threshold", 4.0, 8.0, 1.0, 4.0),
    ParamSpec::select("pattern_mode", "Pattern Mode", "height", PATTERN_OPTIONS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::select("reset_mode", "Reset Mode", "empty", RESET_OPTIONS),
    ParamSpec::toggle("avalanche_highlight", "Avalanche Highlight", true),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "central_point", name: "Central Point" }, PresetSpec { id: "random_rain", name: "Random Rain" },
    PresetSpec { id: "two_sources", name: "Two Sources" }, PresetSpec { id: "inverted_hole", name: "Inverted Hole" },
    PresetSpec { id: "avalanche", name: "Avalanche" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceMode { Center, Random, Two, Inverted }
impl SourceMode {
    fn from_id(s: &str) -> Self {
        match s { "random" => Self::Random, "two" => Self::Two, "inverted" => Self::Inverted, _ => Self::Center }
    }
    fn id(self) -> &'static str {
        match self { Self::Center => "center", Self::Random => "random", Self::Two => "two", Self::Inverted => "inverted" }
    }
    fn label(self) -> &'static str {
        match self { Self::Center => "Central Point", Self::Random => "Random Rain", Self::Two => "Two Sources", Self::Inverted => "Inverted Ring" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PatternMode { Height, Topples }
impl PatternMode {
    fn from_id(s: &str) -> Self { if s == "topples" { Self::Topples } else { Self::Height } }
    fn id(self) -> &'static str { if self == Self::Topples { "topples" } else { "height" } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResetMode { Empty, Noise, Inverted }
impl ResetMode {
    fn from_id(s: &str) -> Self { match s { "noise" => Self::Noise, "inverted" => Self::Inverted, _ => Self::Empty } }
    fn id(self) -> &'static str { match self { Self::Empty => "empty", Self::Noise => "noise", Self::Inverted => "inverted" } }
}

pub struct SandpileSim {
    width: u32, height: u32, seed: u64, rng: Rng,
    grid: Vec<u32>, topples: Vec<u32>, recent_topple: Vec<u32>, field: Vec<f32>,
    queue: VecDeque<usize>,
    source: SourceMode, add_rate: usize, threshold: u32,
    pattern_mode: PatternMode, reset_mode: ResetMode, avalanche_highlight: bool,
    grains_added: u64, lost_grains: u64, total_topplings: u64,
    last_avalanche: u64, max_avalanche: u64, avalanche_history: VecDeque<u64>,
    frame: u32, pointer_down: bool, pointer_cell: Option<usize>,
}
impl SandpileSim {
    pub const META: SimMeta = SimMeta {
        id: "sandpile",
        name: "Abelian Sandpile",
        category: "Statistical",
        description: "2D Abelian sandpile at toppling threshold 4 with bulk relaxation, avalanche tracking, and self-organized criticality.",
        equation: "z(x,y) ≥ 4 ⇒ z(x,y) −= 4, z(neighbors) += 1",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed }, rng: Rng::new(seed),
            grid: Vec::new(), topples: Vec::new(), recent_topple: Vec::new(), field: Vec::new(),
            queue: VecDeque::new(), source: SourceMode::Center, add_rate: 12, threshold: 4,
            pattern_mode: PatternMode::Height, reset_mode: ResetMode::Empty, avalanche_highlight: true,
            grains_added: 0, lost_grains: 0, total_topplings: 0, last_avalanche: 0, max_avalanche: 0,
            avalanche_history: VecDeque::new(), frame: 1, pointer_down: false, pointer_cell: None,
        };
        sim.reset();
        sim
    }
    fn cell_at(&self, x: f32, y: f32) -> Option<usize> {
        let (w, h) = (self.width as usize, self.height as usize);
        if w == 0 || h == 0 || !x.is_finite() || !y.is_finite() { return None; }
        let cx = (x.floor() as isize).clamp(0, w as isize - 1) as usize;
        let cy = (y.floor() as isize).clamp(0, h as isize - 1) as usize;
        Some(cy * w + cx)
    }
    fn next_source_cell(&mut self) -> usize {
        let (w, h) = (self.width as usize, self.height as usize);
        let (cx, cy) = (w / 2, h / 2);
        match self.source {
            SourceMode::Center => cy * w + cx,
            SourceMode::Random => ((self.rng.next_u64() as usize % h) * w + (self.rng.next_u64() as usize % w)),
            SourceMode::Two => {
                let x = if self.grains_added % 2 == 0 { (w / 3).max(1) } else { (2 * w / 3).min(w - 1) };
                cy * w + x
            }
            SourceMode::Inverted => {
                let rad = ((w.min(h) as f64) * 0.22).max(2.0);
                let ang = self.rng.range(0.0, std::f64::consts::TAU);
                let r = rad * self.rng.next_f64().sqrt();
                let x = (cx as f64 + r * ang.cos()).round().clamp(0.0, (w - 1) as f64) as usize;
                let y = (cy as f64 + r * ang.sin()).round().clamp(0.0, (h - 1) as f64) as usize;
                y * w + x
            }
        }
    }
    fn add_grain(&mut self, idx: usize) {
        if idx >= self.grid.len() { return; }
        self.grid[idx] += 1;
        self.grains_added += 1;
        if self.grid[idx] >= self.threshold { self.queue.push_back(idx); }
    }
    fn record_avalanche(&mut self, av: u64) {
        self.last_avalanche = av;
        if av > self.max_avalanche { self.max_avalanche = av; }
        self.avalanche_history.push_back(av);
        if self.avalanche_history.len() > 512 { self.avalanche_history.pop_front(); }
    }
    fn relax(&mut self) -> u64 {
        let (w, h, th) = (self.width as usize, self.height as usize, self.threshold);
        let mut toppled = 0u64;
        while let Some(idx) = self.queue.pop_front() {
            let val = self.grid[idx];
            if val < th { continue; }
            let k = val / th;
            self.grid[idx] = val % th;
            self.topples[idx] = self.topples[idx].saturating_add(k);
            self.recent_topple[idx] = self.frame;
            let ku = k as u64;
            self.total_topplings += ku;
            toppled += ku;
            let (x, y) = ((idx % w) as isize, (idx / w) as isize);
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if nx >= 0 && nx < w as isize && ny >= 0 && ny < h as isize {
                    let n = ny as usize * w + nx as usize;
                    self.grid[n] += k;
                    if self.grid[n] >= th { self.queue.push_back(n); }
                } else { self.lost_grains += ku; }
            }
            if th > 4 { self.lost_grains += (th - 4) as u64 * ku; }
        }
        toppled
    }
}
impl Simulation for SandpileSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64); self.height = height.max(64); self.reset();
    }
    fn reset(&mut self) {
        let (w, h) = (self.width as usize, self.height as usize);
        let n = w * h;
        self.grid = vec![0; n];
        self.topples = vec![0; n];
        self.recent_topple = vec![0; n];
        self.field = vec![0.0; n];
        self.queue.clear();
        self.avalanche_history.clear();
        self.rng = Rng::new(self.seed);
        self.grains_added = 0; self.lost_grains = 0; self.total_topplings = 0;
        self.last_avalanche = 0; self.max_avalanche = 0;
        self.frame = 1; self.pointer_down = false; self.pointer_cell = None;
        let th = self.threshold;
        let mut added = 0u64;
        match self.reset_mode {
            ResetMode::Empty => {}
            ResetMode::Noise => {
                for i in 0..n {
                    let v = if self.rng.next_u64() % 100 < 68 { th - 1 } else { th - 2 };
                    self.grid[i] = v; added += v as u64;
                }
            }
            ResetMode::Inverted => {
                let fill = th - 1;
                let (cx, cy, rad) = (w as f32 * 0.5, h as f32 * 0.5, w.min(h) as f32 * 0.22);
                for y in 0..h {
                    for x in 0..w {
                        let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                        if dx * dx + dy * dy > rad * rad {
                            self.grid[y * w + x] = fill; added += fill as u64;
                        }
                    }
                }
            }
        }
        self.grains_added = added;
    }
    fn step(&mut self, _dt: f32) {
        self.frame = self.frame.wrapping_add(1);
        if self.frame == 0 { self.frame = 1; }
        let pointer_idx = if self.pointer_down { self.pointer_cell } else { None };
        for _ in 0..self.add_rate {
            let idx = pointer_idx.unwrap_or_else(|| self.next_source_cell());
            self.add_grain(idx);
            let av = self.relax();
            self.record_avalanche(av);
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "source" => if let Some(s) = value.as_str() { self.source = SourceMode::from_id(s); },
            "add_rate" => if let Some(v) = value.as_i64() { self.add_rate = v.clamp(1, 64) as usize; },
            "threshold" => if let Some(v) = value.as_i64() { self.threshold = v.clamp(4, 8) as u32; },
            "pattern_mode" => if let Some(s) = value.as_str() { self.pattern_mode = PatternMode::from_id(s); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.clamp(1, 9999) as u64; self.rng = Rng::new(self.seed); },
            "reset_mode" => if let Some(s) = value.as_str() { self.reset_mode = ResetMode::from_id(s); },
            "avalanche_highlight" => if let Some(b) = value.as_bool() { self.avalanche_highlight = b; },
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "source" => ParamValue::Str(self.source.id().into()),
            "add_rate" => ParamValue::Int(self.add_rate as i64),
            "threshold" => ParamValue::Int(self.threshold as i64),
            "pattern_mode" => ParamValue::Str(self.pattern_mode.id().into()),
            "seed" => ParamValue::Int(self.seed as i64),
            "reset_mode" => ParamValue::Str(self.reset_mode.id().into()),
            "avalanche_highlight" => ParamValue::Bool(self.avalanche_highlight),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        let (src, rst, rate, pat) = match preset_id {
            "random_rain" => (SourceMode::Random, ResetMode::Empty, 32, PatternMode::Height),
            "two_sources" => (SourceMode::Two, ResetMode::Empty, 24, PatternMode::Topples),
            "inverted_hole" => (SourceMode::Inverted, ResetMode::Inverted, 16, PatternMode::Height),
            "avalanche" => (SourceMode::Center, ResetMode::Noise, 32, PatternMode::Topples),
            _ => (SourceMode::Center, ResetMode::Empty, 24, PatternMode::Height),
        };
        self.source = src; self.reset_mode = rst; self.add_rate = rate;
        self.threshold = 4; self.pattern_mode = pat; self.avalanche_highlight = true;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => if buttons & 1 != 0 {
                self.pointer_down = true;
                self.pointer_cell = self.cell_at(x, y);
                if let Some(idx) = self.pointer_cell {
                    self.frame = self.frame.wrapping_add(1);
                    if self.frame == 0 { self.frame = 1; }
                    for _ in 0..4 { self.add_grain(idx); let av = self.relax(); self.record_avalanche(av); }
                }
            },
            PointerKind::Move => if self.pointer_down && buttons & 1 != 0 {
                if let Some(idx) = self.cell_at(x, y) {
                    if self.pointer_cell != Some(idx) {
                        self.pointer_cell = Some(idx);
                        self.add_grain(idx);
                        let av = self.relax();
                        self.record_avalanche(av);
                    }
                }
            },
            PointerKind::Up => { self.pointer_down = false; self.pointer_cell = None; }
            PointerKind::Wheel => {
                let delta: i64 = if buttons == 0 { 2 } else { -2 };
                self.add_rate = (self.add_rate as i64 + delta).clamp(1, 64) as usize;
            }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mean = if self.avalanche_history.is_empty() { 0.0 } else {
            self.avalanche_history.iter().sum::<u64>() as f64 / self.avalanche_history.len() as f64
        };
        vec![
            ("Source".into(), self.source.label().into()),
            ("Grains Added".into(), format!("{}", self.grains_added)),
            ("Total Topples".into(), format!("{}", self.total_topplings)),
            ("Last Avalanche".into(), format!("{}", self.last_avalanche)),
            ("Mean Avalanche".into(), format!("{:.1}", mean)),
            ("Lost to Sink".into(), format!("{}", self.lost_grains)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Avalanche Size".into(), self.last_avalanche as f64))
    }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (self.width as usize, self.height as usize);
        let n = w * h;
        if n == 0 || out.len() < n * 4 || width as usize != w || height as usize != h { return false; }
        if self.field.len() != n { self.field.resize(n, 0.0); }
        let (min_v, max_v) = match self.pattern_mode {
            PatternMode::Height => {
                for i in 0..n { self.field[i] = self.grid[i] as f32; }
                (0.0f32, self.threshold.saturating_sub(1).max(1) as f32)
            }
            PatternMode::Topples => {
                let max_t = self.topples.iter().copied().max().unwrap_or(0);
                let denom = (max_t as f32 + 1.0).ln().max(1e-6);
                for i in 0..n { self.field[i] = ((self.topples[i] as f32 + 1.0).ln() / denom).clamp(0.0, 1.0); }
                (0.0f32, 1.0f32)
            }
        };
        write_field(&self.field, w, h, out, colormap, min_v, max_v);
        if self.avalanche_highlight {
            let frame = self.frame;
            for i in 0..n {
                if self.recent_topple[i] == frame {
                    let o = i * 4;
                    out[o] = (out[o] as f32 * 0.35 + 204.0 * 0.65) as u8;
                    out[o + 1] = (out[o + 1] as f32 * 0.35 + 108.0 * 0.65) as u8;
                    out[o + 2] = (out[o + 2] as f32 * 0.35 + 64.0 * 0.65) as u8;
                    out[o + 3] = 255;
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
    fn grains_conserved_and_all_cells_relaxed() {
        let mut sim = SandpileSim::new(64, 64, 42);
        sim.set_param("add_rate", ParamValue::Int(10));
        for _ in 0..25 { sim.step(1.0 / 60.0); }
        assert!(sim.total_topplings > 0, "center pile should topple");
        assert!(sim.grid.iter().all(|&v| v < sim.threshold), "unstable cell left");
        let sum_height: u64 = sim.grid.iter().map(|&v| v as u64).sum();
        assert_eq!(sim.lost_grains, 0, "central pile should not reach boundary");
        assert_eq!(sim.grains_added, sum_height, "grains must be conserved");
        assert_eq!(sim.grains_added, sum_height + sim.lost_grains);
    }
    #[test]
    fn presets_metrics_and_pointer_work() {
        for preset in ["central_point", "random_rain", "two_sources", "inverted_hole", "avalanche"] {
            let mut sim = SandpileSim::new(64, 64, 1337);
            sim.apply_preset(preset);
            for _ in 0..12 { sim.step(1.0 / 60.0); }
            assert!(sim.grid.iter().all(|&v| v < sim.threshold), "{preset} unstable");
            let sum_height: u64 = sim.grid.iter().map(|&v| v as u64).sum();
            assert_eq!(sim.grains_added, sum_height + sim.lost_grains, "{preset} conservation");
            assert!((4..=6).contains(&sim.metrics().len()));
            let pm = sim.primary_metric().expect("primary metric present");
            assert!(pm.1.is_finite() && pm.1 >= 0.0);
        }
        let mut sim = SandpileSim::new(64, 64, 7);
        let rate0 = sim.add_rate;
        sim.pointer(PointerKind::Down, 20.0, 20.0, 1);
        sim.pointer(PointerKind::Move, 22.0, 21.0, 1);
        sim.pointer(PointerKind::Up, 22.0, 21.0, 0);
        assert!(!sim.pointer_down && sim.grains_added > 0);
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        assert!(sim.add_rate > rate0);
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 1);
        assert_eq!(sim.add_rate, rate0);
    }
    #[test]
    fn render_produces_multiple_colors() {
        let mut sim = SandpileSim::new(64, 64, 1337);
        sim.apply_preset("central_point");
        for _ in 0..20 { sim.step(1.0 / 60.0); }
        let mut buf = vec![0u8; 64 * 64 * 4];
        assert!(sim.render_field(&mut buf, 64, 64, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        let distinct: std::collections::HashSet<_> =
            buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
        assert!(distinct.len() >= 3, "got {} colors", distinct.len());
    }
}
