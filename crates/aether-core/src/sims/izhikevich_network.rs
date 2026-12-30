//! Izhikevich spiking neural network: 100 coupled neurons with spike raster.
use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};
use crate::math::Rng;

const N: usize = 100;
const RASTER_W: usize = 64;
const SYN_GAIN: f32 = 0.5;
const SYN_DECAY: f32 = 0.904_837_4; // exp(-0.5 ms / 5 ms)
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

#[derive(Clone, Copy)]
struct NeuronType { a: f32, b: f32, c: f32, d: f32 }
const RS: NeuronType = NeuronType { a: 0.02, b: 0.2, c: -65.0, d: 8.0 };
const IB: NeuronType = NeuronType { a: 0.02, b: 0.2, c: -55.0, d: 4.0 };
const CH: NeuronType = NeuronType { a: 0.02, b: 0.2, c: -50.0, d: 2.0 };
const FS: NeuronType = NeuronType { a: 0.1, b: 0.2, c: -65.0, d: 2.0 };
const LTS: NeuronType = NeuronType { a: 0.02, b: 0.25, c: -65.0, d: 2.0 };

#[derive(Clone, Copy)]
struct Regime { exc: NeuronType, inh: NeuronType, ratio: f64, input: f64, noise: f64, coupling: f64, conn: f64 }

fn regime(preset: &str) -> Regime {
    match preset {
        "synchronized_burst" => Regime { exc: IB, inh: LTS, ratio: 0.85, input: 5.0, noise: 0.3, coupling: 1.5, conn: 0.5 },
        "asynchronous" => Regime { exc: RS, inh: LTS, ratio: 0.75, input: 8.0, noise: 2.5, coupling: 0.1, conn: 0.15 },
        "chattering" => Regime { exc: CH, inh: LTS, ratio: 0.75, input: 5.0, noise: 1.0, coupling: 0.5, conn: 0.12 },
        "fast_spiking" => Regime { exc: FS, inh: FS, ratio: 0.8, input: 4.5, noise: 1.0, coupling: 0.4, conn: 0.1 },
        _ => Regime { exc: RS, inh: LTS, ratio: 0.8, input: 6.5, noise: 2.2, coupling: 0.25, conn: 0.1 },
    }
}

pub struct IzhikevichNetworkSim {
    width: u32, height: u32, seed: u64, rng: Rng, preset: String,
    n: usize, excitatory_ratio: f64, input_current: f64, noise: f64, coupling: f64, time_scale: f64, steps: u64,
    acc_ms: f64,
    v: Vec<f32>, u: Vec<f32>, a: Vec<f32>, b: Vec<f32>, c: Vec<f32>, d: Vec<f32>,
    i_syn: Vec<f32>, weights: Vec<f32>, exc: Vec<bool>, spikes: Vec<f32>, spiked: Vec<bool>, drive: Vec<f32>,
    fired_buf: Vec<usize>, raster: Vec<u8>, hist: Vec<f64>,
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
        let mut s = Self {
            width, height, seed, rng: Rng::new(seed.max(1)), preset: "tonic_spiking".into(),
            n: N, excitatory_ratio: 0.8, input_current: 5.0, noise: 1.0, coupling: 0.5, time_scale: 1.0, steps: 0,
            acc_ms: 0.0, v: vec![-65.0; N], u: vec![-13.0; N], a: vec![0.02; N], b: vec![0.2; N],
            c: vec![-65.0; N], d: vec![8.0; N], i_syn: vec![0.0; N], weights: vec![0.0; N * N], exc: vec![true; N],
            spikes: vec![0.0; N], spiked: vec![false; N], drive: vec![0.0; N], fired_buf: Vec::with_capacity(N),
            raster: vec![0; N * RASTER_W], hist: Vec::with_capacity(RASTER_W),
            firing_rate: 0.0, sync_index: 0.0, mean_v: -65.0,
        };
        s.reset();
        s
    }
    fn grid_layout(&self, width: f32, height: f32) -> (f32, f32, f32) {
        let cols = 10.0;
        let grid_h = height * 0.68;
        let cell = width.min(grid_h) * 0.86 / cols;
        let x0 = (width - cell * cols) * 0.5;
        let y0 = height * 0.04 + (grid_h - cell * cols).max(0.0) * 0.5;
        (x0, y0, cell)
    }
    fn substep(&mut self, cpl: f32) {
        let n = self.n;
        self.fired_buf.clear();
        for i in 0..n {
            let (vi, ui) = (self.v[i], self.u[i]);
            let dv = 0.5 * (0.04 * vi * vi + 5.0 * vi + 140.0 - ui + self.drive[i] + self.i_syn[i]);
            let du = 0.5 * self.a[i] * (self.b[i] * vi - ui);
            let (mut vn, mut un) = (vi + dv, ui + du);
            if vn >= 30.0 {
                vn = self.c[i]; un += self.d[i];
                self.spiked[i] = true; self.fired_buf.push(i);
            }
            self.v[i] = vn.clamp(-100.0, 40.0);
            self.u[i] = un.clamp(-80.0, 80.0);
        }
        for x in self.i_syn.iter_mut() { *x *= SYN_DECAY; }
        for k in 0..self.fired_buf.len() {
            let row = self.fired_buf[k] * n;
            for j in 0..n { self.i_syn[j] += cpl * self.weights[row + j]; }
        }
    }
}

impl Simulation for IzhikevichNetworkSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, width: u32, height: u32) { self.width = width.max(1); self.height = height.max(1); }
    fn reset(&mut self) {
        self.rng = Rng::new(self.seed.max(1));
        self.steps = 0; self.acc_ms = 0.0; self.firing_rate = 0.0; self.sync_index = 0.0;
        self.spikes.fill(0.0); self.spiked.fill(false); self.i_syn.fill(0.0); self.raster.fill(0); self.hist.clear();
        let reg = regime(&self.preset);
        let n = self.n;
        for i in 0..n {
            self.exc[i] = self.rng.next_f64() < self.excitatory_ratio;
            let nt = if self.exc[i] { reg.exc } else { reg.inh };
            self.a[i] = nt.a; self.b[i] = nt.b; self.c[i] = nt.c; self.d[i] = nt.d;
            self.v[i] = -65.0 + (self.rng.next_f32() - 0.5) * 10.0;
            self.u[i] = self.b[i] * self.v[i];
        }
        for i in 0..n {
            let sign = if self.exc[i] { 1.0 } else { -1.0 };
            for j in 0..n {
                let w = if i != j && self.rng.next_f64() < reg.conn {
                    (sign * (0.3 + 0.7 * self.rng.next_f64())) as f32
                } else { 0.0 };
                self.weights[i * n + j] = w;
            }
        }
        self.mean_v = self.v[..n].iter().map(|&x| x as f64).sum::<f64>() / n as f64;
    }
    fn step(&mut self, dt: f32) {
        let dt = if dt.is_finite() && dt > 0.0 { dt as f64 } else { 1.0 / 60.0 };
        self.acc_ms += dt * 1000.0 * self.time_scale;
        let mut ticks = self.acc_ms.floor() as usize;
        if ticks > 128 { ticks = 128; self.acc_ms = 0.0; } else { self.acc_ms -= ticks as f64; }
        let n = self.n;
        let cpl = self.coupling as f32 * SYN_GAIN;
        self.spiked.fill(false);
        for _ in 0..ticks {
            for i in 0..n {
                self.drive[i] = self.input_current as f32 + (self.rng.next_f32() * 2.0 - 1.0) * self.noise as f32;
            }
            self.substep(cpl);
            self.substep(cpl);
        }
        for i in 0..n {
            self.spikes[i] *= 0.82;
            if self.spiked[i] { self.spikes[i] = 1.0; }
        }
        let fired = self.spiked.iter().filter(|&&s| s).count();
        self.firing_rate = fired as f64 / n as f64;
        self.mean_v = self.v[..n].iter().map(|&x| x as f64).sum::<f64>() / n as f64;
        self.hist.push(self.firing_rate);
        if self.hist.len() > RASTER_W { self.hist.remove(0); }
        let w = self.hist.len() as f64;
        let mean = self.hist.iter().sum::<f64>() / w;
        let var = self.hist.iter().map(|&x| (x - mean) * (x - mean)).sum::<f64>() / w;
        let denom = mean * (1.0 - mean);
        self.sync_index = if denom > 1e-9 { (var / denom).clamp(0.0, 1.0) } else { 0.0 };
        for i in 0..n {
            let base = i * RASTER_W;
            self.raster.copy_within(base + 1..base + RASTER_W, base);
            self.raster[base + RASTER_W - 1] = self.spiked[i] as u8;
        }
        self.steps += 1;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) {
        let f = value.as_f64().filter(|v| v.is_finite());
        match key {
            "excitatory_ratio" => { self.excitatory_ratio = f.unwrap_or(0.8).clamp(0.5, 0.95); self.reset(); }
            "input_current" => self.input_current = f.unwrap_or(5.0).clamp(0.0, 15.0),
            "noise" => self.noise = f.unwrap_or(1.0).clamp(0.0, 5.0),
            "coupling" => self.coupling = f.unwrap_or(0.5).clamp(0.0, 2.0),
            "time_scale" => self.time_scale = f.unwrap_or(1.0).clamp(0.1, 3.0),
            "seed" => { self.seed = f.unwrap_or(1337.0).max(1.0) as u64; self.reset(); }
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
        self.preset = match id {
            "tonic_spiking" | "synchronized_burst" | "asynchronous" | "chattering" | "fast_spiking" => id.to_string(),
            _ => "tonic_spiking".into(),
        };
        let reg = regime(&self.preset);
        self.excitatory_ratio = reg.ratio; self.input_current = reg.input;
        self.noise = reg.noise; self.coupling = reg.coupling;
        self.reset();
    }
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, _buttons: u32) {
        if kind != PointerKind::Down { return; }
        let (x0, y0, cell) = self.grid_layout(self.width.max(1) as f32, self.height.max(1) as f32);
        if cell <= 0.0 { return; }
        let (fx, fy) = ((x - x0) / cell, (y - y0) / cell);
        if !(fx >= 0.0 && fy >= 0.0) { return; }
        let (gx, gy) = (fx.floor() as usize, fy.floor() as usize);
        if gx < 10 && gy < 10 {
            let i = gy * 10 + gx;
            if i < self.n { self.v[i] = 30.0; }
        }
    }
    fn metrics(&self) -> Vec<(String, String)> {
        vec![("Firing Rate".into(), format!("{:.3}", self.firing_rate)), ("Sync Index".into(), format!("{:.3}", self.sync_index)),
            ("Mean Voltage".into(), format!("{:.2}", self.mean_v)), ("Steps".into(), format!("{}", self.steps))]
    }
    fn primary_metric(&self) -> Option<(String, f64)> { Some(("Firing Rate".into(), self.firing_rate)) }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool {
        let (x0, y0, cell) = self.grid_layout(width as f32, height as f32);
        if cell <= 0.0 { return false; }
        let cols = 10usize;
        for i in 0..self.n {
            let (gx, gy) = ((i % cols) as f32, (i / cols) as f32);
            let (cx, cy) = (x0 + (gx + 0.5) * cell, y0 + (gy + 0.5) * cell);
            let act = ((self.v[i] + 75.0) / 95.0).clamp(0.0, 1.0);
            let base = if self.exc[i] {
                [0.22 + 0.76 * act, 0.12 + 0.56 * act, 0.08 + 0.28 * act]
            } else {
                [0.08 + 0.28 * act, 0.22 + 0.52 * act, 0.34 + 0.58 * act]
            };
            dl.circle(cx, cy, cell * 0.34, base, 0.95);
            let flash = self.spikes[i];
            if flash > 0.08 {
                dl.circle(cx, cy, cell * (0.40 + 0.12 * flash), [1.0, 0.90, 0.62], (0.85 * flash).min(0.95));
            }
        }
        let grid_side = cell * cols as f32;
        let raster_y0 = y0 + grid_side + height as f32 * 0.035;
        let raster_h = (height as f32 - raster_y0 - height as f32 * 0.04).max(8.0);
        let (col_w, row_h) = (grid_side / RASTER_W as f32, (raster_h / self.n as f32).max(0.6));
        let border = [0.28, 0.32, 0.38];
        dl.line(x0, raster_y0, x0 + grid_side, raster_y0, border, 0.8);
        dl.line(x0, raster_y0 + raster_h, x0 + grid_side, raster_y0 + raster_h, border, 0.8);
        dl.line(x0, raster_y0, x0, raster_y0 + raster_h, border, 0.8);
        dl.line(x0 + grid_side, raster_y0, x0 + grid_side, raster_y0 + raster_h, border, 0.8);
        for i in 0..self.n {
            let base = i * RASTER_W;
            let ry1 = raster_y0 + (i as f32 / self.n as f32) * raster_h;
            let spike_col = if self.exc[i] { [1.0, 0.72, 0.38] } else { [0.45, 0.78, 1.0] };
            for c in 0..RASTER_W {
                if self.raster[base + c] == 0 { continue; }
                let rx = x0 + (c as f32 + 0.5) * col_w;
                let age = (c as f32 + 1.0) / RASTER_W as f32;
                dl.line(rx, ry1, rx, ry1 + row_h, spike_col, 0.25 + 0.75 * age);
            }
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
            s.apply_preset(p);
            for _ in 0..5 { s.step(1.0 / 60.0); }
            let mut dl = DrawList::default();
            assert!(s.render_drawlist(&mut dl, 800, 600));
            assert_eq!(dl.circles.len() % 7, 0, "circles buffer must be 7 floats per circle");
            assert!(dl.circles.len() / 7 >= N, "must emit at least one circle per neuron");
            assert_eq!(dl.segments.len() % 8, 0, "segments buffer must be 8 floats per line");
            assert!(dl.circles.iter().all(|v| v.is_finite()) && dl.segments.iter().all(|v| v.is_finite()));
        }
    }
    #[test]
    fn tonic_spiking_fires_consistently() {
        let mut s = IzhikevichNetworkSim::new(800, 600, 1337);
        s.apply_preset("tonic_spiking");
        let (mut rate_sum, mut max_rate) = (0.0, 0.0f64);
        for _ in 0..200 {
            s.step(1.0 / 60.0);
            let r = s.firing_rate;
            assert!(r.is_finite() && (0.0..=1.0).contains(&r), "bad firing rate {r}");
            assert!(s.mean_v.is_finite() && s.sync_index.is_finite());
            rate_sum += r; max_rate = max_rate.max(r);
        }
        assert!(max_rate > 0.01, "peak firing rate too low: {max_rate}");
        assert!(rate_sum / 200.0 > 0.05, "mean firing rate too low: {}", rate_sum / 200.0);
        assert_eq!(s.steps, 200);
        let keys: Vec<String> = s.metrics().into_iter().map(|(k, _)| k).collect();
        for k in ["Firing Rate", "Sync Index", "Mean Voltage", "Steps"] {
            assert!(keys.iter().any(|x| x == k), "missing metric {k}");
        }
        assert!(s.metrics().iter().all(|(_, v)| !v.contains("NaN") && !v.contains("inf")));
        assert_eq!(s.primary_metric().map(|(k, _)| k), Some("Firing Rate".to_string()));
    }
    #[test]
    fn presets_have_distinct_dynamics() {
        let mut s = IzhikevichNetworkSim::new(800, 600, 1337);
        let mut run = |p: &str| {
            s.apply_preset(p);
            let mut rate_sum = 0.0;
            for _ in 0..90 {
                s.step(1.0 / 60.0);
                assert!(s.firing_rate.is_finite() && s.sync_index.is_finite() && s.mean_v.is_finite());
                assert!((0.0..=1.0).contains(&s.firing_rate) && (0.0..=1.0).contains(&s.sync_index));
                rate_sum += s.firing_rate;
            }
            (rate_sum / 90.0, s.sync_index)
        };
        let (tonic_r, _) = run("tonic_spiking");
        let (_, burst_s) = run("synchronized_burst");
        let (async_r, async_s) = run("asynchronous");
        let (_, chat_s) = run("chattering");
        let (fast_r, _) = run("fast_spiking");
        assert!(tonic_r > 0.1, "tonic rate too low: {tonic_r}");
        assert!(burst_s > 0.4, "synchronized burst should be highly synchronous: {burst_s}");
        assert!(chat_s > 0.2 && chat_s < burst_s, "chattering sync {chat_s} should sit between tonic and burst {burst_s}");
        assert!(async_s < 0.2, "asynchronous sync should be low: {async_s}");
        assert!(fast_r > 0.5 && fast_r > tonic_r + 0.1, "fast spiking rate {fast_r} vs tonic {tonic_r}");
        assert!(async_r > tonic_r + 0.03, "asynchronous rate {async_r} vs tonic {tonic_r}");
    }
    #[test]
    fn pointer_stimulates_neuron_and_raster_records_spike() {
        let mut s = IzhikevichNetworkSim::new(800, 600, 1337);
        s.apply_preset("tonic_spiking");
        for _ in 0..10 { s.step(1.0 / 60.0); }
        let (x0, y0, cell) = s.grid_layout(800.0, 600.0);
        s.pointer(PointerKind::Down, x0 + 0.5 * cell, y0 + 0.5 * cell, 1);
        assert!(s.v[0] >= 30.0, "pointer should depolarize neuron 0");
        s.step(1.0 / 60.0);
        assert_eq!(s.raster[RASTER_W - 1], 1, "stimulated neuron 0 should appear in raster");
        assert_eq!(s.spikes[0], 1.0, "stimulated neuron should flash");
        let mut dl = DrawList::default();
        assert!(s.render_drawlist(&mut dl, 800, 600));
        assert!(dl.segments.len() > 4 * 8, "raster strip should emit spike lines");
    }
}
