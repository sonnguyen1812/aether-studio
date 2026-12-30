use crate::engine::{
    write_field, DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation,
};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("wave_height", "Wave Height", 0.05, 4.0, 0.05, 0.8, "m"),
    ParamSpec::range_unit("wavelength", "Wavelength", 4.0, 120.0, 1.0, 24.0, "m"),
    ParamSpec::range_unit("wind_speed", "Wind Speed", 0.0, 30.0, 0.5, 8.0, "m/s"),
    ParamSpec::range("spectrum_width", "Spectrum Width", 0.05, 1.5, 0.05, 0.45),
    ParamSpec::range("gravity", "Gravity", 0.0, 20.0, 0.1, 9.81),
    ParamSpec::range("capillary", "Capillary", 0.0, 0.2, 0.001, 0.074),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.05, 1.0),
    ParamSpec::range("resolution", "Grid Resolution", 32.0, 320.0, 8.0, 160.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "swell", name: "Swell" },
    PresetSpec { id: "storm_sea", name: "Storm Sea" },
    PresetSpec { id: "rogue_wave", name: "Rogue Wave" },
    PresetSpec { id: "capillary_ripples", name: "Capillary Ripples" },
    PresetSpec { id: "ship_wake", name: "Ship Wake" },
];

const WAVES: usize = 12;

#[derive(Clone, Copy)]
struct Comp { k: f32, omega: f32, dir: f32, amp: f32, phase: f32 }

pub struct OceanWaveSim {
    width: u32,
    height: u32,
    time: f32,
    steps: u64,
    wave_height: f32,
    wavelength: f32,
    wind_speed: f32,
    spectrum_width: f32,
    gravity: f32,
    capillary: f32,
    time_scale: f32,
    resolution: f32,
    seed: f32,
    comps: [Comp; WAVES],
    buoys: Vec<(f32, f32)>,
    impulses: Vec<(f32, f32, f32, f32)>,
    field: Vec<f32>,
}

pub fn dispersion_omega(k: f32, gravity: f32, capillary: f32) -> f32 {
    (gravity * k + capillary * k * k * k).max(0.0).sqrt()
}

impl OceanWaveSim {
    pub const META: SimMeta = SimMeta {
        id: "ocean_wave",
        name: "Nonlinear Ocean Waves",
        category: "Fluid",
        description: "Directional Stokes/Gerstner ocean wave spectrum with gravity-capillary dispersion, orbital buoy advection, and impulse disturbances.",
        equation: "omega^2 = g*k + sigma*k^3",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "ocean",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self {
            width, height, time: 0.0, steps: 0,
            wave_height: 0.8, wavelength: 24.0, wind_speed: 8.0, spectrum_width: 0.45,
            gravity: 9.81, capillary: 0.074, time_scale: 1.0, resolution: 160.0,
            seed: (seed % 9999) as f32,
            comps: [Comp { k: 1.0, omega: 1.0, dir: 0.0, amp: 0.1, phase: 0.0 }; WAVES],
            buoys: Vec::new(), impulses: Vec::new(), field: Vec::new(),
        };
        s.rebuild();
        s
    }

    fn rebuild(&mut self) {
        let mut rng = self.seed.max(1.0);
        let mut next = || { rng = (rng * 16807.0) % 2147483647.0; rng / 2147483647.0 };
        let k0 = std::f32::consts::TAU / self.wavelength.max(0.5);
        let spread = self.spectrum_width.max(0.02);
        let wind_fac = 1.0 + (self.wind_speed / 30.0) * 0.8;
        let mut norm = 0.0f32;
        for i in 0..WAVES {
            let frac = i as f32 / (WAVES - 1) as f32;
            let k = k0 * (0.55 + 1.35 * frac + 0.25 * (next() - 0.5));
            let angle = (next() - 0.5) * spread * std::f32::consts::PI;
            let amp = 1.0 / (1.0 + 2.2 * frac);
            self.comps[i] = Comp { k, omega: dispersion_omega(k, self.gravity, self.capillary), dir: angle, amp, phase: next() * std::f32::consts::TAU };
            norm += amp;
        }
        let scale = self.wave_height * wind_fac / norm.max(1e-5);
        for c in &mut self.comps { c.amp *= scale; }
    }

    fn height_at(&self, x: f32, y: f32) -> f32 {
        let mut h = 0.0;
        let steep = (self.wave_height * self.comps[0].k).min(0.85);
        for c in &self.comps {
            let theta = c.k * (x * c.dir.cos() + y * c.dir.sin()) - c.omega * self.time + c.phase;
            h += c.amp * (theta.sin() + 0.5 * steep * theta.cos().powi(2) * theta.sin());
        }
        for &(ix, iy, t0, amp) in &self.impulses {
            let age = self.time - t0;
            if age > 0.0 && age < 6.0 {
                let r = ((x - ix).powi(2) + (y - iy).powi(2)).sqrt();
                let front = r - 3.0 * age;
                h += amp * (-0.25 * front * front).exp() * (front * 3.0).cos() * (1.0 - age / 6.0);
            }
        }
        h
    }

    fn energy(&self) -> f32 {
        let g = self.gravity;
        let mut e = 0.0;
        for c in &self.comps {
            e += 0.5 * g * c.amp * c.amp;
        }
        e
    }
}

impl Simulation for OceanWaveSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }
    fn reset(&mut self) {
        self.time = 0.0; self.steps = 0; self.impulses.clear();
        let mut rng = (self.seed.max(1.0) * 48271.0) % 2147483647.0;
        self.buoys.clear();
        for _ in 0..14 {
            rng = (rng * 16807.0) % 2147483647.0;
            let bx = (rng / 2147483647.0) * self.wavelength * 6.0;
            rng = (rng * 16807.0) % 2147483647.0;
            let by = (rng / 2147483647.0) * self.wavelength * 4.0;
            self.buoys.push((bx, by));
        }
        self.rebuild();
    }
    fn step(&mut self, dt: f32) {
        self.time += dt.clamp(0.0, 0.05) * self.time_scale;
        self.steps += 1;
        self.impulses.retain(|p| self.time - p.2 < 6.0);
        let lx = self.wavelength * 6.0;
        let ly = self.wavelength * 4.0;
        for b in &mut self.buoys {
            let mut vx = 0.0;
            let mut vy = 0.0;
            for c in &self.comps {
                let theta = c.k * (b.0 * c.dir.cos() + b.1 * c.dir.sin()) - c.omega * self.time + c.phase;
                let orb = c.omega * c.amp * theta.cos() * 0.35;
                vx += orb * c.dir.cos();
                vy += orb * c.dir.sin();
            }
            b.0 = (b.0 + vx * dt * self.time_scale).rem_euclid(lx);
            b.1 = (b.1 + vy * dt * self.time_scale).rem_euclid(ly);
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let v = value.as_f64().unwrap_or(0.0) as f32;
        match key {
            "wave_height" => self.wave_height = v.clamp(0.05, 4.0),
            "wavelength" => self.wavelength = v.clamp(4.0, 120.0),
            "wind_speed" => self.wind_speed = v.clamp(0.0, 30.0),
            "spectrum_width" => self.spectrum_width = v.clamp(0.05, 1.5),
            "gravity" => self.gravity = v.clamp(0.0, 20.0),
            "capillary" => self.capillary = v.clamp(0.0, 0.2),
            "time_scale" => self.time_scale = v.clamp(0.1, 3.0),
            "resolution" => self.resolution = v.clamp(32.0, 320.0),
            "seed" => self.seed = v.clamp(1.0, 9999.0),
            _ => return,
        }
        self.rebuild();
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        let f = match key {
            "wave_height" => self.wave_height, "wavelength" => self.wavelength,
            "wind_speed" => self.wind_speed, "spectrum_width" => self.spectrum_width,
            "gravity" => self.gravity, "capillary" => self.capillary,
            "time_scale" => self.time_scale, "resolution" => self.resolution,
            "seed" => self.seed, _ => return None,
        };
        Some(ParamValue::Float(f as f64))
    }
    fn apply_preset(&mut self, id: &str) {
        let (h, wl, ws, sw, g, cap) = match id {
            "swell" => (0.7, 48.0, 5.0, 0.25, 9.81, 0.074),
            "storm_sea" => (1.8, 22.0, 24.0, 0.9, 9.81, 0.074),
            "rogue_wave" => (2.6, 36.0, 14.0, 0.55, 9.81, 0.074),
            "capillary_ripples" => (0.15, 5.0, 2.0, 1.2, 9.81, 0.15),
            "ship_wake" => (0.9, 14.0, 10.0, 0.35, 9.81, 0.074),
            _ => return,
        };
        self.wave_height = h; self.wavelength = wl; self.wind_speed = ws;
        self.spectrum_width = sw; self.gravity = g; self.capillary = cap;
        self.impulses.clear();
        if id == "ship_wake" {
            self.impulses.push((self.wavelength * 1.5, self.wavelength * 2.0, self.time, 0.9));
        }
        self.rebuild();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind == PointerKind::Down || kind == PointerKind::Move {
            let wx = (x / self.width as f32) * self.wavelength * 6.0;
            let wy = (y / self.height as f32) * self.wavelength * 4.0;
            self.impulses.push((wx, wy, self.time, 1.4 * self.wave_height.max(0.3)));
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let h = self.wave_height;
        let k = std::f32::consts::TAU / self.wavelength.max(0.5);
        let steep = (h * k).min(9.99);
        let e = self.energy();
        let period = std::f32::consts::TAU / dispersion_omega(k, self.gravity, self.capillary).max(1e-4);
        vec![
            ("Wave Height".into(), format!("{h:.2} m")),
            ("Steepness".into(), format!("{steep:.2}")),
            ("Wave Energy".into(), format!("{e:.2} J/m^2")),
            ("Period".into(), format!("{period:.2} s")),
            ("Steps".into(), self.steps.to_string()),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Wave Energy".into(), self.energy() as f64)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let rw = (width as f32).min(self.resolution).max(16.0) as usize;
        let rh = (height as f32).min(self.resolution * height as f32 / width as f32).max(16.0) as usize;
        let n = rw * rh;
        if self.field.len() != n { self.field.resize(n, 0.0); }
        let lx = self.wavelength * 6.0;
        let ly = self.wavelength * 4.0;
        let mut hmin = f32::INFINITY;
        let mut hmax = f32::NEG_INFINITY;
        for j in 0..rh {
            let wy = (j as f32 / (rh - 1).max(1) as f32) * ly;
            for i in 0..rw {
                let wx = (i as f32 / (rw - 1).max(1) as f32) * lx;
                let h = self.height_at(wx, wy);
                self.field[j * rw + i] = h;
                hmin = hmin.min(h); hmax = hmax.max(h);
            }
        }
        let span = (hmax - hmin).max(1e-4);
        let mut tmp = vec![0f32; n];
        for j in 0..rh {
            for i in 0..rw {
                let idx = j * rw + i;
                let h = self.field[idx];
                let hl = self.field[j * rw + i.saturating_sub(1)];
                let hu = self.field[j.saturating_sub(1) * rw + i];
                let slope = ((h - hl).abs() + (h - hu).abs()) * 0.5;
                let foam = ((slope * 1.8 - 0.18) * 2.5).clamp(0.0, 1.0);
                let caustic = (0.5 + 0.5 * (h - hmin) / span).powf(1.4);
                tmp[idx] = (0.65 * caustic + 0.35 * foam).clamp(0.0, 1.0);
            }
        }
        for &(bx, by) in &self.buoys {
            let i = ((bx / lx) * rw as f32) as isize;
            let j = ((by / ly) * rh as f32) as isize;
            for dj in -1..=1 {
                for di in -1..=1 {
                    let ii = i + di; let jj = j + dj;
                    if ii >= 0 && jj >= 0 && (ii as usize) < rw && (jj as usize) < rh {
                        tmp[jj as usize * rw + ii as usize] = 1.0;
                    }
                }
            }
        }
        let mut full = vec![0f32; (width as usize) * (height as usize)];
        for y in 0..height as usize {
            let sy = (y as f32 / height as f32 * rh as f32) as usize % rh;
            for x in 0..width as usize {
                let sx = (x as f32 / width as f32 * rw as f32) as usize % rw;
                full[y * width as usize + x] = tmp[sy * rw + sx];
            }
        }
        write_field(&full, width as usize, height as usize, out, colormap, 0.0, 1.0);
        true
    }
    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_speed_matches_dispersion() {
        let g = 9.81; let cap = 0.074; let k = 0.4;
        let omega = dispersion_omega(k, g, cap);
        let cp = omega / k;
        let expected = ((g / k) + cap * k).sqrt();
        assert!((cp - expected).abs() < 1e-4);
        let mut s = OceanWaveSim::new(128, 128, 7);
        s.set_param("gravity", ParamValue::Float(g as f64));
        s.set_param("capillary", ParamValue::Float(cap as f64));
        s.set_param("wavelength", ParamValue::Float((std::f32::consts::TAU / k) as f64));
        s.rebuild();
        let c = s.comps[0];
        let cp_sim = c.omega / c.k;
        let expected_sim = (g / c.k + cap * c.k * c.k).sqrt();
        assert!((cp_sim - expected_sim).abs() < 1e-3);
    }

    #[test]
    fn higher_amplitude_increases_energy() {
        let mut lo = OceanWaveSim::new(128, 128, 11);
        lo.set_param("wave_height", ParamValue::Float(0.5));
        let mut hi = OceanWaveSim::new(128, 128, 11);
        hi.set_param("wave_height", ParamValue::Float(1.8));
        assert!(hi.energy() > lo.energy() * 2.0);
    }

    #[test]
    fn render_nonuniform_finite_and_presets_work() {
        let mut s = OceanWaveSim::new(96, 64, 3);
        s.reset();
        s.step(0.016);
        let mut buf = vec![0u8; 96 * 64 * 4];
        assert!(s.render_field(&mut buf, 96, 64, "ocean"));
        assert!(buf.chunks(4).all(|p| p[3] == 255));
        let first = buf[0];
        assert!(buf.chunks(4).any(|p| p[0] != first || p[1] != first));
        for id in ["swell", "storm_sea", "rogue_wave", "capillary_ripples", "ship_wake"] {
            s.apply_preset(id);
            s.step(0.016);
            assert!(s.render_field(&mut buf, 96, 64, "ocean"));
            assert!(s.energy().is_finite() && s.energy() > 0.0);
            assert_eq!(s.metrics().len(), 5);
        }
    }
}
