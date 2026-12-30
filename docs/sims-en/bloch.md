# Bloch Oscillations

**Category:** Quantum · **Default colormap:** copper

## What You See on Screen
The display is split horizontally. The lower three-quarters show a **kymograph** of the normalized probability density `|ψ(x, t)|² / max|ψ|²` over the last 96 frames (time moving upward). The upper quarter shows a **live amplitude envelope** `|ψ(x)|` centered on the vertical midpoint. The copper colormap spans `[0, 1]`.

Under a constant force, the wave packet sloshes back and forth periodically instead of accelerating without bound—Bloch oscillations in momentum space appear as a sinusoidal ribbon in the kymograph. With zero force and a periodic lattice, the packet undergoes breathing and band dispersion.

## Physical and Mathematical Mechanism
The simulator solves the time-dependent 1D Schrödinger equation for a complex wavefunction `ψ(x, t)` on a periodic ring of length `L = 64` with `N = 256` grid points (`Δx = 0.25`):

```
i ∂ψ/∂t = [−½ ∂²/∂x² + V₀ cos(2πx/a) − F·(x − L/2)] ψ
```

- `V₀` (`lattice_depth`): amplitude of the periodic cosine lattice with period `a` (`lattice_period`).
- `F` (`force`): constant Stark tilt linear in `x` (centered at `x = L/2`).
- Kinetic operator is diagonal in Fourier space with `k_m = m·2π/L` (`m ∈ [−128, 127]`), dispersion `½k²`.

Propagation uses **second-order Strang split-step Fourier**: a half potential kick `exp(−i V h / 2)` in real space, a full kinetic phase `exp(−i ½ k² h)` in Fourier space, and a second half potential kick. The effective step size is `h = clamp(dt_frame · time_scale · dt / 0.01, 1e-4, 0.05)`.

Initial state (`reset`): a normalized Gaussian wave packet centered at `x₀ = L/2` with width `σ = 3.0`, mean momentum `k₀ = 1.6`, and small seeded phase jitter `0.15·(rand − 0.5)`. Dragging horizontally on the viewport applies a momentum boost `k_shift = (x/width − 0.5) · 6.0` via `ψ → ψ · exp(i k_shift x)`.

## Controls
| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `force` | Force F | −2.0 – 2.0, step 0.01 | 0.35 | Constant linear tilt `−F x`; updates potential live |
| `lattice_depth` | Lattice Depth V₀ | 0.0 – 8.0, step 0.1 | 2.0 | Cosine lattice strength; updates potential live |
| `lattice_period` | Lattice Period a | 2.0 – 32.0, step 0.5 | 8.0 | Lattice spatial period (clamped ≥ 1.0); live |
| `dt` | Time Step dt | 0.001 – 0.05, step 0.001 | 0.01 | Base step scale; applies live |
| `time_scale` | Time Scale | 0.1 – 4.0, step 0.05 | 1.0 | Multiplies effective step `h`; applies live |
| `seed` | Seed | 1 – 9999, step 1 | 1337 | Seeds the initial wave-packet phase jitter |

### Presets
- **`bloch_oscillation` — Bloch Oscillation** (`F=0.35, V₀=2.0, a=8.0, dt=0.01, time_scale=1.0`): classic periodic center-of-mass sloshing at Bloch frequency `ω_B = F·a`.
- **`wannier_stark` — Wannier-Stark Ladder** (`F=0.8, V₀=3.5, a=6.0, dt=0.01, time_scale=1.0`): stronger tilt and deeper lattice producing sharp Wannier-Stark localization and rapid oscillation.
- **`band_transport` — Band Transport** (`F=0.15, V₀=0.8, a=12.0, dt=0.01, time_scale=1.2`): shallow lattice and weak force allowing quasi-free propagation and band dispersion.
- **`breathing_packet` — Breathing Packet** (`F=0.0, V₀=2.5, a=8.0, dt=0.01, time_scale=1.0`): zero force, pure lattice dynamics showing wave-packet spreading and breathing.
- **`landau_zener` — Landau-Zener** (`F=0.6, V₀=1.5, a=10.0, dt=0.008, time_scale=1.5`): faster step scale with moderate tilt and lattice for inter-band transition dynamics.

## Metrics and How to Read Them
- **Position (primary):** expectation value `<x> = Σ ρ_i x_i / Σ ρ_i` (wraps periodically on the ring). Traces the Bloch oscillation cycle.
- **Group Velocity:** mean momentum `<k> = Σ |ψ_k|² k / Σ |ψ_k|²` computed via FFT. Should oscillate sinusoidally in time under constant `F`.
- **Norm:** total probability `Σ |ψ_i|²`. Split-step unitary evolution keeps this near `1.000000`.
- **Energy:** expectation `<E> = ⟨½k²⟩ + ⟨V(x)⟩`; constant in a static potential (`d⟨E⟩/dt = 0`) and a diagnostic for numerical accuracy.
- **Steps:** number of split-step Fourier updates performed.

## Guided Experiments
1. **Bloch period vs. force.** Load `bloch_oscillation` and watch `Position` and `Group Velocity` oscillate. Change `force` to `0.7` (live). *Question: does halving the oscillation period match the prediction `T_B = 2π/(F·a)`?*
2. **Shallow vs. deep lattice.** Start from `breathing_packet` (`F = 0`), observe the packet breathe and spread. Then set `lattice_depth = 0.0` to recover free-particle dispersion, and compare with `V₀ = 5.0`. *Question: how does the lattice change the envelope's breathing frequency and spatial confinement?*
3. **Momentum kick via pointer drag.** Load `band_transport`, drag the pointer horizontally across the canvas to add `k_shift ∈ [−3, 3]`, and watch the wave packet move faster and disperse. *Question: why does `Group Velocity` jump while `Norm` stays `1.000000`?*

## Model Limitations
- Strictly 1D single-particle dynamics on a periodic ring; no spin, multi-band Bloch basis, collisions, or thermal dephasing.
- The linear potential `−F·(x − L/2)` is discontinuous across the periodic wrap boundary at `x = 0 / L`, an approximation on a finite ring.
- `Position` is a raw periodic coordinate, so wrap-around can create jumps when the packet crosses the ring seam.
- Each frame executes a single split-step update; changing `dt` or `time_scale` mid-run changes time pacing and accuracy without re-normalizing or re-seeding.
