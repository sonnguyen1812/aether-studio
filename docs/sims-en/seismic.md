# 2D Seismic Elastic Waves

**Category:** Geophysics · **ID:** `seismic` · **Default colormap:** `copper`

## 1. What You See on Screen

A 2D cross-section of an elastic medium displays propagating seismic waves as bright copper-to-white bands on a dark background. The display plots the velocity magnitude `|v| = sqrt(vx² + vy²)` with a square-root contrast stretch, normalized each frame to the current peak velocity. Near the source you see concentric P-wave and slower S-wave fronts; at material interfaces (a horizontal crust boundary or a low-velocity basin ellipse) you see reflected and refracted waves, and the top edge acts as a free surface where waves bounce and generate surface motion. Clicking or dragging anywhere injects a Gaussian stress pulse at the cursor.

## 2. Physical and Mathematical Mechanism

The simulation solves the 2D P-SV elastodynamic equations in velocity-stress form on a staggered finite-difference grid:

```
ρ ∂v/∂t = ∇·σ,    ∂σ/∂t = λ(∇·v)I + μ(∇v + ∇vᵀ)
```

with density `ρ = 1` (absorbed into the units of `σ`). Lamé parameters are derived from the chosen wave speeds: `μ = vs²` and `λ = max(vp² − 2μ, 0)`, giving `vp = sqrt((λ + 2μ)/ρ)` and `vs = sqrt(μ/ρ)`. The effective `vs` is clamped to `[0.35·vp, 0.68·vp]` to keep the Poisson ratio physically positive.

- **Staggered-grid updates:** velocities `vx, vy` and normal/shear stresses `sxx, syy, sxy` live on half-cell-shifted grids. Each substep updates `vx`, `vy` from stress differences, then `sxx`, `syy`, `sxy` from velocity differences.
- **Free surface:** the top row `j = 0` uses a mirror boundary `dsyy = 2·syy` and sets `sxy = 0` along the top row, producing a traction-free surface.
- **Absorbing boundaries:** a sponge layer of width `clamp(min(w,h)/10, 10, 24)` cells wraps the left, right, and bottom edges, applying a quadratic damping profile `1/(1 + σ·dt)` with `σ_max = 10·vp_eff·max(layer_contrast, 1)/margin`.
- **Material layout:** for layered presets, rows with `y ≥ layer_depth·h` multiply `vp` and `vs` by `layer_contrast`. For `basin`, an ellipse centered at `(0.5w, 0.24h)` with radii `(0.23w, 0.22h)` above the layer boundary is slowed to `0.42×` speeds. `earthquake` and `lamb` are homogeneous.
- **Source injection:** a Gaussian stress pulse adds `g` to `sxx, syy` and `shear·g` to `sxy`, with `g = amp·exp(−r²/(2σ²))`, `σ = max(radius, 2.5)`, `radius = max(0.025·min(w,h), 5)`, and `amp = 1.2·source_strength`. `fault` injects 21 pulses along a diagonal segment from `(fx, 0.08h)` to `(fx + 0.04h, 0.50h)` plus a center pulse.
- **Time stepping:** `sub_dt = min(dt, CFL)` with `CFL = 0.55 / (vp_max·√2)`, and `1–8` substeps per frame according to `time_scale`. Global velocity damping applies the factor `1/(1 + damping·sub_dt)` each substep.

## 3. Controls and Presets

| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `preset` | Preset | 5 options | `earthquake` | Selects scenario and resets |
| `source_strength` | Source Strength | 0.2–5.0 / 0.1 | 1.5 | Amplitude of injected stress pulse |
| `vp` | P-Wave Speed | 60–240 cell/s / 5 | 140 | Primary-wave speed in top layer |
| `vs` | S-Wave Speed | 35–150 cell/s / 5 | 80 | Shear-wave speed (clamped to `0.35–0.68·vp`) |
| `layer_depth` | Layer Depth | 0.15–0.85 / 0.02 | 0.45 | Fractional height of lower-layer boundary |
| `layer_contrast` | Layer Contrast | 0.4–2.2 / 0.05 | 1.7 | Speed multiplier below `layer_depth` |
| `damping` | Damping | 0–1.5 1/s / 0.02 | 0.08 | Global velocity damping rate |
| `dt` | Substep dt | 0.0005–0.005 s / 0.0005 | 0.002 | Requested substep (clamped by CFL) |
| `time_scale` | Time Scale | 0.1–3.0 / 0.05 | 1.0 | Multiplier on per-frame elapsed time |
| `seed` | Seed | 1–9999 / 1 | 1337 | Jitters source position; resets sim |
| `reset` | Reset | Button | — | Clears fields, rebuilds material, re-injects source |

**Presets:**
- `earthquake` — **Earthquake Point Source:** homogeneous medium, source at `(0.5w, 0.48h)` with `source_strength 1.5, vp 140, vs 80, damping 0.08`.
- `layered` — **Layered Crust:** fast lower half-space (`layer_depth 0.45, layer_contrast 1.7`), source at `(0.5w, 0.28h)`, `damping 0.06`.
- `basin` — **Basin Amplification:** slow ellipse near the surface plus fast basement (`layer_depth 0.6, layer_contrast 1.8`), source at left surface `(0.18w, 0.24h)`, `source_strength 1.8, vp 150, vs 86, damping 0.04`.
- `fault` — **Fault Rupture:** diagonal line of 21 pulses (`layer_depth 0.5, layer_contrast 1.6`), `source_strength 1.7, damping 0.05`.
- `lamb` — **Lamb's Problem:** homogeneous half-space, shallow surface source at `(0.5w, 3)`, `source_strength 1.6, layer_contrast 1.0, damping 0.02`.

## 4. Metrics and How to Read Them

- **Max Amplitude:** peak velocity magnitude `|v|` anywhere on the grid. Spikes when a pulse is injected or focuses at a boundary, then decays via damping and sponge absorption.
- **Energy:** grid-average of `0.5·(vx²+vy²) + 0.005·(sxx²+syy²+2·sxy²)`. Watch it drop as waves leave through the sponge; trapped energy in a basin decays more slowly.
- **P Front Radius / S Front Radius:** `min(vp_eff·time, diag)` and `min(vs_eff·time, diag)` in cells, where `diag = 0.5·√(w²+h²)`. They show the expected direct-wave arrival radius; the ratio `P/S ≈ vp/vs`.
- **Layers:** number of distinct material zones built (1, 2, or 3).
- **Steps:** cumulative substeps executed.

## 5. Guided Experiments

1. **P vs. S arrival speed.** Select `earthquake`, set `damping = 0.0`, `layer_contrast = 1.0`, then step forward from reset. Observe the outer fast P ring and inner S ring. *Question: does the gap between the two rings grow at the rate predicted by `P Front Radius − S Front Radius`?*
2. **Free-surface Lamb problem.** Select `lamb` and step while watching the top edge. Compare the horizontal surface wave with the deeper body waves. *Question: why does the source at `y = 3` generate a strong horizontal ripple along the free surface?*
3. **Basin trapping.** Select `basin`, set `damping = 0.02`, and watch the slow ellipse in the upper center after the initial pulse hits it. Then raise `layer_contrast` to `2.2`. *Question: how does the impedance jump at the basement change the reflected wave and the duration of shaking inside the basin?*

## 6. Model Limitations

This is a 2D P-SV plane-strain model with unit density and no out-of-plane motion; it omits 3D geometric spreading, realistic attenuation (`Q`), finite-fault rupture dynamics, gravity, and nonlinear soil behavior. The top free surface is idealized, and the sponge absorbs most energy only at the left, right, and bottom boundaries. Changing wave speeds or layer parameters rebuilds the material grid in place without resetting existing wavefields.
