use crate::engine::{
    write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation,
};
use crate::math::Rng;

const MODE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "radial", label: "DLA Radial" }, SelectOption { value: "tree", label: "DLA Tree" },
    SelectOption { value: "eden", label: "Eden Growth" }, SelectOption { value: "percolation", label: "Site Percolation" },
    SelectOption { value: "directed", label: "Directed DLA" },
];
const VIEW_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "time", label: "Growth Time" }, SelectOption { value: "density", label: "Local Density" },
    SelectOption { value: "id", label: "Cluster ID" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("mode", "Growth Mode", "radial", MODE_OPTIONS),
    ParamSpec::range("walkers_per_frame", "Walkers / Frame", 1.0, 64.0, 1.0, 12.0),
    ParamSpec::range("stick_probability", "Stick Probability", 0.05, 1.0, 0.01, 0.6),
    ParamSpec::select("view", "View Mode", "time", VIEW_OPTIONS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("clear", "Clear Cluster"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "dla_radial", name: "DLA Radial" }, PresetSpec { id: "dla_tree", name: "DLA Tree" },
    PresetSpec { id: "eden_growth", name: "Eden Growth" }, PresetSpec { id: "percolation", name: "Percolation" },
    PresetSpec { id: "directed_dla", name: "Directed DLA" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode { Radial, Tree, Eden, Percolation, Directed }
impl Mode {
    fn from_id(s: &str) -> Self {
        match s { "tree" => Self::Tree, "eden" => Self::Eden, "percolation" => Self::Percolation, "directed" => Self::Directed, _ => Self::Radial }
    }
    fn id(self) -> &'static str {
        match self { Self::Radial => "radial", Self::Tree => "tree", Self::Eden => "eden", Self::Percolation => "percolation", Self::Directed => "directed" }
    }
    fn label(self) -> &'static str {
        match self { Self::Radial => "DLA Radial", Self::Tree => "DLA Tree", Self::Eden => "Eden Growth", Self::Percolation => "Site Percolation", Self::Directed => "Directed DLA" }
    }
    fn uses_walkers(self) -> bool { matches!(self, Self::Radial | Self::Tree | Self::Directed) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum View { Time, Density, Id }
impl View {
    fn from_id(s: &str) -> Self { match s { "density" => Self::Density, "id" => Self::Id, _ => Self::Time } }
    fn id(self) -> &'static str { match self { Self::Time => "time", Self::Density => "density", Self::Id => "id" } }
}

pub struct DlaSim {
    width: u32, height: u32, seed: u64, rng: Rng,
    occupied: Vec<u8>, birth: Vec<u32>, field: Vec<f32>, occ_list: Vec<usize>,
    walkers: Vec<(i32, i32)>, seed_x: i32, seed_y: i32, mode: Mode, view: View,
    walkers_per_frame: usize, stick_prob: f64,
    stuck: u64, frame: u32, next_id: u8, r2_max: f64, pointer_down: bool,
}

impl DlaSim {
    pub const META: SimMeta = SimMeta {
        id: "dla",
        name: "Diffusion-Limited Aggregation",
        category: "Growth",
        description: "Random-walk walkers stick on contact with a growing cluster, producing fractal aggregates; includes radial DLA, tree DLA, Eden growth, site percolation, and directed DLA.",
        equation: "N(R) ~ R^Df,  walker sticks with probability p on 4-neighbor contact",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let w = width.max(64); let h = height.max(64);
        let mut sim = Self {
            width: w, height: h, seed: if seed == 0 { 1337 } else { seed }, rng: Rng::new(seed),
            occupied: Vec::new(), birth: Vec::new(), field: Vec::new(), occ_list: Vec::new(),
            walkers: Vec::new(), seed_x: (w / 2) as i32, seed_y: (h / 2) as i32,
            mode: Mode::Radial, view: View::Time, walkers_per_frame: 12, stick_prob: 0.6,
            stuck: 0, frame: 1, next_id: 2, r2_max: 0.0, pointer_down: false,
        };
        sim.reset();
        sim
    }

    fn cell(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 { None }
        else { Some(y as usize * self.width as usize + x as usize) }
    }
    fn cluster_radius(&self) -> f64 { self.r2_max.max(0.0).sqrt() }

    fn has_neighbor(&self, x: i32, y: i32) -> Option<u8> {
        let (w, h) = (self.width as i32, self.height as i32);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx >= 0 && ny >= 0 && nx < w && ny < h {
                let id = self.occupied[ny as usize * w as usize + nx as usize];
                if id != 0 { return Some(id); }
            }
        }
        None
    }

    fn occupy(&mut self, x: i32, y: i32, parent_id: u8, new_branch: bool) {
        let Some(idx) = self.cell(x, y) else { return };
        if self.occupied[idx] != 0 { return; }
        let id = if new_branch || parent_id == 0 {
            let v = if self.next_id == 0 { 1 } else { self.next_id };
            self.next_id = self.next_id.wrapping_add(1);
            v
        } else { parent_id };
        self.occupied[idx] = id;
        self.birth[idx] = self.frame;
        self.occ_list.push(idx);
        self.stuck += 1;
        let (dx, dy) = ((x - self.seed_x) as f64, (y - self.seed_y) as f64);
        let r2 = dx * dx + dy * dy;
        if r2 > self.r2_max { self.r2_max = r2; }
    }

    fn spawn_walker(&mut self) -> (i32, i32) {
        let (w, h) = (self.width as i32, self.height as i32);
        let directed = self.mode == Mode::Directed;
        let tree = self.mode == Mode::Tree;
        for _ in 0..8 {
            let (x, y) = if directed {
                ((self.rng.next_u64() % w as u64) as i32, if self.rng.next_u64() % 2 == 0 { 0 } else { h - 1 })
            } else {
                let rad = self.cluster_radius() * if tree { 0.75 } else { 0.85 } + 2.0 + self.rng.range(0.0, 3.5);
                let ang = self.rng.range(0.0, std::f64::consts::TAU);
                ((self.seed_x as f64 + rad * ang.cos()).round() as i32, (self.seed_y as f64 + rad * ang.sin()).round() as i32)
            };
            let (x, y) = (x.clamp(0, w - 1), y.clamp(0, h - 1));
            if self.occupied[(y * w + x) as usize] == 0 { return (x, y); }
        }
        for _ in 0..16 {
            let x = (self.rng.next_u64() % w as u64) as i32;
            let y = (self.rng.next_u64() % h as u64) as i32;
            if self.occupied[(y * w + x) as usize] == 0 { return (x, y); }
        }
        (0, 0)
    }

    fn step_walkers(&mut self) {
        let target = self.walkers_per_frame;
        while self.walkers.len() < target { let p = self.spawn_walker(); self.walkers.push(p); }
        self.walkers.truncate(target);
        let (w, h) = (self.width as i32, self.height as i32);
        let (directed, tree) = (self.mode == Mode::Directed, self.mode == Mode::Tree);
        let p_stick = self.stick_prob * if tree { 0.85 } else { 1.0 };
        let n = self.walkers.len();
        for i in 0..n {
            let (mut x, mut y) = self.walkers[i];
            let (mut stuck, mut escaped) = (false, false);
            for _ in 0..4 {
                let r = self.rng.next_f64();
                let (dx, dy) = if directed {
                    let (tx, ty) = ((self.seed_x - x).signum(), (self.seed_y - y).signum());
                    if r < 0.45 && ty != 0 { (0, ty) }
                    else if r < 0.80 && tx != 0 { (tx, 0) }
                    else { [(1, 0), (-1, 0), (0, 1), (0, -1)][(self.rng.next_u64() % 4) as usize] }
                } else { [(1, 0), (-1, 0), (0, 1), (0, -1)][(self.rng.next_u64() % 4) as usize] };
                let (mut nx, mut ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= w || ny >= h {
                    if directed { nx = nx.clamp(0, w - 1); ny = ny.clamp(0, h - 1); }
                    else { escaped = true; break; }
                }
                if self.occupied[(ny * w + nx) as usize] != 0 {
                    if self.rng.next_f64() < p_stick { stuck = true; break; }
                    continue;
                }
                x = nx; y = ny;
                if self.has_neighbor(x, y).is_some() && self.rng.next_f64() < p_stick { stuck = true; break; }
            }
            if stuck {
                let pid = self.has_neighbor(x, y).unwrap_or(1);
                self.occupy(x, y, pid, tree);
                self.walkers[i] = self.spawn_walker();
            } else if escaped {
                self.walkers[i] = self.spawn_walker();
            } else {
                self.walkers[i] = (x, y);
            }
        }
    }

    fn step_eden(&mut self) {
        let (w, h) = (self.width as i32, self.height as i32);
        if self.occ_list.is_empty() { return; }
        for _ in 0..self.walkers_per_frame {
            let idx = self.occ_list[(self.rng.next_u64() as usize) % self.occ_list.len()];
            let (x, y) = ((idx % w as usize) as i32, (idx / w as usize) as i32);
            let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][(self.rng.next_u64() % 4) as usize];
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= w || ny >= h { continue; }
            if self.occupied[ny as usize * w as usize + nx as usize] != 0 { continue; }
            if self.rng.next_f64() < self.stick_prob {
                let pid = self.occupied[idx];
                self.occupy(nx, ny, pid, false);
            }
        }
    }

    fn step_percolation(&mut self) {
        let (w, h) = (self.width as i32, self.height as i32);
        let rad = (self.cluster_radius() + 5.0).max(7.0);
        for _ in 0..self.walkers_per_frame {
            let ang = self.rng.range(0.0, std::f64::consts::TAU);
            let rr = rad * self.rng.next_f64().sqrt();
            let x = (self.seed_x as f64 + rr * ang.cos()).round() as i32;
            let y = (self.seed_y as f64 + rr * ang.sin()).round() as i32;
            if x < 0 || y < 0 || x >= w || y >= h { continue; }
            if self.occupied[y as usize * w as usize + x as usize] != 0 { continue; }
            if let Some(pid) = self.has_neighbor(x, y) {
                if self.rng.next_f64() < self.stick_prob { self.occupy(x, y, pid, false); }
            }
        }
    }

    fn fractal_dimension(&self) -> f64 {
        if self.stuck < 4 { return 1.0; }
        let r = self.cluster_radius();
        if r < 1.5 { return 1.0; }
        ((self.stuck as f64).ln() / r.ln()).clamp(0.5, 2.0)
    }
}

impl Simulation for DlaSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64); self.height = height.max(64);
        self.seed_x = (self.width / 2) as i32; self.seed_y = (self.height / 2) as i32;
        self.reset();
    }
    fn reset(&mut self) {
        let (w, h) = (self.width as usize, self.height as usize);
        let n = w * h;
        self.occupied = vec![0; n]; self.birth = vec![0; n]; self.field = vec![0.0; n];
        self.occ_list.clear(); self.walkers.clear();
        self.rng = Rng::new(self.seed);
        self.seed_x = self.seed_x.clamp(0, w as i32 - 1);
        self.seed_y = self.seed_y.clamp(0, h as i32 - 1);
        self.frame = 1; self.stuck = 0; self.r2_max = 0.0; self.next_id = 2; self.pointer_down = false;
        self.occupy(self.seed_x, self.seed_y, 1, false);
        self.birth[self.seed_y as usize * w + self.seed_x as usize] = 1;
        self.stuck = 1;
    }
    fn step(&mut self, _dt: f32) {
        self.frame = self.frame.saturating_add(1);
        if self.frame == 0 { self.frame = 1; }
        match self.mode {
            Mode::Radial | Mode::Tree | Mode::Directed => self.step_walkers(),
            Mode::Eden => self.step_eden(),
            Mode::Percolation => self.step_percolation(),
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "mode" => if let Some(s) = value.as_str() { self.mode = Mode::from_id(s); self.walkers.clear(); },
            "walkers_per_frame" => if let Some(v) = value.as_i64() { self.walkers_per_frame = v.clamp(1, 64) as usize; },
            "stick_probability" => if let Some(v) = value.as_f64() { self.stick_prob = v.clamp(0.05, 1.0); },
            "view" => if let Some(s) = value.as_str() { self.view = View::from_id(s); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.clamp(1, 9999) as u64; self.rng = Rng::new(self.seed); },
            "clear" => self.reset(),
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "mode" => ParamValue::Str(self.mode.id().into()),
            "walkers_per_frame" => ParamValue::Int(self.walkers_per_frame as i64),
            "stick_probability" => ParamValue::Float(self.stick_prob),
            "view" => ParamValue::Str(self.view.id().into()),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        let (mode, walkers, stick, view) = match preset_id {
            "dla_tree" => (Mode::Tree, 10, 0.5, View::Id),
            "eden_growth" => (Mode::Eden, 24, 0.85, View::Time),
            "percolation" => (Mode::Percolation, 32, 0.7, View::Density),
            "directed_dla" => (Mode::Directed, 16, 0.6, View::Time),
            _ => (Mode::Radial, 12, 0.6, View::Time),
        };
        self.mode = mode; self.walkers_per_frame = walkers; self.stick_prob = stick; self.view = view;
        self.seed_x = (self.width / 2) as i32; self.seed_y = (self.height / 2) as i32;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let cell = if x.is_finite() && y.is_finite() {
            let w = self.width as usize;
            let cx = (x.floor() as isize).clamp(0, w as isize - 1) as usize;
            let cy = (y.floor() as isize).clamp(0, self.height as isize - 1) as usize;
            Some((cx as i32, cy as i32))
        } else { None };
        match kind {
            PointerKind::Down => if buttons & 1 != 0 {
                if let Some((cx, cy)) = cell { self.seed_x = cx; self.seed_y = cy; self.reset(); }
                self.pointer_down = true;
            },
            PointerKind::Move => if self.pointer_down && buttons & 1 != 0 {
                if let Some((cx, cy)) = cell {
                    if self.occupied[cy as usize * self.width as usize + cx as usize] == 0 {
                        self.occupy(cx, cy, 1, false);
                    }
                }
            },
            PointerKind::Up => self.pointer_down = false,
            PointerKind::Wheel => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Mode".into(), self.mode.label().into()),
            ("Particles Stuck".into(), format!("{}", self.stuck)),
            ("Cluster Radius".into(), format!("{:.1} px", self.cluster_radius())),
            ("Fractal Dimension".into(), format!("{:.3}", self.fractal_dimension())),
            ("Active Walkers".into(), format!("{}", if self.mode.uses_walkers() { self.walkers.len() } else { 0 })),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Particles Stuck".into(), self.stuck as f64)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (self.width as usize, self.height as usize);
        let n = w * h;
        if n == 0 || out.len() < n * 4 || width as usize != w || height as usize != h { return false; }
        if self.field.len() != n { self.field.resize(n, 0.0); }
        let (min_v, max_v) = match self.view {
            View::Time => {
                let max_b = self.birth.iter().copied().max().unwrap_or(1).max(1) as f32;
                for i in 0..n { self.field[i] = if self.occupied[i] != 0 { self.birth[i] as f32 } else { 0.0 }; }
                (0.0f32, max_b)
            }
            View::Density => {
                let mut max_d = 1.0f32;
                for y in 0..h {
                    for x in 0..w {
                        let mut sum = 0u32;
                        for dy in -2isize..=2 {
                            let ny = y as isize + dy;
                            if ny < 0 || ny >= h as isize { continue; }
                            for dx in -2isize..=2 {
                                let nx = x as isize + dx;
                                if nx < 0 || nx >= w as isize { continue; }
                                if self.occupied[ny as usize * w + nx as usize] != 0 { sum += 1; }
                            }
                        }
                        let v = sum as f32;
                        self.field[y * w + x] = v;
                        if v > max_d { max_d = v; }
                    }
                }
                (0.0f32, max_d)
            }
            View::Id => {
                let max_id = self.occupied.iter().copied().max().unwrap_or(1).max(1) as f32;
                for i in 0..n { self.field[i] = self.occupied[i] as f32; }
                (0.0f32, max_id)
            }
        };
        write_field(&self.field, w, h, out, colormap, min_v, max_v);
        for &(x, y) in &self.walkers {
            if let Some(idx) = self.cell(x, y) {
                let o = idx * 4;
                out[o] = 120; out[o + 1] = 220; out[o + 2] = 255; out[o + 3] = 255;
            }
        }
        if let Some(idx) = self.cell(self.seed_x, self.seed_y) {
            let o = idx * 4;
            out[o] = 255; out[o + 1] = 210; out[o + 2] = 90; out[o + 3] = 255;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn cluster_grows_from_seed_and_stuck_increases() {
        let mut sim = DlaSim::new(64, 64, 42);
        assert_eq!(sim.stuck, 1);
        let seed_idx = sim.seed_y as usize * 64 + sim.seed_x as usize;
        assert_ne!(sim.occupied[seed_idx], 0);
        let mut prev = sim.stuck;
        for _ in 0..30 { sim.step(1.0 / 60.0); }
        assert!(sim.stuck > prev, "stuck must grow");
        assert!(!sim.walkers.is_empty(), "active walkers present");
        let occ_count = sim.occupied.iter().filter(|&&v| v != 0).count() as u64;
        assert_eq!(occ_count, sim.stuck, "occupied count matches stuck");
        prev = sim.stuck;
        for _ in 0..45 { sim.step(1.0 / 60.0); }
        assert!(sim.stuck > prev, "stuck keeps increasing");
    }

    #[test]
    fn all_modes_finite_and_render_non_uniform() {
        for preset in ["dla_radial", "dla_tree", "eden_growth", "percolation", "directed_dla"] {
            let mut sim = DlaSim::new(64, 64, 1337);
            sim.apply_preset(preset);
            for _ in 0..40 { sim.step(1.0 / 60.0); }
            assert!(sim.stuck > 1, "{preset} did not grow");
            let metrics = sim.metrics();
            assert_eq!(metrics.len(), 5, "{preset} metrics count");
            for (k, v) in &metrics { assert!(!v.is_empty(), "{preset} empty metric {k}"); }
            let pm = sim.primary_metric().expect("primary metric");
            assert!(pm.1.is_finite() && pm.1 >= 1.0, "{preset} primary metric");
            assert!(sim.cluster_radius().is_finite() && sim.fractal_dimension().is_finite(), "{preset} finite");
            let mut buf = vec![0u8; 64 * 64 * 4];
            assert!(sim.render_field(&mut buf, 64, 64, "copper"), "{preset} render");
            assert!(buf.chunks_exact(4).all(|px| px[3] == 255), "{preset} alpha");
            let distinct: HashSet<_> = buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
            assert!(distinct.len() >= 3, "{preset} got {} colors", distinct.len());
        }
    }

    #[test]
    fn params_pointer_and_views_work() {
        let mut sim = DlaSim::new(64, 64, 7);
        sim.set_param("mode", ParamValue::Str("eden".into()));
        sim.set_param("walkers_per_frame", ParamValue::Int(16));
        sim.set_param("stick_probability", ParamValue::Float(0.9));
        sim.set_param("seed", ParamValue::Int(123));
        assert_eq!(sim.param("mode").and_then(|v| v.as_str().map(|s| s.to_string())), Some("eden".into()));
        assert_eq!(sim.param("walkers_per_frame").and_then(|v| v.as_i64()), Some(16));
        assert_eq!(sim.param("seed").and_then(|v| v.as_i64()), Some(123));
        assert!(sim.param("unknown").is_none());
        for view in ["time", "density", "id"] {
            sim.set_param("view", ParamValue::Str(view.into()));
            let mut buf = vec![0u8; 64 * 64 * 4];
            assert!(sim.render_field(&mut buf, 64, 64, "copper"));
        }
        sim.pointer(PointerKind::Down, 12.0, 18.0, 1);
        assert_eq!((sim.seed_x, sim.seed_y), (12, 18));
        assert_eq!(sim.occupied[18 * 64 + 12], 1);
        assert_eq!(sim.stuck, 1);
        sim.pointer(PointerKind::Move, 14.0, 20.0, 1);
        assert_eq!(sim.occupied[20 * 64 + 14], 1);
        assert_eq!(sim.stuck, 2);
        sim.pointer(PointerKind::Up, 14.0, 20.0, 0);
        assert!(!sim.pointer_down);
        sim.set_param("clear", ParamValue::Int(1));
        assert_eq!(sim.stuck, 1);
    }
}
