use crate::engine::{ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const ROAD_LEN: usize = 160;

const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("density", "Density", 0.02, 0.85, 0.01, 0.20),
    ParamSpec::range("v_max", "Speed Limit", 1.0, 10.0, 1.0, 5.0),
    ParamSpec::range("brake_prob", "Brake Prob", 0.0, 0.8, 0.01, 0.20),
    ParamSpec::range("lanes", "Lanes", 2.0, 6.0, 1.0, 4.0),
    ParamSpec::range("autonomous_fraction", "Autonomous Mix", 0.0, 1.0, 0.01, 0.0),
    ParamSpec::toggle("lane_change", "Lane Changing", true),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 8.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];

const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "free_flow", name: "Free Flow" },
    PresetSpec { id: "critical_density", name: "Critical Density" },
    PresetSpec { id: "traffic_jam", name: "Traffic Jam" },
    PresetSpec { id: "autonomous_mix", name: "Autonomous Mix" },
    PresetSpec { id: "phantom_jam", name: "Phantom Jam" },
];

pub struct TrafficSim {
    width: u32, height: u32, seed: u64, rng: Rng,
    lanes: usize, density: f64, v_max: i32, brake_prob: f64,
    autonomous_fraction: f64, lane_change: bool, time_scale: f64,
    speeds: Vec<i8>, // -1 empty, >= 0 speed
    flags: Vec<u8>,  // bit 0 autonomous, bit 1 accident
    accum: f64, steps: u64,
    avg_speed: f64, flow: f64, jam_fraction: f64,
}

impl TrafficSim {
    pub const META: SimMeta = SimMeta {
        id: "traffic",
        name: "Traffic Flow CA",
        category: "Complex Systems",
        description: "Nagel-Schreckenberg multi-lane ring-road traffic cellular automaton with autonomous vehicles, lane changing, and phantom jams.",
        equation: "v ← min(v + 1, v_max, gap); p_brake ⇒ v − 1; x ← x + v (mod L)",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut sim = Self {
            width: width.max(64), height: height.max(64),
            seed: if seed == 0 { 1337 } else { seed }, rng: Rng::new(if seed == 0 { 1337 } else { seed }),
            lanes: 4, density: 0.20, v_max: 5, brake_prob: 0.20,
            autonomous_fraction: 0.0, lane_change: true, time_scale: 1.0,
            speeds: Vec::new(), flags: Vec::new(), accum: 0.0, steps: 0,
            avg_speed: 0.0, flow: 0.0, jam_fraction: 0.0,
        };
        sim.reset();
        sim
    }

    fn gap(speeds: &[i8], lane: usize, cell: usize) -> usize {
        let base = lane * ROAD_LEN;
        for d in 1..=ROAD_LEN {
            if speeds[base + (cell + d) % ROAD_LEN] >= 0 {
                return d;
            }
        }
        ROAD_LEN
    }

    fn update_metrics(&mut self) {
        let (mut cars, mut sum_speed, mut jammed) = (0u64, 0u64, 0u64);
        for &s in &self.speeds {
            if s >= 0 {
                cars += 1;
                sum_speed += s as u64;
                if s <= 1 { jammed += 1; }
            }
        }
        let n = self.speeds.len().max(1) as f64;
        self.flow = sum_speed as f64 / n;
        self.avg_speed = if cars > 0 { sum_speed as f64 / cars as f64 } else { 0.0 };
        self.jam_fraction = if cars > 0 { jammed as f64 / cars as f64 } else { 0.0 };
    }

    fn tick(&mut self) {
        let n = self.lanes * ROAD_LEN;
        if self.speeds.len() != n { return; }
        if self.lane_change {
            let mut moved = vec![false; n];
            for lane in 0..self.lanes {
                for cell in 0..ROAD_LEN {
                    let idx = lane * ROAD_LEN + cell;
                    if moved[idx] || self.speeds[idx] < 0 || (self.flags[idx] & 2) != 0 { continue; }
                    let cur_gap = Self::gap(&self.speeds, lane, cell);
                    let (mut best_lane, mut best_gap) = (lane, cur_gap);
                    for dl in [-1isize, 1] {
                        let nl = lane as isize + dl;
                        if nl < 0 || nl >= self.lanes as isize { continue; }
                        let nl = nl as usize;
                        if self.speeds[nl * ROAD_LEN + cell] >= 0 { continue; }
                        let g = Self::gap(&self.speeds, nl, cell);
                        if g > best_gap + 1 { best_gap = g; best_lane = nl; }
                    }
                    if best_lane != lane {
                        let tidx = best_lane * ROAD_LEN + cell;
                        self.speeds[tidx] = self.speeds[idx];
                        self.flags[tidx] = self.flags[idx];
                        self.speeds[idx] = -1;
                        self.flags[idx] = 0;
                        moved[tidx] = true;
                        moved[idx] = true;
                    }
                }
            }
        }
        let mut new_speeds = vec![-1i8; n];
        let mut new_flags = vec![0u8; n];
        for idx in 0..n {
            let s = self.speeds[idx];
            if s < 0 { continue; }
            let (lane, cell) = (idx / ROAD_LEN, idx % ROAD_LEN);
            let flag = self.flags[idx];
            let (accident, auto) = (flag & 2 != 0, flag & 1 != 0);
            let mut v = s as i32;
            if accident {
                v = 0;
            } else {
                if v < self.v_max { v += 1; }
                let g = Self::gap(&self.speeds, lane, cell) as i32 - 1;
                if v > g { v = g; }
                if v > 0 {
                    let p = if auto { self.brake_prob * 0.3 } else { self.brake_prob };
                    if self.rng.next_f64() < p { v -= 1; }
                }
            }
            let mut nc = (cell + v.max(0) as usize) % ROAD_LEN;
            let mut guard = 0;
            while new_speeds[lane * ROAD_LEN + nc] >= 0 && guard < ROAD_LEN {
                nc = (nc + ROAD_LEN - 1) % ROAD_LEN;
                guard += 1;
            }
            let ni = lane * ROAD_LEN + nc;
            new_speeds[ni] = v.max(0) as i8;
            new_flags[ni] = flag;
        }
        self.speeds = new_speeds;
        self.flags = new_flags;
        self.steps += 1;
        self.update_metrics();
    }
}

impl Simulation for TrafficSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
        self.reset();
    }

    fn reset(&mut self) {
        self.rng = Rng::new(self.seed);
        let n = self.lanes * ROAD_LEN;
        self.speeds = vec![-1i8; n];
        self.flags = vec![0u8; n];
        let target = ((self.density * n as f64).round() as usize).min(n);
        let mut order: Vec<usize> = (0..n).collect();
        for i in 0..target {
            let j = i + (self.rng.next_u64() as usize % (n - i));
            order.swap(i, j);
            let idx = order[i];
            self.speeds[idx] = (self.rng.next_u64() % (self.v_max as u64 + 1)) as i8;
            if self.rng.next_f64() < self.autonomous_fraction { self.flags[idx] |= 1; }
        }
        self.accum = 0.0;
        self.steps = 0;
        self.update_metrics();
    }

    fn step(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 { return; }
        self.accum += dt as f64 * self.time_scale * 20.0;
        let mut count = 0;
        while self.accum >= 1.0 && count < 16 {
            self.accum -= 1.0;
            self.tick();
            count += 1;
        }
        if count == 16 { self.accum = self.accum.min(1.0); }
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "density" => if let Some(v) = value.as_f64() {
                self.density = v.clamp(0.02, 0.85);
                self.reset();
            },
            "v_max" => if let Some(v) = value.as_i64() {
                self.v_max = v.clamp(1, 10) as i32;
                let cap = self.v_max as i8;
                for s in &mut self.speeds { if *s > cap { *s = cap; } }
            },
            "brake_prob" => if let Some(v) = value.as_f64() { self.brake_prob = v.clamp(0.0, 0.8); },
            "lanes" => if let Some(v) = value.as_i64() {
                self.lanes = v.clamp(2, 6) as usize;
                self.reset();
            },
            "autonomous_fraction" => if let Some(v) = value.as_f64() {
                self.autonomous_fraction = v.clamp(0.0, 1.0);
            },
            "lane_change" => if let Some(b) = value.as_bool() { self.lane_change = b; },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.1, 8.0); },
            "seed" => if let Some(v) = value.as_i64() {
                self.seed = v.clamp(1, 9999) as u64;
                self.reset();
            },
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "density" => ParamValue::Float(self.density),
            "v_max" => ParamValue::Int(self.v_max as i64),
            "brake_prob" => ParamValue::Float(self.brake_prob),
            "lanes" => ParamValue::Int(self.lanes as i64),
            "autonomous_fraction" => ParamValue::Float(self.autonomous_fraction),
            "lane_change" => ParamValue::Bool(self.lane_change),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        let (density, v_max, brake, lanes, auto, lc, phantom) = match preset_id {
            "critical_density" => (0.32, 5, 0.25, 4, 0.0, true, false),
            "traffic_jam" => (0.68, 5, 0.30, 4, 0.0, true, false),
            "autonomous_mix" => (0.35, 6, 0.30, 4, 0.65, true, false),
            "phantom_jam" => (0.25, 5, 0.30, 4, 0.0, true, true),
            _ => (0.06, 5, 0.05, 4, 0.0, true, false),
        };
        self.density = density;
        self.v_max = v_max;
        self.brake_prob = brake;
        self.lanes = lanes;
        self.autonomous_fraction = auto;
        self.lane_change = lc;
        self.time_scale = 1.0;
        self.reset();
        if phantom {
            let idx = (lanes / 2) * ROAD_LEN + ROAD_LEN / 2;
            self.speeds[idx] = 0;
            self.flags[idx] = 2; // stationary accident vehicle
            self.update_metrics();
        }
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if matches!(kind, PointerKind::Up | PointerKind::Wheel) || buttons & 1 == 0 { return; }
        if !x.is_finite() || !y.is_finite() || self.width == 0 || self.height == 0 { return; }
        let lane = ((y / self.height as f32) * self.lanes as f32).floor() as isize;
        let cell = ((x / self.width as f32) * ROAD_LEN as f32).floor() as isize;
        if lane < 0 || lane >= self.lanes as isize { return; }
        let cell = cell.clamp(0, ROAD_LEN as isize - 1) as usize;
        let idx = lane as usize * ROAD_LEN + cell;
        if self.speeds[idx] >= 0 {
            self.speeds[idx] = -1;
            self.flags[idx] = 0;
        } else {
            self.speeds[idx] = 0;
            self.flags[idx] = if self.rng.next_f64() < self.autonomous_fraction { 1 } else { 0 };
        }
        self.update_metrics();
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let cars = self.speeds.iter().filter(|&&s| s >= 0).count();
        let density = cars as f64 / self.speeds.len().max(1) as f64;
        vec![
            ("Average Speed".into(), format!("{:.2} cells/step", self.avg_speed)),
            ("Flow".into(), format!("{:.3} cars/cell*step", self.flow)),
            ("Jam Fraction".into(), format!("{:.1}%", self.jam_fraction * 100.0)),
            ("Density".into(), format!("{:.3}", density)),
            ("Steps".into(), format!("{}", self.steps)),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Flow".into(), self.flow))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, _colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || out.len() < w * h * 4 { return false; }
        let lanes = self.lanes.max(1);
        let lane_h = (h / lanes).max(1);
        for px in out[..w * h * 4].chunks_exact_mut(4) {
            px[0] = 16; px[1] = 19; px[2] = 24; px[3] = 255;
        }
        for l in 1..lanes {
            let y0 = l * lane_h;
            for dy in 0..2.min(lane_h) {
                let y = y0 + dy;
                if y >= h { continue; }
                for x in 0..w {
                    if (x / 12) % 2 == 0 {
                        let o = (y * w + x) * 4;
                        out[o] = 70; out[o + 1] = 76; out[o + 2] = 84;
                    }
                }
            }
        }
        if self.speeds.len() != lanes * ROAD_LEN { return true; }
        let cell_w = w as f32 / ROAD_LEN as f32;
        let car_h = ((lane_h as f32 * 0.46) as usize).max(2);
        let pad = (cell_w * 0.18).max(0.5);
        let vmax = self.v_max.max(1) as f32;
        for lane in 0..lanes {
            let y0 = lane * lane_h + lane_h.saturating_sub(car_h) / 2;
            let y_end = (y0 + car_h).min(h);
            for cell in 0..ROAD_LEN {
                let idx = lane * ROAD_LEN + cell;
                let s = self.speeds[idx];
                if s < 0 { continue; }
                let x_start = ((cell as f32 * cell_w) + pad).floor() as usize;
                let x_end = ((((cell + 1) as f32 * cell_w) - pad).ceil() as usize).min(w);
                if x_start >= x_end || x_start >= w || y0 >= y_end { continue; }
                let frac = (s as f32 / vmax).clamp(0.0, 1.0);
                let (r, g, b) = if self.flags[idx] & 2 != 0 {
                    (255u8, 45u8, 45u8)
                } else if self.flags[idx] & 1 != 0 {
                    ((25.0 + 35.0 * (1.0 - frac)) as u8, (120.0 + 125.0 * frac) as u8, (205.0 + 50.0 * frac) as u8)
                } else {
                    ((170.0 + 85.0 * frac) as u8, (55.0 + 130.0 * frac) as u8, (25.0 + 35.0 * frac) as u8)
                };
                for y in y0..y_end {
                    for x in x_start..x_end {
                        let o = (y * w + x) * 4;
                        out[o] = r; out[o + 1] = g; out[o + 2] = b; out[o + 3] = 255;
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_flow_speed_near_vmax() {
        let mut sim = TrafficSim::new(800, 600, 1337);
        sim.apply_preset("free_flow");
        for _ in 0..200 { sim.step(1.0 / 20.0); }
        assert!(sim.avg_speed > sim.v_max as f64 * 0.75,
            "free flow avg speed {} too far from v_max {}", sim.avg_speed, sim.v_max);
        assert!(sim.jam_fraction < 0.25, "free flow jam fraction {}", sim.jam_fraction);
        assert!(sim.flow > 0.05, "free flow flow {}", sim.flow);
    }

    #[test]
    fn jam_at_high_density() {
        let mut sim = TrafficSim::new(800, 600, 1337);
        sim.set_param("lanes", ParamValue::Int(4));
        sim.set_param("v_max", ParamValue::Int(5));
        sim.set_param("brake_prob", ParamValue::Float(0.3));
        sim.set_param("density", ParamValue::Float(0.75));
        for _ in 0..200 { sim.step(1.0 / 20.0); }
        assert!(sim.avg_speed < sim.v_max as f64 * 0.5,
            "expected jam at high density, avg speed {}", sim.avg_speed);
        assert!(sim.jam_fraction > 0.25, "expected jam fraction, got {}", sim.jam_fraction);
        assert!(sim.steps > 0);
        assert_eq!(sim.metrics().len(), 5);
    }

    #[test]
    fn render_finite_and_non_uniform() {
        let mut sim = TrafficSim::new(800, 600, 1337);
        sim.apply_preset("autonomous_mix");
        for _ in 0..30 { sim.step(1.0 / 20.0); }
        let (w, h) = (160u32, 120u32);
        let mut buf = vec![0u8; (w * h * 4) as usize];
        assert!(sim.render_field(&mut buf, w, h, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        let distinct: std::collections::HashSet<_> =
            buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
        assert!(distinct.len() >= 4, "got {} colors", distinct.len());
        assert!(buf.chunks_exact(4).any(|px| px[2] > 180 && px[1] > 100), "expected autonomous cyan");
    }
}
