//! Orbital resonances in the circular restricted three-body problem.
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

#[inline]
fn accel(x: f64, y: f64, px: f64, py: f64, gm: f64, rp3: f64) -> (f64, f64) {
    let r2 = (x * x + y * y).max(1e-4);
    let r3 = r2 * r2.sqrt();
    let dx = px - x;
    let dy = py - y;
    let d2 = (dx * dx + dy * dy).max(1e-4);
    let d3 = d2 * d2.sqrt();
    (
        -x / r3 + gm * (dx / d3 - px / rp3),
        -y / r3 + gm * (dy / d3 - py / rp3),
    )
}

pub struct OrbitalResonanceSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String,
    n: usize, planet_mass: f64, planet_radius: f64, eccentricity: f64, time_scale: f64, trail_length: usize, steps: u64,
    pangle: f64, px: f64, py: f64,
    ax: Vec<f64>, ay: Vec<f64>, avx: Vec<f64>, avy: Vec<f64>, r0: Vec<f64>,
    trail: Vec<Vec<(f32, f32)>>, escaped_flag: Vec<bool>,
    resonant: f64, mean_semi: f64, escaped_frac: f64,
}

impl OrbitalResonanceSim {
    pub const META: SimMeta = SimMeta {
        id: "orbital_resonance", name: "Orbital Resonances (Restricted 3-Body)", category: "Gravity",
        description: "Asteroid belt under the Sun and a Jupiter-like planet: mean-motion resonances carve Kirkwood gaps, trap Trojans at L4/L5 and scatter chaotic orbits.",
        equation: "r'' = −GM_sun r/r³ + GM_p[(r_p − r)/|r_p − r|³ − r_p/|r_p|³]  (circular restricted 3-body, planet orbit R_p)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, seed, rng: Rng::new(seed.max(1)), preset: "kirkwood".into(),
            n: 300, planet_mass: 0.001, planet_radius: 2.5, eccentricity: 0.05, time_scale: 1.0,
            trail_length: 40, steps: 0, pangle: 0.0, px: 2.5, py: 0.0,
            ax: vec![0.0; MAXA], ay: vec![0.0; MAXA], avx: vec![0.0; MAXA], avy: vec![0.0; MAXA],
            r0: vec![0.0; MAXA], trail: vec![Vec::new(); MAXA], escaped_flag: vec![false; MAXA],
            resonant: 0.0, mean_semi: 0.0, escaped_frac: 0.0,
        };
        s.reset(); s
    }
    fn init_asteroid(&mut self, i: usize) {
        let u = self.rng.range(0.0, 1.0) as f64;
        let u2 = self.rng.range(0.0, 1.0) as f64;
        let rp = self.planet_radius;
        let (r, th, ecc_scale) = match self.preset.as_str() {
            "trojan" => (rp * (1.0 + 0.04 * (u - 0.5)), std::f64::consts::FRAC_PI_3 + 0.24 * (u2 - 0.5), 0.2),
            "plutinos" => (3.9 + 0.10 * (u - 0.5), u2 * std::f64::consts::TAU, 1.0),
            "inner_belt" => (1.4 + 0.6 * u, u2 * std::f64::consts::TAU, 1.0),
            "scattered" => (2.0 + 3.5 * u, u2 * std::f64::consts::TAU, 1.0),
            _ => (1.6 + 2.0 * u, u2 * std::f64::consts::TAU, 1.0),
        };
        let v = (1.0 / r).sqrt() * (1.0 + self.eccentricity * ecc_scale * (u2 - 0.5));
        self.r0[i] = r;
        self.ax[i] = r * th.cos(); self.ay[i] = r * th.sin();
        self.avx[i] = -v * th.sin(); self.avy[i] = v * th.cos();
        self.trail[i].clear();
    }
    fn respawn(&mut self, i: usize) {
        let r = self.r0[i].max(0.5);
        let th = self.rng.range(0.0, std::f64::consts::TAU) as f64;
        let v = (1.0 / r).sqrt();
        self.ax[i] = r * th.cos(); self.ay[i] = r * th.sin();
        self.avx[i] = -v * th.sin(); self.avy[i] = v * th.cos();
        self.trail[i].clear();
    }
    fn update_metrics(&mut self) {
        let mut sum = 0.0; let mut res = 0usize; let mut esc = 0usize;
        for i in 0..self.n {
            let r = (self.ax[i] * self.ax[i] + self.ay[i] * self.ay[i]).sqrt();
            sum += r;
            if self.escaped_flag[i] { esc += 1; }
            let k = (self.planet_radius / r.max(1e-3)).powf(1.5);
            if (k - 2.0).abs() < 0.10 || (k - 3.0).abs() < 0.14 || (k - 1.5).abs() < 0.10 { res += 1; }
        }
        let inv = 1.0 / self.n.max(1) as f64;
        self.mean_semi = sum * inv;
        self.resonant = res as f64 * inv;
        self.escaped_frac = esc as f64 * inv;
    }
}

impl Simulation for OrbitalResonanceSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1)); self.steps = 0;
        self.pangle = 0.0; self.px = self.planet_radius; self.py = 0.0;
        for i in 0..MAXA { self.escaped_flag[i] = false; }
        for i in 0..self.n { self.init_asteroid(i); }
        self.update_metrics();
    }
    fn step(&mut self, dt: f32) {
        let total = (dt as f64) * self.time_scale * 0.6;
        if total <= 0.0 { return; }
        let h = (total / 4.0).min(0.015);
        let w = (1.0 / self.planet_radius.powi(3)).sqrt();
        let gm = self.planet_mass;
        let rp3 = self.planet_radius.powi(3);
        for _ in 0..4 {
            // Advance planet on its circular orbit exactly.
            self.pangle += w * h;
            let (s, c) = self.pangle.sin_cos();
            self.px = self.planet_radius * c;
            self.py = self.planet_radius * s;
            // Symplectic leapfrog (kick-drift-kick) for massless asteroids.
            for i in 0..self.n {
                let (mut x, mut y) = (self.ax[i], self.ay[i]);
                let (mut vx, mut vy) = (self.avx[i], self.avy[i]);
                let (ax0, ay0) = accel(x, y, self.px, self.py, gm, rp3);
                vx += 0.5 * h * ax0; vy += 0.5 * h * ay0;
                x += h * vx; y += h * vy;
                let (ax1, ay1) = accel(x, y, self.px, self.py, gm, rp3);
                vx += 0.5 * h * ax1; vy += 0.5 * h * ay1;
                self.ax[i] = x; self.ay[i] = y;
                self.avx[i] = vx; self.avy[i] = vy;
            }
        }
        for i in 0..self.n {
            let r = (self.ax[i] * self.ax[i] + self.ay[i] * self.ay[i]).sqrt();
            if !r.is_finite() || r > 12.0 {
                self.escaped_flag[i] = true;
                self.respawn(i);
            } else if self.trail_length > 0 {
                self.trail[i].push((self.ax[i] as f32, self.ay[i] as f32));
                if self.trail[i].len() > self.trail_length { self.trail[i].remove(0); }
            }
        }
        self.steps += 1;
        self.update_metrics();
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
        if kind != PointerKind::Down && kind != PointerKind::Move { return; }
        let wx = (x / self.width.max(1) as f32 - 0.5) * 10.0;
        let wy = (0.5 - y / self.height.max(1) as f32) * 10.0;
        self.planet_radius = (((wx * wx + wy * wy).sqrt()).clamp(1.5, 4.0)) as f64;
        self.reset();
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Mean Radius".into(), format!("{:.3}", self.mean_semi)),
            ("Resonant Fraction".into(), format!("{:.3}", self.resonant)),
            ("Escaped Fraction".into(), format!("{:.3}", self.escaped_frac)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Mean Radius".into(), self.mean_semi)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = width.min(height) as f32 * 0.16;
        // 4 resonance rings + planet orbit + Sun + planet + one small circle per asteroid.
        let rp = self.planet_radius;
        let rings = [
            (rp / 3.0f64.powf(2.0 / 3.0), [0.55, 0.68, 0.9], 0.26), // 3:1
            (rp / 2.5f64.powf(2.0 / 3.0), [0.62, 0.75, 0.92], 0.24), // 5:2
            (rp / (7.0 / 3.0f64).powf(2.0 / 3.0), [0.68, 0.82, 0.95], 0.22), // 7:3
            (rp / 2.0f64.powf(2.0 / 3.0), [0.78, 0.9, 0.98], 0.28), // 2:1
        ];
        for &(rr, col, a) in &rings {
            dl.circle(cx, cy, rr as f32 * sc, col, a);
        }
        dl.circle(cx, cy, rp as f32 * sc, [0.55, 0.6, 0.72], 0.22);
        dl.circle(cx, cy, 5.0, [0.98, 0.8, 0.35], 1.0);
        dl.circle(cx + self.px as f32 * sc, cy - self.py as f32 * sc, 3.5, [0.95, 0.5, 0.3], 1.0);
        for i in 0..self.n {
            for w in self.trail[i].windows(2) {
                dl.line(cx + w[0].0 * sc, cy - w[0].1 * sc, cx + w[1].0 * sc, cy - w[1].1 * sc, [0.45, 0.7, 0.85], 0.3);
            }
            let x = cx + self.ax[i] as f32 * sc;
            let y = cy - self.ay[i] as f32 * sc;
            dl.circle(x, y, 1.3, [0.78, 0.85, 0.93], 0.9);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kirkwood_bounded() {
        let mut s = OrbitalResonanceSim::new(800, 600, 1);
        for p in ["kirkwood", "plutinos", "inner_belt", "scattered"] {
            s.apply_preset(p);
            for _ in 0..100 { s.step(1.0 / 60.0); }
            for i in 0..s.n {
                let r = (s.ax[i] * s.ax[i] + s.ay[i] * s.ay[i]).sqrt();
                assert!(r.is_finite() && r < 20.0, "preset {p} asteroid {i} r={r}");
            }
        }
    }
    #[test]
    fn trojan_near_l4() {
        let mut s = OrbitalResonanceSim::new(800, 600, 1);
        s.apply_preset("trojan");
        for _ in 0..100 { s.step(1.0 / 60.0); }
        let (mut sx, mut sy) = (0.0, 0.0);
        for i in 0..s.n { sx += s.ax[i]; sy += s.ay[i]; }
        let mean_ang = sy.atan2(sx);
        let l4 = std::f64::consts::FRAC_PI_3;
        assert!((mean_ang - l4).abs() < 0.6, "mean angle {mean_ang} far from L4 {l4}");
    }
    #[test]
    fn render_presets_and_pointer() {
        let mut s = OrbitalResonanceSim::new(800, 600, 1);
        for p in ["kirkwood", "trojan", "plutinos", "inner_belt", "scattered"] {
            s.apply_preset(p);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert!(dl.segments.iter().all(|v| v.is_finite()));
            assert!(dl.circles.iter().all(|v| v.is_finite()));
            let nc = dl.circles.len() / 7;
            assert!(nc >= 7 && nc <= 7 + 600, "unexpected circle count {nc}");
        }
        s.pointer(PointerKind::Down, 600.0, 300.0, 0);
        assert!(s.planet_radius >= 1.5 && s.planet_radius <= 4.0);
        let ms = s.metrics();
        assert!(ms.iter().any(|(k, _)| k == "Mean Radius"));
        assert!(ms.iter().any(|(k, _)| k == "Resonant Fraction"));
        assert!(ms.iter().any(|(k, _)| k == "Escaped Fraction"));
        assert!(ms.iter().any(|(k, _)| k == "Steps"));
        assert!(s.primary_metric().is_some());
    }
}
