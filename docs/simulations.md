# Aether Simulations Reference

Complete reference for the 13 core simulations registered in `aether-core` (`crates/aether-core/src/sims/`). The remaining 76 simulations in the 89-simulation catalog are documented in [`simulations-extended.md`](simulations-extended.md).
Each section documents the governing equations, numerical scheme, stability and accuracy properties, controls (key, label, range, default, unit), presets, live metrics, pointer interactions, and suggested experiments.

Units marked with `—` are dimensionless simulation units. Pointer `buttons` bitmask follows DOM MouseEvent conventions: `1` = left button, `2` = right button.

---

## 1. N-Body Gravity (`nbody`)

- **Category**: Gravity
- **Render mode**: DrawList (particles + trails + optional velocity vectors)

### Governing Equations

```text
Softened pairwise gravitational acceleration:
  a_i = sum_{j != i} G * m_j * (r_j - r_i) / (|r_j - r_i|^2 + eps^2)^(3/2)
  dr_i/dt = v_i,   dv_i/dt = a_i

Energy diagnostics (computed every 6 steps):
  K = sum_i 0.5 * m_i * |v_i|^2
  U = -sum_{i < j} G * m_i * m_j / sqrt(|r_j - r_i|^2 + eps^2)
  E = K + U
```

### Numerical Method

- **Force solver**: Direct all-pairs sum for `N <= 32` (symmetric pairwise update). For `N > 32`, a Barnes-Hut quadtree is rebuilt every step with center-of-mass aggregation and opening criterion `w^2 < theta^2 * r^2` (`O(N log N)`).
- **Integrator**: Symplectic kick-drift-kick leapfrog (one acceleration evaluation per step: half-kick, drift, recompute forces, half-kick).
- **Stability & accuracy**:
  - Symplectic structure keeps energy error bounded (no secular drift) when `dt` resolves close encounters.
  - Softening `eps` regularizes the `1/r^2` singularity; too small `eps` with large `dt` produces slingshot ejection or energy blow-up.
  - Larger `theta` speeds up the tree but underestimates forces from nearby sub-clusters; `theta <= 0.55` is typical.
  - Unit tests verify `< 2%` energy drift on Figure-8 and `< 5%` on Solar System.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | galaxy_collision, solar_system, figure_eight, binary_planets, cluster | galaxy_collision | — |
| `count` | Bodies | 3..600 (step 1) | 260 | — |
| `gravity` | Gravity G | 0.1..5.0 (step 0.05) | 1.0 | — |
| `softening` | Softening ε | 0.01..2.0 (step 0.01) | 0.25 | — |
| `theta` | Barnes-Hut θ | 0.1..1.2 (step 0.05) | 0.55 | — |
| `dt` | Time Step | 0.001..0.04 (step 0.001) | 0.008 | — |
| `time_scale` | Speed | 0.1..4.0 (step 0.1) | 1.0 | — |
| `trail_length` | Trail Length | 0..160 (step 5) | 45 | steps |
| `show_vectors` | Velocity Vectors | toggle | false | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `preset`, `count`, or `seed` triggers `reset()`.

### Presets

- **Galaxy Collision** (`galaxy_collision`): Two equal-mass disks (`core_mass = 600`) offset at `(-140, -35)` and `(140, 35)` with opposite bulk velocities, zeroed total momentum, count 260, `eps = 0.25`, `dt = 0.008`, trail 45. Demonstrates tidal tails, bridges, and disk merger.
- **Solar System** (`solar_system`): Central star (`m = 2400`) with `count / 6` Keplerian planets (`v = sqrt(G M / r)`) plus up to 30 moons orbiting random planets at `0.7` orbital speed; count 60, `eps = 0.15`, trail 80.
- **Figure-8 Three-Body** (`figure_eight`): Chenciner-Montgomery choreography (`m = 1` each, exact initial positions and velocities); `eps = 0.1`, `dt = 0.004`, trail 140. Demonstrates exact periodic three-body motion.
- **Binary Star Disk** (`binary_planets`): Binary pair (`m1 = 900, m2 = 700`, separation 70) in circular orbit surrounded by `count - 2` lightweight disk bodies at `0.96..1.04` circular velocity; count 180, `eps = 0.2`, trail 40.
- **Cluster Collapse** (`cluster`): `count` random bodies (`m = 0.5..3.0`) in a `r^0.6 * 230` disk with small random velocities; count 220, `eps = 0.4`, trail 30. Demonstrates cold collapse and violent relaxation.

### Metrics

- **Bodies**: Current body count.
- **Kinetic E / Potential E / Total E**: Softened total energy in simulation units (scientific notation).
- **Energy Drift**: Relative error `(E - E_0) / |E_0| * 100%` against initial energy after reset.
- **Steps**: Number of leapfrog steps since reset.

### Interaction Tips

- No pointer interaction (`pointer()` is a no-op). Use `Speed`, `dt`, and `trail_length` to inspect orbits.

### Suggested Experiments

1. Run **Figure-8 Three-Body**, then raise `dt` from `0.004` to `0.02` or lower `softening` to `0.01`: watch the choreography unravel and Energy Drift climb.
2. Compare **Galaxy Collision** at `theta = 0.1` vs `theta = 1.0`: check how far energy drift diverges when tree approximation becomes coarse.
3. In **Solar System**, change `Gravity G` slightly (e.g., `1.0 -> 0.9`): what happens to the planets initially initialized for `G = 1.0`? Explain why bound orbits become eccentric or escape.
4. On **Cluster Collapse**, toggle `Velocity Vectors` and track when the core virializes (K rises as U drops).

---

## 2. Lattice Boltzmann Fluid (`fluid`)

- **Category**: Fluid
- **Render mode**: Field (RGBA pixels via scientific colormap)

### Governing Equations

```text
D2Q9 discrete velocity lattice: c_0 = (0,0)
  cardinal:  (+/-1, 0), (0, +/-1)        weights w = 1/9
  diagonal:  (+/-1, +/-1)                weights w = 1/36
  rest:      (0, 0)                      weight  w = 4/9

Equilibrium distribution (c_s^2 = 1/3):
  f_i^eq(rho, u) = w_i * rho * [1 + 3 (c_i . u) + 4.5 (c_i . u)^2 - 1.5 |u|^2]

BGK collision:
  f_i(x + c_i, t + 1) = f_i(x, t) - omega * (f_i - f_i^eq)
  kinematic viscosity: nu = (1/omega - 1/2) / 3

Macroscopic fields:
  rho = sum_i f_i,   u = (1/rho) sum_i f_i c_i

Dye transport (semi-Lagrangian advection with bilinear interpolation):
  D(x, t + 1) = 0.999 * D(x - 2 u, t)
```

### Numerical Method

- **Grid**: Auto-sized from viewport (`scale = ceil(max(w,h)/160)`), clamped to `32..200 x 32..160`.
- **Collision & streaming**: BGK relaxation then pull-streaming with half-way bounce-back at solid boundaries (`f_next[i] = f[opp(i)]`). Solid cells stay at rest density.
- **Buoyancy / emitter / inflow**: Velocity field receives `uy -= buoyancy * dye * 0.5` (and an upward kick near the plume emitter); velocity is clamped to `[-0.3, 0.3]` to keep Mach number low. Presets with inflow drive the first 3 columns and copy the last-2 column to the last column as an outflow.
- **Stability & accuracy**: BGK is first-order accurate in time/space; stability requires `omega < 2` (upper bound `1.9` in UI, `nu > 0.035`). Low `omega` (high viscosity) damps vortices; high `omega` approaches inviscid instability. `time_scale` rounds to 1 or 2 LBM steps per rendered frame.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | karman, plume, dam_break, jet, swirl | karman | — |
| `omega` | Relaxation ω (1/τ) | 0.6..1.9 (step 0.01) | 1.72 | — |
| `buoyancy` | Buoyancy | -0.02..0.04 (step 0.001) | 0.0 | — |
| `force` | Pointer Force | 0.0..0.4 (step 0.01) | 0.16 | — |
| `barrier` | Obstacle / Barrier | toggle | true | — |
| `dye` | Dye Injection | 0.0..1.0 (step 0.05) | 0.6 | — |
| `view` | Field View | curl, speed, dye | curl | — |
| `time_scale` | Time Scale | 0.25..2.0 (step 0.05) | 1.0 | — |

Toggling `barrier` rebuilds the preset geometry and resets the field.

### Presets

- **Karman Vortex Street** (`karman`): Circular obstacle at `x = 0.22 nx`, left inflow band (`ux = 0.10`), open right boundary, `omega = 1.72`, view `curl`. Demonstrates von Kármán vortex shedding past a cylinder.
- **Thermal Plume** (`plume`): Bottom-center emitter with positive `buoyancy = 0.02`, `omega = 1.80`, view `dye`. Demonstrates Rayleigh-Taylor-like rising plume instability.
- **Dam Break** (`dam_break`): Dye column filling left 28% of tank with negative buoyancy `-0.012`, `omega = 1.70`, view `dye`. Demonstrates gravity current collapse and roll-up.
- **Jet** (`jet`): Narrow inflow (`uy` band `ny/14`, `ux = 0.13`) into quiescent fluid, `omega = 1.78`, view `curl`. Demonstrates shear-layer instability and Kelvin-Helmholtz eddies.
- **Swirl** (`swirl`): Two counter-rotating Gaussian velocity perturbations initialized in the fluid, `omega = 1.65`, view `curl`. Demonstrates vortex pair dynamics.

### Metrics

- **Viscosity ν**: `(1/omega - 0.5) / 3` in lattice units.
- **Max Speed / Mean Speed**: Magnitude `|u|` over non-solid interior cells (lattice units).
- **Reynolds Re**: `0.1 * ny / nu`, an estimate using characteristic speed `0.1` and channel height `ny`.
- **Total Dye**: Sum of dye field across all cells.
- **Steps**: LBM collision-stream cycles executed.

### Interaction Tips

- **Left-click / drag**: Injects a Gaussian velocity splash scaled by `Pointer Force` along the drag direction, plus dye.
- **Mouse wheel**: Resizes brush radius (`2..20` cells, default `6`).
- Switch `Field View` between `curl` (vorticity), `speed`, and `dye` to inspect different observables of the same flow.

### Suggested Experiments

1. In **Karman Vortex Street**, vary `omega` from `1.9` down to `0.6`: find where the Reynolds number drops low enough that vortex shedding stops and flow stays steady.
2. Toggle `Obstacle / Barrier` off in `karman` and compare the wake structure.
3. Draw a moving obstacle/jet across the center with the pointer and watch dye filaments reveal recirculation zones.
4. In **Thermal Plume**, compare `buoyancy = 0.005` vs `0.04`: observe laminar plume vs mushrooming / turbulent breakup.

---

## 3. Wave Interference (`wave`)

- **Category**: Waves
- **Render mode**: Field (RGBA pixels)

### Governing Equations

```text
Damped 2D scalar wave equation:
  d^2 u / dt^2 + 2 gamma du/dt = c^2 * laplacian(u) + S(x, y, t)

5-point finite-difference Laplacian:
  laplacian(u)[i,j] = u[i-1,j] + u[i+1,j] + u[i,j-1] + u[i,j+1] - 4 u[i,j]

Semi-implicit damping update (substep h):
  u_next = [2 u_curr - (1 - gamma h) u_prev + c^2 h^2 laplacian(u_curr)] / (1 + gamma h)

Harmonic sources: S = A * sin(2 pi f t)
```

### Numerical Method

- **Integrator**: Explicit second-order central difference in time and space.
- **Substepping**: Courant number capped at `c * dt_sub <= 0.45`; each frame splits into `ceil(c * total_dt / 0.45)` substeps (clamped `1..64`).
- **Boundaries**:
  - `absorbing`: zero (Dirichlet) outer frame plus a sponge band of width `clamp(min(w,h)/28, 10, 28)` cells where `u *= 0.94` per substep.
  - `reflective`: Neumann mirror outer frame (`u[0] = u[1]`, etc.).
- **Barrier**: Vertical wall at `x = 0.32 w` with either two slits (double mode) or one central slit.
- **Stability & accuracy**: The explicit 2D wave scheme is conditionally stable for `c * dt / dx < 1/sqrt(2) ≈ 0.707`; the `0.45` substep target leaves numerical dispersion small. Energy diagnostic is `0.5 * mean(u^2)` (potential proxy; kinetic term not included).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | double_slit, ripple_tank, standing_modes, corner_reflection, sonic_boom | double_slit | — |
| `wave_speed` | Wave Speed c | 50..260 (step 5) | 150 | cell/s |
| `damping` | Damping γ | 0.0..1.2 (step 0.02) | 0.22 | 1/s |
| `frequency` | Source Freq f | 0.4..4.0 (step 0.05) | 1.4 | Hz |
| `source_amp` | Source Amp | 0.1..2.5 (step 0.05) | 1.0 | — |
| `source_mode` | Sources | double, single, plane, none | double | — |
| `barrier` | Slit Barrier | toggle | true | — |
| `boundary` | Boundaries | absorbing, reflective | absorbing | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.05) | 1.0 | — |

Changing `source_mode`, `barrier`, or `boundary` rebuilds the wall/sponge mask in place without clearing `u`.

### Presets

- **Double Slit** (`double_slit`): Two coherent point sources on the left, vertical barrier with two slits, absorbing boundaries; `c = 150`, `gamma = 0.22`, `f = 1.4`. Demonstrates Young double-slit interference fringes.
- **Ripple Tank** (`ripple_tank`): Single source, no barrier, reflective walls, low damping `0.08`; starts with a localized Gaussian pulse. Demonstrates circular wavefronts and echoes.
- **Standing Modes** (`standing_modes`): No continuous source, reflective walls, `gamma = 0.02`, seeded with a `sin^2` strip along the centerline. Demonstrates 2D cavity eigenmodes and beating.
- **Corner Reflection** (`corner_reflection`): Single off-center pulse near top-left, reflective walls, `gamma = 0.04`, `source_mode = none`. Demonstrates reflection and interference in a bounded box.
- **Sonic Boom** (`sonic_boom`): Fast plane-wave front (`c = 230`, `f = 2.2`, `source_mode = plane`), absorbing boundaries. Demonstrates wave-front propagation and compression.

### Metrics

- **Frequency**: Current source frequency `f` (Hz).
- **Wavelength**: `c / f` in grid cells.
- **Peak |u|**: Maximum absolute displacement across the grid.
- **Wave Energy**: `0.5 * mean(u^2)` over all cells.
- **Obstacle Cells**: Number of solid cells in the mask.
- **Steps**: Total substeps executed.

### Interaction Tips

- **Left-click / drag**: Injects a Gaussian displacement pulse on press and deposits interpolated pulse segments while dragging.
- **Mouse wheel**: Steps `frequency` by `±0.15 Hz` (up/buttons==0 increases, down/buttons>0 decreases).

### Suggested Experiments

1. In **Double Slit**, sweep `frequency` with the mouse wheel and watch the fringe spacing change (`lambda = c / f`). Where do the central maxima align with the slit separation?
2. Set `Sources` to `none` and `Damping` to `0.0` with `Reflective Walls`: inject one pulse and measure whether `Wave Energy` stays constant until boundaries are touched.
3. Switch `boundary` from `absorbing` to `reflective` in **Double Slit**: how do reflected waves corrupt the clean two-slit pattern?
4. Compare **Sonic Boom** (plane source) with `single` point source: why does a plane wave front stay straight rather than forming circular rings?

---

## 4. Double Pendulum Chaos (`pendulum`)

- **Category**: Chaos
- **Render mode**: DrawList (rods, bobs, glowing trails, phase-space inset)

### Governing Equations

```text
Lagrangian equations for two coupled point masses (angles theta1, theta2 from downward vertical):
  (m1 + m2) l1^2 theta1'' + m2 l1 l2 cos(theta1 - theta2) theta2''
    = -m2 l1 l2 theta2'^2 sin(theta1 - theta2) - (m1 + m2) g l1 sin(theta1) - gamma * a11 * theta1'
  m2 l1 l2 cos(theta1 - theta2) theta1'' + m2 l2^2 theta2''
    =  m2 l1 l2 theta1'^2 sin(theta1 - theta2) - m2 g l2 sin(theta2) - gamma * a22 * theta2'

Solved as a 2x2 linear system for (alpha1, alpha2) each derivative evaluation.

Total energy:
  T = 0.5 (m1+m2) l1^2 w1^2 + 0.5 m2 l2^2 w2^2 + m2 l1 l2 w1 w2 cos(theta1 - theta2)
  V = -(m1+m2) g l1 cos(theta1) - m2 g l2 cos(theta2)
  E = T + V
```

### Numerical Method

- **Integrator**: Classical 4th-order Runge-Kutta (RK4) on the 4D state `[theta1, theta2, omega1, omega2]`, substepped so `h <= 0.004 s` (1..16 substeps per frame).
- **Ghost ensemble**: Up to 7 ghost pendulums initialized with perturbations of order `1e-4` (or `1e-3` in `swarm`) in angles and angular velocities using the seed RNG.
- **Stability & accuracy**: RK4 with `h <= 0.004 s` keeps energy drift tiny at `damping = 0`; large `gravity`/short `l` still handled by fixed substep cap. Lyapunov estimate is a finite-time ratio `ln(d_max / d_0) / t` over the elapsed time since reset (not renormalized periodically, so it saturates once divergence reaches `O(l)`).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Preset | classic, near_periodic, high_energy, sensitivity, swarm | classic | — |
| `m1` | Mass m₁ | 0.2..5.0 (step 0.1) | 1.0 | kg |
| `m2` | Mass m₂ | 0.2..5.0 (step 0.1) | 1.0 | kg |
| `l1` | Length l₁ | 0.3..2.0 (step 0.05) | 1.0 | m |
| `l2` | Length l₂ | 0.3..2.0 (step 0.05) | 1.0 | m |
| `gravity` | Gravity g | 0.5..20.0 (step 0.1) | 9.81 | m/s² |
| `damping` | Damping | 0.0..2.0 (step 0.01) | 0.0 | 1/s |
| `trail_length` | Trail Length | 0..600 (step 10) | 260 | frames |
| `sensitivity_ghosts` | Ghost Pendulums | 0..7 (step 1) | 1 | — |

Changing `m1`, `m2`, `l1`, `l2`, or `gravity` refreshes the energy baseline mid-run; changing `sensitivity_ghosts` resets the simulation.

### Presets

- **Classic Chaotic** (`classic`): `m1 = m2 = l1 = l2 = 1.0`, initial state `[2.0, 2.5, 0, 0]`, 1 ghost, perturbation `1e-4`, trail 260. Demonstrates sensitive dependence from rest.
- **Near-Periodic** (`near_periodic`): Small angles `[0.28, 0.34, 0, 0]`, `m1 = 1.2, m2 = 0.8, l2 = 0.85`, trail 360. Demonstrates quasi-periodic linear-like motion before nonlinearity takes over.
- **High Energy** (`high_energy`): Large angular velocity `[2.7, 2.3, 3.2, -2.8]`, 2 ghosts. Demonstrates rapid tumbling and fast ghost separation.
- **Coupled Pair / Sensitivity** (`sensitivity`): Standard parameters, `[2.0, 2.5, 0, 0]`, 4 ghosts at `1e-4`, trail 240.
- **Swarm of 5** (`swarm`): Standard parameters, 4 ghosts with larger perturbation `1e-3`, trail 200. Demonstrates how a larger initial cloud fans out faster.

### Metrics

- **Total Energy**: Current `E` in joules (using `m`, `l`, `g` units).
- **Energy Drift**: `(E - E_0) / scale * 100%` where `scale` is `max(|E_0|, (m1+m2) g l1 * 1e-3)`.
- **Max Divergence**: Largest Euclidean distance between main bob-2 position and any ghost bob-2 position (meters).
- **Lyapunov λ**: Finite-time estimate `ln((d_max + 1e-12)/(d_0 + 1e-12)) / t` in `s^-1`.
- **Pendulums**: `1 + ghosts` total trajectories integrated.
- **Time**: Elapsed simulated time in seconds.

### Interaction Tips

- **Left-click / drag**: Grabs whichever bob (bob 1 or bob 2) is closest to the cursor and drags it to a new angle; velocities are zeroed and time/ghosts reset from the new pose.
- **Left-click without dragging**: Resets the pendulum to its preset initial state.
- **Mouse wheel**: Unused.

### Suggested Experiments

1. Run **Coupled Pair / Sensitivity**: observe two ghost trails that look identical at `t = 0` visually diverge around `t ≈ 5-10 s`. Estimate when the divergence becomes macroscopic relative to the `1e-4` initial offset.
2. Set `sensitivity_ghosts = 0` and `damping = 1.0`: verify `Energy Drift` is negative (dissipation) and `Max Divergence` reads `—`.
3. Drag bob 2 to a nearly horizontal angle (`~pi/2`) and release: compare motion with **Near-Periodic** at small angles.
4. Check the phase-space inset `(theta2, omega2)`: when does the trajectory look like a closed loop (periodic) vs a space-filling tangle (chaotic)?

---

## 5. Strange Attractors (`lorenz`)

- **Category**: Chaos
- **Render mode**: DrawList (3D perspective-projected trail + head glow + axes)

### Governing Equations

```text
Lorenz (sigma, rho, beta):
  dx/dt = sigma (y - x)
  dy/dt = x (rho - z) - y
  dz/dt = x y - beta z

Rossler (a = sigma, c = rho, b = beta):
  dx/dt = -y - z
  dy/dt = x + a y
  dz/dt = b + z (x - c)

Aizawa (a = sigma, d = rho, b = beta; fixed c = 0.6, e = 0.25, f = 0.1):
  dx/dt = (z - b) x - d y
  dy/dt = d x + (z - b) y
  dz/dt = c + a z - z^3 / 3 - (x^2 + y^2)(1 + e z) + f z x^3

Thomas (b = beta; sigma and rho unused):
  dx/dt = sin(y) - b x
  dy/dt = sin(z) - b y
  dz/dt = sin(x) - b z
```

### Numerical Method

- **Integrator**: RK4 on the 3D state `p` together with its tangent vector `v` evolved by the analytic Jacobian `J(p) v` (variational equation). Tangent is renormalized each step to accumulate the Benettin Lyapunov exponent `lambda = sum(ln|v|) / t`.
- **Stepping**: 4 RK4 steps per frame (`STEPS_PER_FRAME = 4`), with a warmup of `min(trail_length, 600)` steps on reset. Blow-up guard (`|p|^2 > 1e8` or non-finite) triggers automatic reset.
- **Projection**: Normalized attractor coordinates projected with `Vec3::project` using interactive `yaw`, `pitch` (clamped `±1.45 rad`), and `zoom`.
- **Stability & accuracy**: RK4 error is `O(dt^4)` (unit test verifies `< 1e-6` error vs 200x substepped reference at `dt = 0.004`). Too-large `dt` or extreme parameters (e.g., very high `rho`) can blow up and trigger reset.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `attractor` | Attractor | lorenz, rossler, aizawa, thomas | lorenz | — |
| `sigma` | σ / a | 0.05..30.0 (step 0.05) | 10.0 | — |
| `rho` | ρ / c / d | 0.1..80.0 (step 0.1) | 28.0 | — |
| `beta` | β / b | 0.05..8.0 (step 0.05) | 2.6666666666666665 | — |
| `dt` | Time Step | 0.0005..0.02 (step 0.0005) | 0.004 | — |
| `trail_length` | Trail Length | 100..6000 (step 100) | 2200 | steps |
| `zoom` | Zoom | 0.3..4.0 (step 0.05) | 1.0 | — |
| `auto_rotate` | Auto Rotate | toggle | true | — |

Switching `attractor` loads that system's canonical `(sigma, rho, beta)` defaults and resets.

### Presets

- **Lorenz Butterfly** (`lorenz_classic`): `sigma = 10, rho = 28, beta = 8/3`, `dt = 0.004`, trail 2200. Classic two-lobe butterfly attractor.
- **Rössler Spiral** (`rossler_spiral`): `a = 0.2, c = 5.7, b = 0.2`, `dt = 0.008`, trail 3000. Single-scroll spiral with z-spikes.
- **Aizawa Bubble** (`aizawa_bubble`): `a = 0.95, d = 3.5, b = 0.7`, `dt = 0.006`, trail 2600. Torus-like sphere with a vertical jet.
- **Thomas Cyclone** (`thomas_cyclone`): `b = 0.208186`, `dt = 0.012`, trail 2600. Cyclically symmetric sinusoidal attractor.
- **Lorenz Wide Wing** (`lorenz_wide`): `sigma = 16, rho = 45.92, beta = 4.0`, `dt = 0.004`, trail 2400, `zoom = 0.85`. Wider-winged Lorenz variant.

### Metrics

- **Attractor**: Active system name.
- **Position**: Current `(x, y, z)` in phase space.
- **Speed |v|**: Magnitude `|dx/dt|` of the vector field at current point.
- **Divergence**: Phase-space divergence `div(F)` at current point (negative for Lorenz/Thomas, indicating volume contraction).
- **Lyapunov λ**: Running estimate of the largest Lyapunov exponent (positive indicates chaos).
- **Time**: Accumulated simulation time.

### Interaction Tips

- **Left-click / drag**: Orbits the 3D view (`dx` changes yaw, `dy` changes pitch clamped to `±1.45 rad`). Disables auto-rotate while dragging.
- **Mouse wheel**: Multiplies `zoom` by `1.1` (up) or `0.9` (down), clamped `0.3..4.0`.

### Suggested Experiments

1. Compare **Lorenz Butterfly** with `rho = 28` vs lowering `rho` to `0.5` or `10`: find where the two-lobe chaos collapses to a fixed point or limit cycle.
2. Watch `Lyapunov λ` across presets: verify it stays positive for Lorenz/Rössler and check how `dt` changes numerical drift in `Position` and `λ`.
3. In **Rössler**, vary `c` (`rho`) from `2` to `6`: observe the period-doubling route to chaos.
4. Turn `Auto Rotate` off, orbit to side view, and note that the trajectory is a 2D sheet folded in 3D (no self-intersections).

---

## 6. Reaction-Diffusion (`reaction`)

- **Category**: Patterns
- **Render mode**: Field (RGBA pixels; grid capped at 180 cells on longest side)

### Governing Equations

```text
Gray-Scott two-species reaction-diffusion (toroidal periodic boundaries):
  du/dt = Du * laplacian(u) - u v^2 + F (1 - u)
  dv/dt = Dv * laplacian(v) + u v^2 - (F + k) v

Discrete update (explicit Euler, unit timestep, 5-point Laplacian):
  u_next = clamp(u + Du * lap(u) - u v^2 + F (1 - u), 0, 1.2)
  v_next = clamp(v + Dv * lap(v) + u v^2 - (F + k) v, 0, 1.2)
```

### Numerical Method

- **Integrator**: Forward Euler with 5-point Laplacian on a periodic grid (`180` cells on the longer viewport axis, aspect-matched).
- **Initialization**: Seven circular seeds `(u = 0.5, v = 0.25)` — one centered, six placed by seeded RNG.
- **Stability & accuracy**: Explicit Euler is conditionally stable; with `Du = 0.16, Dv = 0.08` it sits safely within the 2D stability limit (`D * dt < 0.25`). Raising `Du` or `Dv` near max ranges (`0.35` / `0.2`) can sharpen gradients or produce checkerboard artifacts; values are clamped to `[0, 1.2]`. `steps_per_frame` controls simulation speed.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `feed` | Feed F | 0.005..0.12 (step 0.001) | 0.0545 | — |
| `kill` | Kill k | 0.03..0.075 (step 0.0005) | 0.062 | — |
| `diffusion_u` | Diffusion U | 0.05..0.35 (step 0.005) | 0.16 | — |
| `diffusion_v` | Diffusion V | 0.02..0.2 (step 0.002) | 0.08 | — |
| `steps_per_frame` | Steps / frame | 1..12 (step 1) | 4 | steps |
| `brush_radius` | Brush radius | 1..20 (step 1) | 5 | cells |
| `seed` | Seed | 0..9999 (step 1) | 1337 | — |

Changing `seed` resets the grid.

### Presets

All presets set `Du = 0.16, Dv = 0.08` and reset with 7 seeds.

- **Coral** (`coral`): `F = 0.0545, k = 0.062`. Branching coral-like growth fronts.
- **Mitosis** (`mitosis`): `F = 0.0367, k = 0.0649`. Cells divide into paired spots and waves.
- **Maze** (`maze`): `F = 0.029, k = 0.057`. Labyrinthine stripes filling the domain.
- **Spots** (`spots`): `F = 0.03, k = 0.062`. Isolated round spots (Turing-like islands).
- **Solitons** (`solitons`): `F = 0.014, k = 0.045`. Localized traveling pulse waves.

### Metrics

- **B mass**: Sum of `v` across all cells.
- **Peak B**: Maximum `v` value in the grid.
- **Coverage**: Percentage of cells with `v > 0.15`.
- **Feed F / Kill k**: Current parameter values.
- **Steps**: Total Euler steps executed.

### Interaction Tips

- **Left-click / drag**: Paints chemical B (`u = 0.25, v = 0.95`) with interpolated stroke segments at `brush_radius`.
- **Mouse wheel**: Increases/decreases `brush_radius` by 1 cell (`1..20`).

### Suggested Experiments

1. Run **Coral** to steady state, then nudge `Feed F` slightly up/down without resetting: watch existing structures die back or regrow.
2. Compare **Spots** vs **Maze**: both are near `F ≈ 0.03`, `k ≈ 0.057..0.062`. What small shift in `k` transitions spots into stripes?
3. Draw a fresh blob with the pointer inside a dead (all `u = 1, v = 0`) region to watch nucleation from a single seed.
4. Set `steps_per_frame = 12` vs `1`: confirm the pattern is identical at the same `Steps` count (Euler determinism), only faster in wall time.

---

## 7. Charged Particle Plasma (`plasma`)

- **Category**: Electromagnetism
- **Render mode**: DrawList (particle trails + field markers + cursor pulse)

### Governing Equations

```text
Lorentz force equation (charge parameter is q/m):
  dv/dt = (q/m) (E + v x B),   dx/dt = v

Field modes:
  exb:     B = (0, 0, b),               E = (e, 0, 0)
  mirror:  B = (b(1 + 0.12 x^2), -0.12 b x y, -0.12 b x z),  E = 0
  penning: B = (0, 0, b),               E = (-0.35 e x, -0.35 e y, 0)
  dipole:  B = (0, 0, b * 64 (32 - r^2) / (2 (16 + r^2)^(5/2))),  E = 0
  coulomb: B = 0,                       E = 10 e (x, y, z) / (r^2 + 0.25)^(3/2)
```

### Numerical Method

- **Integrator**: Boris pusher (half E kick -> B rotation via `t = 0.5 h (q/m) B` -> second half E kick -> position drift). In static `B` with `E = 0`, Boris preserves kinetic energy to machine precision and keeps gyro-radius accurate.
- **Substepping**: Splits frame time so each substep is `<= dt` (clamped `1..32` substeps).
- **Boundaries**: In `exb` mode, particles wrap periodically across `[-hw, hw] x [-hh, hh]`; in all other modes, particles with `r^2 > 2500` respawn via seeded RNG.
- **Stability & accuracy**: Boris is second-order accurate and stable for cyclotron frequency `|q/m| B dt < 2` (gyro-radius collapses if `dt` is too coarse relative to `T_c = 2 pi / (|q/m| B)`).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `field_mode` | Field Mode | exb, mirror, penning, dipole, coulomb | exb | — |
| `b_strength` | Magnetic Field B | 0.0..3.0 (step 0.05) | 1.0 | T |
| `e_strength` | Electric Field E | 0.0..2.0 (step 0.05) | 0.6 | V/m |
| `charge` | Charge q/m | -2.0..2.0 (step 0.25) | 1.0 | — |
| `dt` | Step dt | 0.002..0.04 (step 0.001) | 0.01 | s |
| `trail_length` | Trail Length | 0..300 (step 10) | 110 | steps |
| `particle_count` | Particles | 1..48 (step 1) | 18 | — |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |

Changing `field_mode` or `particle_count` resets the ensemble.

### Presets

- **ExB Drift** (`exb`): `B = 1.0, E = 0.6, q/m = 1.0`, 20 particles, trail 120. Demonstrates cyclotron gyration plus uniform `E x B / B^2` drift along `+y`.
- **Magnetic Mirror** (`mirror`): `B = 1.2, E = 0, q/m = 1.0`, 18 particles, trail 120. Particles bounce between stronger-field regions at `x = ±7`.
- **Penning Trap** (`penning`): `B = 1.6, E = 0.8, q/m = 1.0`, 20 particles, trail 140. Quadrupole electric field confines radially while `B` supplies axial/azimuthal trapping.
- **Dipole Loop** (`dipole`): `B = 1.2, E = 0, q/m = 1.0`, 20 particles, trail 120. Ring/current-wire `B_z` profile with reversal near `r = sqrt(32) ≈ 5.66`.
- **Coulomb Orbit** (`coulomb`): `B = 0, E = 1.0, q/m = -1.0`, 20 particles, trail 120. Attractive softened central Coulomb field (Rutherford/Kepler-like scattering).

### Metrics

- **Mode**: Active field mode string.
- **Particles**: Active particle count.
- **Avg Speed**: Mean `|v|` across particles.
- **Cyclotron r_c**: `v_avg / (|q/m| * |B|)` (computed with `1e-6` floor when `B = 0`).
- **Cyclotron ω_c**: `|q/m| * |B|` in rad/s.
- **Mean Kinetic E**: `0.5 * mean(|v|^2)` (no particle mass factor beyond unit mass).

### Interaction Tips

- **Left-click**: Emits a radial repulsive velocity pulse within world radius `3.2`.
- **Left-drag**: Continuously applies weaker radial pulses along the cursor path.
- **Mouse wheel**: Zooms world scale (`×0.9` / `×1.1`, clamped `0.4..3.0`).

### Suggested Experiments

1. In **ExB Drift**, set `E = 0`: particles form circles of radius `r_c = v / (q B)`. Turn `E` on and measure the drift speed `v_d = E / B`; confirm it is independent of `q` and `v`.
2. Flip `Charge q/m` to `-1.0` in `exb`: which way do cyclotron rotation and `E x B` drift reverse?
3. In **Magnetic Mirror**, raise `B` or change initial pitch angles: why do some particles pass through the high-field ends while others reflect?
4. In **Coulomb Orbit**, vary `Charge q/m` from `-2.0` to `+2.0`: compare attractive bound/scattering orbits with repulsive hyperbolic deflection.

---

## 8. Fractal Explorer (`fractal`)

- **Category**: Fractals
- **Render mode**: Field (RGBA pixels; internal width capped at 320 px, upscaled to canvas)

### Governing Equations

```text
Mandelbrot:     z_{n+1} = z_n^2 + c,     z_0 = 0
Julia:          z_{n+1} = z_n^2 + c,     z_0 = pixel,  c = (julia_cx, julia_cy)
Burning Ship:   z_{n+1} = (|Re z_n| + i |Im z_n|)^2 + c,   z_0 = 0
Newton (z^3=1): z_{n+1} = z_n - (z_n^3 - 1) / (3 z_n^2),   z_0 = pixel

Smooth escape-time coloring (Mandelbrot/Julia/Burning Ship):
  mu = n + 1 - log2(log(|z_n|) / ln 2)
  value = 0.5 + 0.5 * sin(0.12 * mu)
```

### Numerical Method

- **Type**: Static iterative map (no time integration; `step()` is a no-op). Field is recomputed only when `dirty` is set by a control or pan/zoom.
- **Coloring**: Smooth escape-time mapped through `sin(0.12 mu)` into `[0, 1]`, then through the selected scientific colormap. Newton fractal colors by convergence basin (roots at `0°`, `120°`, `240°` mapped to `0.18`, `0.48`, `0.78`) plus an iteration ring modulation.
- **Stability & accuracy**: Double-precision (`f64`) complex arithmetic; `max_iter` bounds work per pixel. Interior points (never escaping before `max_iter`) are assigned `0.0`. At extreme zoom (`200x`), iteration depth and pixel resolution limit detail rather than floating-point underflow.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `fractal` | Fractal | mandelbrot, julia, burning_ship, newton | mandelbrot | — |
| `max_iter` | Max Iterations | 16..512 (step 8) | 160 | iter |
| `zoom` | Zoom | 0.2..200 (step 0.1) | 1.0 | x |
| `center_x` | Center Re | -2.5..1.5 (step 0.001) | -0.5 | — |
| `center_y` | Center Im | -1.5..1.5 (step 0.001) | 0.0 | — |
| `julia_cx` | Julia c Re | -2.0..2.0 (step 0.005) | -0.7269 | — |
| `julia_cy` | Julia c Im | -2.0..2.0 (step 0.005) | 0.1889 | — |

### Presets

- **Mandelbrot Seashore** (`mandelbrot_seashore`): Mandelbrot centered at `(-0.5, 0.0)`, `zoom = 1.0`, `max_iter = 160`. Full overview showing cardioid and bulbs.
- **Seahorse Valley** (`seahorse_valley`): Mandelbrot at `(-0.745, 0.11)`, `zoom = 25.0`, `max_iter = 280`. Spiral filaments on the cardioid boundary.
- **Julia Spiral** (`julia_spiral`): Julia set with `c = (-0.7269, 0.1889)`, `zoom = 1.2`, `max_iter = 200`. Classic dendrite/spiral Julia set.
- **Burning Ship** (`burning_ship`): Burning Ship at `(-0.5, -0.5)`, `zoom = 1.2`, `max_iter = 180`. Non-analytic `|Re|, |Im|` ship hull shape.
- **Newton** (`newton`): Newton iteration for `z^3 - 1 = 0` centered at `(0, 0)`, `zoom = 1.1`, `max_iter = 64`. Three-basin fractal boundary with self-similar chains.

### Metrics

- **Fractal**: Active set label.
- **Max Iter**: Current iteration cap.
- **Zoom**: Current magnification factor.
- **Center**: Current viewport center `(Re, Im)`.
- **Interior**: Percentage of sampled pixels that reached `max_iter` (inside set / unconverged).
- **Mean Escape**: Mean iteration count of pixels that escaped (or converged in Newton).

### Interaction Tips

- **Left-click / drag**: Pans the complex plane (`center_x`, `center_y` clamped to `[-2.5, 1.5] x [-1.5, 1.5]`).
- **Mouse wheel**: Zooms by `×1.18` (up) or `×0.85` (down), clamped `0.2..200x`.

### Suggested Experiments

1. Start at **Mandelbrot Seashore**, zoom to `zoom = 25` near `(-0.745, 0.11)`, and raise `max_iter` from `160` to `400`: watch `Interior %` shift as deeper points finally escape.
2. Sweep `julia_cx` and `julia_cy` on the Julia fractal: watch the set change from connected to disconnected dust (Cantor dust) across the Mandelbrot boundary.
3. In **Newton**, zoom into a junction where three basins meet: observe the Wada-basin-like infinite chains.
4. Compare **Burning Ship** with Mandelbrot: why does the Burning Ship show bilateral top-bottom asymmetry and ship-like towers?

---

## 9. Quantum Wave Packet (`quantum`)

- **Category**: Quantum
- **Render mode**: Field (128x128 grid interpolated to canvas; bilinear for magnitude/real, nearest for phase)

### Governing Equations

```text
2D time-dependent Schrodinger equation (hbar = h, m = m):
  i h d(psi)/dt = [ -(h^2 / (2 m)) laplacian + V(x, y) ] psi

Domain: [-4, 4] x [-4, 4], periodic Fourier box, grid N = 128, dx = 8 / 128 = 0.0625.
Initial packet:
  psi(x, y) = A * exp(-((x - x0)^2 + (y - y0)^2) / (2 sigma^2)) * exp(i (kx x + ky y))

Potentials V(x, y) (scaled by potential_strength s):
  harmonic:    0.5 * s * (x^2 + y^2)
  double_slit: V0 * s for |x| < 0.25 unless |y - 1| < 0.45 or |y + 1| < 0.45
  barrier:     V0 * s for |x| < 0.25
  free / vortex: V = 0
```

### Numerical Method

- **Integrator**: Second-order Strang split-step Fourier method: half-step potential phase `exp(-i V dt / (2 hbar))`, full kinetic step in Fourier space `exp(-i (hbar k^2 / (2 m)) dt / hbar)` using `fft2d`, second half-step potential phase. Exact for constant `V`; unconditionally stable and unitary (`||psi|| = 1` preserved to floating-point accuracy).
- **Diagnostics**: Kinetic energy computed in Fourier space (`hbar^2 / (2 m) * <k^2>`), potential energy and centroid/RMS width in real space.
- **Accuracy notes**: Unitary evolution conserves norm (`< 1e-4` drift tested) and energy (within ~1% with `dt = 0.02`; smaller `dt` reduces splitting error). Periodic box means fast packets wrap around domain edges instead of being absorbed. Pointer injection adds amplitude without renormalizing `norm`, so `Norm <psi|psi>` rises above `1.0` until reset.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `hbar` | Planck ħ | 0.1..2.0 (step 0.05) | 0.5 | — |
| `mass` | Mass m | 0.2..4.0 (step 0.1) | 1.0 | — |
| `potential_strength` | Potential Scale | 0.0..5.0 (step 0.05) | 1.0 | — |
| `barrier_height` | Barrier Height V₀ | 0.0..12.0 (step 0.25) | 4.0 | — |
| `packet_width` | Packet Width σ | 0.3..1.5 (step 0.05) | 0.7 | — |
| `dt` | Time Step | 0.005..0.1 (step 0.005) | 0.02 | — |
| `time_scale` | Speed | 0.1..4.0 (step 0.1) | 1.0 | — |
| `color_mode` | Field View | magnitude, phase, real | magnitude | — |

Changing `packet_width` resets the packet. Changing `potential_strength` or `barrier_height` updates `V` in place.

### Presets

- **Free Packet** (`free_packet`): `V = 0`, Gaussian packet at `(-3, 0)` with momentum `(3.0, 0.6)`, `dt = 0.02`. Demonstrates group velocity `v = hbar k / m` and quantum dispersion (width grows).
- **Harmonic Trap** (`harmonic`): `V = 0.5 x^2 + 0.5 y^2`, packet at `(2.2, 0.8)` with zero initial momentum. Demonstrates coherent oscillation inside a parabolic potential.
- **Double Slit** (`double_slit`): `V0 = 8` wall at `x = 0` with two slits at `y = ±1`, packet at `(-3.2, 0)` with `kx = 5.0`, `dt = 0.015`. Demonstrates matter-wave double-slit interference.
- **Barrier Tunneling** (`barrier`): `V0 = 3` wall at `x = 0`, packet at `(-3.2, 0)` with `kx = 3.2`, `dt = 0.015`. Demonstrates partial reflection and evanescent tunneling.
- **Vortex Pair** (`vortex_pair`): `V = 0`, two opposite-charge vortices at `x = ±1.8`, `color_mode = phase`. Demonstrates phase winding (`±2 pi`) and vortex dipole rotation/annihilation.

### Metrics

- **Norm ⟨ψ|ψ⟩**: Spatial integral `sum |psi|^2 dx^2` (starts at 1.0).
- **Energy ⟨H⟩**: `Kinetic E + Potential E`.
- **Kinetic E / Potential E**: Spectral kinetic expectation and real-space potential expectation.
- **Centroid**: Probability-weighted mean position `(cx, cy)`.
- **Width σ**: RMS radial spread about centroid (sqrt of variance `<(x-cx)^2 + (y-cy)^2>`).

### Interaction Tips

- **Left-click / drag**: Injects a Gaussian wave packet (`sigma = 0.45`, `k_x = 2.0`) at the cursor position. Adds to existing `psi` (norm increases).
- **Mouse wheel**: Unused.
- Use `Field View` = `phase` to see interference fringes and vortex singularities; `real` to see wave crests/troughs.

### Suggested Experiments

1. In **Free Packet**, compare centroid motion with `v_x = hbar k_x / m`: with `hbar = 0.5, k_x = 3.0, m = 1.0`, group speed is `1.5`. Check `Centroid` over time and watch `Width σ` grow as `sqrt(1 + (hbar t / (2 m sigma^2))^2)`.
2. In **Barrier Tunneling**, vary `Barrier Height V₀` from `0` to `12` and `hbar`: when is energy `⟨H⟩ < V₀` yet a transmitted packet still appears on the right?
3. In **Double Slit**, switch `Field View` to `phase` and `magnitude`: identify interference nodes on the far right screen.
4. In **Vortex Pair**, view `phase`: track the `2 pi` phase winding around each core and watch how the pair orbits and annihilates.

---

## 10. Ising Model (`ising`)

- **Category**: Statistical
- **Render mode**: Field (96x96 lattice scaled to canvas; optional domain-wall overlay)

### Governing Equations

```text
2D square-lattice Ising Hamiltonian (periodic boundary conditions):
  E = -J sum_{<i,j>} s_i s_j - H sum_i s_i,   s_i in {+1, -1}

Single-spin flip energy change:
  dE = 2 s_i (J * sum_{j in nbr(i)} s_j + H)

Metropolis acceptance probability:
  P(flip) = min(1, exp(-dE / T))

Critical temperature for J = 1, H = 0:
  T_c = 2 J / ln(1 + sqrt(2)) ≈ 2.269 J/k_B
```

### Numerical Method

- **Algorithm**: 2D Metropolis Monte Carlo on a `96 x 96` lattice with periodic wraparound. Each sweep attempts `N^2` spin flips in either checkerboard (red-black, two parity passes) or uniform random order. A fractional accumulator converts `sweep_speed` into integer sweeps per frame (capped at 24/frame).
- **Observables**: Magnetization per spin `m = (1/N^2) sum s_i`, energy per spin `e = (-J sum s_i s_j - H sum s_i) / N^2`, and domain-wall fraction (fraction of nearest-neighbor bonds with `s_i != s_j`).
- **Stability & accuracy**: Metropolis satisfies detailed balance for any fixed `T > 0`; checkerboard updates guarantee independent neighbors within a pass (no update bias). Near `T_c`, critical slowing down causes long autocorrelation times, so finite-size rounding of the transition appears on a `96 x 96` lattice.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `temperature` | Temperature | 0.2..5.0 (step 0.01) | 2.269 | J/kB |
| `field` | External Field | -1.0..1.0 (step 0.01) | 0.0 | h |
| `coupling` | Coupling | 0.2..2.0 (step 0.05) | 1.0 | J |
| `sweep_speed` | Sweep Speed | 1..24 (step 1) | 6 | sweeps/f |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `sweep_mode` | Update Order | checkerboard, random | checkerboard | — |
| `show_domain_walls` | Domain Walls | toggle | true | — |

### Presets

- **Ferromagnetic** (`ferromagnetic`): `T = 1.2, H = 0.05`, ordered (`+1`) init, checkerboard, 6 sweeps/frame. Low-temperature ordered phase with high `|m| ≈ 1`.
- **Critical (Tc=2.269)** (`critical`): `T = 2.269, H = 0.0`, random init, checkerboard, 4 sweeps/frame. Critical point with power-law clusters and large fluctuations.
- **Paramagnetic** (`paramagnetic`): `T = 4.5, H = 0.0`, random init, random order, domain walls off, 6 sweeps/frame. Disordered high-temperature phase with `|m| ≈ 0`.
- **Domain Wall** (`domain_wall`): `T = 1.5, H = 0.0`, left half `+1` / right half `-1`, checkerboard, 4 sweeps/frame. Demonstrates interface tension and slow wall fluctuation.
- **Nucleation** (`nucleation`): `T = 2.0, H = 0.35`, central `+1` disk in a `-1` background, random order, 8 sweeps/frame. Shows field-driven droplet growth/shrinking.

### Metrics

- **Magnetization**: Signed mean spin `m` (`-1..+1`).
- **|Magnetization|**: Absolute order parameter `|m|`.
- **Energy / spin**: Mean energy per spin.
- **Domain walls**: Percentage of nearest-neighbor bonds with opposite spins.
- **Temperature / Field**: Current `T` and `H`.

### Interaction Tips

- **Left-click / drag**: Flips spins within a radius-2 cell brush (each cell flipped at most once per stroke).
- **Mouse wheel**: Adjusts `temperature` by `±0.1 J/kB` (up increases, down decreases, clamped `0.2..5.0`).

### Suggested Experiments

1. Start at **Ferromagnetic** (`T = 1.2`) and use the mouse wheel to heat slowly toward `T_c ≈ 2.269`: watch `|Magnetization|` drop and domain walls proliferate.
2. Quench from **Paramagnetic** (`T = 4.5`) to `T = 0.5`: watch domains coarsen (Ostwald ripening / curvature-driven domain wall motion).
3. In **Critical**, set `sweep_speed = 24` and observe whether `|m|` fluctuates symmetrically around zero over long runs (finite-size critical fluctuations).
4. Apply `field = +0.3` during a cold quench: why does the domain wall drift in one direction?

---

## 11. Abelian Sandpile (`sandpile`)

- **Category**: Statistical
- **Render mode**: Field (RGBA pixels at canvas resolution; height or log-topple-count view)

### Governing Equations

```text
Discrete toppling rule (threshold th, default 4; open boundaries):
  if z(x, y) >= th:
      z(x, y)   -= th
      z(x +/- 1, y) += 1,  z(x, y +/- 1) += 1
      (for th > 4, (th - 4) grains are lost per topple)

Conservation invariant (th = 4):
  grains_added = sum(grid) + lost_grains
```

### Numerical Method

- **Relaxation**: Bulk queue-based relaxation. Each popped unstable cell topples `k = z / th` times at once (`z %= th`), pushing `k` grains to each of its 4 orthogonal neighbors (grains leaving the grid count toward `lost_grains`). Fully abelian: final stable state is independent of toppling order.
- **Sources & reset modes**: `center` (single center cell), `random` (uniform random cell), `two` (alternating `w/3` and `2w/3`), `inverted` (uniform disk `r <= 0.22 min(w,h)`). Reset modes: `empty` (all zero), `noise` (68% `th-1`, 32% `th-2`), `inverted` (outside central hole filled to `th-1`).
- **Stability & accuracy**: Queue relaxation terminates at a unique stable configuration (`z < th` everywhere). Note that `docs/physics.md` states `added = sum + 4*topplings`, which holds only for an infinite closed grid; with open boundaries the exact tested invariant is `grains_added = sum(grid) + lost_grains` (since each topple sends 4 grains to neighbors, and 1 grain lost per boundary edge crossing).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `source` | Source | center, random, two, inverted | center | — |
| `add_rate` | Grains / Frame | 1..64 (step 1) | 12 | grains/f |
| `threshold` | Topple Threshold | 4..8 (step 1) | 4 | grains |
| `pattern_mode` | Pattern Mode | height, topples | height | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `reset_mode` | Reset Mode | empty, noise, inverted | empty | — |
| `avalanche_highlight` | Avalanche Highlight | toggle | true | — |

### Presets

- **Central Point** (`central_point`): Source `center`, reset `empty`, 24 grains/frame, `pattern_mode = height`. Produces classic nested fractal sandpile cone.
- **Random Rain** (`random_rain`): Source `random`, reset `empty`, 32 grains/frame, `height`. Shows self-organized criticality under spatially uniform driving.
- **Two Sources** (`two_sources`): Source `two`, reset `empty`, 24 grains/frame, `topples` view. Two cones meet and interfere; topple count reveals wave-like relaxation patterns.
- **Inverted Hole** (`inverted_hole`): Source `inverted`, reset `inverted` (pre-filled plateau with empty center), 16 grains/frame, `height`. Inward-collapsing avalanche into the hole.
- **Avalanche** (`avalanche`): Source `center`, reset `noise` (near-critical prefill), 32 grains/frame, `topples`. Immediately active avalanches across the grid.

### Metrics

- **Source**: Active source mode label.
- **Grains Added**: Total grains injected since reset (including prefill).
- **Total Topples**: Cumulative individual toppling events.
- **Last Avalanche**: Topplings caused by the most recent single added grain.
- **Mean Avalanche**: Mean topplings per grain over the last 512 additions.
- **Lost to Sink**: Grains dropped off the open boundary (plus `th - 4` per topple when `threshold > 4`).

### Interaction Tips

- **Left-click / drag**: Adds 4 grains on press at cursor cell, then adds 1 grain per newly entered cell while dragging; holding the button also injects grains at `add_rate` from the cursor cell each frame.
- **Mouse wheel**: Changes `add_rate` by `±2` grains/frame (clamped `1..64`).

### Suggested Experiments

1. Run **Central Point** until the cone reaches the boundary: switch `Pattern Mode` to `topples` to see the Sierpinski-like fractal toppling pattern.
2. Compare `threshold = 4` vs `threshold = 6`: note how the `th - 4` extra grain loss per topple changes the steady-state height and avalanche distribution.
3. In **Random Rain**, observe `Last Avalanche` over time: most grains trigger small avalanches, but rare large ones occur—a hallmark of power-law (scale-free) avalanche statistics.
4. Use `avalanche_highlight` on **Avalanche** (noise prefill): verify visually that a single grain can trigger a system-spanning cascade.

---

## 12. Mass-Spring Cloth (`cloth`)

- **Category**: Mechanics
- **Render mode**: DrawList (spring lines colored by type/strain + pinned/grabbed node markers)

### Governing Equations

```text
Position-based Verlet integration:
  x_{t+1} = 2 x_t - x_{t-1} + a * dt^2
  a = (wind * (1 + gust(t)), gravity * 900) + pointer_force + small ripples
  gust(t) = 0.5 sin(2.1 t) + 0.25 sin(5.3 t)

Spring constraints (iterated Gauss-Seidel projection):
  F = -k (|p_j - p_i| - L_0)
  correction proportional to (dist - L_0) / dist * stiffness * 0.5

Three spring families:
  kind 0: structural (horizontal, vertical)  rest = grid spacing
  kind 1: shear (diagonals)                  rest = sqrt(2) * spacing
  kind 2: bend (2-step horizontal/vertical)  rest = 2 * spacing
```

### Numerical Method

- **Integrator**: Verlet integration with velocity damping `(1 - damping)` per substep, substepped so `h <= 0.006 s` (1..8 substeps per frame).
- **Constraints**: `iterations` passes over all live springs per substep; pinned nodes have inverse mass 0 (never displaced). Tearing: if `tear_strength > 0` and relative strain `|dist - L_0| / L_0 > tear_strength`, the spring is permanently removed.
- **Pin modes**: `0` = top corners, `1` = left edge every 2nd row plus bottom-left, `2` = four corners, `3` = entire top row.
- **Stability & accuracy**: Position-based Verlet with damped velocity and substep cap keeps the mesh finite for `stiffness <= 1.0`. Low `iterations` with high `gravity`/`stiffness` yields stretchy cloth; high `iterations` stiffens constraints.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `cols` | Columns | 4..32 (step 1) | 16 | nodes |
| `rows` | Rows | 4..32 (step 1) | 12 | nodes |
| `stiffness` | Stiffness | 0.05..1.0 (step 0.01) | 0.55 | — |
| `gravity` | Gravity g | 0.0..25.0 (step 0.1) | 9.81 | m/s² |
| `wind` | Wind | -18.0..18.0 (step 0.1) | 0.0 | — |
| `damping` | Damping | 0.0..0.4 (step 0.005) | 0.03 | — |
| `tear_strength` | Tear Strength | 0.0..6.0 (step 0.05) | 0.0 | strain |
| `iterations` | Iterations | 1..12 (step 1) | 5 | passes |

Changing `cols` or `rows` resets the mesh.

### Presets

- **Hanging Curtain** (`hanging_curtain`): `16 x 14`, `stiffness = 0.60`, `g = 9.81`, `wind = 0`, `damping = 0.030`, `tear = 0`, 5 iterations, top corners pinned.
- **Flag in Wind** (`flag_in_wind`): `20 x 12`, `stiffness = 0.50`, `g = 6.0`, `wind = 9.0`, `damping = 0.025`, 6 iterations, left edge pinned. Demonstrates traveling wave flapping.
- **Pinned Grid** (`pinned_grid`): `16 x 12`, `stiffness = 0.70`, `g = 9.81`, `wind = 2.5`, `damping = 0.050`, 6 iterations, four corners pinned. Demonstrates membrane sag and edge tension.
- **Low Gravity** (`low_gravity`): `14 x 12`, `stiffness = 0.45`, `g = 1.6`, `wind = 1.5`, `damping = 0.015`, 5 iterations, top corners pinned. Slow billowing motion.
- **Stiff Sheet** (`stiff_sheet`): `18 x 14`, `stiffness = 0.95`, `g = 12.0`, `wind = 4.0`, `damping = 0.080`, `tear = 2.2`, 10 iterations, top row pinned. Heavy stiff sheet ready to tear under pointer force or wind.

### Metrics

- **Nodes**: Total mesh vertices `cols * rows`.
- **Springs**: `active / total` spring count (drops when springs tear or are cut).
- **Kinetic E**: Sum of `0.5 * |v|^2` over unpinned nodes.
- **Mean Depth**: Mean screen `y` of free (unpinned) nodes in pixels.
- **Wind**: Current wind parameter value.

### Interaction Tips

- **Left-click / drag**: Grabs the nearest node within 36 px and drags it (temporarily pins it to the cursor); releasing frees it unless it belongs to the preset pin set.
- **Right-click**: Cuts all live springs whose midpoint lies within 22 px of the cursor.
- **Mouse wheel**: Adjusts `wind` by `±0.6` (clamped `-18..18`).

### Suggested Experiments

1. On **Stiff Sheet** (`tear = 2.2`), grab the bottom edge and pull down sharply, or right-click with the cutter: observe which spring families (structural vs shear vs bend) snap first.
2. Compare `iterations = 1` vs `12` on **Hanging Curtain**: how does constraint-pass count affect sag and bounce?
3. Turn `wind` up on **Flag in Wind** and change `cols`: does the flapping wavelength depend on grid spacing?
4. Set `damping = 0.0` and `wind = 0.0` on **Low Gravity**: watch kinetic energy persist (symplectic-like Verlet energy retention) until pointer cuts dissipate it.

---

## 13. Boids Flocking (`boids`)

- **Category**: Emergence
- **Render mode**: DrawList (oriented triangle boids colored by speed + trails + pointer attractor/repeller rings)

### Governing Equations

```text
Reynolds steering forces for boid i over neighbors j within vision radius R_v:
  Separation S: sum_{d < R_s} -(r_j - r_i) / |r_j - r_i| * (R_s - d) / R_s,  R_s = max(0.45 R_v, 12 px)
  Alignment A:  normalize(sum_j v_j)
  Cohesion  C:  normalize(sum_j (r_j - r_i))
  Steering acceleration: a = w_a (A_hat v_max - v_i) * 2.0
                            + w_c (C_hat v_max - v_i) * 1.2
                            + w_s (S_hat v_max - v_i) * 2.4
                            + pointer_force + boundary_steer
  Force clamp: |a| <= 4 * v_max
  Velocity update: v <- clamp_speed(v + a dt, 0.35 v_max, v_max),  x <- x + v dt

Polarization / order parameter:
  phi = |sum_i v_i / |v_i|| / N  in [0, 1]
```

### Numerical Method

- **Integrator**: Explicit Euler with `dt` clamped `[0.001, 0.05] s`, all-pairs neighbor loop (`O(N^2)`). Minimum distance `d2 < 1e-9` skipped.
- **Boundaries**: `wrap = true` uses toroidal wraparound (`rem_euclid`) in both neighbor deltas and motion; `wrap = false` applies inward steering within a `max(0.12 min(w,h), 30 px)` margin plus wall reflection clamp.
- **Pointer field**: Attractor (`pointer_repel = false`) or repeller (`true`) acts within `POINTER_RADIUS = 180 px`, scaled by `pointer_strength` (`0.2..3.0`).
- **Stability & accuracy**: Speed clamp `[0.35 v_max, v_max]` prevents stalling and runaway acceleration; force cap prevents numerical overshoot on close neighbors. No time-step-independent tuning; changing `dt` changes transient behavior slightly.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `count` | Boids | 40..600 (step 10) | 300 | — |
| `separation` | Separation | 0.0..3.0 (step 0.05) | 1.4 | — |
| `alignment` | Alignment | 0.0..3.0 (step 0.05) | 1.5 | — |
| `cohesion` | Cohesion | 0.0..3.0 (step 0.05) | 1.0 | — |
| `vision_radius` | Vision Radius | 20..160 (step 5) | 75 | px |
| `max_speed` | Max Speed | 20..300 (step 5) | 150 | px/s |
| `trail_length` | Trail Length | 0..24 (step 1) | 10 | steps |
| `wrap` | Wrap Edges | toggle | true | — |

Changing `count` resets and respawns the flock.

### Presets

- **Murmuration** (`murmuration`): 300 boids, `sep = 1.4, ali = 1.5, coh = 1.0`, `vision = 75 px`, `max_speed = 150 px/s`, trail 10, wrap on. Random initial positions/velocities forming a coherent swirling flock.
- **Vortex** (`vortex`): 240 boids, `sep = 1.0, ali = 1.8, coh = 1.4`, `vision = 90`, `max_speed = 170`, trail 14; initialized on an annulus with tangential velocity. Forms a rotating ring/vortex.
- **Predator / Attractor** (`predator`): 260 boids, `sep = 1.6, ali = 1.6, coh = 0.7`, `vision = 85`, `max_speed = 165`, trail 12; starts with pointer active as a repeller at screen center. Move the mouse to herd or scatter the flock.
- **Split Flock** (`split`): 300 boids in two opposing groups (`y = ±0.75 max_speed`, low cohesion `0.25`), `vision = 65`, `max_speed = 150`, trail 9. Demonstrates group splitting/merging.
- **Tight Swarm** (`swarm`): 200 boids, high cohesion `1.6`, low alignment `0.7`, `vision = 55`, `max_speed = 110`, trail 6. Dense cohesive ball rather than broad ribbon.

### Metrics

- **Boids**: Current boid count.
- **Order φ**: Global polarization `|mean(unit velocity)|` (`0` = disordered, `1` = all heading same way).
- **Mean Speed**: Average speed in `px/s` (lies between `0.35 v_max` and `v_max`).
- **Avg Neighbors**: Mean number of boids inside `vision_radius` per boid.
- **Boundary**: `Wrap` or `Steer` indicator.

### Interaction Tips

- **Left-click / drag**: Places an attractor at the cursor (`buttons` without right bit); boids within 180 px steer toward it.
- **Right-click / right-drag**: Places a repeller; boids steer away from it.
- **Mouse wheel**: Scales `pointer_strength` by `×1.15` (up) or `×0.85` (down), clamped `0.2..3.0`.

### Suggested Experiments

1. In **Murmuration**, set `alignment = 0`: observe whether `Order φ` collapses toward zero and the flock disperses into a swarm or ring.
2. Vary `vision_radius` from `20` to `160 px` at fixed weights: explain the non-monotonic effect on `Order φ` and `Avg Neighbors` (too short = disconnected, too long = global averaging).
3. In **Predator / Attractor**, toggle between left-drag attractor and right-drag repeller to steer the flock through a narrow gap or split it in two.
4. Turn `wrap` off: compare `Order φ` and boundary clustering (steer mode packs boids along edges). Why does toroidal topology change large-scale flock coherence?

---

## Quick Comparison Table

| ID | Name | Category | Render | Method | Primary Metric |
|---|---|---|---|---|---|
| `nbody` | N-Body Gravity | Gravity | DrawList | Barnes-Hut + leapfrog | Energy Drift % |
| `fluid` | Lattice Boltzmann Fluid | Fluid | Field | D2Q9 BGK LBM | Mean Speed |
| `wave` | Wave Interference | Waves | Field | Explicit FD (CFL <= 0.45) | Wave Energy |
| `pendulum` | Double Pendulum Chaos | Chaos | DrawList | RK4 (substep <= 4 ms) | Max Divergence |
| `lorenz` | Strange Attractors | Chaos | DrawList | RK4 + variational tangent | Lyapunov λ |
| `reaction` | Reaction-Diffusion | Patterns | Field | Explicit Euler Gray-Scott | B mass |
| `plasma` | Charged Particle Plasma | Electromagnetism | DrawList | Boris pusher | Mean Kinetic E |
| `fractal` | Fractal Explorer | Fractals | Field | Smooth escape-time / Newton | Mean Escape |
| `quantum` | Quantum Wave Packet | Quantum | Field | Split-step Fourier (FFT2D) | Width σ |
| `ising` | Ising Model | Statistical | Field | Metropolis Monte Carlo | Magnetization |
| `sandpile` | Abelian Sandpile | Statistical | Field | Queue relaxation (abelian) | Avalanche Size |
| `cloth` | Mass-Spring Cloth | Mechanics | DrawList | Verlet + constraint projection | Kinetic Energy |
| `boids` | Boids Flocking | Emergence | DrawList | Reynolds steering (Euler) | Order φ |
| `slime_mold` | Slime Mold (Physarum polycephalum) | Biology | Field | Multi-agent chemotaxis + Tero–Nakagaki flow network | Trail Mass |
| `double_pendulum` | Double Pendulum Chaos | Mechanics | DrawList | Explicit midpoint (8 substeps, h <= 0.01) | Energy (normalized) |
| `bz_reaction` | Belousov–Zhabotinsky Reaction | Chemistry | Field | Explicit Euler Oregonator (128x128 periodic, 4 substeps) | Excited Fraction |
| `kelvin_helmholtz` | Kelvin–Helmholtz Instability | Fluid | DrawList | Regularized 2D point-vortex O(N^2) Euler | Enstrophy |
| `turing` | Turing Patterns (Morphogenesis) | Biology | Field | Explicit Euler Gierer–Meinhardt (128x128 periodic) | Pattern Contrast |
| `hopfield` | Hopfield Network Memory | Complex Systems | DrawList | Hebbian outer-product + asynchronous Glauber/Metropolis updates | Overlap |
| `rayleigh_benard` | Rayleigh–Bénard Convection | Fluid | Field | 2D Boussinesq thermal convection (96x64) | Kinetic Energy |
| `ising_3d` | 3D Ising Model | Statistical | DrawList | 3D cubic-lattice Metropolis Monte Carlo (10x10x10) | Magnetization |
| `lotka_volterra` | Lotka–Volterra Predator–Prey | Complex Systems | DrawList | RK4 coupled ODEs (8 substeps, h <= 0.02) | Prey |
| `chua_circuit` | Chua's Circuit | Chaos | DrawList | RK4 piecewise-linear Chua diode (12 substeps, h <= 0.01) | x |
| `coupled_pendulums` | Coupled Pendulum Chain | Mechanics | DrawList | Symplectic Euler coupled pendulums (4 substeps, h <= 0.01) | Total Energy |
| `izhikevich_network` | Izhikevich Spiking Network | Neuroscience | DrawList | Wave 35 full implementation: 100-neuron Izhikevich ODEs (Euler, all-to-all spikes) | Firing Rate |
| `three_body` | Three-Body Problem | Gravity | DrawList | Direct softened 3-body gravity (8 substeps, h <= 0.005) | Energy |
| `fitzhugh_nagumo` | FitzHugh–Nagumo Excitable Medium | Neuroscience | Field | Explicit Euler 2D FitzHugh–Nagumo (96x96 periodic) | Excited Fraction |
| `mandelbulb` | Mandelbulb Fractal | Fractals | Field | Spherical-coordinate raymarched Mandelbulb DE | Mean Iterations |
| `rossler_attractor` | Rössler Attractor | Chaos | DrawList | RK4 Rössler system (12 substeps, 3D projection) | z |
| `rayleigh_taylor` | Rayleigh–Taylor Instability | Fluid | Field | Wave 35 full implementation: Variable-density vorticity–density Boussinesq (96x64) | Mixing Fraction |
| `fpu_chain` | FPU Nonlinear Chain | Mechanics | DrawList | Velocity Verlet FPU lattice (128 masses, α/β springs) | Recurrence |
| `quantum_walk` | Discrete Quantum Walk | Quantum | DrawList | 1D discrete-time coin + shift quantum walk (256 sites) | Spread (σ) |

---

## 14. Three-Body Problem (`three_body`)

- **Category**: Gravity
- **Render mode**: DrawList (three mass-scaled bodies and fading orbit trails)

### Governing Equations

```text
Softened 3-body gravitational acceleration:
  r_i'' = G * sum_{j != i} m_j (r_j - r_i) / (|r_j - r_i|^2 + eps^2)^(3/2)

Total mechanical energy:
  E = sum_i 0.5 * m_i * |v_i|^2
      - sum_{i < j} G * m_i * m_j / sqrt(|r_j - r_i|^2 + eps^2)
```

### Numerical Method

- **Integrator**: Symplectic Euler (kick then drift) with 8 substeps per frame and step size `h = min(dt * time_scale * 1.5 / 8, 0.005)`; state positions and velocities are tracked in `f64`.
- **Trails**: Per-body history capped at `trail_length` points (`20..1200`).
- **Stability & accuracy**: Softening `eps` regularizes close encounters; the substep cap `h <= 0.005` keeps the figure-eight choreography stable at default `dt`. The `Energy` metric reports `E / |E_0|` normalized to the reset baseline.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | figure_eight, lagrange, chaotic, hierarchical, burrau | figure_eight | — |
| `g` | Gravity G | 0.1..5.0 (step 0.1) | 1.0 | — |
| `m1` | Mass 1 | 0.1..5.0 (step 0.1) | 1.0 | — |
| `m2` | Mass 2 | 0.1..5.0 (step 0.1) | 1.0 | — |
| `m3` | Mass 3 | 0.1..5.0 (step 0.1) | 1.0 | — |
| `softening` | Softening | 0.01..0.3 (step 0.01) | 0.05 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `trail_length` | Trail Length | 20..1200 (step 20) | 400 | steps |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `seed` or switching presets triggers `reset()`.

### Presets

- **Figure-Eight Choreography** (`figure_eight`): Chenciner–Montgomery equal-mass periodic choreography (`m = 1` each, exact initial positions and velocities).
- **Lagrange Triangle** (`lagrange`): Three equal masses on a rotating equilateral triangle of radius `1.0`.
- **Chaotic Scattering** (`chaotic`): Asymmetric initial positions and velocities producing close encounters and ejection.
- **Hierarchical Binary** (`hierarchical`): Close equal-mass binary with a distant third body on a wider orbit.
- **Pythagorean Problem** (`burrau`): Burrau's `3-4-5` masses at rest at `(1, 3)`, `(-2, -1)`, `(1, -1)` exhibiting chaotic close encounters and ejection.

### Metrics

- **Energy**: Normalized total energy `E / |E_0|` (primary metric).
- **Steps**: Integration steps executed since reset.

### Interaction Tips

- **Left-click**: Adds a tangential velocity kick to body 1 proportional to the cursor offset from center.
- **Mouse wheel**: Unused.

### Suggested Experiments

1. Load **Figure-Eight Choreography** and compare `Energy` stability at default `softening = 0.05` vs `softening = 0.01` and `0.3`: identify where softening distorts the periodic orbit.
2. Run **Lagrange Triangle** and vary `m1`, `m2`, `m3` away from equal masses: watch the equilateral orbit destabilize into chaotic motion.
3. Load **Pythagorean Problem** (`burrau`): track how the `3-4-5` masses approach, exchange momentum, and eject one body while `Energy` remains conserved.
4. Use **Hierarchical Binary** and left-click to kick body 1: test how small perturbations destabilize the outer orbit or alter binary eccentricity.

---

## 15. FitzHugh–Nagumo Excitable Medium (`fitzhugh_nagumo`)

- **Category**: Neuroscience
- **Render mode**: Field (RGBA, fixed 96x96 toroidal grid; `fire` colormap)

### Governing Equations

```text
Two-variable FitzHugh–Nagumo nerve model on a 2D periodic tissue:
  dv/dt = v - v^3 / 3 - w + D * laplacian(v) + I + pulse(t)
  dw/dt = epsilon * (v + beta - gamma * w)

Discrete update (explicit Euler, 5-point periodic Laplacian):
  v_next = clamp(v + h * dv, -3, 3)
  w_next = clamp(w + h * dw, -2, 3)
  h = min(dt * time_scale * 4.0, 0.4)
```

### Numerical Method

- **Grid**: Fixed `96 x 96` periodic cells (`N = 96`), updated in-place into double buffers `vn`, `wn`.
- **Excitation**: `v` acts as membrane potential (excitable above `0`), `w` as slow recovery variable; `periodic` preset adds a sinusoidal forcing `pulse(t) = 0.25 sin(0.4 * steps)`.
- **Stability & accuracy**: Explicit Euler with `h <= 0.4` and clamping to `[-3, 3]` / `[-2, 3]` keeps the excitable waves bounded; smaller `epsilon` widens action-potential duration and slows recovery.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | traveling_pulse, spiral_wave, periodic, quiescent, depressed | traveling_pulse | — |
| `stimulus` | Stimulus Current I | 0.0..1.0 (step 0.02) | 0.3 | — |
| `epsilon` | Recovery ε | 0.01..0.3 (step 0.01) | 0.08 | — |
| `beta` | Threshold β | 0.0..1.5 (step 0.05) | 0.7 | — |
| `gamma` | Recovery γ | 0.2..2.0 (step 0.05) | 0.8 | — |
| `diffusion` | Diffusion D | 0.05..1.0 (step 0.05) | 0.3 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | v, w, both | v | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Traveling Action Potential** (`traveling_pulse`): Excited left edge (`v = 1.5` column `x = 0`, `v = 0.8` column `x = 1`) launching a planar wave across the tissue.
- **Spiral Wave** (`spiral_wave`): Broken-wave initial condition along `x = N/2` (`v = 1.5` upper half, `-1.0` lower half, `w = 0.4`) curling into a rotating spiral.
- **Periodic Oscillation** (`periodic`): Elevated `stimulus = 0.45`, noisy initial state, and sinusoidal pacing forcing.
- **Quiescent** (`quiescent`): Resting tissue (`v = -1`, `w = 0`) below threshold.
- **Depressed / Refractory** (`depressed`): Hyperpolarized `v = -1.2` with elevated recovery `w = 0.6`.

### Metrics

- **Excited Fraction**: Fraction of cells with `v > 0` (primary metric).
- **Mean Recovery**: Spatial mean of recovery variable `w`.
- **Steps**: Total Euler steps executed.

### Interaction Tips

- **Left-click / drag**: Excites a `4 x 4` cell patch to `v = 1.5`.
- **Right-click / drag**: Sets a `4 x 4` patch to refractory `w = 1.5`.
- **Mouse wheel**: Unused.
- Switch `View Mode` between `v` (membrane), `w` (recovery), and `both` to inspect the refractory tail.

### Suggested Experiments

1. Load **Traveling Action Potential** and raise `diffusion` from `0.05` to `1.0`: observe how wavefront speed increases with `D`.
2. Load **Spiral Wave** and change `epsilon` from `0.08` to `0.02`: watch the spiral period lengthen and the core meander.
3. In **Traveling Action Potential**, right-drag a refractory band (`w = 1.5`) ahead of the wave: verify the wave blocks or bends around the refractory zone.
4. Switch to **Depressed / Refractory** and left-click to fire a pulse: explain why the wave fails to propagate until `w` decays.

---

## 16. Mandelbulb Fractal (`mandelbulb`)

- **Category**: Fractals
- **Render mode**: Field (RGBA; distance-estimator raymarch output; `copper` colormap)

### Governing Equations

```text
3D Mandelbulb iteration in spherical coordinates (r, theta, phi):
  (x, y, z) -> r^p * (sin(p theta) cos(p phi), sin(p theta) sin(p phi), cos(p theta)) + c
  p = power (default 8.0)

Distance estimator:
  DE = 0.5 * |z| * ln|z| / |dz|
```

### Numerical Method

- **Rendering**: Sphere-traced 3D fractal with animated camera yaw (`yaw += dt * 60 * time_scale * 0.01 * rotation_speed`), configurable `iterations`, `zoom`, `light_angle`, and three view modes (`shaded`, `orbit`, `depth`).
- **Stability & accuracy**: Higher `iterations` resolves finer surface detail at increased cost; lower `power` (e.g., `3.0`) rounds the bulb into smoother lobes, while larger `power` produces sharper ridges.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Preset | classic, power3, detail, zoom, satellite | classic | — |
| `power` | Mandelbulb Power | 2.0..12.0 (step 0.1) | 8.0 | — |
| `iterations` | Iterations | 3..14 (step 1) | 8 | iter |
| `zoom` | Zoom | 0.5..4.0 (step 0.05) | 1.6 | x |
| `rotation_speed` | Rotation Speed | 0.0..1.0 (step 0.02) | 0.15 | — |
| `light_angle` | Light Angle | 0..360 (step 5) | 45 | ° |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | shaded, orbit, depth | shaded | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Classic Mandelbulb** (`classic`): `power = 8.0, iterations = 8, zoom = 1.6`.
- **Cubic Bulb** (`power3`): `power = 3.0, iterations = 9, zoom = 1.8` for smoother bulbous lobes.
- **High Detail** (`detail`): `power = 8.0, iterations = 12, zoom = 1.7`.
- **Close-Up Zoom** (`zoom`): `power = 8.0, iterations = 10, zoom = 3.0`.
- **Satellite Bulb** (`satellite`): `power = 9.0, iterations = 10, zoom = 2.2`.

### Metrics

- **Power**: Current Mandelbulb exponent `p`.
- **Mean Iterations**: Mean iteration count per pixel (primary metric).
- **Steps**: Animation steps executed.

### Interaction Tips

- **Left-click / drag**: Rotates the view (`yaw += (x / width - 0.5) * 0.2`).
- **Mouse wheel**: Unused.
- Switch `View Mode` between `shaded`, `orbit` (orbit-trap colouring), and `depth` (iteration depth).

### Suggested Experiments

1. Load **Classic Mandelbulb** (`p = 8`) and sweep `power` from `8.0` to `3.0` and `2.0`: observe how the fractal lobes transform and symmetries change.
2. Compare **High Detail** (`iterations = 12`) vs `iterations = 3` at fixed `power = 8.0`: watch fine ridges appear as `Mean Iterations` rises.
3. Rotate `light_angle` from `45°` to `180°` and compare shading shadows across the bulb surface.
4. Switch `view_mode` between `shaded`, `orbit`, and `depth` on **Satellite Bulb**: explain what each visual encoding reveals about the underlying distance estimator.


---

## 17. Rössler Attractor (`rossler_attractor`)

- **Category**: Chaos
- **Render mode**: DrawList (3D perspective-projected trail + head glow, copper palette)

### Governing Equations

```text
Rössler system (parameters a, b, c):
  dx/dt = -y - z
  dy/dt =  x + a y
  dz/dt =  b + z (x - c)

Phase-space divergence:
  div F = a + x - c
```

### Numerical Method

- **Integrator**: Classical RK4 on `(x, y, z)`, 12 substeps per frame with `h = min(dt * time_scale * 3.0 / 12, 0.01)`.
- **Bounds**: Clamps `x, y` to `[-60, 60]` and `z` to `[-10, 80]` to guard against blow-up.
- **Trail & projection**: Appends `(x, y, z)` to a trail capped at `trail_length` (`50..2000`, default `900`); projected with an auto-rotating yaw angle (`angle += 0.002` per step, scale `0.05 * min(w, h)`, `z` scaled by `0.8`, `y` by `0.35`).
- **Stability & accuracy**: Fixed RK4 substep cap `h <= 0.01` keeps the single-scroll spiral and z-spikes accurate; extreme `a, b, c` can push trajectories into clamping.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `a` | Parameter a | 0.05..0.4 (step 0.01) | 0.2 | — |
| `b` | Parameter b | 0.05..1.0 (step 0.01) | 0.2 | — |
| `c` | Parameter c | 1.0..12.0 (step 0.1) | 5.7 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `trail_length` | Trail Length | 50..2000 (step 50) | 900 | steps |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Classic Rössler** (`classic`): `a = 0.2, b = 0.2, c = 5.7`. Standard single-scroll band attractor with sharp z-spikes.
- **Period Doubling** (`period_doubling`): `a = 0.2, b = 0.2, c = 4.0`. Near the period-doubling cascade between periodic and chaotic spirals.
- **Funnel Chaos** (`funnel`): `a = 0.1, b = 0.1, c = 14.0`. Wider funnel with larger excursions and frequent z-spikes.
- **Möbius Band** (`möbius`): `a = 0.1, b = 0.1, c = 4.0`. Thin twisted band regime.
- **Sparse Chaos** (`sparse`): `a = 0.2, b = 0.2, c = 6.5`. Wider spiral spacing with less dense folding.

### Metrics

- **x / y / z**: Current phase-space coordinates.
- **z**: Current vertical coordinate (primary metric, drives the telemetry plot).
- **Steps**: RK4 frames integrated since reset.

### Interaction Tips

- **Left-click**: Nudges `x` and `z` by `+0.2`, kicking the trajectory onto a nearby orbit.
- **Mouse wheel**: Unused.

### Suggested Experiments

1. Load **Classic Rössler** and watch `z` spike each time the trajectory completes a spiral loop; compare spike spacing in **Period Doubling** (`c = 4.0`) vs **Funnel Chaos** (`c = 14.0`).
2. Sweep `c` from `2.5` to `6.5` at fixed `a = b = 0.2`: locate the transition from periodic orbit (period-1/2/4) to banded chaos.
3. In **Classic Rössler**, left-click repeatedly to perturb `(x, z)`: explain why the trajectory relaxes back onto the same attractor but with different spike timing.

---

## 18. Rayleigh–Taylor Instability (`rayleigh_taylor`)

- **Category**: Fluid
- **Render mode**: Field (RGBA, fixed 96x64 grid resampled to viewport; `coolwarm` colormap)

### Governing Equations

```text
Variable-density Boussinesq vorticity–density equations (2D, 96 x 64):
  d(omega)/dt + u . grad(omega) = nu * laplacian(omega) - g * A * d(rho)/dx
  d(rho)/dt   + u . grad(rho)   = kappa * laplacian(rho)
  laplacian(psi) = -omega,   u = (d psi / dy, -d psi / dx)

Initial interface:
  y_iface(x) = 0.35 + perturbation * 0.5 * cos(2 pi x / W)
  rho = 1 for y < y_iface, else 0 (light)
Buoyancy parameter: g_eff = gravity * atwood
Mixing fraction: fraction of cells with 0.2 < rho < 0.8
```

### Numerical Method

- **Grid**: Fixed `96 x 64` (`GX = 96`, `GY = 64`) with periodic horizontal wrapping and zero-vorticity boundary columns at `x = 0` and `x = 95`.
- **Update**: Explicit Euler with `h = min(dt * time_scale * 2.0, 0.2)`; vorticity update adds viscosity `nu * lap(omega)` and buoyancy torque `-g * A * d(rho)/dx`, clamped to `[-80, 80]`; density diffuses by `kappa * lap(rho)` and clamps to `[0, 1]`.
- **Stability & accuracy**: Explicit diffusion requires `h * max(nu, kappa) < 0.25`; the `h <= 0.2` cap and clamps keep the interface bounded. Lower `viscosity`/`diffusion` sharpens filaments and fingers; higher values smooth mixing.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `atwood` | Atwood Number | 0.1..0.95 (step 0.05) | 0.6 | — |
| `gravity` | Gravity | 0.1..3.0 (step 0.1) | 1.0 | — |
| `viscosity` | Viscosity | 0.005..0.2 (step 0.005) | 0.02 | — |
| `diffusion` | Diffusion | 0.001..0.05 (step 0.001) | 0.005 | — |
| `perturbation` | Perturbation | 0.0..0.3 (step 0.01) | 0.05 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | density, vorticity, speed | density | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `perturbation` or `seed` resets the density interface.

### Presets

- **Single-Mode Mushroom** (`single_mode`): Single cosine interface perturbation producing a rising mushroom bubble and falling spike.
- **Multi-Mode Fingers** (`multi_mode`): Shorter-wavelength perturbations producing multiple competing fingers.
- **Bubble & Spike** (`bubble_spike`): Strong Atwood contrast highlighting bubble rise and spike fall.
- **Weak Gravity** (`weak_gravity`): Low `gravity` slowing the linear growth rate.
- **Turbulent Mixing** (`turbulent`): High perturbation and low viscosity/diffusion driving chaotic mixing.

### Metrics

- **Mixing Fraction**: Fraction of grid cells with `0.2 < rho < 0.8` (primary metric).
- **Steps**: Time steps executed since reset.

### Interaction Tips

- **Left-click**: Flips density (`rho -> 1 - rho`) in a `5 x 5` cell patch and adds vorticity `+3.0`, seeding local bubbles/spikes.
- **Mouse wheel**: Unused.
- Switch `View Mode` between `density`, `vorticity`, and `speed` to inspect the interface and vortex roll-up.

### Suggested Experiments

1. Compare **Single-Mode Mushroom** vs **Multi-Mode Fingers**: watch how the interface perturbation wavelength selects the number of rising bubbles and `Mixing Fraction` growth rate.
2. Raise `atwood` from `0.1` to `0.95` at fixed `gravity = 1.0`: measure how the buoyancy forcing `g * A` accelerates growth and sharpens spikes.
3. Sweep `viscosity` from `0.005` to `0.2` and `diffusion` from `0.001` to `0.05`: observe how dissipation damps fine fingers and slows the rise in `Mixing Fraction`.

---

## 19. 2D Maxwell FDTD (`maxwell_2d`)

- **Category**: Electromagnetism
- **Render mode**: Field (RGBA, fixed 128x96 grid resampled to viewport; `coolwarm` colormap)

### Governing Equations

```text
2D Maxwell curl equations in TMz polarization (Ez, Hx, Hy):
  ∂Hx/∂t = -∂Ez/∂y
  ∂Hy/∂t =  ∂Ez/∂x
  ∂Ez/∂t = (1/ε)(∂Hy/∂x - ∂Hx/∂y - σEz - Jz)

Source at (src_x, GY/2):
  CW:    Jz(t) = sin(0.25 * frequency * t)
  Pulse: Jz(t) = exp(-((t - 20) / 8)^2) * sin(0.25 * frequency * t)
```

### Numerical Method

- **Grid & substeps**: Fixed `128 x 96` grid (`GX = 128`, `GY = 96`), `c = 0.5`; each frame runs 4 substeps with `h = min(dt * time_scale * 8.0, 0.4)`.
- **Yee update**: Half-grid finite differences for `Hx` and `Hy`, followed by `curl = (Hy[i] - Hy[i-1]) - (Hx[i] - Hx[i-GX])` and `Ez += c * h * curl / max(ε, 0.2)`, clamped to `[-20, 20]`.
- **Boundaries**: A 4-cell border frame (`x < 4 || y < 4 || x > GX - 5 || y > GY - 5`) multiplies `Ez` by `0.985` per substep as a sponge absorber.
- **Obstacles & presets**: Barrier cells at `x = 0.55 * GX` (2 cells thick) are filled with high permittivity (`ε = 20`) according to preset: `double_slit` leaves two slits at `GY/2 ± 8`, `waveguide` walls off top/bottom (`y < 20 || y > GY - 21`), `cavity` adds top/bottom walls and a central aperture, while `lens` and `scattering` start clear for pointer-placed dielectrics.
- **Stability & accuracy**: FDTD Courant stability requires `c * h <= 1 / sqrt(2) ≈ 0.707`; the `h <= 0.4` cap with `c = 0.5` keeps `c * h <= 0.2`. Higher `ε` slows local phase velocity (`v = c / sqrt(ε)`) and bends wavefronts.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `frequency` | Source Frequency | 2.0..40.0 (step 0.5) | 12.0 | — |
| `epsilon_bg` | Background εr | 1.0..4.0 (step 0.05) | 1.0 | — |
| `epsilon_obs` | Obstacle εr | 1.0..12.0 (step 0.5) | 4.0 | — |
| `source_x` | Source X | 0.1..0.9 (step 0.01) | 0.2 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `source_mode` | Source Mode | cw, pulse | cw | — |
| `view_mode` | View Mode | ez, hy, energy | ez | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Double Slit Interference** (`double_slit`): High-`ε` barrier at `x = 0.55 W` with two slits at `GY/2 ± 8`, demonstrating wave diffraction and interference.
- **Dielectric Lens** (`lens`): Clear background (`ε = 1`) for sculpting a high-`ε` lens with right-drag to focus transmitted wavefronts.
- **Waveguide** (`waveguide`): High-`ε` walls along the top and bottom edges (`y < 20 || y > GY - 21`), guiding a confined TMz mode.
- **Scattering** (`scattering`): Clear domain for probing Mie/Rayleigh-like scattering around right-dragged dielectric obstacles.
- **Resonant Cavity** (`cavity`): High-`ε` walls forming a partially enclosed cavity with a central aperture, supporting standing cavity resonances.

### Metrics

- **Field Energy**: Mean `Ez^2` over the grid (primary metric).
- **Max |Ez|**: Maximum absolute electric field amplitude.
- **Steps**: Frame steps executed since reset.

### Interaction Tips

- **Left-click / drag**: Stamps a `3 x 3` cell impulse source (`Ez = 2.0`).
- **Right-click / drag**: Paints `3 x 3` dielectric obstacle cells with `ε = epsilon_obs`.
- Switch `View Mode` between `ez` (electric field), `hy` (magnetic field), and `energy` (`Ez^2`).

### Suggested Experiments

1. Run **Double Slit Interference** and sweep `frequency` from `6.0` to `30.0`: watch fringe spacing tighten as wavelength shrinks.
2. In **Dielectric Lens**, right-drag a convex lens shape with `epsilon_obs = 6.0` and focus a Gaussian pulse from the left; compare focal distance against a flat slab.
3. Switch to `view_mode = hy` and `energy` in **Waveguide** and **Resonant Cavity**: observe the standing-wave nodes and `Field Energy` fluctuations as cavity modes build up.

---

## 20. Orbital Resonances (`orbital_resonance`)

- **Category**: Gravity
- **Render mode**: DrawList (Sun, planet, asteroid particles and orbital trails; `copper` palette)

### Governing Equations

```text
Circular restricted three-body problem (heliocentric frame with indirect planet term):
  r'' = -GM_sun r / |r|^3 + GM_p [ (r_p - r) / |r_p - r|^3 - r_p / R_p^3 ]

Planet orbit (exact circular):
  R_p = planet_radius,  omega_p = sqrt(1 / R_p^3),  v_p = sqrt(1 / R_p)
Asteroid initialization:
  v = sqrt(1 / r), tangent to circular orbit
```

### Numerical Method

- **Integrator**: Symplectic kick-drift Euler with 4 substeps per frame (`h = min(dt * time_scale * 0.6 / 4, 0.02)`). The planet advances analytically by `ang = omega_p * h` each substep.
- **Forces**: Solar gravity `-r / |r|^3` plus direct planet attraction and the indirect acceleration `-GM_p r_p / R_p^3`.
- **Trails & rendering**: Up to `MAXA = 600` asteroids (default 300) with per-asteroid trail buffers capped at `trail_length`; trails rendered in cyan-blue with bright asteroid dots, yellow Sun, and orange planet.
- **Stability & accuracy**: `h <= 0.02` limits close-encounter kick error. Mean-motion resonances where `R_p / r = p / q` carve depleted gaps (Kirkwood gaps) and trap co-orbital Trojans around `L4`/`L5` (`±60°` from the planet).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `asteroids` | Asteroids | 50..600 (step 50) | 300 | — |
| `planet_mass` | Planet Mass | 0.0005..0.01 (step 0.0005) | 0.001 | — |
| `planet_radius` | Planet Orbit Radius | 1.5..4.0 (step 0.1) | 2.5 | — |
| `eccentricity` | Asteroid Spread | 0.0..0.25 (step 0.01) | 0.05 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `trail_length` | Trail Length | 0..120 (step 10) | 40 | steps |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `asteroids`, `planet_radius`, or `seed` resets the asteroid belt.

### Presets

- **Kirkwood Gaps** (`kirkwood`): `r = 1.6 + 2.0 * u` across the belt; shows resonance gaps where asteroids are cleared by repeated conjunctions with the planet.
- **Trojan Clouds** (`trojan`): Asteroids clustered near `L4` (`60°` ahead of the planet, `r ≈ R_p`) librating around the triangular Lagrange point.
- **Plutinos (3:2)** (`plutinos`): Asteroids near `r ≈ 3.9` (the 3:2 resonance with a `R_p = 2.5` planet) librating in mean-motion resonance.
- **Inner Belt** (`inner_belt`): Compact belt at `r = 1.5..2.0` inside the planet's orbit.
- **Scattered Disk** (`scattered`): Wide radial distribution `r = 2.0..5.5` showing chaotic scattering and ejection by close encounters.

### Metrics

- **Mean Radius**: Mean heliocentric distance of asteroids (primary metric).
- **Resonant Fraction**: Fraction of asteroids within tolerance of 2:1 (`R_p/r ≈ 2`), 3:1 (`≈ 3`), or 3:2 (`≈ 1.5`) resonance.
- **Steps**: Frame steps executed since reset.

### Interaction Tips

- **Left-click**: Sets `planet_radius` to the click distance from the center (clamped `1.5..4.0`) and resets the belt.
- **Mouse wheel**: Unused.

### Suggested Experiments

1. Load **Kirkwood Gaps** and increase `planet_mass` from `0.0005` to `0.01`: watch gap widths and chaos grow as planetary perturbations strengthen.
2. Run **Trojan Clouds** and sweep `planet_mass`: compare libration stability around `L4` at low vs high planet mass.
3. Load **Plutinos (3:2)** and compare asteroid clustering at `r ≈ 3.9` against a uniform **Scattered Disk**; left-click at different radii to observe how resonance radii shift with `planet_radius`.
