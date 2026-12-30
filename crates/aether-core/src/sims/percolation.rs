use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};
const G: usize = 96;
const N: usize = G * G;
const PC: f64 = 0.5927;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { let mut x = self.0; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.0 = x; x }
    fn unit(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
}
fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = (h.fract() + 1.0).fract() * 6.0;
    let (i, f) = (h.floor() as i32, h - h.floor());
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match i % 6 { 0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t], 3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q] }
}
const MODES: &[SelectOption] = &[
    SelectOption { value: "site", label: "Site" }, SelectOption { value: "bond", label: "Bond" },
    SelectOption { value: "invasion", label: "Invasion" }, SelectOption { value: "sweep", label: "Sweep" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("occupancy", "Occupancy p", 0.0, 1.0, 0.005, PC),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::range("cell_size", "Cell Size", 2.0, 12.0, 1.0, 6.0),
    ParamSpec::toggle("show_spanning", "Show Spanning", true),
    ParamSpec::select("mode", "Mode", "site", MODES),
    ParamSpec::range("growth_rate", "Growth Rate", 0.1, 20.0, 0.1, 2.0),
    ParamSpec::toggle("highlight_largest", "Highlight Largest", true),
    ParamSpec::range("time_scale", "Time Scale", 0.0, 4.0, 0.05, 1.0),
    ParamSpec::button("reset", "Reset"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "random_site", name: "Random Site" }, PresetSpec { id: "spanning", name: "Spanning Cluster" },
    PresetSpec { id: "threshold", name: "Near Threshold" }, PresetSpec { id: "invasion", name: "Invasion Growth" },
    PresetSpec { id: "lattice", name: "Lattice Clusters" },
];

pub struct PercolationSim {
    occ: Vec<u8>, bonds: Vec<u8>, cluster: Vec<u32>, weights: Vec<f32>, frontier: Vec<usize>, sizes: Vec<u32>, spans: Vec<bool>,
    occupancy: f64, seed: u64, rng: Rng, cell_size: f64, show_spanning: bool, mode: String, growth_rate: f64,
    highlight_largest: bool, time_scale: f64, cluster_count: usize, largest: u32, largest_id: u32, spanning: bool, steps: u64, acc: f64, sweep_dir: i8,
}
impl PercolationSim {
    pub const META: SimMeta = SimMeta {
        id: "percolation", name: "Percolation & Clusters", category: "Statistical",
        description: "2D site/bond percolation on a lattice with union-find cluster labeling, spanning cluster detection, and p vs p_c ~ 0.5927 threshold.",
        equation: "p_c(site, square) = 0.592746; P_inf = S_max / N", controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(_w: u32, _h: u32, seed: u64) -> Self {
        let mut s = Self {
            occ: vec![0; N], bonds: vec![0; N], cluster: vec![0; N], weights: vec![0.0; N], frontier: Vec::new(), sizes: Vec::new(), spans: Vec::new(),
            occupancy: PC, seed, rng: Rng(seed.max(1)), cell_size: 6.0, show_spanning: true, mode: "site".into(),
            growth_rate: 2.0, highlight_largest: true, time_scale: 1.0, cluster_count: 0, largest: 0, largest_id: 0, spanning: false, steps: 0, acc: 0.0, sweep_dir: 1,
        };
        s.reset(); s
    }
    fn generate(&mut self) {
        self.steps = 0; self.acc = 0.0; self.sweep_dir = 1;
        self.rng = Rng(self.seed.max(1) ^ 0x9e3779b97f4a7c15);
        for w in &mut self.weights { *w = self.rng.unit() as f32; }
        self.occ.fill(0); self.bonds.fill(0);
        match self.mode.as_str() {
            "invasion" => { self.frontier.clear(); self.occ[0] = 1; self.push_neighbors(0); }
            "bond" => {
                for i in 0..N {
                    let mut b = 0u8;
                    if self.rng.unit() < self.occupancy { b |= 1; }
                    if self.rng.unit() < self.occupancy { b |= 2; }
                    self.bonds[i] = b; if b != 0 { self.occ[i] = 1; }
                }
                for r in 0..G { for c in 0..G {
                    let i = r * G + c;
                    if c + 1 < G && (self.bonds[i] & 1) != 0 { self.occ[i + 1] = 1; }
                    if r + 1 < G && (self.bonds[i] & 2) != 0 { self.occ[i + G] = 1; }
                }}
            }
            _ => for i in 0..N { if self.rng.unit() < self.occupancy { self.occ[i] = 1; } },
        }
        self.relabel();
    }
    fn push_neighbors(&mut self, idx: usize) {
        let (r, c) = (idx / G, idx % G);
        for j in [if c > 0 { Some(idx - 1) } else { None }, if c + 1 < G { Some(idx + 1) } else { None },
                  if r > 0 { Some(idx - G) } else { None }, if r + 1 < G { Some(idx + G) } else { None }].into_iter().flatten() {
            if self.occ[j] == 0 && !self.frontier.contains(&j) { self.frontier.push(j); }
        }
    }
    fn invade_one(&mut self) -> bool {
        if self.frontier.is_empty() { return false; }
        let (mut best, mut best_w) = (0, f32::MAX);
        for (k, &idx) in self.frontier.iter().enumerate() { if self.weights[idx] < best_w { best_w = self.weights[idx]; best = k; } }
        let idx = self.frontier.swap_remove(best);
        if self.occ[idx] != 0 { return false; }
        self.occ[idx] = 1; self.push_neighbors(idx); true
    }
    fn connected(&self, a: usize, b: usize) -> bool {
        if self.occ[a] == 0 || self.occ[b] == 0 { return false; }
        if self.mode == "bond" { (b == a + 1 && (self.bonds[a] & 1) != 0) || (b == a + G && (self.bonds[a] & 2) != 0) } else { true }
    }
    fn relabel(&mut self) {
        let mut parent: Vec<u32> = (0..N as u32).collect();
        fn find(p: &mut [u32], mut x: u32) -> u32 { while p[x as usize] != x { p[x as usize] = p[p[x as usize] as usize]; x = p[x as usize]; } x }
        for r in 0..G { for c in 0..G {
            let i = r * G + c;
            if self.occ[i] == 0 { continue; }
            let neighbors = [if c > 0 { Some(i - 1) } else { None }, if r > 0 { Some(i - G) } else { None }];
            for prev in neighbors.into_iter().flatten() {
                if self.connected(prev, i) {
                    let ra = find(&mut parent, prev as u32);
                    let rb = find(&mut parent, i as u32);
                    if ra != rb { parent[rb as usize] = ra; }
                }
            }
        }}
        self.cluster.fill(0); self.sizes.clear(); self.spans.clear();
        self.cluster_count = 0; self.largest = 0; self.largest_id = 0; self.spanning = false;
        let (mut root_id, mut flags) = (vec![0u32; N], Vec::new());
        for r in 0..G { for c in 0..G {
            let i = r * G + c;
            if self.occ[i] == 0 { continue; }
            let root = find(&mut parent, i as u32) as usize;
            if root_id[root] == 0 { root_id[root] = (self.sizes.len() + 1) as u32; self.sizes.push(0); self.spans.push(false); flags.push(0); }
            let id = root_id[root]; let k = (id - 1) as usize;
            self.cluster[i] = id; self.sizes[k] += 1;
            if c == 0 { flags[k] |= 1; } if c == G - 1 { flags[k] |= 2; }
            if r == 0 { flags[k] |= 4; } if r == G - 1 { flags[k] |= 8; }
        }}
        for k in 0..self.sizes.len() {
            let f = flags[k];
            let sp = (f & 1 != 0 && f & 2 != 0) || (f & 4 != 0 && f & 8 != 0);
            self.spans[k] = sp; if sp { self.spanning = true; }
            if self.sizes[k] > self.largest { self.largest = self.sizes[k]; self.largest_id = (k + 1) as u32; }
        }
        self.cluster_count = self.sizes.len();
    }
    fn occupied_count(&self) -> usize { self.occ.iter().filter(|&&v| v != 0).count() }
    fn cell_at(&self, x: f32, y: f32, w: u32, h: u32) -> Option<usize> {
        let cs = self.cell_size as f32;
        let (c, r) = (((x - (w as f32 - G as f32 * cs) * 0.5) / cs).floor() as i32, ((y - (h as f32 - G as f32 * cs) * 0.5) / cs).floor() as i32);
        if c >= 0 && c < G as i32 && r >= 0 && r < G as i32 {
            Some(r as usize * G + c as usize)
        } else {
            None
        }
    }
}

impl Simulation for PercolationSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, _width: u32, _height: u32) {}
    fn reset(&mut self) { self.generate(); }
    fn step(&mut self, dt: f32) {
        let dt_eff = (dt as f64).min(0.1) * self.time_scale;
        if dt_eff <= 0.0 { return; }
        match self.mode.as_str() {
            "invasion" => {
                self.acc += dt_eff * self.growth_rate;
                let n = (self.acc.floor() as usize).min(256);
                if n > 0 {
                    self.acc -= n as f64; let mut changed = false;
                    for _ in 0..n { if self.invade_one() { changed = true; self.steps += 1; } else { break; } }
                    if changed { self.relabel(); }
                }
            }
            "sweep" => {
                self.acc += dt_eff * self.growth_rate * 0.05;
                if self.acc >= 1.0 {
                    self.acc = 0.0;
                    self.occupancy = (self.occupancy + self.sweep_dir as f64 * 0.02).clamp(0.0, 1.0);
                    if self.occupancy >= 1.0 || self.occupancy <= 0.0 { self.sweep_dir = -self.sweep_dir; }
                    let (o, d) = (self.occupancy, self.sweep_dir); self.generate();
                    self.occupancy = o; self.sweep_dir = d; self.steps += 1;
                }
            }
            _ => {}
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "occupancy" => if let Some(v) = value.as_f64() { self.occupancy = v.clamp(0.0, 1.0); self.generate(); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; self.generate(); },
            "cell_size" => if let Some(v) = value.as_f64() { self.cell_size = v.clamp(2.0, 12.0); },
            "show_spanning" => if let Some(v) = value.as_bool() { self.show_spanning = v; },
            "mode" => if let Some(v) = value.as_str() { self.mode = v.to_string(); self.generate(); },
            "growth_rate" => if let Some(v) = value.as_f64() { self.growth_rate = v.clamp(0.1, 20.0); },
            "highlight_largest" => if let Some(v) = value.as_bool() { self.highlight_largest = v; },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.0, 4.0); },
            "reset" => self.generate(), _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "occupancy" => ParamValue::Float(self.occupancy), "seed" => ParamValue::Int(self.seed as i64),
            "cell_size" => ParamValue::Float(self.cell_size), "show_spanning" => ParamValue::Bool(self.show_spanning),
            "mode" => ParamValue::Str(self.mode.clone()), "growth_rate" => ParamValue::Float(self.growth_rate),
            "highlight_largest" => ParamValue::Bool(self.highlight_largest), "time_scale" => ParamValue::Float(self.time_scale),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "random_site" | "threshold" => { self.occupancy = PC; self.mode = "site".into(); self.show_spanning = true; self.highlight_largest = true; self.generate(); }
            "spanning" => { self.occupancy = 0.68; self.mode = "site".into(); self.show_spanning = true; self.highlight_largest = true; self.generate(); }
            "invasion" => {
                self.occupancy = 0.55; self.mode = "invasion".into(); self.growth_rate = 4.0; self.show_spanning = true; self.generate();
                for _ in 0..80 { if self.invade_one() { self.steps += 1; } }
                self.relabel();
            }
            "lattice" => { self.occupancy = 0.5; self.mode = "bond".into(); self.show_spanning = true; self.highlight_largest = true; self.generate(); }
            _ => {}
        }
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if !matches!(kind, PointerKind::Down | PointerKind::Move) || (kind == PointerKind::Move && buttons == 0) { return; }
        if let Some(idx) = self.cell_at(x, y, 800, 600) {
            if self.occ[idx] == 0 {
                self.occ[idx] = 1; self.push_neighbors(idx);
                if self.mode == "bond" {
                    let (r, c) = (idx / G, idx % G);
                    self.bonds[idx] |= 3;
                    if c > 0 { self.bonds[idx - 1] |= 1; } if r > 0 { self.bonds[idx - G] |= 2; }
                }
            } else { self.occ[idx] = 0; }
            self.relabel();
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let occ = self.occupied_count();
        vec![
            ("Occupied Fraction".into(), format!("{:.3}", occ as f64 / N as f64)),
            ("Cluster Count".into(), format!("{}", self.cluster_count)),
            ("Largest Cluster".into(), format!("{}", self.largest)),
            ("Spanning".into(), format!("{}", if self.spanning { 1 } else { 0 })),
            ("Order Parameter".into(), format!("{:.4}", self.largest as f64 / N as f64)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Largest Cluster".into(), self.largest as f64)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let cs = self.cell_size as f32;
        let (ox, oy) = ((width as f32 - G as f32 * cs) * 0.5, (height as f32 - G as f32 * cs) * 0.5);
        let rad = (cs * 0.40).max(1.0);
        for r in 0..G { for c in 0..G {
            let i = r * G + c;
            if self.occ[i] == 0 { continue; }
            let cid = self.cluster[i] as usize;
            let is_span = self.show_spanning && cid > 0 && self.spans.get(cid - 1).copied().unwrap_or(false);
            let is_largest = self.highlight_largest && cid == self.largest_id as usize;
            let rgb = if is_span { [1.0, 0.88, 0.25] } else if is_largest { [0.25, 0.92, 1.0] } else {
                let sz = self.sizes.get(cid.saturating_sub(1)).copied().unwrap_or(1) as f32;
                hsv((cid as f32 * 0.6180339) % 1.0, 0.65, 0.55 + 0.35 * (sz / self.largest.max(1) as f32).sqrt())
            };
            let (x, y) = (ox + (c as f32 + 0.5) * cs, oy + (r as f32 + 0.5) * cs);
            dl.circle(x, y, rad, rgb, 0.95);
            if c + 1 < G && self.connected(i, i + 1) { dl.line(x, y, x + cs, y, rgb, 0.75); }
            if r + 1 < G && self.connected(i, i + G) { dl.line(x, y, x, y + cs, rgb, 0.75); }
        }}
        let by = (oy + G as f32 * cs + 12.0).min(height as f32 - 8.0);
        let (bx0, bw) = (ox, G as f32 * cs);
        dl.line(bx0, by, bx0 + bw, by, [0.25, 0.3, 0.36], 0.8);
        dl.line(bx0 + bw * self.occupancy as f32, by - 5.0, bx0 + bw * self.occupancy as f32, by + 5.0, [0.3, 0.95, 0.65], 1.0);
        dl.line(bx0 + bw * PC as f32, by - 7.0, bx0 + bw * PC as f32, by + 7.0, [1.0, 0.35, 0.35], 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sim_at(p: f64) -> PercolationSim {
        let mut s = PercolationSim::new(800, 600, 1337);
        s.set_param("occupancy", ParamValue::Float(p)); s
    }
    #[test]
    fn p0_has_no_clusters() {
        let s = sim_at(0.0);
        assert_eq!(s.cluster_count, 0); assert_eq!(s.largest, 0); assert!(!s.spanning);
    }
    #[test]
    fn p1_is_single_spanning_cluster() {
        let s = sim_at(1.0);
        assert_eq!(s.cluster_count, 1); assert_eq!(s.largest as usize, N); assert!(s.spanning);
    }
    #[test]
    fn cluster_count_decreases_near_threshold() {
        assert!(sim_at(0.60).cluster_count < sim_at(0.25).cluster_count);
    }
    #[test]
    fn render_is_finite_and_non_uniform() {
        let mut s = sim_at(0.55); let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600)); assert!(!dl.circles.is_empty());
        assert!(dl.circles.iter().all(|v| v.is_finite()) && dl.segments.iter().all(|v| v.is_finite()));
        let colors: std::collections::HashSet<_> = dl.circles.chunks_exact(7).map(|ch| (ch[3].to_bits(), ch[4].to_bits(), ch[5].to_bits())).collect();
        assert!(colors.len() > 1);
    }
    #[test]
    fn presets_work() {
        let mut s = PercolationSim::new(800, 600, 42);
        for p in PRESETS {
            s.apply_preset(p.id); assert!(!s.metrics().is_empty());
            let mut dl = DrawList::default(); assert!(s.render_drawlist(&mut dl, 800, 600));
        }
        s.apply_preset("invasion"); assert!(s.largest > 0);
    }
}
