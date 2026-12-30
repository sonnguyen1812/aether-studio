use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("droplets_per_frame", "Droplets / Frame", 1.0, 256.0, 1.0, 96.0),
    ParamSpec::range("erosion_rate", "Erosion Rate", 0.05, 1.0, 0.01, 0.35),
    ParamSpec::range("deposition_rate", "Deposition Rate", 0.05, 1.0, 0.01, 0.25),
    ParamSpec::range("evaporation", "Evaporation", 0.001, 0.1, 0.001, 0.01),
    ParamSpec::range("inertia", "Inertia", 0.0, 0.99, 0.01, 0.05),
    ParamSpec::range("terrain_roughness", "Terrain Roughness", 0.0, 1.0, 0.01, 0.6),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset Terrain"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "alpine_peaks", name: "Alpine Peaks" },
    PresetSpec { id: "canyon_river", name: "Canyon River" },
    PresetSpec { id: "volcanic_island", name: "Volcanic Island" },
    PresetSpec { id: "sand_dunes", name: "Sand Dunes" },
    PresetSpec { id: "badlands", name: "Badlands" },
];

pub struct ErosionSim {
    width: u32, height: u32, seed: u64, rng: Rng,
    terrain: Vec<f32>, water: Vec<f32>,
    droplets_per_frame: usize, erosion_rate: f32, deposition_rate: f32, evaporation: f32, inertia: f32, terrain_roughness: f32,
    preset: &'static str, total_eroded: f64, sediment_in_transit: f64, droplets_spawned: u64, steps: u64,
    pointer_down: bool, pointer_pos: Option<(f32, f32)>,
}

fn hash2(x: i32, y: i32, seed: u64) -> f32 {
    let mut h = (x as u32 as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ (y as u32 as u64).wrapping_mul(0xbf58476d1ce4e5b9) ^ seed.wrapping_mul(0x94d049bb133111eb);
    h ^= h >> 30; h = h.wrapping_mul(0xbf58476d1ce4e5b9); h ^= h >> 27; h = h.wrapping_mul(0x94d049bb133111eb); h ^= h >> 31;
    (h & 0xffffff) as f32 / 16777215.0
}
fn value_noise(x: f32, y: f32, seed: u64) -> f32 {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (xf, yf) = (x - xi as f32, y - yi as f32);
    let (u, v) = (xf * xf * (3.0 - 2.0 * xf), yf * yf * (3.0 - 2.0 * yf));
    let (a, b, c, d) = (hash2(xi, yi, seed), hash2(xi + 1, yi, seed), hash2(xi, yi + 1, seed), hash2(xi + 1, yi + 1, seed));
    (a + (b - a) * u) * (1.0 - v) + (c + (d - c) * u) * v
}
fn fbm(x: f32, y: f32, seed: u64, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0f32, 0.5f32, 1.0f32, 0.0f32);
    for o in 0..octaves {
        sum += amp * value_noise(x * freq, y * freq, seed.wrapping_add(o as u64 * 7919));
        norm += amp; amp *= 0.5; freq *= 2.0;
    }
    sum / norm
}

impl ErosionSim {
    pub const META: SimMeta = SimMeta {
        id: "erosion", name: "Hydraulic Terrain Erosion", category: "Geophysics",
        description: "Procedural fractal heightmap eroded by thousands of water droplets that flow downhill, carve sediment, deposit it in valleys, and evaporate.",
        equation: "capacity = max(-Δh · v · w, c_min); erode = min((capacity − s)·k_e, −Δh)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let seed = if seed == 0 { 1337 } else { seed };
        let mut sim = Self {
            width: width.max(64), height: height.max(64), seed, rng: Rng::new(seed),
            terrain: Vec::new(), water: Vec::new(),
            droplets_per_frame: 96, erosion_rate: 0.35, deposition_rate: 0.25, evaporation: 0.01, inertia: 0.05, terrain_roughness: 0.6,
            preset: "alpine_peaks", total_eroded: 0.0, sediment_in_transit: 0.0, droplets_spawned: 0, steps: 0,
            pointer_down: false, pointer_pos: None,
        };
        sim.reset();
        sim
    }

    fn generate_terrain(&mut self) {
        let (w, h) = (self.width as usize, self.height as usize);
        self.terrain = vec![0.0; w * h];
        self.water = vec![0.0; w * h];
        let rough = 0.5 + self.terrain_roughness;
        let scale = 3.0 / w.min(h) as f32;
        for y in 0..h {
            for x in 0..w {
                let (nx, ny) = (x as f32 / w as f32, y as f32 / h as f32);
                let (fx, fy) = (x as f32 * scale * 1.6, y as f32 * scale * 1.6);
                let base = fbm(fx, fy, self.seed, 5);
                let mut v = match self.preset {
                    "canyon_river" => { let river = ((nx - 0.5 + (ny - 0.5) * 0.3).abs() * 7.0).min(1.0); (0.55 + 0.45 * base) * (0.25 + 0.75 * river) + (1.0 - ny) * 0.35 }
                    "volcanic_island" => {
                        let (dx, dy) = (nx - 0.5, ny - 0.5); let r = (dx * dx + dy * dy).sqrt() * 2.0;
                        let cone = (1.0 - r).max(0.0).powf(1.6); let crater = (-((r - 0.18) * 12.0).powi(2)).exp() * 0.3;
                        (cone * (0.75 + 0.5 * base) - crater * cone).max(0.0) * 1.15
                    }
                    "sand_dunes" => { let dune = (nx * 16.0 + (base * 3.0).sin() * 1.5 + ny * 6.0).sin() * 0.5 + 0.5; dune * 0.45 + base * 0.2 * rough }
                    "badlands" => { let plateau = (base * 5.0).floor() / 5.0; (base * 0.5 + plateau * 0.5) * 1.1 * rough + (1.0 - ny) * 0.15 }
                    _ => { let ridge = 1.0 - (fbm(fx * 1.4, fy * 1.4, self.seed ^ 0x55, 5) * 2.0 - 1.0).abs(); (ridge * ridge * 1.4 + base * 0.35 * rough) * (0.55 + 0.6 * rough) }
                };
                if !v.is_finite() { v = 0.0; }
                self.terrain[y * w + x] = v.clamp(0.0, 2.5);
            }
        }
    }

    fn bilinear_apply(&mut self, x: f32, y: f32, amount: f32, deposit: bool) {
        let w = self.width as usize;
        let (ix, iy) = (x as usize, y as usize);
        let (fx, fy) = (x - ix as f32, y - iy as f32);
        let idx = iy * w + ix;
        let cells = [(idx, (1.0 - fx) * (1.0 - fy)), (idx + 1, fx * (1.0 - fy)), (idx + w, (1.0 - fx) * fy), (idx + w + 1, fx * fy)];
        let total: f32 = cells.iter().map(|c| c.1).sum();
        if total <= 1e-6 { return; }
        for &(i, wt) in &cells {
            let delta = amount * wt / total;
            self.terrain[i] = if deposit { (self.terrain[i] + delta).clamp(0.0, 4.0) } else { (self.terrain[i] - delta).max(0.0) };
        }
    }

    fn simulate_droplet(&mut self, start_x: f32, start_y: f32) {
        let (w, h) = (self.width as usize, self.height as usize);
        if w < 2 || h < 2 { return; }
        let (mut px, mut py) = (start_x.clamp(0.0, (w - 2) as f32), start_y.clamp(0.0, (h - 2) as f32));
        let (mut dir_x, mut dir_y, mut speed, mut water, mut sediment) = (0.0f32, 0.0f32, 1.0f32, 1.0f32, 0.0f32);
        let (er, dr, inertia, evap) = (self.erosion_rate, self.deposition_rate, self.inertia, self.evaporation);
        for _ in 0..48 {
            let (ix, iy) = (px as usize, py as usize);
            let (cx, cy) = (px - ix as f32, py - iy as f32);
            let idx = iy * w + ix;
            let (h00, h10, h01, h11) = (self.terrain[idx], self.terrain[idx + 1], self.terrain[idx + w], self.terrain[idx + w + 1]);
            let gx = (h10 - h00) * (1.0 - cy) + (h11 - h01) * cy;
            let gy = (h01 - h00) * (1.0 - cx) + (h11 - h10) * cx;
            let old_h = h00 * (1.0 - cx) * (1.0 - cy) + h10 * cx * (1.0 - cy) + h01 * (1.0 - cx) * cy + h11 * cx * cy;
            dir_x = dir_x * inertia - gx * (1.0 - inertia);
            dir_y = dir_y * inertia - gy * (1.0 - inertia);
            let len = (dir_x * dir_x + dir_y * dir_y).sqrt();
            if len < 1e-8 { break; }
            dir_x /= len; dir_y /= len;
            let (npx, npy) = (px + dir_x, py + dir_y);
            if npx < 0.0 || npx >= (w - 1) as f32 || npy < 0.0 || npy >= (h - 1) as f32 { break; }
            let (nix, niy) = (npx as usize, npy as usize);
            let (nfx, nfy) = (npx - nix as f32, npy - niy as f32);
            let nidx = niy * w + nix;
            let new_h = self.terrain[nidx] * (1.0 - nfx) * (1.0 - nfy) + self.terrain[nidx + 1] * nfx * (1.0 - nfy)
                + self.terrain[nidx + w] * (1.0 - nfx) * nfy + self.terrain[nidx + w + 1] * nfx * nfy;
            let delta_h = new_h - old_h;
            let capacity = (-delta_h * speed * water * 4.0).max(0.001);
            if sediment > capacity || delta_h > 0.0 {
                let deposit = if delta_h > 0.0 { delta_h.min(sediment) } else { ((sediment - capacity) * dr).min(sediment) };
                if deposit > 0.0 { sediment -= deposit; self.sediment_in_transit -= deposit as f64; self.bilinear_apply(px, py, deposit, true); }
            } else {
                let erode = ((capacity - sediment) * er * 0.5).min(-delta_h);
                if erode > 0.0 { sediment += erode; self.total_eroded += erode as f64; self.sediment_in_transit += erode as f64; self.bilinear_apply(px, py, erode, false); }
            }
            speed = (speed * speed + (-delta_h) * 4.0).max(0.0).sqrt().min(8.0);
            water *= 1.0 - evap;
            px = npx; py = npy;
            self.water[nidx] = (self.water[nidx] + 0.35 * water).min(1.0);
            if water < 0.01 { break; }
        }
        if sediment > 0.0 { let dep = sediment * 0.5; self.bilinear_apply(px, py, dep, true); self.sediment_in_transit -= dep as f64; }
    }

    fn stats(&self) -> (f64, f64, f64) {
        let n = self.terrain.len().max(1) as f64;
        let (mut sum, mut sum2, mut max_v) = (0.0f64, 0.0f64, 0.0f64);
        for &v in &self.terrain { let vf = v as f64; sum += vf; sum2 += vf * vf; if vf > max_v { max_v = vf; } }
        let mean = sum / n;
        (mean, max_v, (sum2 / n - mean * mean).max(0.0))
    }
    #[allow(dead_code)]
    fn roughness(&self) -> f64 {
        let (w, h) = (self.width as usize, self.height as usize);
        let (mut acc, mut cnt) = (0.0f64, 0.0f64);
        for y in 0..h { for x in 0..w.saturating_sub(1) { let d = (self.terrain[y * w + x + 1] - self.terrain[y * w + x]) as f64; acc += d * d; cnt += 1.0; } }
        for y in 0..h.saturating_sub(1) { for x in 0..w { let d = (self.terrain[(y + 1) * w + x] - self.terrain[y * w + x]) as f64; acc += d * d; cnt += 1.0; } }
        if cnt > 0.0 { acc / cnt } else { 0.0 }
    }
}

impl Simulation for ErosionSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); self.reset(); }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed);
        self.generate_terrain();
        self.total_eroded = 0.0; self.sediment_in_transit = 0.0; self.droplets_spawned = 0; self.steps = 0;
        self.pointer_down = false; self.pointer_pos = None;
    }
    fn step(&mut self, _dt: f32) {
        self.steps += 1;
        for v in self.water.iter_mut() { *v *= 0.985; if *v < 0.002 { *v = 0.0; } }
        if self.pointer_down {
            if let Some((px, py)) = self.pointer_pos {
                for _ in 0..8 {
                    let (jx, jy) = ((self.rng.next_f32() - 0.5) * 8.0, (self.rng.next_f32() - 0.5) * 8.0);
                    self.simulate_droplet(px + jx, py + jy); self.droplets_spawned += 1;
                }
            }
        }
        let (w, h) = (self.width as f32, self.height as f32);
        for _ in 0..self.droplets_per_frame {
            let (sx, sy) = (self.rng.next_f32() * (w - 2.0), self.rng.next_f32() * (h - 2.0));
            self.simulate_droplet(sx, sy); self.droplets_spawned += 1;
        }
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "droplets_per_frame" => if let Some(v) = value.as_i64() { self.droplets_per_frame = v.clamp(1, 256) as usize; },
            "erosion_rate" => if let Some(v) = value.as_f64() { self.erosion_rate = v.clamp(0.05, 1.0) as f32; },
            "deposition_rate" => if let Some(v) = value.as_f64() { self.deposition_rate = v.clamp(0.05, 1.0) as f32; },
            "evaporation" => if let Some(v) = value.as_f64() { self.evaporation = v.clamp(0.001, 0.1) as f32; },
            "inertia" => if let Some(v) = value.as_f64() { self.inertia = v.clamp(0.0, 0.99) as f32; },
            "terrain_roughness" => if let Some(v) = value.as_f64() { self.terrain_roughness = v.clamp(0.0, 1.0) as f32; },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.clamp(1, 9999) as u64; self.reset(); },
            "reset" => self.reset(),
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "droplets_per_frame" => ParamValue::Int(self.droplets_per_frame as i64),
            "erosion_rate" => ParamValue::Float(self.erosion_rate as f64),
            "deposition_rate" => ParamValue::Float(self.deposition_rate as f64),
            "evaporation" => ParamValue::Float(self.evaporation as f64),
            "inertia" => ParamValue::Float(self.inertia as f64),
            "terrain_roughness" => ParamValue::Float(self.terrain_roughness as f64),
            "seed" => ParamValue::Int(self.seed as i64),
            "reset" => ParamValue::Bool(false),
            _ => return None,
        })
    }
    fn apply_preset(&mut self, preset_id: &str) {
        let (preset, drops, er, dr, evap, inertia, rough) = match preset_id {
            "canyon_river" => ("canyon_river", 128usize, 0.45f32, 0.2f32, 0.008f32, 0.02f32, 0.45f32),
            "volcanic_island" => ("volcanic_island", 104, 0.35, 0.3, 0.012, 0.08, 0.5),
            "sand_dunes" => ("sand_dunes", 48, 0.15, 0.5, 0.02, 0.25, 0.35),
            "badlands" => ("badlands", 128, 0.5, 0.15, 0.006, 0.01, 0.55),
            _ => ("alpine_peaks", 96, 0.35, 0.25, 0.01, 0.05, 0.6),
        };
        self.preset = preset; self.droplets_per_frame = drops; self.erosion_rate = er; self.deposition_rate = dr;
        self.evaporation = evap; self.inertia = inertia; self.terrain_roughness = rough;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        let (w, h) = (self.width as f32, self.height as f32);
        match kind {
            PointerKind::Down => if buttons & 1 != 0 {
                self.pointer_down = true;
                self.pointer_pos = Some((x.clamp(0.0, w - 2.0), y.clamp(0.0, h - 2.0)));
                for _ in 0..6 { let (px, py) = self.pointer_pos.unwrap(); self.simulate_droplet(px, py); self.droplets_spawned += 1; }
            },
            PointerKind::Move => if self.pointer_down && buttons & 1 != 0 {
                self.pointer_pos = Some((x.clamp(0.0, w - 2.0), y.clamp(0.0, h - 2.0)));
                for _ in 0..3 { let (px, py) = self.pointer_pos.unwrap(); self.simulate_droplet(px, py); self.droplets_spawned += 1; }
            },
            PointerKind::Up => { self.pointer_down = false; self.pointer_pos = None; }
            PointerKind::Wheel => {
                let delta: i64 = if buttons == 0 { 8 } else { -8 };
                self.droplets_per_frame = (self.droplets_per_frame as i64 + delta).clamp(1, 256) as usize;
            }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        let (mean, max_v, var) = self.stats();
        vec![
            ("Total Eroded".into(), format!("{:.2}", self.total_eroded)), ("Sediment in Transit".into(), format!("{:.2}", self.sediment_in_transit.max(0.0))),
            ("Mean Height".into(), format!("{:.3}", mean)), ("Max Height".into(), format!("{:.3}", max_v)),
            ("Roughness Variance".into(), format!("{:.5}", var)), ("Droplets".into(), format!("{}", self.droplets_spawned)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Total Eroded".into(), self.total_eroded)) }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (w, h) = (self.width as usize, self.height as usize);
        let n = w * h;
        if n == 0 || out.len() < n * 4 || width as usize != w || height as usize != h { return false; }
        let (min_h, max_h) = self.terrain.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &v| (lo.min(v), hi.max(v)));
        let (lo, hi) = if max_h > min_h { (min_h, max_h) } else { (min_h - 1.0, min_h + 1.0) };
        write_field(&self.terrain, w, h, out, colormap, lo, hi);
        let scale = 8.0 / (hi - lo).max(1e-3);
        for y in 0..h { for x in 0..w {
            let idx = y * w + x;
            let (xl, xr, yu, yd) = (x.saturating_sub(1), (x + 1).min(w - 1), y.saturating_sub(1), (y + 1).min(h - 1));
            let dzdx = (self.terrain[y * w + xr] - self.terrain[y * w + xl]) * 0.5 * scale;
            let dzdy = (self.terrain[yd * w + x] - self.terrain[yu * w + x]) * 0.5 * scale;
            let shade = (0.8 - 0.28 * dzdx + 0.38 * dzdy).clamp(0.35, 1.25);
            let o = idx * 4;
            let (mut r, mut g, mut b) = (out[o] as f32 * shade, out[o + 1] as f32 * shade, out[o + 2] as f32 * shade);
            let wet = self.water[idx].clamp(0.0, 1.0);
            if wet > 0.01 { let a = (wet * 0.8).min(0.85); r = r * (1.0 - a) + 40.0 * a; g = g * (1.0 - a) + 140.0 * a; b = b * (1.0 - a) + 230.0 * a; }
            out[o] = r.clamp(0.0, 255.0) as u8; out[o + 1] = g.clamp(0.0, 255.0) as u8; out[o + 2] = b.clamp(0.0, 255.0) as u8; out[o + 3] = 255;
        }}
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn erosion_changes_heightmap_lowers_peaks_and_roughens() {
        let mut sim = ErosionSim::new(64, 64, 42);
        sim.apply_preset("alpine_peaks");
        sim.set_param("droplets_per_frame", ParamValue::Int(192));
        sim.set_param("erosion_rate", ParamValue::Float(0.7));
        sim.set_param("deposition_rate", ParamValue::Float(0.08));
        let (_, max_before, _) = sim.stats();
        let rough_before = sim.roughness();
        for _ in 0..80 { sim.step(1.0 / 60.0); }
        let (_, max_after, _) = sim.stats();
        assert!(sim.total_eroded > 0.0, "droplets should erode terrain");
        assert!(max_after < max_before, "peaks should be lowered ({max_after} vs {max_before})");
        assert!((sim.roughness() - rough_before).abs() > 1e-6, "erosion should change roughness");
    }
    #[test]
    fn heights_finite_bounded_and_presets_work() {
        for preset in ["alpine_peaks", "canyon_river", "volcanic_island", "sand_dunes", "badlands"] {
            let mut sim = ErosionSim::new(64, 64, 1337);
            sim.apply_preset(preset);
            for _ in 0..8 { sim.step(1.0 / 60.0); }
            assert!(sim.terrain.iter().all(|h| h.is_finite() && *h >= 0.0 && *h <= 4.0), "{preset} bounds");
            let pm = sim.primary_metric().expect("primary metric");
            assert!(!sim.metrics().is_empty() && pm.1.is_finite() && pm.1 >= 0.0);
        }
    }
    #[test]
    fn render_non_uniform_and_pointer_works() {
        let mut sim = ErosionSim::new(64, 64, 7);
        sim.apply_preset("alpine_peaks");
        for _ in 0..10 { sim.step(1.0 / 60.0); }
        let mut buf = vec![0u8; 64 * 64 * 4];
        assert!(sim.render_field(&mut buf, 64, 64, "copper") && buf.chunks_exact(4).all(|px| px[3] == 255));
        let distinct: HashSet<_> = buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
        assert!(distinct.len() >= 3, "got {} colors", distinct.len());
        let before = sim.droplets_spawned;
        sim.pointer(PointerKind::Down, 30.0, 30.0, 1);
        sim.pointer(PointerKind::Move, 32.0, 31.0, 1);
        sim.pointer(PointerKind::Up, 32.0, 31.0, 0);
        assert!(sim.droplets_spawned > before && !sim.pointer_down);
        let rate0 = sim.droplets_per_frame;
        sim.pointer(PointerKind::Wheel, 0.0, 0.0, 0);
        assert!(sim.droplets_per_frame > rate0);
        sim.set_param("reset", ParamValue::Bool(true));
        assert_eq!(sim.steps, 0);
    }
}
