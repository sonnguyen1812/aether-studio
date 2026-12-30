use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const N: usize = 56;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("exchange_j", "Exchange J", 0.0, 2.0, 0.02, 1.0, "J"),
    ParamSpec::range_unit("field_b", "Field B", 0.0, 2.0, 0.02, 0.5, "B"),
    ParamSpec::range_unit("anisotropy", "Anisotropy K", 0.0, 1.5, 0.02, 0.2, "K"),
    ParamSpec::range_unit("damping", "Damping α", 0.0, 0.3, 0.005, 0.02, "α"),
    ParamSpec::range_unit("twist_angle", "Twist Angle", -3.14, 3.14, 0.05, 0.0, "rad"),
    ParamSpec::range_unit("drive_freq", "Drive Freq", 0.0, 4.0, 0.02, 0.8, "ω"),
    ParamSpec::range_unit("drive_amp", "Drive Amp", 0.0, 2.0, 0.02, 0.0, "h"),
    ParamSpec::range_unit("time_scale", "Time Scale", 0.05, 4.0, 0.05, 1.0, "x"),
    ParamSpec::range_unit("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0, ""),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "packet", name: "Spin Wave Packet" },
    PresetSpec { id: "domain_wall", name: "Domain Wall" },
    PresetSpec { id: "ferromagnetic_resonance", name: "Ferromagnetic Resonance" },
    PresetSpec { id: "antiferromagnetic", name: "Antiferromagnetic Chain" },
    PresetSpec { id: "spin_glass", name: "Spin Glass" },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Init { Packet, DomainWall, Fmr, Afm, Glass }

#[derive(Clone, Copy, Default)]
struct V3 { x: f64, y: f64, z: f64 }
impl V3 {
    fn new(x: f64, y: f64, z: f64) -> Self { Self { x, y, z } }
    fn dot(self, o: Self) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    fn cross(self, o: Self) -> Self {
        Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    fn norm(self) -> f64 { self.dot(self).sqrt() }
    fn scale(self, s: f64) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
    fn normed(self) -> Self {
        let n = self.norm();
        if n > 1e-12 { self.scale(1.0 / n) } else { V3::new(0.0, 0.0, 1.0) }
    }
}

pub struct SpinWaveSim {
    width: u32, height: u32, seed: u64, rng: u64,
    spins: Vec<V3>, bonds: Vec<f64>,
    exchange_j: f64, field_b: f64, anisotropy: f64, damping: f64,
    twist_angle: f64, drive_freq: f64, drive_amp: f64, time_scale: f64,
    init: Init, t: f64, steps: u64, dragging: bool,
    mz: f64, energy: f64, precession: f64, wall_width: f64, norm_err: f64,
}

impl SpinWaveSim {
    pub const META: SimMeta = SimMeta {
        id: "spin_wave",
        name: "Spin Waves & Magnons",
        category: "Magnetism",
        description: "1D classical Heisenberg spin chain evolved with the Landau-Lifshitz-Gilbert equation under exchange, Zeeman field, anisotropy, damping, and oscillatory drive.",
        equation: "ds_i/dt = -s_i × H_eff - α s_i × (s_i × H_eff),  H_eff = J(s_{i-1}+s_{i+1}) + B ẑ + K(s_i·e)e + h_drive",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed: seed.max(1), rng: seed.max(1),
            spins: vec![V3::new(0.0, 0.0, 1.0); N], bonds: vec![1.0; N],
            exchange_j: 1.0, field_b: 0.5, anisotropy: 0.2, damping: 0.02,
            twist_angle: 0.0, drive_freq: 0.8, drive_amp: 0.0, time_scale: 1.0,
            init: Init::Packet, t: 0.0, steps: 0, dragging: false,
            mz: 0.0, energy: 0.0, precession: 0.0, wall_width: 0.0, norm_err: 0.0,
        };
        sim.reset();
        sim
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn next_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64)) }

    fn rebuild_bonds(&mut self) {
        if self.init == Init::Glass {
            for i in 0..self.bonds.len() {
                let s = if self.next_f64() < 0.5 { -1.0 } else { 1.0 };
                self.bonds[i] = self.exchange_j * s * (0.7 + 0.6 * self.next_f64());
            }
        } else { self.bonds.fill(self.exchange_j); }
    }

    fn init_spins(&mut self) {
        for i in 0..N {
            let u = i as f64 / (N as f64 - 1.0);
            self.spins[i] = match self.init {
                Init::Packet => {
                    let env = (-((u - 0.5) / 0.12).powi(2)).exp();
                    let phi = 0.35 * env * (6.0 * std::f64::consts::PI * u).cos();
                    V3::new(phi.sin(), 0.0, phi.cos())
                }
                Init::DomainWall => {
                    let th = 2.0 * ((u - 0.5) * 12.0).atan();
                    V3::new(th.sin(), 0.0, th.cos())
                }
                Init::Fmr => V3::new(0.15, 0.0, 0.9887),
                Init::Afm => if i % 2 == 0 { V3::new(0.0, 0.0, 1.0) } else { V3::new(0.0, 0.0, -1.0) },
                Init::Glass => {
                    let th = (self.next_f64() * 2.0 - 1.0).acos();
                    let ph = self.next_f64() * 2.0 * std::f64::consts::PI;
                    V3::new(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos())
                }
            };
        }
        self.t = 0.0;
        self.steps = 0;
    }

    fn h_eff(&self, i: usize) -> V3 {
        let s = self.spins[i];
        let mut h = V3::new(0.0, 0.0, self.field_b + self.anisotropy * s.z);
        if i > 0 { h = h.add(self.spins[i - 1].scale(self.bonds[i - 1])); }
        if i + 1 < N { h = h.add(self.spins[i + 1].scale(self.bonds[i])); }
        let drive = self.drive_amp * (self.drive_freq * self.t).sin();
        h.add(V3::new(drive, 0.0, 0.0))
    }

    fn compute_metrics(&mut self) {
        let (mut mz, mut e, mut norm_err, mut precess) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for i in 0..N {
            let s = self.spins[i];
            let h = self.h_eff(i);
            mz += s.z;
            e -= 0.5 * s.dot(h);
            norm_err = norm_err.max((s.norm() - 1.0).abs());
            precess += s.cross(h).norm();
        }
        self.mz = mz / N as f64;
        self.energy = e;
        self.norm_err = norm_err;
        self.precession = precess / N as f64;
        let (mut walls, mut count) = (0.0, 0.0);
        for i in 1..N {
            let ang = self.spins[i - 1].dot(self.spins[i]).clamp(-1.0, 1.0).acos();
            if ang > 0.05 { walls += ang; count += 1.0; }
        }
        self.wall_width = if walls > 1e-6 { (count / walls).max(1.0) } else { 0.0 };
    }

    fn twist_at(&mut self, x: f32, flip: bool) {
        if self.width == 0 { return; }
        let idx = ((x / self.width as f32).clamp(0.0, 0.9999) * N as f32) as usize;
        let theta = if flip { std::f64::consts::PI } else { self.twist_angle };
        for k in 0..N {
            let d = (k as f64 - idx as f64).abs();
            if d > 6.0 { continue; }
            let a = theta * (-d * d / 10.0).exp();
            let (ca, sa) = (a.cos(), a.sin());
            let s = self.spins[k];
            let (sy, sz) = if flip {
                (s.y * ca - s.z * sa, s.y * sa + s.z * ca)
            } else {
                (s.y * ca + s.z * sa, -s.y * sa + s.z * ca)
            };
            self.spins[k] = V3::new(s.x, sy, sz).normed();
        }
        self.compute_metrics();
    }
}

impl Simulation for SpinWaveSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
    }

    fn reset(&mut self) {
        self.rng = self.seed.max(1) ^ 0x9E37_79B9_7F4A_7C15;
        if self.rng == 0 { self.rng = 0x9E37_79B9_7F4A_7C15; }
        self.rebuild_bonds();
        self.init_spins();
        self.dragging = false;
        self.compute_metrics();
    }

    fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() && dt > 0.0 { dt.clamp(0.0, 0.05) as f64 } else { 1.0 / 60.0 };
        let total_dt = dt * self.time_scale;
        let sub = ((total_dt / 0.008).ceil() as usize).clamp(1, 16);
        let h = total_dt / sub as f64;
        let alpha = self.damping;
        let mut next = self.spins.clone();
        for _ in 0..sub {
            for i in 0..N {
                let s = self.spins[i];
                let pre = s.cross(self.h_eff(i));
                let damp = s.cross(pre);
                let ds = pre.scale(-1.0).add(damp.scale(-alpha));
                next[i] = s.add(ds.scale(h)).normed();
            }
            std::mem::swap(&mut self.spins, &mut next);
            self.t += h;
            self.steps += 1;
        }
        self.compute_metrics();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().filter(|v| v.is_finite());
        let clamp = |v: Option<f64>, lo: f64, hi: f64, dst: &mut f64| {
            if let Some(x) = v { *dst = x.clamp(lo, hi); }
        };
        match key {
            "exchange_j" => {
                clamp(f, 0.0, 2.0, &mut self.exchange_j);
                if self.init == Init::Glass { self.rebuild_bonds(); } else { self.bonds.fill(self.exchange_j); }
            }
            "field_b" => clamp(f, 0.0, 2.0, &mut self.field_b),
            "anisotropy" => clamp(f, 0.0, 1.5, &mut self.anisotropy),
            "damping" => clamp(f, 0.0, 0.3, &mut self.damping),
            "twist_angle" => clamp(f, -3.14, 3.14, &mut self.twist_angle),
            "drive_freq" => clamp(f, 0.0, 4.0, &mut self.drive_freq),
            "drive_amp" => clamp(f, 0.0, 2.0, &mut self.drive_amp),
            "time_scale" => clamp(f, 0.05, 4.0, &mut self.time_scale),
            "seed" => if let Some(v) = value.as_i64() {
                self.seed = v.max(1) as u64;
                self.rng = self.seed ^ 0x9E37_79B9_7F4A_7C15;
                if self.rng == 0 { self.rng = 0x9E37_79B9_7F4A_7C15; }
                if self.init == Init::Glass { self.rebuild_bonds(); }
            },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "exchange_j" => ParamValue::Float(self.exchange_j),
            "field_b" => ParamValue::Float(self.field_b),
            "anisotropy" => ParamValue::Float(self.anisotropy),
            "damping" => ParamValue::Float(self.damping),
            "twist_angle" => ParamValue::Float(self.twist_angle),
            "drive_freq" => ParamValue::Float(self.drive_freq),
            "drive_amp" => ParamValue::Float(self.drive_amp),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        let (init, j, b, k, a, da, df) = match preset_id {
            "packet" => (Init::Packet, 1.0, 0.5, 0.2, 0.02, 0.0, 0.8),
            "domain_wall" => (Init::DomainWall, 1.0, 0.05, 0.35, 0.03, 0.0, 0.8),
            "ferromagnetic_resonance" => (Init::Fmr, 0.4, 1.0, 0.1, 0.01, 0.35, 1.0),
            "antiferromagnetic" => (Init::Afm, -1.0, 0.3, 0.0, 0.02, 0.0, 0.8),
            "spin_glass" => (Init::Glass, 1.0, 0.4, 0.15, 0.04, 0.0, 0.8),
            _ => return,
        };
        self.init = init;
        self.exchange_j = j; self.field_b = b; self.anisotropy = k;
        self.damping = a; self.drive_amp = da; self.drive_freq = df;
        self.twist_angle = 0.0;
        self.reset();
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.twist_at(x, false); }
            PointerKind::Move => if self.dragging && (buttons & 1) != 0 { self.twist_at(x, false); },
            PointerKind::Up => {
                if self.dragging && (buttons & 1) == 0 { self.twist_at(x, true); }
                self.dragging = false;
            }
            PointerKind::Wheel => {
                let delta = if buttons > 0 { -0.1 } else { 0.1 };
                self.field_b = (self.field_b + delta).clamp(0.0, 2.0);
                let _ = y;
            }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Mz magnetization".into(), format!("{:+.4}", self.mz)),
            ("Total energy".into(), format!("{:+.4}", self.energy)),
            ("Precession amplitude".into(), format!("{:.4}", self.precession)),
            ("Domain wall width".into(), format!("{:.2}", self.wall_width)),
            ("|s| norm error".into(), format!("{:.2e}", self.norm_err)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Mz magnetization".into(), self.mz)) }

    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (w, h) = (width as f32, height as f32);
        if w <= 0.0 || h <= 0.0 { return false; }
        let (y0, margin, arrow_len) = (h * 0.62, w * 0.08, h * 0.22);
        let span = w - 2.0 * margin;
        dl.line(margin, y0, w - margin, y0, [0.35, 0.38, 0.42], 1.0);
        for i in 0..N {
            let s = self.spins[i];
            let x0 = margin + span * (i as f32 / (N as f32 - 1.0));
            let x1 = x0 + s.x as f32 * arrow_len;
            let y1 = y0 - s.z as f32 * arrow_len;
            let t = ((s.z as f32 + 1.0) * 0.5).clamp(0.0, 1.0);
            let phase = (i as f32 * 0.25 + s.y as f32).sin();
            let rgb = [0.9 * (1.0 - t) + 0.2 * t, 0.35 + 0.35 * (phase * 0.5 + 0.5), 0.25 + 0.65 * t];
            dl.line(x0, y0, x1, y1, rgb, 1.0);
            dl.circle(x1, y1, 2.0, [1.0, 0.92, 0.6], 0.95);
        }
        let (bx, by, bw, bh) = (margin, h * 0.12, w * 0.28, 8.0);
        dl.line(bx, by, bx + bw, by, [0.22, 0.24, 0.28], 1.0);
        let mz = (self.mz as f32).clamp(-1.0, 1.0);
        let fill = (mz.abs() * 0.5 * bw).max(1.0);
        let col = if mz >= 0.0 { [0.25, 0.8, 0.95] } else { [0.95, 0.45, 0.25] };
        let cx = bx + bw * 0.5;
        if mz >= 0.0 { dl.line(cx, by, cx + fill, by, col, 1.0); }
        else { dl.line(cx, by, cx - fill, by, col, 1.0); }
        dl.circle(cx, by, 3.0, [1.0, 1.0, 1.0], 0.9);
        dl.line(bx, by + bh, bx + bw, by + bh, [0.18, 0.2, 0.24], 1.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make(preset: &str) -> SpinWaveSim {
        let mut s = SpinWaveSim::new(800, 600, 1337);
        s.apply_preset(preset);
        s
    }

    #[test]
    fn uniform_precession_larmor_frequency() {
        let mut s = make("ferromagnetic_resonance");
        s.set_param("exchange_j", ParamValue::Float(0.0));
        s.set_param("anisotropy", ParamValue::Float(0.0));
        s.set_param("drive_amp", ParamValue::Float(0.0));
        s.set_param("damping", ParamValue::Float(0.0));
        s.set_param("field_b", ParamValue::Float(1.0));
        for i in 0..N { s.spins[i] = V3::new(0.1, 0.0, 0.9949874371); }
        let (dt, steps) = (0.005f32, 2000usize);
        let (mut prev_ang, mut total_angle, mut total_t) = (s.spins[0].y.atan2(s.spins[0].x), 0.0f64, 0.0f64);
        for _ in 0..steps {
            s.step(dt);
            total_t += dt as f64 * s.time_scale;
            let ang = s.spins[0].y.atan2(s.spins[0].x);
            let mut d = ang - prev_ang;
            while d < -std::f64::consts::PI { d += std::f64::consts::TAU; }
            while d > std::f64::consts::PI { d -= std::f64::consts::TAU; }
            total_angle += d;
            prev_ang = ang;
        }
        let omega = total_angle / total_t;
        assert!((omega - 1.0).abs() < 0.2, "measured omega={omega}, expected ~1.0");
    }

    #[test]
    fn damping_aligns_to_field() {
        let mut s = make("ferromagnetic_resonance");
        s.set_param("damping", ParamValue::Float(0.25));
        s.set_param("drive_amp", ParamValue::Float(0.0));
        s.set_param("anisotropy", ParamValue::Float(0.0));
        s.set_param("exchange_j", ParamValue::Float(0.0));
        for i in 0..N { s.spins[i] = V3::new(0.6, 0.0, 0.8); }
        for _ in 0..4000 { s.step(0.016); }
        assert!(s.mz > 0.999, "spins should align to +z: mz={}", s.mz);
    }

    #[test]
    fn spin_wave_propagates() {
        let mut s = make("packet");
        s.set_param("damping", ParamValue::Float(0.0));
        for i in 0..N { s.spins[i] = V3::new(0.0, 0.0, 1.0); }
        s.spins[0] = V3::new(0.5, 0.0, 0.8660254);
        for _ in 0..1200 { s.step(0.01); }
        assert!(s.spins[10].x.abs() > 1e-4, "wave should reach site 10");
        assert!(s.spins[20].x.abs() > 1e-5, "wave should reach site 20");
    }

    #[test]
    fn spin_norm_preserved() {
        let mut s = make("spin_glass");
        for _ in 0..200 { s.step(0.016); }
        assert!(s.norm_err < 1e-6, "norm error too large: {}", s.norm_err);
    }

    #[test]
    fn render_emits_finite_primitives() {
        let mut s = make("domain_wall");
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert!(dl.segments.len() >= 8 * N);
        assert!(dl.circles.len() >= 7 * N);
        assert!(dl.segments.iter().all(|v| v.is_finite()));
        assert!(dl.circles.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn presets_work_and_metrics_finite() {
        for p in ["packet", "domain_wall", "ferromagnetic_resonance", "antiferromagnetic", "spin_glass"] {
            let mut s = make(p);
            for _ in 0..30 { s.step(0.016); }
            assert!(s.metrics().len() >= 6, "preset {p} metrics");
            assert!(s.mz.is_finite() && s.energy.is_finite() && s.norm_err < 1e-5);
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
        }
    }
}
