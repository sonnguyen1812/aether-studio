# Belousov–Zhabotinsky Reaction

**Simulation ID:** `bz_reaction` · **Category:** Chemistry · **Default Colormap:** `fire`

## 1. What You See on Screen

A 128 × 128 toroidal (periodic) reaction–diffusion medium rendered as a false-color scalar field. In the default **Both Fields** view, bright fiery bands sweep across the domain: these are autocatalytic excitation fronts (`u`) trailed by darker refractory wakes (`v`). Depending on the preset, the field displays rotating spiral waves, concentric target rings, fragmented turbulent patches, or broken wave segments whose free ends curl into counter-rotating spirals.

## 2. Physical and Mathematical Mechanism

The simulation integrates the two-variable Oregonator model of the Belousov–Zhabotinsky excitable chemical oscillator:

$$\frac{\partial u}{\partial t} = D_u \nabla^2 u + \frac{1}{\varepsilon}\left(u - u^2 - f v \frac{u - q}{u + q}\right), \qquad \frac{\partial v}{\partial t} = D_v \nabla^2 v + u - v$$

- `u` is the fast autocatalytic activator (e.g., HBrO₂ analogue); `v` is the slower inhibitor/bromide-like species that raises the excitation threshold and leaves a refractory wake.
- Local bistability between the resting state (`u = 0`, `v = 0`) and excited state drives wave propagation when `u` exceeds a threshold; `v` then accumulates and blocks immediate re-excitation until it decays.
- Diffusion `D_u > D_v` sets the wavefront width and propagation speed; a broken front tip curls because the convex tip lags behind the refractory-free concave side, producing a rotating spiral rotor.
- **Numerical method:** 5-point periodic finite-difference Laplacian, explicit Euler integration with 4 substeps per tick (`total = dt × time_scale × 4`, substep `h = min(total / 4, 0.08)`), fields clamped to `[0, 4]`.
- **Pointer interaction:** clicking/dragging writes a 3 × 3 patch at the cursor. Left click sets `u = 1.0` (nucleates excitation); right click sets `v = 0.8` (creates an inhibitor/refractory obstacle).

## 3. Controls and Presets

| Key | Label | Meaning | Range (Step) | Default |
|---|---|---|---|---|
| `feed_rate` | Feed Rate ε | Oregonator stoichiometric parameter `f` (labelled ε in UI) controlling excitability | 0.02–0.20 (0.005) | 0.08 |
| `epsilon` | Time Scale ε | Ratio of fast activator to slow inhibitor timescale | 0.005–0.08 (0.005) | 0.02 |
| `q_param` | Oregonator q | Small kinetic parameter setting resting threshold | 0.0005–0.01 (0.0005) | 0.002 |
| `diff_u` | Diffusion u | Activator diffusion coefficient `D_u` | 0.05–0.50 (0.01) | 0.20 |
| `diff_v` | Diffusion v | Inhibitor diffusion coefficient `D_v` | 0.0–0.20 (0.01) | 0.08 |
| `time_scale` | Time Scale | Global simulation speed multiplier | 0.1–3.0 (0.1) | 1.0 |
| `view_mode` | View Mode | `both` (`u + 0.6v`), `u` (activator), or `v` (inhibitor) | select | `both` |
| `seed` | Seed | RNG seed (changing resets the simulation) | 1–9999 (1) | 1337 |

**Presets:**
- `spiral_wave` (**Spiral Wave**): horizontal excited strip along the left half plus a graded inhibitor block in the lower-right quadrant to break the wavefront and initiate a spiral rotor.
- `target_waves` (**Target Waves**): circular excited disk of radius 6 at the center emitting concentric target waves.
- `turbulence` (**Turbulence**): spatially random `u ∈ [0, 1]` and `v ∈ [0, 0.5]` across the grid; depends on `seed`.
- `broken_wave` (**Broken Wave**): excited horizontal line at mid-height interrupted by two gaps (`x ∈ 40..52` and `76..88`) over a vertical `v` gradient; the free ends curl into spirals.
- `pacemaker` (**Pacemaker**): a single excited point (`u = 1`, `v = 0`) at the center nucleating outward propagation.

## 4. Metrics

- **Excited Fraction:** fraction of cells with `u > 0.5` (primary metric). Oscillates periodically as waves fill and clear the domain.
- **Mean Inhibitor:** spatial average of `v`; rises while fronts pass and relaxes as inhibitor decays.
- **Wave Speed:** exponentially smoothed (`0.8` previous + `0.2` new) analytic estimate `√(D_u / ε)` recorded at cells crossing `u` from `< 0.5` to `≥ 0.5`.
- **Steps:** number of completed simulation ticks.

## 5. Guided Experiments

1. **Rotor formation from a broken wave:** Load `broken_wave` and switch View Mode to `u`. Watch the two free ends of the horizontal segment curl into counter-rotating spirals. *Question:* Why do the two tips rotate in opposite directions?
2. **Pacemaker period vs. timescale:** Load `pacemaker`, then raise `epsilon` from `0.02` to `0.06` and lower `feed_rate` to `0.04`. Observe changes in Excited Fraction oscillation frequency and Wave Speed. *Question:* How does changing `ε` alter both the recovery time and the reported wave speed?
3. **Substrate perturbation:** Start `spiral_wave`, let a spiral establish, then right-click ahead of a wavefront to paint an inhibitor obstacle (`v = 0.8`). Observe whether the spiral survives, detaches, or breaks into multiple rotors. *Question:* What happens if you create two adjacent right-click blocks inside the refractory wake?

## 6. Model Limitations

- Simplified two-variable Oregonator omits full BZ chemical kinetics (bromous acid, cerium/ferroin redox steps) and any 3D volume.
- Fixed 128 × 128 periodic domain with explicit Euler integration and hard `[0, 4]` clamping; large `time_scale` or tiny `epsilon` can hit the `h = 0.08` cap and lose accuracy.
- The Wave Speed readout is an analytic front-speed estimate `√(D_u/ε)` rather than a directly tracked front displacement.
- The `seed` parameter only affects the `turbulence` preset; other presets are deterministic.
