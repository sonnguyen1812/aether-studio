use crate::engine::{write_field, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

const VIEW_OPTS: &[SelectOption] = &[
    SelectOption { value: "temperature", label: "Temperature" },
    SelectOption { value: "conductivity", label: "Conductivity" },
    SelectOption { value: "flux", label: "Heat Flux" },
];
const RES_OPTS: &[SelectOption] = &[
    SelectOption { value: "64", label: "64 x 64" },
    SelectOption { value: "96", label: "96 x 96" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("conductivity", "Conductivity", 0.05, 4.0, 0.05, 1.0),
    ParamSpec::range("diffusivity", "Diffusivity", 0.05, 4.0, 0.05, 1.0),
    ParamSpec::range("source_strength", "Source Strength", 0.0, 20.0, 0.5, 6.0),
    ParamSpec::range("sink_temp", "Sink Temp", -20.0, 40.0, 1.0, 0.0),
    ParamSpec::select("view_mode", "View Mode", "temperature", VIEW_OPTS),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 4.0, 0.1, 1.0),
    ParamSpec::select("resolution", "Resolution", "64", RES_OPTS),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 42.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "uniform_rod", name: "Uniform Rod" },
    PresetSpec { id: "composite_wall", name: "Composite Wall" },
    PresetSpec { id: "heat_sink", name: "Heat Sink" },
    PresetSpec { id: "moving_source", name: "Moving Source" },
    PresetSpec { id: "cold_spot", name: "Cold Spot" },
];
static META_DEF: SimMeta = SimMeta {
    id: "heat_flow", name: "Heat Flow", category: "Thermodynamics",
    description: "2D heterogeneous heat diffusion with sources, sinks, and brush painting.",
    equation: "dT/dt = div(k(x,y) grad T) + S(x,y)",
    controls: CONTROLS, presets: PRESETS, default_colormap: "inferno",
};

pub struct HeatFlowSim {
    n: usize, k_map: Vec<f32>, temp: Vec<f32>, next: Vec<f32>, source: Vec<f32>,
    sink_x: f32, sink_y: f32, sink_r: f32, src_x: f32, src_y: f32,
    conductivity: f32, diffusivity: f32, source_strength: f32, sink_temp: f32,
    view_mode: String, time_scale: f32, resolution: usize, seed: u32, preset: String,
    steps: u64, time: f32,
}

impl HeatFlowSim {
    pub const META: SimMeta = META_DEF;
    pub fn new(_w: u32, _h: u32, seed: u64) -> Self {
        let n = 64;
        let mut s = Self {
            n, k_map: vec![1.0; n * n], temp: vec![0.0; n * n], next: vec![0.0; n * n], source: vec![0.0; n * n],
            sink_x: 0.2, sink_y: 0.5, sink_r: 0.09, src_x: 0.5, src_y: 0.5,
            conductivity: 1.0, diffusivity: 1.0, source_strength: 6.0, sink_temp: 0.0,
            view_mode: "temperature".into(), time_scale: 1.0, resolution: n,
            seed: (seed as u32).max(1), preset: "uniform_rod".into(), steps: 0, time: 0.0,
        };
        s.build_preset("uniform_rod");
        s
    }

    fn build_preset(&mut self, id: &str) {
        let n = self.n;
        self.preset = id.to_string();
        self.k_map.fill(self.conductivity.max(0.05));
        self.temp.fill(self.sink_temp);
        self.source.fill(0.0);
        self.sink_r = 0.09; self.sink_x = 0.2; self.sink_y = 0.5; self.src_x = 0.5; self.src_y = 0.5;
        self.steps = 0; self.time = 0.0;
        match id {
            "composite_wall" => {
                for y in 0..n { for x in 0..n {
                    let u = x as f32 / n as f32;
                    let k = if u < 0.33 { 0.25 } else if u < 0.66 { 2.5 } else { 0.7 };
                    self.k_map[y * n + x] = k * self.conductivity;
                    if u < 0.12 { self.temp[y * n + x] = 22.0; }
                    if u > 0.88 { self.temp[y * n + x] = self.sink_temp; }
                }}
            }
            "heat_sink" => {
                let (cx, cy, r) = (0.75 * n as f32, 0.5 * n as f32, 0.14 * n as f32);
                for y in 0..n { for x in 0..n {
                    if ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() < r {
                        self.k_map[y * n + x] = 4.0 * self.conductivity;
                    }
                }}
                self.temp[((0.2 * n as f32) as usize) * n + (0.2 * n as f32) as usize] = 18.0;
                self.source[((0.15 * n as f32) as usize) * n + (0.2 * n as f32) as usize] = self.source_strength;
                self.sink_x = 0.75; self.sink_r = 0.12;
            }
            "moving_source" => { self.src_x = 0.25; self.sink_r = 0.0; }
            "cold_spot" => { self.temp.fill(18.0); self.sink_x = 0.5; self.sink_y = 0.5; self.sink_r = 0.15; }
            _ => {
                self.sink_r = 0.0;
                let cy = (n / 2) * n;
                for x in n / 2 - n / 8..n / 2 + n / 8 { self.temp[cy + x] = 25.0; }
            }
        }
    }

    fn brush(&mut self, x: f32, y: f32, buttons: u32) {
        let n = self.n as isize;
        let (cx, cy, rad) = ((x * n as f32) as isize, (y * n as f32) as isize, (n / 12).max(2));
        let d = if buttons & 2 != 0 { -8.0 } else { 8.0 };
        for dy in -rad..=rad { for dx in -rad..=rad {
            if dx * dx + dy * dy <= rad * rad {
                let (px, py) = (cx + dx, cy + dy);
                if px >= 0 && py >= 0 && px < n && py < n {
                    let i = py as usize * n as usize + px as usize;
                    self.temp[i] = (self.temp[i] + d).clamp(-40.0, 120.0);
                }
            }
        }}
    }

    fn view_field(&self) -> Vec<f32> {
        let n = self.n;
        match self.view_mode.as_str() {
            "conductivity" => self.k_map.clone(),
            "flux" => {
                let mut out = vec![0.0f32; n * n];
                for y in 0..n { for x in 0..n {
                    let i = y * n + x;
                    let (xl, xr) = (if x > 0 { i - 1 } else { i }, if x + 1 < n { i + 1 } else { i });
                    let (yu, yd) = (if y > 0 { i - n } else { i }, if y + 1 < n { i + n } else { i });
                    let gx = (self.temp[xr] - self.temp[xl]) * 0.5;
                    let gy = (self.temp[yd] - self.temp[yu]) * 0.5;
                    out[i] = self.k_map[i] * (gx * gx + gy * gy).sqrt();
                }}
                out
            }
            _ => self.temp.clone(),
        }
    }
}

impl Simulation for HeatFlowSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, _w: u32, _h: u32) {}
    fn reset(&mut self) { self.build_preset(&self.preset.clone()); }

    fn step(&mut self, dt: f32) {
        let n = self.n;
        let dt = (dt as f64 * self.time_scale as f64).clamp(1e-4, 0.1);
        let max_k = self.k_map.iter().copied().fold(0.05f32, f32::max) * self.conductivity.max(0.05);
        let diff_f = self.diffusivity.max(0.05) as f64;
        let sub = ((dt / (0.2 / (max_k as f64 * diff_f).max(0.05))).ceil() as usize).clamp(1, 12);
        let h = dt / sub as f64;
        let (src_s, sink_t) = (self.source_strength as f64, self.sink_temp as f64);
        for _ in 0..sub {
            self.time += h as f32;
            if self.preset == "moving_source" {
                let t = self.time * 1.4;
                self.src_x = 0.5 + 0.32 * t.cos();
                self.src_y = 0.5 + 0.28 * (1.7 * t).sin();
            }
            for y in 0..n { for x in 0..n {
                let i = y * n + x;
                let c = self.temp[i] as f64;
                let (xl, xr) = (if x > 0 { i - 1 } else { i }, if x + 1 < n { i + 1 } else { i });
                let (yu, yd) = (if y > 0 { i - n } else { i }, if y + 1 < n { i + n } else { i });
                let kc = self.k_map[i] as f64 * diff_f;
                let fx_p = 0.5 * (kc + self.k_map[xr] as f64 * diff_f) * (self.temp[xr] as f64 - c);
                let fx_m = 0.5 * (kc + self.k_map[xl] as f64 * diff_f) * (c - self.temp[xl] as f64);
                let fy_p = 0.5 * (kc + self.k_map[yd] as f64 * diff_f) * (self.temp[yd] as f64 - c);
                let fy_m = 0.5 * (kc + self.k_map[yu] as f64 * diff_f) * (c - self.temp[yu] as f64);
                let mut v = c + h * (fx_p - fx_m + fy_p - fy_m + self.source[i] as f64 * src_s);
                let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
                if self.sink_r > 0.0 && ((fx - self.sink_x).powi(2) + (fy - self.sink_y).powi(2)).sqrt() < self.sink_r { v = sink_t; }
                if self.preset == "moving_source" && ((fx - self.src_x).powi(2) + (fy - self.src_y).powi(2)).sqrt() < 0.045 { v += h * src_s * 4.0; }
                if self.preset == "composite_wall" { if fx < 0.12 { v = 22.0; } if fx > 0.88 { v = sink_t; } }
                self.next[i] = v.clamp(-40.0, 150.0) as f32;
            }}
            self.temp.copy_from_slice(&self.next);
        }
        self.steps += 1;
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "conductivity" => self.conductivity = value.as_f64().unwrap_or(1.0) as f32,
            "diffusivity" => self.diffusivity = value.as_f64().unwrap_or(1.0) as f32,
            "source_strength" => self.source_strength = value.as_f64().unwrap_or(6.0) as f32,
            "sink_temp" => self.sink_temp = value.as_f64().unwrap_or(0.0) as f32,
            "view_mode" => self.view_mode = value.as_str().unwrap_or("temperature").to_string(),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0) as f32,
            "resolution" => {
                let n = value.as_i64().unwrap_or(64).clamp(32, 128) as usize;
                if n != self.n { self.n = n; self.resolution = n; self.k_map.resize(n * n, 1.0); self.temp.resize(n * n, 0.0); self.next.resize(n * n, 0.0); self.source.resize(n * n, 0.0); self.build_preset(&self.preset.clone()); }
            }
            "seed" => self.seed = value.as_i64().unwrap_or(42).max(1) as u32,
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "conductivity" => ParamValue::Float(self.conductivity as f64),
            "diffusivity" => ParamValue::Float(self.diffusivity as f64),
            "source_strength" => ParamValue::Float(self.source_strength as f64),
            "sink_temp" => ParamValue::Float(self.sink_temp as f64),
            "view_mode" => ParamValue::Str(self.view_mode.clone()),
            "time_scale" => ParamValue::Float(self.time_scale as f64),
            "resolution" => ParamValue::Str(self.resolution.to_string()),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, id: &str) { self.build_preset(id); }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if matches!(kind, PointerKind::Down | PointerKind::Move) && buttons != 0 { self.brush(x, y, buttons); }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let n = self.n;
        let (mut sum, mut grad_e) = (0.0f64, 0.0f64);
        let (mut max_t, mut min_t) = (f32::MIN, f32::MAX);
        for y in 0..n { for x in 0..n {
            let i = y * n + x;
            let t = self.temp[i];
            sum += t as f64;
            if t > max_t { max_t = t; }
            if t < min_t { min_t = t; }
            let xr = if x + 1 < n { i + 1 } else { i };
            let yd = if y + 1 < n { i + n } else { i };
            let (gx, gy) = ((self.temp[xr] - t) as f64, (self.temp[yd] - t) as f64);
            grad_e += gx * gx + gy * gy;
        }}
        let mean = sum / (n * n) as f64;
        vec![
            ("Mean Temp".into(), format!("{mean:.2}")), ("Max Temp".into(), format!("{max_t:.2}")),
            ("Min Temp".into(), format!("{min_t:.2}")), ("Gradient Energy".into(), format!("{grad_e:.1}")),
            ("Steps".into(), self.steps.to_string()),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        let mean = self.temp.iter().map(|&v| v as f64).sum::<f64>() / self.temp.len() as f64;
        Some(("Mean Temp".into(), mean))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool {
        let (n, w, h) = (self.n, width as usize, height as usize);
        if out.len() < w * h * 4 { return false; }
        let field = self.view_field();
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for &v in &field { if v < lo { lo = v; } if v > hi { hi = v; } }
        if (hi - lo).abs() < 1e-5 { hi = lo + 1.0; }
        let mut scaled = vec![0.0f32; w * h];
        let (sx, sy) = (n as f32 / w as f32, n as f32 / h as f32);
        for py in 0..h { for px in 0..w {
            let (gx, gy) = (((px as f32 * sx) as usize).min(n - 1), ((py as f32 * sy) as usize).min(n - 1));
            scaled[py * w + px] = field[gy * n + gx];
        }}
        write_field(&scaled, w, h, out, colormap, lo, hi);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heat_spreads_and_gradient_decays() {
        let mut sim = HeatFlowSim::new(800, 600, 1);
        sim.apply_preset("uniform_rod");
        let g0 = sim.metrics()[3].1.parse::<f64>().unwrap();
        for _ in 0..60 { sim.step(0.016); }
        let g1 = sim.metrics()[3].1.parse::<f64>().unwrap();
        assert!(g1 < g0);
        assert!(sim.primary_metric().unwrap().1 > 0.0);
    }

    #[test]
    fn steady_sink_limits_max_temp() {
        let mut sim = HeatFlowSim::new(800, 600, 7);
        sim.apply_preset("heat_sink");
        sim.set_param("sink_temp", ParamValue::Float(5.0));
        sim.reset();
        for _ in 0..80 { sim.step(0.02); }
        let max_t = sim.metrics()[1].1.parse::<f64>().unwrap();
        let min_t = sim.metrics()[2].1.parse::<f64>().unwrap();
        assert!(max_t.is_finite() && max_t < 80.0);
        assert!(min_t >= 4.9);
    }

    #[test]
    fn finite_non_uniform_render_and_presets() {
        let mut sim = HeatFlowSim::new(800, 600, 42);
        for id in ["uniform_rod", "composite_wall", "heat_sink", "moving_source", "cold_spot"] {
            sim.apply_preset(id);
            sim.step(0.02);
            for mode in ["temperature", "conductivity", "flux"] {
                sim.set_param("view_mode", ParamValue::Str(mode.into()));
                let mut buf = vec![0u8; 64 * 64 * 4];
                assert!(sim.render_field(&mut buf, 64, 64, "inferno"));
                let distinct: std::collections::HashSet<_> = buf.chunks(4).collect();
                if mode != "conductivity" {
                    assert!(distinct.len() > 1, "{id}/{mode} render uniform");
                }
            }
        }
    }
}
