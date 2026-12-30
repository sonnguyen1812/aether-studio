//! Izhikevich spiking neural network — stub to be expanded.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const N: usize = 100;
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::range("excitatory_ratio", "Excitatory Ratio", 0.5, 0.95, 0.05, 0.8),
    ParamSpec::range("input_current", "Input Current", 0.0, 15.0, 0.5, 5.0),
    ParamSpec::range("noise", "Noise", 0.0, 5.0, 0.1, 1.0),
    ParamSpec::range("coupling", "Synaptic Coupling", 0.0, 2.0, 0.05, 0.5),
    ParamSpec::range("time_scale", "Time Scale", 0.1, 3.0, 0.1, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "tonic_spiking", name: "Tonic Spiking" },
    PresetSpec { id: "synchronized_burst", name: "Synchronized Burst" },
    PresetSpec { id: "asynchronous", name: "Asynchronous" },
    PresetSpec { id: "chattering", name: "Chattering" },
    PresetSpec { id: "fast_spiking", name: "Fast Spiking" },
];

pub struct IzhikevichNetworkSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String,
    n: usize, excitatory_ratio: f64, input_current: f64, noise: f64, coupling: f64, time_scale: f64, steps: u64,
    v: Vec<f32>, u: Vec<f32>, a: Vec<f32>, b: Vec<f32>, c: Vec<f32>, d: Vec<f32>, spikes: Vec<f32>, exc: Vec<bool>,
    firing_rate: f64, sync_index: f64, mean_v: f64,
}

impl IzhikevichNetworkSim {
    pub const META: SimMeta = SimMeta {
        id: "izhikevich_network", name: "Izhikevich Spiking Network", category: "Neuroscience",
        description: "Network of 100 Izhikevich spiking neurons with excitatory/inhibitory synapses: membrane potentials, spike raster and emergent population rhythms.",
        equation: "v' = 0.04v² + 5v + 140 − u + I(t),  u' = a(bv − u);  if v ≥ 30 mV: v ← c, u ← u + d",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };
    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let mut s = Self { width, height, seed, rng: Rng::new(seed.max(1)), preset: "tonic_spiking".into(), n: N, excitatory_ratio: 0.8, input_current: 5.0, noise: 1.0, coupling: 0.5, time_scale: 1.0, steps: 0, v: vec![-65.0; N], u: vec![-13.0; N], a: vec![0.02; N], b: vec![0.2; N], c: vec![-65.0; N], d: vec![8.0; N], spikes: vec![0.0; N], exc: vec![true; N], firing_rate: 0.0, sync_index: 0.0, mean_v: -65.0 };
        s.reset(); s
    }
}

impl Simulation for IzhikevichNetworkSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width; self.height = height; }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1)); self.steps = 0;
        for i in 0..self.n {
            self.exc[i] = self.rng.range(0.0, 1.0) < self.excitatory_ratio;
            if self.exc[i] { self.a[i] = 0.02; self.b[i] = 0.2; self.c[i] = -65.0 + 15.0 * self.rng.range(0.0, 1.0) as f32; self.d[i] = 8.0 - 6.0 * self.rng.range(0.0, 1.0) as f32; }
            else { self.a[i] = 0.02 + 0.08 * self.rng.range(0.0, 1.0) as f32; self.b[i] = 0.25 - 0.05 * self.rng.range(0.0, 1.0) as f32; self.c[i] = -65.0; self.d[i] = 2.0; }
            self.v[i] = -65.0 + 10.0 * (self.rng.range(0.0, 1.0) as f32 - 0.5);
            self.u[i] = self.b[i] * self.v[i];
            self.spikes[i] = 0.0;
        }
    }
    fn step(&mut self, _dt: f32) {
        let n = self.n;
        let mut fired = 0usize;
        let mut spiked = vec![false; n];
        for i in 0..n {
            let noise_i = (self.rng.range(0.0, 1.0) as f32 - 0.5) * 2.0 * self.noise as f32;
            let input = self.input_current as f32 + noise_i;
            let vi = self.v[i];
            let dv = 0.5 * (0.04 * vi * vi + 5.0 * vi + 140.0 - self.u[i] + input);
            let du = 0.5 * self.a[i] * (self.b[i] * vi - self.u[i]);
            self.v[i] += dv;
            self.u[i] += du;
            self.spikes[i] *= 0.9;
            if self.v[i] >= 30.0 {
                self.v[i] = self.c[i];
                self.u[i] += self.d[i];
                self.spikes[i] = 1.0;
                spiked[i] = true;
                fired += 1;
            }
        }
        for i in 0..n {
            if !spiked[i] { continue; }
            let sign = if self.exc[i] { 1.0 } else { -1.0 };
            for j in 0..n {
                if j != i { self.v[j] = (self.v[j] + (self.coupling as f32) * sign * 2.0).clamp(-90.0, 40.0); }
            }
        }
        self.firing_rate = fired as f64 / n as f64;
        let mv = self.v[..n].iter().map(|&x| x as f64).sum::<f64>() / n as f64;
        self.mean_v = mv;
        let sp_frac = self.spikes[..n].iter().filter(|&&s| s > 0.5).count() as f64 / n as f64;
        self.sync_index = (sp_frac * 2.0).min(1.0);
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "excitatory_ratio" => self.excitatory_ratio = value.as_f64().unwrap_or(0.8).clamp(0.5, 0.95),
            "input_current" => self.input_current = value.as_f64().unwrap_or(5.0).clamp(0.0, 15.0),
            "noise" => self.noise = value.as_f64().unwrap_or(1.0).clamp(0.0, 5.0),
            "coupling" => self.coupling = value.as_f64().unwrap_or(0.5).clamp(0.0, 2.0),
            "time_scale" => self.time_scale = value.as_f64().unwrap_or(1.0).clamp(0.1, 3.0),
            "seed" => { self.seed = value.as_f64().unwrap_or(1337.0) as u64; self.reset(); }
            _ => {}
        }
    }
    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(ParamValue::Float(match key {
            "excitatory_ratio" => self.excitatory_ratio, "input_current" => self.input_current, "noise" => self.noise,
            "coupling" => self.coupling, "time_scale" => self.time_scale, "seed" => self.seed as f64, _ => return None,
        }))
    }
    fn apply_preset(&mut self, id: &str) {
        self.preset = match id { "tonic_spiking" | "synchronized_burst" | "asynchronous" | "chattering" | "fast_spiking" => id.to_string(), _ => "tonic_spiking".into() };
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, _y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let i = ((x / self.width.max(1) as f32) * self.n as f32) as usize;
        if i < self.n { self.v[i] = 30.0; }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("Firing Rate".into(), format!("{:.3}", self.firing_rate)), ("Sync Index".into(), format!("{:.3}", self.sync_index)),
            ("Mean Voltage".into(), format!("{:.2}", self.mean_v)), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Firing Rate".into(), self.firing_rate)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let cols = 10usize;
        let cell = width.min(height) as f32 * 0.78 / cols as f32;
        let (x0, y0) = (width as f32 * 0.5 - cell * cols as f32 * 0.5, height as f32 * 0.5 - cell * cols as f32 * 0.5);
        for i in 0..self.n {
            let gx = (i % cols) as f32;
            let gy = (i / cols) as f32;
            let act = ((self.v[i] + 70.0) / 100.0).clamp(0.0, 1.0);
            let col = if self.spikes[i] > 0.5 { [1.0, 0.92, 0.7] } else if self.exc[i] { [0.25 + 0.7 * act, 0.3 + 0.35 * act, 0.4] } else { [0.25, 0.35 + 0.3 * act, 0.4 + 0.5 * act] };
            dl.circle(x0 + (gx + 0.5) * cell, y0 + (gy + 0.5) * cell, cell * 0.36, col, 0.95);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_render() {
        let mut s = IzhikevichNetworkSim::new(800, 600, 1);
        for p in ["tonic_spiking", "synchronized_burst", "asynchronous", "chattering", "fast_spiking"] {
            s.apply_preset(p); for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default(); assert!(s.render_drawlist(&mut dl, 800, 600));
        }
    }
}
