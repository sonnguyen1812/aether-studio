use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::rng::Rng;

const S: u8 = 0;
const I: u8 = 1;
const R: u8 = 2;
const V: u8 = 3;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("transmission", "Transmission", 0.02, 0.9, 0.01, 0.22),
    ParamSpec::range_unit("recovery_steps", "Recovery time", 4.0, 40.0, 1.0, 18.0, "steps"),
    ParamSpec::range("mobility", "Mobility", 0.0, 1.0, 0.01, 0.25),
    ParamSpec::range("vaccination", "Vaccination", 0.0, 0.95, 0.01, 0.10),
    ParamSpec::range("initial_infected", "Initial infected", 1.0, 200.0, 1.0, 15.0),
    ParamSpec::toggle("reinfection", "Reinfection", false),
    ParamSpec::range_unit("time_scale", "Time scale", 1.0, 8.0, 1.0, 2.0, "x"),
    ParamSpec::range("seed", "Seed", 0.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "covid_wave", name: "COVID-like Wave" },
    PresetSpec { id: "fast_flu", name: "Fast Flu" },
    PresetSpec { id: "high_vaccination", name: "High Vaccination" },
    PresetSpec { id: "superspreader", name: "Superspreader Hub" },
    PresetSpec { id: "second_wave", name: "Second Wave / Reinfection" },
];

pub struct EpidemicSim {
    view_w: f32, view_h: f32, gw: usize, gh: usize,
    state: Vec<u8>, age: Vec<u16>, next: Vec<u8>, rng: Rng,
    transmission: f32, recovery_steps: u32, mobility: f32, vaccination: f32,
    initial_infected: u32, reinfection: bool, time_scale: u32, seed: u64,
    steps: u64, peak: u32, reff: f32, brush_radius: i32, last_px: Option<(f32, f32)>,
}

fn grid_dims(w: u32, h: u32) -> (usize, usize) {
    let aspect = w.max(1) as f32 / h.max(1) as f32;
    if aspect >= 1.0 { (120, ((120.0 / aspect).round() as usize).clamp(30, 120)) }
    else { (((90.0 * aspect).round() as usize).clamp(30, 90), 90) }
}

impl EpidemicSim {
    pub const META: SimMeta = SimMeta {
        id: "epidemic",
        name: "Spatial Epidemic SIR",
        category: "Complex Systems",
        description: "Spatial SIR/SEIR cellular epidemic (S/I/R/V). Left-drag infects; right-drag isolates (recovers).",
        equation: "dS/dt=-beta*S*I/N-v, dI/dt=beta*S*I/N-gamma*I, dR/dt=gamma*I, Reff=R0*S/N",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let (gw, gh) = grid_dims(width, height);
        let n = gw * gh;
        let mut sim = Self {
            view_w: width.max(1) as f32, view_h: height.max(1) as f32, gw, gh,
            state: vec![S; n], age: vec![0; n], next: vec![S; n],
            rng: Rng::new(seed ^ 0x9E37_79B9_7F4A_7C15),
            transmission: 0.22, recovery_steps: 18, mobility: 0.25, vaccination: 0.10,
            initial_infected: 15, reinfection: false, time_scale: 2, seed,
            steps: 0, peak: 0, reff: 1.0, brush_radius: 5, last_px: None,
        };
        sim.reset();
        sim
    }
    fn counts(&self) -> (u32, u32, u32, u32) {
        let (mut s, mut inf, mut r, mut v) = (0u32, 0u32, 0u32, 0u32);
        for &st in &self.state {
            match st { S => s += 1, I => inf += 1, R => r += 1, _ => v += 1 }
        }
        (s, inf, r, v)
    }
    fn r0(&self) -> f32 {
        (4.0 * self.transmission * (0.4 + 0.6 * self.mobility) * self.recovery_steps as f32 * 0.35).max(0.0)
    }
    fn stamp(&mut self, x: f32, y: f32, infect: bool) {
        if self.gw == 0 || self.gh == 0 || self.view_w <= 0.0 || self.view_h <= 0.0 { return; }
        let cx = (x / self.view_w * self.gw as f32) as i32;
        let cy = (y / self.view_h * self.gh as f32) as i32;
        let r = self.brush_radius.max(1);
        let (r2, gw, gh) = (r * r, self.gw as i32, self.gh as i32);
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy > r2 { continue; }
                let idx = ((cy + dy).rem_euclid(gh) as usize) * self.gw
                    + (cx + dx).rem_euclid(gw) as usize;
                if infect && (self.state[idx] == S || self.state[idx] == V) {
                    self.state[idx] = I; self.age[idx] = 0;
                } else if !infect && (self.state[idx] == I || self.state[idx] == S) {
                    self.state[idx] = R; self.age[idx] = 0;
                }
            }
        }
    }
    fn step_once(&mut self) {
        let (gw, gh) = (self.gw, self.gh);
        let n = gw * gh;
        if n == 0 { return; }
        self.next.copy_from_slice(&self.state);
        let (beta, rec, reinf) = (self.transmission, self.recovery_steps, self.reinfection);
        let (mut new_inf, mut active_before) = (0u32, 0u32);
        for y in 0..gh {
            let row = y * gw;
            let up_row = if y == 0 { (gh - 1) * gw } else { row - gw };
            let dn_row = if y + 1 == gh { 0 } else { row + gw };
            for x in 0..gw {
                let idx = row + x;
                let left = if x == 0 { row + gw - 1 } else { idx - 1 };
                let right = if x + 1 == gw { row } else { idx + 1 };
                let st = self.state[idx];
                match st {
                    I => {
                        active_before += 1;
                        let a = self.age[idx] + 1;
                        if a >= rec as u16 { self.next[idx] = R; self.age[idx] = 0; }
                        else { self.age[idx] = a; }
                    }
                    S | R | V => {
                        let k = [left, right, up_row + x, dn_row + x]
                            .iter().filter(|&&ni| self.state[ni] == I).count() as i32;
                        if k > 0 {
                            let p = 1.0 - (1.0 - beta).powi(k);
                            let susc = match st { S => 1.0, R if reinf => 0.5, V if reinf => 0.25, _ => 0.0 };
                            if susc > 0.0 && self.rng.next_f32() < p * susc {
                                self.next[idx] = I; self.age[idx] = 0; new_inf += 1; continue;
                            }
                        }
                        if st == R && reinf && self.rng.next_f32() < 0.004 { self.next[idx] = S; }
                    }
                    _ => {}
                }
            }
        }
        std::mem::swap(&mut self.state, &mut self.next);
        let moves = (self.mobility * n as f32 * 0.12) as usize;
        for _ in 0..moves.min(n) {
            let i = (self.rng.next_u64() as usize) % n;
            let (x, y) = (i % gw, i / gw);
            let (nx, ny) = match self.rng.next_u64() % 4 {
                0 => ((x + 1) % gw, y), 1 => ((x + gw - 1) % gw, y),
                2 => (x, (y + 1) % gh), _ => (x, (y + gh - 1) % gh),
            };
            let j = ny * gw + nx;
            if self.state[i] != self.state[j] { self.state.swap(i, j); self.age.swap(i, j); }
        }
        let inst = if active_before > 0 { new_inf as f32 * rec as f32 / active_before as f32 } else { 0.0 };
        self.reff = 0.85 * self.reff + 0.15 * inst;
        let cur_i = self.state.iter().filter(|&&s| s == I).count() as u32;
        if cur_i > self.peak { self.peak = cur_i; }
    }
}

impl Simulation for EpidemicSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.view_w = width.max(1) as f32;
        self.view_h = height.max(1) as f32;
        let (gw, gh) = grid_dims(width, height);
        if gw != self.gw || gh != self.gh { self.gw = gw; self.gh = gh; self.reset(); }
    }
    fn reset(&mut self) {
        let n = self.gw * self.gh;
        self.state = vec![S; n]; self.age = vec![0; n]; self.next = vec![S; n];
        self.rng = Rng::new(self.seed ^ 0x9E37_79B9_7F4A_7C15);
        self.steps = 0; self.peak = 0; self.reff = self.r0(); self.last_px = None;
        if n == 0 { return; }
        let mut idxs: Vec<usize> = (0..n).collect();
        self.rng.shuffle(&mut idxs);
        let vac_n = ((n as f32 * self.vaccination).round() as usize).min(n);
        for &i in &idxs[..vac_n] { self.state[i] = V; }
        let mut infected = 0u32;
        for &i in &idxs[vac_n..] {
            if infected >= self.initial_infected { break; }
            if self.state[i] == S { self.state[i] = I; self.age[i] = 0; infected += 1; }
        }
        if infected == 0 && n > vac_n { self.state[idxs[vac_n]] = I; }
        self.peak = self.state.iter().filter(|&&s| s == I).count() as u32;
    }
    fn step(&mut self, dt: f32) {
        if dt <= 0.0 || self.gw == 0 || self.gh == 0 { return; }
        for _ in 0..self.time_scale.max(1) { self.step_once(); self.steps += 1; }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let num = value.as_f64().or_else(|| value.as_i64().map(|v| v as f64));
        match (key, num, value.as_bool()) {
            ("transmission", Some(v), _) => self.transmission = (v as f32).clamp(0.02, 0.9),
            ("recovery_steps", Some(v), _) => self.recovery_steps = (v.round() as i64).clamp(4, 40) as u32,
            ("mobility", Some(v), _) => self.mobility = (v as f32).clamp(0.0, 1.0),
            ("vaccination", Some(v), _) => { self.vaccination = (v as f32).clamp(0.0, 0.95); self.reset(); }
            ("initial_infected", Some(v), _) => { self.initial_infected = (v.round() as i64).clamp(1, 200) as u32; self.reset(); }
            ("reinfection", _, Some(b)) => self.reinfection = b,
            ("time_scale", Some(v), _) => self.time_scale = (v.round() as i64).clamp(1, 8) as u32,
            ("seed", Some(v), _) => { self.seed = v.max(0.0).round() as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "transmission" => ParamValue::Float(self.transmission as f64),
            "recovery_steps" => ParamValue::Int(self.recovery_steps as i64),
            "mobility" => ParamValue::Float(self.mobility as f64),
            "vaccination" => ParamValue::Float(self.vaccination as f64),
            "initial_infected" => ParamValue::Int(self.initial_infected as i64),
            "reinfection" => ParamValue::Bool(self.reinfection),
            "time_scale" => ParamValue::Int(self.time_scale as i64),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        let (tr, rec, mob, vac, init_inf, reinf, ts) = match preset_id {
            "fast_flu" => (0.45, 8, 0.45, 0.02, 25, false, 3),
            "high_vaccination" => (0.25, 18, 0.25, 0.70, 12, false, 2),
            "superspreader" => (0.30, 16, 0.55, 0.08, 45, false, 2),
            "second_wave" => (0.28, 14, 0.30, 0.12, 15, true, 2),
            _ => (0.22, 18, 0.25, 0.10, 15, false, 2),
        };
        self.transmission = tr as f32; self.recovery_steps = rec; self.mobility = mob as f32;
        self.vaccination = vac as f32; self.initial_infected = init_inf;
        self.reinfection = reinf; self.time_scale = ts;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let isolate = (buttons & 2) != 0;
        match kind {
            PointerKind::Down => { self.last_px = Some((x, y)); self.stamp(x, y, !isolate); }
            PointerKind::Move if buttons != 0 => {
                if let Some((lx, ly)) = self.last_px {
                    for i in 1..=4 {
                        let t = i as f32 / 4.0;
                        self.stamp(lx + (x - lx) * t, ly + (y - ly) * t, !isolate);
                    }
                } else { self.stamp(x, y, !isolate); }
                self.last_px = Some((x, y));
            }
            PointerKind::Up => self.last_px = None,
            PointerKind::Wheel => {
                self.brush_radius = (self.brush_radius + if buttons != 0 { 1 } else { -1 }).clamp(1, 16);
            }
            _ => {}
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let (s, inf, r, v) = self.counts();
        let n = (s + inf + r + v).max(1) as f32;
        let r0 = self.r0();
        let herd = if r0 > 1.0 { (1.0 - 1.0 / r0).clamp(0.0, 1.0) } else { 0.0 };
        vec![
            ("S".into(), format!("{} ({:.1}%)", s, s as f32 / n * 100.0)),
            ("I".into(), format!("{} ({:.1}%)", inf, inf as f32 / n * 100.0)),
            ("R".into(), format!("{} ({:.1}%)", r, r as f32 / n * 100.0)),
            ("V".into(), format!("{} ({:.1}%)", v, v as f32 / n * 100.0)),
            ("R0".into(), format!("{r0:.2}")),
            ("Reff".into(), format!("{:.2}", self.reff)),
            ("Peak".into(), self.peak.to_string()),
            ("Herd immunity".into(), format!("{:.0}%", herd * 100.0)),
            ("Steps".into(), self.steps.to_string()),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("I".into(), self.counts().1 as f64)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, _colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || self.gw == 0 || self.gh == 0 || out.len() < w * h * 4 { return true; }
        for py in 0..h {
            let src_row = ((py * self.gh) / h) * self.gw;
            for px in 0..w {
                let (r, g, b) = match self.state[src_row + (px * self.gw) / w] {
                    S => (42, 58, 84), I => (238, 64, 56), R => (54, 196, 138), _ => (68, 148, 238),
                };
                let o = (py * w + px) * 4;
                out[o] = r; out[o + 1] = g; out[o + 2] = b; out[o + 3] = 255;
            }
        }
        true
    }
    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spreads_then_declines_with_recovery() {
        let mut sim = EpidemicSim::new(120, 90, 42);
        sim.apply_preset("covid_wave");
        let (_, initial_i, _, _) = sim.counts();
        let mut max_i = initial_i;
        for _ in 0..220 {
            sim.step(1.0 / 60.0);
            let (_, inf, _, _) = sim.counts();
            if inf > max_i { max_i = inf; }
        }
        let (_, late_i, recovered, _) = sim.counts();
        assert!(max_i > initial_i * 3, "epidemic should spread: {initial_i} -> {max_i}");
        assert!(recovered > 0, "infected should recover");
        assert!(late_i < max_i, "epidemic should decline: {max_i} -> {late_i}");
    }
    #[test]
    fn vaccination_reduces_peak() {
        let mut base = EpidemicSim::new(120, 90, 7);
        base.apply_preset("covid_wave");
        base.set_param("vaccination", ParamValue::Float(0.0));
        let mut vax = EpidemicSim::new(120, 90, 7);
        vax.apply_preset("covid_wave");
        vax.set_param("vaccination", ParamValue::Float(0.60));
        for _ in 0..160 { base.step(1.0 / 60.0); vax.step(1.0 / 60.0); }
        assert!(vax.peak < base.peak, "vaccination should reduce peak: {} vs {}", vax.peak, base.peak);
    }
    #[test]
    fn render_works_and_is_distinct() {
        let mut sim = EpidemicSim::new(120, 90, 9);
        sim.apply_preset("covid_wave");
        for _ in 0..20 { sim.step(1.0 / 60.0); }
        let (w, h) = (240u32, 180u32);
        let mut out = vec![0u8; (w * h * 4) as usize];
        assert!(sim.render_field(&mut out, w, h, "copper"));
        assert!(out.chunks_exact(4).all(|p| p[3] == 255));
        let colors: std::collections::HashSet<[u8; 3]> =
            out.chunks_exact(4).map(|p| [p[0], p[1], p[2]]).collect();
        assert!(colors.len() >= 3, "expected multiple state colors, got {}", colors.len());
        let m = sim.metrics();
        assert!(m.iter().any(|(k, _)| k == "Reff"));
        assert!(m.iter().any(|(k, _)| k == "Steps"));
    }
}
