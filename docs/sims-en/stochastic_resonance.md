# Stochastic Resonance (`stochastic_resonance`)

## What You See on Screen

A vector-drawn two-panel view. The upper region plots the double-well potential `V(x) = barrier · (x² - 1)²` for `x ∈ [-2.4, 2.4]` with particles arranged in horizontal lanes near the well floor, each with a short horizontal position trail. Particles in the right well (`x ≥ 0`) are cyan; particles in the left well (`x < 0`) are orange. The lower region is a scrolling time-series plot showing the periodic driving force (amber) and ensemble mean position `mean_x` (light cyan) over the last 120 outer steps. Clicking or scrolling left/right of center kicks all particle velocities toward that side.

## Physical and Mathematical Mechanism

An ensemble of independent, identical particles moves in a 1D driven double-well potential with linear damping and additive white Gaussian noise:

- Potential and force: `V(x) = barrier · (x² - 1)²` (with `x0 = 1`), tilted by the drive term `-drive_amp · x · cos(2π · drive_freq · t)`. The resulting force is `f = -4 · barrier · x · (x² - 1) + drive_amp · cos(2π · drive_freq · t) - damping · v`.
- Langevin dynamics: `dx/dt = v`, `dv/dt = f + sqrt(2 · noise) · ξ(t)` integrated with semi-implicit Euler–Maruyama per substep `h`:
  `v ← clamp(v + f·h + sqrt(2 · noise · h)·N(0,1), -25, 25)`, `x ← clamp(x + v·h, -4.0, 4.0)` (force evaluates `x` clamped to `[-3.5, 3.5]`).
- Time stepping: `dt_eff = clamp(dt, 0, 0.05) · time_scale`, split into `sub = clamp(ceil(dt_eff / 0.008), 1, 8)` substeps `h = dt_eff / sub`.
- Initial ensemble: `particle_count` particles initialized in alternating wells at `x = ±(0.65 + 0.3 u)` (`u ∈ [0, 1)`) with `v = 0.15 N(0,1)`.
- Switching and synchronization: a switch is counted whenever `x` crosses `0` between substeps. Each outer step accumulates `|Σ well_i| / N` (fractional well imbalance in `[0, 1]`), averaged over steps for the **Synchronization** metric.

## Controls and Presets

Changing `particle_count` resets the ensemble. Changing `seed` resets the xorshift64* RNG.

| Key | Label | Type / Range | Step | Default |
|---|---|---|---|---|
| `drive_amp` | Drive Amplitude | range `0.0 .. 3.0` | `0.05` | `0.9` |
| `drive_freq` | Drive Frequency | range `0.05 .. 2.0` | `0.01` | `0.35` |
| `noise` | Noise | range `0.0 .. 1.5` | `0.01` | `0.25` |
| `barrier` | Barrier | range `0.2 .. 4.0` | `0.05` | `1.0` |
| `damping` | Damping | range `0.05 .. 2.0` | `0.01` | `0.25` |
| `particle_count` | Particles | range `120 .. 300` | `10` | `180` |
| `trail_length` | Trail Length | range `4 .. 40` | `1` | `18` |
| `time_scale` | Time Scale | range `0.1 .. 4.0` | `0.05` | `1.0` |
| `seed` | Seed | range `1 .. 9999` | `1` | `1337` |

Pointer `Down` / `Move` / `Wheel` (with `buttons != 0`) kicks every particle by `dir · kick · (0.5 + 0.5 u)`, where `dir = -1` on the left half of the canvas and `+1` on the right half, and `kick = 3.5` on press/drag or `1.5` on wheel.

| Preset ID | Name | `drive_amp`, `drive_freq`, `noise`, `barrier`, `damping` |
|---|---|---|
| `stochastic_resonance` | Stochastic Resonance | `0.9`, `0.35`, `0.25`, `1.0`, `0.25` |
| `bistable_switch` | Bistable Switch | `1.4`, `0.2`, `0.15`, `0.8`, `0.3` |
| `periodic_escapes` | Periodic Escapes | `1.8`, `0.15`, `0.08`, `1.0`, `0.2` |
| `kramers_escape` | Kramers Escape | `0.0`, `0.2`, `0.75`, `1.5`, `0.4` |
| `synchronization` | Synchronization | `1.5`, `0.3`, `0.35`, `0.9`, `0.35` |

## Metrics

- **Switching Rate**: total well crossings per particle ensemble per unit time, `switches / max(time, 0.01)` (`/s`).
- **Mean Position**: ensemble average `⟨x⟩`; oscillates around `0` in resonance and stays near `0` in symmetric free runs.
- **Synchronization**: time-averaged `|Σ well_i| / N` across outer steps (`0` = evenly split between wells, `1` = all particles in one well).
- **Energy**: ensemble mean `0.5 v² + barrier · (x² - 1)²`.
- **Steps**: number of outer `step()` calls.

## Guided Experiments

1. **Kramers escape vs noise.** Load `kramers_escape` (`drive_amp = 0`, `noise = 0.75`, `barrier = 1.5`). Sweep `noise` from `0.05` to `1.2` and record `Switching Rate` and `Energy`. Why does the switching rate jump sharply with noise while `Mean Position` remains near zero?
2. **Noise-tuned synchronization.** Load `stochastic_resonance` and test `noise = 0.02`, `0.25`, and `1.2`. Compare `Synchronization` and how closely the cyan `mean_x` trace tracks the amber drive waveform. Which noise level gives the clearest periodic tracking, and why does excessive noise degrade it?
3. **Deterministic coherent flips.** Load `periodic_escapes` (`drive_amp = 1.8`, `noise = 0.08`) and watch the orange/cyan particle lanes flip together. Then lower `drive_amp` to `0.5` and observe whether the drive can still tilt particles across the barrier.

## Model Limitations

- Particles are non-interacting and identical; there is no coupling, spatial distribution, or varying barrier per particle.
- Fixed unit mass and unit well location `x0 = 1`; positions and velocities are clamped (`[-4, 4]` and `[-25, 25]`) and noise is simple additive Gaussian white noise.
- The upper potential curve shows the static double well `V(x)` without tilting by the instantaneous drive force, and the bottom plot retains only the last 120 outer steps.
- Presets update only the five dynamical parameters (`drive_amp`, `drive_freq`, `noise`, `barrier`, `damping`) and do not reset `particle_count`, `trail_length`, or `time_scale`.
