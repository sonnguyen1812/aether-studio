# 1D Euler Shock Tube (`shock_tube`)

## What You See on Screen

A split view rendered with the `copper` colormap. The upper two-thirds shows a space-time **density kymograph**: horizontal position `x ∈ [0, 1]` across 256 cells, with older history rows toward the bottom and the newest state at the top (up to 192 recorded rows). The lower third displays a live bar-style **density waveform** `ρ(x)` scaled to `peak = max(1.05 · max_ρ, 0.5)`. You can click or drag horizontally on the canvas to inject a localized Gaussian pressure pulse.

## Physical and Mathematical Mechanism

The solver integrates the 1D compressible Euler equations in conservative form:

- Conservation law: `∂U/∂t + ∂F(U)/∂x = 0`, with state `U = [ρ, ρu, E]`, physical flux `F = [ρu, ρu² + p, u(E + p)]`, and ideal-gas equation of state `p = (γ - 1)(E - ρu²/2)` and sound speed `c = sqrt(γ p / ρ)`.
- Initial state: cells `i < 128` hold `(left_rho, left_p)` and cells `i >= 128` hold `(right_rho, right_p)`, with zero initial velocity `u = 0` and `E = p / (γ - 1)`.
- Numerical flux: HLL approximate Riemann solver at every interface `i = 0..=256` (with zero-order extrapolated boundary states), using wave-speed bounds `s_L = min(u_L - c_L, u_R - c_R)` and `s_R = max(u_L + c_L, u_R + c_R)`:
  `F_HLL = (s_R F_L - s_L F_R + s_L s_R (U_R - U_L)) / (s_R - s_L)`.
- Update and positivity: explicit finite-volume update `U_i ← U_i - (h / DX)(F_{i+1} - F_i)` on `N = 256` cells over `L = 1.0` (`DX = 1/256`), clamping `ρ ≥ 1e-8` and `E ≥ 0.5 ρu² + 1e-8`.
- CFL substepping: each `step(dt)` runs `n_sub = clamp(round(dt · 60 · time_scale), 1, 8)` outer steps. Each outer step caps `h ≤ 0.4 · DX / max(|u| + c)`, splits `dt` into `n = clamp(ceil(dt / h), 1, 16)` uniform substeps `h_s = dt / n`, and advances `time += dt`.

## Controls and Presets

Changing `left_rho`, `left_p`, `right_rho`, `right_p`, `gamma`, or `seed` resets the tube.

| Key | Label | Type / Range | Step | Default |
|---|---|---|---|---|
| `left_rho` | Left Density | range `0.05 .. 10.0` | `0.05` | `1.0` |
| `left_p` | Left Pressure | range `0.01 .. 100.0` | `0.5` | `1.0` |
| `right_rho` | Right Density | range `0.05 .. 10.0` | `0.05` | `0.125` |
| `right_p` | Right Pressure | range `0.01 .. 100.0` | `0.1` | `0.1` |
| `gamma` | Gamma (`γ`) | range `1.1 .. 1.67` | `0.01` | `1.4` |
| `dt` | Time Step | range `0.0002 .. 0.005` | `0.0002` | `0.001` |
| `time_scale` | Time Scale | range `0.1 .. 3.0` | `0.1` | `1.0` |
| `seed` | Seed | range `1 .. 9999` | `1` | `42` |

Pointer `Down` / `Move` injects a Gaussian pressure pulse into internal energy (`E += dp / (γ - 1)`, width 6 cells) at horizontal position `cx`, with amplitude `0.5 · max(max_p, 1.0)` on press and `0.25 · max(max_p, 1.0)` while dragging.

Presets set `gamma = 1.4`, `dt = 0.001`, `time_scale = 1.0`, and reset the domain:

| Preset ID | Name | Left `(ρ, p)` | Right `(ρ, p)` |
|---|---|---|---|
| `sod` | Sod Shock Tube | `(1.0, 1.0)` | `(0.125, 0.1)` |
| `blast_wave` | Blast Wave | `(1.0, 50.0)` | `(1.0, 0.1)` |
| `shu_osher` | Shu-Osher | `(3.857143, 10.33333)` | `(1.0, 1.0)` |
| `strong_shock` | Strong Shock | `(4.0, 100.0)` | `(0.125, 0.01)` |
| `contact_discontinuity` | Contact Discontinuity | `(5.0, 1.0)` | `(1.0, 1.0)` |

## Metrics

- **Max Density**: maximum `ρ` over all 256 cells.
- **Max Pressure**: maximum `p` over all 256 cells.
- **Shock Speed**: `(i · DX - 0.5) / time`, where `i` is the rightmost cell in `[128, 255)` whose density jump `|ρ_{i+1} - ρ_i|` exceeds `1.5%` of `Max Density` (`0` until `time > 1e-6`).
- **CFL**: `max(|u| + c) · h_s / DX` from the final substep of the most recent step.
- **Steps**: total HLL substeps executed.

## Guided Experiments

1. **Wave anatomy in the kymograph.** Run `sod` for ~120–150 ticks and identify the three right-going/left-going features: a rarefaction fan moving left from `x = 0.5`, a contact discontinuity, and a right-moving shock. Then switch to `contact_discontinuity`: why does the density jump stay stationary with no fan or shock?
2. **Pressure ratio and shock speed.** Run `sod` (`p_L / p_R = 10`) and `strong_shock` (`p_L / p_R = 10⁴`) for the same number of ticks. Compare `Shock Speed` and `Max Density`. How does the steeper kymograph slope relate to the Rankine-Hugoniot shock speed?
3. **Pointer pressure pulse.** Load `blast_wave` or reset `sod`, pause or let it settle briefly, then click once near the middle of the canvas. Observe the symmetric left- and right-moving waves radiate from the Gaussian energy injection in the kymograph.

## Model Limitations

- 1D inviscid Euler equations only; no viscosity, heat conduction, or multidimensional structure.
- First-order HLL with 256 cells diffuses sharp contacts and shocks over several cells; per-step advancement is capped at 8 outer steps × 16 CFL substeps.
- Boundaries extrapolate the edge cell (outflow-like), so waves leave the domain without reflection or wall boundary conditions.
- `seed` is stored but unused by the deterministic solver.
