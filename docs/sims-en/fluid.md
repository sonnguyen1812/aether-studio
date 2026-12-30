# Lattice Boltzmann Fluid

A 2D D2Q9 lattice Boltzmann fluid with BGK collision, bounce-back obstacles, passive dye advection, thermal buoyancy, and interactive pointer forcing.

## What You See

The viewport renders the active scalar field on the fluid lattice using the default `copper` colormap (solid walls and obstacles sit at the field minimum). The **Field View** selector switches between:

- **Vorticity (Curl)** — centered finite-difference vorticity `0.5 * ((u_y[x+1] - u_y[x-1]) - (u_x[y+1] - u_x[y-1]))` on a symmetric range `[-m, +m]`, highlighting shear layers, wakes, and eddies.
- **Speed** — velocity magnitude `|u| = sqrt(u_x^2 + u_y^2)` on `[0, max]`.
- **Density** — macroscopic lattice density `ρ` around equilibrium `1.0`, clamped to `[0.5, 1.5]`.
- **Dye** — passive scalar concentration `dye ≥ 0` on `[0, max]`, revealing advection and mixing.
- **Pressure** — ideal-gas lattice pressure `p = (ρ - 1) / 3` on a symmetric range `[-m, +m]`.

## Physical and Mathematical Model

The solver uses the 2D nine-velocity (D2Q9) lattice Boltzmann method with single-relaxation-time BGK collision:

`f_i(x + c_i, t + 1) = f_i(x, t) - ω (f_i(x, t) - f_i^eq(ρ, u)),   ν = (1/ω - 1/2) / 3`

- **Lattice**: 9 discrete velocities `c_i` (rest, 4 cardinal, 4 diagonal) with weights `W_i = 4/9` (rest), `1/9` (cardinal), and `1/36` (diagonal). The grid auto-scales from the viewport (`nx ∈ [32, 200]`, `ny ∈ [32, 160]`), with a 1-cell solid outer wall.
- **Moments and equilibrium**: `ρ = Σ f_i`, `u = (1/ρ) Σ c_i f_i`, and `f_i^eq = W_i ρ [1 + 3(c_i·u) + (9/2)(c_i·u)^2 - (3/2)|u|^2]`. Velocity is clamped to `±0.3` lattice units before collision for stability.
- **Collision and streaming**: Pass 1 relaxes `f_i` in place toward `f_i^eq` with rate `ω`. Pass 2 pulls `f_i` from upstream neighbors; solid neighbors apply halfway bounce-back (`f_i ← f_opp(i)`), while walls and solid cells reset to rest equilibrium `W_i`.
- **Forcing and boundaries**: Buoyancy shifts vertical velocity via `u_y ← u_y - buoyancy * dye * 0.5` (positive lifts dye toward smaller `y`, upward on screen). Inflow presets overwrite the left 3 columns with `f_i^eq(ρ=1, u)` and copy out the rightmost column. The `cavity` preset sets `(u_x, u_y) = (0.12, 0)` on row `y = ny - 2`.
- **Dye transport**: Semi-Lagrangian bilinear advection with displacement `-2 * u` per step and decay factor `0.999`; dye is cleared inside solids, injected at emitters/inflow, and added by pointer splashes.

## Controls and Presets

| Key | Control | Type / Range | Default | Effect |
| --- | --- | --- | --- | --- |
| `preset` | Scenario | select (7 presets) | `karman` | Rebuilds lattice and resets flow for the chosen scenario |
| `omega` | Relaxation ω (1/τ) | `0.6` – `1.9` (step `0.01`) | `1.72` | BGK relaxation rate; higher ω lowers `ν` and raises `Re` |
| `buoyancy` | Buoyancy | `-0.02` – `0.04` (step `0.001`) | `0.0` | Vertical velocity shift per unit dye; `> 0` rises, `< 0` sinks |
| `force` | Pointer Force | `0.0` – `0.4` (step `0.01`) | `0.16` | Scales velocity kick applied by pointer drag |
| `barrier` | Obstacle / Barrier | toggle (`true`/`false`) | `true` | Enables/disables the Karman cylinder (rebuilds preset) |
| `paint_solid` | Obstacle Brush (Drag) | toggle (`true`/`false`) | `false` | Left-drag paints solid cells instead of splashing fluid |
| `dye` | Dye Injection | `0.0` – `1.0` (step `0.05`) | `0.6` | Dye strength at inflow/emitter and in pointer strokes |
| `view` | Field View | `curl`, `speed`, `density`, `dye`, `pressure` | `curl` | Selects rendered scalar field |
| `time_scale` | Time Scale | `0.25` – `2.0` (step `0.05`) | `1.0` | Runs `round(time_scale)` clamped to 1–2 LBM substeps per frame |

**Pointer interaction**: left-drag splashes fluid with pointer velocity (dye `0.35` on press, `0.25` per move, velocity clamped `±0.35`, density `[0.5, 1.5]`). Right-button drag erases solid cells; when `paint_solid` is on, left-drag paints solids (resetting them to rest). The mouse wheel resizes the brush radius in `[2, 20]` lattice cells (default `6`).

| Preset ID | Name | Setup and Behavior |
| --- | --- | --- |
| `karman` | Karman Vortex Street | `ω = 1.72`, `view = curl`; circular cylinder (`r = max(3, 0.09 ny)`) at `(0.22 nx, ny/2)` when `barrier` is on; inflow `u = (0.10, 0)` over middle third of left edge; open right wall produces alternating vortex shedding |
| `plume` | Thermal Plume | `ω = 1.80`, `buoyancy = 0.02`, `view = dye`; emitter at `(nx/2, ny-3)` injects dye and an upward kick (`u_y -= 0.02 * max(dye, 0.4)`), rising into a rolling thermal plume |
| `dam_break` | Dam Break | `ω = 1.70`, `buoyancy = -0.012`, `view = dye`; initial dye block (`dye = 1.0`) fills `x < 0.28 nx`; slight downward buoyancy slumps and spreads the column |
| `jet` | Jet | `ω = 1.78`, `view = curl`; narrow inflow `u = (0.13, 0)` over central band (`ny/2 ± ny/14`); open right wall; free shear layer rolls up into vortices |
| `swirl` | Swirl | `ω = 1.65`, `view = curl`; two counter-rotating Gaussian vortices at `(0.36 nx, 0.5 ny)` and `(0.64 nx, 0.5 ny)` (`σ = max(4, 0.14 ny)`), with closed walls conserving mass |
| `cavity` | Lid-Driven Cavity | `ω = 1.80`, `view = speed`; row `y = ny - 2` driven at `u_x = 0.12`; linear dye gradient seeded for tracing recirculation |
| `rayleigh_taylor` | Rayleigh-Taylor | `ω = 1.75`, `buoyancy = -0.018`, `view = density`; dense dye layer in upper half with 4-wave sinusoidal perturbation (`±3` cells), sinking into fingers |

## Metrics

- **Viscosity ν**: kinematic viscosity `(1/ω - 0.5) / 3` in lattice units; lower values yield thinner shear layers and finer eddies.
- **Max Speed / Mean Speed**: maximum and interior mean `|u|`. `Mean Speed` is the primary scalar; sudden jumps in `Max Speed` indicate strong forcing or proximity to the `0.3` velocity clamp.
- **Reynolds Re**: estimated as `0.1 * ny / ν` for `ν > 1e-4` (else `0`), using fixed nominal speed `0.1` and length `ny`. It is a parameter gauge for comparing `ω`, not the instantaneous flow `Re`.
- **Total Dye**: sum of `dye` over interior fluid cells; grows with inflow/emitter/pointer dye and drifts downward slightly due to the `0.999` per-step decay.
- **Steps**: cumulative LBM steps since the last reset.

## Guided Experiments

1. **Vortex shedding threshold (`karman`)**: Start at `karman` with `time_scale = 2.0`, `view = curl`, and `barrier = true`. Observe the alternating vortices in the cylinder wake. Slowly lower `omega` from `1.9` toward `0.7`, watching `Viscosity ν` and `Reynolds Re`; then toggle `barrier = false`. *Question*: At roughly what `omega` does the wake become steady/over-damped, and why does `Reynolds Re` stay unchanged when you remove the cylinder?
2. **Buoyancy sign and inversion (`plume` vs. `rayleigh_taylor`)**: Load `plume` (`buoyancy = 0.02`, `view = dye`) with `dye = 1.0`. Lower `buoyancy` to `0.0` and then `-0.02`, watching `Max Speed` and the plume shape. Next switch to `rayleigh_taylor` and inspect `view = density` and `view = dye`. *Question*: Why does the plume stall when `buoyancy = 0`, and how does negative `buoyancy` turn the upper dye layer into sinking Rayleigh–Taylor fingers?
3. **Painted obstacles and pointer forcing (`jet` and `cavity`)**: On `jet` (`view = curl`), enable `paint_solid`, draw a short vertical barrier across part of the jet with left-drag, resize the brush with the scroll wheel, and erase with right-drag. Compare `curl`, `speed`, and `pressure` views. Then disable `paint_solid`, set `force = 0.4`, `dye = 1.0`, and drag across a `cavity` or `jet` box. *Question*: Where does vorticity concentrate around the constriction, and how do `pressure` and `Max Speed` react upstream versus downstream of the barrier?

## Limitations

- **2D single-relaxation BGK**: no 3D effects or subgrid turbulence closure; high `omega` (low `ν`) approaches the stability limit of BGK collision.
- **Weakly compressible low-Mach**: velocities are clamped to `±0.3` lattice units (sound speed `c_s = 1/√3`), and densities can compress slightly near obstacles; quantities are in lattice units, not calibrated to real fluids.
- **Simplified coupling and dye**: buoyancy is an algebraic velocity shift rather than a coupled energy equation; semi-Lagrangian dye advection with fixed `0.999` decay is dissipative and not strictly mass-conserving.
- **Bounded grid and simple outlets**: resolution caps at `200 × 160`; open right boundaries in `karman` and `jet` use a one-column copy-out rather than full pressure/absorbing boundary conditions.
