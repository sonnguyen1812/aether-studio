use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("drive_amp", "Drive Amplitude", 0.0, 3.0, 0.05, 0.9),
    ParamSpec::range("drive_freq", "Drive Frequency", 0.05, 2.0, 0.01, 0.35),
    ParamSpec::range("noise", "Noise", 0.0, 1.5, 0.01, 0.25),
    ParamSpec::range("barrier", "Barrier", 0.2, 4.0, 0.05, 1.0),
    ParamSpec::range("damping", "Damping", 0.05, 2.0, 0.01, 0.25),
    ParamSpec::range("particle_count", "Particles", 120.0, 300.0, 10.0, 180.0),
    ParamSpec::range("trail_length", "Trail Length", 4.0, 40.0, 1.0, 18.0),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.05, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "stochastic_resonance", name: "Stochastic Resonance" },
    PresetSpec { id: "bistable_switch", name: "Bistable Switch" },
    PresetSpec { id: "periodic_escapes", name: "Periodic Escapes" },
    PresetSpec { id: "kramers_escape", name: "Kramers Escape" },
    PresetSpec { id: "synchronization", name: "Synchronization" },
];
static META_DEF: SimMeta = SimMeta {
    id: "stochastic_resonance", name: "Stochastic Resonance", category: "Statistical Physics",
    description: "Particles in a driven double-well potential with damping and Gaussian noise.",
    equation: "V(x) = barrier*(x^2 - x0^2)^2/x0^4 - drive_amp*x*cos(2*pi*drive_freq*t)",
    controls: CONTROLS, presets: PRESETS, default_colormap: "inferno",
};
struct Particle { x: f64, v: f64, well: i8, trail: Vec<f64> }
fn rand_u64(s: &mut u64) -> u64 {
    let mut x = *s; x ^= x >> 12; x ^= x << 25; x ^= x >> 27; *s = x;
    x.wrapping_mul(0x2545F4914F6CDD1D)
}
fn rand_f64(s: &mut u64) -> f64 { ((rand_u64(s) >> 11) as f64) * (1.0 / ((1u64 << 53) as f64)) }
fn rand_gauss(s: &mut u64) -> f64 {
    let (u1, u2) = (rand_f64(s).max(1e-12), rand_f64(s));
    (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
}
pub struct StochasticResonanceSim {
    width: u32, height: u32, particles: Vec<Particle>,
    time: f64, steps: u64, switches: u64, sync_acc: f64, mean_hist: Vec<f64>, drive_hist: Vec<f64>,
    drive_amp: f64, drive_freq: f64, noise: f64, barrier: f64, damping: f64,
    particle_count: usize, trail_length: usize, time_scale: f64, seed: u64, rng: u64,
}
impl StochasticResonanceSim {
    pub const META: SimMeta = META_DEF;
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64), particles: Vec::new(),
            time: 0.0, steps: 0, switches: 0, sync_acc: 0.0,
            mean_hist: Vec::with_capacity(120), drive_hist: Vec::with_capacity(120),
            drive_amp: 0.9, drive_freq: 0.35, noise: 0.25, barrier: 1.0, damping: 0.25,
            particle_count: 180, trail_length: 18, time_scale: 1.0, seed: seed.max(1), rng: seed.max(1),
        };
        sim.reset(); sim
    }
    fn set_f(&mut self, key: &str, v: f64) {
        match key {
            "drive_amp" => self.drive_amp = v.clamp(0.0, 3.0),
            "drive_freq" => self.drive_freq = v.clamp(0.05, 2.0),
            "noise" => self.noise = v.clamp(0.0, 1.5),
            "barrier" => self.barrier = v.clamp(0.2, 4.0),
            "damping" => self.damping = v.clamp(0.05, 2.0),
            "particle_count" => { self.particle_count = (v.round() as usize).clamp(120, 300); self.reset(); }
            "trail_length" => self.trail_length = (v.round() as usize).clamp(4, 40),
            "time_scale" => self.time_scale = v.clamp(0.1, 4.0),
            "seed" => { self.seed = (v.round() as u64).max(1); self.rng = self.seed; }
            _ => {}
        }
    }
}
impl Simulation for StochasticResonanceSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, w: u32, h: u32) { self.width = w.max(64); self.height = h.max(64); }
    fn reset(&mut self) {
        self.rng = self.seed.max(1); self.time = 0.0; self.steps = 0; self.switches = 0; self.sync_acc = 0.0;
        self.mean_hist.clear(); self.drive_hist.clear(); self.particles.clear();
        for i in 0..self.particle_count {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let x = side * (0.65 + 0.3 * rand_f64(&mut self.rng));
            let v = 0.15 * rand_gauss(&mut self.rng);
            self.particles.push(Particle { x, v, well: if x >= 0.0 { 1 } else { -1 }, trail: vec![x] });
        }
    }
    fn step(&mut self, dt: f32) {
        let dt_eff = (dt as f64).clamp(0.0, 0.05) * self.time_scale;
        if dt_eff <= 0.0 || self.particles.is_empty() { return; }
        let sub = ((dt_eff / 0.008).ceil() as usize).clamp(1, 8);
        let h = dt_eff / sub as f64;
        let na = (2.0 * self.noise * h).max(0.0).sqrt();
        let tlen = self.trail_length.max(2);
        let rng = &mut self.rng;
        for _ in 0..sub {
            self.time += h;
            let df = self.drive_amp * (std::f64::consts::TAU * self.drive_freq * self.time).cos();
            for p in self.particles.iter_mut() {
                let x = p.x.clamp(-3.5, 3.5);
                let f = -4.0 * self.barrier * x * (x * x - 1.0) + df - self.damping * p.v;
                p.v = (p.v + f * h + na * rand_gauss(rng)).clamp(-25.0, 25.0);
                p.x = (p.x + p.v * h).clamp(-4.0, 4.0);
                let well = if p.x >= 0.0 { 1 } else { -1 };
                if well != p.well { self.switches += 1; p.well = well; }
                p.trail.push(p.x);
                if p.trail.len() > tlen { p.trail.remove(0); }
            }
        }
        let n = self.particles.len() as f64;
        let mean_x = self.particles.iter().map(|p| p.x).sum::<f64>() / n;
        self.sync_acc += self.particles.iter().map(|p| p.well as f64).sum::<f64>().abs() / n;
        self.mean_hist.push(mean_x); if self.mean_hist.len() > 120 { self.mean_hist.remove(0); }
        let dv = self.drive_amp * (std::f64::consts::TAU * self.drive_freq * self.time).cos();
        self.drive_hist.push(dv); if self.drive_hist.len() > 120 { self.drive_hist.remove(0); }
        self.steps += 1;
    }
    fn set_param(&mut self, k: &str, v: ParamValue) { if let Some(f) = v.as_f64() { self.set_f(k, f); } }
    fn param(&self, k: &str) -> Option<ParamValue> {
        let v = match k {
            "drive_amp" => self.drive_amp, "drive_freq" => self.drive_freq, "noise" => self.noise,
            "barrier" => self.barrier, "damping" => self.damping,
            "particle_count" => self.particle_count as f64, "trail_length" => self.trail_length as f64,
            "time_scale" => self.time_scale, "seed" => self.seed as f64, _ => return None,
        };
        Some(ParamValue::Float(v))
    }
    fn apply_preset(&mut self, id: &str) {
        let (a, f, n, b, d) = match id {
            "stochastic_resonance" => (0.9, 0.35, 0.25, 1.0, 0.25),
            "bistable_switch" => (1.4, 0.2, 0.15, 0.8, 0.3),
            "periodic_escapes" => (1.8, 0.15, 0.08, 1.0, 0.2),
            "kramers_escape" => (0.0, 0.2, 0.75, 1.5, 0.4),
            "synchronization" => (1.5, 0.3, 0.35, 0.9, 0.35),
            _ => return,
        };
        self.drive_amp = a; self.drive_freq = f; self.noise = n; self.barrier = b; self.damping = d;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, buttons: u32) {
        if kind == PointerKind::Up || buttons == 0 { return; }
        let dir = if x < self.width as f32 * 0.5 { -1.0 } else { 1.0 };
        let kick = if kind == PointerKind::Wheel { 1.5 } else { 3.5 };
        let rng = &mut self.rng;
        for p in self.particles.iter_mut() { p.v += dir * kick * (0.5 + 0.5 * rand_f64(rng)); }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let n = self.particles.len().max(1) as f64;
        let mean_x = self.particles.iter().map(|p| p.x).sum::<f64>() / n;
        let energy = self.particles.iter().map(|p| 0.5 * p.v * p.v + self.barrier * (p.x * p.x - 1.0).powi(2)).sum::<f64>() / n;
        let (sync, rate) = (self.sync_acc / self.steps.max(1) as f64, self.switches as f64 / self.time.max(0.01));
        vec![
            ("Switching Rate".into(), format!("{rate:.2} /s")), ("Mean Position".into(), format!("{mean_x:+.3}")),
            ("Synchronization".into(), format!("{sync:.3}")), ("Energy".into(), format!("{energy:.3}")),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Switching Rate".into(), self.switches as f64 / self.time.max(0.01)))
    }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (wf, hf, m) = (width.max(64) as f32, height.max(64) as f32, 40.0f32);
        let map_x = |wx: f64| -> f32 { m + ((wx.clamp(-2.6, 2.6) + 2.6) / 5.2) as f32 * (wf - 2.0 * m) };
        let (base_y, cb, ch) = (hf * 0.30, hf * 0.48, hf * 0.32);
        let mut prev: Option<(f32, f32)> = None;
        for k in 0..=48 {
            let wx = -2.4 + 4.8 * k as f64 / 48.0;
            let v = self.barrier * (wx * wx - 1.0).powi(2);
            let pt = (map_x(wx), cb - (v / (4.0 * self.barrier.max(0.01))).clamp(0.0, 1.0) as f32 * ch);
            if let Some((px, py)) = prev { dl.line(px, py, pt.0, pt.1, [0.28, 0.36, 0.44], 0.85); }
            prev = Some(pt);
        }
        dl.line(wf * 0.5, base_y - hf * 0.12, wf * 0.5, cb + 10.0, [0.22, 0.28, 0.34], 0.6);
        for (i, p) in self.particles.iter().enumerate() {
            let col = if p.x >= 0.0 { [0.20, 0.85, 0.95] } else { [0.95, 0.55, 0.25] };
            let py = base_y + ((i % 13) as f32 - 6.0) * (hf * 0.011);
            for seg in p.trail.windows(2) { dl.line(map_x(seg[0]), py, map_x(seg[1]), py, col, 0.35); }
            dl.circle(map_x(p.x), py, 2.6, col, 0.95);
        }
        let (ix0, ix1, iy0, iy1) = (m, wf - m, hf * 0.62, hf - 28.0);
        let imid = 0.5 * (iy0 + iy1);
        dl.line(ix0, iy0, ix1, iy0, [0.20, 0.26, 0.32], 0.8);
        dl.line(ix0, iy1, ix1, iy1, [0.20, 0.26, 0.32], 0.8);
        dl.line(ix0, imid, ix1, imid, [0.16, 0.22, 0.28], 0.6);
        let plot = |dl: &mut DrawList, hist: &[f64], scale: f64, col: [f32; 3], alpha: f32| {
            if hist.len() < 2 { return; }
            let (hh, n) = ((iy1 - iy0) * 0.42, hist.len());
            for k in 1..n {
                let x0 = ix0 + (k - 1) as f32 / (n - 1) as f32 * (ix1 - ix0);
                let x1 = ix0 + k as f32 / (n - 1) as f32 * (ix1 - ix0);
                let y0 = imid - (hist[k - 1] / scale).clamp(-1.0, 1.0) as f32 * hh;
                let y1 = imid - (hist[k] / scale).clamp(-1.0, 1.0) as f32 * hh;
                dl.line(x0, y0, x1, y1, col, alpha);
            }
        };
        plot(dl, &self.drive_hist, self.drive_amp.max(0.5), [1.0, 0.72, 0.25], 0.9);
        plot(dl, &self.mean_hist, 2.0, [0.75, 0.95, 1.0], 0.95);
        !dl.segments.is_empty() && !dl.circles.is_empty()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn higher_noise_increases_switching() {
        let run = |noise: f64| {
            let mut s = StochasticResonanceSim::new(400, 300, 42);
            s.set_param("drive_amp", ParamValue::Float(0.0));
            s.set_param("noise", ParamValue::Float(noise));
            s.set_param("barrier", ParamValue::Float(1.2));
            s.reset();
            for _ in 0..400 { s.step(0.02); }
            s.switches
        };
        let (low, high) = (run(0.01), run(0.8));
        assert!(high > low, "high noise switches={high}, low={low}");
    }
    #[test]
    fn resonant_drive_increases_synchronization() {
        let run = |amp: f64| {
            let mut s = StochasticResonanceSim::new(400, 300, 7);
            s.set_param("drive_amp", ParamValue::Float(amp));
            s.set_param("drive_freq", ParamValue::Float(0.3));
            s.set_param("noise", ParamValue::Float(0.15));
            s.set_param("barrier", ParamValue::Float(0.8));
            s.set_param("damping", ParamValue::Float(0.25));
            s.reset();
            for _ in 0..300 { s.step(0.02); }
            s.sync_acc / s.steps.max(1) as f64
        };
        let (driven, free) = (run(1.8), run(0.0));
        assert!(driven > free + 0.15, "driven={driven:.3}, free={free:.3}");
    }
    #[test]
    fn render_and_presets_work() {
        let mut s = StochasticResonanceSim::new(800, 600, 1337);
        for _ in 0..40 { s.step(0.016); }
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600) && !dl.segments.is_empty() && !dl.circles.is_empty());
        assert!(dl.segments.iter().all(|v| v.is_finite()) && dl.circles.iter().all(|v| v.is_finite()));
        assert_eq!(s.meta().presets.len(), 5);
        for p in s.meta().presets {
            s.apply_preset(p.id);
            for _ in 0..5 { s.step(0.016); }
            let mut d = DrawList::default();
            assert!(s.render_drawlist(&mut d, 800, 600));
        }
        assert_eq!(s.metrics().len(), 5);
    }
}
