# Special Relativity Doppler

**Category:** Relativity · **Default colormap:** copper

## What You See on Screen
A 2D laboratory frame (`[-1, 1]²` scaled to the viewport) with a bright pulsing **source** moving at speed `β = v/c` (yellow velocity arrow) and emitting expanding circular **light wavefronts** (`c = 0.85` screen units per lab second). The source bounces elastically off the box walls at `|x|, |y| = 0.82`.

- **Wavefronts / Doppler Map:** wavefront rings are coloured by their relativistic Doppler factor—redshifted (red) behind the source, neutral (green) sideways, blueshifted (blue) ahead—and bunch tightly in front of a fast-moving source. Short coloured rays fan out from the source to illustrate relativistic aberration. A 24-segment Doppler colour bar (`D ∈ [0.25, 4]`) sits at the bottom.
- **Aberration:** draws 24 beamed rays showing how rest-frame isotropic emission shifts forward into a cone in the lab frame.
- **Twin Clocks:** displays pale blue wavefront circles plus two corner clock dials—left blue (lab clock) and right orange (moving source's proper clock).

## Physical and Mathematical Mechanism
The simulator propagates wavefronts geometrically in the lab frame at constant speed `c = 0.85`. Every emission interval `1/emit_rate` (accumulated in `emit_acc`), a wavefront is recorded at `(x_src, y_src, t_emit, θ_emit)` and expands as a circle of radius `r = c·(t − t_emit)`. Old wavefronts fade once age exceeds `keep = min(1/(0.02 + damping), 3.0)` (capped at 512 rings).

Relativistic kinematics and optics:

```
γ = 1 / √(1 − β²),    D(β, θ) = 1 / [γ (1 − β cos θ)]
```

- `θ` is the photon angle relative to the source velocity at emission; `D > 1` forward (blueshift), `D < 1` backward (redshift). `doppler_rgb(D)` maps `u = clamp((0.9·ln D + 1)/2, 0, 1)` to red (`u=0`) → green (`u=0.5`) → blue (`u=1`).
- **Aberration rays:** rest-frame directions `φ'` are transformed via `cos φ_lab = (cos φ' + β)/(1 + β cos φ')`, `sin φ_lab = sin φ' / [γ(1 + β cos φ')]`, rotated by the source heading `angle`.
- **Time dilation:** each step advances `lab_clock += d` and `proper_clock += d/γ`, where `d = dt · time_scale`. Clock hands rotate at angular rate `2π·frequency`.

Clicking/dragging sets the source position and velocity direction radially from centre, with `β = clamp(r/0.75, 0.05, 0.95)`. The mouse wheel increments `β` by `0.03`.

## Controls
| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `beta` | Velocity β = v/c | 0.0 – 0.95, step 0.01 | 0.6 | Source speed as fraction of `c` |
| `emit_rate` | Emit Rate | 0.5 – 8.0, step 0.1 | 2.5 | Wavefronts emitted per unit lab time |
| `frequency` | Frequency | 0.2 – 4.0, step 0.1 | 1.0 | Source pulse rate and clock-hand speed |
| `damping` | Damping | 0.0 – 1.0, step 0.01 | 0.25 | Controls wavefront fade time `keep = min(1/(0.02+γ), 3)` |
| `time_scale` | Time Scale | 0.1 – 3.0, step 0.1 | 1.0 | Global lab-time multiplier |
| `view_mode` | View Mode | `wavefronts`, `doppler`, `aberration`, `clocks` | `wavefronts` | Selects visualization style |
| `seed` | Seed | 1 – 9999, step 1 | 42 | Stored simulation seed |

### Presets
- **`doppler_shift` — Doppler Shift** (`β=0.6, emit=2.5, f=1.0, damping=0.25, ts=1.0, wavefronts`): baseline red/blue-shifted wavefront view.
- **`relativistic_jet` — Relativistic Jet** (`β=0.92, emit=4.0, f=1.5, damping=0.15, ts=0.8, doppler`): near-light-speed beaming and strong forward bunching in the smoother Doppler map.
- **`twin_clock` — Twin Clock** (`β=0.8, emit=1.5, f=1.0, damping=0.3, clocks`): compares lab clock against time-dilated proper clock.
- **`aberration_cone` — Aberration Cone** (`β=0.75, emit=2.0, f=1.0, damping=0.25, aberration`): 24-ray forward-beaming cone.
- **`light_cone` — Light Cone** (`β=0.4, emit=3.5, f=1.2, damping=0.1, wavefronts`): lower-speed, denser wavefront pattern with slow fade.

## Metrics and How to Read Them
- **Doppler Factor (primary):** forward longitudinal Doppler factor `D_forward = 1/[γ(1 − β)] = √((1+β)/(1−β))`.
- **Gamma:** Lorentz factor `γ = 1/√(1 − β²)`; approaches `3.20` at `β = 0.95`.
- **Time Dilation:** running ratio `lab_clock / proper_clock`; converges to `γ` once clocks advance.
- **Wavefront Count:** number of active expanding rings currently retained.
- **Steps:** number of simulation frames elapsed.

## Guided Experiments
1. **Forward bunching vs. speed.** Load `doppler_shift` and watch the rings bunch ahead of the yellow arrow. Raise `beta` to `0.9` and compare `Doppler Factor` and `Gamma`. *Question: why does the forward Doppler factor grow as `√((1+β)/(1−β))` rather than remaining finite?*
2. **Twin-clock dilation.** Load `twin_clock` and watch the left (lab) clock hand outpace the right (proper) clock hand. Compare `Time Dilation` at `β = 0.8` with `β = 0.4` after a few seconds (note: reset or start fresh). *Question: does the ratio of clock rates match `γ`?*
3. **Aberration cone and pointer steering.** Load `aberration_cone` and observe the 24 rays concentrating along the velocity direction. Drag the source in a circle around the canvas to vary both heading and `β = r/0.75`. *Question: at what `β` does the aberration cone become noticeably narrow, and how does `Doppler Factor` change as you move inward?*

## Model Limitations
- Wavefronts expand in 2D at fixed `c = 0.85` and bounce inside a finite box; this is a kinematic geometric construction, not a covariant electromagnetic wave solver.
- Bouncing off the walls reflects velocity instantaneously without updating accumulated clocks or modelling turn-around acceleration in a single inertial frame.
- In the aberration view, rays are mapped using rest-frame angles against the instantaneous heading `angle`; `seed` is stored but does not affect the deterministic geometry.
- The `Damping` control is retention/fade lifetime rather than physical radiation damping.
