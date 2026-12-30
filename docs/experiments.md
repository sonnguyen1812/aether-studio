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
