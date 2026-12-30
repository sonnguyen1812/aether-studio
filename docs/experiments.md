# Aether Guided Experiments and Challenges

A set of 25 guided investigations across the 17 registered simulations in `aether-core`.
Each entry specifies the target simulation and preset, the controls to modify, a reproducible
step-by-step procedure, the quantities to measure or observe, the governing physics and
numerical mechanics, and a follow-up question.

Notes on current build status:
- Experiments 1–21 target implemented simulations with live controls, presets, and metrics.
- Simulations `kuramoto`, `rayoptics`, `dla`, and `orbital3d` (Experiments 22–25) are
  currently registered as placeholders (`Pending implementation`) in `crates/aether-core/src/sims/`.
  Their entries define canonical experiments for the intended models once controls and presets
  are implemented.

---

## 1. N-Body Gravity (`nbody`)

### Experiment 1: Choreography Breakdown Under Coarse Stepping and Softening
- **Simulation / Preset**: `nbody` — Figure-8 Three-Body (`figure_eight`)
- **Parameters to Change**: `dt` (Time Step), `softening` (Softening ε), `gravity` (Gravity G)
- **Procedure**:
  1. Load `figure_eight` and let one full period play at default `dt = 0.004`, `ε = 0.1`.
  2. Record `Energy Drift` and the periodic trail shape; verify the three bodies trace the figure-8 without ejection.
  3. Reset and raise `dt` to `0.02`, then to `0.04`. Note the step at which the orbit destabilizes.
  4. Restore `dt = 0.004`, lower `softening` to `0.01`, and run again.
- **What to Measure / Observe**: `Energy Drift` (%), `Total E`, and whether trails remain closed after several orbits.
- **Physics / Math**: Symplectic kick-drift-kick leapfrog has bounded energy error only when `dt` resolves the fastest orbital frequency and `ε` does not over-soften close approaches. Too-large `dt` injects secular phase and energy error; too-small `ε` creates stiff `1/(r^2 + ε^2)^{3/2}` forces near close passes.
- **Follow-up Question**: Does halving `dt` reduce `Energy Drift` at the same rate as increasing `softening` at fixed `dt`, and why do the two remedies differ in phase error?

### Experiment 2: Barnes-Hut Opening Angle vs Force Accuracy
- **Simulation / Preset**: `nbody` — Galaxy Collision (`galaxy_collision`)
- **Parameters to Change**: `theta` (Barnes-Hut θ), `dt` (Time Step)
- **Procedure**:
  1. Load `galaxy_collision` with default `count = 260`, `dt = 0.008`, `theta = 0.55`.
  2. Run for a fixed number of `Steps` (e.g., 1000) and note `Energy Drift` and the tidal-tail morphology.
  3. Reset and repeat at `theta = 0.1`, then at `theta = 1.2` (keeping `dt` fixed).
  4. Compare total energy and tail structure across the three runs.
- **What to Measure / Observe**: `Energy Drift` (%), `Kinetic E`, `Potential E`, and symmetry/thickness of tidal tails.
- **Physics / Math**: For `N > 32`, tree nodes replace distant groups by center-of-mass monopoles when `w^2 < θ^2 r^2`. Larger `θ` speeds up evaluation but underestimates quadrupole and local forces, introducing non-conservative force errors and artificial heating or cooling.
- **Follow-up Question**: At `theta = 1.2`, is the energy drift predominantly positive (heating) or negative, and what does that indicate about the force approximation?

### Experiment 3: Keplerian Orbits Under Perturbed Gravity
- **Simulation / Preset**: `nbody` — Solar System (`solar_system`)
- **Parameters to Change**: `gravity` (Gravity G), `count` (Bodies), `show_vectors` (Velocity Vectors)
- **Procedure**:
  1. Load `solar_system` at default `G = 1.0`, `count = 60`, `dt = 0.008`, `trail_length = 80`.
  2. Confirm planets follow near-circular Keplerian orbits (`v = sqrt(G M / r)`).
  3. Reset and lower `Gravity G` to `0.9`, then raise it to `1.1`.
  4. Toggle `Velocity Vectors` on to watch radial and tangential speed changes at perihelion/aphelion.
- **What to Measure / Observe**: `Energy Drift` (%), orbit eccentricity, and whether outer planets escape or spiral inward.
- **Physics / Math**: Initial circular speeds are tuned for `G = 1.0`. Reducing `G` makes `v > sqrt(GM/r)` (above circular speed, potentially unbound if `v >= sqrt(2GM/r)`); increasing `G` makes `v < sqrt(GM/r)`, yielding elliptical orbits with reduced semi-major axis.
- **Follow-up Question**: At what fractional change in `G` does the outermost planet cross the escape energy `E >= 0`?

---

## 2. Lattice Boltzmann Fluid (`fluid`)

### Experiment 4: Laminar-to-Unsteady Wake Transition in a Vortex Street
- **Simulation / Preset**: `fluid` — Karman Vortex Street (`karman`)
- **Parameters to Change**: `omega` (Relaxation ω), `barrier` (Obstacle / Barrier), `view` (Field View)
- **Procedure**:
  1. Load `karman` at default `omega = 1.72`, `barrier = true`, `view = curl`.
  2. Observe alternating vortex shedding downstream of the cylinder.
  3. Sweep `omega` downward from `1.72` to `1.0`, then `0.6`, letting the field settle at each step.
  4. Toggle `barrier` off and compare the wake.
- **What to Measure / Observe**: `Viscosity ν`, `Reynolds Re`, `Max Speed`, and presence/period of alternating vortices in `curl` view.
- **Physics / Math**: Kinematic viscosity is `ν = (1/ω - 1/2) / 3`, and reported `Re ≈ 0.1 ny / ν`. Lowering `ω` increases `ν`, reducing `Re` until viscous diffusion suppresses periodic von Kármán shedding (typically below `Re ~ 40–50` in cylinder flow). Removing the obstacle removes boundary-layer separation and the shedding source.
- **Follow-up Question**: What approximate `Re` marks the onset of visible shedding in this grid, and how does grid resolution (`ny`) shift it?

### Experiment 5: Buoyancy-Driven Plume Instability
- **Simulation / Preset**: `fluid` — Thermal Plume (`plume`)
- **Parameters to Change**: `buoyancy` (Buoyancy), `dye` (Dye Injection), `omega` (Relaxation ω)
- **Procedure**:
  1. Load `plume` (`buoyancy = 0.02`, `view = dye`) and observe the rising column.
  2. Lower `buoyancy` to `0.005`; let the flow reach steady state.
  3. Raise `buoyancy` to `0.04` and watch the plume head roll up.
  4. Switch `view` to `curl` and `speed` to inspect the vortex ring and velocity magnitude.
- **What to Measure / Observe**: `Max Speed`, `Mean Speed`, `Total Dye`, and plume head width/mushrooming.
- **Physics / Math**: The body force `u_y -= buoyancy * dye * 0.5` couples scalar dye density to momentum. Stronger buoyancy increases the local Froude/Rayleigh forcing, accelerating shear at the plume edge and triggering Rayleigh-Taylor-like roll-up; higher `ω` (lower `ν`) permits finer vortices before viscous damping smooths them.
- **Follow-up Question**: Why does the rising head broaden laterally as `buoyancy` increases even though the emitter width is fixed?

---

## 3. Wave Interference (`wave`)

### Experiment 6: Double-Slit Fringe Spacing vs Wavelength
- **Simulation / Preset**: `wave` — Double Slit (`double_slit`)
- **Parameters to Change**: `frequency` (Source Freq f), `wave_speed` (Wave Speed c), `damping` (Damping γ)
- **Procedure**:
  1. Load `double_slit` (`c = 150`, `f = 1.4`, `gamma = 0.22`, `boundary = absorbing`).
  2. Observe the radial interference lobes behind the barrier.
  3. Use the mouse wheel or slider to increase `frequency` from `1.4` to `3.0 Hz`, then decrease to `0.6 Hz`.
  4. Reset and vary `wave_speed` between `80` and `240` at fixed `f`.
- **What to Measure / Observe**: `Wavelength` (`c / f`), `Peak |u|`, `Wave Energy`, and angular separation between adjacent bright lobes.
- **Physics / Math**: The 2D wave equation `∂²u/∂t² + 2γ ∂u/∂t = c² ∇²u + S` gives `λ = c / f`. For slit separation `d` and angle `θ`, constructive interference occurs at `d sin θ = m λ`; increasing `f` shrinks `λ` and narrows fringe spacing, while increasing `c` lengthens `λ` at fixed `f`.
- **Follow-up Question**: At fixed `c = 150`, how does doubling `f` change the number of visible lobes across the right boundary, and does `c / f` predict the ratio?

### Experiment 7: Cavity Eigenmodes and Boundary Reflections
- **Simulation / Preset**: `wave` — Standing Modes (`standing_modes`) and Corner Reflection (`corner_reflection`)
- **Parameters to Change**: `damping` (Damping γ), `boundary` (Boundaries), `source_mode` (Sources), `time_scale` (Time Scale)
- **Procedure**:
  1. Load `standing_modes` (`gamma = 0.02`, reflective walls, `source_mode = none`).
  2. Watch the initial `sin²` centerline strip evolve into standing patterns; set `time_scale = 0.25` to observe slowly.
  3. Set `damping = 0.0` and check whether `Wave Energy` remains roughly constant away from numerical leakage.
  4. Switch to `corner_reflection`, inject one left-click pulse, and trace reflections off two perpendicular walls.
- **What to Measure / Observe**: `Wave Energy` (`0.5 * mean(u²)`), `Peak |u|`, nodal lines, and energy decay rate vs `γ`.
- **Physics / Math**: With reflective (Neumann) boundaries, the box supports discrete spatial eigenmodes `cos(mπx/L) cos(nπy/L)` with frequencies `ω_mn = c π sqrt((m/Lx)² + (n/Ly)²)`. Non-commensurate modes beat; `γ > 0` damps amplitude as `exp(-γ t)` (energy as `exp(-2γ t)`).
- **Follow-up Question**: In `corner_reflection`, where does the reflected pulse focus after bouncing from both walls, and how does the image-source method predict that location?

---

## 4. Double Pendulum Chaos (`pendulum`)

### Experiment 8: Sensitive Dependence and Finite-Time Lyapunov Divergence
- **Simulation / Preset**: `pendulum` — Coupled Pair / Sensitivity (`sensitivity`) and Swarm of 5 (`swarm`)
- **Parameters to Change**: `sensitivity_ghosts` (Ghost Pendulums), `damping` (Damping), `gravity` (Gravity g), `trail_length`
- **Procedure**:
  1. Load `sensitivity` (`m1 = m2 = l1 = l2 = 1.0`, `g = 9.81`, `damping = 0.0`, 4 ghosts at `1e-4`).
  2. Run until `Max Divergence` reaches order `0.1–1.0 m`; record `Time` and `Lyapunov λ`.
  3. Switch to `swarm` (`1e-3` perturbation) and compare how much sooner macroscopic divergence occurs.
  4. Set `damping = 1.0` and note the sign of `Energy Drift` and behavior of `Lyapunov λ`.
- **What to Measure / Observe**: `Total Energy`, `Energy Drift` (%), `Max Divergence` (m), `Lyapunov λ` (`s⁻¹`), and elapsed `Time`.
- **Physics / Math**: The double pendulum is governed by coupled nonlinear Lagrangian equations integrated with RK4 (`h <= 0.004 s`). Small initial perturbations `δ0` grow exponentially as `δ(t) ≈ δ0 exp(λ t)` in chaotic regions; `λ_est = ln(d_max / d_0) / t` saturates once separation reaches `O(l)`. With `damping = 0`, RK4 conserves energy to small drift; with `damping > 0`, energy dissipates and orbits collapse toward rest.
- **Follow-up Question**: If initial separation is increased tenfold (`1e-4` to `1e-3`), by how many seconds earlier does `Max Divergence` hit `0.1 m` compared to `ln(10) / λ`?

---

## 5. Strange Attractors (`lorenz`)

### Experiment 9: Lorenz Fixed Point, Limit Cycle, and Strange Attractor
- **Simulation / Preset**: `lorenz` — Lorenz Butterfly (`lorenz_classic`)
- **Parameters to Change**: `rho` (ρ / c / d), `dt` (Time Step), `auto_rotate`
- **Procedure**:
  1. Load `lorenz_classic` (`σ = 10, ρ = 28, β = 8/3`, `dt = 0.004`). Observe the two-lobe orbit and positive `Lyapunov λ`.
  2. Lower `rho` to `0.5` (below the pitchfork at `ρ = 1`), then to `10` (between `1` and `24.74`).
  3. At `rho = 28`, raise `dt` to `0.02` and compare `Lyapunov λ` and trajectory smoothness.
  4. Turn `auto_rotate` off and drag to inspect the attractor sheet.
- **What to Measure / Observe**: `Position (x, y, z)`, `Speed |v|`, `Divergence` (negative), `Lyapunov λ`, and trail geometry.
- **Physics / Math**: Lorenz equations `dx/dt = σ(y - x)`, `dy/dt = x(ρ - z) - y`, `dz/dt = xy - βz`. For `ρ < 1`, the origin is globally stable; for `1 < ρ < 24.74`, trajectories settle onto stable fixed points `(±√(β(ρ-1)), ±√(β(ρ-1)), ρ-1)`; for `ρ = 28`, the system is chaotic with `λ_1 ≈ 0.906` and constant phase-space contraction `∇·F = -(σ + 1 + β) < 0`.
- **Follow-up Question**: Why does a chaotic attractor with `λ > 0` still exhibit negative divergence, and what does that imply about attractor dimensionality?

### Experiment 10: Period-Doubling Route to Chaos in Rössler
- **Simulation / Preset**: `lorenz` — Rössler Spiral (`rossler_spiral`)
- **Parameters to Change**: `rho` (`c` in Rössler), `sigma` (`a`), `beta` (`b`)
- **Procedure**:
  1. Load `rossler_spiral` (`a = 0.2, c = 5.7, b = 0.2`).
  2. Reset `rho` (`c`) to `2.5`, let the orbit settle, then step upward (`3.5`, `4.0`, `4.2`, `4.5`, `5.0`, `5.7`).
  3. At each step let `trail_length` fill and watch the number of distinct spiral bands.
- **What to Measure / Observe**: `Lyapunov λ`, orbit periodicity (closed loop vs banded chaos), and z-spike interval pattern.
- **Physics / Math**: Rössler equations `dx/dt = -y - z`, `dy/dt = x + ay`, `dz/dt = b + z(x - c)`. As `c` increases, a stable period-1 orbit undergoes period doubling to period-2, 4, ... and eventually chaotic bands via the Feigenbaum cascade, reflected in a transition of `λ` from negative (periodic) to positive (chaotic).
- **Follow-up Question**: Around which `c` values do period-2 and period-4 windows appear, and what happens to `λ` inside a periodic window embedded in chaos?

---

## 6. Reaction-Diffusion (`reaction`)

### Experiment 11: Gray-Scott Pattern Selection Across the F–k Plane
- **Simulation / Preset**: `reaction` — Coral (`coral`), Spots (`spots`), Maze (`maze`), Mitosis (`mitosis`)
- **Parameters to Change**: `feed` (Feed F), `kill` (Kill k), `diffusion_u`, `diffusion_v`, `brush_radius`
- **Procedure**:
  1. Load `coral` (`F = 0.0545, k = 0.062`), let patterns stabilize, and record `B mass` and `Coverage`.
  2. Adjust `kill` down to `0.057` and `feed` to `0.029` (Maze regime); reset if needed to observe full domain.
  3. Compare `spots` (`F = 0.03, k = 0.062`) and `mitosis` (`F = 0.0367, k = 0.0649`).
  4. Paint a fresh B seed (`u = 0.25, v = 0.95`) in an empty region at different `brush_radius`.
- **What to Measure / Observe**: `B mass`, `Peak B`, `Coverage` (%), and spatial wavelength/branching vs isolated spots.
- **Physics / Math**: Gray-Scott `∂u/∂t = Du ∇²u - uv² + F(1 - u)` and `∂v/∂t = Dv ∇²v + uv² - (F + k)v` model an autocatalytic species B consuming feed U and decaying at rate `F + k`. Pattern wavelength and morphology depend on the ratio `Du / Dv` and `(F, k)`: low `k` favors labyrinthine stripes, higher `k` favors isolated spots, and intermediate values produce branching fronts.
- **Follow-up Question**: Keeping `F = 0.03` fixed, between which `k` values does the pattern switch from stripes (maze) to isolated spots?

---

## 7. Charged Particle Plasma (`plasma`)

### Experiment 12: Cyclotron Gyration and E×B Drift Independence of Charge Sign
- **Simulation / Preset**: `plasma` — ExB Drift (`exb`)
- **Parameters to Change**: `e_strength` (Electric Field E), `b_strength` (Magnetic Field B), `charge` (q/m)
- **Procedure**:
  1. Load `exb` (`B = 1.0, E = 0.6, q/m = 1.0`). Observe looping trochoid drift along `+y`.
  2. Set `e_strength = 0`: particles form circular cyclotron orbits; record `Cyclotron r_c` and `Cyclotron ω_c`.
  3. Restore `E = 0.6` and flip `charge` to `-1.0`, then `-2.0`.
  4. Double `b_strength` to `2.0` at fixed `E = 0.6`.
- **What to Measure / Observe**: `Cyclotron r_c = v / (|q/m| B)`, `Cyclotron ω_c = |q/m| B`, `Avg Speed`, `Mean Kinetic E`, and drift direction/speed (`v_d = E / B`).
- **Physics / Math**: Lorentz force `dv/dt = (q/m)(E + v × B)` integrated by the Boris pusher. In crossed fields, the guiding-center drift velocity is `v_d = (E × B) / B² = E/B` along `+y` (for `B` along `+z`, `E` along `+x`), independent of `q/m` and speed; flipping `q/m` reverses the gyration sense while keeping the drift direction unchanged. With `E = 0`, Boris preserves kinetic energy to machine precision.
- **Follow-up Question**: Why does flipping the sign of `q/m` reverse cyclotron rotation but not `E × B` drift, and what happens to drift if `E` is perpendicular to `B` vs parallel?

### Experiment 13: Mirror Reflection and Attractive vs Repulsive Coulomb Scattering
- **Simulation / Preset**: `plasma` — Magnetic Mirror (`mirror`) and Coulomb Orbit (`coulomb`)
- **Parameters to Change**: `b_strength`, `e_strength`, `charge` (q/m), `dt`
- **Procedure**:
  1. Load `mirror` (`B = 1.2, E = 0, q/m = 1.0`). Observe particles reflecting near the high-field ends at `x ≈ ±7`.
  2. Raise `b_strength` to `2.5` and note whether the reflection boundary tightens.
  3. Switch to `coulomb` (`B = 0, E = 1.0, q/m = -1.0`) for attractive orbits, then change `charge` to `+1.0` and `+2.0`.
  4. Test `dt = 0.04` vs `dt = 0.004` in `mirror` with `b_strength = 2.5`.
- **What to Measure / Observe**: `Mean Kinetic E`, orbit closure (bound vs open), and numerical accuracy at coarse `dt`.
- **Physics / Math**: In the magnetic mirror, field strength grows along `x`, so the magnetic moment `μ = m v_⊥² / (2B)` is approximately conserved and particles with sufficient pitch angle `v_⊥ / v` reflect where `B` reaches `B_max / sin²(α)`. In `coulomb`, the softened radial field `E = 10 e r / (r² + 0.25)^{3/2}` produces attractive bound/scattering trajectories for `q/m < 0` and hyperbolic repulsion for `q/m > 0`. Boris stability requires `|q/m| B dt < 2`.
- **Follow-up Question**: In `mirror`, how does `Mean Kinetic E` drift when `b_strength * dt` approaches the Boris stability limit?

---

## 8. Fractal Explorer (`fractal`)

### Experiment 14: Iteration Depth vs Interior Fraction at Boundary Detail
- **Simulation / Preset**: `fractal` — Seahorse Valley (`seahorse_valley`) and Mandelbrot Seashore (`mandelbrot_seashore`)
- **Parameters to Change**: `max_iter` (Max Iterations), `zoom`, `center_x`, `center_y`
- **Procedure**:
  1. Load `seahorse_valley` (`center = (-0.745, 0.11)`, `zoom = 25`, `max_iter = 280`).
  2. Record `Interior %` and `Mean Escape`.
  3. Increase `max_iter` to `512` and decrease to `64`.
  4. Pan and zoom further toward the cardioid boundary using drag/wheel.
- **What to Measure / Observe**: `Interior %`, `Mean Escape`, and continuity of filament detail near the boundary.
- **Physics / Math**: Mandelbrot iteration `z_{n+1} = z_n² + c` escapes when `|z_n| > 2`. Points near the boundary take arbitrarily many iterations to escape; a finite `max_iter` classifies slow-escaping boundary points as interior, so raising `max_iter` typically reduces reported `Interior %` and increases `Mean Escape`.
- **Follow-up Question**: At fixed `zoom = 25`, is `Interior %` monotonic in `max_iter`, and how does the escape radius condition `|z| > 2` guarantee divergence?

### Experiment 15: Julia Set Connectivity vs Parameter c
- **Simulation / Preset**: `fractal` — Julia Spiral (`julia_spiral`)
- **Parameters to Change**: `julia_cx` (Julia c Re), `julia_cy` (Julia c Im), `max_iter`
- **Procedure**:
  1. Load `julia_spiral` (`c = (-0.7269, 0.1889)`, `max_iter = 200`).
  2. Sweep `julia_cx` toward `0` and `-1`, and vary `julia_cy` between `0` and `0.5`.
  3. Compare the connected dendrite pattern at `c = (-0.7269, 0.1889)` with `c = (0.285, 0.01)` and `c = (-1.0, 0.0)`.
- **What to Measure / Observe**: `Interior %`, `Mean Escape`, and connected vs Cantor-dust filaments.
- **Physics / Math**: Julia set `J_c` is the boundary of the filled set for `z_{n+1} = z_n² + c`. By Douady-Hubbard, `J_c` is connected iff `c` belongs to the Mandelbrot set; outside it, `J_c` fragments into Cantor dust.
- **Follow-up Question**: Can you locate a `c` near the boundary where the Julia set transitions from a connected filament to disconnected dust, and how does `Interior %` behave across the transition?

---

## 9. Quantum Wave Packet (`quantum`)

### Experiment 16: Group Velocity and Spreading of a Free Gaussian Packet
- **Simulation / Preset**: `quantum` — Free Packet (`free_packet`)
- **Parameters to Change**: `hbar` (Planck ħ), `mass` (Mass m), `packet_width` (Packet Width σ), `dt`
- **Procedure**:
  1. Load `free_packet` (`ħ = 0.5, m = 1.0, σ = 0.7`, initial momentum `k_x = 3.0`, `V = 0`).
  2. Track `Centroid` over time and verify horizontal drift speed `v_x = ħ k_x / m = 1.5`.
  3. Record `Width σ` at early and late times; compare growth with `σ(t) = σ_0 sqrt(1 + (ħ t / (2 m σ_0²))²)`.
  4. Reduce `packet_width` to `0.35` and observe faster spreading; check `Norm ⟨ψ|ψ⟩` stays `≈ 1.0`.
- **What to Measure / Observe**: `Centroid (cx, cy)`, `Width σ`, `Norm ⟨ψ|ψ⟩`, and `Kinetic E`.
- **Physics / Math**: Under `iħ ∂ψ/∂t = -(ħ² / 2m) ∇²ψ`, the split-step Fourier method evolves each mode by `exp(-i ħ k² dt / (2m))`. A Gaussian packet has group velocity `v_g = ħ k / m` and disperses because different Fourier components travel at different phase velocities; narrower `σ_0` means broader momentum spread `Δp ~ ħ / (2σ_0)` and faster spreading.
- **Follow-up Question**: If `hbar` is doubled at fixed initial momentum `k_x` (if injected via pointer or preset), how do `Centroid` speed and `Width σ` growth rate change?

### Experiment 17: Quantum Tunneling Through a Rectangular Barrier
- **Simulation / Preset**: `quantum` — Barrier Tunneling (`barrier`)
- **Parameters to Change**: `barrier_height` (Barrier Height V₀), `hbar`, `mass`, `potential_strength`, `color_mode`
- **Procedure**:
  1. Load `barrier` (`V₀ = 3`, `ħ = 0.5`, `m = 1.0`, `k_x = 3.2`, `dt = 0.015`).
  2. Observe partial reflection and a transmitted packet on the right; switch `color_mode` to `real` and `phase`.
  3. Raise `barrier_height` through `4`, `8`, and `12`, and check `Energy ⟨H⟩` vs `V₀`.
  4. Lower `hbar` or raise `mass` to see the exponential suppression of transmission.
- **What to Measure / Observe**: `Energy ⟨H⟩`, `Kinetic E`, `Potential E`, `Norm ⟨ψ|ψ⟩`, and relative amplitude of transmitted vs reflected packet.
- **Physics / Math**: For a barrier of height `V₀ > E`, the wavefunction decays evanescently inside as `exp(-κ x)` with `κ = sqrt(2m(V₀ - E)) / ħ`. Transmission probability scales roughly as `T ~ exp(-2κ L)` (with interference prefactors) where `L` is barrier width. The split-step method is unitary (`Norm` stays `1`) and conserves total energy up to splitting error `O(dt²)`.
- **Follow-up Question**: When `V₀ = 12` while `⟨H⟩ ≈ 4.5`, does raising `hbar` increase or decrease the transmitted amplitude, and why?

---

## 10. Ising Model (`ising`)

### Experiment 18: Spontaneous Magnetization Across the Critical Point
- **Simulation / Preset**: `ising` — Critical (`critical`), Ferromagnetic (`ferromagnetic`), Paramagnetic (`paramagnetic`)
- **Parameters to Change**: `temperature` (Temperature), `field` (External Field), `coupling` (Coupling), `sweep_speed`
- **Procedure**:
  1. Load `ferromagnetic` (`T = 1.2, H = 0.05`) and record `|Magnetization|` and `Domain walls`.
  2. Use the mouse wheel to raise `T` slowly through `2.0` to `2.269` (`Tc`) and up to `3.0`.
  3. Load `paramagnetic` (`T = 4.5, H = 0`), then quench `T` down to `0.5` and watch domains coarsen.
  4. In `critical`, run at `sweep_speed = 24` and track `Magnetization` fluctuations over a long window.
- **What to Measure / Observe**: `Magnetization m`, `|Magnetization|`, `Energy / spin`, `Domain walls` (%).
- **Physics / Math**: 2D Ising Hamiltonian `E = -J Σ s_i s_j - H Σ s_i` with Metropolis acceptance `min(1, exp(-ΔE/T))`. Below `T_c = 2 J / ln(1 + √2) ≈ 2.269 J/k_B`, symmetry breaks spontaneously and `|m| → ~1`; above `T_c`, thermal fluctuations destroy long-range order and `|m| → 0`. Near `T_c`, critical slowing down produces large fluctuations and finite-size rounding on `96 × 96`.
- **Follow-up Question**: How does increasing `coupling J` to `1.5` shift the apparent transition temperature in `Temperature` units, and does it match `T_c ∝ J`?

---

## 11. Abelian Sandpile (`sandpile`)

### Experiment 19: Self-Organized Criticality and Grain Conservation
- **Simulation / Preset**: `sandpile` — Random Rain (`random_rain`), Central Point (`central_point`), Avalanche (`avalanche`)
- **Parameters to Change**: `threshold` (Topple Threshold), `add_rate` (Grains / Frame), `pattern_mode` (Pattern Mode), `avalanche_highlight`
- **Procedure**:
  1. Load `random_rain` (`threshold = 4`, `add_rate = 32`). Let it run until `Grains Added` is large.
  2. Observe `Last Avalanche` and `Mean Avalanche`; note occasional large cascades among many small ones.
  3. Load `central_point` and switch `pattern_mode` to `topples` after the cone reaches the boundary.
  4. Raise `threshold` to `6` and check `Grains Added` vs `Lost to Sink`.
- **What to Measure / Observe**: `Last Avalanche`, `Mean Avalanche`, `Total Topples`, `Grains Added`, `Lost to Sink`, and fractal/Sierpinski-like toppling map.
- **Physics / Math**: A cell with `z >= th` topples by subtracting `th` and adding 1 to each of 4 orthogonal neighbors (for `th > 4`, `th - 4` grains vanish per topple). Queue relaxation is abelian: final stable state is independent of toppling order. Open-boundary conservation is `grains_added = sum(grid) + lost_grains`. Uniform driving organizes the pile to a critical state with power-law avalanche sizes.
- **Follow-up Question**: With `threshold = 4`, why does the central-point toppling pattern exhibit self-similar structure, and how does `threshold = 6` alter the ratio `Lost to Sink / Grains Added`?

---

## 12. Mass-Spring Cloth (`cloth`)

### Experiment 20: Constraint Iterations, Sag, and Tearing Threshold
- **Simulation / Preset**: `cloth` — Hanging Curtain (`hanging_curtain`) and Stiff Sheet (`stiff_sheet`)
- **Parameters to Change**: `iterations` (Iterations), `stiffness` (Stiffness), `tear_strength` (Tear Strength), `gravity`, `wind`, `damping`
- **Procedure**:
  1. Load `hanging_curtain` (`16 × 14`, `stiffness = 0.60`, 5 iterations). Record `Mean Depth` and `Kinetic E` after settling.
  2. Lower `iterations` to `1` and observe stretching under gravity; raise to `12` and compare.
  3. Load `stiff_sheet` (`tear_strength = 2.2`, `wind = 4.0`, 10 iterations). Grab the bottom edge with left-drag and pull sharply.
  4. Right-click across the cloth to cut springs and watch `Springs` count drop.
- **What to Measure / Observe**: `Springs` (`active / total`), `Kinetic E`, `Mean Depth`, and which spring family snaps first under tension.
- **Physics / Math**: Verlet integration `x_{t+1} = 2x_t - x_{t-1} + a dt²` with iterative Gauss-Seidel constraint projection for structural, shear, and bend springs. More projection passes enforce rest lengths more tightly, reducing artificial sag; tearing removes springs when relative strain `|d - L_0| / L_0` exceeds `tear_strength`.
- **Follow-up Question**: At `iterations = 1`, how much extra sag accumulates compared to `iterations = 12`, and does `damping = 0` preserve `Kinetic E` once wind and pointer forces are removed?

---

## 13. Boids Flocking (`boids`)

### Experiment 21: Alignment Weight, Vision Radius, and Order Parameter φ
- **Simulation / Preset**: `boids` — Murmuration (`murmuration`), Tight Swarm (`swarm`), Predator / Attractor (`predator`)
- **Parameters to Change**: `alignment`, `cohesion`, `separation`, `vision_radius`, `wrap`
- **Procedure**:
  1. Load `murmuration` (300 boids, `sep = 1.4, ali = 1.5, coh = 1.0, R_v = 75 px`). Record steady `Order φ` and `Avg Neighbors`.
  2. Reduce `alignment` to `0.0` and observe whether `Order φ` collapses.
  3. Restore `alignment = 1.5`; sweep `vision_radius` from `20` to `160 px`.
  4. Load `predator` and steer the flock with left-drag attractor and right-drag repeller.
- **What to Measure / Observe**: `Order φ` (`|mean(unit v)|` in `[0, 1]`), `Mean Speed`, `Avg Neighbors`, and flock shape.
- **Physics / Math**: Each boid accelerates toward alignment, cohesion, and separation desired velocities weighted by `w_a`, `w_c`, `w_s` within vision radius `R_v`, with speed clamped to `[0.35 v_max, v_max]`. Global polarization `φ = |Σ v_i/|v_i|| / N` measures phase synchronization; alignment creates collective motion, while separation and cohesion set density and coherence. Too-small `R_v` fragments neighbor graphs; too-large `R_v` averages distant regions.
- **Follow-up Question**: At what `vision_radius` does `Order φ` peak for the default weights, and how does turning `wrap` off alter long-time `Order φ`?

---

## 14. Kuramoto Synchronization (`kuramoto`)

### Experiment 22: Coupling Threshold for Collective Synchronization
- **Simulation / Preset**: `kuramoto` — (Pending implementation; canonical model target)
- **Parameters to Change**: Coupling strength `K`, natural frequency spread `Δω` / distribution width, oscillator count `N`
- **Procedure**:
  1. Once implemented, start with uncoupled oscillators (`K = 0`) and random phases/frequencies.
  2. Sweep `K` upward slowly and record the complex order parameter `r = |(1/N) Σ exp(i θ_j)|`.
  3. Compare identical natural frequencies (`Δω = 0`) against a Lorentzian or Gaussian spread.
  4. Reset with different random seeds at fixed `K` near threshold.
- **What to Measure / Observe**: Order parameter `r` (`0` incoherent, `1` fully synchronized), mean phase `ψ`, and fraction of locked oscillators.
- **Physics / Math**: Kuramoto model `dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j - θ_i)`. In the mean-field limit with symmetric unimodal frequency distribution of width `Δω`, a continuous phase transition occurs at `K_c = 2 / (π g(0))` (for Lorentzian `g(ω)` of half-width `γ`, `K_c = 2γ`). Above `K_c`, a macroscopic cluster locks while unsynchronized oscillators drift.
- **Follow-up Question**: For a Lorentzian frequency distribution, does the measured `r(K)` follow the mean-field prediction `r = sqrt(1 - K_c / K)` for `K > K_c`?

---

## 15. Ray Optics Lab (`rayoptics`)

### Experiment 23: Snell's Law, Total Internal Reflection, and Thin-Lens Focusing
- **Simulation / Preset**: `rayoptics` — (Pending implementation; canonical model target)
- **Parameters to Change**: Refractive indices `n1, n2` (or interface angle), lens curvature / focal length, ray launch angle, beam count
- **Procedure**:
  1. Once implemented, launch a fan of parallel rays at a flat dielectric interface (`n1 = 1.0`, `n2 = 1.5`).
  2. Measure the transmitted and reflected ray angles for several incidence angles `θ1`.
  3. Reverse the interface (`n1 = 1.5`, `n2 = 1.0`) and increase `θ1` past `arcsin(n2 / n1)`.
  4. Replace the flat interface with a converging lens and measure where parallel rays cross the optical axis.
- **What to Measure / Observe**: Refraction angle `θ2`, critical angle `θ_c` where refracted rays vanish (total internal reflection), and focal distance `f` vs curvature.
- **Physics / Math**: Snell's law `n1 sin θ1 = n2 sin θ2`; total internal reflection occurs when `sin θ1 > n2 / n1` (no real `θ2`). For a thin spherical lens in air, the paraxial lensmaker equation gives `1/f = (n - 1)(1/R1 - 1/R2)`. Ray tracing applies vector reflection `r = d - 2(d·n)n` and refraction via vector Snell's law.
- **Follow-up Question**: At what incidence angle does `θ2` reach `90°` for `n1 = 1.5, n2 = 1.0`, and how does spherical aberration manifest at large aperture rays?

---

## 16. Diffusion-Limited Aggregation (`dla`)

### Experiment 24: Fractal Dimension and Sticking Probability
- **Simulation / Preset**: `dla` — (Pending implementation; canonical model target)
- **Parameters to Change**: Sticking probability `p`, walker step size / diffusion bias, seed geometry, particle count
- **Procedure**:
  1. Once implemented, start from a single central seed and release random-walk walkers from a bounding circle.
  2. Run to several thousand attached particles with `p = 1.0`.
  3. Estimate the radius of gyration `R_g` and count `N` of the cluster at increasing growth stages.
  4. Lower sticking probability (if exposed) or add drift bias and compare cluster compactness.
- **What to Measure / Observe**: Cluster mass `N`, radius of gyration `R_g`, mass-radius exponent `D = d ln N / d ln R_g`, and branch density.
- **Physics / Math**: DLA attaches particles when a diffusing walker first contacts the cluster. Because a random walk hitting probability is harmonic (hitting tips more easily than deep fjords), growth screens interiors and yields a statistically self-similar cluster with fractal dimension `D ≈ 1.71` in 2D. Lower sticking probability allows walkers to penetrate crevices longer, increasing `D` toward compact Eden-like growth.
- **Follow-up Question**: Does the measured slope `d ln N / d ln R_g` approach `1.71` across growth scales, and how does sticking probability shift it?

---

## 17. 3D Orbital Mechanics (`orbital3d`)

### Experiment 25: Hohmann Transfer and Inclination Change
- **Simulation / Preset**: `orbital3d` — (Pending implementation; canonical model target)
- **Parameters to Change**: Central body mass `μ`, initial radius `r1`, target radius `r2`, transfer Δv magnitude/timing, orbital inclination `i`
- **Procedure**:
  1. Once implemented, place a spacecraft in a circular orbit of radius `r1` around a central mass `μ`.
  2. Compute and apply a prograde burn at periapsis to raise apoapsis to `r2`, forming an elliptical transfer orbit.
  3. Coast to apoapsis and apply the second prograde burn to circularize at `r2`.
  4. Compare total `Δv` and transfer time against a direct radial or higher-inclination maneuver.
- **What to Measure / Observe**: Specific orbital energy `ε = v²/2 - μ/r`, semi-major axis `a`, eccentricity `e`, angular momentum `h = |r × v|`, and total `Δv`.
- **Physics / Math**: Two-body gravity `d²r/dt² = -μ r / |r|³` conserves `ε` and `h`. Vis-viva gives `v = sqrt(μ(2/r - 1/a))`; a Hohmann transfer between circular orbits `r1 < r2` uses transfer semi-major axis `a_t = (r1 + r2)/2` with total `Δv = sqrt(μ/r1)(sqrt(2 r2/(r1+r2)) - 1) + sqrt(μ/r2)(1 - sqrt(2 r1/(r1+r2)))` and transfer time `t = π sqrt(a_t³ / μ)`.
- **Follow-up Question**: For a given ratio `r2 / r1`, how close is the Hohmann `Δv` to the theoretical optimum among two-impulse coplanar transfers, and what extra `Δv` is required to add a plane change `Δi` at apoapsis vs periapsis?

---

## 18. Soliton Dynamics (`soliton`)

### Experiment 26: Solitary Wave Shape, Speed, and Elastic Collision
- **Simulation / Preset**: `soliton` — default KdV / solitary-wave preset
- **Parameters to Change**: amplitude / initial pulse height, nonlinearity / dispersion coefficient, damping
- **Procedure**:
  1. Load the default soliton preset and observe a single localized pulse propagating without dispersing.
  2. Vary the initial amplitude to compare peak speed, width, and amplitude.
  3. Reset to launch two pulses toward each other and track their interaction.
  4. Turn damping on and measure amplitude decay.
- **What to Measure / Observe**: Peak height, propagation speed, pulse width, and post-collision phase shift.
- **Physics / Math**: In the Korteweg-de Vries (KdV) equation `u_t + 6 u u_x + u_xxx = 0`, nonlinear steepening balances dispersion to produce a sech² solitary wave with amplitude `A`, width `~ 1/sqrt(A)`, and speed `c = 4A`. Collisions between solitons are elastic up to a spatial phase shift.
- **Follow-up Question**: How does soliton speed scale with peak amplitude, and does the larger pulse survive a head-on collision with the same amplitude?

---

## 19. Electromagnetic Waves (`em_wave`)

### Experiment 27: Wave Propagation, Polarization, and Dielectric Reflection
- **Simulation / Preset**: `em_wave` — default plane-wave / FDTD preset
- **Parameters to Change**: wave speed / `c` (or permittivity/permeability), frequency, polarization angle, boundary/damping
- **Procedure**:
  1. Load the default preset and observe `E` and `B` oscillating orthogonally in phase.
  2. Sweep source frequency and measure wavelength relative to phase speed.
  3. Rotate polarization and inspect the field component ratios.
  4. Introduce an impedance/dielectric discontinuity or absorbing boundary and compare transmitted and reflected amplitudes.
- **What to Measure / Observe**: Wavelength `λ`, field ratio `|E| / |B|`, polarization orientation, and Poynting flux / energy density.
- **Physics / Math**: Maxwell's curl equations in 1D/2D FDTD (`∂E/∂t = (1/ε) ∇×B`, `∂B/∂t = -∇×E`) yield transverse waves with `c = 1/sqrt(ε μ)`, `E ⊥ B ⊥ k`, and impedance `Z = |E|/|B| = sqrt(μ/ε)`. Yee-grid staggering keeps divergence constraints satisfied and energy bounded.
- **Follow-up Question**: At a dielectric interface with refractive index `n = sqrt(ε_r)`, does the observed reflection coefficient match the Fresnel impedance ratio `(Z2 - Z1)/(Z2 + Z1)`?

---

## 20. Hydrogen Atom (`hydrogen`)

### Experiment 28: Radial Nodes and Orbital Angular Structure
- **Simulation / Preset**: `hydrogen` — ground state (`1s`) / excited state presets
- **Parameters to Change**: quantum numbers `n`, `l`, `m` (or preset selector), slice plane / view mode, time evolution
- **Procedure**:
  1. Load the `1s` ground state and verify the spherical density peak at the Bohr radius `a₀`.
  2. Switch to `2s`, `2p`, and `3d` states and count radial and angular nodes in the slice view.
  3. Toggle complex phase / real-imaginary color mode to inspect nodal planes and phase winding.
  4. Evolve in time and confirm stationary states keep a fixed probability density.
- **What to Measure / Observe**: Probability density `|ψ|²`, radial/angular node counts `n - l - 1` and `l`, expectation radius `⟨r⟩`, and energy eigenvalue `E_n`.
- **Physics / Math**: Eigenstates of `H = -ħ²/(2m) ∇² - e²/(4π ε₀ r)` have energy `E_n = -13.6 eV / n²` and probability density `|ψ_{nlm}|² = |R_{nl}(r) Y_l^m(θ, φ)|²`. Stationary states evolve with pure phase `exp(-i E_n t / ħ)`, leaving density invariant.
- **Follow-up Question**: How do the node counts and mean radius change as `n` increases at fixed `l`, and how does `E_n` converge toward the continuum?

---

## 21. Brownian Motion (`brownian`)

### Experiment 29: Diffusive Mean-Squared Displacement vs Temperature and Drag
- **Simulation / Preset**: `brownian` — single/tagged tracer or many-particle cloud preset
- **Parameters to Change**: temperature `T`, drag / friction `γ`, particle mass, particle count, `dt`
- **Procedure**:
  1. Load the default preset and record trajectories of tagged particles.
  2. Measure mean-squared displacement `⟨r²(t)⟩` over several time windows.
  3. Double temperature `T` and compare diffusion slope; then double drag `γ`.
  4. Check velocity autocorrelation / equipartition as `dt` is varied.
- **What to Measure / Observe**: Mean-squared displacement `⟨r²⟩`, diffusion coefficient `D`, mean speed, and kinetic temperature.
- **Physics / Math**: Langevin dynamics `m dv = -γ v dt + sqrt(2 γ k_B T) dW` balances friction and stochastic forcing. In the overdamped/diffusive limit, `⟨r²(t)⟩ = 2 d D t` with `D = k_B T / γ` (Einstein relation), and stationary kinetic energy satisfies equipartition `⟨(1/2)m v²⟩ = (d/2) k_B T`.
- **Follow-up Question**: Does doubling `T` double `D` while doubling `γ` halves it, and why does the ballistic-to-diffusive crossover time depend on `m / γ`?

---

## 22. Crystal Growth (`crystal_growth`)

### Experiment 30: Undercooling, Dendrite Tip Speed, and Anisotropy
- **Simulation / Preset**: `crystal_growth` — default dendrite / solidification preset
- **Parameters to Change**: undercooling / driving temperature, anisotropy strength, interface mobility, noise/seed shape
- **Procedure**:
  1. Load the default preset with a small central seed and observe branch formation.
  2. Raise undercooling and measure dendrite tip velocity and branch spacing.
  3. Vary anisotropy strength and compare tip sharpness and side-branch regularity.
  4. Add thermal/noise perturbation or multiple seeds and observe competitive growth.
- **What to Measure / Observe**: Solid fraction, tip speed, primary/secondary branch spacing, and interface curvature.
- **Physics / Math**: Phase-field or diffusion-limited solidification couples a non-conserved order parameter `φ` (driven by chemical potential / undercooling) to solute or thermal diffusion `∂c/∂t = D ∇²c`. Four-fold crystal anisotropy `1 + ε₄ cos(4θ)` breaks tip symmetry, yielding Mullins-Sekerka instabilities and dendritic trees whose growth speed scales with undercooling.
- **Follow-up Question**: Why do faster-growing dendrite tips outcompete slower neighbors during competitive solidification, and how does anisotropy control side-branching?

---

## 23. Seismic Waves (`seismic`)

### Experiment 31: P-Wave, S-Wave, and Surface-Wave Arrival and Attenuation
- **Simulation / Preset**: `seismic` — layered half-space / point-source preset
- **Parameters to Change**: source frequency / pulse width, layer velocity contrast, damping / attenuation, source depth
- **Procedure**:
  1. Trigger a localized impulse at the surface or subsurface and observe expanding wavefronts.
  2. Identify fast compressional (P) and slower shear (S) arrivals at surface receivers.
  3. Change layer stiffness/velocity and compare arrival times and refraction/reflection paths.
  4. Increase damping and measure amplitude decay with distance.
- **What to Measure / Observe**: Arrival time vs distance, `v_P / v_S` ratio, reflected/refracted ray paths, and wavefront amplitude.
- **Physics / Math**: In an elastic medium, `∂²u/∂t² = (λ + μ)/ρ ∇(∇·u) + μ/ρ ∇²u`. Compressional P-waves travel at `v_P = sqrt((λ + 2μ)/ρ)` and shear S-waves at `v_S = sqrt(μ/ρ)`, giving `v_P / v_S > 1`. Velocity contrasts at interfaces produce Snell refraction and reflection, while damping attenuates amplitudes geometrically and exponentially.
- **Follow-up Question**: How does the observed P–S arrival-time difference at two offsets estimate source distance, and what happens to energy partitioning when the shear modulus `μ` approaches zero?

---

## 24. Rigid-Body Mechanics (`rigid_body`)

### Experiment 32: Torque-Free Precession, Nutation, and Gyroscopic Stability
- **Simulation / Preset**: `rigid_body` — spinning top / asymmetric body preset
- **Parameters to Change**: spin rate `ω`, principal moments `I1, I2, I3`, gravity / torque, damping
- **Procedure**:
  1. Load the default spinning body with `I1 ≠ I2 ≠ I3` and observe rotation about an intermediate or major axis.
  2. Increase initial spin rate and compare precession/nutation frequencies.
  3. Apply gravity torque to form a precessing top and vary tilt angle.
  4. Check total angular momentum and kinetic energy conservation with damping off.
- **What to Measure / Observe**: Angular velocity `ω`, kinetic energy, angular momentum `|L|`, precession cone angle, and stability (tumbling vs steady spin).
- **Physics / Math**: Euler's equations `I dω/dt + ω × (I ω) = τ` govern rigid-body rotation. Torque-free motion conserves `L²` and `T = ½ ω·Iω`; the Dzhanibekov/intermediate-axis theorem makes rotation about the intermediate principal moment unstable, while fast spins about the major axis resist tipping. Quaternion integration preserves orientation orthogonality.
- **Follow-up Question**: Why does spinning about the intermediate principal axis flip periodically while major- and minor-axis spins remain stable, and how does `ω_precession ≈ τ / (I_s ω_spin)` scale with spin rate?

---

## 25. Percolation (`percolation`)

### Experiment 33: Site/Bond Percolation Threshold and Cluster Size Distribution
- **Simulation / Preset**: `percolation` — 2D square lattice site/bond preset
- **Parameters to Change**: occupation probability `p`, lattice size `L`, site vs bond mode, random seed
- **Procedure**:
  1. Start below threshold (`p ≈ 0.4`) and inspect isolated finite clusters.
  2. Sweep `p` upward in steps around `0.59` and track whether a spanning cluster reaches opposite edges.
  3. At `p_c`, record the largest-cluster fraction across several random seeds and lattice sizes.
  4. Compare bond vs site percolation at the same `p`.
- **What to Measure / Observe**: Largest cluster fraction `P_∞`, spanning probability, mean cluster size `S`, and correlation length behavior near `p_c`.
- **Physics / Math**: Random site/bond occupation on a 2D square lattice exhibits a continuous geometric phase transition at `p_c ≈ 0.5927` (site) or `0.5` (bond). Near `p_c`, cluster sizes follow a power law `n_s ~ s^{-τ}` (`τ ≈ 187/91`) and correlation length diverges as `|p - p_c|^{-ν}` (`ν = 4/3`), producing self-similar clusters at criticality.
- **Follow-up Question**: How does the sharpness of the spanning transition change when lattice size `L` doubles, and how does that reflect finite-size scaling?

---

## 26. Gross-Pitaevskii Equation (`gpe`)

### Experiment 34: Bose-Einstein Condensate Vortex Formation and Interaction Balance
- **Simulation / Preset**: `gpe` — trapped condensate / rotating or stirred preset
- **Parameters to Change**: nonlinear interaction `g`, trap frequency / potential depth, rotation / stirring rate, `dt`
- **Procedure**:
  1. Load the default trapped condensate and observe ground-state density profile.
  2. Increase repulsive interaction `g` and measure condensate broadening and peak density drop.
  3. Switch to attractive `g < 0` and watch for collapse / soliton formation.
  4. Stir or rotate the trap above threshold and observe quantized vortex nucleation.
- **What to Measure / Observe**: Condensate peak density, `Norm ⟨ψ|ψ⟩`, `Energy ⟨H⟩`, radius, and vortex core phase winding.
- **Physics / Math**: The Gross-Pitaevskii equation `iħ ∂ψ/∂t = [-(ħ²/2m)∇² + V_trap + g|ψ|²] ψ` is a nonlinear Schrödinger equation with mean-field contact interaction. Thomas-Fermi balance gives radius `R ∝ (g N)^{1/(d+2)}`; superfluid vortices carry quantized circulation `∮ v·dl = 2π ħ m / m`, visible as density zeroes with `2π` phase winding.
- **Follow-up Question**: How does the onset of visible vortex cores relate to the Landau critical velocity, and why does `g < 0` lead to blow-up without stabilization?

---

## 27. Elastic Beam (`elastic_beam`)

### Experiment 35: Flexural Modes, Boundary Conditions, and Deflection
- **Simulation / Preset**: `elastic_beam` — cantilever / clamped-clamped preset
- **Parameters to Change**: stiffness / Young's modulus `E`, moment of inertia / thickness, load / initial deflection, damping, boundary condition
- **Procedure**:
  1. Load the default cantilever beam and pluck or load its free tip.
  2. Measure fundamental oscillation frequency and compare across two beam thicknesses/stiffnesses.
  3. Switch boundary conditions (e.g., simply supported vs clamped-clamped) and compare mode shapes.
  4. Apply static or moving load and record steady deflection profile.
- **What to Measure / Observe**: Tip displacement, modal frequency `ω₁`, damping envelope, and curvature/deflection shape.
- **Physics / Math**: The Euler-Bernoulli beam equation `ρA ∂²w/∂t² + EI ∂⁴w/∂x⁴ = q(x,t)` yields dispersive flexural modes with `ω_n ∝ (n + α)² sqrt(EI / (ρ A L⁴))`. Static deflection scales linearly with load and inversely with `EI`; boundary constraints set the eigenvalue `β_n L` (`1.875` for cantilever, `4.730` for clamped-clamped fundamental).
- **Follow-up Question**: How does doubling beam length or thickness change the fundamental frequency, and does it match the `L⁻²` and `h` scaling from `I ∝ h³`?

---

## 28. Magnetic Pendulum (`magnetic_pendulum`)

### Experiment 36: Basins of Attraction and Chaotic Sensitivity
- **Simulation / Preset**: `magnetic_pendulum` — three-magnet preset
- **Parameters to Change**: magnet strength, damping, release height / initial offset, magnet spacing
- **Procedure**:
  1. Load the default preset and release the pendulum near center to watch it settle onto one of three magnets.
  2. Release from nearby points along a line and note where final magnets differ.
  3. Lower damping or raise release height and observe chaotic swirling before settling.
  4. Map the boundary between basins by sampling a grid of initial positions.
- **What to Measure / Observe**: Final magnet index, settling time, trajectory divergence from near-identical starts, and basin boundary complexity.
- **Physics / Math**: The bob experiences gravity plus softened inverse-distance attraction from `N` magnets, `a = -g ẑ + Σ k_i (r_i - r) / (|r_i - r|² + d²)^{3/2} - c v`, integrated via RK4. Multiple competing equilibria create fractal basin boundaries and sensitive dependence on initial conditions, while damping selects a unique attractor.
- **Follow-up Question**: As damping decreases, how do the fractal basin boundaries sharpen, and what does that imply about predictability near the separatrix?

---

## 29. Spin Waves (`spin_wave`)

### Experiment 37: Magnon Dispersion, Exchange, and Damping in a Spin Chain
- **Simulation / Preset**: `spin_wave` — ferromagnetic spin chain preset
- **Parameters to Change**: exchange coupling `J`, external field `B`, damping (Gilbert `α`), anisotropy
- **Procedure**:
  1. Load the default ferromagnetic chain aligned along `+z` with a localized spin tilt.
  2. Observe the perturbation propagate as a spin wave along the chain.
  3. Increase exchange `J` and measure group/phase velocity; vary field `B` and check precession frequency.
  4. Turn damping on and measure envelope decay.
- **What to Measure / Observe**: Precession frequency `ω(k)`, wavelength, spin-flip amplitude, magnetization `M_z`, and decay rate.
- **Physics / Math**: Spins evolve under the Landau-Lifshitz-Gilbert equation `dS_i/dt = -γ S_i × H_eff - α γ S_i × (S_i × H_eff)` with `H_eff` from exchange `J Σ S_j`, Zeeman field `B`, and anisotropy. Linearizing around ferromagnetic alignment gives magnon dispersion `ω(k) = γ (B + J z (1 - cos k))`; exchange stiffens short wavelengths while Gilbert damping dissipates amplitude.
- **Follow-up Question**: For small `k`, does `ω(k)` scale quadratically with `k`, and how does doubling `B` shift the `k = 0` precession frequency?

---

## 30. Magnetohydrodynamics (`mhd`)

### Experiment 38: Alfvén Waves, Magnetic Reconnection, and Current Sheets
- **Simulation / Preset**: `mhd` — Orszag-Tang / Alfvén wave preset
- **Parameters to Change**: resistivity `η`, viscosity `ν`, initial magnetic field strength / guide field, resolution
- **Procedure**:
  1. Load the default preset and observe coupled velocity and magnetic-field structures.
  2. Vary resistivity `η` and watch current sheets sharpen or diffuse.
  3. Measure wave propagation speed along `B` and compare with `v_A`.
  4. Track magnetic energy, kinetic energy, and enstrophy over time.
- **What to Measure / Observe**: Magnetic energy, kinetic energy, magnetic Reynolds number `R_m`, current density peaks, and energy dissipation rate.
- **Physics / Math**: Resistive MHD combines momentum and induction equations: `ρ(∂v/∂t + v·∇v) = -∇p + J × B + ν∇²v` and `∂B/∂t = ∇ × (v × B) + η∇²B`, with `J = (∇×B)/μ₀`. Ideal (`η = 0`) Alfvén waves travel at `v_A = B / sqrt(μ₀ ρ)`; finite `η` permits magnetic reconnection and Joule dissipation in thin current sheets when `R_m = v L / η ≫ 1`.
- **Follow-up Question**: How does lowering `η` change the peak current density and dissipation timescale, and why do sharper current sheets accelerate reconnection?

---

## 31. Fourier Optics (`fourier_optics`)

### Experiment 39: Fresnel Diffraction, Aperture Size, and Lens Focusing
- **Simulation / Preset**: `fourier_optics` — single slit / circular aperture / double-slit preset
- **Parameters to Change**: aperture width/radius, wavelength `λ`, propagation distance `z`, lens focal length
- **Procedure**:
  1. Load a single slit or circular aperture preset and observe the near-to-far-field diffraction pattern.
  2. Decrease aperture width and observe broadening of the central diffraction lobe.
  3. Vary wavelength `λ` and compare lobe spacing.
  4. Add a converging lens and confirm the focal-plane pattern matches the aperture Fourier transform.
- **What to Measure / Observe**: Central lobe width, fringe spacing, diffraction efficiency, and focal-plane intensity profile.
- **Physics / Math**: Paraxial propagation solves the Fresnel diffraction integral `U(x, y, z) = e^{ikz}/(iλz) ∬ U₀(x', y') exp[ik((x-x')² + (y-y')²)/(2z)] dx'dy'`, implemented via angular-spectrum or Fresnel FFT. Far-field intensity is the squared modulus of the aperture's Fourier transform; a slit of width `a` gives first zero at `sin θ = λ / a`, and a lens places the Fourier transform at its back focal plane.
- **Follow-up Question**: How does halving aperture width `a` alter the first-minimum angle, and how does the Airy-disk radius for a circular aperture compare with the slit scaling?

---

## 32. Molecular Dynamics (`molecular_dynamics`)

### Experiment 40: Lennard-Jones Phase Behavior, Temperature, and Conservation
- **Simulation / Preset**: `molecular_dynamics` — 2D/3D Lennard-Jones gas/liquid/solid preset
- **Parameters to Change**: temperature `T`, density / box size, time step `dt`, thermostat coupling, particle count
- **Procedure**:
  1. Load a crystalline or liquid preset and let the system equilibrate with thermostat on.
  2. Record potential energy, kinetic energy, and radial distribution function / pressure.
  3. Raise `T` through melting/vaporization and observe structural disorder and diffusion.
  4. Turn thermostat off and check total energy conservation at two different `dt` values.
- **What to Measure / Observe**: Temperature `T`, potential and kinetic energy, total energy drift, pressure/virial, and diffusion / structure.
- **Physics / Math**: Particles interact via the Lennard-Jones potential `V(r) = 4ε[(σ/r)¹² - (σ/r)⁶]`, whose steep `r⁻¹²` core prevents overlap and `r⁻⁶` tail provides cohesion. Velocity-Verlet integration is symplectic and time-reversible, conserving energy in NVE runs; Nosé-Hoover or Langevin thermostats regulate `⟨K⟩` in NVT ensembles.
- **Follow-up Question**: How does total energy drift scale with `dt` in the NVE run, and what happens to the pair distribution function `g(r)` when the system crosses the melting temperature?

---

## 33. Particle-in-Cell Plasma (`plasma_pic`)

### Experiment 41: Langmuir Oscillations and Two-Stream Instability
- **Simulation / Preset**: `plasma_pic` — two-stream / warm plasma preset
- **Parameters to Change**: drift velocity / beam speed, plasma frequency / density, grid resolution, `dt`, temperature
- **Procedure**:
  1. Load the two-stream preset with counter-streaming electron beams and observe phase-space evolution.
  2. Measure the linear growth of the electrostatic field before nonlinear saturation.
  3. Vary beam drift speed or temperature and compare growth rate and saturation amplitude.
  4. Inspect phase-space vortices and field energy oscillations.
- **What to Measure / Observe**: Electric-field energy `E_field`, kinetic energy, growth rate `γ`, phase-space hole formation, and plasma frequency `ω_p`.
- **Physics / Math**: The Vlasov-Poisson system (`∂f/∂t + v·∂f/∂x + (qE/m)·∂f/∂v = 0`, `∂E/∂x = ρ/ε₀`) is discretized with macroparticles deposited to a grid and interpolated fields pushed via Boris/leapfrog. Counter-streaming beams satisfy `k v_d < ω_p` and drive the two-stream instability with `γ ≈ (sqrt(3)/2) ω_p (1/2)^{1/3}` near peak growth, saturating via trapping into phase-space vortices.
- **Follow-up Question**: How does increasing electron thermal spread suppress the instability, and does the saturated field energy depend on initial noise level?

---

## 34. Quasicrystal (`quasicrystal`)

### Experiment 42: Aperiodic Tiling Symmetry and Diffraction Peaks
- **Simulation / Preset**: `quasicrystal` — Penrose / 5-fold or 8-fold tiling preset
- **Parameters to Change**: generation depth / patch radius, symmetry order (`n`-fold), inflation/deflation scale, diffraction cutoff
- **Procedure**:
  1. Load the default Penrose or `n`-fold quasicrystal preset and inspect the long-range order.
  2. Check for forbidden rotational symmetries (e.g., 5-fold or 8-fold) and absence of translational periodicity.
  3. Vary patch size / generation depth and observe how diffraction spots sharpen into a dense set.
  4. Compare symmetry orders and check self-similarity under inflation.
- **What to Measure / Observe**: Rotational symmetry order, radial distribution peaks, diffraction spot positions, and tiling gap/tile ratios.
- **Physics / Math**: Quasicrystals arise from quasiperiodic projections or cut-and-project sets from higher-dimensional lattices, or from inflation rules with irrational scale `φ = (1 + √5)/2` (Penrose) or `1 + √2` (Ammann-Beenker). Bragg diffraction yields sharp spots whose angular order `n` violates crystallographic restriction (`n ∉ {1,2,3,4,6}`) while exhibiting hierarchical self-similarity.
- **Follow-up Question**: Why do 5-fold quasicrystals show sharp diffraction peaks despite having no translational lattice, and how does the golden ratio `φ` appear in the peak positions?

---

## 35. Airfoil Aerodynamics (`airfoil`)

### Experiment 43: Angle of Attack, Circulation, and Lift Generation
- **Simulation / Preset**: `airfoil` — symmetric / cambered NACA airfoil preset
- **Parameters to Change**: angle of attack `α`, flow speed / Reynolds number, camber / thickness, viscosity / relaxation parameter
- **Procedure**:
  1. Load the default airfoil at `α = 0°` and observe symmetric or cambered streamlines and pressure distribution.
  2. Increase angle of attack through `5°` and `10°` and record lift and drag coefficients.
  3. Inspect upper-surface suction peak and wake vorticity in `curl`/vorticity view.
  4. Push `α` toward `15°–20°` and watch boundary-layer separation and stall.
- **What to Measure / Observe**: Lift coefficient `C_L`, drag coefficient `C_D`, `L/D`, stagnation point, circulation `Γ`, and separation point.
- **Physics / Math**: In incompressible flow, the Kutta condition fixes circulation `Γ` so flow leaves smoothly at the trailing edge, yielding Kutta-Joukowski lift `L' = ρ U Γ` and thin-airfoil lift slope `dC_L/dα ≈ 2π` per radian (until viscous stall). In viscous/lattice-Boltzmann or potential-flow solvers, camber adds zero-angle lift while increasing `α` shifts the stagnation point down and strengthens upper-surface suction until separation destroys lift.
- **Follow-up Question**: How does adding camber change the zero-lift angle of attack, and why does `C_D` rise sharply past the critical stall angle even as `α` increases?

---

## 36. 1D Euler Shock Tube (`shock_tube`)

### Experiment 44: Sod Shock Structure, Wave Speeds, and CFL Stability
- **Simulation / Preset**: `shock_tube` — Sod Shock Tube (`sod`)
- **Parameters to Change**: `dt` (Time Step), `gamma` (Gamma), `time_scale` (Time Scale)
- **Procedure**:
  1. Load `sod` (`left_rho = 1.0`, `left_p = 1.0`, `right_rho = 0.125`, `right_p = 0.1`, `γ = 1.4`, `dt = 0.001`).
  2. Observe the kymograph: rarefaction fan expanding left, contact discontinuity, and right-moving shock.
  3. Read `Shock Speed`, `Max Density`, `Max Pressure`, and `CFL` once the shock is well formed.
  4. Reset and sweep `gamma` from `1.1` to `1.67`, then raise `dt` to `0.005` and compare `CFL` and wave sharpness.
- **What to Measure / Observe**: `Shock Speed`, `Max Density`, `Max Pressure`, `CFL`, and whether the contact and shock remain crisp.
- **Physics / Math**: The 1D compressible Euler equations `∂U/∂t + ∂F(U)/∂x = 0` with `U = [ρ, ρu, E]` and `p = (γ - 1)(E - ρu²/2)` are integrated with HLL fluxes and CFL substepping `h_cfl = 0.4 DX / max(|u| + c)`, where `c = sqrt(γ p / ρ)`. Lower `γ` makes the gas more compressible, reducing sound speed and changing shock speed and post-shock compression ratio `(γ + 1)/(γ - 1)`.
- **Follow-up Question**: How does the measured Sod `Shock Speed` compare with the exact Riemann shock speed, and at what `dt` does `CFL` reach the stability ceiling?

### Experiment 45: Strong Shock Compression and Blast-Wave Decay
- **Simulation / Preset**: `shock_tube` — Strong Shock (`strong_shock`) and Blast Wave (`blast_wave`)
- **Parameters to Change**: `left_p` (Left Pressure), `right_p` (Right Pressure), `left_rho`, `right_rho`
- **Procedure**:
  1. Load `strong_shock` (`left_rho = 4.0`, `left_p = 100.0`, `right_p = 0.01`) and record `Shock Speed` and `Max Density`.
  2. Compare against `sod` at the same `Steps`; note the higher shock speed and density jump.
  3. Switch to `blast_wave` (`left_p = 50.0`, `right_rho = 1.0`) and watch the pressure wave steepen and propagate.
  4. Lower `right_p` toward `0.01` or raise `left_p` to `200` and track `CFL` as the maximum wave speed grows.
- **What to Measure / Observe**: `Shock Speed`, `Max Density`, `Max Pressure`, `CFL`, and shock-front steepness.
- **Physics / Math**: For a strong shock (`p_L ≫ p_R`), the Rankine-Hugoniot compression ratio approaches `(γ + 1)/(γ - 1) = 6` for `γ = 1.4`, and shock speed scales as `sqrt(p_L / ρ_R)`. Because `h_cfl ∝ 1 / max(|u| + c)`, stronger shocks shrink the stable substep and increase the number of internal substeps per frame.
- **Follow-up Question**: Does the post-shock density approach the ideal `γ = 1.4` limit of `6×` the right-state density, and how does numerical diffusion broaden the shock front?

### Experiment 46: Shu-Osher High-Resolution Features and Contact Discontinuity
- **Simulation / Preset**: `shock_tube` — Shu-Osher (`shu_osher`) and Contact Discontinuity (`contact_discontinuity`)
- **Parameters to Change**: `gamma`, `dt`, `time_scale`, pointer pressure injection
- **Procedure**:
  1. Load `shu_osher` (`left_rho = 3.857143`, `left_p = 10.33333`, `right_rho = 1.0`, `right_p = 1.0`) and observe the post-shock oscillations behind the shock.
  2. Load `contact_discontinuity` (`left_rho = 5.0`, `right_rho = 1.0`, equal pressures) and note a pure advected density jump with no shock or rarefaction.
  3. Click or drag on the kymograph to inject localized Gaussian pressure pulses and watch them split into left/right acoustic waves.
  4. Compare `dt = 0.0004` vs `0.005` on how sharply the contact jump survives.
- **What to Measure / Observe**: `Max Density`, `Max Pressure`, `CFL`, contact-front width, and oscillation amplitude in the post-shock region.
- **Physics / Math**: A contact discontinuity carries `[ρ] ≠ 0` with `[p] = [u] = 0`, so it moves at the local fluid velocity without generating acoustic waves; HLL flux adds numerical diffusion proportional to the upwind dissipation, smearing the contact over time. In `shu_osher`, the shock interacts with entropy/density waves, generating small-scale post-shock oscillations that test shock-capturing resolution.
- **Follow-up Question**: Why does the contact discontinuity broaden faster than the shock, and how does reducing `dt` affect that numerical diffusion?

---

## 37. 2D Heat Flow (`heat_flow`)

### Experiment 47: Thermal Diffusion and Gradient Energy Decay
- **Simulation / Preset**: `heat_flow` — Uniform Rod (`uniform_rod`)
- **Parameters to Change**: `diffusivity` (Diffusivity), `conductivity` (Conductivity), `time_scale` (Time Scale), `view_mode` (View Mode)
- **Procedure**:
  1. Load `uniform_rod` with a hot center strip (`T = 25`) on a cold domain and switch `view_mode` to `temperature`.
  2. Record `Gradient Energy`, `Max Temp`, `Min Temp`, and `Mean Temp` at early and later times.
  3. Sweep `diffusivity` from `0.05` to `4.0` and note how fast `Gradient Energy` decays.
  4. Switch `view_mode` to `flux` to inspect the heat-flux magnitude `k |∇T|` along the front.
- **What to Measure / Observe**: `Mean Temp`, `Max Temp`, `Min Temp`, `Gradient Energy`, and thermal-front spread.
- **Physics / Math**: The PDE `∂T/∂t = ∇·(k(x,y) ∇T) + S(x,y)` discretizes fluxes as `0.5(k_i + k_j)(T_j - T_i)`. Heat diffuses until `∇T → 0`, driving `Gradient Energy = Σ|∇T|²` monotonically downward while `Mean Temp` stays conserved when there is no sink or source.
- **Follow-up Question**: How does doubling `diffusivity` change the half-life of `Gradient Energy`, and does it match the diffusive timescale `τ ~ L² / D`?

### Experiment 48: Composite Wall Interface Flux and Steady Resistance
- **Simulation / Preset**: `heat_flow` — Composite Wall (`composite_wall`)
- **Parameters to Change**: `conductivity` (Conductivity), `diffusivity`, `sink_temp` (Sink Temp), `view_mode`
- **Procedure**:
  1. Load `composite_wall` (three vertical layers `k = 0.25, 2.5, 0.7`, hot left `22`, cold right `sink_temp`).
  2. Switch `view_mode` to `conductivity` to map the three layers, then to `temperature`.
  3. Run to steady state and record `Max Temp`, `Min Temp`, `Mean Temp`, and `Gradient Energy`.
  4. Vary `conductivity` multiplier and `sink_temp` (`-10` to `20`) and observe how steep the temperature drop becomes in the low-`k` layer.
- **What to Measure / Observe**: `Mean Temp`, `Max Temp`, `Min Temp`, `Gradient Energy`, and where the largest temperature gradient sits.
- **Physics / Math**: In series steady conduction, heat flux `q = -k ∂T/∂x` is constant across layers, so `∂T/∂x ∝ 1/k`; the low-conductivity layer (`k = 0.25`) carries the largest temperature drop and highest gradient energy. The interface flux uses the arithmetic mean conductivity `0.5(k_L + k_R)`.
- **Follow-up Question**: Does the steady temperature drop across each layer scale inversely with `k` as predicted by thermal resistance `R = L / k`?

### Experiment 49: Heat Sink, Cold Spot, and Brush Painting
- **Simulation / Preset**: `heat_flow` — Heat Sink (`heat_sink`), Cold Spot (`cold_spot`), Moving Source (`moving_source`)
- **Parameters to Change**: `source_strength` (Source Strength), `sink_temp` (Sink Temp), `resolution` (Resolution), pointer brush
- **Procedure**:
  1. Load `heat_sink` (`k = 4×` circular sink at `x = 0.75`, source at top-left) and watch the plume bend toward the sink.
  2. Record `Max Temp` and `Min Temp` with `sink_temp = 0` vs `sink_temp = 15`.
  3. Load `cold_spot` and left-drag to heat (+8) / right-drag to cool (-8) across the domain.
  4. Switch `resolution` between `64` and `96` and compare boundary sharpness and runtime.
- **What to Measure / Observe**: `Mean Temp`, `Max Temp`, `Min Temp`, `Gradient Energy`, and sink capture efficiency.
- **Physics / Math**: A fixed-temperature sink acts as a Dirichlet boundary condition (`T = sink_temp` inside radius `sink_r`), clamping local temperature every substep. High-conductivity regions (`4× k`) channel flux preferentially by Fick/Fourier's law, while brush painting adds discrete heat impulses (`±8`) that relax diffusively.
- **Follow-up Question**: How does raising `sink_temp` toward the source temperature change the steady `Max Temp` and `Gradient Energy`?

---

## 38. Stochastic Resonance (`stochastic_resonance`)

### Experiment 50: Noise-Induced Switching in a Driven Double Well
- **Simulation / Preset**: `stochastic_resonance` — Stochastic Resonance (`stochastic_resonance`)
- **Parameters to Change**: `noise` (Noise), `drive_amp` (Drive Amplitude), `drive_freq` (Drive Frequency), `barrier` (Barrier)
- **Procedure**:
  1. Load `stochastic_resonance` (`drive_amp = 0.9`, `drive_freq = 0.35`, `noise = 0.25`, `barrier = 1.0`).
  2. Observe particles hopping between the two wells and the mean-position trace oscillating with the drive.
  3. Sweep `noise` from `0.0` through `0.1`, `0.25`, `0.5`, to `1.0`; record `Switching Rate` and `Synchronization`.
  4. At each `noise` value, compare the mean trajectory against the yellow drive trace.
- **What to Measure / Observe**: `Switching Rate`, `Synchronization`, `Mean Position`, `Energy`, and phase locking between particle hops and drive peaks.
- **Physics / Math**: Each particle obeys underdamped Langevin dynamics in `V(x) = barrier(x² - 1)² - drive_amp·x·cos(2π f t)`, with force `-4·barrier·x(x² - 1) + df - damping·v` plus Gaussian white noise of variance `2·noise·h`. Too little noise cannot cross the barrier `ΔV = barrier`; too much noise randomizes hops; intermediate noise maximizes periodic switching and `Synchronization`.
- **Follow-up Question**: Does `Synchronization` peak at an intermediate `noise` value for fixed `drive_amp = 0.9`, and how does `barrier` shift that optimum?

### Experiment 51: Pure Kramers Escape Without Periodic Driving
- **Simulation / Preset**: `stochastic_resonance` — Kramers Escape (`kramers_escape`)
- **Parameters to Change**: `noise` (Noise), `barrier` (Barrier), `damping` (Damping), `particle_count` (Particles)
- **Procedure**:
  1. Load `kramers_escape` (`drive_amp = 0.0`, `noise = 0.75`, `barrier = 1.5`, `damping = 0.4`).
  2. Record `Switching Rate` over a long window; verify particles hop symmetrically between wells (`Mean Position ≈ 0`).
  3. Lower `noise` to `0.2` and `0.05` and observe how exponentially rare transitions become.
  4. Raise `barrier` to `3.0` at fixed `noise` and compare the switching rate drop.
- **What to Measure / Observe**: `Switching Rate`, `Mean Position`, `Synchronization`, and `Energy`.
- **Physics / Math**: With `drive_amp = 0`, barrier crossing is thermally activated Kramers escape with rate `r ∝ exp(-ΔV / D)`, where `ΔV = barrier` and `D ∝ noise² / damping`. Lowering `noise` or raising `barrier` reduces the escape rate exponentially, while overdamped damping slows diffusion across the barrier.
- **Follow-up Question**: How does `Switching Rate` scale with `noise` and `barrier` in the low-noise regime, and does it follow the Arrhenius/Kramers exponential trend?

### Experiment 52: Bistable Switching, Synchronization, and Pointer Kicks
- **Simulation / Preset**: `stochastic_resonance` — Bistable Switch (`bistable_switch`), Synchronization (`synchronization`), Periodic Escapes (`periodic_escapes`)
- **Parameters to Change**: `drive_amp`, `noise`, `damping`, `trail_length`, pointer clicks/wheel
- **Procedure**:
  1. Compare `bistable_switch` (`amp = 1.4, noise = 0.15`) and `periodic_escapes` (`amp = 1.8, noise = 0.08`) to see coherent periodic escapes with little noise.
  2. Load `synchronization` (`amp = 1.5, noise = 0.35`) and measure `Synchronization`.
  3. Click the left or right half of the view to apply a directional velocity kick (`±3.5`) or scroll the wheel (`±1.5`).
  4. Increase `damping` to `1.5` and note how quickly particles relax after a kick and how `Energy` changes.
- **What to Measure / Observe**: `Switching Rate`, `Synchronization`, `Mean Position`, `Energy`, and particle trail spread.
- **Physics / Math**: For `drive_amp` large enough to tilt the double well nearly past its saddle, the system enters the deterministic/periodic escape regime where all particles switch in phase with the cosine drive (`Synchronization → 1`). Pointer impulses add an instantaneous momentum kick `Δv` to every particle toward one side, while damping `-damping·v` controls relaxation timescale `1 / damping`.
- **Follow-up Question**: At what `drive_amp` do periodic escapes begin even with near-zero noise, and how does damping change the lag between drive phase and well switching?

---

## 39. Gravitational Wave Chirp (`grav_wave`)

### Experiment 53: Binary Inspiral Chirp Frequency and Rate
- **Simulation / Preset**: `grav_wave` — Chirp (`chirp`) and Binary Inspiral (`binary_inspiral`)
- **Parameters to Change**: `mass1` (Primary Mass), `mass2` (Secondary Mass), `time_scale` (Time Scale), `view_mode` (View Mode)
- **Procedure**:
  1. Load `chirp` (`m1 = 0.8, m2 = 0.7, e = 0, D = 0.8, f_scale = 1.5, time_scale = 2.0`, `view_mode = chirp`).
  2. Observe the spiral arms tighten and the bottom chirp waveform rise in pitch and amplitude.
  3. Record `GW Frequency`, `Chirp Rate`, `Strain Amplitude`, and `Separation` over time.
  4. Raise `time_scale` to `3.0`, then lower `mass2` to `0.3` and compare how much slower inspiral and frequency growth become.
- **What to Measure / Observe**: `GW Frequency`, `Chirp Rate`, `Strain Amplitude`, `Separation`, and chirp waveform steepening.
- **Physics / Math**: Orbital frequency `f_orb = sqrt(M/a³)·freq_scale` with total mass `M = m1 + m2` gives quadrupole GW frequency `f_gw = 2 f_orb`. Peters' law drives inspiral `da/dt ∝ (64/5) m1 m2 M / [a³ (1 - e²)^{7/2}]`, so `f_gw` and `Chirp Rate` rise sharply as separation `a` shrinks toward the merger cutoff `a = 0.28`.
- **Follow-up Question**: Does `GW Frequency` scale as `a^{-3/2}` during inspiral, and how does doubling `mass1 + mass2` shift the initial frequency?

### Experiment 54: Ringdown Damping After Merger
- **Simulation / Preset**: `grav_wave` — Ringdown (`ringdown`)
- **Parameters to Change**: `view_mode` (Ringdown), `mass1`, `mass2`, `distance`, `time_scale`
- **Procedure**:
  1. Load `ringdown` (`m1 = 0.7, m2 = 0.6, a = 0.32`, `view_mode = ringdown`).
  2. Watch the post-merger quadrupole pattern decay exponentially, then auto-reset after `ringdown > 3.0`.
  3. Record `GW Frequency` and `Strain Amplitude` during the ringdown decay.
  4. Vary `distance` between `0.5` and `3.0` and confirm how the initial strain amplitude scales.
- **What to Measure / Observe**: `GW Frequency`, `Strain Amplitude` decay envelope, `Separation`, and ringdown duration before reset.
- **Physics / Math**: After `a` reaches the cutoff `0.28`, the simulation enters ringdown mode where the amplitude factor multiplies by `exp(-2.5·t_rd)` while separation stays fixed. This models quasinormal-mode damping of the merged remnant; strain also scales inversely with `distance` (`h ∝ 1/D`).
- **Follow-up Question**: What is the observed e-folding time of `Strain Amplitude` during ringdown, and does halving `distance` exactly double it?

### Experiment 55: Eccentricity and Extreme Mass Ratio Waveforms
- **Simulation / Preset**: `grav_wave` — Circular Orbit (`circular_orbit`) and Extreme Mass Ratio (`extreme_mass_ratio`)
- **Parameters to Change**: `eccentricity` (Eccentricity), `mass1`, `mass2`, `distance`, `frequency_scale`, `view_mode`
- **Procedure**:
  1. Load `circular_orbit` (`m1 = 0.6, m2 = 0.5, e = 0, f_scale = 0.7, time_scale = 0.25`) and observe steady quadrupole strain.
  2. Load `extreme_mass_ratio` (`m1 = 1.8, m2 = 0.2, e = 0.2`) and compare the smaller companion's fast orbit and strain pattern.
  3. Raise `eccentricity` to `0.7` on `binary_inspiral` and track how `Chirp Rate` and inspiral speed up via the `(1 - e²)^{-7/2}` factor.
  4. Click in the viewport to set arbitrary phase and separation `a` (`0.25` to `2.0`).
- **What to Measure / Observe**: `GW Frequency`, `Strain Amplitude`, `Chirp Rate`, `Separation`, and symmetry of the quadrupole radiation pattern.
- **Physics / Math**: Strain amplitude carries an eccentricity enhancement `1/(1 - e²)` while `da/dt` scales as `(1 - e²)^{-7/2}`, so eccentric binaries radiate faster and inspiral sooner. In the extreme mass-ratio limit `m1 ≫ m2`, the total mass `M` sets frequency while the small companion orbits near the center of mass, producing an asymmetric `m = 2` quadrupole field.
- **Follow-up Question**: How much faster does an `e = 0.7` binary inspiral than a circular one with the same masses, and why do eccentric orbits emit at harmonics beyond `2 f_orb`?

---

## 40. Cahn-Hilliard Phase Separation (`cahn_hilliard`)

### Experiment 56: Spinodal Decomposition and Free Energy Descent
- **Simulation / Preset**: `cahn_hilliard` — Spinodal Decomposition (`spinodal`)
- **Parameters to Change**: `kappa` (Interface kappa), `mobility` (Mobility M), `noise` (Noise amplitude), `dt`, `time_scale`
- **Procedure**:
  1. Load `spinodal` (`mean_c = 0`, `noise = 0.2`, `kappa = 1.0`, `M = 1.0`) and watch fine random noise self-organize into interleaved `+1` / `-1` domains.
  2. Record `Free Energy`, `Interface Length`, `Domain Count`, and `Mean Composition` as coarsening proceeds.
  3. Switch `view_mode` to `mu` to inspect chemical-potential gradients along interfaces.
  4. Raise `kappa` to `2.5` and compare initial domain wavelength and coarsening speed.
- **What to Measure / Observe**: `Free Energy` (decreases), `Interface Length`, `Mean Composition` (conserved), `Domain Count` (decreases during coarsening).
- **Physics / Math**: `∂c/∂t = M ∇²μ` with `μ = c³ - c - κ∇²c` is evolved semi-implicitly in Fourier space. Inside the spinodal region (`|c| < 1/√3`), modes with `0 < k² < 1/κ` grow; the fastest-growing wavelength `λ* = 2π sqrt(2κ / (1 - 3 c̄²))` sets the initial feature size, and `κ` controls interfacial thickness and energy penalty.
- **Follow-up Question**: How does doubling `kappa` shift the initial domain spacing, and does `Mean Composition` remain constant to machine precision?

### Experiment 57: Composition Asymmetry, Droplets, and Wetting Films
- **Simulation / Preset**: `cahn_hilliard` — Droplets (`droplets`), Wetting Film (`wetting`), Bicontinuous (`bicontinuous`)
- **Parameters to Change**: `mean_c` (Mean composition), `noise`, `kappa`, pointer brush
- **Procedure**:
  1. Load `droplets` (`mean_c = -0.35`, circular `+0.8` seeds in `-0.8` matrix) and observe droplets round and coarsen via Ostwald ripening.
  2. Load `wetting` (`mean_c = -0.5`, `+0.8` bands near top/bottom walls) and watch wetting layers form at the boundaries.
  3. Load `bicontinuous` (`mean_c = 0.0`, `kappa = 1.5`) and compare connected labyrinthine domains against isolated droplets.
  4. Left-drag to inject `+1` phase and right-drag to erase (`-1`) across the periodic grid.
- **What to Measure / Observe**: `Free Energy`, `Interface Length`, `Domain Count`, `Mean Composition`, and droplet roundness vs connected stripe topology.
- **Physics / Math**: Near `mean_c = 0`, equal phase fractions favor symmetric bicontinuous/percolating structures; off-center `mean_c` favors isolated minority droplets (`Domain Count` drops as large droplets grow at small ones' expense). Periodic boundaries preserve total composition exactly (`∫c dx = const`).
- **Follow-up Question**: In `droplets`, does `Domain Count` decrease over time while `Mean Composition` stays fixed, and what drives Ostwald ripening?

### Experiment 58: Coarsening Law and Mobility Scaling
- **Simulation / Preset**: `cahn_hilliard` — Coarsening (`coarsening`)
- **Parameters to Change**: `mobility` (Mobility M), `kappa`, `dt`, `time_scale`
- **Procedure**:
  1. Load `coarsening` (`kappa = 2.0`, `dt = 0.15`, `time_scale = 2.0`) and observe domain growth over a long run.
  2. Track `Domain Count` and `Interface Length` as functions of `Steps`.
  3. Set `mobility = 0.25`, then `4.0`, and compare how quickly `Interface Length` shrinks.
  4. Raise `dt` to `0.5` and check stability and `Free Energy` monotonicity.
- **What to Measure / Observe**: `Free Energy`, `Interface Length` decay, `Domain Count` vs time, and stability at large `dt`.
- **Physics / Math**: Coarsening is driven by curvature reduction (`μ ≈ -κ∇²c` along interfaces), giving the Lifshitz-Slyozov-Wagner scaling `L(t) ~ (M κ t)^{1/3}` so `Interface Length ~ t^{-1/3}`. The semi-implicit spectral update divides by `1 + dt·M·k²(1 + κ k²)`, keeping large `dt` stable for stiff high-`k` modes.
- **Follow-up Question**: Does `Interface Length` decay as `t^{-1/3}` in the scaling regime, and how does multiplying `mobility` by 8 change the coarsening timescale?

---

## 41. Sine-Gordon Solitons (`sine_gordon`)

### Experiment 59: Kink-Antikink Collision and Energy Conservation
- **Simulation / Preset**: `sine_gordon` — Kink-Antikink Collision (`kink_antikink`)
- **Parameters to Change**: `initial_velocity` (Initial Velocity), `wave_speed` (Wave Speed), `mass_term` (Mass Term), `damping` (Damping)
- **Procedure**:
  1. Load `kink_antikink` (`c = 1.0`, `m = 1.0`, `damping = 0.0`, `v = 0.4`).
  2. Watch the kink and antikink travel toward each other on the periodic ring, collide, and re-emerge (or annihilate into radiation at low speed).
  3. Record `Soliton Energy`, `Kink Count`, `Max Amplitude`, and `Speed` before and after collision.
  4. Increase `initial_velocity` to `0.8` and repeat; then enable `damping = 0.05` and track energy decay.
- **What to Measure / Observe**: `Soliton Energy` (conserved at `damping = 0`), `Kink Count`, `Max Amplitude`, and whether kinks survive or annihilate.
- **Physics / Math**: The sine-Gordon equation `u_tt = c² u_xx - m sin(u) - γ u_t` is integrated with velocity-Verlet leapfrog on a periodic ring (`L = 64`, `N = 256`). A kink `u(x) = 4 atan(exp(±x/w))` has rest width `w = 1/√m` and Lorentz-contracted width `w/γ`, where `γ = 1/sqrt(1 - (v/c)²)`; total topological charge is conserved unless a kink-antikink pair annihilates into phonons at low collision speed.
- **Follow-up Question**: At what collision velocity do the kink and antikink fail to pass through each other, and how does `mass_term` change the threshold?

### Experiment 60: Breather Oscillation and Frequency
- **Simulation / Preset**: `sine_gordon` — Breather Oscillation (`breather`)
- **Parameters to Change**: `mass_term` (Mass Term), `damping` (Damping), `dt`, `wave_speed`
- **Procedure**:
  1. Load `breather` (`initial_velocity = 0.0`, `mass_term = 1.0`, `damping = 0.0`).
  2. Observe the localized oscillating bound state that neither disperses nor travels.
  3. Record `Max Amplitude` and `Soliton Energy` over several oscillation periods; note amplitude breathing.
  4. Increase `mass_term` to `2.0`, then set `damping = 0.05` and measure how `Soliton Energy` decays.
- **What to Measure / Observe**: `Soliton Energy`, `Max Amplitude`, oscillation frequency of the breather peak, and `Speed`.
- **Physics / Math**: The sine-Gordon breather is a bound kink-antikink pair with internal oscillation frequency `ω_b = √m · cos(α)` (below the phonon mass gap `√m`), where `α` controls the initial breather velocity profile `v(x) = 4η / cosh(η x)`. With `damping = 0`, leapfrog conserves energy; `damping > 0` adds `-γ u_t` and dissipates the breather toward `u = 0`.
- **Follow-up Question**: How does doubling `mass_term` shift the breather oscillation frequency, and why does the breather frequency stay below `√m`?

### Experiment 61: Phonon Packets, Kink-Kink Collisions, and Chain Dynamics
- **Simulation / Preset**: `sine_gordon` — Phonon Wave Packet (`phonon_packet`), Kink-Kink Collision (`kink_collision`), Sine-Gordon Chain (`sine_gordon_chain`)
- **Parameters to Change**: `wave_speed`, `mass_term`, `initial_velocity`, `seed`, `damping`, pointer kink injection
- **Procedure**:
  1. Load `phonon_packet` and observe a dispersive wave packet spreading with group speed set by `c` and `m`.
  2. Load `kink_collision` (`v = 0.45`) and track two same-sign kinks colliding and passing through with a phase shift.
  3. Load `sine_gordon_chain` (`v = 0.35`) with four alternating kinks/antikinks and watch multiple collisions.
  4. Click on the kymograph to inject a new kink pulse at the pointer position; set `damping = 0.02` and observe decay.
- **What to Measure / Observe**: `Max Amplitude`, `Soliton Energy`, `Kink Count`, `Speed`, and phase shift after collisions.
- **Physics / Math**: Linearized sine-Gordon phonons satisfy `ω² = c² k² + m`, so small-amplitude packets disperse while traveling at group velocity `v_g = c² k / ω < c`. Same-sign kinks repel softly during collision and re-emerge with unchanged speed and energy (elastic soliton scattering) plus a small spatial phase shift; pointer clicks superpose a step `4 atan(exp(d/w))` that spawns a kink-antikink pair.
- **Follow-up Question**: Does the phonon packet spread faster when `mass_term` is reduced toward zero, and do same-sign kinks preserve `Kink Count` after collision?

---

## 42. Bloch Oscillations (`bloch`)

### Experiment 62: Bloch Oscillation Period and Electric Field
- **Simulation / Preset**: `bloch` — (Pending implementation; canonical model target)
- **Parameters to Change**: Electric field `E` (or tilt `F`), lattice spacing `a`, bandwidth `J`, `hbar`
- **Procedure**:
  1. Once implemented, initialize a wave packet on a 1D tight-binding lattice in a constant electric field `E`.
  2. Observe the wave packet accelerate, Bragg-reflect at the Brillouin zone edge, and oscillate spatially.
  3. Sweep `E` upward and measure the Bloch period `T_B = 2π ħ / (q E a)`.
  4. Compare a broad wave packet with a localized site excitation and inspect spreading vs breathing.
- **What to Measure / Observe**: Bloch period `T_B`, oscillation amplitude `L_B = ΔE_band / (q E)`, group velocity `v_g`, and wave-packet width.
- **Physics / Math**: Under a uniform force `F = q E`, crystal momentum evolves linearly `ħ dk/dt = F`, so `v_g = (1/ħ) dε/dk` oscillates at Bloch frequency `ω_B = F a / ħ` with period `T_B = 2π ħ / (q E a)`. In a tight-binding band `ε(k) = -2J cos(ka)`, the wave packet undergoes coherent breathing at `ω_B` and remains localized over a Wannier-Stark ladder.
- **Follow-up Question**: Does the measured oscillation period scale as `1/E` and `1/a`, and how does increasing bandwidth `J` change the oscillation amplitude?

### Experiment 63: Wannier-Stark Localization and Damping/Decoherence
- **Simulation / Preset**: `bloch` — (Pending implementation; canonical model target)
- **Parameters to Change**: `E`, dephasing/relaxation rate `γ`, temperature/noise, lattice length `L`
- **Procedure**:
  1. Start with a delocalized Bloch state or broad packet and turn on `E`.
  2. Measure the inverse participation ratio / width to verify localization to a few Wannier-Stark states.
  3. Increase dephasing `γ` and observe the decay of Bloch oscillations and transition toward diffusive transport.
  4. Vary `E` and map the localization length vs field strength.
- **What to Measure / Observe**: Packet width / localization length, damping time of `⟨x⟩(t)`, mean drift velocity, and steady-state spread.
- **Physics / Math**: The Wannier-Stark Hamiltonian `H = -J Σ(|n⟩⟨n+1| + h.c.) + q E a Σ n |n⟩⟨n|` has ladders of localized eigenstates separated by `q E a`, with localization length `L_W ~ 2J / (q E a)`. Coupling to dephasing or phonons destroys phase coherence over `T_2`, damping Bloch oscillations and yielding steady drift/diffusion.
- **Follow-up Question**: How does the localization length scale with `J / (q E a)`, and at what dephasing rate does the oscillation contrast drop to half?

### Experiment 64: AC-Driven Bloch Dynamics and Resonant Tunneling
- **Simulation / Preset**: `bloch` — (Pending implementation; canonical model target)
- **Parameters to Change**: DC field `E_dc`, AC drive amplitude and frequency `ω_ac`, lattice bias/step
- **Procedure**:
  1. Add a small AC modulation `E(t) = E_dc + E_ac cos(ω t)` to the static field.
  2. Sweep `ω` through the Bloch frequency `ω_B = q E_dc a / ħ` and look for resonant enhancement of mean position or current.
  3. Compare `ω = ω_B` against off-resonant `ω = 0.5 ω_B` and `2 ω_B`.
  4. Vary `E_ac` and observe photon-assisted tunneling / dynamic localization.
- **What to Measure / Observe**: Mean displacement per cycle, oscillation amplitude, resonant peak width, and packet width.
- **Physics / Math**: Photon-assisted tunneling occurs when `n ħ ω ≈ q E_dc a` matches Wannier-Stark level spacing. In the high-frequency limit, a strong AC field renormalizes the effective hopping `J_eff = J J_0(q E_ac a / (ħ ω))` (dynamic localization), where `J_0` is the zeroth-order Bessel function and its zeros suppress transport.
- **Follow-up Question**: Where in `E_ac / ω` does the dynamic-localization zero appear, and does it match the first zero of `J_0`?

---

## 43. Nonlinear Ocean Waves (`ocean_wave`)

### Experiment 65: Gravity-Capillary Dispersion and Wave Period
- **Simulation / Preset**: `ocean_wave` — Swell (`swell`) and Capillary Ripples (`capillary_ripples`)
- **Parameters to Change**: `wavelength` (Wavelength), `gravity` (Gravity), `capillary` (Capillary), `wave_height` (Wave Height)
- **Procedure**:
  1. Load `swell` (`λ = 48 m`, `h = 0.7 m`, `g = 9.81`, `σ = 0.074`) and record `Period`, `Steepness`, and `Wave Energy`.
  2. Lower `wavelength` to `8 m` and then `4 m`; observe `Period` shortening and the transition toward capillary influence.
  3. Load `capillary_ripples` (`λ = 5 m`, `σ = 0.15`) and compare against setting `capillary = 0`.
  4. Set `gravity = 0` with `capillary > 0` to isolate pure capillary waves.
- **What to Measure / Observe**: `Period` (`2π / ω`), `Steepness` (`h k`), `Wave Energy` (`J/m²`), and wave-pattern scale.
- **Physics / Math**: The dispersion relation `ω² = g k + σ k³` with `k = 2π / λ` gives phase speed `c_p = sqrt(g/k + σ k)`. Gravity dominates long waves (`k → 0`), while capillary tension `σ` dominates short wavelengths below `λ_c = 2π sqrt(σ / (ρ g)) ≈ 1.7 cm` for water. `Wave Energy` scales as `0.5 g Σ A_i²`, and steepness `h k` controls Stokes nonlinearity.
- **Follow-up Question**: At what wavelength do gravity and capillary terms contribute equally, and how does setting `gravity = 0` change the `Period` scaling with `λ`?

### Experiment 66: Storm Sea, Spectrum Width, and Directional Spreading
- **Simulation / Preset**: `ocean_wave` — Storm Sea (`storm_sea`) and Ship Wake (`ship_wake`)
- **Parameters to Change**: `wind_speed` (Wind Speed), `spectrum_width` (Spectrum Width), `wave_height`, `seed`
- **Procedure**:
  1. Load `storm_sea` (`h = 1.8 m`, `λ = 22 m`, `wind = 24 m/s`, `spectrum_width = 0.9`).
  2. Record `Steepness`, `Wave Energy`, and `Period`; observe irregular crossed wave crests and foam highlighting.
  3. Reduce `spectrum_width` to `0.1` and compare the regular wave train against the broad storm spectrum.
  4. Lower `wind_speed` to `2 m/s` and vary `seed` to see how directional phases reorganize the interference pattern.
- **What to Measure / Observe**: `Steepness`, `Wave Energy`, `Period`, foam/crest density, and buoy trajectories.
- **Physics / Math**: Twelve directional components with spread angle proportional to `spectrum_width` and wind amplification `1 + 0.8·wind/30` are superposed. Larger `spectrum_width` distributes wave energy across directions and frequencies, creating short-crested interference and steeper local crests (`foam` rendering highlights high slopes) rather than a single plane wave.
- **Follow-up Question**: Why does widening `spectrum_width` raise peak local steepness without changing the reported `Wave Energy`, and how does `wind_speed` scale total energy?

### Experiment 67: Rogue Wave Steepening and Impulse Disturbances
- **Simulation / Preset**: `ocean_wave` — Rogue Wave (`rogue_wave`) and Ship Wake (`ship_wake`)
- **Parameters to Change**: `wave_height`, `wavelength`, `capillary`, `time_scale`, pointer click
- **Procedure**:
  1. Load `rogue_wave` (`h = 2.6 m`, `λ = 36 m`, `wind = 14 m/s`) and observe localized constructive peaks exceeding surrounding crests.
  2. Raise `wave_height` toward `4.0 m` and watch `Steepness` approach nonlinear breaking limits.
  3. Load `ship_wake` and click on the surface to inject expanding radial impulse rings.
  4. Vary `time_scale` from `0.3` to `3.0` to watch ring expansion and buoy advection slower/faster.
- **What to Measure / Observe**: `Steepness`, `Wave Energy`, `Wave Height`, radial ring expansion speed, and buoy orbital drift.
- **Physics / Math**: The height field adds a Stokes-like second harmonic `0.5·steep·cos²θ·sinθ` where `steep = min(h k, 0.85)`, producing sharper crests and flatter troughs. Pointer impulses inject a decaying ring `A·exp(-0.25(r - 3t)²)·cos(3(r - 3t))·(1 - t/6)` that propagates radially at speed `3` and decays over `6 s`.
- **Follow-up Question**: How does the impulse ring's radial speed compare with the linear gravity-wave group velocity at the dominant wavelength?

---

## 44. Darcy Flow in Porous Media (`porous_flow`)

### Experiment 68: Darcy Flux and Pressure-Driven Permeability
- **Simulation / Preset**: `porous_flow` — (Pending implementation; canonical model target)
- **Parameters to Change**: Permeability `k`, viscosity `μ`, pressure drop `Δp`, domain length `L`
- **Procedure**:
  1. Once implemented, apply a fixed pressure drop across a homogeneous porous slab and solve for the pressure field and Darcy velocity `q = -(k/μ) ∇p`.
  2. Measure total flux per unit width and verify linear scaling with `Δp`.
  3. Sweep permeability `k` and viscosity `μ` independently.
  4. Compare the resulting flux with the analytical 1D Darcy prediction.
- **What to Measure / Observe**: Darcy flux `q`, pressure gradient `|∇p|`, effective permeability, and flow rate.
- **Physics / Math**: Darcy's law `q = -(k/μ) ∇p` coupled with incompressibility `∇·q = 0` yields the elliptic pressure equation `∇·((k/μ) ∇p) = 0`. In 1D steady flow, flux is constant and pressure drops linearly, with discharge proportional to `k Δp / (μ L)`.
- **Follow-up Question**: Does doubling `k` or halving `μ` exactly double the flux, and how does the pressure profile deviate once `k(x,y)` becomes heterogeneous?

### Experiment 69: Heterogeneous Permeability and Preferential Channeling
- **Simulation / Preset**: `porous_flow` — (Pending implementation; canonical model target)
- **Parameters to Change**: Permeability contrast `k_high / k_low`, correlation length / layering, porosity `φ`
- **Procedure**:
  1. Generate a heterogeneous permeability field with high- and low-permeability zones or layers.
  2. Solve for pressure and velocity, and visualize streamlines / flux magnitude.
  3. Raise the permeability contrast and observe flow concentrating into high-`k` channels.
  4. Compare an isotropic random field against horizontal vs vertical layered strata.
- **What to Measure / Observe**: Effective permeability `k_eff`, flux concentration, tortuosity, pressure contours, and breakthrough time.
- **Physics / Math**: In layered media, flow parallel to layers averages permeability arithmetically (`⟨k⟩`), while flow perpendicular to layers gives the harmonic mean `⟨1/k⟩^{-1}`. High-contrast channels dominate total flux (`q ∝ k`), creating preferential paths and trapping fluid in low-`k` pockets.
- **Follow-up Question**: Why does a horizontally layered medium conduct more flux than the same layers oriented vertically, and how large is the contrast?

### Experiment 70: Tracer Advection, Breakthrough, and Reynolds Regime
- **Simulation / Preset**: `porous_flow` — (Pending implementation; canonical model target)
- **Parameters to Change**: Injection rate, molecular diffusion `D_m`, dispersivity, particle count, porosity
- **Procedure**:
  1. Inject tracer particles or concentration at the inlet and advect them with the Darcy velocity field plus dispersion.
  2. Record the breakthrough curve at the outlet and its arrival-time spread.
  3. Increase injection speed to compare advective-dominated vs diffusive spreading.
  4. Check the particle/grain Reynolds number `Re = ρ q d / μ` and note when Darcy's linear regime breaks down.
- **What to Measure / Observe**: Breakthrough time, tracer front width, recovery fraction, dispersion coefficient, and `Re`.
- **Physics / Math**: Tracer transport obeys advection-dispersion `∂c/∂t + ∇·(q c) = ∇·(D ∇c)` with mechanical dispersion proportional to pore velocity. Faster flow sharpens arrival but broadens longitudinal dispersion through velocity heterogeneity; Darcy's law remains valid while `Re = ρ q d / μ < 1` (laminar creeping flow).
- **Follow-up Question**: How does increasing permeability contrast widen the breakthrough curve even at fixed mean velocity, and where does the Darcy approximation fail?

---

## 45. Thermodynamic Heat Engine (`heat_engine`)

### Experiment 71: Carnot Cycle Efficiency and Reservoir Temperatures
- **Simulation / Preset**: `heat_engine` — (Pending implementation; canonical model target)
- **Parameters to Change**: Hot reservoir `T_h`, cold reservoir `T_c`, compression/expansion ratio, working gas `γ`
- **Procedure**:
  1. Once implemented, run an ideal Carnot cycle between `T_h` and `T_c` and record heat absorbed `Q_h`, heat rejected `Q_c`, and net work `W = Q_h - Q_c`.
  2. Compute efficiency `η = W / Q_h` and compare with `1 - T_c / T_h`.
  3. Vary `T_c` upward toward `T_h` and observe how efficiency falls to zero.
  4. Inspect the `P–V` loop and `T–S` diagram to verify isothermal and adiabatic legs.
- **What to Measure / Observe**: Efficiency `η`, net work `W`, `Q_h`, `Q_c`, entropy change per cycle, and `P–V` loop area.
- **Physics / Math**: For an ideal gas in a reversible Carnot cycle (two isotherms + two adiabats `T V^{γ-1} = const`), `Q_h = n R T_h ln(V_2/V_1)`, `Q_c = n R T_c ln(V_3/V_4)`, and `η_Carnot = 1 - T_c/T_h`. By the second law, no cycle between the same reservoirs can exceed this bound, and reversible cycles satisfy `ΔS_total = 0`.
- **Follow-up Question**: How does `η` change when `T_h` is raised by 50% vs lowering `T_c` by 50%, and why is the absolute-temperature ratio essential?

### Experiment 72: Otto / Stirling Cycles and Compression Ratio
- **Simulation / Preset**: `heat_engine` — (Pending implementation; canonical model target)
- **Parameters to Change**: Compression ratio `r`, heat addition, working fluid `γ`, regeneration efficiency
- **Procedure**:
  1. Compare a constant-volume heat-addition Otto cycle against an isothermal-regenerator Stirling cycle.
  2. Sweep compression ratio `r` from `2` to `10` and measure net work per cycle and efficiency.
  3. Compare `η` against ideal predictions `η_Otto = 1 - r^{1-γ}` and `η_Stirling = 1 - T_c/T_h`.
  4. Add finite-time or non-adiabatic losses and observe efficiency degradation.
- **What to Measure / Observe**: Efficiency `η`, net work `W`, peak pressure/temperature, and loss fraction per cycle.
- **Physics / Math**: In an ideal Otto cycle, adiabatic compression raises temperature before isochoric heating, yielding `η = 1 - r^{1-γ}`; a perfectly regenerated Stirling cycle achieves Carnot efficiency `1 - T_c/T_h`, whereas irreversibilities (finite heat transfer, friction, non-reversible regeneration) reduce work and generate entropy.
- **Follow-up Question**: How does raising `γ` from `1.4` to `1.67` change Otto efficiency at `r = 8`, and how much does imperfect regeneration penalize Stirling efficiency?

### Experiment 73: Entropy Production, Irreversibility, and Work Extraction
- **Simulation / Preset**: `heat_engine` — (Pending implementation; canonical model target)
- **Parameters to Change**: Piston speed / cycle time, heat-transfer coefficient, friction, `T_h`, `T_c`
- **Procedure**:
  1. Run a cycle very slowly (quasistatic limit) and measure `η` and total entropy production `ΔS_tot`.
  2. Speed up the piston stroke so heat transfer and gas relaxation become finite-time.
  3. Record work per cycle and `ΔS_tot` across cycle durations.
  4. Add mechanical friction or a thermal leak between reservoirs and measure the resulting efficiency loss.
- **What to Measure / Observe**: Work per cycle `W`, efficiency `η`, entropy generated per cycle, heat leak, and temperature gap `T_h - T_c`.
- **Physics / Math**: Total entropy change per cycle is `ΔS_tot = -Q_h/T_h + Q_c/T_c + S_gen ≥ 0`. In the quasistatic limit `S_gen → 0` and `η → η_Carnot`; finite-time operation requires a temperature difference to drive heat transfer, raising `S_gen`, increasing `Q_c`, and reducing extractable work (entropy production = lost available work `T_c ΔS_tot`).
- **Follow-up Question**: Does maximum power extraction occur at an intermediate cycle speed rather than the quasistatic limit, and how does `W` trade off against `η`?

---

## 46. Special Relativity Doppler (`relativity`)

### Experiment 74: Longitudinal Relativistic Doppler Shift
- **Simulation / Preset**: `relativity` — (Pending implementation; canonical model target)
- **Parameters to Change**: Source speed `β = v/c`, emission frequency `f_0`, observer/source approach vs recession
- **Procedure**:
  1. Once implemented, emit periodic wavefronts from a source moving along the line of sight.
  2. Measure received frequency for approaching (`β > 0`) and receding (`β < 0`) motion.
  3. Sweep `β` from `0.0` through `0.5`, `0.8`, to `0.95` and compare against classical Doppler predictions.
  4. Verify that the geometric Doppler factor combines with time dilation `γ = 1 / sqrt(1 - β²)`.
- **What to Measure / Observe**: Observed frequency `f_obs`, Doppler factor `D`, wavelength compression/stretching, and wavefront spacing.
- **Physics / Math**: Relativistic longitudinal Doppler shift is `f_obs = f_0 · sqrt((1 + β)/(1 - β))` for approach and `f_0 · sqrt((1 - β)/(1 + β))` for recession, equivalent to `D = 1 / [γ(1 - β cos θ)]`. At `β → 1`, wavefronts bunch tightly ahead of the source and stretch behind, producing a blue-shift ahead and red-shift behind.
- **Follow-up Question**: At `β = 0.8`, what is the ratio between approaching and receding observed frequencies, and how does it compare with the non-relativistic formula?

### Experiment 75: Transverse Doppler Shift and Time Dilation
- **Simulation / Preset**: `relativity` — (Pending implementation; canonical model target)
- **Parameters to Change**: Angle `θ` between velocity and observation direction, `β`, clock proper time
- **Procedure**:
  1. Set the observer perpendicular to the source velocity (`θ = 90°`) at fixed `β`.
  2. Measure the observed frequency and compare it with the rest frequency `f_0`.
  3. Rotate `θ` continuously from `0°` to `180°` and plot `f_obs(θ)`.
  4. Compare the `θ = 90°` shift with the classical prediction (which is zero).
- **What to Measure / Observe**: Observed frequency at `θ = 90°`, angular Doppler curve `f_obs(θ)`, and clock-tick rate.
- **Physics / Math**: With time dilation, the transverse Doppler factor is `D = 1/γ = sqrt(1 - β²)`, so even at `θ = 90°` the received frequency is red-shifted by `sqrt(1 - β²)` purely from moving-clock time dilation. For general angle, `D = sqrt(1 - β²) / (1 - β cos θ)`, which is red-shifted at `90°` and blue-shifted only when `cos θ > β`.
- **Follow-up Question**: At what angle `θ` does the observed frequency equal `f_0` when `β = 0.6`, and why is it not `90°`?

### Experiment 76: Relativistic Aberration and Beaming
- **Simulation / Preset**: `relativity` — (Pending implementation; canonical model target)
- **Parameters to Change**: `β`, isotropic emission pattern, observer frame tilt, intensity/amplitude weighting
- **Procedure**:
  1. Emit isotropic rays or a spherical wave in the source rest frame and transform to the lab frame at increasing `β`.
  2. Observe rays bunching forward into a narrow cone as `β → 1`.
  3. Measure the half-angle containing half the emitted photons / power.
  4. Compare observed intensity in forward vs backward directions.
- **What to Measure / Observe**: Aberration angle `cos θ' = (cos θ - β)/(1 - β cos θ)`, beaming half-angle, forward/backward intensity ratio, and apparent source shape.
- **Physics / Math**: Lorentz transformation of light directions gives aberration `cos θ' = (cos θ - β)/(1 - β cos θ)` and solid-angle compression `dΩ' = dΩ / [γ²(1 - β cos θ)²]`. Combined with photon energy shift `D`, intensity is beamed as `D^4` (or `D^3` for specific intensity), concentrating radiation into a forward cone of width `~ 1/γ`.
- **Follow-up Question**: At `β = 0.9` (`γ ≈ 2.29`), what fraction of solid angle lies inside the forward `1/γ` cone, and how does that relate to relativistic beaming in astrophysical jets?



---

## 47. Spiral Galaxy Density Waves (`spiral_galaxy`)

### Experiment 77: Differential Rotation and Spiral Density-Wave Pattern Speed
- **Simulation / Preset**: `spiral_galaxy` — (Pending implementation; canonical model target)
- **Parameters to Change**: Galactic rotation curve / central mass `M`, disk radius, pattern speed `Ω_p`, number of spiral arms `m`, Toomre stability parameter `Q`
- **Procedure**:
  1. Once implemented, initialize a differentially rotating stellar/gas disk with an imposed two-arm (`m = 2`) density-wave perturbation.
  2. Measure angular velocity `Ω(r)` and epicyclic frequency `κ(r)` across radii; verify the wave pattern rotates rigidly at `Ω_p` while stars pass through the arms.
  3. Sweep `Ω_p` across the corotation radius where `Ω(r) = Ω_p` and inspect inner/outer Lindblad resonances where `m(Ω(r) - Ω_p) = ±κ(r)`.
  4. Vary disk self-gravity and observe whether a steady trailing spiral wave or transient clumps dominate.
- **What to Measure / Observe**: Pattern speed `Ω_p`, orbital speed `v_c = r Ω(r)`, epicyclic frequency `κ(r)`, arm pitch angle, and surface-density contrast between arm and inter-arm regions.
- **Physics / Math**: Lin-Shu density-wave theory treats spiral arms as self-sustaining gravitational waves rather than fixed material sheets. For a flat rotation curve `v_c = const`, `Ω = v_c / r` and `κ = √2 Ω`; stars on epicyclic orbits compress gas as they cross the wave, while the pattern phase speed stays rigid at `Ω_p`. Resonances occur at `Ω_p = Ω ± κ/m`, and Toomre stability `Q = κ σ / (π G Σ) > 1` suppresses local axisymmetric collapse.
- **Follow-up Question**: At the corotation radius `Ω(r) = Ω_p`, what is the relative velocity between stars and the spiral arms, and why do spiral star-forming shocks typically sit slightly inside corotation?

### Experiment 78: Toomre Q Stability, Swing Amplification, and Transient Spirals
- **Simulation / Preset**: `spiral_galaxy` — (Pending implementation; canonical model target)
- **Parameters to Change**: Toomre `Q`, disk surface density `Σ`, velocity dispersion `σ`, shear rate `dΩ/d ln r`, seed perturbation
- **Procedure**:
  1. Start a shearing disk with a small localized density perturbation and moderate `Q`.
  2. Watch differential shear wind the perturbation into leading and then trailing spiral filaments, with temporary amplification during shear reversal (swing amplification).
  3. Lower `Q` below `1` and observe runaway fragmentation into bound clumps; raise `Q` to `3` and verify that density waves damp rapidly.
  4. Change the shear rate (rotation-curve flatness) and compare growth rate and arm count.
- **What to Measure / Observe**: Amplitude growth rate of density perturbation, `Q` value, number of transient arms, and formation of bound clumps vs smooth wave damping.
- **Physics / Math**: Swing amplification arises because epicyclic motion and differential shear convert a leading wave into a trailing wave with larger amplitude, controlled by `X = κ² / (4 Ω²)` and `Q`. For `Q < Q_crit ≈ 1`, axisymmetric gravitational instability dominates and fragments the disk; for `Q ≳ 1`, non-axisymmetric swing amplification still boosts trailing spirals transiently without immediate local collapse.
- **Follow-up Question**: Why does strong differential shear wind an initially radial perturbation into trailing spirals faster than a rigidly rotating disk, and how does `Q` shift the fragmentation threshold?

### Experiment 79: Bar Formation, Lindblad Resonance, and Wave-Material Separation
- **Simulation / Preset**: `spiral_galaxy` — (Pending implementation; canonical model target)
- **Parameters to Change**: Perturbation mode `m = 1` or `m = 2`, central bulge/disk mass ratio, pattern speed `Ω_p`, disk self-gravity
- **Procedure**:
  1. Seed a `m = 2` perturbation in the inner disk and track how it grows into a rotating central bar.
  2. Overlay material trajectories (tagged stars) on the density field to contrast material orbiting through the pattern vs rigid pattern rotation.
  3. Vary `Ω_p` and identify where inner and outer Lindblad resonances fall relative to the bar ends.
  4. Add a central mass concentration and observe how it modifies bar rotation and resonance radii.
- **What to Measure / Observe**: Bar pattern speed `Ω_p`, bar length, Lindblad resonance radii, streamlines, and orbit shapes (closed periodic orbits vs chaotic orbits).
- **Physics / Math**: A rotating non-axisymmetric potential supports closed periodic stellar orbits elongated with the bar, preserving the bar shape even as stars circulate through it. Corotation and Lindblad resonances (`Ω_p = Ω ± κ/2`) channel angular momentum outward and define orbital families; a large central mass concentration can absorb inner bar orbits and weaken or suppress the bar.
- **Follow-up Question**: Why can a bar persist indefinitely even though every individual star makes many full revolutions, and how do the resonance radii move when `Ω_p` increases?

---

## 48. Phyllotaxis Golden Angle (`phyllotaxis`)

### Experiment 80: Divergence Angle and Fibonacci Parastichy Families
- **Simulation / Preset**: `phyllotaxis` — (Pending implementation; canonical model target)
- **Parameters to Change**: Divergence angle `δ` (golden angle ≈ `137.50776°`), number of organs/florets `N`, radial scaling `r_n ∝ √n`
- **Procedure**:
  1. Once implemented, generate a spiral of primordia using the golden angle `δ = 180° (3 - √5) ≈ 137.508°` and observe the central packing pattern.
  2. Count clockwise and counter-clockwise parastichies near the rim; verify adjacent counts form consecutive Fibonacci numbers (`5, 8, 13, 21`).
  3. Perturb `δ` away from `137.508°` by `±0.5°`, `±2°`, and `±5°` and observe splitting into new families or distinct radial spokes.
  4. Vary total organ count `N` and measure how visible parastichy indices increase with `N`.
- **What to Measure / Observe**: Parastichy pair `(m, n)`, gap uniformity, minimum neighbor distance, and radial density.
- **Physics / Math**: In Vogel's model `θ_n = n δ`, `r_n = c √n`, the golden angle `δ_g = 2π(1 - 1/φ)` is the most irrational rotation number (worst rational approximation by continued fractions), so successive points avoid aligning on spokes and achieve uniform area packing. Visible parastichies correspond to nearby rational approximants to `δ/(2π)`, which are consecutive Fibonacci ratios.
- **Follow-up Question**: Why does the golden angle minimize clumping compared with rational angles such as `120°` or `144°`, and how does the best rational approximant change as `δ` deviates from `δ_g`?

### Experiment 81: Rational Plateaus, Parastichy Shifts, and Organ Packing
- **Simulation / Preset**: `phyllotaxis` — (Pending implementation; canonical model target)
- **Parameters to Change**: Divergence angle `δ` swept across rational values (`1/2, 1/3, 2/5, 3/8`), radial growth exponent, primordial inhibition radius
- **Procedure**:
  1. Sweep `δ` across a narrow window around the golden angle and record the dominant parastichy pair `(m, n)`.
  2. Locate narrow plateaus where parastichy order remains constant and sharp transition points where the dominant spiral shifts by adding two Fibonacci indices.
  3. Compare `δ = 120°` (3-fold whorls), `δ = 144°` (5-fold), and `δ = 137.508°`.
  4. Change radial growth (linear vs square-root) and observe compactness and boundary shape.
- **What to Measure / Observe**: Dominant parastichy pair, transition angles, nearest-neighbor angular gaps, and deviation from uniform disk packing.
- **Physics / Math**: Continued-fraction expansions of `α = δ / (2π)` determine parastichy families: whenever `α` crosses a rational `p/q`, the `q`-fold spoke becomes dominant, producing whorled rings instead of spirals. Near the golden angle, the continued fraction is all `1`s (`[0; 1, 1, 1, ...]`), yielding the highest shift order and smoothest packing; changing the radial growth law alters the ratio of radial to angular spacing (plastochron ratio).
- **Follow-up Question**: At `δ = 144°` (`2/5` turn), why do organs organize into five radial rays rather than interleaved spirals, and how does the plastochron ratio control arm slope?

### Experiment 82: Primordial Inhibition and Spiral-to-Whorl Transitions
- **Simulation / Preset**: `phyllotaxis` — (Pending implementation; canonical model target)
- **Parameters to Change**: Inhibitory field radius/strength, growth rate, insertion interval, apical ring radius, bifurcation parameter
- **Procedure**:
  1. Run an iterative phyllotaxis model where each new primordium appears at the location of weakest inhibition around the meristem ring.
  2. Observe the spontaneous selection of the golden-angle spiral without prescribing `δ` externally.
  3. Increase the inhibition radius or change the apical ring radius and watch transitions between spiral (`137.5°`) and decussate/whorled (`90°` / `180°`) patterns.
  4. Inspect how early primordia perturbations shift the final phyllotactic mode.
- **What to Measure / Observe**: Self-organized divergence angle `δ`, parastichy pair, bifurcation transitions, and sensitivity to early geometry.
- **Physics / Math**: Hofmeister-Douady auxin-depletion models place each new primordium at the minimum of an inhibitory potential on the generative circle, making the golden angle an attractor of the dynamical system. Changing the relative radii of the inhibitory field and meristem apex moves the system across bifurcations (spiral → whorled), showing that phyllotaxis arises from self-organized geometry rather than an encoded global angle.
- **Follow-up Question**: When the inhibitory radius is increased past the transition point, does the pattern jump to `180°` (distichous/decussate) or `120°` (tricussate), and why are rational whorls robust once selected?

---

## 49. 2D Phonon Lattice (`phonon_lattice`)

### Experiment 83: Acoustic Dispersion Relation and Group Velocity
- **Simulation / Preset**: `phonon_lattice` — (Pending implementation; canonical model target)
- **Parameters to Change**: Spring stiffness `K`, atomic mass `m`, lattice spacing `a`, wavevector `k`, damping `γ`
- **Procedure**:
  1. Once implemented, initialize a 2D square lattice of masses with a single plane-wave phonon mode of wavevector `k` and small amplitude.
  2. Measure oscillation frequency `ω(k)` for values of `k` from `0` to the Brillouin-zone edge `π/a`.
  3. Compare longitudinal and transverse branch frequencies and verify the long-wavelength acoustic limit `ω ≈ c_s |k|`.
  4. Compute group velocity `v_g = dω/dk` from neighboring `k` modes and inspect whether energy stays localized to the wave packet with `γ = 0`.
- **What to Measure / Observe**: Mode frequency `ω(k)`, sound speed `c_s`, group velocity `v_g`, polarization direction of atomic displacements, and energy conservation with `γ = 0`.
- **Physics / Math**: In a 2D monatomic lattice with nearest-neighbor springs `K`, linearized equations `m ü = K Δ² u` yield acoustic dispersion `ω(k) = 2 sqrt(K/m) |sin(k a / 2)|` along each axis. Long wavelengths (`ka ≪ 1`) give the isotropic Debye continuum `ω ≈ c_s k` with `c_s = a sqrt(K/m)`; near the Brillouin edge `k = π/a`, dispersion flattens (`dω/dk → 0`) because adjacent atoms move out of phase.
- **Follow-up Question**: How does doubling spring stiffness `K` change sound speed `c_s` versus doubling mass `m`, and why does `ω(k)` flatten at the Brillouin zone boundary?

### Experiment 84: Wave Packet Spreading, Superposition, and Interference
- **Simulation / Preset**: `phonon_lattice` — (Pending implementation; canonical model target)
- **Parameters to Change**: Initial wave-packet width `σ₀`, central wavevector `k₀`, stiffness `K`, mass `m`, pointer impulse
- **Procedure**:
  1. Launch a localized Gaussian displacement packet and track its centroid and width over time.
  2. Measure spreading rate as a function of `σ₀` and `k₀`; compare against dispersive spreading from `ω(k)` curvature `d²ω/dk²`.
  3. Launch two packets toward each other and verify linear superposition during collision.
  4. Click on the lattice to inject a point impulse and observe circular wavefronts expanding at the acoustic velocity.
- **What to Measure / Observe**: Packet centroid, envelope width `σ(t)`, group speed, wavefront radius vs time, and energy conservation.
- **Physics / Math**: A wave packet is a Fourier superposition of normal modes evolving as `exp(i(k·x - ω(k)t))`. Because `ω(k)` is nonlinear, curvature `ω''(k)` causes dispersive spreading (`σ²(t) ≈ σ₀² + (v_g' t)²`), while linearity guarantees that colliding phonons pass through one another without scattering. A point impulse excites all modes coherently, forming an expanding ring of radius `r ≈ c_s t` in the continuum limit.
- **Follow-up Question**: Why does a shorter packet (smaller `σ₀`) spread proportionally faster, and how does `ω(k)` curvature near `k = π/(2a)` compare with near `k = 0`?

### Experiment 85: Thermal Equilibration, Defects, and Diatomic Band Gap
- **Simulation / Preset**: `phonon_lattice` — (Pending implementation; canonical model target)
- **Parameters to Change**: Initial temperature / velocity RMS, damping `γ`, defect mass or missing bonds, two-sublattice mass ratio `m₁ / m₂`
- **Procedure**:
  1. Prepare random initial velocities (or a hot zone) with `γ = 0` and observe kinetic and potential energy redistribution across modes.
  2. Introduce a heavy or missing-atom defect and observe scattering/reflection of a passing phonon packet.
  3. Switch to a diatomic lattice (`m₁ ≠ m₂`) and observe splitting into an acoustic branch and a high-frequency optical branch.
  4. Sweep frequency across the forbidden band gap and verify that modes in the gap do not propagate.
- **What to Measure / Observe**: Energy partition between kinetic and potential, equipartition per mode, packet transmission/reflection at a defect, and acoustic/optical dispersion branches with band gap.
- **Physics / Math**: Linear lattice vibrations decouple into normal modes; in the harmonic limit each mode conserves its own energy, while nonlinear springs or thermal equilibration distribute energy across modes (`k_B T/2` per quadratic degree of freedom). A mass defect breaks translational symmetry, creating localized vibrational modes plus scattering. A diatomic chain with masses `m₁, m₂` has acoustic `ω_∝` and optical `ω_+` branches separated by a band gap `ω_opt(0) - ω_ac(π/a)` where no propagating wave exists.
- **Follow-up Question**: Why does a localized impurity in a 1D/2D lattice scatter short-wavelength phonons more strongly than long-wavelength phonons, and how wide is the band gap when `m₁ ≫ m₂`?

---

## 50. Relativistic Orbit Precession (`precession`)

### Experiment 86: Perihelion Advance and Weak-Field Scaling
- **Simulation / Preset**: `precession` — (Pending implementation; canonical model target)
- **Parameters to Change**: Central mass `M` (or `GM/c²`), semi-major axis `a`, eccentricity `e`, speed of light `c`, initial orbital velocity
- **Procedure**:
  1. Once implemented, initialize an eccentric orbit (`e ≈ 0.2`) in a 1PN post-Newtonian (or Schwarzschild) potential and track successive perihelion angles.
  2. Measure the perihelion advance `Δφ` per orbit and compare with the weak-field formula `6π G M / (c² a (1 - e²))`.
  3. Keep `a` fixed and sweep eccentricity `e` from `0` to `0.8`; then vary semi-major axis `a` across an order of magnitude.
  4. Reduce `1/c²` toward zero (Newtonian limit) and verify that `Δφ` vanishes.
- **What to Measure / Observe**: Perihelion angle per orbit `Δφ`, orbital period `T`, semi-major axis `a`, eccentricity `e`, and specific orbital energy vs angular momentum.
- **Physics / Math**: The 1PN Schwarzschild equation of motion adds an attractive `-3 G M L² / (c² r³)` term to the effective potential, yielding `a_r = -GM/r²` plus relativistic corrections. Integrating the apsidal precession over one radial period gives `Δφ = 6π G M / (c² a (1 - e²))` radians per orbit, explaining Mercury's `43 arcsec/century` anomaly. Precession increases for tighter orbits (`a⁻¹`) and higher eccentricity (`(1 - e²)⁻¹`).
- **Follow-up Question**: How much larger is `Δφ` at `e = 0.8` than for a circular orbit at the same `a`, and why does Mercury's precession require only a tiny post-Newtonian correction?

### Experiment 87: Inverse-R³ Perturbation vs Newtonian Retrograde Precession
- **Simulation / Preset**: `precession` — (Pending implementation; canonical model target)
- **Parameters to Change**: Relativistic correction strength `α` in `V_eff`, angular momentum `L`, perturbation sign, integration step `dt`
- **Procedure**:
  1. Compare an orbit with the exact Newtonian potential (`α = 0`) against the 1PN correction (`α = +1`, attractive `-α/r³`).
  2. Add an independent `-1/r³` or quadrupole perturbation of varying strength and sign (`α` positive vs negative) and observe prograde vs retrograde precession.
  3. Track apsidal angle over many orbits using an RK4 or symplectic integrator at two `dt` values to verify numerical convergence.
  4. Compare a nearly circular orbit against a highly eccentric one at the same perihelion distance.
- **What to Measure / Observe**: Per-orbit apsidal rotation sign and magnitude, conservation of energy and angular momentum, and numerical drift at coarse `dt`.
- **Physics / Math**: By perturbation theory around Keplerian motion, an added `-α/r³` term in the effective potential shifts the radial oscillation frequency relative to the azimuthal frequency and causes prograde precession for `α > 0`. A negative `α` (repulsive `r⁻³` or strong external quadrupole) reverses the shift and produces retrograde precession. Coarse `dt` in non-symplectic RK4 introduces secular energy drift that can masquerade as spurious precession.
- **Follow-up Question**: Why does the sign of the `1/r³` term determine whether the perihelion advances or regresses, and how can you distinguish numerical drift from physical precession?

### Experiment 88: Strong-Field Zoom-Whirl and ISCO Plunge
- **Simulation / Preset**: `precession` — (Pending implementation; canonical model target)
- **Parameters to Change**: Periastron distance `r_p` relative to Schwarzschild radius `r_s = 2GM/c²`, angular momentum `L`, energy `E`, `dt`
- **Procedure**:
  1. Gradually reduce the initial periastron distance `r_p` toward `3 r_s` (ISCO region) while keeping the orbit bound.
  2. Observe the transition from weak-field ellipses to strong-field zoom-whirl orbits: rapid azimuthal winding near periastron followed by a long excursion to apastron.
  3. Push `r_p` below the critical unstable circular orbit and watch the orbit plunge into the center.
  4. Record the number of whirl rotations per orbit as `r_p` approaches the separatrix; compare with strong-field post-Newtonian expansion.
- **What to Measure / Observe**: Whirl count `Δφ / 2π` per radial cycle, stability of the orbit, energy `E` and `L`, and plunge time.
- **Physics / Math**: In the Schwarzschild effective potential `V_eff(r) = -GM/r + L²/(2r²) - G M L²/(c² r³)`, the extra attractive term deepens the well and pushes the innermost stable circular orbit (ISCO) out to `r_ISCO = 6 GM/c² = 3 r_s`. As `r_p` approaches the unstable circular orbit, `dφ/dr` diverges at periastron, producing arbitrarily many whirls before radial escape or plunge.
- **Follow-up Question**: What happens to the whirl count and orbital period as `r_p` approaches the unstable circular orbit, and why does the weak-field formula `6π GM / (c² a(1 - e²))` underpredict precession in the strong-field regime?

---

## 51. Slime Mold (`slime_mold`)

### Experiment 89: Network Formation from Dispersed Food Patches
- **Simulation / Preset**: `slime_mold` — Foraging Network (`foraging_network`)
- **Parameters to Change**: `agents`, `sensor_angle_deg`, `sensor_offset`, `turn_angle_deg`, `decay`, `diffusion`
- **Procedure**:
  1. Load `foraging_network` (`behavior_mode = foraging`, `agents = 3500`, `sensor_angle_deg = 22.5`, `sensor_offset = 9`, `turn_angle_deg = 45`, `decay = 0.04`, `diffusion = 0.35`).
  2. Let the inoculum spread from the center until the three food patches are reached and initial explorative branches form.
  3. Raise `decay` toward `0.15` (or `diffusion` toward `1.0`) to prune weak exploratory filaments, then lower `decay` back to `0.04`.
  4. Left-drag to paint an extra food patch and watch new veins reinforce toward it; right-drag a salt barrier across an existing vein and observe rerouting.
- **What to Measure / Observe**: `Trail Mass`, `Food Reached`, `Active Veins`, and the emergence of a sparse, low-cost transport network connecting the food patches.
- **Physics / Math**: Agents sense `Phi * (1 + 2 * food) - 3 * repel` at forward, forward-left, and forward-right offsets (`sensor_offset`, `sensor_angle_deg`) and steer by `±turn_angle_deg`. Positive feedback between pheromone deposition and chemotactic attraction reinforces used paths, while decay `delta` and diffusion `D` prune unused branches, yielding a trade-off between transport efficiency and network cost.
- **Follow-up Question**: How does the ratio `decay / diffusion` control the branching angle and total `Active Veins` at steady state, and what happens when `sensor_offset` is very small or very large?

### Experiment 90: Chemotaxis vs Salt Aversion Across a Repellent Barrier
- **Simulation / Preset**: `slime_mold` — Chemotaxis & Aversion (`chemotaxis`)
- **Parameters to Change**: `sensor_angle_deg`, `sensor_offset`, `decay`, `diffusion`, pointer food/repellent placement
- **Procedure**:
  1. Load `chemotaxis` (`behavior_mode = foraging`): a vertical repellent stripe occupies the center (`x = GW/2`) between the inoculum and food patches.
  2. Observe how foraging fronts avoid crossing the salt stripe while still routing around its ends toward food blobs.
  3. Right-drag across a previously open corridor to force the plasmodium to detour around the salt zone.
  4. Left-drag food directly inside or beside a repellent stripe and compare deposition vs avoidance.
- **What to Measure / Observe**: `Food Reached`, `Trail Mass`, `Active Veins`, and spatial geometry of detours around the repellent barrier.
- **Physics / Math**: The sensory value is `Phi * (1 + 2 * food) - 3 * repel`. Food acts as a positive multiplier on trail sensing, whereas repellent subtracts a negative term weighted by 3, creating a steep repulsive gradient that deflects agents unless a strong food gradient overcomes it.
- **Follow-up Question**: Can positive food reinforcement (`1 + 2 * food`) override a repellent stripe (`-3 * repel`), and under what parameter regime do agents tunnel through versus detour around salt?

### Experiment 91: Maze Shortest-Path Selection via Adaptive Flow Network (Tero–Nakagaki)
- **Simulation / Preset**: `slime_mold` — Maze Shortest Path (`maze`)
- **Parameters to Change**: `flow_gamma` (Flow Nonlinearity γ), `mortality` (Tube Mortality μ), `time_scale`
- **Procedure**:
  1. Load `maze` (`behavior_mode = maze`, `flow_gamma = 1.8`, `mortality = 0.35`).
  2. Run at `time_scale = 1.0` and observe tube diameters adjusting across short and long corridors as flow redistributes.
  3. Raise `mortality` toward `1.0` (or lower `flow_gamma` toward `1.0`) and compare how rapidly dead-end tubes are eliminated versus retained.
  4. Vary `flow_gamma` between `1.0` and `2.5`: note the sharpening of selection toward the shortest path as the nonlinear flow exponent increases.
- **What to Measure / Observe**: `Trail Mass`, `Active Veins`, and whether only the minimal-length path between inlet and outlet survives.
- **Physics / Math**: Under Poiseuille-type flow `Q = (D / L) Δp`, tube evolution obeys `dD/dt = |Q|^γ − μD`. For `γ > 1`, large-flux short paths grow superlinearly while low-flux long corridors decay at rate `μ` and shrink to zero, so the network self-organizes onto the shortest path connecting high-pressure and low-pressure terminals.
- **Follow-up Question**: Why does `γ = 1` fail to prune long parallel paths cleanly while `γ > 1` produces a unique shortest-path tube, and how does `mortality` shift the retention threshold?

### Experiment 92: Shuttle Streaming Reversal and Phase Synchronization
- **Simulation / Preset**: `slime_mold` — Shuttle Streaming (`shuttle`)
- **Parameters to Change**: `stimulus_period` (Stimulus Period), `time_scale`, `decay`
- **Procedure**:
  1. Load `shuttle` (`behavior_mode = streaming`, default `stimulus_period = 30`).
  2. Observe the periodic protoplasmic flow direction reversing back and forth across the plasmodial veins.
  3. Change `stimulus_period` from `30` down to `10` and up to `120`; note how reversal frequency scales with the drive period.
  4. Watch multiple veins a distance apart and check whether local oscillators lock into a common global phase.
- **What to Measure / Observe**: `Mode`, `Trail Mass`, `Active Veins`, and the timing/regularity of streaming reversals and cross-network synchronization.
- **Physics / Math**: Shuttle streaming is modeled as a peristaltic pressure-driven flow with period `stimulus_period`. Across connected veins, hydrodynamic coupling and shared chemical signaling entrain local oscillators, producing global phase synchronization (and transient phase slips when the period is strongly detuned).
- **Follow-up Question**: How does detuning `stimulus_period` affect the synchronization order across veins, and why do real *Physarum* veins exhibit phase waves rather than perfectly simultaneous reversals?

### Experiment 93: Habituation to Repeated Stimuli and Anticipation of Periodic Inputs
- **Simulation / Preset**: `slime_mold` — Habituation & Memory (`habituation`)
- **Parameters to Change**: `stimulus_period`, `time_scale`, `decay`, `mortality`
- **Procedure**:
  1. Load `habituation` (`behavior_mode = memory`, default `stimulus_period = 30`).
  2. Observe the plasmodium's response to repeated benign stimuli over several periods: track how the response diminishes as the organism habituates.
  3. Sweep `stimulus_period` so the regular interval matches the organism's internal relaxation timescale; watch anticipatory behavior emerge ahead of each stimulus.
  4. Use left-drag food or right-drag repellent to test whether a new salient stimulus dishabituates the memory state.
- **What to Measure / Observe**: `Trail Mass`, `Active Veins`, `Mode`, and the attenuation/anticipation cycles over successive `stimulus_period` windows.
- **Physics / Math**: Habituation and anticipation emerge from history-dependent internal state coupled to trail/pressure dynamics: repeated harmless stimuli adapt the response gain downward, whereas a periodic drive allows internal relaxation to phase-lock and build anticipation of the next stimulus.
- **Follow-up Question**: Why does the slime mold's response depend on stimulus history even though the current environmental fields are identical, and how does `stimulus_period` determine whether habituation or anticipatory resonance dominates?
