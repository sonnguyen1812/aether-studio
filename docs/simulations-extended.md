# Aether Simulations Reference — Extended Set

Supplement to `docs/simulations.md`. Covers the extended simulation set registered in `crates/aether-core/src/sims/mod.rs` (89 registered simulations total, all implemented), including the Wave 10 additions (`soliton`, `em_wave`, `hydrogen`, `brownian`, `crystal_growth`, `seismic`), the Wave 11–12 additions (`vortex`, `chaos_map`, `wildfire`, `rigid_body`, `elastic_beam`, `percolation`, `gpe`, `magnetic_pendulum`, `spin_wave`, `mhd`, `fourier_optics`), the Wave 13–14 additions (`molecular_dynamics`, `plasma_pic`, `quasicrystal`, `airfoil`), the Wave 15 additions (`shock_tube`, `heat_flow`, `stochastic_resonance`, `grav_wave`), the Wave 16 additions (`cahn_hilliard`, `sine_gordon`, `bloch`, `ocean_wave`), the Wave 17 additions (`porous_flow`, `heat_engine`, `relativity`, with `bloch` implemented), the Wave 18 additions (`spiral_galaxy`, `phyllotaxis`, `phonon_lattice`, `precession`), the Wave 19 addition (`slime_mold`), the Wave 21 additions (`double_pendulum`, `bz_reaction`, `kelvin_helmholtz`), the Wave 22 additions (`turing`, `hopfield`, `rayleigh_benard`, `ising_3d`), the Wave 23 additions (`lotka_volterra`, `chua_circuit`, `coupled_pendulums`, `izhikevich_network`), the Wave 24 additions (`three_body`, `fitzhugh_nagumo`, `mandelbulb`), the Wave 29 additions (`rossler_attractor`, `rayleigh_taylor`), the Wave 30 additions (`maxwell_2d`, `orbital_resonance`), and the Wave 35 additions (`fpu_chain`, `quantum_walk`, with full implementations of `rayleigh_taylor` and `izhikevich_network`).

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

## 13. Hard-Disk Molecular Dynamics (`hard_disks`)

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

## 14. Chladni Plate Modes (`chladni`)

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

## 15. 3D Raymarched Fractals (`raymarch3d`)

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

## 16. Falling Sand Automaton (`falling_sand`)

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

## 17. Wildfire Spread CA (`wildfire`)

- **Category**: Complex Systems
- **Render mode**: Field (`140 x 100` cell grid resampled to viewport; per-cell palette for fuel, burning, ember, ash, water)

### Governing Equations

```text
Terrain-heightmap forest-fire CA (8-neighbor spread):
  States: 0 fuel, 1 burning, 2 ember, 3 ash, 4 water/firebreak
  Fuel ignition probability from burning/ember neighbor at distance d:
    p_burn = base * align * slope * src / d
    base  = 0.18 * (1 - 0.9 moisture) * (0.35 + 0.9 fuel_density)
    align = max(0.05, 1 + wstr * (dx * cos(wind_dir) + dy * sin(wind_dir)) / d)
    wstr  = 1.6 * wind_speed / 30
    slope = clamp(1 + 4 * slope_effect * (h_here - h_neighbor), 0.2, 4.0)
    src   = 0.6 (ember) or 0.5 + 0.5 * heat (burning)
  Burning heat decays by 0.085 per step; ember heat decays by 0.3 per step
  Wind-blown sparks: burning cells emit sparks with prob 0.012 * wstr when wind_speed > 2
    spark jumps 2..7 cells downwind, igniting ember in empty fuel
  Lightning: empty cell ignites with prob ignition_rate * 0.0004 per step
  Heightmap: 6-octave sine sum with seeded phases
```

### Numerical Method

- **Grid**: Fixed `140 x 100` cells; synchronous double-buffered update per CA tick.
- **Order**: Burning/ember heat decay -> neighbor spread scan (Moore 8-neighborhood) -> spark deposition -> swap buffers.
- **Accumulator**: `acc += time_scale * dt` (dt clamped `0..0.1`); `floor(acc)` ticks per frame, capped at 8.
- **Reset**: Cells seeded as fuel with probability `fuel_density` else water (`4`); central 5x5 disk cleared to fuel and center cell ignited.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `wind_dir` | Wind Direction | 0.0..360.0 (step 1.0) | 45.0 | deg |
| `wind_speed` | Wind Speed | 0.0..30.0 (step 0.5) | 8.0 | m/s |
| `moisture` | Moisture | 0.0..1.0 (step 0.01) | 0.25 | — |
| `fuel_density` | Fuel Density | 0.05..0.95 (step 0.01) | 0.65 | — |
| `slope_effect` | Slope Effect | 0.0..2.0 (step 0.05) | 1.0 | — |
| `ignition_rate` | Ignition Rate | 0.0..1.0 (step 0.01) | 0.05 | — |
| `time_scale` | Time Scale | 0.25..8.0 (step 0.25) | 1.5 | x |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `reset` | Reset | button | — | — |

Changing `seed` takes effect on the next reset.

### Presets

- **Forest Fire** (`forest_fire`): wind `45°` at `8 m/s`, `moisture = 0.25`, `fuel_density = 0.65`, `slope_effect = 1.0`, `ignition_rate = 0.05`.
- **Wind-Driven** (`wind_driven`): wind `20°` at `24 m/s`, `moisture = 0.15`, `fuel_density = 0.75`, extra ignition at `(12, GH/2)`.
- **Firebreak Containment** (`firebreak`): wind `0°` at `12 m/s`, `fuel_density = 0.8`, vertical 5-cell water firebreak at `x = GW/2`, ignition at `(GW/4, GH/2)`.
- **Crown Fire** (`crown_fire`): wind `60°` at `26 m/s`, `moisture = 0.08`, `fuel_density = 0.92`, `slope_effect = 1.6`, `ignition_rate = 0.15`.
- **Island Volcano** (`island_volcano`): wind `180°` at `10 m/s`, `moisture = 0.2`, `fuel_density = 0.9`; cells outside a central ellipse are water, center ignited.

### Metrics

- **Burning Cells**: Count of active burning cells (`state 1`).
- **Burned Fraction**: Percentage of cells in states burning, ember, or ash.
- **Perimeter**: Burning cells with fewer than 4 burning 4-neighbors.
- **Peak Intensity**: Maximum heat among burning cells.
- **Steps**: Total CA ticks executed.

### Interaction Tips

- **Left-click / drag**: Ignites fuel or ash cells in a radius-3 cell brush.
- **Right-click / drag**: Paints water/firebreak cells that block spread.
- **Mouse wheel**: Rotates wind direction by `±10°`.

### Experiments

- Vary `moisture` from `0` to `1` to find where fires fail to percolate.
- Compare burned-area shapes under wind directions `0°`, `90°`, `180°`, and `270°`.
- Paint a firebreak with the right mouse button and test whether it stops the fire front.

---

## 18. Cellular Automata Zoo (`celauto`)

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

## 19. KdV Solitons (`soliton`)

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

## 20. 1D Maxwell EM Waves (`em_wave`)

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

## 21. Hydrogen Atom Orbitals (`hydrogen`)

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

## 22. Brownian Motion & Langevin (`brownian`)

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

## 23. Dendritic Crystal Growth (`crystal_growth`)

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

## 24. 2D Seismic Elastic Waves (`seismic`)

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


---

## 25. Point Vortex Dynamics (`vortex`)

- **Category**: Fluid
- **Render mode**: DrawList (vortex cores as circles, fading trails, copper positive / cyanotype negative circulation, pointer stir ring)

### Governing Equations

```text
2D point-vortex Hamiltonian system with softened cores:
  dx_i/dt = sum_{j != i} Gamma_j (y_i - y_j) / (r_ij^2 + eps^2)
  dy_i/dt = -sum_{j != i} Gamma_j (x_i - x_j) / (r_ij^2 + eps^2)
Hamiltonian:
  H = -sum_{i < j} Gamma_i Gamma_j * 0.5 * ln(r_ij^2 + eps^2)
Linear impulse:
  P = (-sum_i Gamma_i y_i,  sum_i Gamma_i x_i)
```

### Numerical Method

- **Integrator**: Explicit midpoint (RK2) with substeps `h <= 0.01`; `dt_eff = clamp(dt * time_scale, 0.0005, 0.08)`, `substeps = clamp(ceil(dt_eff / 0.01), 1, 16)`.
- **Evaluation**: Direct all-pairs velocity sum (`O(N^2)`) each substep; positions clamped to `[-w, 2w] x [-h, 2h]` to prevent escape.
- **Trails**: Per-vortex history of up to `trail_length` points drawn as fading segments (`alpha 0.05..0.40`).
- **Stability & accuracy**: Unit tests verify dipole translation speed `Gamma / (2 d)` within 2%, opposite-sign momentum conservation within 5%, and bounded energy for random turbulence.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `vortex_count` | Vortices | 2..64 (step 1) | 24 | — |
| `circulation` | Circulation Γ | 10..500 (step 5) | 120 | — |
| `softening` | Core Softening | 0.0..20.0 (step 0.5) | 3.0 | — |
| `dt` | Time Step | 0.001..0.05 (step 0.001) | 0.016 | — |
| `trail_length` | Trail Length | 0..80 (step 1) | 28 | points |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `reset` | Reset | button | — | — |

Changing `vortex_count` or `seed` resets the vortex configuration.

### Presets

- **Vortex Dipole** (`dipole`): Opposite-sign pair at `(0.5 w, 0.5 h ∓ 0.09 h)`, translating perpendicular to the separation vector at `Gamma / (2 d)`.
- **Karman Street** (`karman`): Alternating `±Gamma` vortices in two staggered rows (`y = 0.5 h ± 0.08 h`) across `0.75 w`; count clamped to `8..32`.
- **Ring Collapse** (`ring`): `n` same-sign vortices on a circle of radius `0.3 min(w, h)`; count clamped to `8..32`.
- **Random Turbulence** (`turbulence`): `vortex_count` random-sign vortices in the central `80%` of the domain; count clamped to `8..64`.
- **Merger Pair** (`merger`): Two same-sign `+Gamma` vortices near `(0.45 w, 0.5 h)` plus two weaker `-0.6 Gamma` vortices.

### Metrics

- **Total Circulation**: Sum of `Gamma_i`.
- **Hamiltonian Energy**: Softened point-vortex Hamiltonian `H`.
- **Momentum**: Magnitude of linear impulse `|P|`.
- **Max Speed**: Peak vortex velocity magnitude in px/s.
- **Steps**: Integrator steps executed.

### Interaction Tips

- **Left-click**: Adds a positive-circulation vortex (`+Gamma`) at the cursor.
- **Right-click**: Adds a negative-circulation vortex (`-Gamma`) at the cursor.
- **Left-drag**: Stirs vortices within `140 px` of the cursor by rotating them up to `0.12 rad` scaled by distance.

### Experiments

- Run **Vortex Dipole** and check that opposite-sign vortices translate together rather than orbit; compare speed with `Gamma / (2 d)`.
- Increase `softening` and observe how close opposite-sign cores avoid the `1/r` singularity.
- In **Karman Street**, vary `circulation` to see alternating vortex pairing and wake instability.
- In **Ring Collapse**, watch a ring of same-sign vortices rotate and deform into a cluster.

---

## 26. Chaos Maps & Bifurcation (`chaos_map`)

- **Category**: Chaos
- **Render mode**: DrawList (bifurcation point cloud, Lyapunov curve, or cobweb plot with diagonal, map curve, and orbit staircase)

### Governing Equations

```text
Logistic: x_{n+1} = r x_n (1 - x_n),            r in [2.4, 4.0]
Tent:     x_{n+1} = r * min(x_n, 1 - x_n),      r in [1.0, 2.0]
Henon:    x_{n+1} = 1 - a x_n^2 + y_n,          y_{n+1} = 0.3 x_n,   a in [0.8, 1.4]
Standard: p_{n+1} = p_n + K sin(theta_n),
          theta_{n+1} = (theta_n + p_{n+1}) mod 2 pi,                K in [0, 2 pi]
Lyapunov exponent:
  lambda = mean(ln(|f'(x_n)|)) via tangent perturbation eps = 1e-7 with renormalization
```

### Numerical Method

- **Type**: Static iterative map evaluator (`step()` is a no-op); the orbit and diagnostics are recomputed whenever a control or pointer changes.
- **Orbit diagnostics**: `transient` iterations discarded, then `iterations` orbit points recorded (last 256 retained); mean orbit value, finite-time Lyapunov exponent (tangent vector renormalized each step), and period detection on the last 64 points (tolerance `1e-5`) when `lambda <= 0.01`.
- **Views**:
  - `bifurcation`: columns across the parameter range (`60..380` columns) with `transient.min(100)` warmup and `iterations.min(60)` attractor samples, `resolution * 2` points per column.
  - `lyapunov`: `lambda(r)` curve over `80..420` columns with `transient.min(120)` warmup and `iterations.min(120)` iterations; positive values copper, negative cyan.
  - `cobweb`: map curve sampled at 180 segments plus orbit staircase for the current `r` and `x0`.
- **Stability & accuracy**: Unit tests verify logistic fixed point at `r = 2.8`, period-2 at `r = 3.2`, and chaos with `lambda > 0.3` at `r = 4.0`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `map` | Map | logistic, henon, standard, tent | logistic | — |
| `r` | r / a / K | 0.0..6.5 (step 0.001) | 3.7 | — |
| `x0` | Initial x0 | 0.001..0.999 (step 0.001) | 0.4 | — |
| `iterations` | Iterations | 10..1000 (step 10) | 120 | iter |
| `transient` | Transient | 0..1000 (step 10) | 200 | iter |
| `view` | View | bifurcation, cobweb, lyapunov | bifurcation | — |
| `resolution` | Resolution | 1..4 (step 1) | 2 | — |
| `seed` | Seed | 1..10000 (step 1) | 1337 | — |

Changing `map` loads that map's default `r` (`3.7`, `1.4`, `1.2`, `1.9`) and recomputes.

### Presets

- **Logistic Bifurcation** (`logistic_bifurcation`): Logistic, bifurcation view, `r = 3.7`, `x0 = 0.4`, 120 iterations, 200 transient.
- **Period Doubling** (`period_doubling`): Logistic, cobweb view, `r = 3.2` (period-2 orbit).
- **Chaos & Windows** (`chaos_windows`): Logistic, Lyapunov view, `r = 3.9`, 240 iterations.
- **Hénon Attractor** (`henon_attractor`): Hénon map, cobweb view, `a = 1.4`, `x0 = 0.1`.
- **Cobweb Plot** (`cobweb_plot`): Logistic, cobweb view, `r = 3.8`, `x0 = 0.2`.

### Metrics

- **Map**: Active map label.
- **r / a / K**: Current parameter value.
- **Lyapunov λ**: Signed finite-time Lyapunov exponent (primary metric).
- **Orbit Mean**: Mean of the recorded orbit values.
- **Regime**: `Chaotic` when `lambda > 0.01`, otherwise `Period-n` (detected period, default 1).
- **Points Plotted**: Number of primitives emitted in the last render pass.

### Interaction Tips

- **Left-drag**: Scans the parameter horizontally across the plot (`r` in bifurcation/Lyapunov views, `x0` in cobweb view).
- **Mouse wheel**: Adjusts `r` by `±0.05` (clamped `0..6.5`).

### Experiments

- On the logistic map, drag across `r = 3.0..4.0` in bifurcation view: locate the period-doubling cascade and the periodic windows inside chaos.
- Switch to Lyapunov view and compare zero crossings of `lambda` with the bifurcation diagram.
- In **Hénon Attractor**, vary `a` between `0.8` and `1.4` and watch the cobweb collapse from a strange attractor to a fixed point.
- Use **Period Doubling** (`r = 3.2`) and vary `x0` to verify convergence to the same period-2 cycle.

---

## 27. Rigid Body Dynamics (`rigid_body`)

- **Category**: Mechanics
- **Render mode**: DrawList (3D perspective wireframe box, principal axes, angular velocity vector, origin marker)

### Governing Equations

```text
Body-frame Euler equations with linear damping and gravity torque:
  I1 w1' = (I2 - I3) w2 w3 - damping w1 + tau1
  I2 w2' = (I3 - I1) w3 w1 - damping w2 + tau2
  I3 w3' = (I1 - I2) w1 w2 - damping w3 + tau3
  tau = gravity_torque * (0, 0, 1) x R^T (0, -1, 0)

Quaternion kinematics:
  q' = 0.5 * q ⊗ (0, w),   q <- q / |q|

Diagnostics:
  E = 0.5 (I1 w1^2 + I2 w2^2 + I3 w3^2)
  |L| = sqrt((I1 w1)^2 + (I2 w2)^2 + (I3 w3)^2)
```

### Numerical Method

- **Integrator**: Classical RK4 on `(ω, q)` with 4 fixed substeps per frame; `total = min(dt, 0.05) * time_scale`, `h = total / 4`; quaternion normalized after every substep.
- **Projection**: Perspective projection with interactive yaw/pitch and zoom (`dist = 4.2`, scale `dist / (dist + z) * min(w, h) * 0.24 * zoom`). Auto-rotate advances yaw at `0.35 rad/s`.
- **Stability & accuracy**: Unit tests verify torque-free energy and angular momentum conservation to `< 1e-4` over 240 steps, quaternion norm error `< 1e-6`, and intermediate-axis spin flip (Dzhanibekov) on the default inertia tensor.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `inertia1` | Inertia I1 | 0.2..6.0 (step 0.05) | 1.0 | — |
| `inertia2` | Inertia I2 | 0.2..6.0 (step 0.05) | 2.5 | — |
| `inertia3` | Inertia I3 | 0.2..6.0 (step 0.05) | 3.5 | — |
| `spin1` | Spin ω1 | -8.0..8.0 (step 0.05) | 0.25 | rad/s |
| `spin2` | Spin ω2 | -8.0..8.0 (step 0.05) | 3.0 | rad/s |
| `spin3` | Spin ω3 | -8.0..8.0 (step 0.05) | 0.05 | rad/s |
| `damping` | Damping | 0.0..0.5 (step 0.005) | 0.0 | 1/s |
| `gravity_torque` | Gravity Torque | 0.0..5.0 (step 0.05) | 0.0 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.05) | 1.0 | — |
| `auto_rotate` | Auto Rotate | toggle | true | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Presets are selected through the preset controls (`dzhanibekov`, `stable_spin`, `tumbling_box`, `asymmetric_top`, `precessing_gyro`).

### Presets

- **Dzhanibekov Flip** (`dzhanibekov`): `I = (1.0, 2.5, 3.5)`, `ω = (0.25, 3.0, 0.05)`; torque-free spin about the intermediate axis flips periodically.
- **Stable Spin** (`stable_spin`): `I = (1.0, 2.0, 3.0)`, `ω = (0, 0, 4.0)`; rotation about the maximum-inertia axis stays steady.
- **Tumbling Box** (`tumbling_box`): `I = (1.2, 2.4, 3.8)`, `ω = (1.5, 2.0, 0.8)`, `damping = 0.02`; fully three-axis tumbling.
- **Asymmetric Top** (`asymmetric_top`): `I = (1.5, 3.0, 2.2)`, `ω = (0.4, 1.2, 3.5)`, `damping = 0.01`; precession and nutation with damping.
- **Precessing Gyro** (`precessing_gyro`): `I = (1.0, 2.0, 1.2)`, `ω = (0, 0, 5.0)`, `gravity_torque = 1.5`; gravity torque drives steady precession.

### Metrics

- **|ω|**: Angular velocity magnitude (rad/s).
- **Rotational energy**: `E` (primary metric).
- **Angular momentum L**: `|L|` magnitude.
- **Quat norm error**: `||q| - 1|` (normalization drift).
- **Steps**: Number of frames stepped.

### Interaction Tips

- **Left-drag**: Orbits the camera (yaw/pitch; pitch clamped to `±1.4 rad`).
- **Right-drag**: Applies spin impulse to `ω1` and `ω2` (`dx * 0.02`, `dy * 0.02`, clamped `±50`).
- **Mouse wheel**: Zooms exponentially (`exp(-y * 0.001)`, clamped `0.35..3.5`).

### Experiments

- Run **Dzhanibekov Flip** and watch the white angular velocity vector flip sign along the intermediate axis while `Rotational energy` and `Angular momentum L` stay constant.
- Set `gravity_torque = 0` and `damping = 0`, then change `I1/I2/I3`: verify energy conservation holds for arbitrary inertia ratios.
- Turn on `Gravity Torque` in **Precessing Gyro** and increase it to see nutation amplitude grow.
- Raise `damping` to watch rotational energy decay exponentially.

---

## 28. Elastic Beam Buckling (`elastic_beam`)

- **Category**: Mechanics
- **Render mode**: DrawList (ghost initial beam, curvature-coloured live rod, fixed/free node markers, end load arrow)

### Governing Equations

```text
Discrete elastica with N nodes and rest length L0:
  Bending stiffness: kb = 45 * stiffness
  Second difference: d_i = p_{i-1} - 2 p_i + p_{i+1}
  Bending force: a_i += 2 kb d_i,  a_{i-1} -= kb d_i,  a_{i+1} -= kb d_i
  Gravity: a_i.y += gravity
Inextensible segment constraints (4 Gauss-Seidel passes):
  |p_{i+1} - p_i| = L0
Base drive:
  p_0.y = anchor_y + drive_amp * sin(2 pi drive_freq t)
Damping:
  velocity scaled by clamp(1 - 0.5 damping, 0.5, 1.0) per substep
```

### Numerical Method

- **Integrator**: Position-based Verlet `p_next = p + damp * (p - p_prev) + a h^2`, 4 substeps per frame; `total = clamp(dt, 0, 0.05) * time_scale`, `h = total / 4`. Positions clamped to `[-40, w + 40] x [-40, h + 40]`.
- **Constraints**: Segment lengths projected back to `rest_len` for 4 iterations; fixed endpoints and pointer-dragged nodes are not moved.
- **Presets geometry**: Cantilever (`x = 0.16 w`, `y = 0.42 h`, span `0.66 w`), buckling column (`span = 0.56 w`, sine imperfection `0.6 + (seed % 7) * 0.1`), bridge (`x = 0.18..0.82 w`, `y = 0.30 h`), driven oscillator (`x = 0.18 w`, span `0.60 w`), snap arch (`y = 0.72 h`, arch height `0.30 h`).
- **Stability & accuracy**: Unit tests verify cantilever sag under gravity, lateral buckling when compression exceeds the Euler load, and finite geometry across all presets.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `stiffness` | Bending Stiffness | 0.1..12.0 (step 0.1) | 2.5 | — |
| `compression` | Compression | 0.0..0.6 (step 0.01) | 0.0 | — |
| `damping` | Damping | 0.0..0.4 (step 0.01) | 0.04 | — |
| `gravity` | Gravity | 0.0..1500.0 (step 25.0) | 500.0 | px/s² |
| `drive_amp` | Drive Amp | 0.0..60.0 (step 1.0) | 0.0 | px |
| `drive_freq` | Drive Freq | 0.2..4.0 (step 0.05) | 1.0 | Hz |
| `node_count` | Nodes | 12..64 (step 1) | 36 | — |
| `time_scale` | Time Scale | 0.1..2.5 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `reset` | Reset Beam | button | — | — |

Changing `node_count`, `seed`, or pressing `reset` rebuilds the beam. Changing `compression` in the buckling preset moves the end anchor live.

### Presets

- **Cantilever Sag** (`cantilever_sag`): Fixed left end, free right end; `stiffness = 2.5, gravity = 500, damping = 0.04`.
- **Buckling Column** (`buckling_column`): Both ends fixed; `stiffness = 2.0, compression = 0.35, damping = 0.02, gravity = 0`; straight column with sine imperfection buckles laterally.
- **Bridge Span** (`bridge_span`): Both ends fixed at `y = 0.30 h`; `stiffness = 3.0, gravity = 700, damping = 0.05`.
- **Driven Oscillator** (`driven_oscillator`): Fixed left end driven vertically; `drive_amp = 18, drive_freq = 1.2, gravity = 200, damping = 0.02`.
- **Snap Arch** (`snap_arch`): Both ends fixed; sinusoidal arch of height `0.30 h`; `stiffness = 1.6, gravity = 400, damping = 0.03`.

### Metrics

- **Max Deflection**: Largest displacement from the initial configuration (px, primary metric).
- **End Shortening**: Change in end-to-end distance relative to `rest_len * (n - 1)` (px).
- **Max Curvature**: Peak normalized second difference `|d_i| / L0`.
- **Energy**: Discrete bending energy plus kinetic energy.
- **Mode**: Number of curvature sign changes plus one.
- **Steps**: Frames stepped.

### Interaction Tips

- **Left-click / drag**: Grabs the nearest node within `55 px` and pins it to the cursor; releasing frees it.
- **Mouse wheel**: Unused.

### Experiments

- In **Buckling Column**, raise `compression` from `0.0` to `0.35` and watch the beam snap laterally past the Euler load (mode increases).
- Compare `stiffness = 0.5` vs `8.0` on **Cantilever Sag**: larger stiffness reduces sag and raises the bending energy.
- On **Driven Oscillator**, sweep `drive_freq` through the fundamental resonance and observe growing oscillation amplitude.
- On **Snap Arch**, press down with the pointer past the arch apex and release to trigger snap-through.

---

## 29. Percolation & Clusters (`percolation`)

- **Category**: Statistical
- **Render mode**: DrawList (96x96 cell circles and connection segments; spanning clusters yellow, largest cluster cyan, others golden-angle HSV; bottom threshold bar with current `p` green tick and `p_c` red tick)

### Governing Equations

```text
2D square-lattice percolation (G = 96, N = 9216):
  Site mode: each cell occupied with probability p; 4-neighbor connectivity
  Bond mode: each horizontal/vertical bond present with probability p; cells incident to a bond are occupied
  Invasion mode: start at cell 0; maintain frontier of empty 4-neighbors; invade lowest random-weight frontier cell
  Sweep mode: p changes by ±0.02 per tick (bouncing at 0 and 1), regenerating the lattice
  Threshold: p_c(square site) = 0.592746; order parameter P_inf = S_max / N
Union-find cluster labeling with path compression; spanning if a cluster touches
both left and right edges or both top and bottom edges.
```

### Numerical Method

- **Grid**: Fixed `96 x 96`; random weights and occupancy come from a seeded xorshift64 stream (`seed ^ 0x9e3779b97f4a7c15`).
- **Relabeling**: Full union-find pass after every change; cluster IDs, sizes, and edge-contact flags recomputed.
- **Stepping**: `dt_eff = min(dt, 0.1) * time_scale`. Invasion accumulates `dt_eff * growth_rate` cells (up to 256/frame); sweep accumulates `dt_eff * growth_rate * 0.05` and advances one `±0.02` occupancy tick per unit.
- **Stability & accuracy**: Unit tests verify `p = 0` has no clusters, `p = 1` is one spanning cluster of `N` cells, and cluster count decreases from `p = 0.25` to `p = 0.60`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `occupancy` | Occupancy p | 0.0..1.0 (step 0.005) | 0.5927 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |
| `cell_size` | Cell Size | 2..12 (step 1) | 6 | px |
| `show_spanning` | Show Spanning | toggle | true | — |
| `mode` | Mode | site, bond, invasion, sweep | site | — |
| `growth_rate` | Growth Rate | 0.1..20.0 (step 0.1) | 2.0 | cells/s |
| `highlight_largest` | Highlight Largest | toggle | true | — |
| `time_scale` | Time Scale | 0.0..4.0 (step 0.05) | 1.0 | — |
| `reset` | Reset | button | — | — |

Changing `occupancy`, `seed`, or `mode` regenerates the lattice.

### Presets

- **Random Site** (`random_site`): Site mode at `p = p_c ≈ 0.5927`, spanning and largest highlights on.
- **Spanning Cluster** (`spanning`): Site mode at `p = 0.68`; well above threshold with a large spanning cluster.
- **Near Threshold** (`threshold`): Site mode at `p = 0.5927`; critical cluster size distribution.
- **Invasion Growth** (`invasion`): Invasion mode from `p = 0.55` with `growth_rate = 4.0`, pre-grown 80 cells.
- **Lattice Clusters** (`lattice`): Bond mode at `p = 0.5`.

### Metrics

- **Occupied Fraction**: Occupied cells divided by `N`.
- **Cluster Count**: Number of connected clusters.
- **Largest Cluster**: Size `S_max` of the largest cluster (primary metric).
- **Spanning**: `1` if any cluster spans opposite edges, else `0`.
- **Order Parameter**: `S_max / N`.
- **Steps**: Growth/sweep steps executed.

### Interaction Tips

- **Left-click / drag**: Toggles cells under the cursor (adds incident bonds in bond mode) and relabels clusters.

### Experiments

- Drag `occupancy` around `0.59` and watch `Largest Cluster` and `Spanning` jump sharply at `p_c`.
- Switch to `bond` mode and compare the bond percolation threshold (`p_c ≈ 0.5`) with the site threshold (`0.5927`).
- Run **Invasion Growth** and observe the fractal-like invaded cluster.
- In **Sweep** mode, watch the order parameter hysteresis loop as `p` sweeps up and down.

---

## 30. Bose-Einstein Condensate (`gpe`)

- **Category**: Quantum
- **Render mode**: Field (fixed `64 x 64` grid; density `|ψ|²` with smoothed peak normalization or phase `arg(ψ)` masked by density; copper colormap)

### Governing Equations

```text
2D Gross-Pitaevskii equation (dimensionless):
  i ∂ψ/∂t = [ -1/2 ∇² + g |ψ|² + V(x, y) ] ψ
Harmonic trap:
  V = 0.5 * harmonic_trap * (r / trap_radius)^2
Pointer barrier:
  V_barrier = 6 exp(-((x - bx)^2 + (y - by)^2) / (2 * 0.7^2))
Domain: [-8, 8]^2, N = 64, dx = 0.25
Vortex imprint:
  ψ <- ψ * tanh(r / 0.55) * exp(i * charge * atan2(dy, dx))
```

### Numerical Method

- **Integrator**: Second-order Strang split-step Fourier: half kinetic step `exp(-i 0.5 k² dt/2)` via `fft2d`, full potential+interaction phase `exp(-i (V + g|ψ|²) dt)` with dissipation factor `exp(-γ dt)`, half kinetic step. `dt_total = dt * time_scale`.
- **Initialization**: Gaussian condensate of width `max(0.42 trap_radius, 1.2)`; preset imprints (vortex lattice, dark soliton tanh notch, quadrupole breathing perturbation, displaced Gaussian dipole, random-phase quantum turbulence with 6 vortex dipoles). Norm renormalized to `∫|ψ|² dx² = 1` on reset.
- **Diagnostics**: Norm, energy `∫(0.5|∇ψ|² + V|ψ|² + 0.5 g |ψ|⁴) dx²`, peak density, vortex count via 2x2 plaquette phase winding `|Δφ| > π`.
- **Accuracy**: Norm conserved within `< 1%` over 40 steps in unit tests; vortex lattice persists for 25 steps; both density and phase views render opaque non-uniform fields.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `nonlinearity` | Nonlinearity g | 0.0..200.0 (step 1.0) | 80.0 | — |
| `harmonic_trap` | Trap Strength | 0.0..2.0 (step 0.05) | 1.0 | — |
| `trap_radius` | Trap Radius | 1.0..7.5 (step 0.1) | 5.0 | — |
| `vortex_count` | Vortices | 0..16 (step 1) | 4 | — |
| `dissipation` | Dissipation γ | 0.0..0.5 (step 0.01) | 0.0 | 1/s |
| `dt` | Time Step dt | 0.005..0.08 (step 0.005) | 0.02 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.05) | 1.0 | — |
| `view_mode` | View Mode | density, phase | density | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `seed` updates the RNG stream; changing `view_mode` switches between density and phase rendering.

### Presets

- **Vortex Lattice** (`vortex_lattice`): `g = 80, trap = 1.0, R = 5.0, vortices = 4, γ = 0`; square lattice of singly quantized vortices.
- **Dark Soliton** (`dark_soliton`): `g = 60, trap = 1.0, R = 5.0, vortices = 0`; tanh density notch along `x = 0`.
- **Breathing Condensate** (`breathing_condensate`): `g = 40, trap = 1.4, R = 5.0`; quadrupole perturbation `1 + 0.18 (x² - y²) / r²`.
- **Dipole Oscillation** (`dipole_oscillation`): `g = 35, trap = 1.2, R = 5.0`; Gaussian displaced by `0.35 R` sloshes in the trap.
- **Quantum Turbulence** (`quantum_turbulence`): `g = 120, trap = 1.2, R = 5.5, vortices = 12`; random phase field plus 6 vortex-antivortex dipoles.

### Metrics

- **Norm (particles)**: `∫|ψ|² dx²` (starts at 1.0, primary metric).
- **Energy**: Total GPE energy (kinetic + trap + interaction).
- **Peak Density**: Maximum `|ψ|²` on the grid.
- **Vortices**: Count of plaquettes with nonzero phase winding.
- **Time / Steps**: Accumulated simulation time and frames stepped.

### Interaction Tips

- **Left-click / drag**: Places a moving Gaussian barrier (`V = 6`, width `0.7`) under the cursor; released on pointer up.
- **Right-click**: Imprints a vortex-antivortex dipole (charges `+1` and `-1`, separation `0.85`) at the cursor.
- **Mouse wheel**: Unused.

### Experiments

- In **Vortex Lattice**, increase `g` to watch vortices self-organize into a triangular lattice; switch `view_mode` to `phase` to see the `2π` windings.
- On **Dipole Oscillation**, measure the sloshing period vs `harmonic_trap` (`ω = sqrt(trap)`).
- Drag a barrier through a condensate with the left mouse button and watch grey solitons and vortices shed in its wake.
- In **Quantum Turbulence**, set `dissipation > 0` and watch vortex pairs annihilate and energy decay.


---

## 31. Magnetic Pendulum Chaos (`magnetic_pendulum`)

- **Category**: Chaos
- **Render mode**: DrawList (magnet circles, bob, fading trail, optional 24x18 precomputed fractal basin map)

### Governing Equations

```text
2D damped magnetic pendulum (bob position r, velocity v):
  dr/dt = v
  dv/dt = -damping * v - gravity_pull * r
          + sum_i magnet_strength * (r_i - r) / (|r_i - r|^2 + eps^2)^(3/2)
          + driven_swirl

Softening: eps^2 = 0.015 (fixed E2)
Driven swirl (driven_swirl preset):
  s(t) = 0.9 * sin(1.8 * t)
  a_swirl = (-s * r_y, s * r_x)

Energy diagnostic:
  E = 0.5 |v|^2 + 0.5 * gravity_pull * |r|^2
      - sum_i magnet_strength / sqrt(|r_i - r|^2 + eps^2)

Magnet layout:
  three_magnets (default): 3 magnets at radius magnet_radius,
    angles pi/2 + i * 2 pi / 3 (i = 0, 1, 2)
  two_magnets: 2 magnets at (0, +magnet_radius) and (0, -magnet_radius)
```

### Numerical Method

- **Integrator**: Classical RK4 on the 2D state `(r, v)` with time substepping: `h = dt * time_scale`, `sub = clamp(ceil(h / 0.004), 1, 8)`, `sdt = h / sub`.
- **Fractal basins**: When `show_basins` is enabled, a `24 x 18` (432-cell) grid over `[-1.5, 1.5] x [-1.125, 1.125]` is integrated from rest for 90 explicit Euler steps (`dt = 0.02`) and each cell is colored by its nearest magnet; drawn as semi-transparent circles (`alpha = 0.28`) behind the bob.
- **Trails**: Ring buffer of up to `trail_length` bob positions rendered as fading segments (`[0.95, 0.82, 0.45]`, `alpha = 0.85`).
- **Stability & accuracy**: Softening `eps^2 = 0.015` regularizes the inverse-cube singularity; unit tests verify damped capture near a magnet, sensitive divergence for nearby initial positions, and finite DrawList output across all presets.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `magnet_strength` | Magnet Strength | 0.5..12.0 (step 0.1) | 4.0 | — |
| `magnet_radius` | Magnet Radius | 0.2..1.2 (step 0.02) | 0.7 | — |
| `damping` | Damping | 0.0..1.0 (step 0.01) | 0.12 | 1/s |
| `gravity_pull` | Gravity Pull | 0.0..2.0 (step 0.02) | 0.35 | — |
| `initial_x` | Initial X | -1.2..1.2 (step 0.01) | 0.08 | — |
| `initial_y` | Initial Y | -1.2..1.2 (step 0.01) | 0.0 | — |
| `trail_length` | Trail Length | 50..1000 (step 10) | 320 | points |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.05) | 1.0 | — |
| `show_basins` | Show Basins | toggle | false | — |
| `seed` | Seed | 0..9999 (step 1) | 1337 | — |

### Presets

- **Three Magnets** (`three_magnets`): Default equilateral 3-magnet layout (`magnet_strength = 4.0, magnet_radius = 0.7, damping = 0.12, gravity_pull = 0.35, initial_x = 0.08, initial_y = 0.0, trail = 320`). Demonstrates sensitive dependence on initial conditions.
- **Fractal Basins** (`fractal_basins`): Three magnets with `show_basins = true`, low damping `0.02`, `magnet_strength = 5.0`, `trail = 500`; colors each starting region by its capturing magnet.
- **Two Magnets** (`two_magnets`): Vertical two-magnet layout (`magnet_strength = 4.5, magnet_radius = 0.65, damping = 0.14, initial_x = 0.12`), symmetric dividing boundary.
- **Driven Swirl** (`driven_swirl`): Three magnets with periodic rotational forcing `0.9 sin(1.8 t)` (`magnet_strength = 3.5, magnet_radius = 0.75, damping = 0.06, gravity_pull = 0.25, initial_x = 0.3, time_scale = 1.2`).
- **Chaotic Swarm** (`chaotic_swarm`): Strong weak-damping regime (`magnet_strength = 6.0, damping = 0.02, initial_x = 0.01, trail = 600`) sustaining long chaotic transients.

### Metrics

- **Speed**: Bob speed `|v|` (primary metric).
- **Energy**: `0.5 |v|^2 + 0.5 * gravity_pull * |r|^2 - sum_i magnet_strength / sqrt(|r_i - r|^2 + eps^2)`.
- **Nearest Magnet**: Closest magnet label (`M1`, `M2`, or `M3`).
- **Distance**: Distance from the bob to the nearest magnet.
- **Trail**: Number of retained trail points.
- **Steps**: RK4 substeps executed.

### Interaction Tips

- **Left-click / drag**: Places the bob at the cursor (clearing the trail) and drags it with velocity `(p - pos) * 8.0`; releasing starts a new trajectory.
- **Mouse wheel**: Unused.

### Experiments

- Start two nearby initial positions and watch them settle on different magnets: measure how quickly the trajectories separate.
- Enable **Fractal Basins** and compare the basin boundaries with the trajectories; the boundaries are fractal and densely intertwined.
- Increase `damping` and observe the bob settle into one magnet; lower `damping` to keep energy high and motion chaotic.
- In **Driven Swirl**, sweep `magnet_strength` and `gravity_pull` to find where the driven motion becomes periodic.

---

## 32. Spin Waves & Magnons (`spin_wave`)

- **Category**: Magnetism
- **Render mode**: DrawList (56 projected spin arrows along a 1D chain colored by `S_z`/phase, base line, top-left magnetization bar)

### Governing Equations

```text
1D classical Heisenberg spin chain (N = 56 unit vectors s_i):
  ds_i/dt = -s_i x H_eff - alpha * s_i x (s_i x H_eff)
  H_eff = J_{i-1} s_{i-1} + J_i s_{i+1} + (B + K s_{i,z}) z_hat + h_drive(t) x_hat
  h_drive(t) = drive_amp * sin(drive_freq * t)
  |s_i| = 1 renormalized after every substep

Energy diagnostic:
  E = -0.5 * sum_i s_i . H_eff(i)

Magnetization and precession:
  M_z = (1/N) sum_i s_{i,z}
  Precession = (1/N) sum_i |s_i x H_eff(i)|
```

### Numerical Method

- **Integrator**: Explicit Landau-Lifshitz-Gilbert (LLG) step with normalization after each substep: `pre = s x H_eff`, `damp = s x pre`, `ds = -pre - alpha * damp`, `s <- normalize(s + h * ds)`. Substepping: `total = clamp(dt, 0, 0.05) * time_scale`, `sub = clamp(ceil(total / 0.008), 1, 16)`, `h = total / sub`.
- **Initialization & bonds**: Presets set wave-packet (`Packet`), domain-wall (`DomainWall`), uniform precessing (`Fmr`), alternating (`Afm`), or seeded random (`Glass`) spin states. In `spin_glass`, bonds `J_i = exchange_j * (±1) * (0.7 + 0.6 * rand)`; other presets use uniform `J_i = exchange_j`.
- **Diagnostics**: `Domain wall width` is `count / sum(theta_i)` over adjacent pairs with angle `> 0.05 rad` (or `0` if uniform); `|s| norm error` tracks the maximum deviation from unit length.
- **Stability & accuracy**: Unit tests verify Larmor precession frequency `omega ≈ B` within `0.2`, damping alignment to `+z` (`M_z > 0.999`), magnon propagation along the chain, and norm error `< 1e-6`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `exchange_j` | Exchange J | 0.0..2.0 (step 0.02) | 1.0 | J |
| `field_b` | Field B | 0.0..2.0 (step 0.02) | 0.5 | B |
| `anisotropy` | Anisotropy K | 0.0..1.5 (step 0.02) | 0.2 | K |
| `damping` | Damping α | 0.0..0.3 (step 0.005) | 0.02 | α |
| `twist_angle` | Twist Angle | -3.14..3.14 (step 0.05) | 0.0 | rad |
| `drive_freq` | Drive Freq | 0.0..4.0 (step 0.02) | 0.8 | ω |
| `drive_amp` | Drive Amp | 0.0..2.0 (step 0.02) | 0.0 | h |
| `time_scale` | Time Scale | 0.05..4.0 (step 0.05) | 1.0 | x |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Spin Wave Packet** (`packet`): Localized transverse Gaussian-enveloped perturbation (`0.35 exp(-((u - 0.5)/0.12)^2) cos(6 pi u)`), `J = 1.0, B = 0.5, K = 0.2, α = 0.02`; propagates along the chain as a magnon packet.
- **Domain Wall** (`domain_wall`): Twisted chain `theta = 2 atan(12 (u - 0.5))` connecting `±z` domains; `J = 1.0, B = 0.05, K = 0.35, α = 0.03`.
- **Ferromagnetic Resonance** (`ferromagnetic_resonance`): Uniform tilted chain (`(0.15, 0, 0.9887)`) driven at `drive_freq = 1.0, drive_amp = 0.35`; `J = 0.4, B = 1.0, K = 0.1, α = 0.01`.
- **Antiferromagnetic Chain** (`antiferromagnetic`): Alternating `+z / -z` spins with antiferromagnetic exchange `J = -1.0, B = 0.3, K = 0.0, α = 0.02`.
- **Spin Glass** (`spin_glass`): Seeded random unit spins with frustrated random bonds; `J = 1.0, B = 0.4, K = 0.15, α = 0.04`.

### Metrics

- **Mz magnetization**: Mean `S_z` magnetization of the chain (primary metric).
- **Total energy**: `-0.5 sum_i s_i . H_eff(i)` (exchange + Zeeman + anisotropy energy).
- **Precession amplitude**: Mean `|s_i x H_eff(i)|` across sites.
- **Domain wall width**: Effective width `count / sum(theta_i)` over spin pairs with angle `> 0.05 rad`.
- **|s| norm error**: Maximum deviation of `|s_i|` from 1.
- **Steps**: Substeps executed.

### Interaction Tips

- **Left-click / drag**: Twists spins within 6 sites of the cursor by a Gaussian angle profile `twist_angle * exp(-d^2 / 10)`; releasing flips the affected spins by `pi`.
- **Mouse wheel**: Adjusts `field_b` by `±0.1` (clamped `0..2`).

### Experiments

- On **Ferromagnetic Resonance**, sweep `field_b` and check that the precession frequency follows the Larmor relation `omega = B`.
- Increase `damping` and watch all spins relax toward the field axis while `Total energy` decays.
- On **Spin Wave Packet**, compare propagation speed for `exchange_j = 1` vs `2`; higher exchange stiffens the magnon dispersion.
- On **Domain Wall**, vary `twist_angle` and `anisotropy` to see how the domain wall width changes.

---

## 33. Magnetohydrodynamics (`mhd`)

- **Category**: Plasma
- **Render mode**: Field (`64 x 64` periodic grid bilinearly resampled to viewport; selectable view of current density `j`, vorticity `ω`, or `|B|`; copper colormap)

### Governing Equations

```text
2D incompressible resistive MHD (vorticity-streamfunction + vector potential):
  ∂ω/∂t + {ψ, ω} = {A, j} * alfven + ν ∇²ω
  ∂A/∂t + {ψ, A} = η ∇²A
  B = (alfven ∂A/∂y, -alfven ∂A/∂x),   v = (∂ψ/∂y, -∂ψ/∂x)
  ω = -∇²ψ,   j = -∇²A
  {f, g} = ∂f/∂x ∂g/∂y - ∂f/∂y ∂g/∂x
```

### Numerical Method

- **Grid & Poisson solves**: Fixed `64 x 64` periodic grid (`DX = 2 pi / 64`); `crate::math::fft::fft2d` solves `psi = (-∇²)^{-1} ω` and `j = (-∇²)^{-1} A` in Fourier space (`k^2` division with zero-mean `k = 0` mode), keeping `B` divergence-free by construction.
- **Time integration**: Explicit midpoint (RK2) with CFL and viscous limits: `cfl = 0.2 DX / (vmax + alfven + 1.0)`, `visc = 0.1 DX^2 / max(nu + eta, 1e-9)`, `hmax = max(min(dt, min(cfl, visc)), 1e-5)`, up to 8 substeps per frame scaled by `time_scale`.
- **Derivatives**: Periodic central differences for `∂x`, `∂y`, and 5-point Laplacian; `refresh()` recomputes `psi, j, bx, by` after every frame.
- **Diagnostics**: Magnetic energy `0.5 * mean(bx^2 + by^2)`, kinetic energy `0.5 * mean(vx^2 + vy^2)`, peak current `max |j|`, and RMS `div B` residual `sqrt(mean((∂x bx + ∂y by)^2))`.
- **Accuracy**: Unit tests verify `div B residual < 1e-8`, bounded finite energies, and Orszag-Tang evolution with non-uniform rendering.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `resistivity` | Resistivity η | 0.0002..0.05 (step 0.0002) | 0.002 | — |
| `viscosity` | Viscosity ν | 0.0002..0.05 (step 0.0002) | 0.002 | — |
| `alfven_speed` | Alfven Speed | 0.1..3.0 (step 0.1) | 1.0 | — |
| `dt` | Time Step | 0.001..0.02 (step 0.001) | 0.01 | — |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |
| `view_mode` | View | current, vorticity, bmag | current | — |
| `seed` | Seed | 1..9999 (step 1) | 42 | — |

### Presets

- **Orszag-Tang Vortex** (`orszag_tang`): `ω = cos x + cos y`, `A = cos y + 0.5 cos(2x)`; classic doubly periodic vortex/current-sheet benchmark developing MHD turbulence.
- **Current Sheet** (`current_sheet`): `ω = 0.08 sin(x + ph) cos(y - pi)`, `A = 0.4 ln(cosh((y - pi)/0.4)) + 0.04 cos(x + ph) cos(y - pi)`; thin current sheet that tears and reconnects into magnetic islands.
- **Kelvin-Helmholtz** (`kelvin_helmholtz`): Sheared vorticity layer `ω = -0.5/0.35 sech^2((y - pi)/0.35) + ...` rolling up with magnetic field lines.
- **Magnetosonic Pulse** (`magnetosonic`): Localized Gaussian pulse `g = exp(-((x - pi)/0.45)^2)` in `ω` and `A`; propagating fast/slow magnetosonic perturbation.
- **Taylor-Green MHD** (`taylor_green`): Periodic vortical array `ω = 2 sin(x + p) sin(y + p)`, `A = 0.25 (cos(x + p) + cos(y + p))`; decaying vortices coupled to a seed magnetic field.

### Metrics

- **Magnetic Energy**: `0.5 * mean(bx^2 + by^2)` (primary metric).
- **Kinetic Energy**: `0.5 * mean(vx^2 + vy^2)`.
- **Max Current**: Peak current density `|j|`.
- **div B residual**: RMS divergence `sqrt(mean((∂x bx + ∂y by)^2))` (near zero).
- **Steps**: RK2 substeps executed.

### Interaction Tips

- **Left-click / drag**: Injects a localized Gaussian vortex/current pulse (`ω += 4 g`, `A += 1.5 g`, width `0.35`) at the cursor.
- **Right-click / right-drag**: Injects the opposite-sign pulse (`buttons == 2`).
- **Mouse wheel**: Unused.

### Experiments

- Run **Orszag-Tang Vortex** and watch magnetic and kinetic energy exchange while total energy decays only through resistivity/viscosity.
- Increase `resistivity` on **Current Sheet**: magnetic islands form and merge faster.
- On **Kelvin-Helmholtz**, compare `alfven_speed = 0.1` (weak field, hydrodynamic-like roll-up) with `3.0` (suppressed instability).
- Switch `view_mode` between `current`, `vorticity`, and `bmag` to compare the structures of `j`, `ω`, and `|B|`.

---

## 34. Fourier Optics & Diffraction (`fourier_optics`)

- **Category**: Optics
- **Render mode**: Field (`64 x 64` FFT grid resampled to viewport; log-scaled intensity `|E|²` with `log_gain`; copper colormap)

### Governing Equations

```text
2D scalar diffraction from an aperture transmission A(x, y) under plane-wave illumination:
  Fraunhofer (far field): E(fx, fy) = F{ A(x, y) }
  Fresnel (near field):   E(x, y, z) = F^{-1}{ F{A} * exp(-i pi lambda z (fx^2 + fy^2)) }
  Intensity: I = |E|^2,  displayed as ln(1 + log_gain * I) / ln(1 + log_gain * max I)

Aperture definitions (w = max(32 * slit_width, 0.8), d = max(32 * slit_separation, 1.5)):
  single_slit:  |dx| <= w/2 and |dy| <= 16
  double_slit:  ||dx| - d/2| <= w * 0.35 and |dy| <= 16
  circular:     dx^2 + dy^2 <= (1.2 w)^2
  hexagonal:    ax <= 0.866 r, ay <= r, 0.5 ax + 0.866 ay <= 0.866 r, r = 1.2 w
  grating:      pitch = max(1.6 w, 3.0), |dx - round(dx/pitch) pitch| <= 0.25 w, |k| <= 4
```

### Numerical Method

- **Grid & FFT**: Fixed `64 x 64` grid; aperture masks are built analytically around `(31.5 + cx * 32, 31.5 + cy * 32)` and transformed with `crate::math::fft::fft2d`.
- **Propagation**: `fraunhofer` uses the direct far-field FFT; `fresnel` multiplies the spectrum by `exp(-i pi (wavelength * propagate_z * 32) (fx^2 + fy^2))` with `fx = (kx - 32)/64` before the inverse FFT. Intensity is shifted to center and mapped through log compression.
- **Stepping & caching**: `recompute()` runs on construction, reset, and when `dirty` is set; `step()` increments `steps` and marks dirty when `time_scale > 0`.
- **Diagnostics**: Center-row (`y = 32`) peak intensity, half-maximum central width, first minimum offset, fringe peak count above `0.1 * peak`, and total integrated intensity.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `wavelength` | Wavelength | 0.2..4.0 (step 0.05) | 1.5 | um |
| `slit_width` | Slit Width | 0.05..0.8 (step 0.01) | 0.25 | — |
| `slit_separation` | Slit Separation | 0.05..0.9 (step 0.01) | 0.45 | — |
| `propagate_z` | Propagation z | 0.0..100.0 (step 1.0) | 30.0 | — |
| `mode` | Mode | fraunhofer, fresnel | fraunhofer | — |
| `aperture` | Aperture | single_slit, double_slit, circular, hexagonal, grating | single_slit | — |
| `log_gain` | Log Gain | 0.1..20.0 (step 0.1) | 4.0 | — |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 42 | — |

### Presets

- **Single Slit** (`single_slit`): `aperture = single_slit, mode = fraunhofer, slit_width = 0.25`; rectangular slit producing a central maximum with symmetric side minima.
- **Double Slit** (`double_slit`): `aperture = double_slit, mode = fresnel, slit_width = 0.25, slit_separation = 0.45, wavelength = 1.5, propagate_z = 30.0`; Young interference fringes modulated by the single-slit envelope.
- **Airy Disk** (`airy_disk`): `aperture = circular, mode = fraunhofer, slit_width = 0.3`; circular aperture producing the Airy pattern with first zero at `1.22 lambda / D`.
- **Hexagonal Aperture** (`hex_aperture`): `aperture = hexagonal, mode = fraunhofer, slit_width = 0.3`; sixfold aperture producing hexagonal diffraction spikes.
- **Diffraction Grating** (`grating`): `aperture = grating, mode = fraunhofer, slit_width = 0.35`; periodic slit array producing sharp grating orders.

### Metrics

- **Peak Intensity**: Maximum intensity on the center row (primary metric).
- **Central Width**: Width in pixels of the center-row region with `I >= 0.5 * peak`.
- **First Minimum**: Pixel offset from center to the first center-row local minimum.
- **Fringe Count**: Number of center-row local maxima with `I > 0.1 * peak`.
- **Energy**: Total integrated intensity `sum(I)` over the `64 x 64` grid.
- **Steps**: Frame steps executed.

### Interaction Tips

- **Left-click / drag**: Shifts the aperture center `(cx, cy)` in normalized coordinates (`[-0.7, 0.7]`), recomputing the diffraction pattern.
- **Mouse wheel**: Unused.

### Experiments

- On **Double Slit**, vary `wavelength` or `slit_separation` and verify fringe spacing scales as `lambda z / d`.
- Compare **Single Slit** with **Double Slit**: the double-slit fringes sit inside the single-slit diffraction envelope.
- On **Airy Disk**, vary aperture diameter (via `slit_width`) and check that the first zero moves as `1.22 lambda / D`.
- Switch `Fresnel` mode and sweep `propagate_z` to watch the near-field pattern transition into the far-field Fraunhofer pattern.

---

## 35. Lennard-Jones Molecular Dynamics (`molecular_dynamics`)

- **Category**: Statistical
- **Render mode**: DrawList (periodic box mapped to canvas, speed-colored particles in copper/cyan, optional neighbor lines, radial distribution function `g(r)` inset, box border)

### Governing Equations

```text
2D Lennard-Jones pair potential (cutoff r_c = 2.5 sigma):
  V(r) = 4 eps [ (sigma/r)^12 - (sigma/r)^6 ]
  F(r) = 24 eps [ 2 (sigma/r)^12 - (sigma/r)^6 ] / r^2 * (r_i - r_j)

2D kinetic temperature (k_B = 1):
  T = (1 / (2 N)) sum_i m |v_i|^2

Radial distribution function:
  g(r) = (V / N^2) * sum_{i != j} delta(r - r_ij) / (2 pi r dr)
```

### Numerical Method

- **Integrator**: Velocity Verlet integration of `N` particles (default 140) in a 2D periodic box mapped to the viewport.
- **Pair forces**: Pairwise Lennard-Jones interactions with cutoff `2.5 sigma` and force clamping/softening to prevent singular blow-up at close approach.
- **Thermostat**: Berendsen/Langevin thermostat relaxes kinetic temperature toward the target `temperature` with coupling strength `thermostat`.
- **Diagnostics**: Radial distribution function `g(r)` histogrammed on a radial grid and plotted as a DrawList inset when `show_gr` is enabled; particles colored by speed.

### Controls

| Key | Label | Role |
|---|---|---|
| `particle_count` | Particles | Number of simulated particles (default 140) |
| `temperature` | Temperature | Target temperature for the thermostat |
| `density` | Density | Particle number density in the periodic box |
| `thermostat` | Thermostat | Berendsen/Langevin thermostat coupling strength |
| `cutoff` | Cutoff | Pair interaction cutoff (in sigma, default 2.5) |
| `dt` | Time Step | Velocity Verlet time step |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `show_gr` | Show g(r) | Toggles the radial distribution function inset |
| `seed` | Seed | Seed for initial particle positions and velocities |

### Presets

- **Gas** (`gas`): Low-density disordered gas at elevated temperature; ballistic motion with rare collisions.
- **Liquid** (`liquid`): Dense fluid state with short-range order and diffusive motion; `g(r)` shows a first coordination peak without long-range order.
- **Crystal** (`crystal`): Ordered 2D lattice near equilibrium spacing; remains ordered under low temperature.
- **Coexistence** (`coexistence`): Dense liquid droplet in equilibrium with surrounding vapor in the periodic box.
- **Cluster Collapse** (`cluster_collapse`): Dispersed particles with attractive interactions collapsing cohesively into a dense cluster.

### Metrics

- **Temperature**: Instantaneous kinetic temperature `T`.
- **Potential Energy**: Total Lennard-Jones pair potential energy `U`.
- **Kinetic Energy**: Total kinetic energy `K = 0.5 sum |v_i|^2`.
- **Total Energy**: `E = K + U`.
- **Pressure**: Virial pressure estimate `P` in the periodic box.
- **Steps**: Velocity Verlet steps executed.

### Interaction Tips

- **Left-click / drag**: Drags the nearest particle and/or imparts a velocity kick near the cursor.
- **Mouse wheel**: Unused.

### Experiments

- Run **Crystal** at low `temperature` and verify the lattice remains ordered while `g(r)` displays sharp coordination peaks.
- Heat **Liquid** toward high `temperature` and watch the first peak of `g(r)` broaden and `Pressure` rise.
- Compare **Gas** and **Liquid** `g(r)` curves: liquid has a prominent first peak while gas approaches `g(r) -> 1`.
- In **Cluster Collapse**, toggle `thermostat` and observe cohesive binding versus thermal evaporation.

---

## 36. 1D Electrostatic Plasma PIC (`plasma_pic`)

- **Category**: Plasma
- **Render mode**: DrawList (phase-space scatter `(x, v)` colored by velocity, `E(x)` field curve strip at bottom, axes)

### Governing Equations

```text
1D periodic electrostatic particle-in-cell (q/m = 1, 64-cell grid):
  dx_i/dt = v_i,   dv_i/dt = E(x_i)
  rho_j = (1 / dx) sum_i q * W(x_i - x_j)     (CIC linear deposition)
  E_j = cumulative sum of rho (periodic, zero mean)

Diagnostics:
  Field energy:     U_E = 0.5 * mean(E^2)
  Kinetic energy:   K = 0.5 * sum_i v_i^2
  Total energy:     E_tot = U_E + K
  Momentum:         P = sum_i v_i
```

### Numerical Method

- **Particles & grid**: `200..400` particles on a `64`-cell periodic grid.
- **Field solve**: Cloud-in-cell (CIC) linear charge deposition onto grid density `rho`, followed by a periodic Poisson solve via cumulative sum enforcing zero-mean electric field `E`.
- **Integrator**: Leapfrog / velocity Verlet particle push with `q/m = 1`.
- **Presets**: Landau damping, two-stream instability, plasma oscillation, bump-on-tail, and ion sheath initial distributions.

### Controls

| Key | Label | Role |
|---|---|---|
| `particle_count` | Particles | Number of simulation particles (`200..400` on 64-cell grid) |
| `temperature` | Temperature | Initial velocity spread / thermal speed |
| `drift` | Drift | Mean bulk drift velocity |
| `beam_fraction` | Beam Fraction | Fraction of particles in a secondary counter-streaming/beam population |
| `dt` | Time Step | Leapfrog time step |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `seed` | Seed | Seed for initial particle loading |

### Presets

- **Landau Damping** (`landau_damping`): Small-amplitude sinusoidal density perturbation in a Maxwellian plasma; field energy decays exponentially via phase mixing.
- **Two-Stream Instability** (`two_stream`): Two counter-streaming beams (`beam_fraction` split) that destabilize and grow electrostatic field energy.
- **Plasma Oscillation** (`plasma_oscillation`): Uniform density displaced slightly from neutrality, oscillating at the plasma frequency `omega_p`.
- **Bump-on-Tail** (`bump_on_tail`): Maxwellian core plus a high-velocity tail beam, driving wave growth near resonance.
- **Ion Sheath** (`ion_sheath`): Charge-separated sheath region with strong localized electric field.

### Metrics

- **Field Energy**: `0.5 * mean(E^2)` (electrostatic energy).
- **Kinetic Energy**: `0.5 * sum_i v_i^2`.
- **Total Energy**: `Field Energy + Kinetic Energy`.
- **Momentum**: Total particle momentum `sum_i v_i`.
- **Field Peak**: Maximum `|E|` on the grid.
- **Steps**: Leapfrog steps executed.

### Interaction Tips

- **Left-click / drag**: Injects a localized velocity kick/pulse at the cursor's `x` position.
- **Mouse wheel**: Unused.

### Experiments

- Run **Plasma Oscillation** and verify the field energy oscillates at `omega_p` while total energy stays nearly conserved.
- Run **Landau Damping** and observe `Field Energy` decay exponentially before numerical noise floors.
- Compare **Landau Damping** with **Two-Stream Instability**: in two-stream, `Field Energy` grows until nonlinear saturation.
- In **Bump-on-Tail**, vary `beam_fraction` and `drift` to track the onset of the resonant instability.

---

## 37. Quasicrystal & Diffraction (`quasicrystal`)

- **Category**: Patterns
- **Render mode**: Field (`64 x 64` or `96 x 96` grid resampled to viewport; copper colormap; real-space pattern or log-scaled FFT diffraction intensity)

### Governing Equations

```text
Quasiperiodic n-fold plane-wave superposition:
  psi(x, y) = sum_{k=0}^{n-1} A_k cos( k_i . r + phase_k )
  k_i = wave_number * (cos(2 pi k / n + theta), sin(2 pi k / n + theta))
  A_k = 1 + amplitude_mod * cos(2 pi m k / n + phason)

FFT diffraction pattern:
  I(q) = |FFT2D(psi)(q)|^2,  displayed as log(1 + gain * I)
```

### Numerical Method

- **Grid & superposition**: Evaluated on a `64 x 64` or `96 x 96` grid as a sum of `n`-fold plane waves (`n = 5, 7, 8, 10, 12`) with wavevectors spaced by `2 pi / n` and optional amplitude modulation / phason shift.
- **Diffraction**: In `diffraction` mode, `crate::math::fft::fft2d` computes the 2D Fourier transform and displays log-scaled intensity, revealing sharp Bragg-like peaks with `n`-fold rotational symmetry.
- **Pointer**: Shifts the pattern center / phase.

### Controls

| Key | Label | Role |
|---|---|---|
| `fold` | Fold | Rotational symmetry order `n` (`5, 7, 8, 10, 12`) |
| `wave_number` | Wave Number | Magnitude of primary wavevector `|k|` |
| `amplitude_mod` | Amplitude Mod | Amplitude modulation depth across plane waves |
| `phason` | Phason | Phason phase shift controlling local tile flips / pattern translation |
| `mode` | Mode | `real` (real-space pattern) or `diffraction` (FFT intensity) |
| `resolution` | Resolution | Grid resolution (`64` or `96`) |
| `time_scale` | Time Scale | Animation speed multiplier |
| `seed` | Seed | Seed for initial phase offsets |

### Presets

- **Five-Fold** (`five_fold`): `n = 5` Penrose-like quasiperiodic pattern with five-fold rotational symmetry and no translational periodicity.
- **Seven-Fold** (`seven_fold`): `n = 7` heptagonal quasicrystal pattern.
- **Eight-Fold** (`eight_fold`): `n = 8` octagonal (Ammann-Beenker-like) pattern.
- **Ten-Fold** (`ten_fold`): `n = 10` decagonal quasicrystal pattern.
- **Diffraction** (`diffraction`): Switches to `diffraction` mode showing sharp `n`-fold FFT peaks.

### Metrics

- **Rotational Order**: `n`-fold rotational symmetry order metric.
- **Peak Count**: Number of sharp Bragg-like peaks detected in diffraction (or local maxima).
- **Contrast**: Normalized intensity/amplitude dynamic range.
- **Entropy**: Shannon entropy of the normalized field intensity.
- **Steps**: Frame steps executed.

### Interaction Tips

- **Left-click / drag**: Shifts the pattern center / phase (`phason`) at the cursor.
- **Mouse wheel**: Unused.

### Experiments

- Toggle between `real` and `diffraction` modes on **Five-Fold**: sharp symmetric spots confirm long-range quasiperiodic order without periodicity.
- Vary `phason` and observe local tile rearrangements while diffraction peak positions remain locked to `n`-fold symmetry.
- Compare `fold = 5`, `7`, `8`, and `10` in diffraction mode: count the symmetric peak ring.
- Increase `amplitude_mod` to see how amplitude modulation modifies peak intensities and contrast.

---

## 38. Joukowski Airfoil Flow (`airfoil`)

- **Category**: Fluid
- **Render mode**: Field (2D potential flow grid resampled to viewport; modes `pressure` (`C_p`), `speed` (`|V|/U`), `streamfunction` (`psi`); airfoil interior masked dark; copper colormap)

### Governing Equations

```text
Conformal Joukowski map from circle plane zeta to physical plane z:
  z = zeta + a^2 / zeta,   circle center zeta_0 = (x_0, y_0) (camber/thickness)
  Inverse map: zeta = 0.5 (z + sqrt(z^2 - 4 a^2))

Complex potential around circle with uniform flow U at angle of attack alpha and Kutta circulation Gamma:
  w(zeta) = U (zeta e^{-i alpha} + a^2 e^{i alpha} / zeta)
            + (i Gamma / (2 pi)) ln(zeta - zeta_0)
  d w / d zeta = U (e^{-i alpha} - a^2 e^{i alpha} / zeta^2)
                 + i Gamma / (2 pi (zeta - zeta_0))
  Complex velocity: d w / d z = (d w / d zeta) / (1 - a^2 / zeta^2)

Kutta condition (finite velocity at trailing edge zeta = a):
  Gamma = 4 pi a U sin(alpha + beta)
Pressure coefficient:
  C_p = 1 - |V|^2 / U^2
Lift coefficient (Kutta-Joukowski):
  C_l = 2 Gamma / (U c)
```

### Numerical Method

- **Evaluation**: Analytic complex potential evaluated on a viewport-mapped 2D grid by mapping each physical point `z` back to the `zeta` plane; points inside the airfoil circle/curve are masked dark.
- **Views**: Selectable `pressure` (`C_p`), `speed` (`|V|/U`), and `streamfunction` (`psi`) fields.
- **Pointer**: Vertical drag adjusts `angle_of_attack` or shifts stagnation.
- **Accuracy**: Unit tests verify the Kutta condition gives positive lift for positive angle of attack with `Cl ~ 2 pi alpha` for a thin symmetric foil, zero lift at zero angle of attack, and finite non-uniform rendering.

### Controls

| Key | Label | Role |
|---|---|---|
| `angle_of_attack` | Angle of Attack | Incoming flow angle `alpha` in degrees |
| `camber` | Camber | Vertical offset `y_0` of the circle center controlling airfoil camber |
| `thickness` | Thickness | Horizontal offset / radius controlling airfoil thickness |
| `circulation_boost` | Circulation Boost | Multiplier/offset applied to Kutta circulation `Gamma` |
| `flow_speed` | Flow Speed | Free-stream velocity `U` |
| `view_mode` | View Mode | `pressure`, `speed`, or `streamfunction` |
| `resolution` | Resolution | Field grid resolution |
| `time_scale` | Time Scale | Animation/time multiplier |
| `seed` | Seed | Seed for initial perturbation/phase |

### Presets

- **Symmetric Airfoil** (`symmetric_airfoil`): Zero camber, modest thickness; `C_l = 0` at `alpha = 0` and `C_l ~ 2 pi alpha` for small angles.
- **Cambered Wing** (`cambered_wing`): Positive camber produces positive lift at zero angle of attack.
- **High AoA** (`high_aoa`): Large angle of attack with strong suction peak (`min C_p`) on the upper surface.
- **High Circulation** (`high_circulation`): Increased `circulation_boost` demonstrating strong lift and shifted stagnation points.
- **Flat Plate** (`flat_plate`): Thin zero-thickness limit showing classic thin-airfoil pressure distribution.

### Metrics

- **Lift Coefficient Cl**: Kutta-Joukowski lift coefficient `2 Gamma / (U c)` (primary metric).
- **Stagnation Angle**: Angular position of the front stagnation point on the circle.
- **Max Speed**: Peak velocity ratio `|V| / U` on the grid.
- **Min Cp**: Minimum pressure coefficient `C_p` (suction peak).
- **Steps**: Frame steps executed.

### Interaction Tips

- **Left-click / drag**: Vertically drags to adjust `angle_of_attack` (and shifts stagnation point).
- **Mouse wheel**: Unused.

### Experiments

- Run **Symmetric Airfoil** at `alpha = 0` and verify `Cl ≈ 0` and symmetric pressure contours; increase `alpha` and confirm `Cl` rises linearly with slope `~ 2 pi`.
- Switch to **Cambered Wing** at `alpha = 0` and observe positive lift from camber alone.
- Raise `angle_of_attack` in **High AoA** and watch `Min Cp` drop sharply and `Max Speed` increase over the upper surface.
- Compare `pressure`, `speed`, and `streamfunction` views to connect the suction peak with streamfunction crowding over the upper surface.


---

## 39. 1D Euler Shock Tube (`shock_tube`)

- **Category**: Fluid
- **Render mode**: Field (1D finite-volume grid rendered as a scrolling space-time kymograph plus live density/pressure/velocity profile; copper colormap)

### Governing Equations

```text
1D compressible Euler equations (ideal gas, ratio of specific heats gamma):
  ∂ρ/∂t + ∂(ρ u)/∂x = 0
  ∂(ρ u)/∂t + ∂(ρ u² + p)/∂x = 0
  ∂E/∂t + ∂((E + p) u)/∂x = 0
  E = p / (gamma - 1) + 0.5 ρ u²,   p = (gamma - 1)(E - 0.5 ρ u²)

Wave speeds and Mach number:
  c_s = sqrt(gamma p / ρ),   λ_1 = u - c_s,  λ_2 = u,  λ_3 = u + c_s
  Mach = |u| / c_s

Riemann problem initial states (x < x_0 left, x > x_0 right):
  (ρ_L, u_L, p_L) and (ρ_R, u_R, p_R)
```

### Numerical Method

- **Discretization**: 1D finite-volume solver with Godunov-type numerical flux (HLL/Rusanov) and slope-limited MUSCL reconstruction; explicit SSP-RK2/RK3 time integration with CFL substepping `h <= CFL * dx / max(|u| + c_s)`.
- **Boundaries**: Transmissive/outflow ends; initial discontinuity placed at the domain midpoint.
- **Diagnostics**: Conserved integrals of mass, momentum, and energy over the 1D domain; shock/rarefaction wave speeds and peak Mach number; space-time kymograph history for the selected field.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Riemann scenario (`sod`, `lax`, `blast`, `strong_shock`, `rarefaction`) |
| `gamma` | Adiabatic Index γ | Ratio of specific heats for the ideal-gas equation of state |
| `resolution` | Grid Resolution | Number of 1D finite-volume cells |
| `cfl` | CFL Number | Courant–Friedrichs–Lewy substep factor |
| `dt` | Time Step | Frame time increment |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `view_mode` | View Mode | Displayed field (`density`, `velocity`, `pressure`, `temperature`, `kymograph`) |
| `seed` | Seed | Seed for any initial perturbation |
| `reset` | Reset | Reinitializes the Riemann problem |

### Presets

- **Sod Shock Tube** (`sod`): Classic left/right states `(ρ_L = 1, p_L = 1, u_L = 0)` and `(ρ_R = 0.125, p_R = 0.1, u_R = 0)`; left rarefaction fan, contact discontinuity, and right shock.
- **Lax Shock Tube** (`lax`): `(ρ_L = 0.445, u_L = 0.698, p_L = 3.528)` and `(ρ_R = 0.5, u_R = 0, p_R = 0.571)`; stronger contact and shock interaction.
- **Blast Wave** (`blast`): High-pressure central region (`p = 1000`) in ambient gas; two outward shocks and contact discontinuities.
- **Strong Shock** (`strong_shock`): Large pressure ratio (`p_L / p_R = 100`) producing a strong right-moving shock and rarefaction.
- **Rarefaction** (`rarefaction`): Opposite-pressure jump emphasizing a smooth expansion fan.

### Metrics

- **Mass / Momentum / Energy**: Conserved integral quantities over the 1D domain.
- **Max Mach**: Peak `|u| / c_s` across the domain.
- **Shock Speed**: Propagation speed of the leading strong-compression wave.
- **Pressure Ratio**: `max(p) / min(p)`.
- **Time / Steps**: Elapsed simulated time and substeps executed.

### Interaction Tips

- **Left-click / drag**: Injects a localized Gaussian pressure/density pulse at the cursor's `x` position.
- **Mouse wheel**: Unused.

### Experiments

- Compare the Sod solution against the analytic rarefaction/contact/shock positions and verify conservation of Mass, Momentum, and Energy.
- Increase `resolution` and observe sharper shock and contact transitions.
- Run **Blast Wave** and watch two shocks propagate to the boundaries.
- Sweep `gamma` and observe how wave speeds and post-shock densities change.

---

## 40. 2D Heat Conduction (`heat_flow`)

- **Category**: Fluid
- **Render mode**: Field (2D grid resampled to viewport; temperature `T` or heat flux `|∇T|`; copper colormap)

### Governing Equations

```text
2D heat (diffusion) equation:
  ∂T/∂t = α ∇²T + Q(x, y)
  q = -k ∇T   (Fourier heat flux)
  ∇²T ≈ T_{i-1,j} + T_{i+1,j} + T_{i,j-1} + T_{i,j+1} - 4 T_{i,j}

Steady-state Poisson limit (∂T/∂t = 0):
  ∇²T = -Q / α
```

### Numerical Method

- **Discretization**: Explicit finite-difference (or RK2) time stepping on a 2D grid with the 5-point Laplacian; stability requires `α dt / dx² <= 1/4` in 2D, enforced by substepping.
- **Boundaries**: Fixed-temperature Dirichlet plates, zero-flux insulated Neumann walls, or periodic boundaries.
- **Sources**: Gaussian hot spots, heated rods, or ring sources; pointer paints heat or cold into the temperature field.
- **Diagnostics**: Peak, mean, and minimum temperature; total thermal energy `sum T dx dy`; mean/peak heat flux `|∇T|`; gradient energy `0.5 sum |∇T|²`.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`hot_spot`, `hot_plate`, `insulated`, `ring`, `two_sources`) |
| `diffusivity` | Diffusivity α | Thermal diffusion coefficient |
| `dt` | Time Step | Explicit diffusion time step (CFL-limited) |
| `boundary` | Boundaries | `dirichlet`, `neumann`, or `periodic` |
| `source_strength` | Source Strength | Heat source/sink amplitude |
| `view_mode` | View Mode | `temperature` or `flux` (gradient magnitude) |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `seed` | Seed | Seed for initial noise/source placement |
| `reset` | Reset | Resets the temperature field |

### Presets

- **Hot Spot** (`hot_spot`): Gaussian hot spot at the center of a cold insulated domain; radially symmetric diffusion.
- **Hot Plate** (`hot_plate`): Left boundary held hot, right boundary cold (Dirichlet); a linear steady temperature gradient emerges.
- **Insulated Bar** (`insulated`): Zero-flux boundaries and an off-center hot region; temperature homogenizes to the uniform mean.
- **Ring Source** (`ring`): Annular heat source diffusing inward and outward.
- **Two Sources** (`two_sources`): Two hot spots (or hot and cold spots) whose diffusion fronts merge.

### Metrics

- **Max / Mean Temp**: Peak and spatial-average temperature.
- **Total Heat**: Integral `sum T dx dy` (conserved under insulated boundaries with no source).
- **Heat Flux**: Mean or maximum `|∇T|`.
- **Gradient Energy**: `0.5 sum |∇T|²` (decays monotonically in isolated diffusion).
- **Steps**: Substeps executed.

### Interaction Tips

- **Left-click / drag**: Paints heat (`+`) or cold (`-`) into the temperature field.
- **Mouse wheel**: Adjusts brush radius or source strength.

### Experiments

- Verify `Total Heat` is conserved in **Insulated Bar** with no source.
- Compare hot-spot spreading at low vs high `diffusivity`; the variance grows linearly in time.
- In **Hot Plate**, wait for steady state and check the linear temperature profile between plates.
- Increase `dt` past the 2D CFL limit and observe checkerboard instability.

---

## 41. Stochastic Resonance (`stochastic_resonance`)

- **Category**: Statistical
- **Render mode**: DrawList (double-well potential curve, particle/bob trajectories in the wells, and a time-series or SNR inset)

### Governing Equations

```text
Overdamped Langevin equation in a symmetric double-well potential:
  dx/dt = -dV/dx + A sin(2π f t) + sqrt(2 D) ξ(t),   ⟨ξ(t) ξ(t')⟩ = δ(t - t')
  V(x) = -a x² / 2 + b x⁴ / 4
  barrier height ΔV = a² / (4 b),   minima x_± = ±sqrt(a / b)

Kramers escape rate:
  r_K = (ω_0 ω_b / (2π γ)) exp(-ΔV / D),   ω_0 = sqrt(a),  ω_b = sqrt(2 a)

Signal-to-noise ratio (weak-signal approximation):
  SNR ≈ (π A² / (4 D²)) exp(ΔV / D)  (peaks at moderate noise D ≈ ΔV / 2)
```

### Numerical Method

- **Integrator**: Explicit Euler-Maruyama with Gaussian white noise `sqrt(2 D dt) N(0, 1)` from the seeded RNG; optional damped second-order Langevin form `m x'' = -γ x' - V'(x) + A sin(ω t) + noise`.
- **Ensemble**: Tracks one or more particles in the double well with fading trails and drive phase `phase += 2π f dt`.
- **Spectral measurement**: Windowed FFT or lock-in correlation at the drive frequency `f` to estimate output PSD peak, SNR, and spectral amplification; switch events counted whenever `x` crosses the central barrier.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`subthreshold`, `optimal`, `high_noise`, `strong_drive`, `weak_signal`) |
| `noise` | Noise D | Noise intensity (diffusion coefficient) |
| `drive_amp` | Drive Amplitude A | Periodic forcing amplitude |
| `drive_freq` | Drive Frequency f | Forcing frequency |
| `barrier` | Barrier Depth | Double-well potential depth/curvature (`a`, `b`) |
| `damping` | Damping γ | Friction coefficient |
| `dt` | Time Step | Integrator time step |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `seed` | Seed | Noise stream seed |
| `reset` | Reset | Resets the ensemble and SNR history |

### Presets

- **Sub-threshold** (`subthreshold`): Low noise (`D << ΔV`); the particle stays trapped in one well despite the drive, giving low SNR.
- **Optimal Noise** (`optimal`): Moderate noise (`D ≈ ΔV / 2`); switches synchronize with the periodic drive and SNR peaks.
- **High Noise** (`high_noise`): Large `D`; random switching dominates and SNR drops.
- **Strong Drive** (`strong_drive`): Large `A` drives coherent well-to-well transitions even at low noise.
- **Weak Signal** (`weak_signal`): Small `A` requiring noise to amplify the periodic response.

### Metrics

- **SNR**: Signal-to-noise ratio at the drive frequency (primary metric; peaks at optimal noise).
- **Spectral Amplification**: Output signal power at `f` divided by input drive power.
- **Switch Rate**: Number of inter-well transitions per unit time.
- **Mean Residence Time**: Average dwell time in each well (compare with Kramers prediction `1 / r_K`).
- **Position / Phase**: Current state `x` and drive phase.
- **Steps**: Integrator steps executed.

### Interaction Tips

- **Left-click / drag**: Injects a position/velocity kick or places particles in a chosen well.
- **Mouse wheel**: Adjusts noise intensity `D`.

### Experiments

- Sweep `noise` from low to high and watch `SNR` rise to a maximum near `D ≈ ΔV/2` then fall: the stochastic resonance peak.
- Compare the observed `Switch Rate` with the Kramers rate `r_K`.
- Increase `drive_amp` until transitions occur synchronously even at low noise.
- Change `drive_freq` and observe how the optimal noise level shifts.

---

## 42. Gravitational Waves Chirp (`grav_wave`)

- **Category**: Gravity
- **Render mode**: DrawList (inspiraling binary orbit with trails, projected strain waveform `h(t)` and frequency chirp track)

### Governing Equations

```text
Quadrupole inspiral of a compact binary (masses m1, m2, total M = m1 + m2):
  Chirp mass: M_c = (m1 m2)^(3/5) / (m1 + m2)^(1/5)
  Kepler:     ω_orb² = G M / a³,   f_GW = 2 f_orb = ω_orb / π
  Frequency chirp (Newtonian quadrupole):
    df_GW/dt = (96/5) π^(8/3) (G M_c / c³)^(5/3) f_GW^(11/3)
  Time to coalescence:
    t_c = (5/256) (G M_c / c³)^(-5/3) (π f_GW)^(-8/3)
  Plus-polarization strain (luminosity distance D):
    h_+(t) = (4 / D) (G M_c / c²) (π f_GW / c)^(2/3) cos(Φ(t))
    Φ(t) = ∫ 2π f_GW(t) dt
  Quadrupole luminosity:
    P = (32/5) G/c⁵ (μ a² ω_orb³)²,   μ = m1 m2 / M
```

### Numerical Method

- **Evolution**: ODE integration (RK4) of the orbital frequency/separation and phase via the quadrupole chirp equations up to the innermost stable circular orbit (`f_ISCO = c³ / (6^(3/2) π G M)`), followed by an exponentially damped ringdown envelope.
- **Units & scaling**: Solar-mass / geometric scaling (`G = c = 1` or rescaled) keeps frequencies, phase, and strain numerically stable across binary classes.
- **Rendering**: Binary components orbit the center of mass with fading trails; the strain waveform strip displays the growing amplitude and frequency chirp; ringdown appears after merger.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Binary scenario (`gw150914`, `bns`, `smbh`, `emri`, `high_freq`) |
| `mass1` | Primary Mass m₁ | Primary mass in solar masses |
| `mass2` | Secondary Mass m₂ | Secondary mass in solar masses |
| `distance` | Luminosity Distance | Distance controlling strain amplitude `h ∝ 1 / D` |
| `dt` | Time Step | ODE integration step |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `trail_length` | Trail Length | Orbit/waveform trail history length |
| `inclination` | Inclination | Viewing angle affecting polarization amplitude |
| `waveform` | Model | Waveform approximation (`newtonian`, `quadrupole`, `post_newtonian`) |
| `show_waveform` | Show Waveform | Toggles the strain waveform inset |
| `seed` | Seed | Seed for initial phase/perturbation |
| `reset` | Reset | Restarts the inspiral |

### Presets

- **GW150914-like BBH** (`gw150914`): `m1 ≈ 36 M☉`, `m2 ≈ 29 M☉`; short chirp rising to merger peak in ~0.2 s.
- **Binary Neutron Star** (`bns`): `m1 = m2 ≈ 1.4 M☉`; longer, higher-frequency chirp.
- **Supermassive Binary** (`smbh`): `m1 ≈ m2 ≈ 10^6 M☉`; low-frequency, long-duration LISA-band chirp.
- **Extreme Mass Ratio** (`emri`): `m1 >> m2`; slow inspiral with a persistent small companion.
- **High-Frequency Inspiral** (`high_freq`): Compact tight binary near merger for rapid cycles.

### Metrics

- **Chirp Mass**: `M_c` in solar masses (primary diagnostic).
- **GW Frequency**: Current `f_GW`.
- **Strain Amplitude**: Current `h` (scaled).
- **Phase / Cycles**: Accumulated GW phase `Φ` or number of cycles.
- **Time to Merger**: Remaining `t_c` until coalescence.
- **Orbital Separation**: Current binary separation `a`.
- **Steps**: ODE steps executed.

### Interaction Tips

- **Left-click / drag**: Adjusts the viewing angle or orbital separation/phase.
- **Mouse wheel**: Zooms the orbit/waveform display.

### Experiments

- Compare **GW150914-like BBH** vs **Binary Neutron Star**: how do chirp mass and mass ratio change chirp duration and peak frequency?
- Watch `GW Frequency` and `Strain Amplitude` grow as separation shrinks: verify `f_GW ∝ a^(-3/2)` and `df/dt ∝ f^(11/3)`.
- Change `distance` and observe `Strain Amplitude` scale as `1 / D` while frequency evolution is unchanged.
- Observe that the **Supermassive Binary** chirps much more slowly, scaling with chirp mass `M_c`.


---

## 43. Cahn-Hilliard Phase Separation (`cahn_hilliard`)

- **Category**: Patterns
- **Render mode**: Field (2D grid resampled to viewport; copper colormap; composition `c` or chemical potential `mu` views)

### Governing Equations

```text
Cahn-Hilliard equation for conserved composition c in a binary mixture:
  ∂c/∂t = ∇ · (M ∇μ)
  μ = δF/δc = -ε² ∇²c + c³ - c   (double-well free energy f(c) = 1/4 (c² - 1)²)
  F[c] = ∫ [ (ε²/2) |∇c|² + 1/4 (c² - 1)² ] dA

Spinodal instability threshold (linear stability):
  |k|² < 1 / ε²   grows at rate σ(k) = M k² (1 - ε² k²)
  Fastest-growing wavelength: k_max = 1 / (sqrt(2) ε)
```

### Numerical Method

- **Discretization**: Semi-implicit Fourier spectral / finite-difference solver on a periodic 2D grid with the 5-point (or spectral) Laplacian; linear stiff biharmonic term `-M ε² ∇⁴ c` treated implicitly, nonlinear `∇²(c³ - c)` treated explicitly.
- **Initialization**: Small-amplitude random composition noise around `c = 0` (seeded) or structured droplet/bicontinuous seeds; conserved mean composition `<c>`.
- **Stability & accuracy**: Conservative form preserves total mass `∫ c dA` to floating-point precision; explicit nonlinear update constrained by `M dt / dx²` substepping. Interface width is governed by gradient penalty `ε`.
- **Diagnostics**: Domain morphology (bicontinuous vs droplets), total interfacial free energy, phase fraction, and characteristic domain scale `L(t) ~ t^(1/3)` (Lifshitz-Slyozov-Wagner coarsening).

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`spinodal`, `droplet`, `bicontinuous`, `coarsening`, `stripes`) |
| `mobility` | Mobility M | Cahn-Hilliard mobility coefficient controlling coarsening rate |
| `epsilon` | Interface Width ε | Gradient-energy parameter setting interfacial thickness |
| `mean_composition` | Mean Composition c₀ | Average conserved composition `<c>` |
| `noise` | Noise Amplitude | Initial random perturbation amplitude around `c₀` |
| `dt` | Time Step | Time increment (substepped for stability) |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `view_mode` | View Mode | `composition` (`c`) or `potential` (`μ`) |
| `seed` | Seed | Seed for initial noise field |
| `reset` | Reset | Reinitializes the composition field |

### Presets

- **Spinodal Decomposition** (`spinodal`): Uniform near-zero mean with noise; spontaneous spinodal decomposition into interconnected domains.
- **Droplet Growth** (`droplet`): Localized circular droplet of minority phase in a majority background; droplet growth/coarsening via Ostwald ripening.
- **Bicontinuous Network** (`bicontinuous`): Symmetric 50/50 mixture forming a labyrinthine bicontinuous morphology.
- **Coarsening** (`coarsening`): Late-stage domain growth demonstrating the `t^(1/3)` characteristic length scaling.
- **Lamellar Stripes** (`stripes`): 1D periodic composition modulation aligned along one axis forming alternating stripes.

### Metrics

- **Free Energy**: Total Ginzburg-Landau free energy `F` (monotonically decreases without external forcing).
- **Interface Length**: Gradient energy / total interface perimeter proxy.
- **Domain Scale**: Characteristic domain size / inverse first moment of structure factor.
- **Mean Composition**: Conserved spatial mean `<c>`.
- **Phase Fraction**: Fraction of domain with `c > 0`.
- **Steps**: Time steps executed.

### Interaction Tips

- **Left-click / drag**: Paints a localized composition perturbation (`+c` or `-c`) into the field, nucleating new domains.
- **Mouse wheel**: Adjusts brush radius.

### Experiments

- Run **Spinodal Decomposition** and watch `Free Energy` decrease while domains coarsen; check that `Mean Composition` stays constant.
- Increase `mobility` and observe faster domain coarsening (time rescaling).
- Compare small vs large `epsilon`: interface thickness and spinodal wavelength change accordingly.
- In **Droplet Growth**, seed multiple droplets of different sizes and observe Ostwald ripening (large droplets grow at the expense of small ones).

---

## 44. Sine-Gordon Solitons (`sine_gordon`)

- **Category**: Waves
- **Render mode**: Field (1D/2D field rendered as scrolling space-time kymograph plus live waveform profile; copper colormap)

### Governing Equations

```text
Damped, driven sine-Gordon equation:
  ∂²u/∂t² + γ ∂u/∂t = c² ∂²u/∂x² - sin(u) + S(x, t)

Traveling kink / antikink solution (light-cone coordinates):
  u(x, t) = 4 arctan( exp( ± (x - v t) / sqrt(1 - v²) ) )   (c = 1)
  Kink-antikink collision: elastic pair with topological charge Q = ±1

Breather (bound bound state):
  u(x, t) = 4 arctan( (η / ω) sin(ω t) / cosh(η x) ),   ω² + η² = 1

Pendulum chain interpretation:
  u_tt = c² u_xx - sin(u)   (continuum limit of coupled pendula)
```

### Numerical Method

- **Discretization**: Second-order explicit finite differences (or leapfrog/Verlet) on a 1D periodic/fixed chain with `c dt / dx <= 1` CFL substepping; optional split-step spectral / RK4 stepping for the nonlinear `-sin(u)` term.
- **Initialization**: Analytic kink/antikink profiles, breather profiles, or sinusoidal/fluxon lattice seeds.
- **Boundaries**: Periodic or absorbing sponge boundaries.
- **Diagnostics**: Topological charge `Q = (u(+∞) - u(-∞)) / (2π)`, total energy, field maximum, and kymograph history.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`kink_antikink`, `breather`, `pendulum_chain`, `fluxon_lattice`, `kink_collision`) |
| `wave_speed` | Wave Speed c | Characteristic sine-Gordon wave speed |
| `damping` | Damping γ | Velocity damping coefficient |
| `drive_amp` | Drive Amplitude | External sinusoidal drive amplitude |
| `drive_freq` | Drive Frequency | External drive frequency |
| `dt` | Time Step | Time increment (CFL-substepped) |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `view_mode` | View Mode | `kymograph`, `profile`, or `energy` |
| `seed` | Seed | Seed for initial perturbation/noise |
| `reset` | Reset | Reinitializes the field |

### Presets

- **Kink-Antikink** (`kink_antikink`): Approaching kink and antikink pair colliding and rebounding (or annihilating with radiation depending on relative velocity).
- **Breather** (`breather`): Localized oscillating bound state with internal oscillation frequency `ω`.
- **Pendulum Chain** (`pendulum_chain`): Coupled rotor chain showing nonlinear wave propagation and soliton formation.
- **Fluxon Lattice** (`fluxon_lattice`): Periodic array of kinks (Josephson fluxons) in a driven chain.
- **Kink Collision** (`kink_collision`): Two kinks with opposite/same topological charge undergoing elastic scattering.

### Metrics

- **Topological Charge**: Total winding / fluxon number `Q`.
- **Energy**: Total field energy `∫ [ 0.5 u_t² + 0.5 c² u_x² + (1 - cos u) ] dx`.
- **Peak |u|**: Maximum field amplitude.
- **Kink Speed**: Estimated soliton propagation velocity.
- **Field Momentum**: Canonical momentum `∫ u_t u_x dx`.
- **Steps**: Time steps executed.

### Interaction Tips

- **Left-click / drag**: Injects a localized pulse / phase kick at the cursor's `x` position.
- **Mouse wheel**: Unused.

### Experiments

- Run **Kink-Antikink** and observe elastic rebound: solitons pass through each other without dispersing, confirming integrability.
- Compare **Breather** with a free wave packet: the breather oscillates in place while radiating minimal energy.
- Increase `damping` and watch soliton velocity decay while topological charge `Q` remains conserved.
- In **Fluxon Lattice**, vary `drive_amp` and `drive_freq` to observe Shapiro-step-like locking.

---

## 45. Bloch Oscillations (`bloch`)

- **Category**: Quantum
- **Render mode**: DrawList (1D tight-binding lattice sites, wave packet probability distribution `|ψ_n|²`, Bloch band/velocity indicator, and trajectory trace)

### Governing Equations

```text
1D tight-binding Hamiltonian on a periodic lattice (N sites, spacing a, hopping J):
  i ħ dψ_n/dt = -J (ψ_{n+1} + ψ_{n-1}) + F a n ψ_n

Bloch band dispersion and group velocity (no force):
  E(k) = -2 J cos(k a)
  v_g(k) = (1/ħ) dE/dk = (2 J a / ħ) sin(k a)

Under constant force F:
  ħ dk/dt = F   =>   k(t) = k_0 + F t / ħ
  Bloch frequency:   ω_B = F a / ħ,   T_B = 2π ħ / (F a)
  Bloch oscillation amplitude: A_B = 2 J / (F a)
  Wannier-Stark ladder spacing: ΔE = F a
```

### Numerical Method

- **Evolution**: Time-dependent Schrödinger equation integrated with unitary split-step / Crank-Nicolson or RK4 on the tight-binding lattice; optional continuum effective-mass form for comparison.
- **Lattice & boundaries**: Finite `N`-site chain with periodic or open boundaries; optional weak harmonic/impurity disorder to demonstrate Landau-Zener tunneling between Wannier-Stark ladders.
- **Observables**: Site probabilities `|ψ_n|²`, mean position `<x>(t)`, mean velocity `d<x>/dt`, momentum-space population `|ψ(k)|²`, and band energy `<E>`.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`bloch_osc`, `wannier_stark`, `landau_zener`, `free_packet`, `band_scan`) |
| `force` | Force F | Constant force (lattice tilt) driving Bloch oscillations |
| `hopping` | Hopping J | Tight-binding hopping amplitude setting bandwidth `4J` |
| `sites` | Lattice Sites N | Number of lattice sites |
| `packet_width` | Packet Width | Initial Gaussian wave packet width in sites |
| `disorder` | Disorder W | Static on-site disorder strength |
| `dt` | Time Step | Integrator time step |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `view_mode` | View Mode | `position`, `momentum`, or `band` |
| `seed` | Seed | Seed for disorder realization |
| `reset` | Reset | Reinitializes the wave packet |

### Presets

- **Bloch Oscillation** (`bloch_osc`): Clean lattice with constant force `F`; wave packet oscillates in real space with period `T_B = 2π ħ / (F a)` and amplitude `A_B = 2J / (F a)`.
- **Wannier-Stark Ladder** (`wannier_stark`): Strong tilt localizes the wave packet across a few sites; discrete ladder spacing `ΔE = F a`.
- **Landau-Zener Tunneling** (`landau_zener`): Weak disorder or band coupling causes interband Zener tunneling and dephasing of Bloch oscillations.
- **Free Packet** (`free_packet`): `F = 0`; ballistic spread across the band at group velocity `v_g(k)`.
- **Band Scan** (`band_scan`): Launches wave packets across different quasimomenta `k` to trace the sinusoidal dispersion `E(k) = -2J cos(k a)`.

### Metrics

- **Bloch Period**: Theoretical `T_B = 2π ħ / (F a)` and measured oscillation period.
- **Bloch Frequency**: `ω_B = F a / ħ`.
- **Packet Position**: Mean position `<x>` in lattice sites.
- **Packet Width**: RMS spread of `|ψ_n|²`.
- **Mean Velocity**: Instantaneous `d<x>/dt` (oscillates sinusoidally).
- **Band Energy**: Expectation `<E>` and energy spread.
- **Steps**: Time steps executed.

### Interaction Tips

- **Left-click / drag**: Injects or shifts the initial wave packet position / quasimomentum.
- **Mouse wheel**: Adjusts the driving force `F`.

### Experiments

- Run **Bloch Oscillation** and verify `Packet Position` oscillates with period `T_B = 2π ħ / (F a)` and amplitude `A_B = 2J / (F a)`.
- Increase `force` and observe that both `ω_B` and `A_B` scale accordingly (`ω_B ∝ F`, `A_B ∝ 1/F`).
- Turn on `disorder` in **Landau-Zener Tunneling** and watch coherent Bloch oscillations damp out.
- In **Free Packet** (`F = 0`), compare packet spreading with `v_g = (2 J a / ħ) sin(k a)` near band center vs band edge where group velocity vanishes.

---

## 46. Nonlinear Ocean Waves (`ocean_wave`)

- **Category**: Fluid
- **Render mode**: Field (2D sea-surface elevation / slope field resampled to viewport; copper colormap; elevation, steepness, or breaking views)

### Governing Equations

```text
Directional ocean surface wave spectrum (JONSWAP):
  S(f) = α g² (2π)^(-4) f^(-5) exp[ -5/4 (f_p / f)^4 ] · γ^r
  r = exp[ -(f - f_p)² / (2 σ² f_p²) ]
  Significant wave height: H_s = 4 sqrt(m_0),  m_0 = ∫ S(f) df

Linear dispersion and phase speed:
  ω² = g k tanh(k h)   (finite depth h; deep water ω² = g k)

Weakly nonlinear Stokes wave (steepness ε = k a):
  η(x, t) = a cos(θ) + 0.5 k a² cos(2 θ) + O((k a)³)
  c = sqrt(g / k) (1 + 0.5 (k a)²)

Nonlinear wave steepness and breaking criterion:
  steepness = k a = a ω² / g,   breaking when H / L > ~1/7
```

### Numerical Method

- **Field representation**: 2D spectral / directional wave synthesis or nonlinear shallow-water / Boussinesq / KP-like evolution on a periodic grid; spectral amplitudes initialized from the JONSWAP directional spectrum with seeded phases.
- **Nonlinear evolution**: Weakly nonlinear wave-wave interaction / dispersive shock or breaking dissipation when local steepness exceeds threshold; wind forcing and whitecap dissipation terms.
- **Rendering**: Height field mapped to copper colormap; optional steepness `|∇η|` or breaking-foam overlay; wave profile strip.
- **Diagnostics**: Significant wave height `H_s`, peak period `T_p`, spectral peak frequency, mean steepness, breaking fraction.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`jongswrap_sea`, `rogue_wave`, `shallow_breaking`, `swell`, `storm`) |
| `wind_speed` | Wind Speed | Wind forcing controlling spectral peak and `H_s` |
| `steepness` | Steepness | Initial wave steepness `k a` |
| `nonlinearity` | Nonlinearity | Strength of nonlinear wave interactions |
| `damping` | Damping | Viscous / breaking dissipation coefficient |
| `depth` | Depth h | Water depth (shallow vs deep water dispersion) |
| `dt` | Time Step | Time increment (CFL-substepped) |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `view_mode` | View Mode | `elevation`, `steepness`, or `breaking` |
| `seed` | Seed | Seed for random spectral phases |
| `reset` | Reset | Regenerates the wave field |

### Presets

- **JONSWAP Sea** (`jongswrap_sea`): Realistic wind-driven directional sea state with `H_s` and peak frequency from JONSWAP.
- **Rogue Wave** (`rogue_wave`): Constructive wave-group focusing forming an extreme wave crest (`H > 2 H_s`).
- **Shallow-Water Breaking** (`shallow_breaking`): Waves shoaling into shallow water until crests steepen and break.
- **Long Swell** (`swell`): Narrow-band low-frequency swell with clean parallel wave crests.
- **Storm Sea** (`storm`): High wind speed and steepness producing short, chaotic, breaking waves.

### Metrics

- **Significant Wave Height Hs**: `4 sqrt(m_0)` (primary diagnostic).
- **Peak Frequency / Period**: Spectral peak `f_p` and `T_p = 1 / f_p`.
- **Mean Steepness**: Mean `k a` across the wave field.
- **Max Crest**: Peak surface elevation `max(η)`.
- **Breaking Fraction**: Fraction of surface exceeding the breaking steepness threshold.
- **Wave Energy**: Total surface wave energy density.
- **Steps**: Time steps executed.

### Interaction Tips

- **Left-click / drag**: Adds a localized wave crest / disturbance or wind gust at the cursor.
- **Mouse wheel**: Adjusts wind speed / wave amplitude.

### Experiments

- Run **JONSWAP Sea** and verify `Significant Wave Height` matches the spectral estimate `4 sqrt(m_0)`.
- In **Rogue Wave**, watch wave groups focus into a single extreme crest with `Max Crest > 2 Hs` before dispersing.
- Lower `depth` in **Shallow-Water Breaking** and observe shoaling, steepening, and wave breaking.
- Increase `steepness` or `nonlinearity` and observe Stokes harmonics and crest sharpening.

---

## 47. Darcy Flow in Porous Media (`porous_flow`)

- **Category**: Fluid
- **Render mode**: Field (2D heterogeneous porous-media grid resampled to viewport; copper colormap; pressure, Darcy velocity, permeability, or tracer concentration views)

### Governing Equations

```text
Darcy's law for single-phase incompressible flow through a porous medium:
  u = -(k / mu) (∇p - rho g)
  ∇ · u = 0   =>   ∇ · ( (k / mu) ∇p ) = 0   (incompressible steady continuity)

Heterogeneous permeability and Kozeny-Carman scaling:
  k(x, y) = k_0 (1 - phi)^3 / phi^2 * exp( sigma * f(x, y) )
  Re = rho |u| d / mu,   Pe = |u| L / D

Tracer transport (advection-diffusion):
  ∂C/∂t + u · ∇C = D ∇²C
```

### Numerical Method

- **Pressure solve**: 2D finite-volume/finite-difference discretization of `∇ · (k ∇p) = 0` on a periodic or no-flow/fixed-pressure domain, relaxed with successive over-relaxation (SOR) or solved in Fourier space for homogeneous media.
- **Flux & transport**: Cell-face Darcy flux `u = -(k / mu) ∇p` computed from cell-centered pressure gradients; tracer concentration `C` advected with semi-Lagrangian or upwind advection-diffusion stepping.
- **Heterogeneity**: Permeability `k(x, y)` is generated from seeded multi-octave value noise / layered strata / fracture corridors with controllable contrast `sigma`.
- **Diagnostics**: Total flow rate `Q = sum |u|`, mean permeability, pressure drop, tracer mass conservation, and channeling index.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`channeling`, `layered`, `fracture`, `seepage`, `injection`) |
| `permeability_contrast` | Permeability Contrast | Variance/ratio of heterogeneous permeability field |
| `porosity` | Porosity | Medium porosity controlling effective permeability and storage |
| `pressure_gradient` | Pressure Gradient | Applied macroscopic pressure drop driving Darcy flow |
| `viscosity` | Viscosity | Fluid dynamic viscosity `mu` |
| `diffusivity` | Tracer Diffusivity | Molecular diffusion coefficient `D` for tracer advection-diffusion |
| `view_mode` | View Mode | Displayed field (`pressure`, `velocity`, `permeability`, `tracer`) |
| `dt` | Time Step | Advection-diffusion time increment |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `seed` | Seed | Seed for heterogeneous permeability realization |
| `reset` | Reset | Regenerates permeability field and pressure solve |

### Presets

- **Channeling** (`channeling`): High-contrast heterogeneous permeability producing preferential fast flow paths and bypassed zones.
- **Layered Strata** (`layered`): Alternating high/low permeability horizontal layers demonstrating permeability layering and anisotropy.
- **Fracture Corridor** (`fracture`): Narrow high-permeability fracture network short-circuiting the domain.
- **Dam Seepage** (`seepage`): Fixed-pressure upstream/downstream boundaries with no-flow top and bottom driving Darcy seepage.
- **Well Injection** (`injection`): Central high-pressure injection well pushing a tracer front outward into heterogeneous media.

### Metrics

- **Flow Rate**: Total Darcy flux `Q` across the domain (primary diagnostic).
- **Pressure Drop**: Difference between maximum and minimum pressure.
- **Mean Permeability**: Spatial average of `k(x, y)`.
- **Tracer Mass**: Integral `sum C` (conserved with zero-flux boundaries).
- **Max Velocity**: Peak Darcy speed `|u|`.
- **Steps**: Time steps executed.

### Interaction Tips

- **Left-click / drag**: Paints high- or low-permeability cells (or injects tracer depending on preset) into the medium.
- **Mouse wheel**: Adjusts brush radius.

### Experiments

- Verify that `Flow Rate` scales linearly with `pressure_gradient` for a fixed permeability field (Darcy's law).
- Compare `channeling` vs `layered` presets: observe how spatial correlation of `k` controls breakthrough width and bypassed zones.
- Increase `permeability_contrast` and watch flow concentrate into narrow preferential paths.
- Trace the tracer front in `injection` and check that `Tracer Mass` stays conserved when `diffusivity = 0`.

---

## 48. Thermodynamic Heat Engine (`heat_engine`)

- **Category**: Thermodynamics
- **Render mode**: DrawList (piston-cylinder mechanism, `P-V` indicator diagram with shaded work area, heat-reservoir arrows, entropy/energy readouts)

### Governing Equations

```text
Ideal-gas state equation and first law:
  P V = n R T
  dU = dQ - dW,   dW = P dV,   dU = n C_v dT,   gamma = C_p / C_v

Reversible cycle relations:
  Isothermal:  P V = const,    Delta S = Q / T
  Isochoric:   V = const,      dQ = n C_v dT
  Isobaric:    P = const,      dQ = n C_p dT
  Adiabatic:   P V^gamma = const,   T V^(gamma - 1) = const

Efficiency:
  Carnot limit:  eta_C = 1 - T_C / T_H
  Thermal:       eta = W_net / Q_in = 1 - |Q_out| / Q_in
  Otto cycle:    eta_Otto = 1 - r^(1 - gamma)   (compression ratio r = V_max / V_min)
  Entropy:       Delta S_total = -Q_in / T_H + |Q_out| / T_C >= 0
```

### Numerical Method

- **State evolution**: Quasi-static piston-cylinder stroke integration through isothermal, isochoric, adiabatic, and isobaric legs, tracking `(P, V, T, S, Q_in, Q_out, W_net)` with finite-rate heat transfer `dQ/dt = h (T_res - T)` and optional friction/irreversibility.
- **Cycle animation**: Live piston position driven by volume `V(t)`; `P-V` indicator diagram traces the cycle loop and shades enclosed net work; energy-flow arrows show heat absorbed from `T_H`, work delivered, and heat rejected to `T_C`.
- **Diagnostics**: Instantaneous efficiency `eta = W_net / Q_in`, Carnot bound `eta_C`, net work per cycle, entropy production `Delta S_total`, and cycle phase label.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Cycle scenario (`carnot`, `otto`, `diesel`, `stirling`, `irreversible`) |
| `t_hot` | Hot Reservoir T_H | High-temperature reservoir temperature |
| `t_cold` | Cold Reservoir T_C | Low-temperature reservoir temperature |
| `compression_ratio` | Compression Ratio | Volume ratio `V_max / V_min` for Otto/Diesel cycles |
| `gamma` | Adiabatic Index γ | Ratio of specific heats `C_p / C_v` of the working gas |
| `load` | Mechanical Load | External load / piston resistance controlling work extraction |
| `irreversibility` | Irreversibility | Finite-time / friction loss controlling entropy generation |
| `time_scale` | Time Scale | Cycle animation speed multiplier |
| `reset` | Reset | Resets the engine to the start of the cycle |

### Presets

- **Carnot Cycle** (`carnot`): Two isothermal and two adiabatic strokes; achieves `eta = 1 - T_C / T_H` when reversible.
- **Otto Cycle** (`otto`): Two adiabatic and two isochoric strokes; efficiency `1 - r^(1 - gamma)`.
- **Diesel Cycle** (`diesel`): Constant-pressure heat addition with higher compression ratio and longer expansion stroke.
- **Stirling Cycle** (`stirling`): Two isothermal and two isochoric strokes with regenerator heat exchange.
- **Irreversible Engine** (`irreversible`): Finite-rate heat transfer and friction generating entropy and lowering efficiency below Carnot.

### Metrics

- **Thermal Efficiency**: `W_net / Q_in * 100%` (primary diagnostic).
- **Carnot Efficiency**: Theoretical upper bound `(1 - T_C / T_H) * 100%`.
- **Net Work**: Work per cycle `W_net = Q_in - |Q_out|`.
- **Heat In / Heat Out**: Absorbed and rejected heat per cycle.
- **Entropy Production**: `Delta S_total` per cycle (`0` for reversible cycle, `> 0` for irreversible).
- **Cycle Phase**: Current stroke label (`isothermal`, `adiabatic`, `isochoric`, `isobaric`).
- **Steps**: Integration steps executed.

### Interaction Tips

- **Left-click / drag**: Adjusts piston load or drags the `T_H` / `T_C` reservoir sliders on the diagram.
- **Mouse wheel**: Adjusts `time_scale` (cycle speed).

### Experiments

- Run **Carnot Cycle** and verify `Thermal Efficiency` equals `1 - T_C / T_H` to within numerical error.
- Lower `t_cold` or raise `t_hot` and observe how both `Thermal Efficiency` and `Carnot Efficiency` rise.
- In **Otto Cycle**, increase `compression_ratio` or `gamma` and compare against the analytic `1 - r^(1 - gamma)`.
- Increase `irreversibility` in **Irreversible Engine**: watch `Entropy Production` become positive and `Thermal Efficiency` drop below the Carnot limit.

---

## 49. Special Relativity Doppler (`relativity`)

- **Category**: Relativity
- **Render mode**: DrawList (moving emitter/observer worldlines, Lorentz-boosted wavefronts, spacetime light-cone grid, frequency/color-shift and clock readouts)

### Governing Equations

```text
Lorentz factor and dimensionless speed:
  beta = v / c,   gamma = 1 / sqrt(1 - beta^2)

Lorentz boost between rest frame (t, x) and moving frame (t', x'):
  t' = gamma (t - beta x / c),   x' = gamma (x - beta c t)
  y' = y,   z' = z

Relativistic Doppler shift (emission angle theta in observer frame):
  D = 1 / (gamma (1 - beta cos theta)) = f_obs / f_0
  Approaching (theta = 0):   f_obs = f_0 sqrt((1 + beta) / (1 - beta))
  Receding  (theta = pi):    f_obs = f_0 sqrt((1 - beta) / (1 + beta))
  Transverse (theta = pi/2): f_obs = f_0 / gamma

Relativistic aberration:
  cos theta' = (cos theta - beta) / (1 - beta cos theta)
  sin theta' = sin theta / (gamma (1 - beta cos theta))

Time dilation, length contraction, and relativistic beaming:
  dt = gamma dtau,   L = L_0 / gamma,   I_obs = I_0 D^4
```

### Numerical Method

- **Spacetime evolution**: Tracks emitter and observer worldlines in Minkowski coordinates and solves the retarded-emission condition for each emitted wave crest so observed arrival intervals give the exact relativistic Doppler factor `D` without non-relativistic approximations.
- **Visualization**: Rendered wavefronts compress ahead of a relativistic emitter and stretch behind it; moving-frame clocks tick at `1 / gamma`; optional beaming view shows `D^4` intensity concentration into a forward cone of half-angle `~ 1 / gamma`.
- **Diagnostics**: Live `gamma`, `beta`, Doppler factor `D`, observed frequency `f_obs`, time-dilation factor, length contraction, and redshift `z = D - 1`.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`approach`, `recede`, `transverse`, `twin_paradox`, `headlight`) |
| `beta` | Velocity β (v/c) | Dimensionless emitter speed `0 .. 0.99 c` |
| `emission_freq` | Source Frequency | Rest-frame emission frequency `f_0` |
| `angle` | Viewing Angle | Observer angle `theta` relative to velocity |
| `view_mode` | View Mode | Displayed view (`wavefronts`, `doppler`, `spacetime`, `beaming`) |
| `show_clocks` | Show Clocks | Toggles rest-frame vs moving-frame clock comparison |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `reset` | Reset | Restarts the emitter/observer setup |

### Presets

- **Approaching Emitter** (`approach`): `theta = 0`, wavefronts bunch ahead and blueshift (`f_obs / f_0 = sqrt((1 + beta)/(1 - beta))`).
- **Receding Emitter** (`recede`): `theta = pi`, wavefronts stretch behind and redshift.
- **Transverse Doppler** (`transverse`): `theta = pi / 2`, pure time-dilation redshift `f_obs = f_0 / gamma`.
- **Twin Paradox** (`twin_paradox`): Outbound and inbound relativistic traveler with asymmetric clock aging on reunion.
- **Relativistic Headlight** (`headlight`): High-`gamma` emitter demonstrating forward beaming `I ∝ D^4` and aberration cone narrowing.

### Metrics

- **Lorentz γ**: Relativistic factor `1 / sqrt(1 - beta^2)`.
- **Beta (v/c)**: Current emitter speed as fraction of `c`.
- **Doppler Factor D**: `f_obs / f_0 = 1 / (gamma (1 - beta cos theta))` (primary diagnostic).
- **Observed Frequency**: Shifted frequency `f_obs`.
- **Time Dilation**: Moving-frame clock rate `d tau / dt = 1 / gamma`.
- **Length Contraction**: Contracted length ratio `1 / gamma`.
- **Redshift z**: `D - 1` (positive for redshift, negative for blueshift).
- **Steps**: Simulation steps executed.

### Interaction Tips

- **Left-click / drag**: Drags the emitter velocity `beta` or changes viewing angle `theta`.
- **Mouse wheel**: Adjusts `beta` incrementally.

### Experiments

- Run **Approaching Emitter** and increase `beta` from `0.1` to `0.9`: verify `Observed Frequency` follows `sqrt((1 + beta)/(1 - beta))`.
- Switch to **Transverse Doppler** at `theta = pi / 2`: confirm `f_obs = f_0 / gamma` (pure time dilation, no classical Doppler term).
- Compare **Twin Paradox** clocks: check that the traveler ages by `Delta tau = Delta t / gamma` while the stay-at-home twin ages `Delta t`.
- In **Relativistic Headlight**, raise `beta` and watch the forward beaming cone narrow and intensity rise as `D^4`.

---

## 50. Spiral Galaxy Density Waves (`spiral_galaxy`)

- **Category**: Gravity
- **Render mode**: DrawList (galactic disk particles, bulge core, orbital trails, optional spiral density-wave potential contours)

### Governing Equations

```text
Softened 2D galactic disk + rotating spiral density-wave potential:
  a_i = -grad Phi_disk(r_i) - grad Phi_spiral(r_i, theta, t)
  Phi_spiral(r, theta, t) = A_arm * cos(m theta - m Omega_p t + f(r))
  Logarithmic spiral pitch: f(r) = (m / tan(i)) ln(r / r_0)

Rotation curve and corotation:
  v_c(r) = sqrt(r dPhi_0 / dr) ≈ sqrt(G M_enc(r) / r)
  Corotation radius r_CR where Omega(r_CR) = v_c(r_CR) / r_CR = Omega_p
  Lin-Shu dispersion relation: (omega - m Omega)^2 = kappa^2 - 2 pi G Sigma |k| F(k, sigma)
```

### Numerical Method

- **Evolution**: Softened 2D self-gravitating N-body / test-particle disk evolved with leapfrog or RK4 under a central bulge, disk self-gravity, and an optional rotating logarithmic spiral perturbation.
- **Disk initialization**: Exponential or power-law radial disk initialized near circular speed `v_c(r)` with seeded velocity dispersion; spiral arms form either by self-gravitating swing amplification or driven by the `m`-armed density-wave potential.
- **Diagnostics**: Spiral pattern speed `Omega_p`, corotation radius, arm-to-interarm density contrast, virial ratio `2K/|U|`, and total angular momentum.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`grand_design`, `barred_spiral`, `flocculent`, `two_arm`, `disk_shock`) |
| `arm_count` | Spiral Arms m | Number of spiral arms in the density-wave potential |
| `pitch_angle` | Pitch Angle | Spiral arm winding / pitch angle controlling openness |
| `pattern_speed` | Pattern Speed Ω_p | Angular rotation rate of the spiral density-wave pattern |
| `arm_strength` | Arm Strength | Amplitude of the spiral perturbation potential |
| `disk_mass` | Disk Mass | Strength of disk self-gravity |
| `core_mass` | Bulge Mass | Central mass controlling the inner rotation curve |
| `dt` | Time Step | Integrator time step |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `show_trails` | Show Orbits | Toggles orbital trails |
| `seed` | Seed | Seed for initial particle disk distribution |
| `reset` | Reset | Rebuilds the galaxy disk |

### Presets

- **Grand Design** (`grand_design`): Symmetric `m = 2` spiral with moderate pitch angle and strong arm potential showing density-wave crests and corotation.
- **Barred Spiral** (`barred_spiral`): Inner `m = 2` bar driving trailing outer spiral arms.
- **Flocculent Spiral** (`flocculent`): Weak global potential with multi-arm patchy self-gravitating disk segments.
- **Two-Arm Spiral** (`two_arm`): Clean `m = 2` logarithmic spiral density wave with distinct inter-arm gaps.
- **Disk Shock** (`disk_shock`): Strong spiral perturbation where particles cross arm shocks and lose circularity.

### Metrics

- **Particles**: Active disk particle count.
- **Pattern Speed**: Active spiral pattern speed `Omega_p`.
- **Corotation Radius**: Radius where orbital angular speed equals `Omega_p`.
- **Arm Contrast**: Relative density contrast between spiral arm crests and inter-arm troughs.
- **Virial Ratio**: `2K / |U|` approaching `1` for a virialized disk.
- **Steps**: Integration steps executed.

### Interaction Tips

- **Left-click / drag**: Injects a localized density perturbation / cluster or drags a point mass through the disk.
- **Mouse wheel**: Adjusts view zoom.

### Experiments

- Compare **Two-Arm Spiral** at low vs high `arm_strength`: verify that particles cross the spiral arms rather than remaining locked to a material arm (density-wave behavior).
- Vary `pitch_angle` and observe how open vs tightly wound arms change radial migration and arm shocks.
- Toggle `disk_mass` in **Flocculent Spiral** to watch self-gravity amplify local clumps.
- Track `Virial Ratio` in a self-gravitating disk to check relaxation toward `2K/|U| ≈ 1`.

---

## 51. Phyllotaxis Golden Angle (`phyllotaxis`)

- **Category**: Patterns
- **Render mode**: DrawList (spiral floret/seed head, golden-angle divergence rays, optional Fibonacci parastichy spiral overlays)

### Governing Equations

```text
Vogel spiral phyllotaxis model:
  theta_n = n * alpha,   r_n = c * sqrt(n)   (n = 0, 1, 2, ...)
  x_n = r_n cos(theta_n),   y_n = r_n sin(theta_n)

Golden angle and Fibonacci convergence:
  alpha_gold = pi (3 - sqrt(5)) = 2 pi (1 - 1/phi) ≈ 137.507764 deg
  phi = (1 + sqrt(5)) / 2 ≈ 1.61803399
  Rational / Fibonacci approximations: alpha ≈ 2 pi F_k / F_{k+2} -> parastichy counts (F_k, F_{k+2})
  Area-preserving radial packing: r_n ~ sqrt(n)
```

### Numerical Method

- **Generation**: Deterministic placement of `count` primordia using the Vogel disk-packing formula; optional progressive growth animates primordia outward with time.
- **Geometry & coloring**: Floret size scales with radius/age; optional overlays draw divergence rays and nearest-neighbor Fibonacci parastichy curves.
- **Diagnostics**: Active divergence angle, deviation from golden angle, dominant parastichy pair `(m, n)`, and mean packing spacing ratio.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`golden_sunflower`, `pinecone_52_34`, `spiral_lily`, `phyllotaxis_120`, `mutant_angle`) |
| `count` | Florets | Total number of primordia generated |
| `divergence_angle` | Divergence Angle α | Angular increment between successive primordia in degrees |
| `growth_rate` | Growth / Spacing | Radial scale `c` and floret growth speed |
| `floret_size` | Floret Size | Base radius of each primordium marker |
| `radial_power` | Radial Exponent | Radius scaling exponent (`0.5` for area-preserving Vogel packing) |
| `twist` | Handedness | Mirror twist / spiral handedness bias |
| `show_parastichies` | Show Parastichies | Overlays connecting Fibonacci spiral families |
| `show_rays` | Show Divergence Rays | Displays successive angular steps from the origin |
| `time_scale` | Growth Speed | Rate of progressive primordium growth |
| `reset` | Reset | Rebuilds the phyllotaxis pattern |

### Presets

- **Golden Sunflower** (`golden_sunflower`): Golden angle `137.5078°` with `r ~ sqrt(n)`, producing classic Fibonacci `(34, 55)` parastichies.
- **Pinecone (52/34)** (`pinecone_52_34`): Larger floret count resolving high-order Fibonacci parastichies.
- **Spiral Lily** (`spiral_lily`): Fewer, larger florets with open radial spiral structure.
- **Phyllotaxis 120°** (`phyllotaxis_120`): Rational `120°` (`1/3`) divergence producing three straight radial spokes.
- **Mutant Angle** (`mutant_angle`): Slightly detuned angle showing parastichy reconnection and gaps.

### Metrics

- **Florets**: Number of generated primordia.
- **Divergence Angle**: Active angle `alpha` in degrees and offset from the golden angle.
- **Parastichy Pair**: Dominant Fibonacci spiral counts `(m, n)`.
- **Packing Density**: Disk area coverage / mean nearest-neighbor spacing ratio.
- **Steps**: Animation steps executed.

### Interaction Tips

- **Left-click / drag**: Perturbs the divergence angle or shifts the origin to inspect spiral reconnection.
- **Mouse wheel**: Adjusts floret count or zoom.

### Experiments

- Compare **Golden Sunflower** (`137.5078°`) with **Phyllotaxis 120°**: why does the rational angle produce radial spokes and large empty sectors?
- Detune `divergence_angle` slightly from `137.5078°` and watch parastichy families transition before breaking into disorder.
- Vary `radial_power` from `0.5` to `0.7` or `1.0` and observe loss of uniform area packing.
- Toggle **Show Parastichies** and verify that clockwise and counterclockwise spiral counts are consecutive Fibonacci numbers.

---

## 52. 2D Phonon Lattice (`phonon_lattice`)

- **Category**: Statistical
- **Render mode**: DrawList (2D lattice atoms, bond/neighbor lines, displacement vectors, energy/velocity color mapping)

### Governing Equations

```text
2D coupled mass-spring lattice (square / triangular / honeycomb / diatomic):
  m_i d²u_i/dt² = -sum_{j in N(i)} k_ij (u_i - u_j) + F_ext(i)
  Potential energy: V = 0.5 * sum_{<i,j>} k_ij |u_i - u_j|^2
  Kinetic energy:   T = 0.5 * sum_i m_i |v_i|^2

Acoustic dispersion (square lattice, spacing a):
  omega(k) = 2 sqrt(k / m) * sqrt( sin²(k_x a / 2) + sin²(k_y a / 2) )
  Group velocity: v_g = d omega / dk;  sound speed c_s = a sqrt(k / m)
  Thermal equipartition: <u²> ~ k_B T / k,  C_v ~ dU/dT
```

### Numerical Method

- **Integrator**: Symplectic Velocity Verlet (or leapfrog) on 2D displacements `u_i` and velocities `v_i` with CFL-safe timestep `dt`.
- **Lattice & boundaries**: Periodic or fixed/free boundaries; harmonic nearest-neighbor springs with optional anharmonic quartic term; optional diatomic basis for optical/acoustic branches.
- **Excitation & thermalization**: Coherent Gaussian wave packets, plane waves, localized impulses (Green's function ripples), or Langevin/velocity-rescaled thermal bath at temperature `T`.
- **Diagnostics**: Kinetic/potential energy, temperature, RMS displacement, maximum cutoff frequency, and mode energy.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`wavepacket`, `plane_wave`, `thermal`, `local_impulse`, `diatomic`) |
| `lattice_type` | Lattice | Lattice geometry/basis (`square`, `triangular`, `honeycomb`, `diatomic`) |
| `grid_size` | Grid Size | Lattice sites per side |
| `spring_k` | Spring Constant k | Nearest-neighbor harmonic spring stiffness |
| `mass` | Atom Mass m | Atomic mass controlling phonon frequencies `omega ~ sqrt(k/m)` |
| `temperature` | Temperature T | Thermal bath temperature for Langevin excitation |
| `damping` | Damping γ | Velocity damping coefficient |
| `wave_amp` | Excitation Amp | Initial displacement / impulse amplitude |
| `dt` | Time Step | Velocity Verlet time increment |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `view_mode` | View Mode | Color mapping (`displacement`, `energy`, `velocity`, `phase`) |
| `seed` | Seed | Seed for thermal initial conditions |
| `reset` | Reset | Rebuilds the lattice and initial state |

### Presets

- **Wave Packet** (`wavepacket`): Coherent Gaussian displacement packet dispersing according to `omega(k)` and group velocity `v_g = d omega / dk`.
- **Plane Wave** (`plane_wave`): Single acoustic mode showing wavelength, phase speed, and zone-edge Bragg reflection.
- **Thermal Lattice** (`thermal`): Langevin thermostat at finite `T` demonstrating equipartition and thermal displacement fluctuations.
- **Local Impulse** (`local_impulse`): Single-site kick launching circular acoustic wavefronts at sound speed `c_s`.
- **Diatomic Optical Mode** (`diatomic`): Two-sublattice basis showing counter-propagating optical branch and phononic band gap.

### Metrics

- **Kinetic Energy**: Total `0.5 sum m |v|^2`.
- **Potential Energy**: Total `0.5 sum k |u_i - u_j|^2`.
- **Temperature**: Mean kinetic temperature `K / N` in simulation units.
- **Mean Displacement**: RMS atomic displacement `sqrt(<|u|²>)`.
- **Max Frequency**: Cutoff acoustic frequency `omega_max = 2 sqrt(2 k / m)`.
- **Steps**: Velocity Verlet steps executed.

### Interaction Tips

- **Left-click / drag**: Kicks or displaces atoms near the cursor, launching localized phonon wave packets.
- **Mouse wheel**: Adjusts temperature or wave amplitude.

### Experiments

- Launch **Wave Packet** and observe dispersion: near the Brillouin zone edge, group velocity `v_g` drops toward zero while short wavelengths spread differently from long waves.
- Compare **Plane Wave** at small `k` (`omega ~ k`, continuum sound) with `k = pi / a` (zone boundary, `v_g = 0`).
- Run **Thermal Lattice** at two temperatures and check that `Mean Displacement` scales as `sqrt(T)`.
- In **Local Impulse**, watch circular acoustic wavefronts expand outward at sound speed `c_s = a sqrt(k / m)`.

---

## 53. Relativistic Orbit Precession (`precession`)

- **Category**: Gravity
- **Render mode**: DrawList (central mass, precessing elliptical orbit with fading trail, periapsis markers, energy/angular-momentum readouts)

### Governing Equations

```text
General-relativistic Schwarzschild geodesic in polar coordinates (c = 1):
  d²u/dphi² + u = G M / h² + 3 G M u² / c²,   u = 1 / r
  Effective potential: V_eff(r) = -G M / r + L² / (2 r²) - G M L² / (c² r³)
  Post-Newtonian 1/r³ central acceleration: a = -G M r_hat / r² - 3 G M h² r_hat / (c² r⁴)

Weak-field perihelion advance per revolution:
  Delta_phi = 6 pi G M / (a (1 - e²) c²)   (radians per orbit)
  Mercury: Delta_phi ≈ 43 arcsec / century; strong-field advance grows nonlinearly near r_ISCO = 6 GM/c²
```

### Numerical Method

- **Integrator**: RK4 (or symplectic/adaptive stepping) on the relativistic central-force equations / Schwarzschild effective Hamiltonian, conserving energy and angular momentum while tracking periapsis crossings.
- **Precession measurement**: Accumulates azimuth `phi` between successive perihelion passages and reports `Delta_omega = phi_{n+1} - phi_n - 2 pi` per orbit.
- **Newtonian limit**: Setting the relativistic `1/c²` term to `0` recovers closed Kepler ellipses; increasing relativistic strength produces prograde rosette precession, ISCO shift, and inward plunge.

### Controls

| Key | Label | Role |
|---|---|---|
| `preset` | Preset | Scenario (`mercury`, `strong_field`, `eccentric_comet`, `newtonian_limit`, `isco_plunge`) |
| `gm` | Central Mass GM | Gravitational parameter of the central body |
| `relativity` | Relativistic Strength (1/c²) | Post-Newtonian / Schwarzschild correction strength (`0` = Newtonian) |
| `semi_major` | Semi-Major Axis a | Initial orbital semi-major axis / periapsis scale |
| `eccentricity` | Eccentricity e | Orbital eccentricity |
| `dt` | Time Step | RK4 time increment |
| `time_scale` | Time Scale | Simulation speed multiplier |
| `trail_length` | Trail Length | Number of stored orbit trail points |
| `show_periapsis` | Periapsis Markers | Marks successive perihelion points to show rosette advance |
| `reset` | Reset | Reinitializes the orbit |

### Presets

- **Mercury (43″/century)** (`mercury`): Weak-field, low-eccentricity orbit reproducing `6 pi G M / (a (1 - e²) c²)` advance per revolution.
- **Strong Field** (`strong_field`): Compact orbit near several `Rs` where relativistic perihelion precession forms a clear rosette.
- **Eccentric Comet** (`eccentric_comet`): High-eccentricity orbit with strong precession concentrated near periapsis.
- **Newtonian Limit** (`newtonian_limit`): Relativistic term disabled; orbit closes exactly as a fixed Kepler ellipse.
- **ISCO Plunge** (`isco_plunge`): Orbit near innermost stable circular orbit (`r_ISCO = 6 GM / c²`); perturbation triggers inward spiral plunge.

### Metrics

- **Periapsis Advance**: Precession angle `Delta_omega` per orbit in radians and arcseconds (primary diagnostic).
- **Eccentricity**: Live orbital eccentricity from apoapsis/periapsis ratio.
- **Periapsis Distance**: Closest approach `r_p` in units of `Rs`.
- **Orbital Period**: Radial period between successive perihelion passages.
- **Specific Energy**: Conserved relativistic orbital energy `E` (drift monitors numerical accuracy).
- **Angular Momentum**: Conserved specific angular momentum `L`.
- **Steps**: Integration steps executed.

### Interaction Tips

- **Left-click / drag**: Adjusts initial orbital conditions / eccentricity or drags the central mass.
- **Mouse wheel**: Adjusts view zoom or `time_scale`.

### Experiments

- Start in **Newtonian Limit** (`relativity = 0`) and verify the orbit closes with zero precession; raise `relativity` and observe prograde rosette rotation.
- Measure `Periapsis Advance` in **Mercury** and compare against `6 pi G M / (a (1 - e²) c²)`.
- Compare **Eccentric Comet** with a circular orbit of equal semi-major axis: eccentricity amplifies precession as `1 / (1 - e²)`.
- Approach **ISCO Plunge** (`r_p -> 6 GM / c²`) and observe orbital frequency decline and spiral plunge into the central mass.

---

## 54. Slime Mold (`slime_mold`)

- **Category**: Biology
- **Render mode**: Field (`160 x 120` toroidal grid; RGBA pixels via `copper` colormap)
- **Behavior modes**: 4 (`foraging`, `maze`, `streaming`, `memory`)

### Governing Equations

```text
Multi-agent chemotactic foraging (three-sensor rule on toroidal 160 x 120 grid):
  Sense(x, y) = Phi(x, y) * (1 + 2 * food(x, y)) - 3 * repel(x, y)
  F = Sense(x + s cos theta, y + s sin theta)
  L = Sense(x + s cos(theta - alpha), y + s sin(theta - alpha))
  R = Sense(x + s cos(theta + alpha), y + s sin(theta + alpha))
  if F > L and F > R: keep heading
  else if F < L and F < R: theta <- theta +/- Delta_theta (seeded random)
  else if L > R: theta <- theta - Delta_theta
  else if R > L: theta <- theta + Delta_theta
  x <- (x + v cos theta) mod W,   y <- (y + v sin theta) mod H
  Deposit: Phi(x, y) <- min(Phi + (1 + 0.5 * food) * step, 40)

Trail field evolution:
  Phi_next = ((1 - D) * Phi + D * blur_5pt(Phi)) * (1 - delta * step)

Adaptive flow-network / maze solver (Tero–Nakagaki model):
  dD/dt = |Q|^gamma - mu * D,   Q = (D / L) * Delta p
  where D is vein conductance, gamma = flow_gamma, mu = tube mortality

Shuttle streaming & memory modes:
  peristaltic reversal period = stimulus_period
  habituation / anticipation memory state evolves under periodic stimulus
```

### Numerical Method

- **Grid**: Fixed `160 x 120` toroidal domain (`GW = 160`, `GH = 120`) with `trail`, `food`, `repel`, and double-buffered `trail_next` float arrays.
- **Behavior modes (`behavior_mode`)**:
  - `foraging` — multi-agent chemotactic network formation with trail diffusion and evaporation; agents sample ahead, ahead-left, and ahead-right sensors, turn by `turn_angle_deg`, and deposit trail mass weighted by food.
  - `maze` — Tero–Nakagaki adaptive flow-network solver (`dD/dt = |Q|^γ − μD`, `Q = (D/L)Δp`) finding shortest paths through maze corridors.
  - `streaming` — peristaltic shuttle streaming driven by periodic stimulus (`stimulus_period`) with flow reversals and phase synchronization across veins.
  - `memory` — habituation to repeated stimuli and anticipatory response to periodic inputs.
- **Stepping**: `scale = clamp(dt * 60, 0.25, 2.0) * time_scale`; changing `behavior_mode`, `agents`, or `seed` resets the simulation.
- **Pointer stamping**: Left button paints Gaussian food (`radius = 8`, additive to `food`); right button paints Gaussian repellent/salt (`radius = 8`, additive to `repel`).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `behavior_mode` | Behavior Mode | foraging, maze, streaming, memory | foraging | — |
| `agents` | Agents | 500..8000 (step 500) | 3500 | — |
| `sensor_angle_deg` | Sensor Angle | 5..90 (step 1) | 22.5 | ° |
| `sensor_offset` | Sensor Offset | 2..30 (step 0.5) | 9.0 | cells |
| `turn_angle_deg` | Turn Angle | 5..90 (step 1) | 45.0 | ° |
| `decay` | Trail Decay | 0.005..0.15 (step 0.005) | 0.04 | — |
| `diffusion` | Trail Diffusion | 0.0..1.0 (step 0.05) | 0.35 | — |
| `flow_gamma` | Flow Nonlinearity γ | 1.0..2.5 (step 0.05) | 1.8 | — |
| `mortality` | Tube Mortality μ | 0.05..1.0 (step 0.05) | 0.35 | — |
| `stimulus_period` | Stimulus Period | 10..120 (step 5) | 30 | steps |
| `time_scale` | Time Scale | 0.1..4.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Foraging Network** (`foraging_network`): `foraging` mode with three food patches placed around a central inoculum; forms a vein network reinforcing paths between food sources.
- **Chemotaxis & Aversion** (`chemotaxis`): `foraging` mode with three food patches plus a vertical repellent barrier at the midline (`x = GW/2`), contrasting attraction to food against salt avoidance.
- **Maze Shortest Path** (`maze`): `maze` mode using the Tero–Nakagaki adaptive flow network to prune dead ends and retain the shortest path.
- **Shuttle Streaming** (`shuttle`): `streaming` mode showing peristaltic protoplasmic shuttle streaming and periodic reversal.
- **Habituation & Memory** (`habituation`): `memory` mode demonstrating habituation to repeated benign stimuli and anticipation of periodic stimuli.

### Metrics

- **Mode**: Active behavior mode (`foraging`, `maze`, `streaming`, or `memory`).
- **Trail Mass**: Mean trail field value across all cells (primary metric).
- **Food Reached**: Fraction of food cells covered by active trail (`trail > 0.2`).
- **Active Veins**: Count of grid cells with `trail > 0.15`.
- **Steps**: Total simulation steps executed.

### Interaction Tips

- **Left-click / drag**: Stamps chemoattractant food (`radius = 8` cells) that amplifies sensing and trail deposition.
- **Right-click / drag**: Stamps salt/repellent (`radius = 8` cells) that strongly repels foraging agents (`-3 * repel`).
- Switch `Behavior Mode` or load presets to explore adaptive flow solving, streaming reversals, and memory dynamics.

### Experiments

- See `docs/experiments.md` (Experiments 89–93) and dedicated references `docs/slime-mold.md` / `docs/slime-mold-vi.md` for network formation, chemotaxis vs salt aversion, maze shortest path, shuttle streaming reversal & sync, and habituation & anticipation.


---

## 55. Double Pendulum Chaos (`double_pendulum`)

- **Category**: Mechanics
- **Render mode**: DrawList (two coupled rods, mass-scaled bobs, fading tip trail)

### Governing Equations

```text
Coupled Lagrangian double pendulum (angles theta1, theta2 from downward vertical):
  den = 2 m1 + m2 - m2 cos(2(theta1 - theta2))
  theta1'' = (-g(2 m1 + m2) sin theta1 - m2 g sin(theta1 - 2 theta2)
              - 2 sin(theta1 - theta2) m2 (w2^2 l2 + w1^2 l1 cos(theta1 - theta2))) / (l1 den)
              - damping * w1
  theta2'' = (2 sin(theta1 - theta2) (w1^2 l1 (m1 + m2) + g(m1 + m2) cos theta1
              + w2^2 l2 m2 cos(theta1 - theta2))) / (l2 den) - damping * w2

Tip coordinates:
  x2 = l1 sin(theta1) + l2 sin(theta2)
  y2 = l1 cos(theta1) + l2 cos(theta2)

Total energy diagnostic:
  v1 = w1^2 l1^2
  v2 = v1 + w2^2 l2^2 + 2 l1 l2 w1 w2 cos(theta1 - theta2)
  KE = 0.5 m1 v1 + 0.5 m2 v2
  PE = -(m1 + m2) g l1 cos(theta1) - m2 g l2 cos(theta2)
  E = KE + PE
```

### Numerical Method

- **Integrator**: Explicit midpoint (RK2) on the 4D state `[theta1, theta2, w1, w2]`, 8 substeps per frame with `h = min(dt * time_scale / 8, 0.01)`.
- **Trail**: Tip `(x2, y2)` trail retained up to `trail_length` points (capped at 600).
- **Stability & accuracy**: Fixed 8-substep cap with `h <= 0.01` keeps the chaotic trajectory finite and well-resolved; changing `theta1`, `theta2`, or `seed` resets the simulation and refreshes the `E_0` baseline.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `m1` | Mass 1 | 0.2..5.0 (step 0.1) | 1.0 | kg |
| `m2` | Mass 2 | 0.2..5.0 (step 0.1) | 1.0 | kg |
| `l1` | Length 1 | 0.3..2.0 (step 0.05) | 1.0 | m |
| `l2` | Length 2 | 0.3..2.0 (step 0.05) | 1.0 | m |
| `gravity` | Gravity | 0.0..20.0 (step 0.1) | 9.81 | m/s² |
| `damping` | Damping | 0.0..1.0 (step 0.01) | 0.0 | 1/s |
| `theta1` | Theta 1 | -180..180 (step 1) | 120 | ° |
| `theta2` | Theta 2 | -180..180 (step 1) | 0 | ° |
| `trail_length` | Trail Length | 0..600 (step 10) | 240 | points |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Chaotic** (`chaotic`): `theta1 = 2.094 rad (120°)`, `theta2 = 0.0 rad`. Standard chaotic release from near-horizontal.
- **Small Oscillation** (`periodic_small`): `theta1 = 0.25 rad (~14.3°)`, `theta2 = -0.1 rad (~-5.7°)`. Near-linear periodic regime.
- **Full Flip** (`flip`): `theta1 = 2.8 rad (~160.4°)`, `theta2 = 0.2 rad (~11.5°)`. Near-inverted release producing full flips.
- **High Energy** (`high_energy`): `theta1 = 3.05 rad (~174.8°)`, `theta2 = 0.0 rad`. High-energy tumbling.
- **Near Separatrix** (`near_separatrix`): `theta1 = 2.4 rad (~137.5°)`, `theta2 = 0.0 rad`. Close to the separatrix where small changes alter flip behavior.

### Metrics

- **Energy**: Normalized total energy `E / |E_0|` relative to the reset baseline (primary metric).
- **Max Angle**: Maximum `max(|theta1|, |theta2|)` reached since reset (rad).
- **Tip Speed**: `|w1 l1| + |w2 l2|`.
- **Steps**: Integration steps executed.

### Interaction Tips

- **Left-click**: Applies an angular velocity impulse (`w1 += 1.5`, `w2 -= 1.0`).
- **Mouse wheel**: Unused.

### Experiments

- Compare **Small Oscillation**, **Near Separatrix**, and **High Energy**: observe where the motion remains quasi-periodic versus developing sensitivity to initial angles.
- Set `damping = 0.0` vs `damping = 0.3`: check how `Energy` decays and how quickly `Max Angle` subsides.
- Vary `m1 / m2` and `l1 / l2` on **Full Flip** and observe how asymmetry changes flip frequency and `Tip Speed`.
- Left-click mid-run to inject angular momentum and track how `Energy` shifts from `1.0` and subsequent flips reorganize.

---

## 56. Belousov–Zhabotinsky Reaction (`bz_reaction`)

- **Category**: Chemistry
- **Render mode**: Field (`128 x 128` toroidal grid; RGBA pixels via `fire` colormap; views `both`, `u`, `v`)

### Governing Equations

```text
Two-variable Oregonator reaction-diffusion on a periodic 128 x 128 grid:
  du/dt = D_u laplacian(u) + (1 / eps) [ u - u^2 - f v (u - q) / (u + q) ]
  dv/dt = D_v laplacian(v) + u - v
where:
  f = feed_rate,  eps = epsilon,  q = q_param
  laplacian(u)[x,y] = u[x-1,y] + u[x+1,y] + u[x,y-1] + u[x,y+1] - 4 u[x,y]
```

### Numerical Method

- **Grid**: Fixed `128 x 128` toroidal domain (`N = 128`).
- **Integrator**: Explicit Euler with 4 substeps per frame (`total = dt * time_scale * 4`, `h = min(total / 4, 0.08)`), clamping `u` and `v` to `[0.0, 4.0]`.
- **Rendering**: `write_field` over `[0.0, 1.6]`; `view_mode` selects `both` (`u + 0.6 v`), `u` (activator), or `v` (inhibitor).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `feed_rate` | Feed Rate ε | 0.02..0.20 (step 0.005) | 0.08 | — |
| `epsilon` | Time Scale ε | 0.005..0.08 (step 0.005) | 0.02 | — |
| `q_param` | Oregonator q | 0.0005..0.01 (step 0.0005) | 0.002 | — |
| `diff_u` | Diffusion u | 0.05..0.5 (step 0.01) | 0.2 | — |
| `diff_v` | Diffusion v | 0.0..0.2 (step 0.01) | 0.08 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | both, u, v | both | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Spiral Wave** (`spiral_wave`): Half-line `u = 1.0` left of center (`y = cy`) and inhibitor seed `v = 0.5` in the lower-right quadrant (`x >= cx, y > cy`), breaking into rotating spiral waves.
- **Target Waves** (`target_waves`): Vertical line `u = 1.0` along `x = cx, y >= cy`, radiating concentric target waves.
- **Turbulence** (`turbulence`): Random initial `u ∈ [0, 1]`, `v ∈ [0, 0.5]` via seeded RNG, showing spatiotemporal chaos.
- **Broken Wave** (`broken_wave`): Half-line plus lower-right inhibitor quadrant seed (same geometry as `spiral_wave`) producing broken wavefronts.
- **Pacemaker** (`pacemaker`): Single excited center cell `u(cx, cy) = 1.0` emitting periodic circular wave trains.

### Metrics

- **Excited Fraction**: Fraction of grid cells with `u > 0.5` (primary metric).
- **Mean Inhibitor**: Spatial mean of inhibitor `v`.
- **Steps**: Total step calls executed.

### Interaction Tips

- **Left-click / drag**: Excites a `3 x 3` block (`u = 1.0`).
- **Right-click / drag**: Sets inhibitor `v = 0.8` in a `3 x 3` block.
- Switch `View Mode` between `both`, `u`, and `v` to separate the propagating activator front from the trailing refractory tail.

### Experiments

- Compare **Spiral Wave** (`spiral_wave`) and **Target Waves** (`target_waves`): explain why symmetry breaking creates rotating spirals versus concentric rings.
- Sweep `diff_u` (`0.1` to `0.5`) and `feed_rate` (`0.04` to `0.14`): observe how wave speed, spiral core spacing, and **Excited Fraction** respond.
- Use `view_mode = u` vs `v` on **Pacemaker** or **Spiral Wave** to see the refractory wake (`v`) trailing behind each excited pulse (`u`).
- In **Turbulence**, right-drag `v = 0.8` (inhibitor) across an active wavefront to break or pin a spiral, and left-drag `u = 1.0` to nucleate a new pacemaker.

---

## 57. Kelvin–Helmholtz Instability (`kelvin_helmholtz`)

- **Category**: Fluid
- **Render mode**: DrawList (regularized 2D point vortices colored orange/red for positive and blue for negative circulation, radius scaled by `|g|`)

### Governing Equations

```text
Biot-Savart 2D point-vortex dynamics with regularized cores:
  dx_i/dt = -(1 / 2 pi) sum_{j != i} Gamma_j (y_i - y_j) / r_{ij}^2
  dy_i/dt =  (1 / 2 pi) sum_{j != i} Gamma_j (x_i - x_j) / r_{ij}^2
  r_{ij}^2 = (x_i - x_j)^2 + (y_i - y_j)^2 + eps^2,  eps^2 = 0.002 + 0.02 * viscosity

Sheet initialization:
  x_i = (i / n - 0.5) * 1.6,   Gamma_i = (+/-) shear / (0.5 n)
  y_i = amp * sin(2 pi x_i / 0.8) + noise * amp * 0.5

Diagnostics:
  Enstrophy = sum_i Gamma_i^2,   Circulation proxy = sqrt(Enstrophy)
```

### Numerical Method

- **Integrator**: Explicit Euler with `h = dt * time_scale * 0.25`, `O(N^2)` Biot-Savart sum, and per-step displacement clamped to `±0.2`.
- **Double shear**: `double_shear` appends a second counter-signed vortex row at `y ≈ 0.7` with `n2 = max(n / 2, 8)` vortices.
- **Default colormap**: `coolwarm`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `vortex_count` | Vortex Count | 64..600 (step 16) | 240 | — |
| `shear` | Shear Strength | 0.2..3.0 (step 0.05) | 1.0 | — |
| `perturbation` | Perturbation | 0.0..0.5 (step 0.01) | 0.08 | — |
| `viscosity` | Viscosity | 0.0..0.2 (step 0.005) | 0.02 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | vorticity, particles | vorticity | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Classic Roll-Up** (`classic`): `shear = 1.0`, `perturbation = 0.08`. Baseline sinusoidal vortex sheet rolling into billows.
- **Double Shear** (`double_shear`): Classic sheet plus a second opposite-sign row at `y ≈ 0.7`, demonstrating interacting shear layers and vortex pairing.
- **Strong Shear** (`strong_shear`): `shear = 2.0`, `perturbation = 0.12`. Faster roll-up and stronger merging.
- **Low Noise** (`low_noise`): `perturbation = 0.02`. Near-laminar sheet with delayed billow onset.
- **Turbulent** (`turbulent`): `perturbation = 0.25`, `viscosity = 0.01`. Rapid multi-vortex interaction and merging.

### Metrics

- **Enstrophy**: Sum of squared vortex strengths `Σ Γ_i²` (primary metric).
- **Circulation**: `sqrt(Σ Γ_i²)` (circulation diagnostic).
- **Vortices**: Current vortex count (increases with pointer injection).
- **Steps**: Integration steps executed.

### Interaction Tips

- **Left-click**: Injects a new positive vortex (`g = 0.05 * shear`) at the cursor world position.
- **Mouse wheel**: Unused.

### Experiments

- Compare **Low Noise** (`perturbation = 0.02`) with **Strong Shear** (`shear = 2.0, perturbation = 0.12`): observe how perturbation amplitude and shear strength control the onset of billow roll-up.
- Vary `viscosity` from `0.0` to `0.2`: watch how core regularization smooths vortex sheets and delays close pairings.
- In **Double Shear**, track how vortices from the two counter-signed rows interact and pair up, and compare with **Classic Roll-Up**.
- Left-click to inject extra vortices into the shear layer and watch `Vortices` and `Enstrophy` change while new billows form.

---

## 58. Turing Patterns (Morphogenesis) (`turing`)

- **Category**: Biology
- **Render mode**: Field (`128 x 128` toroidal grid; RGBA pixels via `viridis` colormap; views `both`, `a`, `h`)

### Governing Equations

```text
Gierer–Meinhardt activator–inhibitor reaction–diffusion on a periodic 128 x 128 grid:
  da/dt = D_a laplacian(a) + rho * (a^2 / h) / (1 + sat * a^2) - mu_a * a
  dh/dt = D_h laplacian(h) + rho * a^2 - mu_h * h
where:
  rho = feed_rate,  mu_a = decay_rate,  mu_h = 1.5 * decay_rate
  D_a = diff_a,  D_h = diff_h,  sat = saturation
  laplacian(a)[x,y] = a[x-1,y] + a[x+1,y] + a[x,y-1] + a[x,y+1] - 4 a[x,y]
```

### Numerical Method

- **Grid**: Fixed `128 x 128` toroidal domain (`N = 128`); 5-point periodic finite-difference Laplacian.
- **Integrator**: Explicit Euler with `h = min(dt * time_scale * 3.0, 0.3)` per frame; `a` is clamped to `[0, 20]` and `h` to `[0, 40]` (`h` floored at `0.05` inside the `a^2 / h` production term).
- **Initialization**: Homogeneous steady state perturbed by seeded random noise (`a = 1 + 0.08 u`, `h = 1 + 0.08 v`, `u, v in [-0.5, 0.5]`) to seed symmetry breaking.
- **Stability & accuracy**: Long-range inhibition must outrun short-range activation (`D_h > D_a`) for diffusion-driven instability to amplify perturbations into finite-wavelength spots, stripes, or labyrinthine patterns. Explicit `h <= 0.3` keeps the 2D diffusion update stable.
- **Rendering**: `write_field` over `[0.0, min(max_field, 8.0)]`; `view_mode` selects `both` (`a + 0.3 h`), `a`, or `h`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `feed_rate` | Production rate | 0.01..0.2 (step 0.005) | 0.08 | — |
| `decay_rate` | Decay rate | 0.005..0.1 (step 0.005) | 0.03 | — |
| `diff_a` | Activator diffusion | 0.02..0.5 (step 0.01) | 0.15 | — |
| `diff_h` | Inhibitor diffusion | 0.2..2.0 (step 0.05) | 0.8 | — |
| `saturation` | Saturation | 0.0..0.2 (step 0.01) | 0.05 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | both, a, h | both | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `seed` triggers `reset()`.

### Presets

- **Spots** (`spots`): `feed_rate = 0.08`, `decay_rate = 0.03`, `diff_a = 0.15`, `diff_h = 0.8`. Isolated activator spots across the domain.
- **Stripes** (`stripes`): `feed_rate = 0.06`, `decay_rate = 0.025`, `diff_a = 0.12`, `diff_h = 0.6`. Parallel stripe bands.
- **Labyrinth** (`labyrinth`): `feed_rate = 0.08`, `decay_rate = 0.03`, `diff_a = 0.15`, `diff_h = 0.9`. Interconnected labyrinthine ridges.
- **Inverted Holes** (`holes`): `feed_rate = 0.10`, `decay_rate = 0.04`, `diff_a = 0.18`, `diff_h = 1.0`. High-activator background punctured by regular holes.
- **Self-Replication** (`self_rep`): `feed_rate = 0.14`, `decay_rate = 0.035`, `diff_a = 0.25`, `diff_h = 1.2`. Localized spots that broaden and split into daughter spots.

### Metrics

- **Pattern Contrast**: Normalized peak-to-trough contrast `(max(a) - min(a)) / (max(a) + min(a) + 1e-6)` (primary metric).
- **Activator Mass**: Spatial mean of activator `a`.
- **Steps**: Total reaction–diffusion steps executed.

### Interaction Tips

- **Left-click / drag**: Sets a `4 x 4` patch to activator `a = 3.0`.
- **Right-click / drag**: Sets a `4 x 4` patch to inhibitor `h = 4.0`.
- Switch `View Mode` between `both`, `a`, and `h` to compare activator peaks against inhibitor troughs.

### Experiments

- Compare **Spots**, **Stripes**, and **Labyrinth** to see how `feed_rate`, `decay_rate`, and the `diff_h / diff_a` ratio select pattern geometry.
- Sweep `feed_rate` and `decay_rate` with `saturation` fixed (`0.05`): observe transitions from steady homogeneous state to spots, stripes, and inverted holes.
- Run **Self-Replication** (`self_rep`) and watch localized activator peaks grow and bifurcate into secondary spots.
- Right-drag `h = 4.0` across a **Labyrinth** or **Stripes** pattern to break a stripe locally, or left-drag `a = 3.0` to nucleate a fresh spot and verify wavelength selection.

---

## 59. Hopfield Network Memory (`hopfield`)

- **Category**: Complex Systems
- **Render mode**: DrawList (`k x k` spin grid circles: amber/copper for `+1` spins, dark slate for `-1` spins)

### Governing Equations

```text
Hebbian associative memory over P stored bipolar patterns xi^mu in {-1, +1}^N:
  w_ij = (1 / N) sum_{mu=1..P} xi_i^mu xi_j^mu   (i != j, w_ii = 0)
  h_i = sum_j w_ij s_j
  E = -1/2 sum_{i != j} w_ij s_i s_j
  Overlap: m = (1 / N) sum_i s_i xi_i

Asynchronous single-spin update:
  T < 0.01:  s_i <- sign(h_i)
  T >= 0.01: P(s_i = +1) = 1 / (1 + exp(-2 h_i / T))   (Glauber dynamics)
```

### Numerical Method

- **Network**: `k = clamp(round(sqrt(n)), 5, 10)`, `N = k * k` neurons (`25..100`, up to `MAXN = 100`).
- **Patterns**: Up to `pattern_count` letter templates (`draw_letter(m, k)` cycles through 5 glyph families); `reset()` computes zero-diagonal Hebbian weights `w_ij` and corrupts the target pattern by flipping each spin with probability `noise`.
- **Recall dynamics**: Each step selects one random neuron, computes local field `h_i`, updates `s_i` via deterministic sign or stochastic Glauber rule at temperature `T`, and recomputes `Energy` and `Overlap`.
- **Stability & accuracy**: Symmetric weights (`w_ij = w_ji`, `w_ii = 0`) make `E` a Lyapunov function under deterministic asynchronous updates (`T -> 0`); positive temperature introduces thermal fluctuations that allow escape from spurious attractors at the cost of lower stationary overlap. Storage capacity scales as `P_max ~ 0.138 N`.
- **Rendering**: DrawList circles centered on canvas, cell size `min(w, h) * 0.6 / k`; `+1` color `[0.86, 0.62, 0.34]`, `-1` color `[0.18, 0.22, 0.26]`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `neurons` | Neurons (k×k) | 25..100 (step 1) | 64 | neurons |
| `patterns` | Stored Patterns | 1..10 (step 1) | 3 | patterns |
| `noise` | Input Noise | 0.0..0.6 (step 0.02) | 0.2 | — |
| `temperature` | Temperature | 0.001..2.0 (step 0.05) | 0.1 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `neurons`, `patterns`, `noise`, or `seed` triggers `reset()`.

### Presets

- **Recall Letter A** (`letter_A`): `target = 0`, `pattern_count = 3`, `noise = 0.2`, `temperature = 0.1`. Recovers letter A from 20% bit noise.
- **Recall Letter X** (`letter_X`): `target = 1`, `noise = 0.15`, `temperature = 0.05`. Low-temperature recall of the second pattern.
- **Noisy Recall** (`noisy_recall`): `target = 0`, `noise = 0.35`, `temperature = 0.1`. Tests error correction near the basin boundary.
- **Crosstalk** (`crosstalk`): `target = 0`, `pattern_count = 8`, `noise = 0.25`, `temperature = 0.4`. Many stored patterns cause spurious mixture states.
- **Energy Descent** (`energy_descent`): `target = 2`, `noise = 0.3`, `temperature = 0.01`. Near-deterministic descent from noisy input.

### Metrics

- **Overlap**: Normalized dot product `(1/N) sum_i s_i xi_i` against the target pattern (`+1` exact recall, near `0` uncorrelated) (primary metric).
- **Energy**: Network energy `E = -1/2 sum_{i != j} w_ij s_i s_j`.
- **Steps**: Asynchronous single-spin updates executed.

### Interaction Tips

- **Left-click**: Flips the spin at the clicked grid cell (`s_i <- -s_i`) and recomputes `Energy` and `Overlap`.
- **Mouse wheel**: Unused.

### Experiments

- Compare **Recall Letter A** and **Noisy Recall**: sweep `noise` from `0.0` to `0.5` and find the noise level where recall fails.
- Track `Energy` on **Energy Descent** (`temperature = 0.01`): watch monotonic descent to a local minimum while `Overlap` approaches `+1`.
- Load **Crosstalk** (`pattern_count = 8`) and vary `patterns` between `1` and `10`: observe spurious attractors and degraded `Overlap` as the network approaches capacity.
- Left-click a few cells during recall to flip spins and watch the network relax back toward the stored attractor.

---

## 60. Rayleigh–Bénard Convection (`rayleigh_benard`)

- **Category**: Fluid
- **Render mode**: Field (`96 x 64` grid; RGBA pixels via `inferno` colormap; views `temp`, `vorticity`, `speed`)

### Governing Equations

```text
2D Boussinesq thermal convection between hot bottom plate (T = 1) and cold top plate (T = 0):
  dw/dt + u . grad(w) = nu laplacian(w) + Ra * dT/dx
  dT/dt + u . grad(T) = kappa laplacian(T)
  u = curl(psi),  laplacian(psi) = -w

Explicit finite-difference update on 96 x 64 grid:
  buoy = (rayleigh * buoyancy / 8000) * 0.002
  w_next = clamp(w + h * (viscosity * lap(w) + buoy * dT/dx), -50, 50)
  T_next = clamp(T + h * diffusion * lap(T), -0.5, 1.5)
```

### Numerical Method

- **Grid & boundaries**: Fixed `96 x 64` (`GX = 96`, `GY = 64`). Bottom row `y = 0` fixed at hot `T = 1.0`, top row `y = GY - 1` fixed at cold `T = 0.0`; horizontal walls use zero-gradient temperature (`T[0] = T[1]`, `T[GX-1] = T[GX-2]`) with `w = 0`.
- **Integrator**: Explicit finite-difference stepping with `h = min(dt * time_scale, 0.1)` per frame; vorticity and temperature are clamped to guard against overshoot at high Rayleigh numbers.
- **Initialization**: Linear conduction profile `T = 1 - y/(GY - 1)` plus sinusoidal perturbation `0.08 sin(2 pi x / GX) sin(pi y / (GY - 1))` and seeded noise (`0.2` amplitude for `turbulent`, `0.02` otherwise).
- **Stability & accuracy**: Conductive state is linearly unstable above `Ra_c ≈ 1708`; higher `rayleigh`/`buoyancy` or lower `viscosity`/`diffusion` triggers rolls, plumes, and turbulent thermal mixing.
- **Rendering**: `write_field` over `[-0.2, 1.2]` in `temp` view and `[0.0, 2.0]` in `vorticity`/`speed` views.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `rayleigh` | Rayleigh Number | 500..50000 (step 500) | 8000 | Ra |
| `prandtl` | Prandtl Number | 0.1..20.0 (step 0.1) | 1.0 | Pr |
| `buoyancy` | Buoyancy | 0.1..5.0 (step 0.1) | 1.0 | — |
| `viscosity` | Viscosity | 0.01..0.5 (step 0.01) | 0.1 | nu |
| `diffusion` | Thermal Diffusion | 0.01..0.5 (step 0.01) | 0.1 | kappa |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | temp, vorticity, speed | temp | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `seed` triggers `reset()`.

### Presets

- **Conduction** (`conduction`): `rayleigh = 1000.0`, `buoyancy = 0.5`. Subcritical conduction with nearly flat horizontal isotherms.
- **Onset of Convection** (`onset`): `rayleigh = 1800.0`, `buoyancy = 1.0`. Just above `Ra_c ≈ 1708`, weak rolls begin to overturn the base state.
- **Convection Rolls** (`rolls`): `rayleigh = 8000.0`, `buoyancy = 1.0`, `viscosity = 0.1`, `diffusion = 0.1`. Steady counter-rotating thermal cells.
- **Thermal Plumes** (`plumes`): `rayleigh = 15000.0`, `viscosity = 0.08`. Rising hot plumes and sinking cold fingers.
- **Turbulent Convection** (`turbulent`): `rayleigh = 40000.0`, `viscosity = 0.05`, `diffusion = 0.08`. Strong noise-seeded chaotic convection.

### Metrics

- **Nusselt Number**: Convective-to-conductive heat transport ratio diagnostic.
- **Max Speed**: Peak local velocity magnitude over the `96 x 64` grid.
- **Kinetic Energy**: Mean squared speed across the domain (primary metric).
- **Steps**: Simulation steps executed.

### Interaction Tips

- **Left-click / drag**: Injects a hot spot (`T = 1.0`, `w += 2.0`) in a `4 x 4` patch.
- **Right-click / drag**: Injects a cold spot (`T = 0.0`) in a `4 x 4` patch.
- Switch `View Mode` between `temp`, `vorticity`, and `speed` to inspect buoyant plumes, vortex cores, and flow intensity.

### Experiments

- Step `rayleigh` from **Conduction** (`1000`) through **Onset** (`1800`) to **Rolls** (`8000`): identify where buoyant motion begins and `Kinetic Energy` rises above zero.
- Compare **Rolls**, **Plumes**, and **Turbulent**: observe how higher `rayleigh` and lower `viscosity`/`diffusion` transition from steady rolls to chaotic plumes.
- Switch `View Mode` to `vorticity` on **Plumes** and track counter-rotating vortex pairs associated with each rising plume.
- Left-click to inject a hot patch at mid-height or right-click to chill a rising plume; watch local circulation reorganize and new rolls appear.

---

## 61. 3D Ising Model (`ising_3d`)

- **Category**: Statistical
- **Render mode**: DrawList (auto-rotating 3D projected `10 x 10 x 10` spin lattice: amber `+1` spins, blue `-1` spins, depth-scaled circles)

### Governing Equations

```text
3D cubic-lattice Ising Hamiltonian on periodic 10 x 10 x 10 lattice (N = 1000 spins, 6 neighbors):
  H = -J sum_<ij> s_i s_j - h sum_i s_i,   s_i in {+1, -1}

Single-spin flip energy change:
  dE = 2 s_i (J sum_{nn} s_j + h)

Metropolis acceptance probability:
  P(flip) = min(1, exp(-dE / (T * J)))

Critical temperature (infinite 3D cubic lattice, J = 1, h = 0):
  T_c ≈ 4.51 J / k_B
```

### Numerical Method

- **Lattice**: Fixed `10 x 10 x 10` periodic cubic lattice (`L = 10`, `N3 = 1000`), 6 nearest neighbors per spin.
- **Monte Carlo stepping**: `sweeps` (`1..10`, default `4`) full sweeps per frame; each sweep attempts `N3 = 1000` random-site spin flips with `beta = 1 / (T * J)`, accepting when `dE <= 0` or `rng < exp(-beta * dE)`.
- **Observables**: Magnetization per spin `m = (1/N3) sum s_i`, energy per spin `e = (-J sum s_i s_j / 2 - h sum s_i) / N3`, and domain/minority fraction `min(n_up, n_down) / N3`, alongside the rotating projection angle.
- **Rendering**: 3D perspective projection of the `10 x 10 x 10` lattice with slowly rotating yaw (`angle += 0.004 * dt * 60 * time_scale`) and depth-scaled circle sizes and alpha (`0.55`).
- **Stability & accuracy**: Metropolis obeys detailed balance for any `T > 0`; 3D exhibits a true continuous ferromagnetic phase transition near `T_c ≈ 4.51 J`, with finite-size rounding on `L = 10`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `temperature` | Temperature | 0.5..8.0 (step 0.05) | 4.5 | T |
| `coupling` | Coupling J | 0.2..3.0 (step 0.05) | 1.0 | J |
| `field` | External Field | -2.0..2.0 (step 0.05) | 0.0 | h |
| `sweeps` | Sweeps / Frame | 1..10 (step 1) | 4 | sweeps/f |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `seed` triggers `reset()`.

### Presets

- **Ferromagnetic Order** (`ferromagnetic`): All spins `+1`, `temperature = 2.0`. Low-temperature ordered phase with `Magnetization ≈ +1`.
- **Near Critical Point** (`critical`): Random spins, `temperature = 4.51`. Fluctuating critical phase near `T_c ≈ 4.51 J`.
- **Paramagnetic** (`paramagnetic`): Random spins at high temperature. Unordered phase with `Magnetization ≈ 0` and `Domain Fraction ≈ 0.5`.
- **Domain Wall** (`domain_wall`): `+1` on `x < L/2`, `-1` on `x >= L/2`. Planar interface between opposite ferromagnetic domains.
- **Thermal Quench** (`quench`): Random spins quenched to `temperature = 1.5`. Shows rapid domain coarsening toward ordered domains.

### Metrics

- **Magnetization**: Signed mean spin `m = (1/N3) sum s_i` in `[-1, +1]` (primary metric).
- **Energy per Spin**: Mean energy `H / N3`.
- **Domain Fraction**: Minority spin fraction `min(n_up, n_down) / N3` (0 fully ordered, 0.5 disordered).
- **Steps**: Cumulative single-spin Monte Carlo trials (`sweeps * N3` per step).

### Interaction Tips

- **Left-click**: Flips a `2 x 2 x 2` block of spins around the projected cursor location and recomputes observables.
- **Mouse wheel**: Unused.

### Experiments

- Heat **Ferromagnetic Order** (`T = 2.0`) gradually through **Near Critical Point** (`T = 4.51`) toward high `T`: watch `Magnetization` collapse toward zero and `Domain Fraction` climb toward `0.5`.
- Run **Thermal Quench** (`T = 1.5` from random init) and track how `Domain Fraction` decreases while `|Magnetization|` grows as domains coarsen.
- In **Domain Wall**, apply a small `field` (`±0.2`) and watch the interface drift as the favored spin phase expands.
- Scale `coupling` from `0.2` to `3.0` at fixed `temperature = 4.5` and verify that the transition is governed by the ratio `T / J`.

---

## 62. Lotka–Volterra Predator–Prey (`lotka_volterra`)

- **Category**: Complex Systems
- **Render mode**: DrawList (phase-space portrait `(prey, predators)` with axes, fading trajectory, current-state marker)

### Governing Equations

```text
Coupled Lotka–Volterra ODEs:
  dx/dt = alpha * x - beta * x * y
  dy/dt = delta * x * y - gamma * y
  where x = prey, y = predators

Non-trivial equilibrium and conserved quantity (when alpha, beta, gamma, delta > 0):
  x* = gamma / delta,   y* = alpha / beta
  H(x, y) = delta * x - gamma * ln(x) + beta * y - alpha * ln(y) = const
```

### Numerical Method

- **Integrator**: Classical RK4 on `(prey, pred)` with 8 substeps per frame (`h = min(dt * time_scale * 2 / 8, 0.02)`), populations clamped to `[0.01, 200.0]`.
- **History & trails**: Phase-space trail keeps the last 2,000 states; time histories (`prey_hist`, `pred_hist`) retain 300 samples.
- **Stability & accuracy**: Closed periodic orbits conserve `H(x, y)` up to RK4 truncation error; setting `pred0` or `prey0` triggers `reset()`.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | classic, stable, damped, outbreak, harvest | classic | — |
| `alpha` | Prey Growth α | 0.1..3.0 (step 0.05) | 1.0 | 1/s |
| `beta` | Predation β | 0.05..2.0 (step 0.05) | 0.4 | — |
| `gamma` | Predator Death γ | 0.05..2.0 (step 0.05) | 0.5 | 1/s |
| `delta` | Predator Growth δ | 0.02..1.5 (step 0.02) | 0.2 | — |
| `prey0` | Initial Prey | 0.5..30.0 (step 0.5) | 10.0 | — |
| `pred0` | Initial Predators | 0.5..30.0 (step 0.5) | 5.0 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Classic Cycles** (`classic`): `alpha = 1.0, beta = 0.4, gamma = 0.5, delta = 0.2`, `prey0 = 10, pred0 = 5`. Closed neutral cycles around `(2.5, 2.5)`.
- **Stable Equilibrium** (`stable`): `prey0 = 2.5, pred0 = 2.5` near the equilibrium `(gamma/delta, alpha/beta)`.
- **Damped Spiral** (`damped`): Higher predation/death rates converging toward the fixed point.
- **Prey Outbreak** (`outbreak`): High initial prey with low predator count producing large boom-bust swings.
- **Harvesting** (`harvest`): Increased predator mortality / altered growth rates illustrating population decline.

### Metrics

- **Prey**: Current prey population `x` (primary metric).
- **Predators**: Current predator population `y`.
- **Steps**: Number of integration steps executed.

### Interaction Tips

- **Left-click**: Teleports `(prey, pred)` to cursor coordinates mapped across `[0.5, 30] x [0.5, 30]`.
- **Mouse wheel**: Unused.

### Experiments

- Compare **Classic Cycles** with **Stable Equilibrium**: why does starting exactly at `(gamma/delta, alpha/beta)` freeze the orbit, while any offset traces a closed loop?
- Change `prey0` and `pred0` along the same initial energy contour `H(x, y)` and verify the phase portrait overlays the same loop.
- Shift `alpha` or `beta` mid-run to test whether the equilibrium point `(gamma/delta, alpha/beta)` moves as predicted.

---

## 63. Chua's Circuit (`chua_circuit`)

- **Category**: Chaos
- **Render mode**: DrawList (auto-rotating 3D perspective projection of the `(x, y, z)` attractor trail with current-state marker)

### Governing Equations

```text
Chua's circuit dimensionless equations:
  dx/dt = alpha * (y - x - f(x))
  dy/dt = x - y + z
  dz/dt = -beta * y

Piecewise-linear Chua diode:
  f(x) = m1 * x + 0.5 * (m0 - m1) * (|x + 1| - |x - 1|)

Phase-space divergence in each linear region:
  div F = -alpha * (1 + m) - 1   (negative: volume contracting)
```

### Numerical Method

- **Integrator**: RK4 on `(x, y, z)` with 12 substeps per frame (`h = min(dt * time_scale * 3 / 12, 0.01)`), state clamped to `[-20, 20]`.
- **Projection**: 3D rotated perspective projection with slowly rotating yaw (`angle += 0.002` per step); trail capped at `trail_length` points (`50..2000`).
- **Stability & accuracy**: RK4 with `h <= 0.01` resolves the fast switching across the piecewise-linear breakpoints `|x| = 1`; too-large `alpha`/`beta` or coarse steps can produce orbit drift.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Preset | double_scroll, single_scroll, periodic, funnel, chaos_2 | double_scroll | — |
| `alpha` | Alpha | 5.0..20.0 (step 0.1) | 15.6 | — |
| `beta` | Beta | 10.0..40.0 (step 0.5) | 28.0 | — |
| `m0` | Slope m0 | -2.0..-0.2 (step 0.05) | -1.143 | — |
| `m1` | Slope m1 | -1.0..-0.01 (step 0.02) | -0.714 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `trail_length` | Trail Length | 50..2000 (step 50) | 800 | steps |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Double Scroll** (`double_scroll`): Canonical `alpha = 15.6, beta = 28.0, m0 = -1.143, m1 = -0.714`. Two-lobe double-scroll chaotic attractor.
- **Single Scroll** (`single_scroll`): Parameters tuned to a single spiral scroll.
- **Periodic Orbit** (`periodic`): Parameters yielding a closed limit cycle.
- **Funnel** (`funnel`): Funnel-type chaotic attractor.
- **Alternate Chaos** (`chaos_2`): Alternative chaotic parameter regime.

### Metrics

- **x / y / z**: Current phase-space coordinates (primary metric: `x`).
- **Steps**: Number of RK4 steps executed.

### Interaction Tips

- **Left-click**: Perturbs the state (`x += 0.2, z += 0.2`) to kick the trajectory onto the other scroll or out of a periodic window.
- **Mouse wheel**: Unused.

### Experiments

- Load **Double Scroll** and watch the trajectory spiral around `x < 0` and `x > 0` scrolls, switching unpredictably between lobes.
- Sweep `alpha` between `5` and `20` and `beta` between `10` and `40`: locate where chaos collapses to a periodic orbit.
- Left-click repeatedly on **Periodic Orbit** to inject a perturbation and observe whether the trajectory stays on the limit cycle or escapes into chaos.

---

## 64. Coupled Pendulum Chain (`coupled_pendulums`)

- **Category**: Mechanics
- **Render mode**: DrawList (linear array of hanging pendulums with pivot dots, velocity-scaled bobs, and connecting spring lines)

### Governing Equations

```text
Chain of N coupled pendulums (free ends use zero-gradient boundary theta_0 = theta_1):
  theta_i'' = -(g / L) sin(theta_i) + kappa * (theta_{i-1} - 2 theta_i + theta_{i+1}) - gamma * theta_i'

Total energy:
  E = sum_i [ 0.5 * omega_i^2 + g * (1 - cos(theta_i)) ]

Small-angle dispersion relation (periodic / fixed chain):
  omega_k^2 = g / L + 4 kappa sin^2(k / 2)
```

### Numerical Method

- **Integrator**: Semi-implicit (symplectic) Euler with 4 substeps per frame (`h = min(dt * time_scale / 4, 0.01)`), updating `omega_i += h * acc_i` then `theta_i += h * omega_i`.
- **Initialization modes**: `fundamental` (`sin(pi f)`), `second` (`sin(2 pi f)`), `beat` (first half displaced by `amplitude`, second half zero), `localized` (Gaussian packet at `i = n/4`), `random` (uniform `[-amp, +amp]`).
- **Stability & accuracy**: Symplectic Euler keeps energy bounded at `damping = 0`; `h <= 0.01` resolves the fastest normal mode.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Preset | fundamental, second, beat, localized, random | beat | — |
| `count` | Pendulum Count | 8..48 (step 1) | 24 | — |
| `coupling` | Coupling κ | 0.0..1.0 (step 0.02) | 0.2 | — |
| `gravity` | Gravity | 1.0..15.0 (step 0.5) | 9.81 | m/s² |
| `damping` | Damping | 0.0..0.3 (step 0.005) | 0.01 | 1/s |
| `amplitude` | Initial Amplitude | 1..60 (step 1) | 15 | ° |
| `initial_mode` | Initial Mode | fundamental, second, beat, localized, random | beat | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `count`, `amplitude`, `initial_mode`, or `seed` triggers `reset()`.

### Presets

- **Fundamental Mode** (`fundamental`): Half-sine profile `sin(pi i/(n-1))`; all pendulums swing in phase.
- **Second Mode** (`second`): `sin(2 pi i/(n-1))` profile with a central node and opposite-phase halves.
- **Energy Beat** (`beat`): Left half displaced, right half at rest; energy sloshes back and forth between halves.
- **Localized Wavepacket** (`localized`): Gaussian displacement packet near `i = n/4` disperses along the chain.
- **Random Phases** (`random`): Seeded random initial angles.

### Metrics

- **Total Energy**: Sum of kinetic and potential energies across all pendulums (primary metric).
- **Max Angle**: Maximum `|theta_i|` in radians.
- **Steps**: Integration steps executed.

### Interaction Tips

- **Left-click**: Adds an angular-velocity impulse `omega[i] += 2.0` to the pendulum nearest the cursor's x-coordinate.
- **Mouse wheel**: Unused.

### Experiments

- Compare **Fundamental Mode** and **Second Mode**: verify the second mode oscillates at roughly twice the fundamental frequency and preserves a central node.
- Run **Energy Beat** and watch energy transfer from the left half to the right half and back; vary `coupling` to see the beat period change.
- Launch **Localized Wavepacket** and observe dispersive spreading along the chain; set `damping = 0` and check that `Total Energy` stays conserved.

---

## 65. Izhikevich Spiking Network (`izhikevich_network`)

- **Wave 35 status**: Full implementation completed in Wave 35.
- **Category**: Neuroscience
- **Render mode**: DrawList (`10 x 10` grid of 100 neuron circles colored by membrane potential and excitatory/inhibitory type, bright flash on spike)

### Governing Equations

```text
Izhikevich neuron model (v in mV, u recovery variable):
  dv/dt = 0.04 v^2 + 5 v + 140 - u + I(t)
  du/dt = a (b v - u)
  if v >= 30 mV:  v <- c,  u <- u + d  (spike reset)

Network input:
  I(t) = input_current + noise_i,   noise_i ~ Uniform(-noise, +noise)
Synaptic coupling on spike:
  v_j <- clamp(v_j + 2 * coupling * (+1 excitatory / -1 inhibitory), -90, 40)
```

### Numerical Method

- **Network**: Fixed `N = 100` neurons; `excitatory_ratio` of them use regular-spiking parameters (`a = 0.02, b = 0.2, c = -65 + 15 r, d = 8 - 6 r`), inhibitory neurons use fast-spiking parameters (`a = 0.02 + 0.08 r, b = 0.25 - 0.05 r, c = -65, d = 2`).
- **Integrator**: Explicit Euler with step `0.5` (`dt` ignored; `time_scale` is stored as a parameter); spikes decay via `spikes[i] *= 0.9` each step, and fired neurons add all-to-all excitatory/inhibitory current to all other neurons.
- **Stability & accuracy**: `v` is clamped to `[-90, 40]` and reset at `30 mV`; `input_current`, `noise`, and `coupling` scale firing rate and synchronization.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `excitatory_ratio` | Excitatory Ratio | 0.5..0.95 (step 0.05) | 0.8 | — |
| `input_current` | Input Current | 0.0..15.0 (step 0.5) | 5.0 | — |
| `noise` | Noise | 0.0..5.0 (step 0.1) | 1.0 | — |
| `coupling` | Synaptic Coupling | 0.0..2.0 (step 0.05) | 0.5 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

Changing `seed` triggers `reset()`.

### Presets

- **Tonic Spiking** (`tonic_spiking`): Regular sustained spiking across excitatory neurons.
- **Synchronized Burst** (`synchronized_burst`): Strong coupling and drive producing population-wide synchronous bursts.
- **Asynchronous** (`asynchronous`): Higher noise / lower coupling producing irregular independent firing.
- **Chattering** (`chattering`): Bursting clusters with rapid spike packets.
- **Fast Spiking** (`fast_spiking`): Inhibitory and fast-spiking regime with high firing rates.

### Metrics

- **Firing Rate**: Fraction of neurons that spiked on the latest step (`fired / N`, primary metric).
- **Sync Index**: Recent synchronized spike fraction `min(1, 2 * frac(spikes > 0.5))`.
- **Mean Voltage**: Population mean membrane potential in mV.
- **Steps**: Network integration steps executed.

### Interaction Tips

- **Left-click**: Forces the nearest neuron (`i = floor(x / width * N)`) to spike (`v[i] = 30.0`), triggering its synaptic projection.
- **Mouse wheel**: Unused.

### Experiments

- Compare **Tonic Spiking** and **Synchronized Burst** while varying `coupling` from `0.0` to `2.0`: identify the coupling threshold where population activity locks into synchronous bursts.
- Sweep `input_current` from `0` to `15` and track `Firing Rate` and `Mean Voltage`.
- Raise `noise` toward `5.0` on **Synchronized Burst** and observe desynchronization (`Sync Index` drops).
- Left-click a single neuron during **Asynchronous** firing and watch the perturbation ripple through its connected population.

---

## 66. Three-Body Problem (`three_body`)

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

- **Integrator**: Symplectic Euler (kick then drift) with 8 substeps per frame (`h = min(dt * time_scale * 1.5 / 8, 0.005)`), double-precision state.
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

### Experiments

- Load **Figure-Eight Choreography** and compare `Energy` stability at default `softening = 0.05` vs `softening = 0.01` and `0.3`: identify where softening distorts the periodic orbit.
- Run **Lagrange Triangle** and vary `m1`, `m2`, `m3` away from equal masses: watch the equilateral orbit destabilize into chaotic motion.
- Load **Pythagorean Problem** (`burrau`): track how the `3-4-5` masses approach, exchange momentum, and eject one body while `Energy` remains conserved.
- Use **Hierarchical Binary** and left-click to kick body 1: test how small perturbations destabilize the outer orbit or alter binary eccentricity.

---

## 67. FitzHugh–Nagumo Excitable Medium (`fitzhugh_nagumo`)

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

### Experiments

- Load **Traveling Action Potential** and raise `diffusion` from `0.05` to `1.0`: observe how wavefront speed increases with `D`.
- Load **Spiral Wave** and change `epsilon` from `0.08` to `0.02`: watch the spiral period lengthen and the core meander.
- In **Traveling Action Potential**, right-drag a refractory band (`w = 1.5`) ahead of the wave: verify the wave blocks or bends around the refractory zone.
- Switch to **Depressed / Refractory** and left-click to fire a pulse: explain why the wave fails to propagate until `w` decays.

---

## 68. Mandelbulb Fractal (`mandelbulb`)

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

### Experiments

- Load **Classic Mandelbulb** (`p = 8`) and sweep `power` from `8.0` to `3.0` and `2.0`: observe how the fractal lobes transform and symmetries change.
- Compare **High Detail** (`iterations = 12`) vs `iterations = 3` at fixed `power = 8.0`: watch fine ridges appear as `Mean Iterations` rises.
- Rotate `light_angle` from `45°` to `180°` and compare shading shadows across the bulb surface.
- Switch `view_mode` between `shaded`, `orbit`, and `depth` on **Satellite Bulb**: explain what each visual encoding reveals about the underlying distance estimator.


---

## 69. Rössler Attractor (`rossler_attractor`)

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

### Experiments

- Load **Classic Rössler** and watch `z` spike each time the trajectory completes a spiral loop; compare spike spacing in **Period Doubling** (`c = 4.0`) vs **Funnel Chaos** (`c = 14.0`).
- Sweep `c` from `2.5` to `6.5` at fixed `a = b = 0.2`: locate the transition from periodic orbit (period-1/2/4) to banded chaos.
- In **Classic Rössler**, left-click repeatedly to perturb `(x, z)`: explain why the trajectory relaxes back onto the same attractor but with different spike timing.

---

## 70. Rayleigh–Taylor Instability (`rayleigh_taylor`)

- **Wave 35 status**: Full implementation completed in Wave 35.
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

### Experiments

- Compare **Single-Mode Mushroom** vs **Multi-Mode Fingers**: watch how the interface perturbation wavelength selects the number of rising bubbles and `Mixing Fraction` growth rate.
- Raise `atwood` from `0.1` to `0.95` at fixed `gravity = 1.0`: measure how the buoyancy forcing `g * A` accelerates growth and sharpens spikes.
- Sweep `viscosity` from `0.005` to `0.2` and `diffusion` from `0.001` to `0.05`: observe how dissipation damps fine fingers and slows the rise in `Mixing Fraction`.

---

## 71. 2D Maxwell FDTD (`maxwell_2d`)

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

### Experiments

- Run **Double Slit Interference** and sweep `frequency` from `6.0` to `30.0`: watch fringe spacing tighten as wavelength shrinks.
- In **Dielectric Lens**, right-drag a convex lens shape with `epsilon_obs = 6.0` and focus a Gaussian pulse from the left; compare focal distance against a flat slab.
- Switch to `view_mode = hy` and `energy` in **Waveguide** and **Resonant Cavity**: observe standing-wave nodes and `Field Energy` fluctuations as cavity modes build up.

---

## 72. Orbital Resonances (`orbital_resonance`)

- **Category**: Gravity
- **Render mode**: DrawList (Sun, planet, asteroid particles and orbital trails; `copper` palette)

### Governing Equations

```text
Circular restricted three-body problem (heliocentric rotating/indirect frame):
  r'' = -GM_sun r / |r|^3 + GM_p [ (r_p - r) / |r_p - r|^3 - r_p / R_p^3 ]

Planet orbit (exact circular):
  R_p = planet_radius,  omega_p = sqrt(1 / R_p^3),  v_p = sqrt(1 / R_p)
Asteroid initialization:
  v = sqrt(1 / r), tangent to circular orbit
```

### Numerical Method

- **Integrator**: Symplectic kick-drift Euler with 4 substeps per frame (`h = min(dt * time_scale * 0.6 / 4, 0.02)`). The planet advances analytically by `ang = omega_p * h` each substep.
- **Forces**: Solar gravity `-r / |r|^3` plus direct planet attraction and the indirect acceleration `-GM_p r_p / R_p^3` (keeps the Sun–planet barycenter frame consistent).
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

### Experiments

- Load **Kirkwood Gaps** and increase `planet_mass` from `0.0005` to `0.01`: watch gap widths and chaos grow as planetary perturbations strengthen.
- Run **Trojan Clouds** and sweep `planet_mass`: compare libration stability around `L4` at low vs high planet mass.
- Load **Plutinos (3:2)** and compare asteroid clustering at `r ≈ 3.9` against a uniform **Scattered Disk**.
- Left-click at different radii to reposition the planet and observe how the 2:1, 3:2, and 3:1 resonance radii shift.

---

## 73. FPU Nonlinear Chain (`fpu_chain`)

- **Category**: Mechanics
- **Render mode**: DrawList (128-mass chain polyline with strain-scaled nodes, kinetic/potential energy bar)

### Governing Equations

```text
1D Fermi–Pasta–Ulam–Tsingou lattice (N = 128 masses, fixed ends q_0 = q_127 = 0):
  q_i'' = (q_{i+1} - 2 q_i + q_{i-1})
        + alpha * [(q_{i+1} - q_i)^2 - (q_i - q_{i-1})^2]
        + beta  * [(q_{i+1} - q_i)^3 - (q_i - q_{i-1})^3]

Energy density (per bond):
  PE = 0.5 dr^2 + (alpha / 3) dr^3 + (beta / 4) dr^4,   KE = 0.5 sum_i v_i^2
Recurrence correlation:
  R = (q . q0) / (|q| |q0|)
```

### Numerical Method

- **Integrator**: Symplectic velocity Verlet with up to 16 substeps per frame (`h = min(dt * time_scale / nsub, 0.015)`), optional linear damping `(1 - damping * h)` applied during velocity kicks.
- **Boundaries**: Fixed ends `q[0] = q[127] = 0`, `v[0] = v[127] = 0`.
- **Stability & accuracy**: Fixed ends and symplectic integration conserve total energy to `< 5%` drift at zero damping; weak nonlinearity yields quasi-periodic energy sharing and Fermi's recurrence (`Recurrence` returns near `1.0`).

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | alpha_chain, beta_chain, localized_packet, thermal, recurrence | alpha_chain | — |
| `alpha` | Quadratic Nonlinearity | 0.0..1.0 (step 0.01) | 0.25 | — |
| `beta` | Quartic Nonlinearity | 0.0..1.0 (step 0.01) | 0.0 | — |
| `damping` | Damping | 0.0..0.05 (step 0.001) | 0.0 | — |
| `time_scale` | Time Scale | 0.1..3.0 (step 0.1) | 1.0 | — |
| `view_mode` | View Mode | displacement, velocity, energy | displacement | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Alpha FPU** (`alpha_chain`): `alpha = 0.25, beta = 0.0`, fundamental sine mode `sin(pi i / 127) * 0.8`.
- **Beta FPU** (`beta_chain`): `alpha = 0.0, beta = 0.3`, fundamental sine mode `sin(pi i / 127) * 0.6`.
- **Localized Wavepacket** (`localized_packet`): `alpha = 0.25, beta = 0.05`, Gaussian displacement and velocity pulse centered at `i = 64`.
- **Thermalized Bath** (`thermal`): `alpha = 0.25, beta = 0.1`, seeded random initial displacements and velocities in `[-0.5, 0.5]`.
- **Fermi Recurrence** (`recurrence`): `alpha = 0.25, beta = 0.15`, strong fundamental sine mode `sin(pi i / 127) * 0.8`.

### Metrics

- **Recurrence**: Normalized overlap `q . q0 / (|q| |q0|)` with initial displacement (primary metric).
- **Total Energy / Kinetic Energy / Potential Energy**: Instantaneous mechanical energy terms.
- **Energy Drift**: Relative energy change from reset baseline (%).
- **Max Displacement**: Maximum `|q_i|` across the chain.
- **Steps**: Integration steps executed since reset.

### Interaction Tips

- **Left-click**: Applies a localized velocity kick across up to 5 neighboring sites, scaled by vertical click offset from center.
- **Mouse wheel**: Unused.
- Switch `View Mode` between `displacement`, `velocity`, and `energy` to inspect normal-mode energy sharing.

### Experiments

- Load **Alpha FPU** and run until `Recurrence` dips and returns toward `1.0`: observe Fermi's recurrence of mode energy in the weakly nonlinear chain.
- Compare **Alpha FPU** (`beta = 0`) with **Beta FPU** (`beta = 0.3`): see how quartic nonlinearity changes the timescale of energy equipartition.
- Load **Thermalized Bath** and raise `damping` to `0.02`: watch `Total Energy` and `Energy Drift` decay smoothly.
- Left-click at different positions in **Localized Wavepacket** to inject asymmetric momentum and watch dispersive spreading.

---

## 74. Discrete Quantum Walk (`quantum_walk`)

- **Category**: Quantum
- **Render mode**: DrawList (256-site probability/phase histogram with mean-position marker)

### Governing Equations

```text
1D discrete-time quantum walk on N = 256 sites with two-component coin state (|L>, |R>):
  |psi(t+1)> = S (I (x) C(theta)) |psi(t)>
  C(theta) = [[cos theta, sin theta], [sin theta, -cos theta]]
  S |x, L> = |x - 1, L>,   S |x, R> = |x + 1, R>

Initial state: (|L> + i |R>)/sqrt(2) centered at x = 128 (or Gaussian of width initial_width)
Decoherence: random phase kick phi ~ U(-4 pi d, 4 pi d) per site per step
```

### Numerical Method

- **Stepping**: 1..8 discrete steps per frame (`n = clamp(round(dt * 60 * time_scale), 1, 8)`). Each step applies the 2x2 coin rotation, shifts left/right amplitudes along the 256-site line with absorbing boundaries, and applies optional site-wise dephasing.
- **Diagnostics**: Exact norm, mean position, RMS spread `sigma`, peak probability, inverse participation ratio (`1 / IPR`), and Shannon entropy.
- **Stability & accuracy**: With `decoherence = 0`, the coin and shift operators are strictly unitary (`Norm` stays `1.0` to `< 0.05` drift), yielding ballistic spreading `sigma ~ t`. Turning on decoherence suppresses interference and restores diffusive `sqrt(t)` spreading.

### Controls

| Key | Label | Range | Default | Unit |
|---|---|---|---|---|
| `preset` | Scenario | hadamard_ballistic, grover_coin, localized, decoherent, wide_packet | hadamard_ballistic | — |
| `coin_angle` | Coin Angle | 0.0..1.57 (step 0.01) | 0.785 | rad |
| `decoherence` | Decoherence | 0.0..0.3 (step 0.005) | 0.0 | — |
| `initial_width` | Initial Width | 0.0..20.0 (step 0.5) | 0.0 | sites |
| `time_scale` | Time Scale | 0.25..4.0 (step 0.25) | 1.0 | — |
| `view_mode` | View Mode | probability, phase | probability | — |
| `seed` | Seed | 1..9999 (step 1) | 1337 | — |

### Presets

- **Hadamard Ballistic** (`hadamard_ballistic`): `coin_angle = pi/4` (Hadamard coin), `decoherence = 0`, delta initial state; two ballistic outer fronts.
- **Grover Coin** (`grover_coin`): `coin_angle ≈ 0.98 * pi/2` (Grover-like coin), `decoherence = 0`.
- **Localized (Zeno-like)** (`localized`): `coin_angle = 0.001`, `decoherence = 0`; minimal coin mixing traps probability near the origin.
- **Dephased / Classical-like** (`decoherent`): `coin_angle = pi/4`, `decoherence = 0.12`; dephasing destroys interference and yields diffusive spreading.
- **Wide Gaussian Packet** (`wide_packet`): `coin_angle = pi/4`, `decoherence = 0`, `initial_width = 8.0`.

### Metrics

- **Spread (σ)**: RMS spatial width of `|psi(x)|^2` (primary metric).
- **Mean Position**: Probability-weighted center of the walk.
- **Norm**: Total probability `sum |psi|^2` (starts at `1.0`).
- **Peak Probability / Inverse IPR / Entropy**: Localization and mixing diagnostics.
- **Steps**: Discrete walk steps executed.

### Interaction Tips

- **Left-click**: Moves the initial packet center to the clicked lattice site and resets the walk.
- **Mouse wheel**: Unused.
- Switch `View Mode` between `probability` (bar height) and `phase` (complex phase colouring).

### Experiments

- Run **Hadamard Ballistic** and track `Spread (σ)` vs `Steps`: verify `sigma ~ t` rather than classical `sqrt(t)`.
- Switch to **Dephased / Classical-like** (`decoherence = 0.12`) and compare `Spread (σ)` growth; observe the transition from ballistic to diffusive spreading.
- Compare **Hadamard Ballistic** with **Localized (Zeno-like)** (`coin_angle = 0.001`) and **Grover Coin** to see how coin angle shapes the wavefront peaks.
- Click different positions on the canvas to re-center the walk and observe boundary reflection/truncation near the 256-site edges.
