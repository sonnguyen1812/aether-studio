# FitzHugh–Nagumo Excitable Medium (`fitzhugh_nagumo`)

## 1. What You See on Screen
A full-canvas `fire`-colormap heatmap of the 96×96 excitable tissue grid, upsampled with nearest-neighbor sampling. By default the `v` view maps `v + 1.5` onto `[0, 3.5]`, so resting tissue (`v = −1`) appears dark and excited wavefronts (`v > 0`) glow bright yellow-white. Switching `view_mode` to `w` or `both` shows the slower recovery variable or a blended overlay.

## 2. Physical & Mathematical Mechanism
The simulation integrates the two-variable FitzHugh–Nagumo reaction–diffusion PDE from the metadata on a 96×96 grid with periodic boundaries:

```
∂v/∂t = v − v³/3 − w + D∇²v + I,   ∂w/∂t = ε(v + β − γw)
```

The spatial coupling is a 5-point periodic finite-difference Laplacian `D(v_{x−1,y} + v_{x+1,y} + v_{x,y−1} + v_{x,y+1} − 4v_{x,y})` scaled by `diffusion` (`D`). Forward explicit Euler advances all 9,216 sites simultaneously with `h = min(dt · time_scale · 4.0, 0.4)`, clamping `v ∈ [-3, 3]` and `w ∈ [-2, 3]`. Only in the `periodic` preset is an extra global sinusoidal forcing `pulse = 0.25 sin(0.4 · steps)` added to `I`.

Pointer interaction writes a 4×4 block (wrapping across the periodic grid): a left click or drag sets `v = 1.5` (local excitation), while a right-button drag (`buttons & 2`) sets `w = 1.5` (local refractory/block).

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `stimulus` | Stimulus Current I | 0.0–1.0 (0.02) | 0.3 | Uniform baseline excitatory current `I` |
| `epsilon` | Recovery ε | 0.01–0.3 (0.01) | 0.08 | Timescale separation of recovery variable `w` |
| `beta` | Threshold β | 0.0–1.5 (0.05) | 0.7 | Shifts the `v`-nullcline / resting threshold |
| `gamma` | Recovery γ | 0.2–2.0 (0.05) | 0.8 | Decay rate of recovery variable `w` |
| `diffusion` | Diffusion D | 0.05–1.0 (0.05) | 0.3 | Spatial diffusion coefficient `D` |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Multiplier on integration step per frame |
| `view_mode` | View Mode | 3 select options | `v` | Display `v` (Membrane v), `w` (Recovery w), or `both` |
| `seed` | Seed | 1.0–9999.0 (1.0) | 1337.0 | PRNG seed for `periodic` initial noise; resets |

**Presets** (each fills `v = −1, w = 0` first):
- `traveling_pulse` — Traveling Action Potential: columns `x = 0, 1` initialized to `v = 1.5, 0.8`; wave sweeps periodically rightward.
- `spiral_wave` — Spiral Wave: vertical centerline `x = 48` seeded with `v = 1.5` above center and `v = −1` below (`w = 0.4`); broken front curls into a rotor.
- `periodic` — Periodic Oscillation: sets `stimulus = 0.45`, randomizes `v ∈ [-0.8, -0.5]` with `w = 0.1`, and enables the global `0.25 sin(0.4·steps)` pulse.
- `quiescent` — Quiescent: uniform resting state `v = −1, w = 0` (no initial excitation).
- `depressed` — Depressed / Refractory: uniform `v = −1.2, w = 0.6`; elevated recovery suppresses wave propagation.

## 4. Metrics & How to Read Them
- **Excited Fraction** (primary): fraction of grid sites with `v > 0.0`; rises as wavefronts sweep the tissue and drops in refractory tails.
- **Mean Recovery**: spatial average of `w` across all 9,216 sites; tracks accumulated refractoriness behind passing pulses.
- **Steps**: frames stepped since reset.

In `view_mode = both`, the front appears as a bright band while the trailing refractory zone shows as a dimmer elevated region in `w`.

## 5. Guided Experiments
1. **Pulse propagation and refractory tail.** Start from `traveling_pulse` with `diffusion = 0.3`, `view_mode = "both"`, and watch the wave wrap around the periodic box. Switch `view_mode` to `w` to see the recovery wake. *Question:* How does the wave speed change when `diffusion` is raised from `0.1` to `0.8`?
2. **Spiral rotor formation.** Select `spiral_wave` and observe the broken wavefront curl into a sustained spiral. Try changing `epsilon` from `0.08` to `0.03` or `0.2`. *Question:* Does slower recovery (`epsilon = 0.03`) change the spiral rotation period or cause the wave to break up?
3. **Excitability threshold and blocking.** Select `quiescent` and left-click once on the canvas to launch a wave; repeat with `beta = 1.2` or `depressed`. Then use a right-button drag to write a refractory strip (`w = 1.5`) ahead of an incoming pulse. *Question:* Under what `beta`/`gamma` values does a single click fail to ignite a propagating wave, and can the refractory strip extinguish the pulse?

## 6. Model Limitations
This simulation is currently a stub (`fitzhugh_nagumo.rs` notes "stub to be expanded"). Integration uses explicit Euler, whose stability requires the combined reaction and diffusion step `h·(D·4 + reaction)` to stay bounded; large `diffusion` combined with high `time_scale` (up to `h = 0.4`) can overshoot or oscillate numerically despite the `v`/`w` clamps. The medium is isotropic and homogeneous (except for pointer-written patches), with periodic boundaries and no external tissue geometry or noise beyond the `periodic` preset's initial condition.
