# Izhikevich Spiking Network (`izhikevich_network`)

## 1. What You See on Screen
A centered 10×10 grid of 100 circular neuron indicators. Excitatory neurons are colored warm orange and inhibitory neurons cool blue/cyan, each brightening according to its normalized membrane activity `act = clamp((v + 70) / 100, 0, 1)`. Neurons that have spiked recently flash bright cream (`[1.0, 0.92, 0.7]`).

## 2. Physical & Mathematical Mechanism
The network integrates 100 uncoupled-state Izhikevich neurons with the quadratic integrate-and-fire equations from the metadata:

```
v' = 0.04v² + 5v + 140 − u + I(t),   u' = a(bv − u)
if v ≥ 30 mV: v ← c, u ← u + d
```

On reset, each neuron is assigned excitatory (`rng < excitatory_ratio`) or inhibitory status with randomized parameters:
- **Excitatory**: `a = 0.02`, `b = 0.2`, `c ∈ [-65, -50]`, `d ∈ [2, 8]`.
- **Inhibitory**: `a ∈ [0.02, 0.10]`, `b ∈ [0.20, 0.25]`, `c = -65`, `d = 2`.

Initial state is `v_i ∈ [-70, -60]`, `u_i = b_i v_i`. Each step uses a fixed explicit Euler increment (`dv`, `du` scaled by `0.5`, ignoring `dt`) with per-neuron uniform noise `I(t) = input_current + (rng − 0.5)·2·noise`. When a neuron reaches `v ≥ 30`, it resets to `(c, u + d)` and emits an instantaneous all-to-all spike: every other neuron `j ≠ i` receives `Δv_j = coupling · sign · 2.0` (`+1` excitatory, `−1` inhibitory), clamped to `[-90, 40]`. Spike indicators decay by `×0.9` per step. Clicking the canvas forces the selected neuron's voltage to `30 mV`.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `excitatory_ratio` | Excitatory Ratio | 0.5–0.95 (0.05) | 0.8 | Probability a neuron is excitatory on reset |
| `input_current` | Input Current | 0.0–15.0 (0.5) | 5.0 | Constant baseline drive `I` added to every neuron |
| `noise` | Noise | 0.0–5.0 (0.1) | 1.0 | Amplitude of uniform per-step input noise |
| `coupling` | Synaptic Coupling | 0.0–2.0 (0.05) | 0.5 | Strength of all-to-all spike kicks (`±2·coupling`) |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Stored control (fixed Euler increment currently ignores it) |
| `seed` | Seed | 1.0–9999.0 (1.0) | 1337.0 | PRNG seed for neuron types, parameters, and noise; resets |

**Presets** (currently stub presets—each sets the label and resets the network using the current control values):
- `tonic_spiking` — Tonic Spiking
- `synchronized_burst` — Synchronized Burst
- `asynchronous` — Asynchronous
- `chattering` — Chattering
- `fast_spiking` — Fast Spiking

## 4. Metrics & How to Read Them
- **Firing Rate** (primary): fraction of the 100 neurons that crossed threshold during the current step (`fired / 100`).
- **Sync Index**: `min(2 × spike_fraction, 1.0)`, where `spike_fraction` is the fraction of neurons whose decaying spike indicator (`×0.9` per step, staying above `0.5` for about 7 steps) is still active; values near `0` indicate dispersed firing, near `1` strong population bursts.
- **Mean Voltage**: average membrane potential `v` across all 100 neurons (mV).
- **Steps**: number of frames stepped since reset.

## 5. Guided Experiments
1. **Drive-dependent onset.** Start with `input_current = 0`, `noise = 0.5`, `coupling = 0`. Raise `input_current` in steps toward `5` and `10`. Observe when the grid first flashes cream and `Firing Rate` jumps above zero. *Question:* What rheobase-like threshold in `input_current` triggers regular spiking in the excitatory population?
2. **Excitation–inhibition balance.** Set `input_current = 5`, `noise = 1`, `coupling = 0.5`, and sweep `excitatory_ratio` from `0.5` to `0.95`. *Question:* How do `Firing Rate`, `Sync Index`, and `Mean Voltage` change as inhibition is removed?
3. **Coupling and synchronization.** Fix `noise = 0.2`, `input_current = 5`, and raise `coupling` from `0.0` to `1.5` (or `2.0`). Watch for simultaneous flashes across the 10×10 grid. *Question:* Does increasing `coupling` increase `Sync Index`, and does click-injecting a spike on the left side of the grid trigger a cascade?

## 6. Model Limitations
This simulation is currently a stub (`izhikevich_network.rs` notes "stub to be expanded"): all five presets reset to the same parameter distribution rather than configuring distinct neuron types, `time_scale` is not applied in `step`, and integration uses a fixed `0.5` explicit Euler step independent of frame `dt`. Synapses are instantaneous, all-to-all, and homogeneous (`coupling × sign × 2`), with no synaptic delay, plasticity, or spatial topology; spike accumulation depends on neuron iteration order.
