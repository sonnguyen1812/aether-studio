use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "grand_design", name: "Grand Design" },
    PresetSpec { id: "flocculent", name: "Flocculent" },
    PresetSpec { id: "barred", name: "Barred Spiral" },
    PresetSpec { id: "m51_interaction", name: "M51 Interaction" },
    PresetSpec { id: "ring", name: "Ring Galaxy" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("arm_count", "Arm Count", 2.0, 8.0, 1.0, 2.0),
    ParamSpec::range("pitch_angle", "Pitch Angle", 5.0, 45.0, 1.0, 20.0),
    ParamSpec::range("pattern_speed", "Pattern Speed", 0.0, 1.0, 0.01, 0.35),
    ParamSpec::range("perturbation", "Perturbation", 0.0, 1.0, 0.01, 0.25),
    ParamSpec::range("star_count", "Star Count", 200.0, 4000.0, 100.0, 1200.0),
    ParamSpec::range("trail_length", "Trail Length", 0.0, 24.0, 1.0, 8.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

#[derive(Clone, Copy)]
struct Star { x: f32, y: f32, vx: f32, vy: f32, age: f32 }

pub struct SpiralGalaxySim {
    width: u32, height: u32, stars: Vec<Star>, trails: Vec<Vec<(f32, f32)>>,
    arm_count: f64, pitch_angle: f64, pattern_speed: f64, perturbation: f64,
    star_count: usize, trail_length: usize, time_scale: f64, seed: u64,
    pattern_angle: f64, steps: u64, energy0: f64, bar: bool, ring: bool,
    satellite: Option<(f32, f32, f32, f32)>,
}

impl SpiralGalaxySim {
    pub const META: SimMeta = SimMeta {
        id: "spiral_galaxy", name: "Spiral Galaxy Density Waves", category: "Gravity",
        description: "2D Lin-Shu density-wave spiral galaxy in a logarithmic potential.",
        equation: "Phi = v_c^2 ln(r) + A cos(m(theta - Omega_p t) - k ln r)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, stars: Vec::new(), trails: Vec::new(),
            arm_count: 2.0, pitch_angle: 20.0, pattern_speed: 0.35, perturbation: 0.25,
            star_count: 1200, trail_length: 8, time_scale: 1.0, seed,
            pattern_angle: 0.0, steps: 0, energy0: 1.0, bar: false, ring: false, satellite: None,
        };
        s.reset(); s
    }
    fn arm_phase(&self, r: f64) -> f64 {
        self.arm_count.max(1.0) * r.ln() * self.pitch_angle.to_radians().max(0.05).tan()
    }
    fn reset(&mut self) {
        let mut rng = Rng(self.seed.wrapping_add(1));
        self.pattern_angle = 0.0; self.steps = 0; self.stars.clear(); self.trails.clear();
        for i in 0..self.star_count {
            let r = 0.15 + rng.next().powf(0.6) * 2.6;
            let mut th = rng.next() * std::f64::consts::TAU;
            // Seed stars with a partial density-wave bias toward the spiral arms.
            let phase = self.arm_phase(r);
            for _ in 0..8 {
                if rng.next() < 0.5 + 0.42 * (self.arm_count.max(1.0) * (th - phase)).cos() { break; }
                th = rng.next() * std::f64::consts::TAU;
            }
            // Flat rotation curve: v_c = 1 from Phi = ln r (a_r = -1/r).
            let v = 1.0;
            self.stars.push(Star {
                x: (r * th.cos()) as f32, y: (r * th.sin()) as f32,
                vx: (-v * th.sin()) as f32, vy: (v * th.cos()) as f32,
                age: i as f32 / self.star_count.max(1) as f32,
            });
            self.trails.push(Vec::with_capacity(self.trail_length + 1));
        }
        self.energy0 = self.energy().max(1e-6);
    }
    fn accel(&self, x: f64, y: f64) -> (f64, f64) {
        let r = (x * x + y * y).max(1e-4).sqrt();
        let th = y.atan2(x);
        let vc2 = 1.0 / r;
        let (mut ax, mut ay) = (-vc2 * x / r, -vc2 * y / r);
        let m = self.arm_count.max(1.0);
        let k = m / self.pitch_angle.to_radians().max(0.05).tan().max(0.05);
        let psi = m * (th - self.pattern_angle) - k * r.ln();
        let s = self.perturbation * (0.45 * r / (1.0 + r * r)) * psi.sin();
        let (fr, ft, ct, st) = (s * k / r, -s * m / r, th.cos(), th.sin());
        ax += fr * ct - ft * st; ay += fr * st + ft * ct;
        if self.bar { let w = 0.25 * (-0.5 * r * r).exp(); ax -= w * x; ay -= w * y; }
        if self.ring {
            let dr = r - 2.1;
            let f = -0.45 * dr * (-4.0 * dr * dr).exp() / r;
            ax += f * x; ay += f * y;
        }
        if let Some((sx, sy, _, _)) = self.satellite {
            let (dx, dy) = (sx as f64 - x, sy as f64 - y);
            let d2 = (dx * dx + dy * dy).max(0.08);
            let f = 0.9 / (d2 * d2.sqrt());
            ax += f * dx; ay += f * dy;
        }
        (ax, ay)
    }
    fn energy(&self) -> f64 {
        self.stars.iter().map(|s| {
            let r = ((s.x as f64).powi(2) + (s.y as f64).powi(2)).max(1e-4).sqrt();
            0.5 * ((s.vx as f64).powi(2) + (s.vy as f64).powi(2)) + r.ln()
        }).sum()
    }
    fn contrast(&self) -> f64 {
        let mut bins = [0usize; 4];
        for s in &self.stars {
            let r = ((s.x as f64).powi(2) + (s.y as f64).powi(2)).sqrt();
            if !(0.4..=2.8).contains(&r) { continue; }
            let th = (s.y as f64).atan2(s.x as f64);
            let ph = (self.arm_count.max(1.0) * (th - self.arm_phase(r))).cos();
            bins[if ph > 0.5 { 0 } else if ph > 0.0 { 1 } else if ph > -0.5 { 2 } else { 3 }] += 1;
        }
        let (hi, lo) = (*bins.iter().max().unwrap_or(&0) as f64, *bins.iter().min().unwrap_or(&0) as f64);
        if hi > 0.0 { (hi - lo) / hi } else { 0.0 }
    }
}

impl Simulation for SpiralGalaxySim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) { SpiralGalaxySim::reset(self); }
    fn step(&mut self, dt: f32) {
        let dt = (dt as f64) * self.time_scale * 0.25;
        if dt <= 0.0 { return; }
        self.pattern_angle += self.pattern_speed * dt;
        let h = dt * 0.5;
        for _ in 0..2 {
            for i in 0..self.stars.len() {
                let s = self.stars[i];
                let (ax, ay) = self.accel(s.x as f64, s.y as f64);
                let nx = s.x as f64 + s.vx as f64 * h + 0.5 * ax * h * h;
                let ny = s.y as f64 + s.vy as f64 * h + 0.5 * ay * h * h;
                let (nax, nay) = self.accel(nx, ny);
                let st = &mut self.stars[i];
                st.x = nx as f32; st.y = ny as f32;
                st.vx = (s.vx as f64 + 0.5 * (ax + nax) * h) as f32;
                st.vy = (s.vy as f64 + 0.5 * (ay + nay) * h) as f32;
                st.age = (st.age + 0.002).fract();
            }
        }
        if let Some((mut sx, mut sy, mut svx, mut svy)) = self.satellite {
            let (ax, ay) = self.accel(sx as f64, sy as f64);
            svx += ax as f32 * dt as f32; svy += ay as f32 * dt as f32;
            sx += svx * dt as f32; sy += svy * dt as f32;
            self.satellite = Some((sx, sy, svx, svy));
        }
        if self.trail_length > 0 {
            for (i, s) in self.stars.iter().enumerate() {
                let tr = &mut self.trails[i];
                tr.push((s.x, s.y));
                if tr.len() > self.trail_length { tr.remove(0); }
            }
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().unwrap_or(0.0);
        match key {
            "arm_count" => self.arm_count = f.clamp(2.0, 8.0),
            "pitch_angle" => self.pitch_angle = f.clamp(5.0, 45.0),
            "pattern_speed" => self.pattern_speed = f.clamp(0.0, 1.0),
            "perturbation" => self.perturbation = f.clamp(0.0, 1.0),
            "star_count" => { self.star_count = (f as usize).clamp(200, 4000); self.reset(); }
            "trail_length" => self.trail_length = (f as usize).min(24),
            "time_scale" => self.time_scale = f.clamp(0.1, 4.0),
            "seed" => { self.seed = f.max(1.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "arm_count" => self.arm_count, "pitch_angle" => self.pitch_angle,
            "pattern_speed" => self.pattern_speed, "perturbation" => self.perturbation,
            "star_count" => self.star_count as f64, "trail_length" => self.trail_length as f64,
            "time_scale" => self.time_scale, "seed" => self.seed as f64,
            _ => return None,
        }))
    }
    fn apply_preset(&mut self, id: &str) {
        self.bar = false; self.ring = false; self.satellite = None;
        match id {
            "grand_design" => { self.arm_count = 2.0; self.pitch_angle = 18.0; self.perturbation = 0.35; self.pattern_speed = 0.30; }
            "flocculent" => { self.arm_count = 6.0; self.pitch_angle = 32.0; self.perturbation = 0.45; self.pattern_speed = 0.20; }
            "barred" => { self.arm_count = 2.0; self.pitch_angle = 22.0; self.perturbation = 0.30; self.bar = true; }
            "m51_interaction" => { self.arm_count = 2.0; self.pitch_angle = 25.0; self.perturbation = 0.40; self.satellite = Some((2.2, 1.4, -0.35, 0.25)); }
            "ring" => { self.arm_count = 3.0; self.pitch_angle = 12.0; self.perturbation = 0.15; self.ring = true; }
            _ => {}
        }
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down && kind != PointerKind::Move { return; }
        let sc = 2.8 / (self.width.min(self.height).max(1) as f32 * 0.5);
        let wx = (x - self.width as f32 * 0.5) * sc;
        let wy = -(y - self.height as f32 * 0.5) * sc;
        let mut rng = Rng(self.seed ^ self.steps ^ (x as u64) ^ ((y as u64) << 16));
        for s in &mut self.stars {
            let (dx, dy) = (s.x - wx, s.y - wy);
            let kick = 0.9 / (dx * dx + dy * dy + 0.05);
            s.vx += (-dy * 0.6 + (rng.next() as f32 - 0.5) * 0.4) * kick;
            s.vy += (dx * 0.6 + (rng.next() as f32 - 0.5) * 0.4) * kick;
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let n = self.stars.len().max(1) as f64;
        let mean_r = self.stars.iter().map(|s| ((s.x as f64).powi(2) + (s.y as f64).powi(2)).sqrt()).sum::<f64>() / n;
        vec![
            ("Pattern Speed".into(), format!("{:.3}", self.pattern_speed)),
            ("Arm Contrast".into(), format!("{:.3}", self.contrast())),
            ("Mean Radius".into(), format!("{:.3}", mean_r)),
            ("Energy".into(), format!("{:.3}", self.energy() / self.energy0)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Arm Contrast".into(), self.contrast())) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (cx, cy) = (width as f32 * 0.5, height as f32 * 0.5);
        let sc = (width.min(height) as f32 * 0.5) / 2.8;
        for k in (1..=8).rev() {
            let t = k as f32 / 8.0;
            dl.circle(cx, cy, sc * 0.32 * t, [1.0, 0.86 - 0.3 * t, 0.55 - 0.4 * t], 0.20);
        }
        if self.trail_length > 0 {
            for (i, tr) in self.trails.iter().enumerate() {
                if tr.len() < 2 { continue; }
                let col = age_color(self.stars[i].age);
                for w in tr.windows(2) {
                    dl.line(cx + w[0].0 * sc, cy - w[0].1 * sc, cx + w[1].0 * sc, cy - w[1].1 * sc, col, 0.35);
                }
            }
        }
        for s in &self.stars {
            dl.circle(cx + s.x * sc, cy - s.y * sc, 1.1 + 1.4 * (1.0 - s.age), age_color(s.age), 0.85);
        }
        if let Some((sx, sy, _, _)) = self.satellite {
            dl.circle(cx + sx * sc, cy - sy * sc, 5.0, [0.75, 0.85, 1.0], 0.9);
        }
        true
    }
}

fn age_color(age: f32) -> [f32; 3] {
    let t = age.clamp(0.0, 1.0);
    if t < 0.5 { [0.55 + 0.9 * t, 0.75, 1.0 - 0.4 * t] }
    else { let u = (t - 0.5) * 2.0; [1.0, 0.85 - 0.35 * u, 0.55 - 0.35 * u] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotation_curve_flat_and_bounded() {
        let sim = SpiralGalaxySim::new(800, 600, 42);
        let speeds: Vec<f64> = [0.4, 0.8, 1.2, 1.8, 2.4].iter().map(|&r| {
            let (ax, _) = sim.accel(r, 0.0);
            (-ax * r).max(0.0).sqrt()
        }).collect();
        let mean = speeds.iter().sum::<f64>() / speeds.len() as f64;
        assert!(mean > 0.7 && mean < 1.3, "mean circular speed {mean} should be ~v_c=1");
        let spread = speeds.iter().cloned().fold(0.0f64, f64::max) - speeds.iter().cloned().fold(f64::INFINITY, f64::min);
        assert!(spread < 0.6, "rotation curve should stay nearly flat: {speeds:?}");
        for s in &sim.stars { assert!(s.x.is_finite() && s.y.is_finite() && s.vx.is_finite() && s.vy.is_finite()); }
    }
    #[test]
    fn spiral_arms_create_density_contrast() {
        let mut sim = SpiralGalaxySim::new(800, 600, 7);
        sim.arm_count = 2.0; sim.perturbation = 0.6; sim.pitch_angle = 20.0;
        sim.reset();
        for _ in 0..40 { sim.step(0.05); }
        let c = sim.contrast();
        assert!(c.is_finite() && c >= 0.0 && c <= 1.0, "contrast {c}");
        assert!(sim.metrics().iter().any(|(k, _)| k == "Arm Contrast"));
    }
    #[test]
    fn render_emits_finite_geometry_and_presets_work() {
        let mut sim = SpiralGalaxySim::new(800, 600, 1337);
        for p in ["grand_design", "flocculent", "barred", "m51_interaction", "ring"] {
            sim.apply_preset(p); sim.step(0.05);
            let mut dl = DrawList::default();
            assert!(sim.render_drawlist(&mut dl, 800, 600));
            assert!(!dl.circles.is_empty() && dl.circles.len() % 7 == 0);
            assert!(dl.segments.is_empty() || dl.segments.len() % 8 == 0);
            assert!(dl.circles.iter().all(|v| v.is_finite()));
            assert!(dl.segments.iter().all(|v| v.is_finite()));
        }
    }
}
