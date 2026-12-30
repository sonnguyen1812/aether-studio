use crate::engine::colormaps::write_field_rgba;
use crate::engine::{ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("mass", "Mass (Rs)", 0.3, 2.5, 0.05, 1.0),
    ParamSpec::range("disk_intensity", "Disk Intensity", 0.0, 2.0, 0.05, 0.9),
    ParamSpec::range("disk_tilt", "Disk Tilt", 0.0, 1.0, 0.02, 0.55),
    ParamSpec::range("starfield_density", "Starfield Density", 0.0, 1.0, 0.02, 0.6),
    ParamSpec::range("camera_zoom", "Camera Zoom", 0.5, 2.5, 0.05, 1.0),
    ParamSpec::range("color_shift", "Doppler Shift", 0.0, 1.0, 0.02, 0.35),
    ParamSpec::toggle("photon_ring", "Photon Ring", true),
    ParamSpec::range("seed", "Seed", 1.0, 999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "starfield_lens", name: "Starfield Lens" },
    PresetSpec { id: "einstein_ring", name: "Einstein Ring" },
    PresetSpec { id: "accretion_disk", name: "Accretion Disk" },
    PresetSpec { id: "binary_blackhole", name: "Binary Black Hole" },
    PresetSpec { id: "extreme_shadow", name: "Extreme Shadow" },
];

fn hash2(x: i32, y: i32, seed: u64) -> f64 {
    let mut h = (x as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u32 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ seed.wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    (h >> 11) as f64 / ((1u64 << 53) as f64)
}

fn stars_at(sx: f64, sy: f64, density: f64, seed: u64) -> f64 {
    let mut sum = 0.0;
    for &(cell, prob, size) in &[
        (0.10, 0.22 + 0.7 * density, 0.024),
        (0.048, 0.10 + 0.55 * density, 0.012),
    ] {
        let cx = (sx / cell).floor() as i32;
        let cy = (sy / cell).floor() as i32;
        if hash2(cx, cy, seed) < prob {
            let ox = hash2(cx, cy, seed + 17) * cell;
            let oy = hash2(cx, cy, seed + 31) * cell;
            let px = cx as f64 * cell + ox;
            let py = cy as f64 * cell + oy;
            let d = (sx - px).hypot(sy - py);
            if d < size {
                let core = 1.0 - d / size;
                sum += core * core * (0.35 + 0.9 * hash2(cx, cy, seed + 53));
            }
        }
    }
    sum * (0.35 + 0.85 * density)
}

pub struct BlackHoleSim {
    width: u32, height: u32,
    mass: f64, disk_intensity: f64, disk_tilt: f64, starfield_density: f64,
    camera_zoom: f64, color_shift: f64, photon_ring: bool, seed: i64, binary: bool,
    pan_x: f64, pan_y: f64, dragging: bool, last_x: f32, last_y: f32,
    field: Vec<f32>, rgba: Vec<u8>,
    deflection: f64, shadow_radius: f64, disk_flux: f64, steps: usize,
}

impl BlackHoleSim {
    pub const META: SimMeta = SimMeta {
        id: "blackhole",
        name: "Gravitational Lensing",
        category: "Gravity",
        description: "Per-pixel Schwarzschild ray bending: shadow, photon ring, Einstein ring, starfield lensing and Doppler-beamed accretion disk.",
        equation: "alpha = 4GM/(c^2 b),  b_crit = (3*sqrt(3)/2) Rs,  theta_E = sqrt(4 Rs / D)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, _seed: u64) -> Self {
        Self {
            width: width.max(64), height: height.max(64),
            mass: 1.0, disk_intensity: 0.9, disk_tilt: 0.55, starfield_density: 0.6,
            camera_zoom: 1.0, color_shift: 0.35, photon_ring: true, seed: 42, binary: false,
            pan_x: 0.0, pan_y: 0.0, dragging: false, last_x: 0.0, last_y: 0.0,
            field: Vec::new(), rgba: Vec::new(),
            deflection: 0.0, shadow_radius: 0.0, disk_flux: 0.0, steps: 24,
        }
    }

    fn apply_defaults(&mut self) {
        self.mass = 1.0; self.disk_intensity = 0.9; self.disk_tilt = 0.55;
        self.starfield_density = 0.6; self.camera_zoom = 1.0; self.color_shift = 0.35;
        self.photon_ring = true; self.seed = 42; self.binary = false;
        self.pan_x = 0.0; self.pan_y = 0.0; self.dragging = false;
    }
}

impl Simulation for BlackHoleSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64); self.height = height.max(64);
    }
    fn reset(&mut self) { self.apply_defaults(); }
    fn step(&mut self, _dt: f32) {}

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "mass" => if let Some(v) = value.as_f64() { self.mass = v.clamp(0.3, 2.5); },
            "disk_intensity" => if let Some(v) = value.as_f64() { self.disk_intensity = v.clamp(0.0, 2.0); },
            "disk_tilt" => if let Some(v) = value.as_f64() { self.disk_tilt = v.clamp(0.0, 1.0); },
            "starfield_density" => if let Some(v) = value.as_f64() { self.starfield_density = v.clamp(0.0, 1.0); },
            "camera_zoom" => if let Some(v) = value.as_f64() { self.camera_zoom = v.clamp(0.5, 2.5); },
            "color_shift" => if let Some(v) = value.as_f64() { self.color_shift = v.clamp(0.0, 1.0); },
            "photon_ring" => if let Some(v) = value.as_bool() { self.photon_ring = v; },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.clamp(1, 999); },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "mass" => ParamValue::Float(self.mass),
            "disk_intensity" => ParamValue::Float(self.disk_intensity),
            "disk_tilt" => ParamValue::Float(self.disk_tilt),
            "starfield_density" => ParamValue::Float(self.starfield_density),
            "camera_zoom" => ParamValue::Float(self.camera_zoom),
            "color_shift" => ParamValue::Float(self.color_shift),
            "photon_ring" => ParamValue::Bool(self.photon_ring),
            "seed" => ParamValue::Int(self.seed),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, id: &str) {
        self.apply_defaults();
        match id {
            "einstein_ring" => {
                self.mass = 1.6; self.disk_intensity = 0.0; self.starfield_density = 0.85;
                self.camera_zoom = 0.9; self.photon_ring = true;
            }
            "accretion_disk" => {
                self.mass = 1.1; self.disk_intensity = 1.5; self.disk_tilt = 0.35;
                self.starfield_density = 0.35; self.color_shift = 0.45;
            }
            "binary_blackhole" => {
                self.mass = 0.85; self.disk_intensity = 0.9; self.disk_tilt = 0.6;
                self.starfield_density = 0.65; self.binary = true;
            }
            "extreme_shadow" => {
                self.mass = 2.2; self.disk_intensity = 0.7; self.disk_tilt = 0.25;
                self.starfield_density = 0.5; self.camera_zoom = 1.35;
                self.photon_ring = true; self.color_shift = 0.8;
            }
            _ => { self.starfield_density = 0.7; self.disk_intensity = 0.35; }
        }
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.last_x = x; self.last_y = y; }
            PointerKind::Move if self.dragging => {
                let unit = self.width.min(self.height).max(1) as f64;
                let dx = (x - self.last_x) as f64;
                let dy = (y - self.last_y) as f64;
                self.pan_x -= dx * 2.0 / unit / self.camera_zoom;
                self.pan_y -= dy * 2.0 / self.height.max(1) as f64 / self.camera_zoom;
                self.last_x = x; self.last_y = y;
            }
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => {
                let delta = if y.abs() > 1e-4 { y } else { x };
                let f = (1.0 + (delta as f64).clamp(-60.0, 60.0) * 0.002).clamp(0.8, 1.25);
                self.camera_zoom = (self.camera_zoom * f).clamp(0.5, 2.5);
            }
            _ => {}
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        vec![
            ("Lensing Deflection".into(), format!("{:.1}°", self.deflection.to_degrees())),
            ("Shadow Radius".into(), format!("{:.1} px", self.shadow_radius)),
            ("Disk Flux".into(), format!("{:.3}", self.disk_flux)),
            ("Photon Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Lensing Deflection".into(), self.deflection.to_degrees()))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let max_w = 220usize;
        let scale = if width as usize > max_w { max_w as f32 / width as f32 } else { 1.0 };
        let rw = ((width as f32 * scale).round() as usize).clamp(1, max_w);
        let rh = ((height as f32 * scale).round() as usize).clamp(1, 400);
        let n = rw * rh;
        if self.field.len() != n { self.field.resize(n, 0.0); }
        if self.rgba.len() != n * 4 { self.rgba.resize(n * 4, 0); }
        if out.len() < (width as usize) * (height as usize) * 4 { return false; }

        let (mass, disk_int, tilt, star_d, zoom, cshift) =
            (self.mass, self.disk_intensity, self.disk_tilt, self.starfield_density, self.camera_zoom, self.color_shift);
        let (photon_ring, binary, pan_x, pan_y) = (self.photon_ring, self.binary, self.pan_x, self.pan_y);
        let seed = self.seed.max(1) as u64;
        let aspect = width as f64 / height as f64;
        let rs = 0.14 * mass;
        let b_crit = 2.598_076 * rs;
        let r_ein = 2.0 * rs.sqrt();
        let ty = (1.0 - 0.82 * tilt).max(0.08);
        let inner = 2.6 * rs;
        let outer = inner + 0.85;
        let mut flux = 0.0;
        let mut steps_used = 0usize;

        for py in 0..rh {
            for px in 0..rw {
                let wx = ((px as f64 + 0.5) / rw as f64 * 2.0 - 1.0) * aspect / zoom + pan_x;
                let wy = ((py as f64 + 0.5) / rh as f64 * 2.0 - 1.0) / zoom + pan_y;
                let d1 = wx.hypot(wy);
                let mut blocked = d1 < b_crit;
                let mut d2 = f64::INFINITY;
                let rs2 = rs * 0.75;
                let bc2 = 2.598_076 * rs2;
                if binary {
                    d2 = (wx - 0.62).hypot(wy - 0.12);
                    if d2 < bc2 { blocked = true; }
                }
                let mut val = 0.0;
                if !blocked {
                    let mut alpha = 4.0 * rs / d1.max(1e-6);
                    if binary { alpha += 4.0 * rs2 / d2.max(1e-6); }
                    let r_ein2 = 2.0 * rs2.sqrt();
                    let r1 = (d1 - r_ein * r_ein / d1).abs();
                    let (r_src, theta) = if binary && d2 < d1 {
                        ((d2 - r_ein2 * r_ein2 / d2).abs(), (wy - 0.12).atan2(wx - 0.62))
                    } else {
                        (r1, wy.atan2(wx))
                    };
                    let theta_src = theta + alpha;
                    let stars = stars_at(r_src * theta_src.cos(), r_src * theta_src.sin(), star_d, seed);
                    steps_used += 1;

                    let mut disk = 0.0;
                    if disk_int > 0.001 {
                        let rho = wx.hypot(wy / ty);
                        if rho > inner && rho < outer {
                            let t = (rho - inner) / (outer - inner);
                            let prof = (1.0 - t).powf(1.4) * (t / 0.06).min(1.0);
                            let phi = wx / rho;
                            let asym = (1.0 + 0.36 * phi).max(0.12).powf(2.6);
                            let shift = (1.0 + (0.5 - cshift) * 0.8 * phi).max(0.2);
                            disk += prof * asym * shift * disk_int * 1.35;
                        }
                        let g = (rho - inner) / (0.08 * rs + 0.02);
                        disk += 0.15 * disk_int * (-g * g).exp();
                    }
                    flux += disk;

                    let mut ring = 0.0;
                    if photon_ring {
                        let w = 0.035 * rs + 0.012;
                        let g = (d1 - b_crit * 1.05) / w;
                        ring += 0.85 * (-g * g).exp();
                        let g2 = (d1 - b_crit * 1.16) / (w * 0.8);
                        ring += 0.28 * (-g2 * g2).exp();
                    }
                    let ge = (d1 - r_ein) / (0.05 * rs + 0.02);
                    let ein = 0.32 * (-ge * ge).exp();
                    val = (stars + disk + ring + ein).clamp(0.0, 1.8);
                }
                self.field[py * rw + px] = val as f32;
            }
        }

        write_field_rgba(&self.field, rw, rh, &mut self.rgba, colormap, 0.0, 1.8);

        let (w, h) = (width as usize, height as usize);
        for y in 0..h {
            let sy = (y * rh / h).min(rh - 1);
            for x in 0..w {
                let sx = (x * rw / w).min(rw - 1);
                let si = (sy * rw + sx) * 4;
                let di = (y * w + x) * 4;
                out[di..di + 4].copy_from_slice(&self.rgba[si..si + 4]);
            }
        }

        self.deflection = 4.0 * rs;
        self.shadow_radius = b_crit * zoom * (rh as f64 * 0.5);
        self.disk_flux = flux / n as f64 * 100.0;
        self.steps = 24 + steps_used.min(1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(sim: &mut BlackHoleSim, w: u32, h: u32, cmap: &str) -> Vec<u8> {
        let mut buf = vec![0u8; (w * h * 4) as usize];
        assert!(sim.render_field(&mut buf, w, h, cmap));
        buf
    }

    #[test]
    fn shadow_center_is_dark() {
        let mut sim = BlackHoleSim::new(120, 120, 1);
        sim.apply_preset("starfield_lens");
        let buf = render(&mut sim, 120, 120, "copper");
        let i = ((60 * 120 + 60) * 4) as usize;
        assert!(buf[i].max(buf[i + 1]).max(buf[i + 2]) <= 32, "shadow center must be dark");
    }

    #[test]
    fn deflection_and_shadow_increase_with_mass() {
        let mut a = BlackHoleSim::new(100, 100, 1);
        let mut b = BlackHoleSim::new(100, 100, 1);
        a.set_param("mass", ParamValue::Float(0.6));
        b.set_param("mass", ParamValue::Float(1.8));
        render(&mut a, 100, 100, "copper");
        render(&mut b, 100, 100, "cyanotype");
        assert!(b.deflection > a.deflection);
        assert!(b.shadow_radius > a.shadow_radius);
    }

    #[test]
    fn render_non_uniform_and_finite() {
        for preset in ["starfield_lens", "einstein_ring", "accretion_disk", "binary_blackhole", "extreme_shadow"] {
            let mut sim = BlackHoleSim::new(160, 120, 7);
            sim.apply_preset(preset);
            let buf = render(&mut sim, 160, 120, "copper");
            let mut min_l = u8::MAX;
            let mut max_l = 0u8;
            for px in buf.chunks_exact(4) {
                let l = px[0].max(px[1]).max(px[2]);
                min_l = min_l.min(l);
                max_l = max_l.max(l);
            }
            assert!(max_l > min_l + 15, "preset {preset} render must be non-uniform");
            assert!(sim.field.iter().all(|v| v.is_finite()));
            assert!(!sim.metrics().is_empty());
        }
    }
}
