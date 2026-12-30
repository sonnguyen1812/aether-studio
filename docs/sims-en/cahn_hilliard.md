# Cahn-Hilliard Phase Separation (`cahn_hilliard`)

## What You See on Screen

A 2D composition field on a periodic `64 × 64` grid upscaled to the canvas and rendered with the `copper` colormap. In `Composition c` view (fixed range `[-1, 1]`), bright and dark regions represent the two separating phases (`c ≈ +1` and `c ≈ -1`), evolving from fine fluctuations into droplets or interconnected domains. In `Chemical potential` view, the map auto-scales to the current `[min(μ), max(μ)]`, emphasizing interfaces and curvature. Left-dragging on the canvas paints phase `+1`; right-dragging erases toward `-1`.

## Physical and Mathematical Mechanism

The simulation solves the Cahn-Hilliard equation for a binary mixture with a double-well free energy:

- Governing equations: `dc/dt = M ∇² μ`, with chemical potential `μ = c³ - c - κ ∇² c`, where `M` is mobility and `κ` is interface gradient energy.
- Spectral semi-implicit integrator: the linear part is split as `c³ - c = (c³ - 2c) + c` and treated implicitly in Fourier space on the periodic `64 × 64` grid (`k² = kx² + ky²`, `kx, ky ∈ [-π, π)`):
  `ĉ^{n+1}(k) = [ĉ^n(k) - dt_sim · M · k² · FFT(c³ - 2c)] / [1 + dt_sim · M · k² · (1 + κ · k²)]`,
  with `dt_sim = clamp(dt · time_scale, 1e-4, 0.5)`. The `k = 0` mode is unchanged, so mean composition is conserved during stepping.
- Chemical potential field: for the `mu` view, `μ = c³ - c - κ · lap₅(c)` is computed with the periodic 5-point Laplacian `c(x±1,y) + c(x,y±1) - 4c`.
- Free energy and interface diagnostics: `Free Energy = Σ [0.25 (c² - 1)² + 0.5 κ |∇c|²]` with central differences `gx = 0.5(c_{x+1} - c_{x-1})`, `gy = 0.5(c_{y+1} - c_{y-1})`; `Interface Length = 0.5 Σ sqrt(gx² + gy²)`.
- Initial noise: uniform noise in `[-1, 1]`, smoothed 5 times with `0.5 c + 0.125 Σ_neighbors`, normalized to zero mean and RMS `amp`, then shifted to exact `mean_c`.

## Controls and Presets

`mean_c`, `noise`, and `seed` take effect when the field is initialized (`reset` or preset load). Changing `mobility`, `kappa`, `dt`, or `time_scale` acts live during stepping.

| Key | Label | Type / Range | Step | Default |
|---|---|---|---|---|
| `mobility` | Mobility M | range `0.1 .. 4.0` | `0.05` | `1.0` |
| `kappa` | Interface kappa (`κ`) | range `0.25 .. 4.0` | `0.05` | `1.0` |
| `mean_c` | Mean composition | range `-0.8 .. 0.8` | `0.05` | `0.0` |
| `noise` | Noise amplitude | range `0.0 .. 0.6` | `0.01` | `0.2` |
| `dt` | Time step | range `0.01 .. 0.2` | `0.01` | `0.1` |
| `time_scale` | Time scale | range `0.25 .. 4.0` | `0.25` | `1.0` |
| `view_mode` | View | `c` (Composition c), `mu` (Chemical potential) | — | `c` |
| `seed` | Seed | range `0 .. 9999` | `1` | `1337` |

Pointer paint uses a radius-3 Gaussian brush (`w = exp(-d² / 3)` for `d² ≤ 9`, periodic wrap): left-drag blends `c ← c(1 - w) + 1·w`; right-drag (`buttons & 2 != 0`, primary not held) blends toward `-1`.

| Preset ID | Name | `mean_c`, `noise`, `kappa`, `dt`, `time_scale` | Initial Field |
|---|---|---|---|
| `spinodal` | Spinodal Decomposition | `0.0`, `0.2`, `1.0`, `0.1`, `1.0` | Smoothed noise around `mean_c` |
| `droplets` | Droplets | `-0.35`, `0.04`, `1.0`, `0.1`, `1.0` | Background `-0.8` with 7 random disks (`r ∈ [4, 7)`) at `+0.8`, plus noise |
| `bicontinuous` | Bicontinuous | `0.0`, `0.15`, `1.5`, `0.1`, `1.0` | Smoothed noise around `mean_c` |
| `coarsening` | Coarsening | `0.0`, `0.2`, `2.0`, `0.15`, `2.0` | Smoothed noise around `mean_c` |
| `wetting` | Wetting Film | `-0.5`, `0.05`, `1.0`, `0.1`, `1.0` | Top/bottom 4 rows (`y < 4`, `y ≥ 60`) at `+0.8`, interior `-0.8`, plus noise |

All presets set `mobility = 1.0` and reset the field.

## Metrics

- **Free Energy**: discrete Ginzburg-Landau + gradient energy; decays monotonically as the mixture separates and coarsens.
- **Interface Length**: total perimeter proxy `0.5 Σ |∇c|`; rises during initial spinodal patterning, then declines during coarsening.
- **Mean Composition**: spatial average `⟨c⟩`, conserved by the spectral step.
- **Domain Count**: number of 4-connected periodic components with `c > 0`.
- **Steps**: number of `advance()` calls.

## Guided Experiments

1. **Spinodal decomposition and free-energy decay.** Load `spinodal` (`mean_c = 0`, `noise = 0.2`) and run 200–250 steps. Observe fine random speckle organize into `c ≈ ±1` domains while `Free Energy` falls, `Interface Length` grows, and `Mean Composition` stays near `0`.
2. **Coarsening and interface width.** Compare `bicontinuous` (`κ = 1.5`) with `coarsening` (`κ = 2.0`, `time_scale = 2.0`). Track `Domain Count` and `Interface Length` over time: why do small domains disappear and how does larger `κ` broaden interfaces?
3. **Droplets, wetting, and chemical potential.** Load `droplets` and left-drag a bridge between two droplets (or right-drag to carve one). Then load `wetting` and switch to `mu` view. How does the chemical potential field highlight the high-curvature droplet or wall interfaces?

## Model Limitations

- Fixed periodic `64 × 64` domain with a symmetric double-well `0.25(c² - 1)²` (equilibrium phases `c ≈ ±1`); no fluid flow, elasticity, or asymmetric free energy.
- `mean_c`, `noise`, and `seed` only apply on `reset()` / preset load; editing them mid-run does not rebuild the initial condition.
- Painting blends cells toward `±1` locally, so brush strokes add or remove total composition rather than conserving mass.
- `Domain Count` uses a fixed `c > 0` threshold, and the `mu` view uses a 5-point finite-difference Laplacian whereas time stepping uses spectral derivatives.
