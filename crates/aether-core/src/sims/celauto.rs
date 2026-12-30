use crate::engine::{ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const GW: usize = 140;
const GH: usize = 100;

const RULE_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "life", label: "Conway Life" }, SelectOption { value: "highlife", label: "HighLife (B36/S23)" },
    SelectOption { value: "brians", label: "Brian's Brain" }, SelectOption { value: "rule110", label: "Rule 110" },
    SelectOption { value: "wireworld", label: "Wireworld" }, SelectOption { value: "ant", label: "Langton's Ant" },
];

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("rule", "Rule", "life", RULE_OPTIONS),
    ParamSpec::range_unit("cell_size", "Cell Size", 1.0, 12.0, 1.0, 4.0, "px"),
    ParamSpec::range_unit("speed", "Speed", 0.5, 60.0, 0.5, 12.0, "steps/s"),
    ParamSpec::range_unit("density", "Density", 0.02, 0.9, 0.01, 0.28, ""),
    ParamSpec::range_unit("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0, ""),
    ParamSpec::toggle("wrap", "Wrap Edges", true),
    ParamSpec::button("clear", "Clear"), ParamSpec::button("step", "Step"),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "glider_gun", name: "Gosper Glider Gun" }, PresetSpec { id: "pulsar", name: "Pulsar" },
    PresetSpec { id: "soup", name: "Random Soup" }, PresetSpec { id: "diode", name: "Wireworld Diode" },
    PresetSpec { id: "ether", name: "Rule 110 Ether" },
];

const GUN: &[&str] = &[
    "........................O...........",
    "......................O.O...........",
    "............OO......OO............OO",
    "...........O...O....OO............OO",
    "OO........O.....O...OO..............",
    "OO........O...O.OO....O.O...........",
    "..........O.....O.......O...........",
    "...........O...O....................",
    "............OO......................",
];

const PULSAR: &[&str] = &[
    "..OOO...OOO..",
    ".............",
    "O....O.O....O",
    "O....O.O....O",
    "O....O.O....O",
    "..OOO...OOO..",
    ".............",
    "..OOO...OOO..",
    "O....O.O....O",
    "O....O.O....O",
    "O....O.O....O",
    ".............",
    "..OOO...OOO..",
];

const DIODE: &[&str] = &[
    "........................",
    "......OO........OO......",
    "......OO........OO......",
    "OO......OO....OO......OO",
    "OO......OO....OO......OO",
];

const ETHER: &str = "00010011011111";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rule { Life, HighLife, Brians, Rule110, Wireworld, Ant }

impl Rule {
    fn from_str(s: &str) -> Self {
        match s {
            "highlife" => Rule::HighLife, "brians" => Rule::Brians, "rule110" => Rule::Rule110,
            "wireworld" => Rule::Wireworld, "ant" => Rule::Ant, _ => Rule::Life,
        }
    }
    fn id(self) -> &'static str {
        match self {
            Rule::Life => "life", Rule::HighLife => "highlife", Rule::Brians => "brians",
            Rule::Rule110 => "rule110", Rule::Wireworld => "wireworld", Rule::Ant => "ant",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Rule::Life => "Conway Life", Rule::HighLife => "HighLife", Rule::Brians => "Brian's Brain",
            Rule::Rule110 => "Rule 110", Rule::Wireworld => "Wireworld", Rule::Ant => "Langton's Ant",
        }
    }
}

pub struct CelautoSim {
    width: u32, height: u32, gw: usize, gh: usize, grid: Vec<u8>, next: Vec<u8>,
    rule: Rule, cell_size: f64, speed: f64, density: f64, seed: u64, rng: u64,
    wrap: bool, generation: u64, activity: f64, acc: f64,
    ant_x: usize, ant_y: usize, ant_dir: usize, dragging: bool,
}

impl CelautoSim {
    pub const META: SimMeta = SimMeta {
        id: "celauto", name: "Cellular Automata Zoo", category: "Complex Systems",
        description: "Toroidal cellular automata zoo: Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld, and Langton's Ant with paint brushes, presets, and live metrics.",
        equation: "s(t+1) = F(N(s(t), r), s(t))",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64), gw: GW, gh: GH,
            grid: vec![0; GW * GH], next: vec![0; GW * GH],
            rule: Rule::Life, cell_size: 4.0, speed: 12.0, density: 0.28,
            seed: seed.max(1), rng: 1, wrap: true, generation: 0, activity: 0.0, acc: 0.0,
            ant_x: GW / 2, ant_y: GH / 2, ant_dir: 0, dragging: false,
        };
        sim.reset(); sim
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng; x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        self.rng = x; x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn rand_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64) }
    fn clear(&mut self) { self.grid.fill(0); self.generation = 0; self.activity = 0.0; }

    fn stamp(&mut self, rows: &[&str], ox: usize, oy: usize) {
        for (dy, row) in rows.iter().enumerate() { for (dx, ch) in row.chars().enumerate() {
            if ch == 'O' || ch == '#' {
                let (x, y) = (ox + dx, oy + dy);
                if x < self.gw && y < self.gh { self.grid[y * self.gw + x] = 1; }
            }
        }}
    }

    fn count_neighbors(&self, x: usize, y: usize, target: u8) -> u8 {
        let mut c = 0u8;
        for dy in -1i32..=1 { for dx in -1i32..=1 {
            if dx == 0 && dy == 0 { continue; }
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            let (nx, ny) = if self.wrap {
                (nx.rem_euclid(self.gw as i32), ny.rem_euclid(self.gh as i32))
            } else {
                if nx < 0 || ny < 0 || nx >= self.gw as i32 || ny >= self.gh as i32 { continue; }
                (nx, ny)
            };
            if self.grid[ny as usize * self.gw + nx as usize] == target { c += 1; }
        }}
        c
    }

    fn step_once(&mut self) {
        let (gw, gh) = (self.gw, self.gh);
        let mut changed = 0usize;
        match self.rule {
            Rule::Life | Rule::HighLife | Rule::Brians | Rule::Wireworld => {
                let target = if self.rule == Rule::Wireworld { 2 } else { 1 };
                for y in 0..gh { for x in 0..gw {
                    let c = self.grid[y * gw + x];
                    let nc = self.count_neighbors(x, y, target);
                    let v = match self.rule {
                        Rule::Life => if c == 1 { (nc == 2 || nc == 3) as u8 } else { (nc == 3) as u8 },
                        Rule::HighLife => if c == 1 { (nc == 2 || nc == 3) as u8 } else { (nc == 3 || nc == 6) as u8 },
                        Rule::Brians => match c { 1 => 2, 2 => 0, _ => (nc == 2) as u8 },
                        Rule::Wireworld => match c {
                            2 => 3, 3 => 1, 1 => if nc == 1 || nc == 2 { 2 } else { 1 }, _ => 0,
                        },
                        _ => c,
                    };
                    self.next[y * gw + x] = v;
                    if v != c { changed += 1; }
                }}
                std::mem::swap(&mut self.grid, &mut self.next);
            }
            Rule::Rule110 => {
                let mut new_row = vec![0u8; gw];
                for x in 0..gw {
                    let l = if x > 0 { self.grid[x - 1] } else if self.wrap { self.grid[gw - 1] } else { 0 };
                    let c = self.grid[x];
                    let r = if x + 1 < gw { self.grid[x + 1] } else if self.wrap { self.grid[0] } else { 0 };
                    let idx = ((l << 2) | (c << 1) | r) as u32;
                    new_row[x] = ((110u32 >> idx) & 1) as u8;
                    if new_row[x] != c { changed += 1; }
                }
                self.grid.copy_within(0..(gh - 1) * gw, gw);
                self.grid[..gw].copy_from_slice(&new_row);
            }
            Rule::Ant => {
                let idx = self.ant_y * gw + self.ant_x;
                let c = self.grid[idx];
                if c == 0 { self.grid[idx] = 1; self.ant_dir = (self.ant_dir + 1) % 4; }
                else { self.grid[idx] = 0; self.ant_dir = (self.ant_dir + 3) % 4; }
                let (dx, dy): (i32, i32) = match self.ant_dir { 0 => (0, -1), 1 => (1, 0), 2 => (0, 1), _ => (-1, 0) };
                let (nx, ny) = (self.ant_x as i32 + dx, self.ant_y as i32 + dy);
                self.ant_x = if self.wrap { nx.rem_euclid(gw as i32) as usize } else { nx.clamp(0, gw as i32 - 1) as usize };
                self.ant_y = if self.wrap { ny.rem_euclid(gh as i32) as usize } else { ny.clamp(0, gh as i32 - 1) as usize };
                changed = 1;
            }
        }
        self.generation += 1;
        self.activity = changed as f64 / (gw * gh) as f64;
    }

    fn paint(&mut self, x: f32, y: f32) {
        if self.width == 0 || self.height == 0 { return; }
        let gx = ((x / self.width as f32).clamp(0.0, 0.9999) * self.gw as f32) as i32;
        let gy = ((y / self.height as f32).clamp(0.0, 0.9999) * self.gh as f32) as i32;
        let r = (self.cell_size as i32 / 2).clamp(0, 6);
        for dy in -r..=r { for dx in -r..=r {
            if dx * dx + dy * dy > r * r { continue; }
            let (px, py) = (gx + dx, gy + dy);
            if px < 0 || py < 0 || px >= self.gw as i32 || py >= self.gh as i32 { continue; }
            self.grid[py as usize * self.gw + px as usize] = 1;
        }}
    }

    fn live_count(&self) -> usize {
        match self.rule {
            Rule::Wireworld => self.grid.iter().filter(|&&v| v >= 2).count(),
            Rule::Rule110 => self.grid[..self.gw].iter().filter(|&&v| v == 1).count(),
            _ => self.grid.iter().filter(|&&v| v == 1).count(),
        }
    }

    fn entropy_bits(&self) -> f64 {
        let mut counts = [0usize; 4];
        let total = self.grid.len().max(1) as f64;
        for &v in &self.grid { if (v as usize) < 4 { counts[v as usize] += 1; } }
        let mut h = 0.0;
        for &c in &counts { if c > 0 { let p = c as f64 / total; h -= p * p.log2(); } }
        h
    }
}

impl Simulation for CelautoSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }

    fn reset(&mut self) {
        self.generation = 0; self.activity = 0.0; self.acc = 0.0;
        self.rng = self.seed.max(1) ^ 0x9E37_79B9_7F4A_7C15;
        if self.rng == 0 { self.rng = 0x9E37_79B9_7F4A_7C15; }
        self.grid.fill(0); self.next.fill(0);
        let d = self.density;
        match self.rule {
            Rule::Life | Rule::HighLife => { for i in 0..self.grid.len() { if self.rand_f64() < d { self.grid[i] = 1; } } }
            Rule::Brians => { for i in 0..self.grid.len() { if self.rand_f64() < d * 0.4 { self.grid[i] = 1; } } }
            Rule::Rule110 => { for x in 0..self.gw { if self.rand_f64() < d.max(0.35) { self.grid[x] = 1; } } }
            Rule::Wireworld => { for y in (4..self.gh).step_by(8) { for x in 0..self.gw { if self.rand_f64() < d + 0.3 { self.grid[y * self.gw + x] = 1; } } } }
            Rule::Ant => { self.ant_x = self.gw / 2; self.ant_y = self.gh / 2; self.ant_dir = 0; }
        }
    }

    fn step(&mut self, dt: f32) {
        if self.grid.is_empty() { return; }
        let dt = if dt.is_finite() && dt > 0.0 { dt.clamp(0.0, 0.1) as f64 } else { 1.0 / 60.0 };
        self.acc += self.speed * dt;
        let steps = (self.acc.floor() as usize).min(32);
        self.acc -= steps as f64;
        for _ in 0..steps { self.step_once(); }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().filter(|v| v.is_finite());
        match key {
            "rule" => if let Some(s) = value.as_str() {
                let r = Rule::from_str(s);
                if r != self.rule { self.rule = r; self.reset(); }
            },
            "cell_size" => if let Some(v) = f { self.cell_size = v.clamp(1.0, 12.0); },
            "speed" | "time_scale" => if let Some(v) = f { self.speed = v.clamp(0.5, 60.0); },
            "density" => if let Some(v) = f { self.density = v.clamp(0.02, 0.9); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; },
            "wrap" => if let Some(b) = value.as_bool().or_else(|| value.as_i64().map(|i| i != 0)) { self.wrap = b; },
            "clear" => self.clear(),
            "step" => self.step_once(),
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "rule" => ParamValue::Str(self.rule.id().into()),
            "cell_size" => ParamValue::Float(self.cell_size),
            "speed" | "time_scale" => ParamValue::Float(self.speed),
            "density" => ParamValue::Float(self.density),
            "seed" => ParamValue::Int(self.seed as i64),
            "wrap" => ParamValue::Bool(self.wrap),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "glider_gun" => { self.rule = Rule::Life; self.clear(); self.stamp(GUN, self.gw.saturating_sub(GUN[0].len()) / 2, self.gh.saturating_sub(GUN.len()) / 2); }
            "pulsar" => { self.rule = Rule::Life; self.clear(); self.stamp(PULSAR, self.gw.saturating_sub(PULSAR[0].len()) / 2, self.gh.saturating_sub(PULSAR.len()) / 2); }
            "soup" => { self.rule = Rule::Life; self.reset(); }
            "diode" => { self.rule = Rule::Wireworld; self.clear(); self.stamp(DIODE, self.gw.saturating_sub(DIODE[0].len()) / 2, self.gh.saturating_sub(DIODE.len()) / 2); }
            "ether" => { self.rule = Rule::Rule110; self.clear(); for x in 0..self.gw { self.grid[x] = (ETHER.as_bytes()[x % ETHER.len()] == b'1') as u8; } }
            _ => {}
        }
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.paint(x, y); }
            PointerKind::Move => if self.dragging && (buttons & 1) != 0 { self.paint(x, y); },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => { self.speed = (self.speed + if buttons > 0 { -0.5 } else { 0.5 }).clamp(0.5, 60.0); }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Live Cells".into(), format!("{}", self.live_count())),
            ("Generation".into(), format!("{}", self.generation)),
            ("Rule".into(), self.rule.label().into()),
            ("Activity".into(), format!("{:.1}%", self.activity * 100.0)),
            ("Entropy".into(), format!("{:.3} bits", self.entropy_bits())),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Live Cells".into(), self.live_count() as f64)) }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, _colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w.saturating_mul(h).saturating_mul(4) { return false; }
        let bg = [8u8, 12, 18, 255];
        let c1 = match self.rule {
            Rule::Life | Rule::HighLife => [90, 240, 170, 255], Rule::Brians => [70, 220, 255, 255],
            Rule::Rule110 => [250, 225, 120, 255], Rule::Wireworld => [170, 140, 70, 255],
            Rule::Ant => [235, 235, 245, 255],
        };
        let c2 = match self.rule { Rule::Brians => [255, 90, 60, 255], Rule::Wireworld => [255, 220, 90, 255], _ => c1 };
        let c3 = [70, 120, 190, 255];
        let (gw, gh) = (self.gw, self.gh);
        for py in 0..h {
            let gy = (py * gh) / h;
            for px in 0..w {
                let gx = (px * gw) / w;
                let col = match self.grid[gy * gw + gx] { 0 => bg, 1 => c1, 2 => c2, _ => c3 };
                let o = (py * w + px) * 4;
                out[o..o + 4].copy_from_slice(&col);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn set(sim: &mut CelautoSim, x: usize, y: usize, v: u8) { sim.grid[y * sim.gw + x] = v; }
    fn get(sim: &CelautoSim, x: usize, y: usize) -> u8 { sim.grid[y * sim.gw + x] }

    #[test]
    fn life_blinker_oscillates_period_two() {
        let mut sim = CelautoSim::new(200, 150, 7); sim.clear();
        for x in 10..13 { set(&mut sim, x, 10, 1); }
        sim.step_once();
        assert_eq!(get(&sim, 10, 10), 0);
        assert_eq!(get(&sim, 11, 9), 1); assert_eq!(get(&sim, 11, 10), 1); assert_eq!(get(&sim, 11, 11), 1);
        sim.step_once();
        for x in 10..13 { assert_eq!(get(&sim, x, 10), 1); }
        assert_eq!(get(&sim, 11, 9), 0);
    }

    #[test]
    fn life_block_is_still_life() {
        let mut sim = CelautoSim::new(200, 150, 11); sim.clear();
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { set(&mut sim, 20 + dx, 20 + dy, 1); }
        for _ in 0..10 { sim.step_once(); }
        assert_eq!(sim.live_count(), 4);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { assert_eq!(get(&sim, 20 + dx, 20 + dy), 1); }
    }

    #[test]
    fn rule110_renders_non_uniform() {
        let mut sim = CelautoSim::new(140, 100, 5);
        sim.set_param("rule", ParamValue::Str("rule110".into()));
        sim.apply_preset("ether");
        for _ in 0..12 { sim.step_once(); }
        let mut buf = vec![0u8; 140 * 100 * 4];
        assert!(sim.render_field(&mut buf, 140, 100, "copper"));
        let first = [buf[0], buf[1], buf[2], buf[3]];
        let distinct = buf.chunks_exact(4).filter(|p| [p[0], p[1], p[2], p[3]] != first).count();
        assert!(distinct > 0, "Rule 110 output must be non-uniform");
        assert!(buf.chunks_exact(4).all(|p| p[3] == 255));
    }

    #[test]
    fn render_and_paint_work() {
        let mut sim = CelautoSim::new(160, 120, 1337); sim.apply_preset("glider_gun");
        let mut buf = vec![0u8; 160 * 120 * 4];
        assert!(sim.render_field(&mut buf, 160, 120, "copper"));
        let first = [buf[0], buf[1], buf[2], buf[3]];
        assert!(buf.chunks_exact(4).any(|p| [p[0], p[1], p[2], p[3]] != first));
        assert!(buf.chunks_exact(4).all(|p| p[3] == 255));
        sim.apply_preset("diode");
        sim.pointer(PointerKind::Down, 80.0, 60.0, 1);
        assert_eq!(sim.rule, Rule::Wireworld);
        assert!(sim.grid.iter().any(|&v| v == 1));
        assert!(sim.metrics().len() >= 5);
    }
}
