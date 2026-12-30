# Aether Simulations Reference — Extended Set

Supplement to `docs/simulations.md`. Covers the extended simulation set registered in `crates/aether-core/src/sims/mod.rs`, including the Wave 10 additions (`soliton`, `em_wave`, `hydrogen`, `brownian`, `crystal_growth`, `seismic`).

Units marked `—` are dimensionless simulation units. Pointer `buttons` bitmask follows DOM MouseEvent conventions: `1` = left, `2` = right, `4` = middle.

---

## 1. Ray Optics Lab (`rayoptics`)

- **Category**: Optics
- **Render mode**: DrawList (segments, lens/mirror geometry, focal markers, source ring)

### Governing Equations

```text
Snell refraction:    n1 sin(theta1) = n2 sin(theta2)
Reflection:          d' = d - 2 (d . n) n
Thin lens mapping:   y_out = -y_rel / f   (paraxial ray at height y_rel from optical axis)
Spherical mirror:    y = -x^2 / (4 f)     (parabolic approximation about vertex)
Prism dispersion:    n_g(lambda) = 1.52 + dispersion * (lambda - 0.5) * 4
```

### Numerical Method

- **Type**: Static geometric ray tracer (`step()` is a no-op; `trace()` runs on construction, reset, and any control or pointer update).
- **Tracing**: Analytic ray–surface intersections. Lens scenes apply the thin-lens deflection once at the lens plane and propagate segments to the viewport boundary; mirror scenes solve the quadratic intersection against the curved surface and reflect iteratively up to `bounces`; prism refracts through two triangle edges; TIR applies Snell's law and reflects when `sin(theta_i) > 1 / n_g` (`n_g = 1.50`).
- **Stability**: Deterministic double-precision geometry; `k = 1 - eta^2 (1 - cos^2 theta)` negative signals total internal reflection.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `scene` | Scene | convex_lens, concave_mirror, prism, tir, bench | convex_lens | — |
| `ray_count` | Rays | 3..21 (step 2) | 9 | — |
| `dispersion` | Dispersion | 0.0..0.12 (step 0.005) | 0.04 | — |
| `lens_focal` | Lens Focal | 0.10..0.45 (step 0.01) | 0.22 | — |
| `mirror_curvature` | Mirror Curvature | 0.15..0.80 (step 0.01) | 0.32 | — |
| `bounces` | Max Bounces | 1..12 (step 1) | 6 | — |
| `show_normals` | Show Normals | toggle | true | — |

### Presets

- **Convex Lens Focus** (`convex_lens`): Parallel fan converges at `x = lens_pos.x + f`.
- **Concave Mirror** (`concave_mirror`): Reflective curve at `x = 0.18` with focal marker at `0.18 - f`.
- **Prism Rainbow Dispersion** (`prism`): Triangular glass prism (`n_g ≈ 1.52`) separates rays by wavelength.
- **Total Internal Reflection** (`tir`): Rays inside an `n = 1.5` block hit a tilted top face past the critical angle (`~41.8°`).
- **Lens Bench** (`bench`): Lens scene with the lens offset at `x = -0.15`.

### Metrics

- **Rays Traced**: Number of rays traced in the active scene.
- **Max Bounces**: Highest bounce count reached.
- **Focal Estimate**: Active focal length `f` in normalized units.
- **Dispersion Angle**: Angular spread in degrees between extreme prism rays (non-zero in `prism`).

### Interaction Tips

- **Left-click / drag on source**: Moves the ray source within `[-0.9, 0.6] x [-0.6, 0.6]`.
- **Left-click / drag on lens or mirror**: Repositions the lens (`lens_pos`, also updates `lens_focal`) or adjusts `mirror_curvature`.

---

## 2. Kuramoto Synchronization (`kuramoto`)

- **Category**: Emergence
- **Render mode**: DrawList (unit ring, phase pointers, phase ribbon, order vector `r e^{i psi}`, frequency histogram)

### Governing Equations

```text
d(theta_i)/dt = omega_i + (K / deg_i) sum_{j in N(i)} sin(theta_j - theta_i)
Order parameter:  r e^{i psi} = (1/N) sum_j e^{i theta_j}
Frequency spread: omega_i ~ Uniform(-freq_spread, +freq_spread)
```

### Numerical Method

- **Integrator**: Explicit forward Euler with angular wrap to `[-pi, pi]`; timestep `dt` from UI (`0.001..0.1`, default `0.02`).
- **Topologies**:
  - `all`: complete graph, `deg = N - 1`.
  - `ring`: nearest neighbors `(i ± 1) mod N`.
  - `random`: up to 4 random neighbors per oscillator (degree clamped to `N - 1`).
- **Metrics**: `r = |mean(e^{i theta})|`, `psi = arg(mean(e^{i theta}))`, phase spread = RMS wrapped angular deviation from `psi`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `count` | Oscillators | 4..200 (step 1) | 80 | — |
| `coupling` | Coupling K | 0.0..12.0 (step 0.05) | 2.0 | — |
| `freq_spread` | Freq Spread | 0.0..3.0 (step 0.01) | 1.0 | — |
| `topology` | Topology | all, ring, random | all | — |
| `dt` | Timestep | 0.001..0.1 (step 0.001) | 0.02 | — |
| `trail` | Show Phase Ribbon | toggle | true | — |
| `show_phase` | Show Phase Pointers | toggle | true | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `count`, `seed`, or `topology` (rebuilds neighbors) reinitializes or updates the graph; changing `freq_spread` rescales natural frequencies from the seed.

### Presets

- **Desynchronized** (`desync`): `N = 100, K = 0.2, spread = 1.5`, all-to-all. `r` stays near `0`.
- **Critical Transition** (`critical`): `N = 120, K = 2.0, spread = 1.0`, all-to-all. Near the mean-field threshold `K_c = 2 / (pi g(0))`.
- **Synchronized** (`sync`): `N = 80, K = 8.0, spread = 0.5`, all-to-all. High `r -> 1`.
- **Traveling Wave** (`traveling`): `N = 100, K = 4.0, spread = 0.4`, ring, uniform phase ramp `2 pi i / N`.
- **Chimera-like** (`chimera`): `N = 140, K = 3.5, spread = 1.0`, ring; first half phase-locked (`omega = 0`), second half desynchronized.

### Metrics

- **Order Parameter r**: Global coherence `0..1`.
- **Mean Phase ψ**: Mean phase angle in radians.
- **Phase Spread**: RMS angular spread around `ψ` in radians.
- **Oscillators / Steps**: Count and total Euler steps.

### Interaction Tips

- **Left-click / drag**: Pushes oscillators near the cursor's angular sector on the ring toward the cursor angle (stronger on click, weaker during drag).
- **Mouse wheel**: Unused.

---

## 3. Diffusion-Limited Aggregation (`dla`)

- **Category**: Growth
- **Render mode**: Field (`width x height` grid; copper colormap; cyan walker pixels; amber seed pixel)

### Governing Equations

```text
Radial DLA:       N(R) ~ R^Df;  walkers perform 4-neighbor random walks,
                  sticking with probability p on contact with an occupied cell
Tree DLA:         same walkers, each newly stuck cell starts a new branch ID
Directed DLA:     biased random walk (45% toward seed y, 35% toward seed x, 20% uniform)
Eden Growth:      random occupied cell attempts to grow into a random empty 4-neighbor with prob p
Site Percolation: random cells inside current cluster radius attempt occupancy on neighbor contact
```

### Numerical Method

- **Grid**: One cell per viewport pixel (`width x height`, min `64 x 64`); `occupied: Vec<u8>` stores branch ID (`0` empty), `birth: Vec<u32>` stores frame grown.
- **Walkers**: Up to `walkers_per_frame` active walkers; each takes up to 4 random-walk steps per frame. Walkers spawn just outside the current cluster radius (`0.75R + 2` for tree, `0.85R + 2` otherwise) or on top/bottom edges for directed DLA.
- **Views**: `time` (growth age), `density` (5x5 occupancy sum), `id` (branch/cluster ID).
- **Fractal dimension estimate**: `ln(N_stuck) / ln(R_max)`, clamped to `[0.5, 2.0]`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `mode` | Growth Mode | radial, tree, eden, percolation, directed | radial | — |
| `walkers_per_frame` | Walkers / Frame | 1..64 (step 1) | 12 | — |
| `stick_probability` | Stick Probability | 0.05..1.0 (step 0.01) | 0.6 | — |
| `view` | View Mode | time, density, id | time | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `clear` | Clear Cluster | button | — | — |

### Presets

- **DLA Radial** (`dla_radial`): 12 walkers/frame, `p = 0.6`, view `time`.
- **DLA Tree** (`dla_tree`): 10 walkers/frame, `p = 0.5`, view `id`, new branch IDs per stuck cell.
- **Eden Growth** (`eden_growth`): 24 attempts/frame, `p = 0.85`, view `time`.
- **Percolation** (`percolation`): 32 attempts/frame, `p = 0.7`, view `density`.
- **Directed DLA** (`directed_dla`): 16 walkers/frame, `p = 0.6`, view `time`.

### Metrics

- **Mode**: Active growth mode label.
- **Particles Stuck**: Occupied cell count.
- **Cluster Radius**: Maximum Euclidean distance from seed in pixels.
- **Fractal Dimension**: Running `ln(N) / ln(R)` estimate.
- **Active Walkers**: Active walker count (0 in Eden/Percolation).

### Interaction Tips

- **Left-click**: Moves the seed to the clicked cell and clears the cluster.
- **Left-drag**: Paints occupied cells manually along the cursor path.

---

## 4. 3D Orbital Mechanics (`orbital3d`)

- **Category**: Gravity
- **Render mode**: DrawList (projected 3D axes, reference rings, depth-sorted bodies with trails)

### Governing Equations

```text
Softened 3D N-body gravity:
  a_i = sum_{j != i} G m_j (r_j - r_i) / (|r_j - r_i|^2 + eps^2)^(3/2)
Circular orbit initialization:
  v = sqrt(G (M_central + m) / r)
Energy diagnostics:
  E = sum 0.5 m_i |v_i|^2 - sum_{i < j} G m_i m_j / sqrt(|r_i - r_j|^2 + eps^2)
```

### Numerical Method

- **Integrator**: Symplectic kick-drift-kick leapfrog (`h = dt * time_scale`); one symmetric pairwise acceleration pass per step (`O(N^2)`).
- **Projection**: Perspective 3D projection with interactive `yaw`, `pitch` (clamped `±1.4 rad`), and `zoom` (`0.25..5.0`). Bodies are depth-sorted back-to-front; trails fade from alpha `0.05` to `0.50`.
- **Energy diagnostics**: Recomputed every 4 steps; `drift_pct = (E - E_0) / |E_0| * 100`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | solar_system_3d, binary_stars, figure_eight_3d, trojan_asteroids, inclined_planets | solar_system_3d | — |
| `count` | Planets / Bodies | 3..120 (step 1) | 8 | — |
| `gravity` | Gravity G | 0.1..5.0 (step 0.05) | 1.0 | — |
| `softening` | Softening ε | 0.0..5.0 (step 0.05) | 0.5 | — |
| `dt` | Time Step | 0.0005..0.02 (step 0.0005) | 0.003 | — |
| `time_scale` | Speed | 0.1..4.0 (step 0.1) | 1.0 | — |
| `trail_length` | Trail Length | 0..300 (step 10) | 120 | steps |
| `yaw` | Camera Yaw | -3.1416..3.1416 (step 0.02) | 0.6 | rad |
| `pitch` | Camera Pitch | -1.4..1.4 (step 0.02) | 0.45 | rad |
| `zoom` | Camera Zoom | 0.25..5.0 (step 0.05) | 1.0 | — |
| `auto_rotate` | Auto Rotate | toggle | true | — |

Changing `preset`, `count`, or `gravity` resets the system.

### Presets

- **Solar System 3D** (`solar_system_3d`): Sun (`m = 1000`) plus `count` coplanar/tilted planets on circular orbits (`r = 30 + 14 i`).
- **Binary Stars** (`binary_stars`): `m1 = 420, m2 = 340`, separation 60, tilted orbital plane, plus up to 24 circumbinary bodies.
- **Figure-8 3D** (`figure_eight_3d`): Chenciner-Montgomery three-body choreography scaled by 50 and tilted `0.35 rad` out of plane.
- **L4/L5 Trojan Asteroids** (`trojan_asteroids`): Sun (`1000`), Jupiter (`20` at `r = 85`), and `count` test particles clustered around Lagrange points `L4` and `L5` (`±60°`).
- **Inclined Planets** (`inclined_planets`): Sun plus `3..14` planets with sinusoidal inclinations `0.15..1.0 rad`.

### Metrics

- **Bodies**: Active body count.
- **Total Energy**: Total mechanical energy (scientific notation).
- **Energy Drift**: Percentage drift from reset baseline.
- **Camera Yaw / Camera Pitch**: Current view angles in radians.
- **Steps**: Leapfrog steps executed.

### Interaction Tips

- **Left-click / drag**: Orbits the camera (`dx` changes yaw, `dy` changes pitch).
- **Mouse wheel**: Zooms `×1.1` up or `×0.9` down (`0.25..5.0`).

---

## 5. 2D Electrostatics (`electrostatic`)

- **Category**: Electromagnetism
- **Render mode**: Field (`128 x 96` grid resampled to viewport; coolwarm colormap; white/dark conductor cells; optional vector overlay)

### Governing Equations

```text
2D Poisson / Laplace equation (discrete):
  (phi_L + phi_R + phi_U + phi_D + rho) / 4 - phi = residual
  nabla^2 phi = -rho / eps_0,   E = -nabla phi,   U = 0.5 * sum |E|^2
Successive Over-Relaxation (SOR):
  phi <- phi + omega * (avg_4(phi) + rho/4 - phi),   omega = 1.85
```

### Numerical Method

- **Grid**: Fixed `128 x 96` cells; 4-point finite-difference stencil on interior cells (`1..GW-1`, `1..GH-1`).
- **Boundaries**: Outer frame held at `phi = 0`; fixed conductor cells (`fixed[i]` non-NaN) are skipped during relaxation and rendered as bright (`phi > 0`) or dark (`phi <= 0`).
- **Charge deposition**: Bilinear splat of `q * charge_strength * 8` into `rho`; optional horizontal mirror symmetry (`x -> GW - 1 - x`).
- **Iterations**: `solver_iterations` SOR sweeps per `step()` (30 warmup sweeps on reset).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Preset | dipole, capacitor, quadrupole, faraday_cage, point_pair | dipole | — |
| `charge_strength` | Charge Strength | 0.2..5.0 (step 0.1) | 1.5 | — |
| `potential_mode` | Display Mode | potential, field, equipotential | potential | — |
| `solver_iterations` | SOR Iterations/Step | 1..120 (step 1) | 20 | sweeps |
| `show_vectors` | Field Vectors | toggle | true | — |
| `symmetry` | Mirror Symmetry | toggle | false | — |
| `seed` | Seed | 0..9999 (step 1) | 1337 | — |

### Presets

- **Dipole** (`dipole`): Opposite charges `±q` separated horizontally by 40 cells.
- **Capacitor** (`capacitor`): Two parallel conductor plates at `x = GW/3` and `2 GW/3` held at `±0.6`.
- **Quadrupole** (`quadrupole`): Four alternating charges at the corners of a square of half-width 14.
- **Faraday Cage** (`faraday_cage`): Grounded rectangular conducting shell enclosing a central positive charge.
- **Point Charge Pair** (`point_pair`): Two equal positive charges separated by 32 cells.

### Metrics

- **Total Field Energy**: `0.5 * sum |E|^2` over free cells.
- **Max |Potential|**: Peak `|phi|` across grid.
- **Charge Count**: Number of explicit point charges.
- **Solver Residual**: Max cell update `|d phi|` in the last sweep.
- **Steps**: Number of frame updates.

### Interaction Tips

- **Left-click / drag**: Drags an existing charge within 6 cells, or places a new positive charge (`+1`); middle button (`4`) places a negative charge (`-1`).
- **Right-click**: Toggles a `2 x 2` block of grounded conductor cells (`phi = 0`) on/off.

---

## 6. SPH Fluid Particles (`sph`)

- **Category**: Fluid
- **Render mode**: DrawList (bounded box, density/speed-colored particle circles)

### Governing Equations

```text
Poly6 density kernel:
  W_poly6(r, h) = 4 / (pi h^8) * (h^2 - r^2)^3
  rho_i = sum_j m W_poly6(|r_i - r_j|, h)
Spiky pressure gradient:
  W_spiky(r, h) = 30 / (pi h^5) * (h - r)^2
  a_i = -sum_j m (P_i / rho_i^2 + P_j / rho_j^2) grad W_spiky
EOS (clamped, non-negative):
  rho0 = 0.6 * mean(rho),   P_i = max(0, 250 * k * (rho_i - rho0))
Viscosity + gravity + damping:
  dv_i/dt = a_pressure + visc(v_j - v_i) + (0, g)
```

### Numerical Method

- **Neighbor search**: Uniform spatial hash grid with cell size `h`; 3x3 cell stencil per particle.
- **Integrator**: Semi-implicit Euler with velocity damping `(1 - damping * 60 * dt)` and speed cap `900 px/s`; wall collisions at `pad = 5 px` reflect velocity at `0.35x`.
- **Stability**: Fixed `dt` from UI (`0.0005..0.008`, scaled by `time_scale`, clamped to `0.02`); pressure is clamped non-negative to prevent tensile instability.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | dam_break, droplet_impact, fountain, wave_pool, two_cluster | dam_break | — |
| `particle_count` | Particles | 80..1400 (step 20) | 500 | — |
| `smoothing_radius` | Smoothing h | 8..40 (step 0.5) | 16 | px |
| `stiffness` | Stiffness | 50..1200 (step 10) | 450 | — |
| `viscosity` | Viscosity | 0..60 (step 0.5) | 8 | — |
| `gravity` | Gravity | 0..900 (step 10) | 300 | px/s² |
| `dt` | Time Step | 0.0005..0.008 (step 0.0005) | 0.003 | s |
| `time_scale` | Speed | 0.1..3.0 (step 0.1) | 1.0 | — |
| `damping` | Damping | 0..0.1 (step 0.001) | 0.004 | — |

Changing `preset` or `particle_count` resets the particle layout.

### Presets

- **Dam Break** (`dam_break`): Rectangular fluid block collapsed against the left wall; `count = 500, g = 300, k = 450`.
- **Droplet Impact** (`droplet_impact`): Circular droplet at `y = 0.25 h` falling onto a shallow bottom pool; `count = 520, g = 420`.
- **Fountain** (`fountain`): Bottom-center block launched upward (`vy = -220`); `count = 360, g = 480`.
- **Wave Pool** (`wave_pool`): Horizontal layer with initial rightward velocity `80`; `count = 600, g = 280`.
- **Two Cluster Collision** (`two_cluster`): Two opposing blocks (`vx = ±140`) colliding mid-domain; `count = 460, g = 120`.

### Metrics

- **Particles**: Active particle count.
- **Kinetic E**: Sum `0.5 |v|^2`.
- **Mean Speed**: Mean particle speed in px/s.
- **Density Min / Density Max**: Range of SPH density `rho_i`.
- **Steps**: Physics steps executed.

### Interaction Tips

- **Left-click / drag**: Applies a local velocity stir (`(dx, dy) * 18`) within `2.5 h` of the cursor and adds a sustained force field.
- **Mouse wheel**: Scales gravity up (`×1.08`, wheel up) or down (`×0.92`, wheel down).

---

## 7. Physarum Slime Mold (`physarum`)

- **Category**: Emergence
- **Render mode**: Field (`160 x 120` toroidal grid, copper colormap)

### Governing Equations

```text
Chemoattractant trail field (toroidal):
  dPhi/dt = D * blur3x3(Phi) - delta * Phi + sum_i q * delta(x - x_i)
Agent sensing & steering:
  F = Phi(x + s cos theta, y + s sin theta)
  L = Phi(x + s cos(theta - alpha), y + s sin(theta - alpha))
  R = Phi(x + s cos(theta + alpha), y + s sin(theta + alpha))
  if max(F, L, R) is L or R: theta <- theta ± turn_angle
  x <- (x + v cos theta) mod W,   y <- (y + v sin theta) mod H
```

### Numerical Method

- **Grid**: Fixed `160 x 120` cells, periodic boundaries; 3x3 binomial blur `(4*c + 2*cardinals + diagonals) / 16` blended by `diffusion_rate`, multiplied by `(1 - decay_rate)` each step.
- **Agents**: Up to 12,000 agents stored as `(x, y, angle)`; each step senses 3 points, steers, moves by `move_speed`, and deposits `deposit_amount` into the destination cell.
- **Diagnostics**: `heading_entropy` is normalized Shannon entropy (12 angular bins, divided by `ln 12`).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `agent_count` | Agents | 200..12000 (step 200) | 4000 | — |
| `sensor_angle_deg` | Sensor Angle | 5..90 (step 1) | 22.5 | ° |
| `sensor_offset` | Sensor Offset | 2..30 (step 0.5) | 9 | cells |
| `turn_angle_deg` | Turn Angle | 5..90 (step 1) | 30 | ° |
| `move_speed` | Move Speed | 0.1..3.0 (step 0.1) | 1.0 | cells/step |
| `deposit_amount` | Deposit | 0.05..5.0 (step 0.05) | 1.0 | — |
| `decay_rate` | Decay Rate | 0.0..0.2 (step 0.005) | 0.04 | 1/step |
| `diffusion_rate` | Diffusion | 0.0..1.0 (step 0.05) | 0.5 | — |

Changing `agent_count` resets the simulation.

### Presets

- **Network** (`network`): 4,000 agents, 4 random food blobs (`r = 6`), forming vascular transport networks.
- **Aggregation** (`aggregation`): 5,000 agents spawned around a central blob, coalescing into a single mass.
- **Maze Solver** (`maze`): 4,500 agents starting from two separated blobs (`x = 0.2 W` and `0.8 W`), bridging between them.
- **Swirl** (`swirl`): 4,000 agents on a ring (`r = 0.32 H`) with tangential velocity, producing spiral arms.
- **Two Blobs** (`two_blobs`): 4,000 agents split between two opposite food blobs at `x = 0.25 W` and `0.75 W`.

### Metrics

- **Agents**: Active agent count.
- **Total Trail Mass**: Sum of `Phi` over all cells.
- **Mean Speed**: Current `move_speed` in cells/step.
- **Heading Entropy**: Normalized directional entropy (`0..1`).
- **Steps**: Total simulation steps.

### Interaction Tips

- **Left-click / drag**: Stamps chemoattractant food along the cursor; agents steer toward it.
- **Right-click / drag**: Repels agents within the pointer radius.
- **Mouse wheel**: Adjusts pointer strength (`×1.15` up, `×0.85` down, `0.25..4.0`).

---

## 8. Lenia Continuous Automata (`lenia`)

- **Category**: Patterns
- **Render mode**: Field (aspect-matched grid up to 150 cells on the long side; copper colormap)

### Governing Equations

```text
Lenia update rule (toroidal convolution):
  U(x) = (K * A)(x) = sum_dx K(|dx|) A(x + dx)
  G(U) = 2 exp(-((U - mu) / sigma)^2) - 1
  A(x, t + 1) = clamp(A(x, t) + dt * G(U(x)), 0, 1)

Radial ring kernel K(r), r <= R:
  K(r) ~ exp(-((r - 0.5 R) / max(0.15 R, 0.8))^2), normalized to sum 1
```

### Numerical Method

- **Grid**: Auto-sized from viewport aspect, 150 cells on longest axis (`32..150`).
- **Convolution**: Sparse kernel list of `(dx, dy, weight)` precomputed per `kernel_radius`; direct toroidal sum per cell.
- **Stepping**: Fractional accumulator (`dt * 60 * time_scale`) runs `0..8` substeps per frame.
- **Diagnostics**: Biomass `sum A`, peak value, active fraction (`A > 0.1`), Shannon entropy, normalized center of mass.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `mu` | Growth Center μ | 0.02..0.5 (step 0.005) | 0.10 | — |
| `sigma` | Growth Width σ | 0.005..0.08 (step 0.001) | 0.035 | — |
| `kernel_radius` | Kernel Radius R | 4..20 (step 1) | 13 | cells |
| `dt` | Timestep dt | 0.02..0.25 (step 0.005) | 0.1 | — |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |
| `init_mode` | Seed Pattern | orbium, glider, multi, rings, bubbles, maze, blobs | orbium | — |
| `seed` | Seed | 0..9999 (step 1) | 1337 | — |
| `brush_radius` | Brush Radius | 2..28 (step 1) | 8 | cells |

Changing `init_mode` or `seed` reseeds the grid; changing `kernel_radius` rebuilds the kernel.

### Presets

- **Orbium** (`orbium`): `mu = 0.10, sigma = 0.035, R = 13, dt = 0.1`, single asymmetric ring.
- **Glider** (`glider`): `mu = 0.11, sigma = 0.035, R = 13`, ring with offset disk; self-propelling glider.
- **Multi-Orbium** (`multi_orbium`): 5 rings distributed across the grid.
- **Rings** (`rings`): `mu = 0.10, sigma = 0.04, R = 12`, 4 concentric rings.
- **Bubbles** (`bubbles`): `mu = 0.11, sigma = 0.04, R = 11, dt = 0.12`, 14 random disks.
- **Maze** (`maze`): `mu = 0.12, sigma = 0.04, R = 9, dt = 0.12`, horizontal corridor stripes with gaps.

### Metrics

- **Biomass**: Total `sum A`.
- **Max Value**: Peak cell value.
- **Active**: Percentage of cells with `A > 0.1`.
- **Entropy**: Shannon entropy of normalized `A`.
- **Center of Mass**: Normalized `(x, y)` in `[0, 1]`.
- **Kernel R / Steps**: Current kernel radius and total substeps.

### Interaction Tips

- **Left-click / drag**: Paints `A = 1` disks with `brush_radius` along interpolated segments.
- **Mouse wheel**: Adjusts `brush_radius` by ±1 cell (`2..28`).

---

## 9. Gravitational Lensing (`blackhole`)

- **Category**: Gravity
- **Render mode**: Field (per-pixel Schwarzschild lensing, capped at 220 px wide; copper colormap)

### Governing Equations

```text
Schwarzschild weak-field deflection:
  alpha(b) = 4 G M / (c^2 b) = 4 Rs / b
Shadow critical impact parameter:
  b_crit = (3 sqrt(3) / 2) Rs ≈ 2.598 Rs
Einstein ring radius:
  theta_E = sqrt(4 Rs / D),   r_E = sqrt(2 Rs) in normalized units
Doppler beaming asymmetry:
  I(phi) ~ (1 + 0.36 phi)^2.6,  phi = cos(azimuth) in disk plane
```

### Numerical Method

- **Type**: Static per-pixel analytic renderer (`step()` is a no-op); recomputed on every render.
- **Lensing map**: Each screen pixel maps to source-plane coordinates via inverted radial displacement `r_src = |d - r_E^2 / d|` and angle shift `theta_src = atan2(y, x) + alpha`. Pixels inside `b_crit` are blocked (black shadow).
- **Binary mode**: Second lens at `(0.62, 0.12)` with `Rs2 = 0.75 Rs`; whichever lens is closer dominates the image.
- **Starfield**: Two-scale hash-grid procedural stars sampled in the source plane (`cell = 0.10` and `0.048`).
- **Accretion disk**: Tilted elliptical annulus (`inner = 2.6 Rs`, `outer = inner + 0.85`) with radial profile and Doppler beaming; optional photon ring and Einstein ring Gaussians.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `mass` | Mass (Rs) | 0.3..2.5 (step 0.05) | 1.0 | Rs |
| `disk_intensity` | Disk Intensity | 0.0..2.0 (step 0.05) | 0.9 | — |
| `disk_tilt` | Disk Tilt | 0.0..1.0 (step 0.02) | 0.55 | — |
| `starfield_density` | Starfield Density | 0.0..1.0 (step 0.02) | 0.6 | — |
| `camera_zoom` | Camera Zoom | 0.5..2.5 (step 0.05) | 1.0 | — |
| `color_shift` | Doppler Shift | 0.0..1.0 (step 0.02) | 0.35 | — |
| `photon_ring` | Photon Ring | toggle | true | — |
| `seed` | Seed | 1..999 (step 1) | 42 | — |

### Presets

- **Starfield Lens** (`starfield_lens`): `mass = 1.0`, moderate disk (`0.35`), dense starfield (`0.7`).
- **Einstein Ring** (`einstein_ring`): `mass = 1.6`, `disk_intensity = 0`, `starfield_density = 0.85`, `zoom = 0.9`.
- **Accretion Disk** (`accretion_disk`): `mass = 1.1`, bright disk (`1.5`), shallow tilt (`0.35`).
- **Binary Black Hole** (`binary_blackhole`): Primary `mass = 0.85` plus secondary lens (`0.75x` radius) offset in the plane.
- **Extreme Shadow** (`extreme_shadow`): `mass = 2.2`, `zoom = 1.35`, high Doppler shift (`0.8`).

### Metrics

- **Lensing Deflection**: `4 Rs` in degrees.
- **Shadow Radius**: `b_crit * zoom * (H / 2)` in pixels.
- **Disk Flux**: Mean integrated disk brightness `× 100`.
- **Photon Steps**: Ray integration depth indicator (`24..25`).

### Interaction Tips

- **Left-click / drag**: Pans the camera in normalized lens coordinates (`pan_x`, `pan_y`).
- **Mouse wheel**: Zooms `camera_zoom` (`0.5..2.5`).

---

## 10. Traffic Flow CA (`traffic`)

- **Category**: Complex Systems
- **Render mode**: Field (custom pixel render: dark asphalt, dashed lane dividers, copper normal cars, cyan autonomous cars, red accident)

### Governing Equations

```text
Multi-lane Nagel-Schreckenberg ring-road CA (L = 160 cells per lane):
  1. Acceleration:   v <- min(v + 1, v_max)
  2. Braking:        v <- min(v, gap - 1)
  3. Random brake:   with prob p_brake (0.3 p_brake for autonomous), v <- max(v - 1, 0)
  4. Motion:         x <- (x + v) mod L
Lane change: switch to adjacent lane with gap > current_gap + 1 if target cell is empty.
```

### Numerical Method

- **State**: `lanes x 160` cells; `speeds: Vec<i8>` (`-1` empty, `>= 0` velocity), `flags: Vec<u8>` (bit 0 autonomous, bit 1 accident).
- **Order of update**: Optional lane changes, then synchronous parallel update into a fresh buffer (`new_speeds`, `new_flags`). Collision guard backs up one cell if two cars target the same cell.
- **Time stepping**: Accumulator advances `dt * time_scale * 20` ticks per frame, capped at 16 ticks/frame.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `density` | Density | 0.02..0.85 (step 0.01) | 0.20 | — |
| `v_max` | Speed Limit | 1..10 (step 1) | 5 | cells/step |
| `brake_prob` | Brake Prob | 0.0..0.8 (step 0.01) | 0.20 | — |
| `lanes` | Lanes | 2..6 (step 1) | 4 | — |
| `autonomous_fraction` | Autonomous Mix | 0.0..1.0 (step 0.01) | 0.0 | — |
| `lane_change` | Lane Changing | toggle | true | — |
| `time_scale` | Time Scale | 0.1..8.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `density`, `lanes`, or `seed` resets the road; `autonomous_fraction` takes effect on reset.

### Presets

- **Free Flow** (`free_flow`): `density = 0.06, v_max = 5, p = 0.05`. Near-maximum average speed.
- **Critical Density** (`critical_density`): `density = 0.32, p = 0.25`. Near the fundamental-diagram peak flow.
- **Traffic Jam** (`traffic_jam`): `density = 0.68, p = 0.30`. Wide stop-and-go waves.
- **Autonomous Mix** (`autonomous_mix`): `density = 0.35, v_max = 6, p = 0.30, autonomous = 0.65`. Dampened jams via lower braking noise.
- **Phantom Jam** (`phantom_jam`): `density = 0.25, p = 0.30` plus one stationary accident car (`flags |= 2`) mid-road spawning a backward-propagating jam.

### Metrics

- **Average Speed**: Mean velocity of occupied cars (cells/step).
- **Flow**: `sum(v) / total_cells` (cars / cell / step).
- **Jam Fraction**: Percentage of cars with `v <= 1`.
- **Density**: Actual occupied fraction.
- **Steps**: CA ticks executed.

### Interaction Tips

- **Left-click / drag**: Toggles a car at the cursor cell (removes an occupied cell or inserts a car at speed `0`, tagged autonomous with probability `autonomous_fraction`).

---

## 11. Spatial Epidemic SIR (`epidemic`)

- **Category**: Complex Systems
- **Render mode**: Field (aspect-matched grid up to 120 cells; discrete state colors: blue S, red I, green R, blue V)

### Governing Equations

```text
Spatial SIR/SEIR compartment model on a toroidal grid:
  dS/dt = -beta S I / N - v
  dI/dt =  beta S I / N - gamma I
  dR/dt =  gamma I
  Reff  = R0 * S / N,   R0 = 4 beta (0.4 + 0.6 mobility) recovery_steps * 0.35
Discrete infection probability from k infected 4-neighbors:
  P(infected) = 1 - (1 - beta)^k, scaled by susceptibility (S: 1.0, R: 0.5, V: 0.25 when reinfection on)
```

### Numerical Method

- **Grid**: Auto-sized (`120` long side, `30..120`); states `S=0, I=1, R=2, V=3`, per-cell infection age counter `age: u16`.
- **Step**: Synchronous neighbor scan; infected cells increment age and become `R` at `recovery_steps`. Then stochastic cell swaps proportional to `mobility * N * 0.12`.
- **Reinfection**: When enabled, recovered cells can return to `S` with probability `0.004` per step; `R` and `V` have reduced susceptibility.
- **Running `Reff`**: Exponential moving average (`0.85` decay) of `new_infections * recovery_steps / active_infected`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `transmission` | Transmission | 0.02..0.9 (step 0.01) | 0.22 | — |
| `recovery_steps` | Recovery time | 4..40 (step 1) | 18 | steps |
| `mobility` | Mobility | 0.0..1.0 (step 0.01) | 0.25 | — |
| `vaccination` | Vaccination | 0.0..0.95 (step 0.01) | 0.10 | — |
| `initial_infected` | Initial infected | 1..200 (step 1) | 15 | — |
| `reinfection` | Reinfection | toggle | false | — |
| `time_scale` | Time scale | 1..8 (step 1) | 2 | x |
| `seed` | Seed | 0..9999 (step 1) | 1337 | — |

Changing `vaccination`, `initial_infected`, or `seed` resets the population.

### Presets

- **COVID-like Wave** (`covid_wave`): `beta = 0.22, rec = 18, mob = 0.25, vac = 0.10, init = 15, ts = 2`.
- **Fast Flu** (`fast_flu`): `beta = 0.45, rec = 8, mob = 0.45, vac = 0.02, init = 25, ts = 3`.
- **High Vaccination** (`high_vaccination`): `beta = 0.25, rec = 18, vac = 0.70, init = 12`.
- **Superspreader Hub** (`superspreader`): `beta = 0.30, rec = 16, mob = 0.55, init = 45`.
- **Second Wave / Reinfection** (`second_wave`): `beta = 0.28, rec = 14, mob = 0.30, init = 15, reinfection = true`.

### Metrics

- **S / I / R / V**: Compartment counts and percentages.
- **R0 / Reff**: Basic and effective reproduction numbers.
- **Peak**: Peak concurrent infected count.
- **Herd immunity**: `(1 - 1/R0) * 100%` when `R0 > 1`, else `0%`.
- **Steps**: Simulation steps.

### Interaction Tips

- **Left-click / drag**: Infects cells in brush radius (`S` or `V` -> `I`).
- **Right-click / drag**: Isolates/recover cells (`I` or `S` -> `R`).
- **Mouse wheel**: Adjusts brush radius (`1..16`).

---

## 12. Galton Board & Monte Carlo (`galton`)

- **Category**: Statistical
- **Render mode**: DrawList (pegs, falling balls, binomial histogram, normal curve, or Monte Carlo circle / random-walk trails)

### Governing Equations

```text
Galton board:
  P(k rights in n rows) = C(n, k) p^k (1 - p)^(n - k)
  Normal approximation: N(mu = n p, sd = sqrt(n p (1 - p)))
Monte Carlo Pi:
  Estimate = 4 * (points inside unit circle) / total points in [-1, 1]^2
2D Random Walk:
  x_{t+1} = x_t + step * (cos theta, sin theta),  theta ~ Uniform(0, 2 pi)
```

### Numerical Method

- **Modes**: `galton` (cascading balls through triangular peg rows), `monte_carlo_pi` (uniform random sampling in `[-1, 1]^2`), `random_walk` (8 walkers taking random steps).
- **Galton stepping**: Ball falls at `10 * speed * dt` rows/sec; each crossed row deflects right with probability `bias` else left; landed balls increment `bins[k]`. Max 600 balls in flight; spawn accumulator up to 64/frame.
- **Goodness-of-fit**: `chi_square` compares observed bins to normalized normal PDF expected counts, returning `chi2 / df`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `rows` | Rows | 4..16 (step 1) | 10 | — |
| `balls_per_frame` | Balls / Frame | 1..24 (step 1) | 6 | — |
| `bias` | Right Bias | 0.0..1.0 (step 0.01) | 0.5 | — |
| `speed` | Speed | 0.25..3.0 (step 0.05) | 1.0 | — |
| `show_curve` | Normal Curve | toggle | true | — |
| `mode` | Mode | galton, monte_carlo_pi, random_walk | galton | — |
| `seed` | Seed | 1..99999 (step 1) | 1337 | — |
| `reset` | Reset | button | — | — |

Changing `rows`, `mode`, or `seed` resets state.

### Presets

- **Fair Galton** (`fair`): `rows = 10, balls/frame = 6, bias = 0.5`, normal curve on.
- **Biased Board** (`biased`): `rows = 10, bias = 0.68`, mean shifts right to `~6.8`.
- **Wide Board** (`wide`): `rows = 16, balls/frame = 12, speed = 1.5`.
- **Gaussian Fit** (`gaussian`): `rows = 14, balls/frame = 10, bias = 0.5`, for checking `Chi² Error` convergence.
- **Monte Carlo Pi** (`monte_carlo_pi`): Switches mode to `monte_carlo_pi`, `balls/frame = 12`.

### Metrics

- **Galton mode**: Balls Landed, Mean Bin, Std Dev, Max Bin, Chi² Error.
- **Monte Carlo mode**: Pi Estimate, Abs Error, Points Inside, Total Points.
- **Random Walk mode**: Walkers, Total Steps, Mean Radius.

### Interaction Tips

- **Left-click** (Monte Carlo Pi mode only): Injects a cluster of 40 sample points around the cursor position.

---

## 13–16. Pending Simulation Stubs

The following four IDs are registered in `all_meta()` and `create_sim()` as placeholder structs (`description: "Pending implementation."`, empty `CONTROLS` and `PRESETS`, no-op `step`/`reset`/`pointer`, empty metrics).

| ID | Registered Name | Category | Current Status |
|---|---|---|---|
| `hard_disks` | Hard-Disk Molecular Dynamics | Statistical | Stub (`crates/aether-core/src/sims/hard_disks.rs`) |
| `erosion` | Hydraulic Terrain Erosion | Geophysics | Stub (`crates/aether-core/src/sims/erosion.rs`) |
| `billiards` | Chaotic Billiards | Chaos | Stub (`crates/aether-core/src/sims/billiards.rs`) |
| `chladni` | Chladni Plate Modes | Acoustics | Stub (`crates/aether-core/src/sims/chladni.rs`) |

No controls, presets, equations, or pointer interactions exist for these IDs yet; do not document or depend on their behavior until they are implemented.


---

## 17. Hard-Disk Molecular Dynamics (`hard_disks`)

- **Category**: Statistical
- **Render mode**: DrawList (unit box walls, moving piston wall, speed-colored disks, inset 24-bin Maxwell-Boltzmann histogram)

### Governing Equations

```text
Equal-mass elastic disk-disk impulse (normal n, relative normal speed rel = (v_i - v_j) . n):
  v_i' = v_i - rel * n,   v_j' = v_j + rel * n   (applied when rel > 0)
Moving piston wall (position x_p, velocity u_wall):
  v_x' = 2 u_wall - v_x   when v_x > u_wall
Thermostat rescale:   v <- v * sqrt(T_target / T_current)
2D temperature:       T = <|v|^2> / 2
Pressure estimate:    P = N T / A,   A = (piston_x - 0.02) * 0.96
2D Maxwell-Boltzmann: f(v) = (v / T) exp(-v^2 / (2 T))
```

### Numerical Method

- **Substeps**: 4 per frame; `h = clamp(dt, 1e-4, 0.05) * time_scale / 4`.
- **Integration**: Explicit Euler position update, followed by wall clamping/reflection, fixed-scatterer reflection (`SCATTER_R = 0.032`), and all-pairs `O(N^2)` overlap push-out plus impulse.
- **Piston**: `phase += h * 1.2`; `piston_x = clamp(0.75 + piston_amp * sin(phase), 0.45, 0.98)`; `u_wall = piston_amp * 1.2 * cos(phase)`.
- **Thermostat**: `temperature` change rescales velocities by `sqrt(T_target / T_current)`; if kinetic energy is zero, velocities are re-sampled from a seeded Gaussian.
- **Histogram**: 24 bins over `[0, max(4 sqrt(T), 1)]`; curve `f(v)` plotted against the normalized bin density.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `particle_count` | Particles | 10..300 (step 10) | 120 | — |
| `radius` | Disk Radius | 0.008..0.04 (step 0.002) | 0.018 | — |
| `temperature` | Temperature | 0.1..5.0 (step 0.1) | 1.0 | — |
| `show_mb_curve` | Show MB Curve | toggle | true | — |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `reset` | Reset | button | — | — |

Changing `particle_count`, `radius`, or `seed` resets positions and velocities; changing `temperature` rescales velocities immediately.

### Presets

- **Gas Equilibrium** (`gas_equilibrium`): 120 disks, radius `0.018`, `T = 1.0`.
- **Heating** (`heating`): Same layout at `T = 2.8`; histogram shifts to higher speed.
- **Cooling** (`cooling`): Same layout at `T = 0.35`; histogram narrows near the origin.
- **Piston Compression** (`piston`): 100 disks, radius `0.016`, oscillating right wall (`amp = 0.2`).
- **Lorentz Gas** (`lorentz`): 10 disks (`r = 0.012`) with 19 fixed scatterers on a staggered `5 x 4` lattice (`x = 0.14 + 0.175 gx (+0.0875 odd rows)`, `y = 0.14 + 0.24 gy`, scatterer radius `0.032`).

### Metrics

- **Temperature**: Current `T = <|v|^2>/2`.
- **Kinetic Energy**: `0.5 * sum |v|^2`.
- **Pressure**: `N T / A` using the live piston position.
- **Collisions**: Cumulative collision count (walls, scatterers, pairs).
- **Mean Speed**: Mean `|v|`.

### Interaction Tips

- **Left-click / drag**: Applies a radial velocity impulse `1.4 (1 - d / 0.18)` to disks within normalized distance `0.18` of the cursor.
- **Mouse wheel**: Unused.

### Experiments

- Compare the empirical histogram against the overlaid MB curve at `T = 0.35`, `1.0`, and `2.8`.
- Watch `Temperature` and `Pressure` during piston compression; the moving wall injects energy.
- In the Lorentz preset, measure deflection statistics and diffusion with fixed scatterers.

---

## 18. Chladni Plate Modes (`chladni`)

- **Category**: Acoustics
- **Render mode**: Field (per-pixel eigenmode amplitude on copper colormap; sand particles drawn as parchment blocks)

### Governing Equations

```text
Biharmonic plate eigenmode:
  ∇^4 u = k^4 u
Rectangular mode (superposition s):
  psi = [sin(m pi x) sin(n pi y) + s sin((m+1) pi x) sin((n+1) pi y)] / (1 + s)
Circular mode (r = 2 sqrt((x - 0.5)^2 + (y - 0.5)^2), zero for r >= 1):
  psi = [J_m(k_{m,n} r) cos(m theta) + s J_{m+1}(k_{m+1,n} r) cos((m+1) theta)] / (1 + s)
  Bessel root estimate: k_{m,n} ≈ (n + m/2 - 0.25) pi - (4 m^2 - 1) / (8 x)
Sand forcing (gradient descent toward nodes):
  v <- clamp(damp_v * v - gain * u * grad(u) * dt, ±0.22)
  x <- x + 3.5 v dt
```

### Numerical Method

- **Field**: 512-sample LUTs of `J_m(k1 r)` and `J_{m+1}(k2 r)` with linear interpolation; gradient via central difference (`e = 0.003`).
- **Drive**: `phase += 2 pi frequency sdt`; `drive_amp = clamp((0.4 + 0.6 (1 - damping) + pointer_boost) * (0.85 + 0.15 cos phase), 0.05, 2.5)`.
- **Sand**: `gain = 20 (1 - 0.65 damping)(0.5 + 0.5 time_scale)`, `damp_v = 0.88 - 0.10 damping` (`0.5..0.95`); positions clamped to `[0.005, 0.995]`, and to radius `0.485` on the circular plate.
- **Mode field**: Superposition adds mode `(m+1, n+1)` (clamped to index 14); `m`, `n`, `shape`, and `superposition` changes rebuild the field.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `mode_m` | Mode m | 1..12 (step 1) | 3 | — |
| `mode_n` | Mode n | 1..12 (step 1) | 4 | — |
| `shape` | Plate Shape | rect, circle | rect | — |
| `frequency` | Drive Freq | 0.2..4.0 (step 0.05) | 1.2 | Hz |
| `damping` | Damping | 0.0..1.0 (step 0.02) | 0.15 | — |
| `superposition` | Superposition | 0.0..1.0 (step 0.05) | 0.0 | — |
| `sand_particles` | Sand Particles | 200..6000 (step 100) | 2400 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.05) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `shape` or `seed` resets the simulation (and respawns sand); changing `sand_particles` respawns sand.

### Presets

- **Rectangular Modes** (`rectangular`): `rect`, `m = 3, n = 4`, `s = 0`, `freq = 1.2 Hz`, `damping = 0.15`, 2400 sand.
- **Square Symmetry** (`square`): `rect`, `m = 4, n = 4`, `freq = 1.6 Hz`, `damping = 0.12`, 2600 sand.
- **Circular Plate** (`circular`): `circle`, `m = 3, n = 4`, `freq = 1.4 Hz`, `damping = 0.15`, 2400 sand.
- **Superposition** (`superposition`): `rect`, `m = 3, n = 5`, `s = 0.55`, `freq = 1.8 Hz`, `damping = 0.10`, 3000 sand.
- **High-Frequency Sand** (`high_freq`): `rect`, `m = 7, n = 9`, `s = 0.25`, `freq = 3.2 Hz`, `damping = 0.08`, 5000 sand.

### Metrics

- **Mode**: Shape label and `(m, n)`.
- **Frequency**: Drive frequency in Hz.
- **Nodal Fraction**: Percentage of grid cells with `|u| < 0.08`.
- **Sand Concentration**: Percentage of sand particles with `|u| < 0.18`.
- **Plate Energy**: `mean(u^2) * drive_amp^2`.

### Interaction Tips

- **Left-click / drag**: Adds a transient `pointer_boost` (up to `2.0`) and scatters nearby sand radially.
- **Mouse wheel**: Adjusts drive frequency by `±0.2 Hz` (`0.2..4.0`).

### Experiments

- Count nodal lines for rectangular modes (`m - 1` vertical and `n - 1` horizontal) and watch sand accumulate along them.
- Enable superposition to break the rectangular symmetry and compare resulting figures.
- Compare circular Bessel modes with rectangular patterns and observe Sand Concentration convergence.

---

## 19. 3D Raymarched Fractals (`raymarch3d`)

- **Category**: Fractals
- **Render mode**: Field (sphere-traced SDF render, capped at 180 px on the longest side and resampled to viewport; copper colormap, range `0..1.5`)

### Governing Equations

```text
Mandelbulb (5 iterations, q = p / scale):
  z_{k+1} = r_k^n (sin(n theta) cos(n phi), sin(n theta) sin(n phi), cos(n theta)) + q
  d(p) ≈ 0.5 ln(r) r / dr,   dr <- n r^(n-1) dr + 1
Mandelbox:
  box fold: z <- clamp(z, -1, 1) * 2 - z
  sphere fold: r^2 < 0.25 -> z *= 4;  r^2 < 1 -> z /= r^2
  z <- s z + q,  s = -(1.5 + 0.5 scale)
Menger sponge: 3 octave folded box subtraction, scale *= 3
Gyroid: g = sin(1.7x) cos(1.7y) + sin(1.7y) cos(1.7z) + sin(1.7z) cos(1.7x);  d = (|g| - 0.32) * 0.42
Torus knot: rho - (0.72 + 0.3 cos 3 theta), z - 0.3 sin 3 theta;  tube radius 0.17, scaled 0.65
Sphere: |q| - 0.95
Output scaling: d_out = d * scale
```

### Numerical Method

- **Camera**: Orbit distance `3.4 / zoom`; position `(dist cos(pitch) sin(yaw), dist sin(pitch), dist cos(pitch) cos(yaw))`; perspective FOV factor `0.72`; light direction normalized `(0.55, 0.78, 0.35)`.
- **Sphere tracing**: Up to `detail_steps` steps; hit threshold `0.0015`; step `d * 0.78`; max distance `6.5`.
- **Normals**: 4-tap tetrahedral finite difference (`e = 0.002`).
- **Shading**: 10-step soft shadow (`k = 8`, `t += clamp(h, 0.02, 0.25)`, up to `3.0`), 3-sample ambient occlusion (`h = 0.02 i^2`, weight decay `0.55`), diffuse + rim + specular (`pow 20`), depth tint `0.85 + 0.15 sin(0.35 t)`, scaled by `light_intensity`.
- **Animation**: `time += dt * time_scale`; gyroid and torus knot rotate about Y at `0.5 * time`; `auto_rotate` advances yaw at `0.25 rad/s`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `shape` | Shape | mandelbulb, mandelbox, menger, gyroid, torusknot, sphere | mandelbulb | — |
| `power` | Power | 2.0..12.0 (step 0.25) | 8.0 | — |
| `scale` | Scale / Fold | 0.5..3.0 (step 0.05) | 1.0 | — |
| `detail_steps` | Detail Steps | 16..96 (step 4) | 36 | steps |
| `camera_yaw` | Camera Yaw | -3.1416..3.1416 (step 0.02) | 0.7 | rad |
| `camera_pitch` | Camera Pitch | -1.4..1.4 (step 0.02) | 0.35 | rad |
| `zoom` | Zoom | 0.4..3.0 (step 0.05) | 1.0 | — |
| `light_intensity` | Light Intensity | 0.2..2.5 (step 0.05) | 1.2 | — |
| `time_scale` | Time Scale | 0.0..3.0 (step 0.05) | 0.6 | — |
| `auto_rotate` | Auto Rotate | toggle | true | — |
| `seed` | Seed | 1..999 (step 1) | 42 | — |

### Presets

- **Mandelbulb** (`mandelbulb`): `power = 8.0`, `scale = 1.0`, `detail_steps = 36`, `yaw = 0.7`, `pitch = 0.35`.
- **Mandelbox** (`mandelbox`): `scale = 1.0`, `detail_steps = 40`, `yaw = 0.9`, `pitch = 0.3`.
- **Menger Sponge** (`menger`): `detail_steps = 38`, `yaw = 0.6`, `pitch = 0.45`, `light = 1.25`.
- **Gyroid** (`gyroid`): `detail_steps = 34`, `yaw = 0.5`, `pitch = 0.25`, `light = 1.3`.
- **Torus Knot** (`torusknot`): `detail_steps = 38`, `yaw = 0.8`, `pitch = 0.5`, `light = 1.25`.

### Metrics

- **Shape**: Active SDF shape label.
- **Raymarch Steps Avg**: Mean sphere-tracing steps per pixel.
- **Distance**: Mean hit distance (or camera distance if no hits).
- **Camera Yaw / Camera Pitch**: Orbit angles in radians.
- **Steps**: Number of frame updates.

### Interaction Tips

- **Left-drag**: Orbits the camera (`dx * 0.01` yaw, `dy * 0.01` pitch clamped `±1.4`).
- **Mouse wheel**: Zooms `×1.1` (wheel up) or `×0.9` (wheel down), clamped `0.4..3.0`.

### Experiments

- Sweep `power` from `2` to `12` on the Mandelbulb to see lobe count and surface detail change.
- Compare `detail_steps = 16` vs `96` for silhouette artifacts and `Raymarch Steps Avg` cost.
- Rotate the gyroid and torus knot with `time_scale` to observe the animated twist.

---

## 20. Falling Sand Automaton (`falling_sand`)

- **Category**: Complex Systems
- **Render mode**: Field (custom per-cell palette with per-cell hash jitter; grid auto-sized so the longest side is ≤ 140 cells, height ≤ 100)

### Governing Equations

```text
Cellular update: x(t+1) = F(x(t), neighbors)
States: 0 Empty, 1 Sand, 2 Water, 3 Wall, 4 Oil, 5 Fire, 6 Steam, 7 Plant
Permeability: Sand -> {Empty, Water, Oil, Steam}; Water -> {Empty, Oil, Steam}; Oil -> {Empty, Steam}
Liquid horizontal spread per substep: Water 4 cells, Oil 2 cells
Fire: ignites Oil with p = 0.28 * temperature (life clamp(10 T, 3, 30))
      ignites Plant with p = 0.22 * temperature (life clamp(6 T, 2, 20))
      touching Water -> Fire becomes Steam (life 50); Water -> Steam with p = 0.6 * temperature
Steam: rises, condenses to Water when life reaches 1
Plant: grows into adjacent Water with p = 0.004 * temperature per substep
```

### Numerical Method

- **Grid**: `scale = ceil(max(w, h) / 140)`; `gw = clamp(round(w / scale), 32, 140)`, `gh = clamp(round(h / scale), 32, 100)`.
- **Substeps**: `round(steps_per_frame * time_scale)` clamped `1..8` per frame.
- **Order**: Each substep clears `moved`; Pass 1 (bottom-to-top, alternating scan direction by parity) moves Sand/Water/Oil; Pass 2 (top-to-bottom) updates Fire, Steam, Plant.
- **Gravity**: `0` disables powder/liquid falling; `0 < g < 1` gates moves probabilistically; `g >= 1` always moves.
- **RNG**: SplitMix64 seeded from `seed`; fire/steam life from `temperature`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `material` | Material | sand, water, wall, oil, fire, steam, plant, empty | sand | — |
| `brush_radius` | Brush Radius | 1..20 (step 1) | 5 | cells |
| `gravity` | Gravity | 0.0..2.0 (step 0.1) | 1.0 | — |
| `steps_per_frame` | Steps / Frame | 1..4 (step 1) | 2 | steps |
| `wind` | Wind | -1.0..1.0 (step 0.05) | 0.0 | — |
| `temperature` | Temperature / Life | 0.2..2.0 (step 0.1) | 1.0 | — |
| `time_scale` | Time Scale | 0.25..4.0 (step 0.25) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `clear` | Clear Grid | button | — | — |

### Presets

- **Hourglass** (`hourglass`): Funnel walls with a central neck and an upper sand reservoir.
- **Waterfall** (`waterfall`): Two elevated water reservoirs, floor/walls, and slanted stone obstacles.
- **Terrarium** (`terrarium`): Enclosed tank with sinusoidal sand bed, walled water pool, seven plant stalks, and an oil pocket.
- **Volcano** (`volcano`): Sloped cone walls with an oil chamber and fire cap, plus side water pools.
- **Oil & Fire** (`oil_fire`): Layered oil/water basin, two fire sources, and a plant patch.
- **Sandbox** (`sandbox`): Walled arena split by a central divider with sand, water, oil, and plant blocks.

### Metrics

- **Sand / Water / Fire / Steam**: Live cell counts per element.
- **Active Cells**: Cells moved or changed in the last substep.
- **Steps**: Total substeps executed.
- **Mean Fill**: Percentage of non-empty cells.

### Interaction Tips

- **Left-click / drag**: Paints the selected material inside a circular brush of `brush_radius`.
- **Right-click / drag**: Erases to Empty.
- **Mouse wheel**: Adjusts `brush_radius` by `±1` (`1..20`).

### Experiments

- Verify conservation: sand and water counts stay constant unless converted by fire/plant.
- Measure the angle of repose of sand piles by changing `gravity` and `steps_per_frame`.
- Ignite oil near water to observe steam generation and condensation back to water.

---

## 21. Wildfire Spread CA (`wildfire`)

- **Category**: Complex Systems
- **Render mode**: Field (cell-state grid; unburnt fuel, active flame, ember/burnt, water/barrier cells)

### Governing Equations

```text
Drossel-Schwabl style forest-fire CA with environmental modulation:
  States: Empty, Fuel, Burning, Burnt, Water (barrier)
  Spread probability to a Fuel 8-neighbor:
    p_spread = p_base * fuel_factor * (1 + k_wind * wind_align) * slope_factor * (1 - moisture)
  Fuel regrowth: empty/burnt cells become Fuel with probability p_grow per step
  Ignition: random lightning strikes at rate p_lightning per cell per step
  Burning cells burn for burn_time steps, then become Burnt (or Empty)
```

### Numerical Method

- **Grid**: Aspect-matched cell grid on the viewport; synchronous double-buffered state update per CA tick, with optional toroidal wrap.
- **Order**: Lightning ignition -> neighbor spread scan (Moore 8-neighborhood) -> burn-age countdown -> regrowth of burnt cells.
- **Accumulator**: `dt * time_scale` drives discrete ticks per frame; `wind` biases directional spread probability along the wind vector.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `spread_prob` | Spread Probability | 0.05..1.0 (step 0.01) | 0.45 | — |
| `wind` | Wind Strength | -1.0..1.0 (step 0.05) | 0.0 | — |
| `moisture` | Moisture | 0.0..1.0 (step 0.01) | 0.2 | — |
| `regrowth` | Regrowth Rate | 0.0..0.2 (step 0.002) | 0.02 | 1/step |
| `lightning` | Lightning Rate | 0.0..0.01 (step 0.0005) | 0.001 | 1/cell/step |
| `burn_time` | Burn Duration | 2..30 (step 1) | 10 | steps |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Single Ignition** (`single_ignition`): One central fire in a dense fuel grid, zero wind, moderate moisture.
- **Wind-Driven Front** (`wind_driven`): Strong positive wind (`0.8`) producing an elongated downwind fire front.
- **Lightning Storm** (`lightning_storm`): High lightning rate with slow regrowth, producing many competing burns.
- **Damp Forest** (`damp_forest`): High moisture (`0.7`) and low spread probability; fire fails to percolate.
- **Regrowth Cycle** (`regrowth_cycle`): Elevated regrowth rate with periodic lightning, showing self-organized critical patches.

### Metrics

- **Burning Cells**: Active flame count.
- **Fuel Fraction**: Percentage of cells still holding unburnt fuel.
- **Burnt Area**: Cumulative burnt fraction.
- **Spread Rate**: New ignitions per step (cells/step).
- **Steps**: Total CA ticks.

### Interaction Tips

- **Left-click / drag**: Ignites fuel cells under the cursor.
- **Right-click / drag**: Paints water/barrier cells that block spread.
- **Mouse wheel**: Adjusts brush radius.

### Experiments

- Vary `moisture` from `0` to `1` to find the percolation threshold where fires stop spreading.
- Compare burnt-area shapes under wind `-0.8`, `0.0`, and `+0.8`.
- Sweep `regrowth` to observe the transition between extinction and self-sustaining fire cycles.

---

## 22. Cellular Automata Zoo (`celauto`)

- **Category**: Complex Systems
- **Render mode**: Field (fixed `140 x 100` grid, discrete per-rule palette: dark background with rule-specific colors for states `0..3`)

### Governing Equations

```text
General synchronous rule: s(t+1) = F(N(s(t), r), s(t)), Moore 8-neighborhood (wrapping optional)
Conway Life (B3/S23):    live survives on 2 or 3 live neighbors; dead born on 3
HighLife (B36/S23):      same as Life, plus dead born on 6 live neighbors
Brian's Brain:           1 (alive) -> 2 (dying) -> 0 (dead); dead becomes 1 if exactly 2 neighbors are 1
Rule 110 (1D):           new[x] = bit ((l << 2) | (c << 1) | r) of 110
Wireworld:               0 empty, 1 conductor, 2 head, 3 tail
                         head -> tail; tail -> conductor; conductor -> head if 1 or 2 neighbor heads
Langton's Ant:           on 0 turn right (+1 mod 4) and set 1; on 1 turn left (-1 mod 4) and set 0; move 1 cell
```

### Numerical Method

- **Grid**: Fixed `140 x 100` cells; 2D rules use synchronous double-buffered update; Rule 110 shifts rows down by one row per step and writes the new top row; Langton's Ant updates one cell and one heading per step.
- **Stepping**: Accumulator `acc += speed * dt`, executes `floor(acc)` steps (capped at `32` per frame).
- **Seeding**: Life/HighLife Bernoulli(`density`); Brian's Brain Bernoulli(`0.4 density`); Rule 110 top row Bernoulli(`max(density, 0.35)`); Wireworld conductor rows every 8 rows from `y = 4` with probability `density + 0.3`; Ant starts at `(70, 50)` heading up.
- **RNG**: xorshift64* seeded from `seed ^ 0x9E37_79B9_7F4A_7C15`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `rule` | Rule | life, highlife, brians, rule110, wireworld, ant | life | — |
| `cell_size` | Cell Size | 1..12 (step 1) | 4 | px |
| `speed` | Speed | 0.5..60.0 (step 0.5) | 12.0 | steps/s |
| `density` | Density | 0.02..0.9 (step 0.01) | 0.28 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `wrap` | Wrap Edges | toggle | true | — |
| `clear` | Clear | button | — | — |
| `step` | Step | button | — | — |

Changing `rule` resets the grid; `density` and `seed` apply on the next reset; `clear` empties the grid; `step` advances one generation.

### Presets

- **Gosper Glider Gun** (`glider_gun`): Life, centered 36-column glider gun stamp.
- **Pulsar** (`pulsar`): Life, centered period-3 pulsar stamp.
- **Random Soup** (`soup`): Life, random soup at the current `density`.
- **Wireworld Diode** (`diode`): Wireworld, centered diode stamp.
- **Rule 110 Ether** (`ether`): Rule 110, repeating 14-bit ether background `00010011011111` across the top row.

### Metrics

- **Live Cells**: State-1 count (Wireworld counts states `>= 2`; Rule 110 counts live cells in the top row).
- **Generation**: Total steps executed.
- **Rule**: Active rule label.
- **Activity**: Percentage of cells that changed in the last step.
- **Entropy**: Shannon entropy over the four cell states, in bits.

### Interaction Tips

- **Left-click / drag**: Paints state `1` in a circular brush of radius `cell_size / 2` (clamped `0..6` cells).
- **Mouse wheel**: Adjusts `speed` by `±0.5 steps/s` (`0.5..60`).

### Experiments

- Run the Gosper glider gun and track linear `Live Cells` growth.
- Let Rule 110 evolve from the ether background and observe chaotic gliders and domain boundaries.
- Run Langton's Ant for several thousand steps to observe the emergent highway after the initial chaos.
- Compare Life vs HighLife soup evolution and `Entropy` decay.

---

## 23. KdV Solitons (`soliton`)

- **Category**: Waves
- **Render mode**: Field (256-point 1D domain scrolled over a 192-row space-time kymograph; copper colormap)

### Governing Equations

```text
Korteweg-de Vries equation:
  ∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0
Single soliton profile (periodic domain L = 64, N = 256):
  u(x,t) = A sech²(κ (x - 2·disp·nl·A·t)),   κ = sqrt(nl·A / 2)
```

### Numerical Method

- **Strang split-step**: Half linear dispersion step in Fourier space (`exp(-i·disp·k³·h/2)`) -> RK4 nonlinear advection step (`-3·nl/(2 dx) (u_{i+1}² - u_{i-1}²)`) -> half linear step, with optional exponential damping `exp(-damping·h)`.
- **Substepping**: Adaptive `h_max = 2.4 dx / (6 π nl max|u|)` with 1..16 substeps per `dt`, and up to 16 frames substeps per `step(dt)` scaled by `time_scale`.
- **Preservation**: With `damping = 0`, collisions are elastic: soliton shapes and speeds survive and `L2` / mass integrals are conserved to within discretization error.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `amplitude1` | Soliton 1 Amp | 0.1..2.5 (step 0.05) | 1.4 | — |
| `amplitude2` | Soliton 2 Amp | 0.0..2.5 (step 0.05) | 0.7 | — |
| `dispersion` | Dispersion | 0.2..2.0 (step 0.05) | 1.0 | — |
| `nonlinearity` | Nonlinearity | 0.1..2.0 (step 0.05) | 1.0 | — |
| `damping` | Damping | 0.0..0.2 (step 0.005) | 0.0 | — |
| `dt` | Time Step | 0.002..0.03 (step 0.001) | 0.02 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 42 | — |

Changing `amplitude1`, `amplitude2`, or `seed` resets the wave field.

### Presets

- **Two-Soliton Collision** (`two_soliton`): `amp1 = 1.4, amp2 = 0.7`; larger soliton overtakes the smaller and both emerge intact.
- **Single Soliton** (`single_soliton`): `amp1 = 1.2, amp2 = 0.0`; translates at `2·disp·nl·A`.
- **Soliton Train** (`soliton_train`): 5 solitons with amplitudes `[1.0, 0.82, 0.68, 0.55, 0.42] × amp1` (`amp1 = 1.1`).
- **KdV Turbulence** (`kdv_turbulence`): 10 seeded low-wavenumber Fourier modes (`amp1 = 1.0`) that disintegrate into a soliton gas.
- **Wave Breaking** (`wave_breaking`): tanh shelf plus `sech²` bump (`amp1 = 1.6, amp2 = 0.8`), developing dispersive shock oscillations.

### Metrics

- **Max Amplitude**: Peak value of `u`.
- **L2 Norm**: `sqrt(sum u² dx)`.
- **Mass**: `sum u dx` (conserved invariant when `damping = 0`).
- **Peaks**: Local maxima above `0.15 × Max Amplitude`.
- **Steps**: Substep count executed.

### Interaction Tips

- **Left-click / drag**: Adds a Gaussian wave bump `amp · exp(-0.5 (d/2.2)²)` around the cursor's `x` (`amp = 0.9·amplitude1` on click, `0.4·amplitude1` on drag).
- **Mouse wheel**: Unused.

---

## 24. 1D Maxwell EM Waves (`em_wave`)

- **Category**: Electromagnetism
- **Render mode**: Field (`NX = 400` grid; upper 2/3 space-time kymograph of `E_y`, lower 1/3 live `E_y + 0.5 B_z` waveform with shaded dielectric slab; copper colormap)

### Governing Equations

```text
1D Maxwell curl equations (Yee grid, E_y and B_z):
  ∂B_z/∂t = -∂E_y/∂x
  ∂E_y/∂t = -(1/ε) ∂B_z/∂x,   ε = n²
Mur 1st-order absorbing boundary (default):
  E_edge = E_prev_adj + ((s - 1)/(s + 1)) (E_adj - E_prev_edge)
Continuous source at x = 24:
  E[24] += 0.4 sin(2π f t) · s
```

### Numerical Method

- **Yee FDTD**: `NX = 400`, Courant number `s = dt` (`0.1..0.9`); 1..4 Yee substeps per frame scaled by `time_scale`; global damping `(1 - damping)`.
- **Dielectric slab**: Centered at `NX/2` with width `slab_width` cells (`ε = n_dielectric²`); pulse injected as Gaussian `exp(-0.5 ((i - x_src)/pulse_width)²)` shifted slightly by `seed`.
- **Diagnostics**: `E Energy = 0.5 sum E²`, `B Energy = 0.5 sum B²`, Reflection/Transmission split by total energy left/right of the slab.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `source_mode` | Source | pulse, continuous | pulse | — |
| `pulse_freq` | Pulse Freq | 0.01..0.15 (step 0.005) | 0.04 | — |
| `pulse_width` | Pulse Width | 4.0..40.0 (step 1.0) | 12.0 | cells |
| `n_dielectric` | Index n | 1.0..4.0 (step 0.1) | 2.0 | — |
| `slab_width` | Slab Width | 0.0..200.0 (step 5.0) | 60.0 | cells |
| `damping` | Damping | 0.0..0.02 (step 0.0005) | 0.0005 | — |
| `dt` | CFL dt | 0.1..0.9 (step 0.05) | 0.5 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 42 | — |

Changing `n_dielectric` or `slab_width` rebuilds the dielectric permittivity profile immediately.

### Presets

- **Vacuum Pulse** (`vacuum_pulse`): `n = 1.0, slab_width = 0, damping = 0.0002`; pulse propagates at `c = 1`.
- **Dielectric Slab** (`dielectric_slab`): `n = 2.0, slab_width = 60`; partial reflection and transmission at both interfaces.
- **Fabry-Perot Cavity** (`fabry_perot`): `n = 2.5, slab_width = 90, continuous, freq = 0.035, damping = 0.0001`; resonant buildup inside the slab.
- **Standing Wave** (`standing_wave`): `n = 1.0, slab_width = 0, continuous, freq = 0.02, reflective = true, damping = 0.0`; PEC walls (`E = 0`) form a standing wave.
- **Impedance Mismatch** (`impedance_mismatch`): `n = 3.5, slab_width = 30, pulse_width = 10`; strong interface reflection.

### Metrics

- **E Energy / B Energy**: Electric and magnetic field energies `0.5 sum E²` and `0.5 sum B²`.
- **Total Energy**: `E Energy + B Energy`.
- **Reflection / Transmission**: Fraction of total energy in the regions left / right of the slab.
- **Steps**: Total Yee steps executed.

### Interaction Tips

- **Left-click / drag**: Injects a Gaussian pulse in `E_y` at the cursor's `x` (`amp = 1.0` on click, `0.5` on drag).
- **Mouse wheel**: Unused.

---

## 25. Hydrogen Atom Orbitals (`hydrogen`)

- **Category**: Quantum
- **Render mode**: Field (2D cross-section up to `resolution` vertical samples, bilinearly upsampled; copper colormap with optional phase tint and nodal contours)

### Governing Equations

```text
Hydrogenic wavefunction:
  ψ_nlm(r,θ,φ) = R_nl(r) Y_lm(θ,φ)
  R_nl(r) ∝ e^(-ρ/2) ρ^l L_{n-l-1}^{2l+1}(ρ),   ρ = 2r / n
  E_n = -13.6 / n² eV,   ⟨r⟩ = 0.5 (3n² - l(l+1)) a₀
Hybrid superposition:
  ψ_hybrid = ψ_nlm + (±0.8) ψ_partner (sign from seed parity)
```

### Numerical Method

- **Type**: Static analytic evaluator (`step()` is a no-op); recalculated on parameter, preset, pan, or zoom changes.
- **Basis**: Generalized Laguerre recurrence for `R_nl`, associated Legendre recurrence for real spherical harmonics `Y_lm` (`m >= 0`).
- **Cross-sections**: `xz` (`y = 0`), `xy` (`z = 0`), or `yz` (`x = 0`).
- **Rendering**: Density `|ψ|²` mapped through the colormap; `phase_mix` tints positive amplitudes red and negative blue and highlights sign-change nodal lines.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `n` | Principal n | 1..4 (step 1) | 2 | — |
| `l` | Angular l | 0..3 (step 1) | 1 | — |
| `m` | Magnetic m | 0..3 (step 1) | 0 | — |
| `slice` | Cross-Section | xz, xy, yz | xz | — |
| `superposition` | Hybrid Superposition | toggle | false | — |
| `phase_mix` | Phase Hue / Contour | 0.0..1.0 (step 0.05) | 0.35 | — |
| `zoom` | Scale / Zoom (a₀) | 4.0..80.0 (step 1.0) | 18.0 | a₀ |
| `resolution` | Resolution | 64..512 (step 32) | 192 | samples |
| `seed` | Seed | 0..9999 (step 1) | 1337 | — |

`l` is clamped to `n - 1` and `m` to `l` when `n` or `l` changes.

### Presets

- **1s Ground State** (`1s`): `n = 1, l = 0, m = 0, zoom = 12 a₀`.
- **2s** (`2s`): `n = 2, l = 0, m = 0, zoom = 24 a₀`; spherical node at `r = 2 a₀`.
- **2p** (`2p`): `n = 2, l = 1, m = 0, zoom = 24 a₀`; planar angular node.
- **3d** (`3d`): `n = 3, l = 2, m = 0, zoom = 40 a₀`; two angular nodes plus radial nodes.
- **4f** (`4f`): `n = 4, l = 3, m = 0, zoom = 60 a₀`.
- **Hybrid Superposition** (`hybrid`): `n = 2, l = 1, m = 0, zoom = 24 a₀, superposition = true`; mixes `2p` with `2s`/`3d` partner.

### Metrics

- **n / l / m**: Quantum numbers of the active state.
- **Energy Eₙ**: `-13.6 / n²` in eV.
- **Mean Radius ⟨r⟩**: Expectation value in Bohr radii `a₀`.
- **Max Density |ψ|²**: Peak sampled probability density.
- **Nodes**: Radial nodes `n - 1`.

### Interaction Tips

- **Left-click / drag**: Pans the cross-section (`pan_x`, `pan_y`) in Bohr radii.
- **Right-click**: Cycles the cross-section plane (`xz -> xy -> yz`).
- **Mouse wheel**: Zooms `×1.14` up / `×0.88` down (`4..80 a₀`).

---

## 26. Brownian Motion & Langevin (`brownian`)

- **Category**: Statistical
- **Render mode**: DrawList (particles with fading trails, optional optical-trap ring, and top-right `MSD(t)` vs `4Dt` inset plot)

### Governing Equations

```text
Overdamped 2D Langevin equation:
  dx = (v_drift - (k/γ) x + v_active) dt + sqrt(2 T / γ) dW
Diffusion and mean-squared displacement:
  D = T / γ,   MSD(t) = ⟨|r(t) - r(0)|²⟩ = 4 D t
Active heading diffusion:
  dθ = sqrt(2 (0.4 + 0.015 v_active) dt) · N(0, 1)
```

### Numerical Method

- **Integrator**: Explicit Euler-Maruyama per particle (`10..300` particles) with Box-Muller normal noise; positions clamped to `[4, w-4] × [4, h-4]`.
- **Optical trap**: Harmonic restoring force `-(k/γ)(r - r_center)` around viewport center; `Trap energy = 0.5 k ⟨r²⟩`.
- **Diagnostics**: `MSD` is the average squared displacement from each particle's initial position `(x0, y0)`; history sampled every 12 steps (240 points max) and plotted against the theoretical line `4 D t`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `particle_count` | Particles | 10..300 (step 1) | 120 | — |
| `temperature` | Temperature T | 0.0..20.0 (step 0.1) | 6.0 | — |
| `drag` | Drag γ | 0.1..4.0 (step 0.05) | 0.6 | 1/s |
| `drift_x` | Drift X | -80.0..80.0 (step 1.0) | 0.0 | px/s |
| `drift_y` | Drift Y | -80.0..80.0 (step 1.0) | 0.0 | px/s |
| `trap_strength` | Optical trap k | 0.0..6.0 (step 0.05) | 0.0 | — |
| `active_speed` | Active speed | 0.0..120.0 (step 1.0) | 0.0 | px/s |
| `trail_length` | Trail length | 0..80 (step 1) | 40 | points |
| `dt` | Time step | 0.002..0.05 (step 0.001) | 0.016 | s |
| `seed` | Seed | 1..99999 (step 1) | 1337 | — |

Changing `seed` resets positions, trails, and `MSD(t)` history.

### Presets

- **Free Diffusion** (`free_diffusion`): `pc = 120, T = 6.0, γ = 0.6`; linear `MSD(t) = 4Dt` growth.
- **Optical Trap** (`optical_trap`): `k = 3.5, T = 4.0, γ = 0.8, pc = 100`; particles confined near center, `MSD` plateaus.
- **Drift Flow** (`drift_flow`): `drift_x = 30, T = 4.0, γ = 0.7`; advection plus diffusion.
- **Active Matter** (`active_matter`): `active_speed = 55, T = 3.0, γ = 0.8, pc = 160`; self-propelled particles (cyan).
- **Colloid Mix** (`colloid_mix`): `T = 5.0, γ = 0.9, active_speed = 14, k = 0.35, pc = 200, trail = 50`.

### Metrics

- **MSD**: Mean squared displacement from initial positions (px²).
- **Diffusion D**: `T / γ` in px²/s.
- **Mean speed**: Smoothed mean particle speed in px/s.
- **Trap energy**: `0.5 k ⟨r²⟩`.
- **Steps**: Total simulation steps.

### Interaction Tips

- **Left-click / drag**: Applies a swirling vortex force field around the cursor (`2.2 Δ - 1.1 Δ⊥`).
- **Mouse wheel**: Unused.

---

## 27. Dendritic Crystal Growth (`crystal_growth`)

- **Category**: Patterns
- **Render mode**: Field (`140 x 140` grid resampled to viewport; views: `mass`, `age`, `temperature`; copper colormap)

### Governing Equations

```text
Supercooling diffusion on liquid cells:
  dT/dt = D ∇²T,   T = 1 ambient boundary, T = 0.05 on crystal
Attachment probability of a frontier cell:
  p = clamp(attach · weight(θ) · supercooling · T[cell], 0, 0.98)
Anisotropy weight (n-fold symmetry):
  weight(θ) = (1 - A) + A · ((cos(n θ) + 1) / 2)³
```

### Numerical Method

- **Substeps**: Up to 8 substeps per frame scaled by `time_scale`; each substep performs one 5-point diffusion sweep followed by `growth_rate` stochastic frontier attempts.
- **Frontier**: 8-neighbor halo of crystal cells; when a cell attaches, it sets `T = sink (0.05)` and replicates across `n` rotations about the grid center (`n = 6, 4`, or `0` for isotropic).
- **Views**: `mass` (crystal = 1, liquid = `0.25 T`), `age` (`birth / max_birth`), `temperature` (supercooling field `T`).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `anisotropy` | Anisotropy | 0.0..1.0 (step 0.01) | 0.65 | — |
| `supercooling` | Supercooling | 0.1..2.0 (step 0.05) | 1.0 | — |
| `attachment_prob` | Attachment Prob | 0.05..1.0 (step 0.01) | 0.55 | — |
| `diffusion` | Diffusion | 0.0..0.24 (step 0.01) | 0.12 | — |
| `symmetry` | Symmetry | 6 (Hexagonal), 4 (Square), none (Isotropic) | 6 | — |
| `growth_rate` | Growth Rate | 1..200 (step 1) | 48 | attempts/step |
| `time_scale` | Time Scale | 0.25..4.0 (step 0.05) | 1.0 | — |
| `view` | View | mass, age, temperature | mass | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `reset` | Reset Crystal | button | — | — |

Changing `seed` or pressing `reset` clears the crystal to a single center seed.

### Presets

- **Snowflake** (`snowflake`): `A = 0.7, supercooling = 1.0, attach = 0.55, D = 0.12, sym = 6, rate = 48, view = mass`.
- **Dendrite** (`dendrite`): `A = 0.9, supercooling = 1.2, attach = 0.45, D = 0.15, sym = 4, rate = 60, view = age`.
- **Hoarfrost** (`hoarfrost`): `A = 0.3, supercooling = 0.8, attach = 0.7, D = 0.05, sym = 6, rate = 80, view = temperature`.
- **Sea Ice** (`sea_ice`): `A = 0.15, supercooling = 1.4, attach = 0.8, D = 0.2, sym = none, rate = 100, view = mass`.
- **Coral Crystal** (`coral`): `A = 0.5, supercooling = 0.7, attach = 0.35, D = 0.08, sym = 4, rate = 30, view = age`.

### Metrics

- **Crystal Fraction**: Occupied grid percentage.
- **Radius**: Maximum crystal distance from center in grid cells.
- **Branches / Tips**: Crystal cells with 1 or 2 occupied 8-neighbors.
- **Mean Symmetry**: Fraction of crystal cells whose `n`-fold rotated counterparts are also crystal.
- **Steps**: Substeps executed.

### Interaction Tips

- **Left-click**: Seeds a new crystal (with active symmetry replication) at the clicked cell.
- **Mouse wheel**: Unused.

---

## 28. 2D Seismic Elastic Waves (`seismic`)

- **Category**: Geophysics
- **Render mode**: Field (viewport-sized grid; particle speed `|v|` mapped through copper colormap with smoothed peak normalization)

### Governing Equations

```text
2D P-SV velocity-stress elastic wave equation:
  ρ ∂v/∂t = ∇·σ
  ∂σ/∂t = λ (∇·v) I + μ (∇v + ∇vᵀ)
Lamé parameters:
  μ = v_s²,   λ = max(0, v_p² - 2 μ),   v_s clamped to [0.35, 0.68] v_p
```

### Numerical Method

- **Staggered-grid FDTD**: Velocity `(vx, vy)` and stress `(sxx, syy, sxy)` components with free top surface (`syy` mirrored, `sxy = 0` at `j = 0`) and quadratic sponge margins absorbing outgoing waves.
- **CFL substeps**: `sub_dt = min(dt, 0.55 / (vp_max √2))`, 1..8 substeps per frame; viscous damping factor `1 / (1 + damping · dt)`.
- **Sources**: Gaussian stress pulses `exp(-0.5 r²/σ²)`; `fault` injects 21 pulses along a dipping line; `lamb` injects at the free surface.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Preset | earthquake, layered, basin, fault, lamb | earthquake | — |
| `source_strength` | Source Strength | 0.2..5.0 (step 0.1) | 1.5 | — |
| `vp` | P-Wave Speed | 60.0..240.0 (step 5.0) | 140.0 | cell/s |
| `vs` | S-Wave Speed | 35.0..150.0 (step 5.0) | 80.0 | cell/s |
| `layer_depth` | Layer Depth | 0.15..0.85 (step 0.02) | 0.45 | — |
| `layer_contrast` | Layer Contrast | 0.4..2.2 (step 0.05) | 1.7 | — |
| `damping` | Damping | 0.0..1.5 (step 0.02) | 0.08 | 1/s |
| `dt` | Substep dt | 0.0005..0.005 (step 0.0005) | 0.002 | s |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.05) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `reset` | Reset | button | — | — |

Changing `vp`, `vs`, `layer_depth`, or `layer_contrast` rebuilds the material field immediately.

### Presets

- **Earthquake Point Source** (`earthquake`): Homogeneous crust with a deep central source at `y = 0.48 h`.
- **Layered Crust** (`layered`): Faster lower layer (`contrast = 1.7`) below `depth = 0.45`; reflected and refracted phases at the interface.
- **Basin Amplification** (`basin`): Elliptical low-velocity sedimentary basin (`0.42×` velocities) near the top; source at `x = 0.18 w, y = 0.24 h` shows trapping and amplification.
- **Fault Rupture** (`fault`): 21-pulse dipping line source along a fault trace.
- **Lamb's Problem** (`lamb`): Homogeneous half-space (`contrast = 1.0`) with a surface source at `(0.5 w, 3)`, showing Rayleigh and surface waves.

### Metrics

- **Max Amplitude**: Peak particle speed `|v|`.
- **Energy**: Mean kinetic plus scaled elastic energy density.
- **P Front Radius / S Front Radius**: Expected P- and S-wave front radii (`v_eff · t`, clamped to half-diagonal) in cells.
- **Layers**: Active material layer count (`1..3`).
- **Steps**: Substeps executed.

### Interaction Tips

- **Left-click / drag**: Injects stress pulses at the cursor (stronger on click, weaker while dragging).
- **Mouse wheel**: Adjusts `source_strength` by `±0.1` (`0.2..5.0`).
