//! Orbital resonances in the restricted three-body problem — stub to be expanded.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const MAXA: usize = 600;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("asteroids", "Asteroids", 50.0, 600.0, 50.0, 300.0),
    ParamSpec::range("planet_mass", "Planet Mass", 0.0005, 0.01, 0.0005, 0.001),
    ParamSpec::range("planet_radius", "Planet Orbit Radius", 1.5, 4.0, 0.1, 2.5),
    ParamSpec::range("eccentricity", "Asteroid Spread", 0.0, 0.25, 0.01, 0.05),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 120.0, 10.0, 40.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "kirkwood", name: "Kirkwood Gaps" },
    PresetSpec { id: "trojan", name: "Trojan Clouds" },
    PresetSpec { id: "plutinos", name: "Plutinos (3:2)" },
    PresetSpec { id: "inner_belt", name: "Inner Belt" },
    PresetSpec { id: "scattered", name: "Scattered Disk" },
];

pub struct OrbitalResonanceSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String,
    n: usize, planet_mass: f64, planet_radius: f64, eccentricity: f64, time_scale: f64, trail_length: usize, steps: u64,
    px: f64, py: f64, vx: f64, vy: f64, ax: Vec<f64>, ay: Vec<f64>, avx: Vec<f64>, avy: Vec<f64>, trail: Vec<Vec<(f32, f32)>>,
    semi: Vec<f64>, resonant: f64, mean_semi: f64,
}

impl OrbitalResonanceSim {
    pub const META: SimMeta = SimMeta {
        id: "orbital_resonance", name: "Orbital Resonances (Restricted 3-Body)", category: "Gravity",
        description: "Asteroid belt under the Sun and a Jupiter-like planet: mean-motion resonances carve Kirkwood gaps, trap Trojans at L4/L5 and scatter chaotic orbits.",
        equation: "r'' = −GM_sun r/r³ + GM_p[(r_p − r)/|r_p − r|³ − r_p/|r_p|³]  (circular restricted 3-body, planet orbit R_p)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, rng: Rng::new(seed.max(1)), preset: "kirkwood".into(), n: 300, planet_mass: 0.001, planet_radius: 2.5, eccentricity: 0.05, time_scale: 1.0, trail_length: 40, steps: 0, px: 2.5, py: 0.0, vx: 0.0, vy: 0.0, ax: vec![0.0; MAXA], ay: vec![0.0; MAXA], avx: vec![0.0; MAXA], avy: vec![0.0; MAXA], trail: vec![Vec::new(); MAXA], semi: vec![0.0; MAXA], resonant: 0.0, mean_semi: 0.0 };
        s.reset(); s
    }
}

impl Simulation for OrbitalResonanceSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1)); self.steps = 0;
        self.px = self.planet_radius; self.py = 0.0;
        let vp = (1.0 / self.planet_radius).sqrt();
        self.vx = 0.0; self.vy = vp;
        for t in &mut self.trail { t.clear(); }
        for i in 0..self.n {
            let r = match self.preset.as_str() {
                "trojan" => self.planet_radius * (1.0 + 0.02 * (self.rng.range(0.0, 1.0) - 0.5) as f64),
                "plutinos" => 3.9 + 0.1 * (self.rng.range(0.0, 1.0) - 0.5) as f64,
                "inner_belt" => 1.5 + 0.5 * self.rng.range(0.0, 1.0),
                "scattered" => 2.0 + 3.5 * self.rng.range(0.0, 1.0),
                _ => 1.6 + 2.0 * self.rng.range(0.0, 1.0),
            };
            let th = match self.preset.as_str() {
                "trojan" => 1.0472 + (self.rng.range(0.0, 1.0) - 0.5) * 0.35,
                _ => self.rng.range(0.0, 1.0) * std::f64::consts::TAU,
            };
            let v = (1.0 / r).sqrt();
            self.ax[i] = r * th.cos(); self.ay[i] = r * th.sin();
            self.avx[i] = -v * th.sin(); self.avy[i] = v * th.cos();
            self.semi[i] = r;
        }
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 0.6;
        if total <= 0.0 { return; }
        let h = (total / 4.0).min(0.02);
        for _ in 0..4 {
            // Advance planet on circular orbit exactly.
            let w = (1.0 / self.planet_radius.powi(3)).sqrt();
            let ang = w * h;
            let (c, s) = (ang.cos(), ang.sin());
            let (nx, ny) = (self.px * c - self.py * s, self.px * s + self.py * c);
            self.px = nx; self.py = ny;
            // Kick-drift asteroids with solar gravity + indirect planet term.
            let gm = self.planet_mass;
            for i in 0..self.n {
                let (x, y) = (self.ax[i], self.ay[i]);
                let r2 = (x * x + y * y).max(1e-4);
                let r3 = r2 * r2.sqrt();
                let mut fx = -x / r3; let mut fy = -y / r3;
                let (dx, dy) = (self.px - x, self.py - y);
                let d2 = (dx * dx + dy * dy).max(1e-4);
                let d3 = d2 * d2.sqrt();
                fx += gm * (dx / d3 - self.px / self.planet_radius.powi(3));
                fy += gm * (dy / d3 - self.py / self.planet_radius.powi(3));
                self.avx[i] += h * fx; self.avy[i] += h * fy;
                self.ax[i] = x + h * self.avx[i]; self.ay[i] = y + h * self.avy[i];
            }
        }
        for i in 0..self.n {
            if self.trail_length > 0 {
                self.trail[i].push((self.ax[i] as f32, self.ay[i] as f32));
                if self.trail[i].len() > self.trail_length { self.trail[i].remove(0); }
            }
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        match key {
            "asteroids" => { self.n = (f as usize).clamp(50, 600); self.reset(); }
            "planet_mass" => self.planet_mass = f.clamp(0.0005, 0.01),
            "planet_radius" => { self.planet_radius = f.clamp(1.5, 4.0); self.reset(); }
            "eccentricity" => self.eccentricity = f.clamp(0.0, 0.25),
            "time_scale" => self.time_scale = f.clamp(0.1, 3.0),
            "trail_length" => self.trail_length = (f.max(0.0) as usize).min(120),
            "seed" => { self.seed = f.max(1.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "asteroids" => self.n as f64, "planet_mass" => self.planet_mass, "planet_radius" => self.planet_radius,
            "eccentricity" => self.eccentricity, "time_scale" => self.time_scale, "trail_length" => self.trail_length as f64,
            "seed" => self.seed as f64, _ => return None,
        }))
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "kirkwood" | "trojan" | "plutinos" | "inner_belt" | "scattered" => id.to_string(), _ => "kirkwood".into() };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let wx = (x / self.width.max(1) as f32 - 0.5) * 10.0;
        let wy = (0.5 - y / self.height.max(1) as f32) * 10.0;
        self.planet_radius = (((wx * wx + wy * wy).sqrt()).clamp(1.5, 4.0)) as f64;
        self.reset();
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let mut ms = 0.0f64; let mut res = 0usize;
        for i in 0..self.n {
            let r = (self.ax[i] * self.ax[i] + self.ay[i] * self.ay[i]).sqrt();
            ms += r;
            let ratio = self.planet_radius / r.max(1e-3);
            if (ratio - 2.0).abs() < 0.05 || (ratio - 3.0).abs() < 0.05 || (ratio - 1.5).abs() < 0.04 { res += 1; }
        }
        let mean_semi = ms / self.n.max(1) as f64;
        let resonant = res as f64 / self.n.max(1) as f64;
        vec![("Mean Radius".into(), format!("{:.3}", mean_semi)), ("Resonant Fraction".into(), format!("{:.3}", resonant)), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Mean Radius".into(), self.mean_semi)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = width.min(height) as f32 * 0.16;
        for i in 0..self.n {
            for w in self.trail[i].windows(2) {
                dl.line(cx + w[0].0 * sc, cy - w[0].1 * sc, cx + w[1].0 * sc, cy - w[1].1 * sc, [0.45, 0.7, 0.85], 0.3);
            }
            dl.circle(cx + self.ax[i] as f32 * sc, cy - self.ay[i] as f32 * sc, 1.6, [0.75, 0.82, 0.9], 0.85);
        }
        dl.circle(cx, cy, 5.0, [0.98, 0.8, 0.35], 1.0);
        dl.circle(cx + self.px as f32 * sc, cy - self.py as f32 * sc, 3.5, [0.95, 0.5, 0.3], 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_render() {
        let mut s = OrbitalResonanceSim::new(800, 600, 1);
        for p in ["kirkwood", "trojan", "plutinos", "inner_belt", "scattered"] {
            s.apply_preset(p); for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default(); assert!(s.render_drawlist(&mut dl, 800, 600));
        }
    }
}
