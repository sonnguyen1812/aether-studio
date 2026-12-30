use crate::engine::{ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

const GW: usize = 140;
const GH: usize = 100;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range_unit("wind_dir", "Wind Direction", 0.0, 360.0, 1.0, 45.0, "deg"),
    ParamSpec::range_unit("wind_speed", "Wind Speed", 0.0, 30.0, 0.5, 8.0, "m/s"),
    ParamSpec::range_unit("moisture", "Moisture", 0.0, 1.0, 0.01, 0.25, ""),
    ParamSpec::range_unit("fuel_density", "Fuel Density", 0.05, 0.95, 0.01, 0.65, ""),
    ParamSpec::range_unit("slope_effect", "Slope Effect", 0.0, 2.0, 0.05, 1.0, ""),
    ParamSpec::range_unit("ignition_rate", "Ignition Rate", 0.0, 1.0, 0.01, 0.05, ""),
    ParamSpec::range_unit("time_scale", "Time Scale", 0.25, 8.0, 0.25, 1.5, "x"),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("reset", "Reset"),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "forest_fire", name: "Forest Fire" },
    PresetSpec { id: "wind_driven", name: "Wind-Driven" },
    PresetSpec { id: "firebreak", name: "Firebreak Containment" },
    PresetSpec { id: "crown_fire", name: "Crown Fire" },
    PresetSpec { id: "island_volcano", name: "Island Volcano" },
];

// States: 0 = unburned fuel, 1 = burning, 2 = ember, 3 = ash, 4 = water/firebreak
pub struct WildfireSim {
    width: u32, height: u32, grid: Vec<u8>, next: Vec<u8>, heightmap: Vec<f32>, heat: Vec<f32>,
    wind_dir: f64, wind_speed: f64, moisture: f64, fuel_density: f64, slope_effect: f64,
    ignition_rate: f64, time_scale: f64, seed: u64, rng: u64, steps: u64, acc: f64,
    dragging: bool, paint_water: bool,
}

impl WildfireSim {
    pub const META: SimMeta = SimMeta {
        id: "wildfire", name: "Wildfire Spread CA", category: "Complex Systems",
        description: "Cellular-automaton wildfire on a noisy terrain heightmap: fuel, fire, wind-blown embers, ash and water firebreaks. Pointer ignites (left) or paints firebreaks (right).",
        equation: "P(burn) = p0 * fuel * (1 - moisture) * (1 + w·u) * exp(k * dh)",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64),
            grid: vec![0; GW * GH], next: vec![0; GW * GH], heightmap: vec![0.0; GW * GH], heat: vec![0.0; GW * GH],
            wind_dir: 45.0, wind_speed: 8.0, moisture: 0.25, fuel_density: 0.65, slope_effect: 1.0,
            ignition_rate: 0.05, time_scale: 1.5, seed: seed.max(1), rng: 1, steps: 0, acc: 0.0,
            dragging: false, paint_water: false,
        };
        sim.reset(); sim
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng; x ^= x >> 12; x ^= x << 25; x ^= x >> 27;
        self.rng = x; x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn rand_f64(&mut self) -> f64 { (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64) }

    fn build_heightmap(&mut self) {
        let mut phases = [0.0f64; 6];
        for p in &mut phases { *p = self.rand_f64() * std::f64::consts::TAU; }
        for y in 0..GH { for x in 0..GW {
            let (u, v) = (x as f64 / GW as f64, y as f64 / GH as f64);
            let (mut h, mut amp, mut freq, mut norm) = (0.0, 1.0, 2.0, 0.0);
            for (k, &ph) in phases.iter().enumerate() {
                h += amp * ((u * freq + v * freq * 0.6) * std::f64::consts::TAU + ph + k as f64).sin();
                norm += amp; amp *= 0.55; freq *= 1.9;
            }
            self.heightmap[y * GW + x] = (h / norm) as f32;
        }}
    }

    fn ignite_cell(&mut self, gx: usize, gy: usize) {
        if gx < GW && gy < GH {
            let i = gy * GW + gx;
            if self.grid[i] == 0 { self.grid[i] = 1; self.heat[i] = 0.9; }
        }
    }

    fn step_once(&mut self) {
        self.next.copy_from_slice(&self.grid);
        let wd = self.wind_dir.to_radians();
        let (wdx, wdy) = (wd.cos(), wd.sin());
        let wstr = (self.wind_speed / 30.0).clamp(0.0, 1.0) * 1.6;
        let dry = (1.0 - self.moisture * 0.9).max(0.05);
        let base = 0.18 * dry * (0.35 + 0.9 * self.fuel_density);
        let slope_k = self.slope_effect * 4.0;
        let mut sparks: Vec<(usize, usize)> = Vec::new();
        for y in 0..GH { for x in 0..GW {
            let i = y * GW + x;
            match self.grid[i] {
                1 => {
                    self.heat[i] = (self.heat[i] - 0.085).max(0.0);
                    if self.heat[i] <= 0.0 { self.next[i] = 3; }
                    else if self.wind_speed > 2.0 && self.rand_f64() < 0.012 * wstr { sparks.push((x, y)); }
                }
                2 => {
                    self.heat[i] -= 0.3;
                    if self.heat[i] <= 0.0 { self.next[i] = 3; }
                }
                0 => {
                    let mut p_burn = 0.0f64;
                    for dy in -1i32..=1 { for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 { continue; }
                        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= GW as i32 || ny >= GH as i32 { continue; }
                        let ni = ny as usize * GW + nx as usize;
                        let s = self.grid[ni];
                        if s != 1 && s != 2 { continue; }
                        let dist = ((dx * dx + dy * dy) as f64).sqrt();
                        let align = (1.0 + wstr * (dx as f64 / dist * wdx + dy as f64 / dist * wdy)).max(0.05);
                        let slope = (1.0 + slope_k * (self.heightmap[i] - self.heightmap[ni]) as f64).clamp(0.2, 4.0);
                        let src = if s == 2 { 0.6 } else { 0.5 + 0.5 * self.heat[ni] as f64 };
                        p_burn += base * align * slope * src / dist;
                    }}
                    if p_burn > 0.0 && self.rand_f64() < p_burn.min(0.95) {
                        self.next[i] = 1;
                        self.heat[i] = 0.75 + 0.25 * self.fuel_density as f32;
                    } else if self.ignition_rate > 0.0 && self.rand_f64() < self.ignition_rate * 0.0004 {
                        self.next[i] = 1;
                        self.heat[i] = 0.8;
                    }
                }
                _ => {}
            }
        }}
        for (x, y) in sparks {
            let jump = 2.0 + self.rand_f64() * 5.0;
            let (ex, ey) = (x as f64 + wdx * jump, y as f64 + wdy * jump);
            if ex >= 0.0 && ey >= 0.0 && ex < (GW - 1) as f64 && ey < (GH - 1) as f64 {
                let ei = (ey as usize) * GW + ex as usize;
                if self.grid[ei] == 0 && self.next[ei] == 0 { self.next[ei] = 2; self.heat[ei] = 0.6; }
            }
        }
        std::mem::swap(&mut self.grid, &mut self.next);
        self.steps += 1;
    }

    fn paint(&mut self, x: f32, y: f32) {
        if self.width == 0 || self.height == 0 { return; }
        let gx = ((x / self.width as f32).clamp(0.0, 0.9999) * GW as f32) as i32;
        let gy = ((y / self.height as f32).clamp(0.0, 0.9999) * GH as f32) as i32;
        for dy in -3i32..=3 { for dx in -3i32..=3 {
            if dx * dx + dy * dy > 9 { continue; }
            let (px, py) = (gx + dx, gy + dy);
            if px < 0 || py < 0 || px >= GW as i32 || py >= GH as i32 { continue; }
            let i = py as usize * GW + px as usize;
            if self.paint_water { self.grid[i] = 4; self.heat[i] = 0.0; }
            else if self.grid[i] == 0 || self.grid[i] == 3 { self.grid[i] = 1; self.heat[i] = 0.9; }
        }}
    }

    fn counts(&self) -> (usize, usize, usize, f32) {
        let (mut burning, mut burned, mut perim, mut peak) = (0usize, 0usize, 0usize, 0.0f32);
        for y in 0..GH { for x in 0..GW {
            let i = y * GW + x;
            let s = self.grid[i];
            if s == 1 {
                burning += 1;
                peak = peak.max(self.heat[i]);
                let mut adj = 0;
                for (dx, dy) in [(-1i32, 0), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                    if nx >= 0 && ny >= 0 && nx < GW as i32 && ny < GH as i32 && self.grid[ny as usize * GW + nx as usize] == 1 { adj += 1; }
                }
                if adj < 4 { perim += 1; }
            }
            if s == 1 || s == 2 || s == 3 { burned += 1; }
        }}
        (burning, burned, perim, peak)
    }
}

impl Simulation for WildfireSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(64); self.height = height.max(64); }

    fn reset(&mut self) {
        self.rng = (self.seed.max(1) ^ 0x9E37_79B9_7F4A_7C15).max(1);
        self.steps = 0; self.acc = 0.0; self.heat.fill(0.0);
        self.build_heightmap();
        for i in 0..GW * GH { self.grid[i] = if self.rand_f64() < self.fuel_density { 0 } else { 4 }; }
        let (cx, cy) = (GW / 2, GH / 2);
        for dy in -2i32..=2 { for dx in -2i32..=2 {
            let (x, y) = ((cx as i32 + dx) as usize, (cy as i32 + dy) as usize);
            if x < GW && y < GH && dx * dx + dy * dy <= 4 { self.grid[y * GW + x] = 0; }
        }}
        self.ignite_cell(cx, cy);
    }

    fn step(&mut self, dt: f32) {
        if self.grid.is_empty() { return; }
        let dt = if dt.is_finite() && dt > 0.0 { dt.clamp(0.0, 0.1) as f64 } else { 1.0 / 60.0 };
        self.acc += self.time_scale * dt;
        let steps = (self.acc.floor() as usize).min(8);
        self.acc -= steps as f64;
        for _ in 0..steps { self.step_once(); }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().filter(|v| v.is_finite());
        match key {
            "wind_dir" => if let Some(v) = f { self.wind_dir = v.rem_euclid(360.0); },
            "wind_speed" => if let Some(v) = f { self.wind_speed = v.clamp(0.0, 30.0); },
            "moisture" => if let Some(v) = f { self.moisture = v.clamp(0.0, 1.0); },
            "fuel_density" => if let Some(v) = f { self.fuel_density = v.clamp(0.05, 0.95); },
            "slope_effect" => if let Some(v) = f { self.slope_effect = v.clamp(0.0, 2.0); },
            "ignition_rate" => if let Some(v) = f { self.ignition_rate = v.clamp(0.0, 1.0); },
            "time_scale" => if let Some(v) = f { self.time_scale = v.clamp(0.25, 8.0); },
            "seed" => if let Some(v) = value.as_i64() { self.seed = v.max(1) as u64; },
            "reset" => self.reset(),
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "wind_dir" => ParamValue::Float(self.wind_dir),
            "wind_speed" => ParamValue::Float(self.wind_speed),
            "moisture" => ParamValue::Float(self.moisture),
            "fuel_density" => ParamValue::Float(self.fuel_density),
            "slope_effect" => ParamValue::Float(self.slope_effect),
            "ignition_rate" => ParamValue::Float(self.ignition_rate),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        match preset_id {
            "forest_fire" => { self.wind_dir = 45.0; self.wind_speed = 8.0; self.moisture = 0.25; self.fuel_density = 0.65; self.slope_effect = 1.0; self.ignition_rate = 0.05; self.reset(); }
            "wind_driven" => { self.wind_dir = 20.0; self.wind_speed = 24.0; self.moisture = 0.15; self.fuel_density = 0.75; self.slope_effect = 1.0; self.reset(); self.ignite_cell(12, GH / 2); }
            "firebreak" => { self.wind_dir = 0.0; self.wind_speed = 12.0; self.moisture = 0.2; self.fuel_density = 0.8; self.reset(); for y in 0..GH { for x in (GW / 2 - 2)..=(GW / 2 + 2) { self.grid[y * GW + x] = 4; } } self.ignite_cell(GW / 4, GH / 2); }
            "crown_fire" => { self.wind_dir = 60.0; self.wind_speed = 26.0; self.moisture = 0.08; self.fuel_density = 0.92; self.slope_effect = 1.6; self.ignition_rate = 0.15; self.reset(); }
            "island_volcano" => { self.wind_dir = 180.0; self.wind_speed = 10.0; self.moisture = 0.2; self.fuel_density = 0.9; self.reset();
                for y in 0..GH { for x in 0..GW {
                    let (u, v) = ((x as f64 - GW as f64 * 0.5) / (GW as f64 * 0.35), (y as f64 - GH as f64 * 0.5) / (GH as f64 * 0.38));
                    if u * u + v * v > 1.0 { self.grid[y * GW + x] = 4; }
                }}
                self.ignite_cell(GW / 2, GH / 2); }
            _ => {}
        }
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down => { self.dragging = true; self.paint_water = (buttons & 2) != 0; self.paint(x, y); }
            PointerKind::Move => if self.dragging && (buttons & 3) != 0 { self.paint(x, y); },
            PointerKind::Up => self.dragging = false,
            PointerKind::Wheel => { self.wind_dir = (self.wind_dir + if buttons > 0 { -10.0 } else { 10.0 }).rem_euclid(360.0); }
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let (burning, burned, perim, peak) = self.counts();
        let frac = burned as f64 / (GW * GH) as f64;
        vec![
            ("Burning Cells".into(), format!("{burning}")),
            ("Burned Fraction".into(), format!("{:.1}%", frac * 100.0)),
            ("Perimeter".into(), format!("{perim}")),
            ("Peak Intensity".into(), format!("{peak:.2}")),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        let (burning, _, _, _) = self.counts();
        Some(("Burning Cells".into(), burning as f64))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, _colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w.saturating_mul(h).saturating_mul(4) { return false; }
        for py in 0..h {
            let gy = ((py * GH) / h).min(GH - 1);
            for px in 0..w {
                let gx = ((px * GW) / w).min(GW - 1);
                let i = gy * GW + gx;
                let t = (self.heightmap[i] * 0.5 + 0.5).clamp(0.0, 1.0);
                let col: [u8; 4] = match self.grid[i] {
                    4 => [22, 62, 118, 255],
                    3 => [(42.0 + 18.0 * t) as u8, (40.0 + 14.0 * t) as u8, 38, 255],
                    1 => { let ht = self.heat[i].clamp(0.0, 1.0); [255, (90.0 + 150.0 * ht) as u8, (25.0 + 30.0 * ht) as u8, 255] }
                    2 => [210, 70, 18, 255],
                    _ => [(28.0 + 72.0 * t) as u8, (88.0 + 62.0 * t) as u8, (32.0 + 22.0 * t) as u8, 255],
                };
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

    fn fuel_world(seed: u64) -> WildfireSim {
        let mut sim = WildfireSim::new(140, 100, seed);
        sim.grid.fill(0); sim.heat.fill(0.0);
        sim.moisture = 0.0; sim.wind_speed = 0.0; sim.ignition_rate = 0.0; sim.slope_effect = 0.0;
        sim.grid[20 * GW + 20] = 1; sim.heat[20 * GW + 20] = 1.0;
        sim
    }

    #[test]
    fn fire_spreads_to_fuel_and_leaves_ash() {
        let mut sim = fuel_world(7);
        for _ in 0..40 { sim.step_once(); }
        let ash = sim.grid.iter().filter(|&&v| v == 3).count();
        let burned = sim.grid.iter().filter(|&&v| v == 1 || v == 2 || v == 3).count();
        assert!(burned > 10, "fire must spread to adjacent fuel, burned={burned}");
        assert!(ash > 0, "burned cells must leave ash");
        assert_eq!(sim.grid[20 * GW + 20], 3, "origin cell must become ash");
    }

    #[test]
    fn moisture_reduces_spread() {
        let mut dry = fuel_world(11); dry.moisture = 0.0;
        let mut wet = fuel_world(11); wet.moisture = 0.95;
        for _ in 0..12 { dry.step_once(); wet.step_once(); }
        let count = |s: &WildfireSim| s.grid.iter().filter(|&&v| v == 1 || v == 2 || v == 3).count();
        assert!(count(&dry) > count(&wet), "dry={} wet={}", count(&dry), count(&wet));
        assert!(count(&dry) > 5);
    }

    #[test]
    fn render_non_uniform_finite() {
        let mut sim = WildfireSim::new(140, 100, 1337);
        sim.apply_preset("forest_fire");
        for _ in 0..10 { sim.step_once(); }
        let mut buf = vec![0u8; 140 * 100 * 4];
        assert!(sim.render_field(&mut buf, 140, 100, "fire"));
        let first = [buf[0], buf[1], buf[2], buf[3]];
        assert!(buf.chunks_exact(4).any(|p| [p[0], p[1], p[2], p[3]] != first));
        assert!(buf.chunks_exact(4).all(|p| p[3] == 255));
        assert!(sim.metrics().len() >= 5);
    }
}
