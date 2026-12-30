# Chladni Plate Modes

## 1. What You See on Screen
A top-down 2D vibrating plate rendered in the `copper` colormap, where brightness represents local modal displacement `u(x, y)` (zero crossings appear as dark nodal lines). Overlaid on the plate are up to 6,000 cream-colored sand grains (`[245, 228, 190]`) that start scattered and migrate along the displacement gradient until they settle onto the nodal lines.

## 2. Physical & Mathematical Mechanism
- **Plate eigenmode equation:** `∇⁴u = k⁴u`, with modal shape `ψ = sin(mπx)sin(nπy)` (rectangular) or `J_m(kr)cos(mθ)` (circular).
- **Rectangular mode:** `ψ1 = sin(mπx) sin(nπy)` on normalized coordinates `x, y ∈ [0, 1]`. When `superposition > 0`, a second mode `ψ2 = sin((m+1)πx) sin((n+1)πy)` (capped at order 14) is mixed as `(ψ1 + s·ψ2) / (1 + s)`.
- **Circular mode:** Within radius `r < 1` from plate center, radial Bessel functions `J_m(k1 r)` and `J_{m+1}(k2 r)` are precomputed into a 512-sample lookup table using `k_{m,n}` from a large-order asymptotic root estimate, then multiplied by `cos(mθ)` (plus `s·J_{m+1}(k2 r)cos((m+1)θ)` for superposition).
- **Sand transport:** Each particle samples `u` and finite-difference gradient `∇u` (`ε = 0.003`) and accelerates by `-u ∇u`, a gradient-descent force driving grains from antinodes (`|u|` large) toward nodal lines (`u = 0`). Velocity is damped each step by `0.88 - 0.10·damping` (clamped `[0.5, 0.95]`), with force gain `20(1 - 0.65·damping)(0.5 + 0.5·time_scale)`.
- **Drive oscillation:** The driving phase advances at `2π·frequency·dt·time_scale`; `drive_amp = (0.4 + 0.6(1 - damping) + pointer_boost)(0.85 + 0.15·cos(phase))`, clamped `[0.05, 2.5]`. `pointer_boost` decays exponentially at rate `0.6 + 3·damping`.
- **Interaction:** Clicking or dragging injects a local `pointer_boost` (+0.8, max 2.0) and radially repels nearby sand (`d² < 0.015`). Mouse wheel shifts `frequency` by ±0.2 Hz.

## 3. Controls & Presets
| Key | Label | Range / Options | Step | Default |
|---|---|---|---|---|
| `mode_m` | Mode m | 1–12 | 1 | 3 |
| `mode_n` | Mode n | 1–12 | 1 | 4 |
| `shape` | Plate Shape | `rect` (Rectangular), `circle` (Circular) | — | `rect` |
| `frequency` | Drive Freq | 0.2–4.0 Hz | 0.05 | 1.2 Hz |
| `damping` | Damping | 0.0–1.0 | 0.02 | 0.15 |
| `superposition` | Superposition | 0.0–1.0 | 0.05 | 0.0 |
| `sand_particles` | Sand Particles | 200–6000 | 100 | 2400 |
| `time_scale` | Time Scale | 0.1–3.0 | 0.05 | 1.0 |
| `seed` | Seed | 1–9999 | 1 | 1337 |

**Presets:**
- `rectangular` (Rectangular Modes): `rect`, m=3, n=4, freq=1.2 Hz, damping=0.15, superposition=0.0, 2400 grains.
- `square` (Square Symmetry): `rect`, m=4, n=4, freq=1.6 Hz, damping=0.12, superposition=0.0, 2600 grains.
- `circular` (Circular Plate): `circle`, m=3, n=4, freq=1.4 Hz, damping=0.15, superposition=0.0, 2400 grains.
- `superposition` (Superposition): `rect`, m=3, n=5, freq=1.8 Hz, damping=0.10, superposition=0.55, 3000 grains.
- `high_freq` (High-Frequency Sand): `rect`, m=7, n=9, freq=3.2 Hz, damping=0.08, superposition=0.25, 5000 grains.

## 4. Metrics & How to Read Them
- **Mode:** Active plate geometry and mode indices `(m, n)` (`Rect (3, 4)` or `Circ (3, 4)`).
- **Frequency:** Driving frequency in Hz; controls phase oscillation and wheel-tunable response.
- **Nodal Fraction:** Percentage of field cells with `|u| < 0.08`. Rises as `(m, n)` increase because more nodal lines span the plate.
- **Sand Concentration:** Percentage of sand grains with `|mode_field| < 0.18`. Starts low (~15–25%) and climbs toward 80–95% as grains collect on nodal lines.
- **Plate Energy (primary):** Mean squared field amplitude scaled by `drive_amp²`; tracks how strongly the plate is driven (higher with low damping or pointer boost).

## 5. Guided Experiments
1. **Nodal focusing with damping:** Load `rectangular`, set `time_scale = 2.0`, and watch for ~10 seconds. Observe `Sand Concentration` climb as grains leave antinodes. Then raise `damping` to 0.8 — how does `Plate Energy` and the settling rate change?
2. **Symmetry and degeneracy:** Compare `rectangular` (3, 4) with `square` (4, 4) at `superposition = 0`. What happens to the nodal pattern when `m = n` versus `m ≠ n`, and how does `Nodal Fraction` respond?
3. **Broken symmetry:** Load `superposition` (s = 0.55) and vary `superposition` from 0.0 to 1.0. Observe how mixing `(m+1, n+1)` tilts and bends the nodal lines — can grains still find a single well-defined nodal network?

## 6. Model Limitations
- The plate field is evaluated analytically rather than by time-stepping a full biharmonic PDE, so there are no transient bending waves or eigenfrequency spectrum coupling.
- Circular modes use a 1st-order asymptotic Bessel root estimate and linear LUT interpolation, which introduces small error at high orders `m, n`.
- Sand grains are non-interacting point particles with artificial speed clamps and do not collide or pile up physically; `frequency` drives only visual oscillation and gain rather than resonant eigenfrequencies.
