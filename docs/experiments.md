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


---

## 52. Double Pendulum Chaos (`double_pendulum`)

### Experiment 94: Small Oscillation vs Near-Separatrix Chaos Regimes
- **Simulation / Preset**: `double_pendulum` — Small Oscillation (`periodic_small`), Chaotic (`chaotic`), Near Separatrix (`near_separatrix`), High Energy (`high_energy`)
- **Parameters to Change**: `preset`, `theta1` (Theta 1), `theta2` (Theta 2), `gravity` (Gravity), `time_scale`
- **Procedure**:
  1. Load `periodic_small` (`theta1 = 0.25 rad`, `theta2 = -0.1 rad`) and observe the regular, small-amplitude tip trail.
  2. Switch to `near_separatrix` (`theta1 = 2.4 rad`, `theta2 = 0.0 rad`) and `high_energy` (`theta1 = 3.05 rad`, `theta2 = 0.0 rad`); watch the tip trace irregular tumbling and full flips.
  3. Load `chaotic` (`theta1 = 2.094 rad = 120°`, `theta2 = 0°`) and slightly nudge `theta1` or `theta2` by a few degrees to produce a new trajectory from nearly the same release pose.
  4. Track `Max Angle` and the trail geometry across the four presets.
- **What to Measure / Observe**: `Max Angle` (rad), `Tip Speed`, trail shape (closed/quasi-periodic loop vs space-filling tangle), and timing of the first full flip.
- **Physics / Math**: The coupled Lagrangian equations have an unstable inverted region and a chaotic sea above the small-oscillation limit. Near `theta1 ≈ 2.4 rad` the system sits close to the separatrix between librating and rotating motion, so small angle changes shift flip timing dramatically; near-horizontal releases create repeated flips and chaotic mixing.
- **Follow-up Question**: For `chaotic` (`theta1 = 120°`), how does nudging `theta1` by `+1°` versus `+5°` change when the first full flip occurs, and does the motion remain visibly identical before that first flip?

### Experiment 95: Energy Diagnostics, Damping, and Pointer Impulse Kick
- **Simulation / Preset**: `double_pendulum` — Chaotic (`chaotic`)
- **Parameters to Change**: `damping` (Damping), `time_scale` (Time Scale), pointer left-click
- **Procedure**:
  1. Load `chaotic` with `damping = 0.0`, `time_scale = 1.0`, and record `Energy` over several hundred steps.
  2. Raise `damping` to `0.2` and then `0.8`: observe how `Energy` decays toward zero and `Tip Speed` collapses.
  3. Reset to `damping = 0.0` and left-click mid-run to apply the angular-velocity impulse (`w1 += 1.5`, `w2 -= 1.0`).
  4. Compare `Energy` immediately before and after the click and watch subsequent `Max Angle` growth.
- **What to Measure / Observe**: `Energy` (normalized to `|E_0|`), `Tip Speed`, `Max Angle`, and persistence of motion with `damping = 0` vs `damping > 0`.
- **Physics / Math**: In the conservative system (`damping = 0`), the Hamiltonian energy `E = KE + PE` is conserved up to integrator error (`h <= 0.01` explicit midpoint substeps). Dissipation subtracts `-damping * w_i` from the equations of motion, monotonically decreasing `E`, while a pointer click injects kinetic energy by altering `(w1, w2)`.
- **Follow-up Question**: Does a single pointer click change `Max Angle` immediately, or only over subsequent trajectories, and how does `damping = 0.05` compare with `0.5` in how fast `Energy` returns to near zero?

### Experiment 96: Mass and Length Asymmetry on Flip and Tumble Dynamics
- **Simulation / Preset**: `double_pendulum` — Full Flip (`flip`) and Chaotic (`chaotic`)
- **Parameters to Change**: `m1` (Mass 1), `m2` (Mass 2), `l1` (Length 1), `l2` (Length 2), `trail_length`
- **Procedure**:
  1. Load `flip` (`theta1 = 2.8 rad`, `theta2 = 0.2 rad`) with equal masses and lengths (`m1 = m2 = l1 = l2 = 1.0`).
  2. Make the lower bob much heavier (`m2 = 4.0`, `m1 = 0.5`) and observe how the upper rod slows and the lower bob dominates.
  3. Make the upper rod much shorter (`l1 = 0.4`, `l2 = 1.6`) and compare `Tip Speed` and flip cadence.
  4. Increase `trail_length` to `600` and inspect the looping pattern of the tip trace.
- **What to Measure / Observe**: `Max Angle`, `Tip Speed`, `Energy`, and the geometry/frequency of full flips in the tip trail.
- **Physics / Math**: The inertia matrix entries depend on `l1^2`, `l2^2`, and `m1, m2`; off-diagonal coupling `l1 l2 cos(theta1 - theta2)` transfers angular momentum between rods. Shorter `l1` or lighter `m1` reduces the effective coupling while `l2` sets the tip velocity scale `w2 l2`.
- **Follow-up Question**: When `m2 >> m1`, does the upper rod behave more like a nearly independent pendulum or does coupling still drive full flips, and why?

---

## 53. Belousov–Zhabotinsky Reaction (`bz_reaction`)

### Experiment 97: Spiral Wave Formation and Wave Speed vs Diffusion and Feed Rate
- **Simulation / Preset**: `bz_reaction` — Spiral Wave (`spiral_wave`), Broken Wave (`broken_wave`)
- **Parameters to Change**: `diff_u` (Diffusion u), `diff_v` (Diffusion v), `feed_rate` (Feed Rate ε), `epsilon` (Time Scale ε), `view_mode`
- **Procedure**:
  1. Load `spiral_wave` (`feed_rate = 0.08`, `epsilon = 0.02`, `q_param = 0.002`, `diff_u = 0.2`, `diff_v = 0.08`, `view_mode = both`).
  2. Watch the seeded half-line and lower-right inhibitor quadrant break into rotating spiral waves; note `Excited Fraction`.
  3. Increase `diff_u` from `0.2` to `0.4`, then lower `feed_rate` toward `0.04`: observe wave speed, spiral core radius, and wavelength changes.
  4. Switch `view_mode` between `both`, `u`, and `v` to compare activator wavefronts with the trailing inhibitor wake.
- **What to Measure / Observe**: `Excited Fraction` (primary metric), `Mean Inhibitor`, wave wavelength, spiral rotation period, and whether broken wavefronts form spirals.
- **Physics / Math**: In the Oregonator `∂u/∂t = D_u ∇²u + (1/ε)(u - u² - f v (u-q)/(u+q))`, `∂v/∂t = D_v ∇²v + u - v`, the activator `u` diffuses quickly (`D_u > D_v`) while inhibitor `v` recovers slowly. Higher `D_u` increases propagation speed; `f` and `ε` set excitability and refractory duration, and a broken wavefront curls to form spiral waves when a wave tip experiences the refractory zone asymmetrically.
- **Follow-up Question**: How does raising `diff_u` change the spiral wavelength and rotation period, and what happens to the spiral when `feed_rate` is low enough that excitation fails to sustain?

### Experiment 98: Pacemaker vs Target Waves and Pointer Pacing (Left/Right Click)
- **Simulation / Preset**: `bz_reaction` — Pacemaker (`pacemaker`), Target Waves (`target_waves`)
- **Parameters to Change**: Pointer left-click (`u = 1.0`) and right-click (`v = 0.8`), `diff_u`, `view_mode`
- **Procedure**:
  1. Load `pacemaker` (single excited center cell `u(cx, cy) = 1.0`) and observe periodic concentric waves expanding across the toroidal grid.
  2. Load `target_waves` (vertical line `u = 1.0` from center downward) and compare the wavefront geometry with `pacemaker`.
  3. Left-click in an unexcited region of `pacemaker` to spawn a second pacemaker; watch whether the two collide and annihilate or mutually entrain.
  4. Right-click (`v = 0.8`) across an active wavefront to paint refractory inhibitor and block propagation; observe the resulting gap and wave break.
- **What to Measure / Observe**: `Excited Fraction`, `Mean Inhibitor`, wave period, wave collision annihilation, and whether a painted gap curls into a spiral.
- **Physics / Math**: An excitable medium supports circular waves from point pacemakers and spiral pairs from broken wave tips. Two colliding wavefronts annihilate because each encounters tissue already in its refractory `v`-high state. Painting `v = 0.8` prematurely forces a wave into refractory recovery, creating a broken tip that can curl into a spiral.
- **Follow-up Question**: Why do two circular wavefronts annihilate upon collision instead of passing through each other, and how does a right-click inhibitor barrier differ from a passive obstacle?

### Experiment 99: Oregonator Turbulence and Activator/Inhibitor View Modes
- **Simulation / Preset**: `bz_reaction` — Turbulence (`turbulence`), Spiral Wave (`spiral_wave`)
- **Parameters to Change**: `seed`, `feed_rate`, `q_param`, `diff_v`, `time_scale`, `view_mode`
- **Procedure**:
  1. Load `turbulence` (random initial `u ∈ [0, 1]`, `v ∈ [0, 0.5]`) and let it evolve at `time_scale = 1.0`.
  2. Observe whether the random field organizes into a few large spiral waves or remains in spatiotemporal turbulence; record `Excited Fraction` and `Mean Inhibitor`.
  3. Change `seed` (`1337` -> other values) and compare how initial noise dictates the number and chirality of surviving spiral pairs.
  4. Inspect `view_mode = u` versus `v` versus `both` to see pulse fronts and refractory wakes.
- **What to Measure / Observe**: `Excited Fraction`, `Mean Inhibitor`, `Steps`, and whether spiral defects persist or merge over time.
- **Physics / Math**: Random initial conditions contain many wave breaks and phase singularities. In the excitable Oregonator regime, neighboring spiral pairs attract and annihilate until a small number of defects (or sustained turbulence in weak-excitability regimes) remain. The `both` view `u + 0.6 v` highlights the traveling pulse plus its refractory shadow.
- **Follow-up Question**: Across different `seed` values, how does `Excited Fraction` fluctuate over time, and why do spiral pairs tend to annihilate until a subset survives?

---

## 54. Kelvin–Helmholtz Instability (`kelvin_helmholtz`)

### Experiment 100: Shear Strength and Perturbation Amplitude at Roll-Up Onset
- **Simulation / Preset**: `kelvin_helmholtz` — Low Noise (`low_noise`), Classic Roll-Up (`classic`), Strong Shear (`strong_shear`)
- **Parameters to Change**: `shear` (Shear Strength), `perturbation` (Perturbation), `vortex_count` (Vortex Count), `time_scale`
- **Procedure**:
  1. Load `low_noise` (`shear = 1.0`, `perturbation = 0.02`) and observe how long the vortex sheet stays nearly flat before billows emerge.
  2. Switch to `classic` (`perturbation = 0.08`) and `strong_shear` (`shear = 2.0`, `perturbation = 0.12`); compare roll-up onset time and billow height.
  3. Reset `perturbation` to `0.0` at fixed `shear = 1.0`: observe whether roll-up stalls or is seeded by numerical/round-off perturbations.
  4. Double `vortex_count` from `240` to `480` at `strong_shear` and check resolution of the rolled-up cores.
- **What to Measure / Observe**: `Enstrophy`, `Circulation`, `Vortices`, onset time of visible billows, and core spacing of rolled-up vortices.
- **Physics / Math**: In an inviscid shear layer, the Kelvin–Helmholtz instability grows linearly from perturbations `amplitudes ∝ exp(γ_kh t)` with growth rate proportional to `shear`. The initial sinusoidal perturbation `y = amp sin(2π x / 0.8)` selects the billow wavelength, while higher `shear` (larger `Gamma = ±shear / (0.5 n)`) drives faster roll-up and stronger vortex pairing. Setting `perturbation = 0` suppresses seeded modes, delaying or eliminating visible roll-up.
- **Follow-up Question**: Why does the initial sinusoidal perturbation wavelength determine where the vortex sheet pinches into discrete billows, and how does `shear = 2.0` shorten the onset time?

### Experiment 101: Viscosity Regularization, Enstrophy, and Vortex Merging
- **Simulation / Preset**: `kelvin_helmholtz` — Classic Roll-Up (`classic`), Turbulent (`turbulent`)
- **Parameters to Change**: `viscosity` (Viscosity), `time_scale`, `seed`, `view_mode`
- **Procedure**:
  1. Load `classic` (`viscosity = 0.02`) and record `Enstrophy` and `Circulation` as the sheet rolls up and neighboring vortices merge.
  2. Lower `viscosity` to `0.0` and observe whether close vortex pairs spin tighter or produce faster motion.
  3. Raise `viscosity` to `0.2` and compare how softened cores (`eps^2 = 0.002 + 0.02 * viscosity`) spread vortex disks and slow close encounters.
  4. Load `turbulent` (`perturbation = 0.25`, `viscosity = 0.01`) and track `Vortices` and `Enstrophy` over time.
- **What to Measure / Observe**: `Enstrophy` (`Σ Γ_i²`), `Circulation` (`sqrt(Σ Γ_i²)`), `Vortices`, and presence of close vortex pairs vs smooth merged structures.
- **Physics / Math**: The Biot–Savart point-vortex model conserves total circulation `Σ Γ_i` while `Enstrophy = Σ Γ_i²` stays constant for fixed vortex strengths (`Γ_i` fixed per vortex), so changes in `Enstrophy` occur only when pointer clicks inject vortices. Viscosity enters through core regularization `eps^2 = 0.002 + 0.02 * viscosity`, capping peak tangential velocity near a vortex core and preventing unphysical close-pair ejection.
- **Follow-up Question**: With fixed `vortex_count` and no pointer clicks, why does `Enstrophy` stay constant while `Circulation` stays constant too, and how does `viscosity` change the visual roll-up even though `Γ_i` is unchanged?

### Experiment 102: Double Shear Interaction and Pointer Vortex Injection
- **Simulation / Preset**: `kelvin_helmholtz` — Double Shear (`double_shear`), Classic Roll-Up (`classic`)
- **Parameters to Change**: `preset`, `shear`, `perturbation`, pointer left-click, `view_mode`
- **Procedure**:
  1. Load `double_shear`: the classic shear layer at `y ≈ 0` is paired with a second counter-signed row at `y ≈ 0.7` (`n2 = max(n / 2, 8)` vortices).
  2. Observe how the upper and lower sheets roll up and whether billows from opposite signs interact across the gap.
  3. Left-click several times inside the shear layer to inject positive vortices (`g = 0.05 * shear`) and note the jump in `Vortices` and `Enstrophy`.
  4. Toggle `view_mode` between `vorticity` and `particles` and compare how positive (orange-red) and negative (blue) vortices pair and orbit each other.
- **What to Measure / Observe**: `Vortices`, `Enstrophy`, `Circulation`, symmetry of counter-rotating billows, and sign-colored pairing patterns.
- **Physics / Math**: Each point vortex moves in the induced velocity field of all others (`dx_i/dt = -(1/2π) Σ Γ_j (y_i - y_j)/r_{ij}^2`, `dy_i/dt = (1/2π) Σ Γ_j (x_i - x_j)/r_{ij}^2`). Same-sign vortices rotate around their centroid while opposite-sign pairs advect together as dipoles. Adding a second opposite-signed sheet creates four-sheet-like intersheet dipole interactions and cross-gap pairing.
- **Follow-up Question**: In `double_shear`, do opposite-sign vortices across the two sheets form bound dipole pairs or pass around each other, and how does injecting a positive vortex via left-click perturb neighboring trajectories?

---

## 55. Turing Patterns (Morphogenesis) (`turing`)

### Experiment 103: Diffusion-Driven Instability and Pattern Selection
- **Simulation / Preset**: `turing` — Spots (`spots`), Stripes (`stripes`), Labyrinth (`labyrinth`)
- **Parameters to Change**: `diff_a` (Activator diffusion), `diff_h` (Inhibitor diffusion), `view_mode` (View Mode), `time_scale`
- **Procedure**:
  1. Load `spots` (`feed_rate = 0.08`, `decay_rate = 0.03`, `diff_a = 0.15`, `diff_h = 0.8`, `view_mode = both`).
  2. Watch the initial noisy homogeneous field break symmetry and organize into isolated activator spots; record `Pattern Contrast` and `Activator Mass` at steady state.
  3. Reset and compare `stripes` (`diff_a = 0.12`, `diff_h = 0.6`) and `labyrinth` (`diff_a = 0.15`, `diff_h = 0.9`).
  4. Raise `diff_a` toward `0.5` so that `diff_h / diff_a` shrinks toward unity: observe whether pattern formation stalls.
- **What to Measure / Observe**: `Pattern Contrast` (primary metric), `Activator Mass`, dominant wavelength, and morphology (spots vs stripes vs labyrinth).
- **Physics / Math**: In the Gierer–Meinhardt system `da/dt = D_a ∇²a + ρ (a²/h)/(1 + sat a²) - μ_a a` and `dh/dt = D_h ∇²h + ρ a² - μ_h h`, short-range activation (`local auto-catalysis`) and long-range inhibition (`D_h > D_a`) create a Turing diffusion-driven instability. Modes near the fastest-growing wavelength are amplified until nonlinear saturation selects spots or stripes.
- **Follow-up Question**: At fixed `feed_rate = 0.08` and `decay_rate = 0.03`, what threshold ratio `diff_h / diff_a` is required for visible symmetry breaking?

### Experiment 104: Morphology Transition Across the Feed–Decay Plane
- **Simulation / Preset**: `turing` — Spots (`spots`), Stripes (`stripes`), Inverted Holes (`holes`)
- **Parameters to Change**: `feed_rate` (Production rate), `decay_rate` (Decay rate), `saturation` (Saturation)
- **Procedure**:
  1. Load `spots` and sweep `feed_rate` downward from `0.08` to `0.06` (Stripes) and upward to `0.10` (Inverted Holes).
  2. Increase `decay_rate` from `0.03` to `0.04` at `feed_rate = 0.10` and observe how the background/inhibitor balance changes `Activator Mass`.
  3. Vary `saturation` from `0.0` to `0.2` at fixed `feed_rate = 0.08`, `decay_rate = 0.03`: note how saturation limits peak activator growth and alters `Pattern Contrast`.
  4. Switch `view_mode` between `both`, `a`, and `h` to compare activator peaks with inhibitor troughs in **Inverted Holes**.
- **What to Measure / Observe**: `Pattern Contrast`, `Activator Mass`, spot/hole count, and spatial symmetry.
- **Physics / Math**: The ratio `feed_rate / decay_rate` sets the homogeneous steady state `a* ~ μ_h / ρ` and the relative strength of inhibitor saturation; shifting it moves the system between spot, stripe, and inverted-hole (hole-island) regimes, while `saturation` bounds `a² / (1 + sat a²)` to prevent runaway activation.
- **Follow-up Question**: Why does raising `feed_rate` invert the pattern from isolated activator spots to an activator sea punctuated by regular inhibitor holes?

### Experiment 105: Self-Replication and Local Pointer Morphogenesis
- **Simulation / Preset**: `turing` — Self-Replication (`self_rep`), Inverted Holes (`holes`)
- **Parameters to Change**: `feed_rate`, `decay_rate`, `diff_a`, `diff_h`, pointer left-click (`a = 3.0`) and right-click (`h = 4.0`)
- **Procedure**:
  1. Load `self_rep` (`feed_rate = 0.14`, `decay_rate = 0.035`, `diff_a = 0.25`, `diff_h = 1.2`).
  2. Observe localized activator blobs grow, elongate, and split into self-replicating daughter spots while `Activator Mass` climbs.
  3. Left-drag on an empty or low-activator patch to seed `a = 3.0` and watch a new spot nucleate and expand.
  4. Right-drag `h = 4.0` across an existing pattern to cut a stripe or suppress a spot and observe healing or re-patterning.
- **What to Measure / Observe**: `Pattern Contrast`, `Activator Mass`, branching/splitting cadence, and local defect recovery after pointer edits.
- **Physics / Math**: High production rate and large activator diffusion allow an activator peak to broaden until the inhibitor can no longer stabilize a single peak, splitting it into daughter peaks — the Peplow/Gierer–Meinhardt self-replication regime. Perturbing `a` or `h` locally injects a finite-amplitude disturbance that either decays back to the ground state or locks onto a new pattern branch.
- **Follow-up Question**: Does a left-click burst of `a = 3.0` always survive into a spot, or is there a critical patch size below which diffusion washes out the seed?

---

## 56. Hopfield Network Memory (`hopfield`)

### Experiment 106: Associative Recall and Noise Tolerance
- **Simulation / Preset**: `hopfield` — Recall Letter A (`letter_A`), Recall Letter X (`letter_X`), Noisy Recall (`noisy_recall`)
- **Parameters to Change**: `noise` (Input Noise), `temperature` (Temperature), `pattern_count` (`patterns`), `seed`
- **Procedure**:
  1. Load `letter_A` (`pattern_count = 3`, `noise = 0.2`, `temperature = 0.1`) and watch the corrupted grid relax toward the stored letter A as `Overlap` rises toward `+1`.
  2. Load `noisy_recall` (`noise = 0.35`, `temperature = 0.1`) and compare how quickly recall succeeds or fails.
  3. Manually sweep `noise` from `0.0` to `0.6` at `temperature = 0.05` and find the error threshold where the network fails to recall the stored pattern.
  4. Switch to `letter_X` (`noise = 0.15`, `temperature = 0.05`) and compare the recalled shape with `letter_A`.
- **What to Measure / Observe**: `Overlap` (primary metric), `Energy`, and `Steps` to recall.
- **Physics / Math**: Hebbian outer-product weights `w_ij = (1/N) Σ_μ ξ_i^μ ξ_j^μ` turn each stored pattern into a local energy minimum `E = -½ Σ w_ij s_i s_j`. Corrupted initial states near the basin of attraction descend toward `ξ^μ`; too much noise places the state across the basin boundary into another pattern or a spurious mixture.
- **Follow-up Question**: How does the maximum recoverable `noise` scale when `pattern_count` increases from `1` to `3`?

### Experiment 107: Energy Descent and Glauber Thermal Noise
- **Simulation / Preset**: `hopfield` — Energy Descent (`energy_descent`), Recall Letter A (`letter_A`)
- **Parameters to Change**: `temperature` (Temperature), `time_scale` (Time Scale), pointer left-click
- **Procedure**:
  1. Load `energy_descent` (`temperature = 0.01`, `noise = 0.3`) and watch `Overlap` approach `+1` while the grid stabilizes.
  2. Raise `temperature` through `0.1`, `0.4`, and `1.0`: observe persistent spin flips and fluctuating `Overlap`/`Energy`.
  3. Return to `temperature = 0.01`, let the state settle, then left-click a few cells to flip spins manually and watch the network descend back to the attractor.
  4. Compare `Energy` at `T = 0.01` vs `T = 0.4` after the same number of steps.
- **What to Measure / Observe**: `Energy`, `Overlap`, and whether the state settles to a stable fixed point vs thermal fluctuation.
- **Physics / Math**: For `T < 0.01`, deterministic `sign(h_i)` updates strictly never increase `E` for symmetric zero-diagonal `w_ij`, guaranteeing convergence to a local minimum. Above threshold, Glauber acceptance `P(s_i = +1) = 1 / (1 + exp(-2 h_i / T))` samples the Boltzmann distribution, raising equilibrium energy and letting the system hop between nearby basins.
- **Follow-up Question**: Why does `Energy` stop decreasing monotonically when `temperature` is raised above `0.1`, and what happens to `Overlap` at very high `T`?

### Experiment 108: Storage Capacity, Crosstalk, and Network Size
- **Simulation / Preset**: `hopfield` — Crosstalk (`crosstalk`), Recall Letter A (`letter_A`)
- **Parameters to Change**: `patterns` (Stored Patterns), `neurons` (Neurons k×k), `noise`, `temperature`, pointer left-click
- **Procedure**:
  1. Load `crosstalk` (`pattern_count = 8`, `neurons = 64`, `noise = 0.25`, `temperature = 0.4`).
  2. Observe spurious mixture states: `Overlap` with the target drops or settles at intermediate values instead of `+1`.
  3. Reset with `patterns = 3` and compare `Overlap`; then raise `neurons` to `100` (`10×10`) at `patterns = 8` and check whether increased `N` improves recall.
  4. Left-click single cells to nudge the state off a spurious mixture and see whether it falls into a stored letter attractor.
- **What to Measure / Observe**: `Overlap`, `Energy`, and whether attractors correspond to pure stored letters or mixed states.
- **Physics / Math**: Hopfield capacity scales as `P_max ≈ 0.138 N` for reliable recall. With `N = 64` and `P = 8`, `P / N = 0.125` sits right at the capacity boundary where cross-talk between patterns (and the presence of only 5 underlying glyph families cycling via `idx % 5`) generates spurious minima. Increasing `N` spreads stored patterns across more orthogonal dimensions.
- **Follow-up Question**: From `P_max ≈ 0.138 N`, what is the maximum number of simultaneously stored patterns for `8×8` (`N = 64`) and `10×10` (`N = 100`) grids?

---

## 57. Rayleigh–Bénard Convection (`rayleigh_benard`)

### Experiment 109: Conduction-to-Convection Transition Near Critical Rayleigh Number
- **Simulation / Preset**: `rayleigh_benard` — Conduction (`conduction`), Onset of Convection (`onset`), Convection Rolls (`rolls`)
- **Parameters to Change**: `rayleigh` (Rayleigh Number), `buoyancy` (Buoyancy), `view_mode` (View Mode)
- **Procedure**:
  1. Load `conduction` (`rayleigh = 1000`, `buoyancy = 0.5`) and observe nearly horizontal isotherms with minimal circulation.
  2. Switch to `onset` (`rayleigh = 1800`, `buoyancy = 1.0`) and watch the sinusoidal perturbation grow into weak convection cells above `Ra_c ≈ 1708`.
  3. Load `rolls` (`rayleigh = 8000`, `viscosity = 0.1`, `diffusion = 0.1`) and observe steady counter-rotating rolls.
  4. Switch `view_mode` between `temp`, `vorticity`, and `speed` to inspect temperature plumes, vortex cores, and speed peaks.
- **What to Measure / Observe**: `Max Speed`, `Kinetic Energy` (primary metric), `Nusselt Number`, and roll structure in `vorticity` view.
- **Physics / Math**: The 2D Boussinesq system `∂ω/∂t = ν∇²ω + Bu ∂T/∂x` and `∂T/∂t = κ∇²T` is linearly stable to conduction for `Ra < Ra_c ≈ 1708`; above threshold, buoyancy forcing overcomes viscous and thermal dissipation and locks the flow into rolls with wavelength close to `2 ×` layer depth.
- **Follow-up Question**: Why is `Max Speed` near zero in `conduction` yet grows rapidly in `rolls`, and how does lowering `buoyancy` shift the effective onset `rayleigh`?

### Experiment 110: Plumes, Turbulent Convection, and Dissipation Controls
- **Simulation / Preset**: `rayleigh_benard` — Convection Rolls (`rolls`), Thermal Plumes (`plumes`), Turbulent Convection (`turbulent`)
- **Parameters to Change**: `rayleigh`, `viscosity` (Viscosity), `diffusion` (Thermal Diffusion), `time_scale`
- **Procedure**:
  1. Load `rolls` (`rayleigh = 8000`, `viscosity = 0.1`, `diffusion = 0.1`) and record `Max Speed` and `Kinetic Energy`.
  2. Switch to `plumes` (`rayleigh = 15000`, `viscosity = 0.08`) and observe detached hot plumes rising near the bottom plate and cold fingers sinking from the top.
  3. Load `turbulent` (`rayleigh = 40000`, `viscosity = 0.05`, `diffusion = 0.08`) and observe time-dependent chaotic mixing and intermittent velocity spikes.
  4. Lower `viscosity` from `0.1` to `0.02` on `plumes` and compare `Max Speed` and boundary-layer thickness.
- **What to Measure / Observe**: `Kinetic Energy`, `Max Speed`, `Nusselt Number`, and plume detachment frequency in `temp`/`vorticity` views.
- **Physics / Math**: Increasing `Ra` (or reducing `ν` and `κ`) increases the ratio of buoyancy forcing to dissipation (`Ra ∝ buoyancy / (ν κ)` in reduced units), thinning thermal boundary layers and destabilizing steady rolls into plume detachment and unsteady turbulence.
- **Follow-up Question**: At fixed `rayleigh`, which parameter change produces thinner boundary layers and higher `Max Speed`: halving `viscosity` or halving `diffusion`?

### Experiment 111: Pointer Thermal Forcing and Flow Control
- **Simulation / Preset**: `rayleigh_benard` — Convection Rolls (`rolls`), Thermal Plumes (`plumes`)
- **Parameters to Change**: Pointer left-click/drag (hot `T = 1.0`, `w += 2.0`), right-click/drag (cold `T = 0.0`), `view_mode`, `rayleigh`
- **Procedure**:
  1. Load **Convection Rolls** (`rolls`) in `temp` view and let steady rolls form.
  2. Left-drag along the bottom-middle to inject a hot spot (`T = 1.0`, `w += 2.0`) and watch a new rising plume launch.
  3. Right-drag near the top or inside an existing rising plume to inject a cold patch (`T = 0.0`) and observe local suppression or roll splitting.
  4. Switch `view_mode` to `vorticity` and `speed` while dragging to track the induced vortex dipole and speed surge.
- **What to Measure / Observe**: `Kinetic Energy`, `Max Speed`, `Nusselt Number`, and survival/decay of pointer-forced plumes and vortices.
- **Physics / Math**: Localized `T` and `ω` perturbations act as buoyancy dipoles and vorticity sources: a hot patch accelerates upward while surrounding fluid sinks to conserve mass, generating a counter-rotating vortex pair (`u = ∇×ψ`). At higher `rayleigh`, perturbations amplify into persistent rolls; at low `rayleigh`, viscosity and diffusion dissipate them.
- **Follow-up Question**: In `rolls` vs `turbulent`, how long does a pointer-injected hot spot remain visible before it is advected, mixed, or damped out?

---

## 58. 3D Ising Model (`ising_3d`)

### Experiment 112: Spontaneous Magnetization Across Tc ≈ 4.51 J
- **Simulation / Preset**: `ising_3d` — Ferromagnetic Order (`ferromagnetic`), Near Critical Point (`critical`), Paramagnetic (`paramagnetic`)
- **Parameters to Change**: `temperature` (Temperature), `coupling` (Coupling J), `sweeps` (Sweeps / Frame)
- **Procedure**:
  1. Load `ferromagnetic` (`T = 2.0`, `J = 1.0`, all spins `+1`) and record `Magnetization ≈ +1` and `Domain Fraction ≈ 0`.
  2. Raise `temperature` through `3.5`, `4.51` (`critical`), and `6.0`: watch `Magnetization` fall toward zero and `Domain Fraction` rise toward `0.5`.
  3. Load `critical` (`T = 4.51`, random init) and let it run for many sweeps near `Tc`: observe large fluctuations in `Magnetization`.
  4. Keep `temperature = 4.5` fixed and vary `coupling` from `0.2` to `3.0`: verify the transition depends on `T / J` rather than `T` alone.
- **What to Measure / Observe**: `Magnetization` (primary metric), `Energy per Spin`, `Domain Fraction`, and spatial domain sizes in the 3D projected lattice.
- **Physics / Math**: The 3D cubic-lattice Ising Hamiltonian `H = -J Σ_<ij> s_i s_j - h Σ s_i` with Metropolis acceptance `min(1, exp(-ΔE / (TJ)))` undergoes a continuous ferromagnetic-to-paramagnetic phase transition near `T_c ≈ 4.51 J` (infinite-lattice value). Below `T_c`, aligned domains percolate and `|Magnetization|` stays non-zero; above `T_c`, thermal fluctuations destroy long-range order. On the finite `10×10×10` lattice, the transition is rounded over a narrow window around `T_c`.
- **Follow-up Question**: Why is the 3D critical temperature `T_c ≈ 4.51 J` roughly double the 2D Ising value `2.269 J`, and how does finite lattice size smooth the sharp transition?

### Experiment 113: Domain Wall Drift, External Field, and Thermal Quench
- **Simulation / Preset**: `ising_3d` — Domain Wall (`domain_wall`), Thermal Quench (`quench`)
- **Parameters to Change**: `field` (External Field), `temperature` (Temperature), `coupling` (Coupling J)
- **Procedure**:
  1. Load `domain_wall` (`+1` for `x < 5`, `-1` for `x >= 5`) with `temperature = 2.0`, `field = 0.0`. Watch the planar interface fluctuate while overall `Magnetization` stays near `0`.
  2. Raise `field` to `+0.5` then `+1.0`: observe the `+1` domain expand and the interface migrate as `Magnetization` shifts positive.
  3. Flip `field` to `-0.5`: watch the interface reverse direction.
  4. Load `quench` (random spins at `T = 1.5`) and track `Domain Fraction` falling as same-spin clusters coarsen.
- **What to Measure / Observe**: `Magnetization`, `Energy per Spin`, `Domain Fraction`, and domain wall roughness/motion.
- **Physics / Math**: A planar domain wall adds interface energy proportional to its cross-sectional area; an external field `h` creates bulk energy gain `-h Σ s_i` favoring the `+1` phase, producing a pressure difference `2h` that drives the wall toward the minority phase. After a thermal quench from `T = ∞` to below `T_c`, curvature-driven coarsening (Lifshitz–Slyozov / Allen–Cahn-like dynamics) reduces interface area and raises `|m|` with logarithmic time growth.
- **Follow-up Question**: In `domain_wall`, at what field magnitude does the interface flatten and drift steadily rather than diffusing randomly?

### Experiment 114: Sweep Rate, Finite-Size Fluctuations, and Pointer Spin Flips
- **Simulation / Preset**: `ising_3d` — Near Critical Point (`critical`), Paramagnetic (`paramagnetic`)
- **Parameters to Change**: `sweeps` (Sweeps / Frame), `time_scale`, `seed`, pointer left-click (`2×2×2` flip)
- **Procedure**:
  1. Load `critical` (`T = 4.51`) with `sweeps = 1` vs `sweeps = 10`: confirm trajectories agree at equal `Steps` (`sweeps * 1000` per step) while wall-clock advancement speeds up.
  2. Change `seed` across several runs at `T = 4.51` and compare early-time `Magnetization` and `Energy per Spin` fluctuations.
  3. Load `paramagnetic` (high `T`) and left-click a `2×2×2` region to flip spins; watch how quickly surrounding spins thermalize the flipped cluster.
  4. Load `ferromagnetic` at `T = 2.0` and repeatedly left-click to carve a small `-1` droplet inside the `+1` phase: check whether the droplet shrinks or triggers a larger domain.
- **What to Measure / Observe**: `Magnetization`, `Energy per Spin`, `Domain Fraction`, and `Steps`.
- **Physics / Math**: Because each sweep performs `N3 = 1000` random-site Metropolis trials, trajectories depend on RNG seed and total sweep count rather than frame rate. At `T ≈ T_c`, critical slowing down increases autocorrelation times, so large fluctuations persist over many sweeps; below `T_c`, droplets smaller than the critical nucleation radius shrink due to interface tension.
- **Follow-up Question**: In `ferromagnetic` at `T = 2.0`, why does a left-click `-1` droplet disappear while the same flip at `T = 4.51` can seed a growing domain?

---

## 59. Lotka–Volterra Predator–Prey (`lotka_volterra`)

### Experiment 115: Closed Orbits and Conserved Quantity in Phase Space
- **Simulation / Preset**: `lotka_volterra` — Classic Cycles (`classic`), Stable Equilibrium (`stable`)
- **Parameters to Change**: `prey0` (Initial Prey), `pred0` (Initial Predators), `alpha`, `beta`, `gamma`, `delta`
- **Procedure**:
  1. Load `classic` (`alpha = 1.0, beta = 0.4, gamma = 0.5, delta = 0.2`, `prey0 = 10, pred0 = 5`) and observe the closed phase-space loop.
  2. Switch to `stable` (`prey0 = 2.5, pred0 = 2.5`) and note that the marker stays fixed at the non-trivial equilibrium `(gamma/delta, alpha/beta)`.
  3. Return to `classic`, vary `prey0` and `pred0` to trace nested closed loops, and check that orbits never cross.
  4. Adjust `beta` or `gamma` slightly mid-run and observe the equilibrium shift.
- **What to Measure / Observe**: `Prey`, `Predators`, loop shape in phase space, and orbit period.
- **Physics / Math**: For `dx/dt = alpha x - beta x y` and `dy/dt = delta x y - gamma y`, the first integral `H(x, y) = delta x - gamma ln(x) + beta y - alpha ln(y)` is conserved in the positive quadrant, so every non-equilibrium orbit is a closed periodic cycle centered at `(gamma/delta, alpha/beta)`.
- **Follow-up Question**: Why does changing only the initial condition preserve `H` while changing `beta` or `gamma` alters the orbit topology?

### Experiment 116: Outbreak Boom–Bust Amplitude and Delayed Phase Lag
- **Simulation / Preset**: `lotka_volterra` — Prey Outbreak (`outbreak`), Classic Cycles (`classic`)
- **Parameters to Change**: `prey0`, `pred0`, `alpha`, `delta`
- **Procedure**:
  1. Load `outbreak` (high initial prey, low predators) and observe the rapid prey spike followed by a predator surge.
  2. Record the peak `Prey` and peak `Predators` timing: verify predator peaks lag prey peaks by roughly a quarter cycle.
  3. Lower `prey0` toward `stable` equilibrium and compare oscillation amplitude.
  4. Increase `alpha` (prey growth) and `delta` (predator conversion) and check how peak populations shift.
- **What to Measure / Observe**: `Prey`, `Predators`, peak-to-trough amplitude, and quarter-period phase lag.
- **Physics / Math**: Predator growth `delta x y` integrates past prey abundance, so `y` peaks after `x` passes `gamma/delta`; subsequently over-predation drives prey down and predators starve. Larger `H` (farther from equilibrium) gives wider boom-bust swings and longer periods.
- **Follow-up Question**: Does increasing `delta` increase or decrease the peak predator population at fixed initial conditions, and why?

### Experiment 117: Harvesting and Pointer Perturbation of Population State
- **Simulation / Preset**: `lotka_volterra` — Harvesting (`harvest`), Damped Spiral (`damped`)
- **Parameters to Change**: `gamma` (Predator Death γ), `beta` (Predation β), left-click pointer
- **Procedure**:
  1. Load `harvest` and compare long-time population levels with `classic`.
  2. Increase `gamma` (predator mortality) and observe the change in `Prey` and `Predators` trajectories.
  3. Left-click at different points in the phase portrait to jump `(prey, pred)` to a new initial state and watch the new orbit.
  4. Load `damped` and inspect how trajectories settle toward equilibrium.
- **What to Measure / Observe**: `Prey`, `Predators`, shift of equilibrium and orbit amplitude, and post-click recovery path.
- **Physics / Math**: Raising `gamma` moves the prey nullcline `x* = gamma/delta` rightward while leaving `y* = alpha/beta` unchanged; a pointer click relocates the system instantaneously to a new `(x, y)` point on the phase plane.
- **Follow-up Question**: How does shifting `gamma` alter the equilibrium prey density `x*` without changing the equilibrium predator density `y*`?

---

## 60. Chua's Circuit (`chua_circuit`)

### Experiment 118: Double-Scroll Switching and Piecewise-Linear Diode Regions
- **Simulation / Preset**: `chua_circuit` — Double Scroll (`double_scroll`)
- **Parameters to Change**: `alpha` (Alpha), `beta` (Beta), `m0` (Slope m0), `m1` (Slope m1), `trail_length`
- **Procedure**:
  1. Load `double_scroll` (`alpha = 15.6, beta = 28.0, m0 = -1.143, m1 = -0.714`) and let the 3D trail fill.
  2. Observe the trajectory orbiting one scroll around `x < 0`, then switching across `|x| < 1` to the opposite scroll.
  3. Vary `m0` and `m1` slightly to see how the negative-resistance breakpoints `|x| = 1` shape the scroll width.
  4. Increase `trail_length` from `800` to `2000` to resolve the layered scroll sheets.
- **What to Measure / Observe**: `x`, `y`, `z`, dwell time per scroll, and whether the attractor forms two symmetric spirals.
- **Physics / Math**: The Chua diode `f(x) = m1 x + 0.5 (m0 - m1)(|x + 1| - |x - 1|)` is piecewise linear with negative outer slope `m0` and inner slope `m1`. In the outer regions `|x| > 1` each scroll is locally unstable and orbits expand until switching through the central `|x| <= 1` region, creating the double-scroll attractor.
- **Follow-up Question**: Why does the trajectory never leave the bounded double-scroll region even though `div F > 0` near the unstable origin?

### Experiment 119: Route to Periodic Orbit vs Chaos Under Parameter Sweeps
- **Simulation / Preset**: `chua_circuit` — Periodic Orbit (`periodic`), Double Scroll (`double_scroll`), Single Scroll (`single_scroll`)
- **Parameters to Change**: `alpha`, `beta`, `time_scale`, left-click pointer
- **Procedure**:
  1. Load `periodic` and observe the closed periodic loop in 3D.
  2. Left-click (`x += 0.2, z += 0.2`) to perturb the orbit and observe whether it returns to the limit cycle or transitions to chaos.
  3. Sweep `alpha` from `5` to `20` and `beta` from `10` to `40`, watching the transition between periodic, single-scroll, and double-scroll regimes.
  4. Compare `funnel` and `chaos_2` presets for alternative attractor geometries.
- **What to Measure / Observe**: `x`, `y`, `z`, orbit closure vs aperiodic wandering, and sensitivity to initial perturbations.
- **Physics / Math**: As `alpha` and `beta` vary, the Chua circuit undergoes period-doubling and crisis bifurcations between stable limit cycles and chaotic attractors; chaotic regimes exhibit positive largest Lyapunov exponent and sensitive dependence on initial state.
- **Follow-up Question**: How does a small pointer perturbation distinguish a stable periodic orbit from a chaotic attractor?

### Experiment 120: Fast Dynamics and Integration Resolution Across Breakpoints
- **Simulation / Preset**: `chua_circuit` — Double Scroll (`double_scroll`), Alternate Chaos (`chaos_2`)
- **Parameters to Change**: `time_scale`, `alpha`, `beta`, `trail_length`
- **Procedure**:
  1. Run `double_scroll` at `time_scale = 1.0` and record `(x, y, z)` trajectories over several hundred `Steps`.
  2. Raise `time_scale` to `3.0` and `alpha` to `20.0`: observe whether the fast transitions across `|x| = 1` remain smooth.
  3. Compare `Steps` and qualitative scroll shape at low vs high `time_scale`.
  4. Switch to `chaos_2` and track whether the attractor remains bounded under the same settings.
- **What to Measure / Observe**: `x`, `y`, `z`, `Steps`, and smoothness/boundedness of the projected trail.
- **Physics / Math**: The implementation takes 12 RK4 substeps per frame with `h = min(dt * time_scale * 3 / 12, 0.01)`. Because `f(x)` is non-smooth at `x = ±1`, small `h` is essential to avoid artificial energy/amplitude drift at high `alpha`.
- **Follow-up Question**: Why does `alpha` (controlling the fastest `x` rate) set the numerical step-size requirement more strongly than `beta`?

---

## 61. Coupled Pendulum Chain (`coupled_pendulums`)

### Experiment 121: Normal Modes and Dispersion Relation
- **Simulation / Preset**: `coupled_pendulums` — Fundamental Mode (`fundamental`), Second Mode (`second`)
- **Parameters to Change**: `count` (Pendulum Count), `coupling` (Coupling κ), `gravity` (Gravity), `amplitude`
- **Procedure**:
  1. Load `fundamental` (`count = 24, coupling = 0.2, gravity = 9.81`) and observe all pendulums swinging in phase with no internal nodes.
  2. Switch to `second` and observe the single central node and opposite-phase halves; compare oscillation frequency with `fundamental`.
  3. Vary `coupling` from `0.0` to `1.0` and track how the second-mode frequency rises relative to the fundamental.
  4. Change `gravity` and confirm the overall frequency scaling.
- **What to Measure / Observe**: `Total Energy`, `Max Angle`, oscillation period, and node location along the chain.
- **Physics / Math**: In the small-angle limit, linear normal modes satisfy `theta_i(t) ~ sin(k pi i / (N - 1))` with dispersion `omega_k^2 = g/L + 4 kappa sin^2(k pi / (2(N - 1)))`. At `kappa = 0` all modes degenerate to the single-pendulum frequency `sqrt(g/L)`; increasing `kappa` separates the branches.
- **Follow-up Question**: At fixed `coupling = 0.2`, how close is the second-mode frequency to `2` times the fundamental frequency, and why?

### Experiment 122: Beating Energy Transfer Between Two Halves
- **Simulation / Preset**: `coupled_pendulums` — Energy Beat (`beat`)
- **Parameters to Change**: `coupling` (Coupling κ), `count`, `amplitude`, `damping`
- **Procedure**:
  1. Load `beat` (left half displaced by `amplitude`, right half at rest).
  2. Watch energy slosh from the left half to the right half and back: a classic two-mode beat.
  3. Raise `coupling` from `0.05` to `0.5` and measure how the beat period shortens.
  4. Change `count` to `12` vs `48` and compare how sharply the wave packet separates the two halves.
- **What to Measure / Observe**: `Total Energy`, `Max Angle`, beat period, and spatial envelope of the energy distribution.
- **Physics / Math**: Displacing one half of the chain excites a superposition of the fundamental and higher odd modes whose frequency difference `Delta omega` drives beating at `T_beat = 2 pi / Delta omega`. Increasing `kappa` widens `Delta omega` and accelerates energy transfer.
- **Follow-up Question**: How does the beat period scale with `coupling`, and does changing `gravity` alone alter the beat period?

### Experiment 123: Dispersive Wavepackets, Damping, and Pointer Impulse
- **Simulation / Preset**: `coupled_pendulums` — Localized Wavepacket (`localized`), Random Phases (`random`)
- **Parameters to Change**: `damping`, `coupling`, `time_scale`, pointer left-click
- **Procedure**:
  1. Load `localized` (Gaussian packet near `i = n/4`) with `damping = 0.0` and observe the packet spreading and reflecting at the chain ends.
  2. Check `Total Energy` over time: with `damping = 0.0` symplectic Euler should keep energy bounded.
  3. Raise `damping` from `0.0` to `0.3` and watch `Total Energy` decay and `Max Angle` collapse.
  4. Left-click any pendulum (`omega[i] += 2.0`) to inject a localized angular-velocity kick and watch a new wave split left and right.
- **What to Measure / Observe**: `Total Energy`, `Max Angle`, wavepacket spread and speed, and decay rate vs `damping`.
- **Physics / Math**: With nonlinear coupling `kappa (theta_{i-1} - 2 theta_i + theta_{i+1})` and `-(g/L) sin(theta_i)`, a localized packet decomposes into dispersive lattice waves with group velocity proportional to `sqrt(kappa)`. Damping subtracts `-gamma omega_i`, decaying energy exponentially, while a pointer click injects kinetic energy at a single site.
- **Follow-up Question**: How does doubling `coupling` change wavepacket propagation speed, and why does a localized kick split into two counter-propagating pulses?

---

## 62. Izhikevich Spiking Network (`izhikevich_network`)

> **Wave 35**: Full implementation completed in Wave 35.

### Experiment 124: Coupling Threshold for Synchronized Bursting
- **Simulation / Preset**: `izhikevich_network` — Tonic Spiking (`tonic_spiking`), Synchronized Burst (`synchronized_burst`), Asynchronous (`asynchronous`)
- **Parameters to Change**: `coupling` (Synaptic Coupling), `input_current` (Input Current), `excitatory_ratio`
- **Procedure**:
  1. Load `tonic_spiking` (`coupling = 0.5, input_current = 5.0`) and observe dispersed firing flashes across the 10×10 neuron grid.
  2. Raise `coupling` through `0.5`, `1.0`, and `2.0`: watch whether firing locks into population-wide bursts.
  3. Switch to `synchronized_burst` and lower `coupling` to `0.0`: verify that neurons fire independently once synaptic feedback is removed.
  4. Lower `excitatory_ratio` toward `0.5` and observe how stronger inhibition suppresses runaway synchronization.
- **What to Measure / Observe**: `Firing Rate` (primary metric), `Sync Index`, `Mean Voltage`, and spatial coherence of flashes across the grid.
- **Physics / Math**: When neuron `i` reaches `30 mV`, it resets `v <- c`, updates `u <- u + d`, and adds `±2 * coupling` to every other neuron's voltage (`+` for excitatory, `-` for inhibitory). High coupling creates positive feedback that recruits the population on a fast timescale, raising `Sync Index`; inhibition (`excitatory_ratio < 1`) counteracts excitation.
- **Follow-up Question**: Why does lowering `excitatory_ratio` from `0.8` to `0.5` dampen synchronous bursts even at high `coupling`?

### Experiment 125: Drive, Noise, and Desynchronization
- **Simulation / Preset**: `izhikevich_network` — Asynchronous (`asynchronous`), Synchronized Burst (`synchronized_burst`)
- **Parameters to Change**: `noise` (Noise), `input_current` (Input Current), `coupling`
- **Procedure**:
  1. Load `asynchronous` and record `Firing Rate`, `Sync Index`, and `Mean Voltage`.
  2. Raise `input_current` from `0.0` to `15.0`: observe the increase in average `Firing Rate` and `Mean Voltage`.
  3. Load `synchronized_burst` and increase `noise` from `1.0` to `5.0`: watch how noise spreads spike timing and lowers `Sync Index`.
  4. Compare `noise = 0.0` vs `noise = 5.0` at fixed `input_current` and `coupling`.
- **What to Measure / Observe**: `Firing Rate`, `Sync Index`, `Mean Voltage`, and regularity of flash patterns.
- **Physics / Math**: Each step adds uniform noise `noise_i in [-noise, +noise]` to `input_current`. Below the spiking threshold, tonic firing requires sufficient DC drive to push `0.04 v^2 + 5 v + 140 - u + I > 0`; strong independent noise jitters spike timing across neurons, decorrelating population activity.
- **Follow-up Question**: At `coupling = 1.5`, what noise level is needed to reduce `Sync Index` by half?

### Experiment 126: Cell Heterogeneity, Preset Regimes, and Single-Neuron Perturbation
- **Simulation / Preset**: `izhikevich_network` — Chattering (`chattering`), Fast Spiking (`fast_spiking`), Tonic Spiking (`tonic_spiking`)
- **Parameters to Change**: `excitatory_ratio`, `input_current`, `coupling`, `seed`, pointer left-click
- **Procedure**:
  1. Cycle through `tonic_spiking`, `chattering`, and `fast_spiking` presets and compare `Firing Rate` and `Mean Voltage`.
  2. Change `seed` to see how random assignment of excitatory (`a = 0.02, b = 0.2`) and inhibitory (`a = 0.02 + 0.08 r, b = 0.25 - 0.05 r`) parameters affects network rhythm.
  3. Left-click a single neuron on the grid (`v[i] = 30.0`) and observe the ripple effect on neighboring flashes.
  4. Repeat the click at `coupling = 0.0` vs `coupling = 2.0` to isolate synaptic recruitment.
- **What to Measure / Observe**: `Firing Rate`, `Sync Index`, `Mean Voltage`, and spatial spread of a single evoked spike.
- **Physics / Math**: In the Izhikevich model, recovery parameters `(a, b, c, d)` determine intrinsic excitability: excitatory cells use regular-spiking values, while inhibitory cells use faster recovery (`a` up to `0.10`, smaller `d = 2.0`) to provide rapid negative feedback. A single forced spike `v = 30 mV` adds `2 * coupling` to all other neurons, triggering a cascade when coupling exceeds threshold.
- **Follow-up Question**: Why does an inhibitory neuron's spike lower `v` of excitatory neighbors, and how does the excitatory/inhibitory balance stabilize network firing rate?

---

## 63. Three-Body Problem (`three_body`)

### Experiment 127: Figure-Eight Choreography Stability Under Softening and Perturbation
- **Simulation / Preset**: `three_body` — Figure-Eight Choreography (`figure_eight`)
- **Parameters to Change**: `softening` (Softening), `g` (Gravity G), `time_scale`, `trail_length`
- **Procedure**:
  1. Load `figure_eight` (`m1 = m2 = m3 = 1.0`, `g = 1.0`, `softening = 0.05`) and observe all three bodies trace the closed Chenciner–Montgomery figure-eight.
  2. Record `Energy` over several orbital periods at `trail_length = 600`.
  3. Reset and lower `softening` to `0.01`, then raise it to `0.3`: note how softening alters the effective potential and closes or opens the choreography.
  4. Vary `g` slightly (e.g., `0.9` and `1.1`) to see how changing gravitational strength breaks the finely tuned periodicity.
- **What to Measure / Observe**: `Energy` (`E / |E_0|`), closure of the figure-eight trails, and `Steps`.
- **Physics / Math**: The figure-eight solution is a special zero-angular-momentum periodic orbit of the equal-mass 3-body problem. Even small changes to `G`, `softening ε`, or numerical drift shift the orbit off the periodic manifold; because the choreography is unstable to perturbations, nearby trajectories diverge exponentially on a Lyapunov timescale.
- **Follow-up Question**: Does lowering `softening` improve or worsen `Energy` conservation near close passes, and why does `softening` change the qualitative orbit even when `Energy` stays bounded?

### Experiment 128: Lagrange Triangle Destabilization via Unequal Masses
- **Simulation / Preset**: `three_body` — Lagrange Triangle (`lagrange`), Chaotic Scattering (`chaotic`)
- **Parameters to Change**: `m1`, `m2`, `m3` (Mass 1–3), `g`
- **Procedure**:
  1. Load `lagrange` (`m1 = m2 = m3 = 1.0`) and confirm the three bodies rotate rigidly as an equilateral triangle.
  2. Raise `m1` to `2.0` and lower `m2` to `0.5`: watch the triangle distort as the initial velocities are no longer matched to the new center of mass.
  3. Try `m1 = 4.0, m2 = 0.2, m3 = 0.2` and observe ejection or tight binary formation.
  4. Switch to `chaotic` and compare the irregular close-encounter trails.
- **What to Measure / Observe**: `Energy`, symmetry of trails, and whether one body escapes while the remaining pair binds.
- **Physics / Math**: The equilateral Lagrange solution exists for arbitrary masses when the angular velocity `omega = sqrt(G (m1 + m2 + m3) / r^3)` is tuned to the total mass and center of mass. Changing individual masses while keeping the preset's initial velocities injects momentum and breaks the equilibrium, driving chaotic scattering and energy exchange through close encounters.
- **Follow-up Question**: Why can the total momentum be non-zero or zero while individual masses change the stability of the equilateral orbit?

### Experiment 129: Burrau's Pythagorean Problem and Binary–Ejection Energy Exchange
- **Simulation / Preset**: `three_body` — Pythagorean Problem (`burrau`), Hierarchical Binary (`hierarchical`)
- **Parameters to Change**: `g`, `softening`, pointer left-click, `time_scale`
- **Procedure**:
  1. Load `burrau` (`m1 = 3, m2 = 4, m3 = 5` at rest at `(1, 3)`, `(-2, -1)`, `(1, -1)`).
  2. Watch the three bodies fall together, execute a complex sequence of close encounters, and eject the lightest mass while the other two form a binary.
  3. Check `Energy` before and after ejection to verify conservation.
  4. Load `hierarchical` and left-click to kick body 1: observe whether the outer orbit becomes bound or escapes.
- **What to Measure / Observe**: `Energy`, number of close encounters before ejection, and which body escapes.
- **Physics / Math**: Starting from rest, potential energy converts into kinetic energy during collapse. Three-body encounters violate pairwise symmetry and transfer orbital energy so that one body carries positive energy (escape) while the remaining binary has negative binding energy, conserving total `E`. In the `hierarchical` preset, the wide third body's orbit is weakly bound and sensitive to small velocity kicks.
- **Follow-up Question**: How does increasing `softening` alter the number of close encounters and the escape velocity of the ejected body in `burrau`?

---

## 64. FitzHugh–Nagumo Excitable Medium (`fitzhugh_nagumo`)

### Experiment 130: Action-Potential Propagation Speed vs Diffusion and Recovery
- **Simulation / Preset**: `fitzhugh_nagumo` — Traveling Action Potential (`traveling_pulse`)
- **Parameters to Change**: `diffusion` (Diffusion D), `epsilon` (Recovery ε), `beta` (Threshold β), `gamma` (Recovery γ)
- **Procedure**:
  1. Load `traveling_pulse` (`D = 0.3, ε = 0.08, β = 0.7, γ = 0.8`) and observe the planar wave propagating from `x = 0` across the periodic tissue.
  2. Measure wave speed across the grid as `diffusion` is varied from `0.05` to `1.0`.
  3. Set `diffusion = 0.3` and vary `epsilon` between `0.02` and `0.2`: observe wave duration and refractory tail width.
  4. Switch `view_mode` to `w` and `both` to inspect the recovery variable trailing behind the front.
- **What to Measure / Observe**: `Excited Fraction` (primary metric), `Mean Recovery`, and time for the wavefront to traverse the `96 x 96` grid.
- **Physics / Math**: The FitzHugh–Nagumo equation `∂v/∂t = v - v³/3 - w + D∇²v + I` and `∂w/∂t = ε(v + β - γw)` is a simplified excitable membrane model. Wave speed scales as `c ~ sqrt(D)` in the sharp-front limit, while `ε` sets the separation between fast excitation (`v`) and slow recovery (`w`), determining action-potential duration and refractory period.
- **Follow-up Question**: How does doubling `diffusion` affect travel time across the periodic grid, and how does `epsilon` control the maximum sustainable pacing frequency?

### Experiment 131: Spiral Wave Rotation and Broken-Wave Reentry
- **Simulation / Preset**: `fitzhugh_nagumo` — Spiral Wave (`spiral_wave`)
- **Parameters to Change**: `epsilon`, `diffusion`, `stimulus`, `time_scale`, `view_mode`
- **Procedure**:
  1. Load `spiral_wave` (`v = 1.5` upper half, `-1.0` lower half along `x = N/2`, `w = 0.4`) and watch the broken wavefront curl into a rotating spiral.
  2. Lower `epsilon` from `0.08` to `0.02`: observe longer wavelength, slower rotation, and possible spiral core meander.
  3. Raise `diffusion` from `0.3` to `1.0` and note the spiral pitch and rotation period.
  4. Switch `view_mode` to `both` and watch the spiral arm and refractory wake chase each other around the core.
- **What to Measure / Observe**: `Excited Fraction`, `Mean Recovery`, spiral tip trajectory, and rotation period.
- **Physics / Math**: A spiral wave is a self-sustained reentrant excitation around a phase singularity where the wavefront meets its own refractory tail. Near the core, curvature reduces propagation speed; `epsilon` and `D` set the dispersion relation and core radius, making spiral waves the 2D mechanism behind cardiac arrhythmias (tachycardia/fibrillation).
- **Follow-up Question**: Why can a spiral wave persist indefinitely on a periodic grid without external stimulation, whereas a planar wave eventually homogenizes the tissue?

### Experiment 132: Refractory Block, Pacing, and Pointer Perturbation
- **Simulation / Preset**: `fitzhugh_nagumo` — Quiescent (`quiescent`), Depressed / Refractory (`depressed`), Periodic Oscillation (`periodic`)
- **Parameters to Change**: `stimulus` (Stimulus Current I), `epsilon`, `beta`, pointer left/right-click
- **Procedure**:
  1. Load `quiescent` and left-click a `4 x 4` patch (`v = 1.5`): watch a circular wave expand until it wraps around the periodic boundary.
  2. While the wave is passing, right-click ahead of it (`w = 1.5`): verify the refractory patch blocks or bends the wavefront.
  3. Load `depressed` and try left-clicking several sites: observe whether the hyperpolarized tissue can support a traveling wave.
  4. Load `periodic` (`stimulus = 0.45`, sinusoidal pacing) and vary `beta` and `gamma` to see whether the tissue enters sustained periodic firing or settles to rest.
- **What to Measure / Observe**: `Excited Fraction`, `Mean Recovery`, and propagation vs annihilation of locally excited patches.
- **Physics / Math**: Excitation requires crossing the cubic nullcline threshold `v - v³/3 - w + I > 0`. Elevated recovery `w` raises the threshold (refractoriness); strong stimulus or pacing lowers the barrier and can maintain periodic oscillation, while refractory or depressed tissue absorbs perturbations.
- **Follow-up Question**: Why does a second stimulus applied too soon after a first wave fail to propagate even if it locally excites `v`, and how does `epsilon` set the minimum recovery time?

---

## 65. Mandelbulb Fractal (`mandelbulb`)

### Experiment 133: Power Exponent and 3D Lobe Morphology
- **Simulation / Preset**: `mandelbulb` — Classic Mandelbulb (`classic`), Cubic Bulb (`power3`)
- **Parameters to Change**: `power` (Mandelbulb Power), `iterations` (Iterations), `zoom`
- **Procedure**:
  1. Load `classic` (`power = 8.0, iterations = 8, zoom = 1.6`) and observe the symmetric bulbous 3D fractal.
  2. Lower `power` through `6.0`, `4.0`, to `3.0`: watch the fine fractal ridges merge into smoother rounded lobes.
  3. Raise `power` through `9.0` to `12.0`: observe sharpening ridges and higher detail.
  4. Compare `Mean Iterations` across powers at fixed `iterations = 8`.
- **What to Measure / Observe**: `Power`, `Mean Iterations`, and changes in surface symmetry and lobe structure.
- **Physics / Math**: The Mandelbulb iterates `z -> z^p + c` in spherical coordinates `(r, θ, φ) -> (r^p, pθ, pφ)`. Changing `p` alters both the folding angle `pθ` and radial growth rate, changing the number of rotational symmetries and the distance estimator `DE = ½ |z| ln|z| / |dz|`.
- **Follow-up Question**: Why does `p = 8` yield strong 8-fold symmetries while `p = 3` produces a more compact, rounded bulb?

### Experiment 134: Iteration Depth, Zoom, and Distance-Estimator Detail
- **Simulation / Preset**: `mandelbulb` — High Detail (`detail`), Close-Up Zoom (`zoom`)
- **Parameters to Change**: `iterations` (Iterations), `zoom`, `rotation_speed`, `time_scale`
- **Procedure**:
  1. Load `detail` (`power = 8.0, iterations = 12, zoom = 1.7`) and compare against `iterations = 3` and `iterations = 6`.
  2. Switch to `zoom` (`zoom = 3.0, iterations = 10`) and inspect fine surface features.
  3. Adjust `rotation_speed` from `0.0` to `1.0` and `time_scale` to `3.0` to spin the view smoothly; drag with left-click to rotate yaw manually.
  4. Track `Mean Iterations` as `iterations` and `zoom` change.
- **What to Measure / Observe**: `Mean Iterations` (primary metric), `Steps`, and visual sharpness of ridges and self-similar detail.
- **Physics / Math**: Sphere tracing advances rays by the distance estimator derived from `|dz|` (the derivative of the iteration). Too few `iterations` truncates escape-time estimates, producing false surfaces or blobby artifacts; higher `iterations` and `zoom` resolve finer recursive structure at greater computational cost.
- **Follow-up Question**: Why does raising `iterations` change the visible shape even though the mathematical Mandelbulb is fixed?

### Experiment 135: View Modes, Lighting Angle, and Orbit-Trap Coloring
- **Simulation / Preset**: `mandelbulb` — Satellite Bulb (`satellite`), Classic Mandelbulb (`classic`)
- **Parameters to Change**: `view_mode` (shaded, orbit, depth), `light_angle` (Light Angle), `power`, `seed`
- **Procedure**:
  1. Load `satellite` (`power = 9.0, iterations = 10, zoom = 2.2`) in `shaded` view and vary `light_angle` from `0°` to `360°`: observe shadows and highlights shifting across the surface.
  2. Switch `view_mode` to `orbit` (orbit-trap colouring) and `depth` (iteration depth) to compare what each view exposes.
  3. Compare `classic` vs `satellite` in `depth` view: identify which regions require the most iterations to escape.
  4. Adjust `power` and `zoom` in `orbit` view to see how trap colours shift with the iteration map.
- **What to Measure / Observe**: `Power`, `Mean Iterations`, `Steps`, and visual contrast across `shaded`, `orbit`, and `depth` modes.
- **Physics / Math**: The `shaded` mode combines the distance-estimator normal with directional lighting from `light_angle`; `orbit` colours pixels by the minimum distance to an orbit trap during iteration; `depth` maps iteration count directly to brightness. Together they expose geometry, internal dynamics, and escape-time complexity of the same 3D map.
- **Follow-up Question**: Which view mode best distinguishes surface geometry from escape-time complexity, and why does `light_angle` have no effect on the `depth` view?



---

## 66. Rössler Attractor (`rossler_attractor`)

### Experiment 136: Period-Doubling Route and Z-Spike Timing
- **Simulation / Preset**: `rossler_attractor` — Classic Rössler (`classic`), Period Doubling (`period_doubling`), Sparse Chaos (`sparse`)
- **Parameters to Change**: `c` (Parameter c), `a` (Parameter a), `b` (Parameter b)
- **Procedure**:
  1. Load `classic` (`a = 0.2, b = 0.2, c = 5.7`) and watch the single-scroll spiral with sharp `z` spikes.
  2. Reset `c` to `2.5`, let the orbit settle, then step upward (`3.5`, `4.0`, `4.2`, `4.5`, `5.0`, `5.7`).
  3. Compare `period_doubling` (`c = 4.0`) and `sparse` (`c = 6.5`) for spike frequency and band thickness.
- **What to Measure / Observe**: `z` spike interval, orbit banding in the 3D trail, and `Steps`.
- **Physics / Math**: Rössler `dx/dt = -y - z`, `dy/dt = x + ay`, `dz/dt = b + z(x - c)`. For `c` above the homoclinic threshold, a stable period-1 limit cycle undergoes period doubling (period-2, 4, ...) and becomes a band-like chaotic attractor; each near-plane excursion produces a z-spike, so chaos manifests as irregular spike spacing.
- **Follow-up Question**: Around which `c` values do period-2 and period-4 windows appear before chaos, and how does `z` distinguish periodic from chaotic regimes?

### Experiment 137: Funnel Regime and Parameter Sensitivity
- **Simulation / Preset**: `rossler_attractor` — Funnel Chaos (`funnel`), Möbius Band (`möbius`)
- **Parameters to Change**: `a`, `b`, `c`, `trail_length`, `time_scale`
- **Procedure**:
  1. Load `funnel` (`a = 0.1, b = 0.1, c = 14.0`) and observe the wide funnel excursions and frequent z-spikes.
  2. Lower `c` to `8.0` and `5.0`: note how the attractor shrinks back toward the spiral band.
  3. Load `möbius` (`a = 0.1, b = 0.1, c = 4.0`) and compare its thin twisted band to `classic`.
  4. Increase `trail_length` to `2000` and set `time_scale = 0.3` to trace slow orbits cleanly.
- **What to Measure / Observe**: `x`, `y`, `z` range, trail density, and z-spike regularity.
- **Physics / Math**: Varying `a` and `b` changes the unstable focus eigenvalue and return-plane geometry, while `c` controls the stretching threshold in `z' = b + z(x - c)`. In the funnel regime the trajectory makes large vertical excursions before folding back; in the Möbius regime the return map wraps tightly around a thin band.
- **Follow-up Question**: Why does the funnel regime produce larger `z` excursions than the classic single-scroll band, and what role does the `x - c` threshold play?

### Experiment 138: Pointer Perturbation and Trajectory Relaxation on the Attractor
- **Simulation / Preset**: `rossler_attractor` — Classic Rössler (`classic`)
- **Parameters to Change**: pointer left-click, `c`, `time_scale`, `trail_length`
- **Procedure**:
  1. Load `classic` and let a steady attractor trail build up (`trail_length = 900`).
  2. Left-click several times to nudge `(x, z)` by `+0.2` and watch how the trajectory recovers.
  3. Compare recovery after a click at `c = 5.7` vs `c = 4.0` (period doubling) and `c = 3.0` (periodic).
  4. Repeat with `time_scale = 0.3` to observe the transient in slow motion.
- **What to Measure / Observe**: `x`, `y`, `z`, time to return to the attractor band, and change in spike timing.
- **Physics / Math**: The Rössler attractor is globally attracting in its basin: small kicks move the state off the attractor manifold, but the dissipative contraction (`div F = a + x - c < 0` on average) pulls trajectories back onto the same strange attractor. Near the period-doubling transition, sensitivity to initial perturbation grows and recovery trajectories diverge.
- **Follow-up Question**: Why does the trajectory return to the same geometric attractor after a click yet visit a different sequence of spiral loops?

---

## 67. Rayleigh–Taylor Instability (`rayleigh_taylor`)

> **Wave 35**: Full implementation completed in Wave 35.

### Experiment 139: Atwood Number and Buoyancy Growth Rate
- **Simulation / Preset**: `rayleigh_taylor` — Single-Mode Mushroom (`single_mode`), Bubble & Spike (`bubble_spike`)
- **Parameters to Change**: `atwood` (Atwood Number), `gravity` (Gravity), `perturbation`, `time_scale`
- **Procedure**:
  1. Load `single_mode` (`atwood = 0.6, gravity = 1.0, perturbation = 0.05`) and observe the interface roll up into a mushroom bubble and falling spike.
  2. Lower `atwood` to `0.1`, then raise it to `0.95`, keeping `gravity = 1.0`.
  3. Reset `atwood = 0.6` and vary `gravity` between `0.2` and `3.0`.
  4. Record `Mixing Fraction` at fixed `Steps` across each run.
- **What to Measure / Observe**: `Mixing Fraction` (primary metric), bubble/spike growth rate, and `Steps`.
- **Physics / Math**: In the Boussinesq variable-density formulation, buoyancy enters through `-g * A * ∂ρ/∂x` with effective acceleration `g_eff = gravity * atwood`. Linear Rayleigh–Taylor growth scales as `gamma ~ sqrt(A g k)` for perturbation wavenumber `k`; larger `A` or `gravity` accelerates the mushroom roll-up and increases the rate at which intermediate densities (`0.2 < rho < 0.8`) fill the grid.
- **Follow-up Question**: Does doubling `gravity` or doubling `atwood` produce the same growth rate in `Mixing Fraction`, and why (consider both enter via the product `g * A`)?

### Experiment 140: Viscosity, Diffusion, and Interface Sharpening
- **Simulation / Preset**: `rayleigh_taylor` — Single-Mode Mushroom (`single_mode`), Turbulent Mixing (`turbulent`)
- **Parameters to Change**: `viscosity` (Viscosity), `diffusion` (Diffusion), `view_mode` (View Mode)
- **Procedure**:
  1. Load `single_mode` (`viscosity = 0.02, diffusion = 0.005`) and switch `view_mode` between `density`, `vorticity`, and `speed`.
  2. Set `viscosity = 0.005` and `diffusion = 0.001`: watch sharper finger edges and finer vorticity filaments.
  3. Raise `viscosity` to `0.2` and `diffusion` to `0.05`: observe smoothing of the interface and damping of vorticity.
  4. Compare `Mixing Fraction` trajectories across the extremes at equal `Steps`.
- **What to Measure / Observe**: `Mixing Fraction`, interface sharpness, and vorticity intensity in the field view.
- **Physics / Math**: Viscosity `nu` damps vorticity (`nu ∇²ω`) while mass diffusion `kappa` smears the density jump (`kappa ∇²ρ`). High `nu` suppresses vortex roll-up and slows penetration of the interface; high `kappa` broadens the diffuse mixing layer and causes `Mixing Fraction` to rise quickly even before advective roll-up. The explicit scheme is stable while `h * max(nu, kappa) < 0.25`.
- **Follow-up Question**: Why does increasing `diffusion` raise `Mixing Fraction` even when vorticity and finger motion are damped?

### Experiment 141: Multi-Mode Fingers, View Modes, and Pointer Seeding
- **Simulation / Preset**: `rayleigh_taylor` — Multi-Mode Fingers (`multi_mode`), Weak Gravity (`weak_gravity`), Turbulent Mixing (`turbulent`)
- **Parameters to Change**: `perturbation` (Perturbation), `view_mode`, pointer left-click, `seed`
- **Procedure**:
  1. Compare `single_mode` (`perturbation = 0.05`) with `multi_mode` and `turbulent`: observe the number of competing fingers and mixing fronts.
  2. Set `perturbation = 0.0` (flat interface) and verify that the interface stays quiescent until perturbed; then left-click to flip a `5 x 5` density patch and add vorticity `+3.0`, seeding a local bubble/spike.
  3. Switch `view_mode` between `density`, `vorticity`, and `speed` while bubbles rise.
  4. Load `weak_gravity` and compare growth times against default `gravity`.
- **What to Measure / Observe**: `Mixing Fraction`, number of fingers/bubbles, and vorticity/speed patterns.
- **Physics / Math**: A flat interface (`perturbation = 0`) has no horizontal density gradient `∂ρ/∂x`, so the buoyancy torque vanishes and the equilibrium is linearly unstable only to perturbations. Non-zero perturbations seed growing modes of different wavenumbers; the fastest-growing modes select the finger wavelength, and pointer clicks inject localized density inversions plus vorticity that nucleate new bubbles/spikes.
- **Follow-up Question**: Why does a perfectly flat heavy-over-light interface remain stationary in the discrete equations until a perturbation or pointer click breaks the symmetry?

---

## 68. 2D Maxwell FDTD (`maxwell_2d`)

### Experiment 142: Double-Slit Diffraction and Frequency Scaling
- **Simulation / Preset**: `maxwell_2d` — Double Slit Interference (`double_slit`)
- **Parameters to Change**: `frequency` (Source Frequency), `source_mode` (Source Mode), `view_mode` (View Mode), `time_scale`
- **Procedure**:
  1. Load `double_slit` (`frequency = 12.0`, `source_mode = cw`, `view_mode = ez`) and observe plane waves diffracting through the two slits at `GY/2 ± 8`.
  2. Raise `frequency` from `6.0` to `30.0` in steps, letting the interference fringes settle at each value.
  3. Switch `source_mode` to `pulse` and send a single Gaussian wavepacket through the slits.
  4. Switch `view_mode` to `hy` and `energy` to compare magnetic and energy-density fringes.
- **What to Measure / Observe**: `Field Energy` (primary metric), `Max |Ez|`, and angular spacing of interference lobes behind the barrier.
- **Physics / Math**: In 2D TMz FDTD, the two slits act as coherent secondary sources separated by `d`. Constructive interference occurs at `d sin θ = m λ`; raising `frequency` shortens `λ` and narrows fringe spacing. With `source_mode = pulse`, finite-duration waves separate temporally into distinct wavefronts.
- **Follow-up Question**: Does doubling `frequency` roughly halve the angular spacing between adjacent bright lobes, and how does `view_mode = energy` (`Ez^2`) differ from `ez` in nodal contrast?

### Experiment 143: Dielectric Lens Focusing and Wavefront Refraction
- **Simulation / Preset**: `maxwell_2d` — Dielectric Lens (`lens`), Scattering (`scattering`)
- **Parameters to Change**: `epsilon_obs` (Obstacle εr), `epsilon_bg` (Background εr), `source_mode`, pointer right-drag
- **Procedure**:
  1. Load `lens` (`epsilon_bg = 1.0`, `epsilon_obs = 4.0`, `source_mode = pulse`) and place a source on the left (`source_x = 0.2`).
  2. Right-drag a biconvex lens profile in the middle of the grid using `epsilon_obs = 4.0`, then reset and test `epsilon_obs = 10.0`.
  3. Observe how the transmitted wavefront slows and bends inside the lens and converges to a focal region.
  4. Load `scattering` and right-drag a small cylinder; observe forward diffraction and shadow behind it.
- **What to Measure / Observe**: Focal convergence distance, `Field Energy`, and wavefront curvature before and after the dielectric.
- **Physics / Math**: In dielectric media, wave phase speed scales as `v = c / sqrt(εr)`, giving refractive index `n = sqrt(εr)`. A convex lens with `ε_obs > ε_bg` has longer optical path length at its center, bending plane wavefronts inward toward a focus according to Snell's law; higher `epsilon_obs` increases refraction.
- **Follow-up Question**: How does focal distance change when `epsilon_obs` increases from `4.0` to `10.0`, and how does that compare to `n = sqrt(εr)` lensmaker scaling?

### Experiment 144: Guided Modes and Resonant Cavity Energy Buildup
- **Simulation / Preset**: `maxwell_2d` — Waveguide (`waveguide`), Resonant Cavity (`cavity`)
- **Parameters to Change**: `frequency`, `source_x`, `source_mode`, `view_mode`, `time_scale`
- **Procedure**:
  1. Load `waveguide` (`cw` source) and watch the guided TMz mode propagate between the high-`ε` top/bottom walls.
  2. Sweep `frequency` to locate frequencies where the mode is cleanly guided versus cut off or radiating.
  3. Load `cavity` and observe waves reflecting off the walls and exiting through the central aperture; track `Field Energy` as resonances build.
  4. Switch `view_mode` to `energy` and `hy` and adjust `source_x` to drive the cavity from inside versus outside.
- **What to Measure / Observe**: `Field Energy`, `Max |Ez|`, standing-wave node patterns, and leakage through the cavity aperture.
- **Physics / Math**: High-`ε` walls (`ε = 20`) reflect incident waves strongly due to impedance mismatch. In the waveguide, transverse boundary conditions quantize allowed modes at discrete cutoff frequencies; in the cavity, reflections interfere constructively at resonant frequencies, producing sharp `Field Energy` peaks and standing-wave patterns.
- **Follow-up Question**: Why does `Field Energy` oscillate or grow sharply at certain `frequency` values in `cavity`, and how does placing `source_x` inside the cavity change energy buildup?

---

## 69. Orbital Resonances (Restricted 3-Body) (`orbital_resonance`)

### Experiment 145: Kirkwood Gap Formation vs Planet Mass
- **Simulation / Preset**: `orbital_resonance` — Kirkwood Gaps (`kirkwood`)
- **Parameters to Change**: `planet_mass` (Planet Mass), `asteroids` (Asteroids), `time_scale`, `trail_length`
- **Procedure**:
  1. Load `kirkwood` (`asteroids = 300`, `planet_mass = 0.001`, `planet_radius = 2.5`) and run long enough for asteroids to complete many orbits.
  2. Observe cleared annular gaps at the 2:1, 3:2, and 3:1 mean-motion resonances with the planet.
  3. Lower `planet_mass` to `0.0005`, then raise it to `0.01` and compare gap width and clearing timescale.
  4. Record `Mean Radius` and `Resonant Fraction` over time.
- **What to Measure / Observe**: `Mean Radius` (primary metric), `Resonant Fraction`, and width of cleared resonance gaps.
- **Physics / Math**: The restricted three-body acceleration includes direct and indirect planetary perturbations of strength `GM_p`. Asteroids near rational period ratios `R_p / r = p / q` experience repeated conjunctions at the same orbital phase, pumping eccentricity until they cross neighbouring orbits or scatter. Stronger `planet_mass` widens the chaotic resonance zones and clears gaps faster.
- **Follow-up Question**: How does doubling `planet_mass` affect the width of the 2:1 and 3:1 gaps and the time needed for `Resonant Fraction` to drop?

### Experiment 146: Trojan Libration at L4/L5
- **Simulation / Preset**: `orbital_resonance` — Trojan Clouds (`trojan`), Plutinos (3:2) (`plutinos`)
- **Parameters to Change**: `planet_mass`, `planet_radius`, `trail_length`, `time_scale`
- **Procedure**:
  1. Load `trojan` (`r ≈ planet_radius`, initial angles near `60°`) and observe asteroids librating around the triangular Lagrange point `L4`.
  2. Raise `planet_mass` from `0.0005` to `0.01` and observe whether the Trojan cloud stays coherent or destabilizes.
  3. Switch to `plutinos` (`r ≈ 3.9`, 3:2 resonance) and watch resonant orbits trace looping trajectories.
  4. Left-click at different radii to move the planet and compare `Mean Radius` and `Resonant Fraction`.
- **What to Measure / Observe**: `Mean Radius`, `Resonant Fraction`, and angular/radial spread of the trailing `60°` cluster.
- **Physics / Math**: In the circular restricted three-body problem, `L4` and `L5` are stable equilibrium points for small `planet_mass` (`GM_p << GM_sun`), trapping test particles in horseshoe/tadpole librations around `±60°`. In the 3:2 resonance (`plutinos`), each asteroid completes two orbits per planet orbit, locking conjunctions near perihelion.
- **Follow-up Question**: Why do Trojan asteroids remain clustered near `60°` ahead of the planet at small `planet_mass`, and what happens to the cloud as `planet_mass` grows?

### Experiment 147: Chaotic Scattering in the Inner Belt and Scattered Disk
- **Simulation / Preset**: `orbital_resonance` — Inner Belt (`inner_belt`), Scattered Disk (`scattered`)
- **Parameters to Change**: `planet_mass`, `asteroids`, `trail_length`, pointer left-click
- **Procedure**:
  1. Load `inner_belt` (`r = 1.5..2.0`) with `planet_mass = 0.001` and observe close encounters scattering asteroids.
  2. Load `scattered` (`r = 2.0..5.5`) and raise `planet_mass` to `0.01`: watch chaotic orbits get pumped to large radii or ejected.
  3. Increase `trail_length` to `120` to trace the full scattering arcs of individual asteroids.
  4. Left-click at different positions to relocate the planet's orbital radius (`1.5..4.0`) and observe how close encounters reshape the disk.
- **What to Measure / Observe**: `Mean Radius`, `Resonant Fraction`, and fraction of high-radius/escaping trails.
- **Physics / Math**: Outside resonant islands, close approaches with the planet exchange gravitational energy and angular momentum (`~1/|r_p - r|^3`), producing horseshoe scattering and diffusion in semi-major axis. At larger `planet_mass`, the Hill sphere expands and scattering becomes strongly chaotic.
- **Follow-up Question**: How does increasing `planet_mass` shift `Mean Radius` in `scattered` over the same number of `Steps`, and which asteroids are most strongly scattered?

---

## 70. FPU Nonlinear Chain (`fpu_chain`)

### Experiment 148: Fermi's Recurrence and Mode Energy Sharing
- **Simulation / Preset**: `fpu_chain` — Alpha FPU (`alpha_chain`), Fermi Recurrence (`recurrence`)
- **Parameters to Change**: `alpha` (Quadratic Nonlinearity), `beta` (Quartic Nonlinearity), `damping`, `time_scale`, `view_mode`
- **Procedure**:
  1. Load `recurrence` (`alpha = 0.25, beta = 0.15, damping = 0`) with `view_mode = displacement` and observe the fundamental sine mode spread across the 128-mass chain.
  2. Track `Recurrence` and `Max Displacement` over time: watch `Recurrence` dip toward `0` as energy spreads into higher modes and then return toward `1.0` (Fermi–Pasta–Ulam–Tsinguta recurrence).
  3. Lower `alpha` to `0.05` and compare the recurrence period and depth.
  4. Switch `view_mode` between `displacement`, `velocity`, and `energy` to inspect the spatial redistribution of energy.
- **What to Measure / Observe**: `Recurrence` (primary metric), `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift`, and `Steps`.
- **Physics / Math**: The FPU Hamiltonian couples nearest-neighbor masses with linear, quadratic (`alpha`), and quartic (`beta`) spring terms. In a purely harmonic chain (`alpha = beta = 0`) normal modes are independent; weak nonlinearity mixes them and transfers energy out of the initial sine mode, yet the near-integrable KAM tori keep the motion quasi-periodic so energy nearly returns (Fermi's recurrence).
- **Follow-up Question**: How does raising `alpha` or `beta` alter the time to the first recurrence minimum, and what happens to `Recurrence` as nonlinearity increases toward ergodic thermalization?

### Experiment 149: Alpha vs Beta Nonlinearity and Wavepacket Dispersion
- **Simulation / Preset**: `fpu_chain` — Alpha FPU (`alpha_chain`), Beta FPU (`beta_chain`), Localized Wavepacket (`localized_packet`)
- **Parameters to Change**: `alpha`, `beta`, `time_scale`, `seed`
- **Procedure**:
  1. Compare `alpha_chain` (`alpha = 0.25, beta = 0`) and `beta_chain` (`alpha = 0, beta = 0.3`) at equal `Steps`: compare `Energy Drift`, `Recurrence`, and `Max Displacement`.
  2. Load `localized_packet` (Gaussian pulse at mid-chain) and watch the packet spread ballistically and shed dispersive ripples.
  3. Left-click at different positions on the canvas to inject localized velocity kicks.
  4. Set `alpha = 0, beta = 0` and verify that the initial sine mode oscillates without mode transfer.
- **What to Measure / Observe**: `Recurrence`, `Total Energy`, `Energy Drift`, and spatial profile in `energy` view.
- **Physics / Math**: Asymmetric quadratic forces (`alpha`) break reflection symmetry `q -> -q` (generating both even and odd harmonics), whereas symmetric quartic forces (`beta`) preserve `q -> -q` symmetry while still coupling modes. Setting `alpha = beta = 0` recovers the linear chain where every normal mode oscillates at its own frequency without energy exchange.
- **Follow-up Question**: Why does the purely quadratic chain (`beta = 0`) show asymmetric peak/trough distortion in `displacement` view while the purely quartic chain (`alpha = 0`) remains symmetric?

### Experiment 150: Damping and Thermalized Bath Relaxation
- **Simulation / Preset**: `fpu_chain` — Thermalized Bath (`thermal`), Fermi Recurrence (`recurrence`)
- **Parameters to Change**: `damping`, `time_scale`, `seed`, pointer left-click
- **Procedure**:
  1. Load `thermal` (`alpha = 0.25, beta = 0.1`) with seeded random initial displacements/velocities and observe erratic multi-mode motion with `Recurrence ≈ 0`.
  2. Raise `damping` from `0.0` to `0.02` and watch `Total Energy` and `Energy Drift` decay exponentially toward zero.
  3. Compare `damping = 0.0` on `recurrence` vs `damping = 0.01`: observe whether damping destroys long-time Fermi recurrence.
  4. Left-click repeatedly on `thermal` to inject localized kicks and observe energy mixing.
- **What to Measure / Observe**: `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift` (%), `Recurrence`, and `Steps`.
- **Physics / Math**: Velocity damping removes kinetic energy at each substep, driving the chain toward the trivial equilibrium `q = 0, v = 0`. Without damping, symplectic velocity Verlet keeps `Energy Drift` small (`< 5%`), while damping dissipates energy monotonically (`Energy Drift < 0`).
- **Follow-up Question**: How does the energy decay rate depend on `damping`, and why does `Recurrence` become ill-defined once the chain relaxes to zero?

---

## 71. Discrete Quantum Walk (`quantum_walk`)

### Experiment 151: Ballistic vs Diffusive Spreading and the Role of Decoherence
- **Simulation / Preset**: `quantum_walk` — Hadamard Ballistic (`hadamard_ballistic`), Dephased / Classical-like (`decoherent`)
- **Parameters to Change**: `decoherence`, `time_scale`, `view_mode`, `seed`
- **Procedure**:
  1. Load `hadamard_ballistic` (`coin_angle = pi/4, decoherence = 0.0`) and record `Spread (σ)` and `Mean Position` at several `Steps` values.
  2. Verify that `Spread (σ)` grows linearly with `Steps` (`σ ∝ t`, ballistic) with two dominant outer peaks and a central dip.
  3. Switch to `decoherent` (`decoherence = 0.12`) and track `Spread (σ)` vs `Steps`: observe diffusive `√t` spreading and smoothing of interference peaks.
  4. Sweep `decoherence` from `0.0` to `0.3` and plot `Spread (σ)` at fixed `Steps`.
- **What to Measure / Observe**: `Spread (σ)` (primary metric), `Mean Position`, `Norm`, `Peak Probability`, `Inverse IPR`, `Entropy`, and `Steps`.
- **Physics / Math**: A discrete-time quantum walk evolves `|ψ(t+1)⟩ = S (I ⊗ C(θ)) |ψ(t)⟩`. Unlike a classical coin-toss walk where probabilities add incoherently (`σ ~ √t`), quantum amplitudes interfere constructively at the wavefronts, producing ballistic propagation `σ ~ t`. Random phase kicks (`decoherence > 0`) destroy off-diagonal coherence, suppressing interference and restoring classical diffusion.
- **Follow-up Question**: At what `decoherence` value does `Spread (σ)` transition from ballistic to diffusive scaling, and does `Norm` remain conserved across all dephasing strengths?

### Experiment 152: Coin Angle, Grover Coin, and Zeno-Like Localization
- **Simulation / Preset**: `quantum_walk` — Hadamard Ballistic (`hadamard_ballistic`), Grover Coin (`grover_coin`), Localized (`localized`)
- **Parameters to Change**: `coin_angle`, `view_mode` (probability / phase), `time_scale`
- **Procedure**:
  1. Load `hadamard_ballistic` (`coin_angle = 0.785`) and switch `view_mode` between `probability` and `phase`: inspect phase winding across the two wavefronts.
  2. Load `grover_coin` (`coin_angle ≈ 1.54`) and compare peak sharpness and `Spread (σ)` with Hadamard.
  3. Load `localized` (`coin_angle = 0.001`): observe that probability stays trapped near the origin (`Spread (σ)` remains small, high `Peak Probability`, high `Inverse IPR`).
  4. Sweep `coin_angle` across `[0.0, 1.57]` and record `Spread (σ)` at fixed `Steps`.
- **What to Measure / Observe**: `Spread (σ)`, `Peak Probability`, `Inverse IPR`, `Entropy`, and `Norm`.
- **Physics / Math**: The generalized coin `C(θ) = [[cos θ, sin θ], [sin θ, -cos θ]]` mixes the left/right coin components before the shift. At `θ = π/4` (Hadamard) it maximizes balanced mixing and ballistic speed `1/√2`; at `θ ≈ π/2` (Grover coin) it strongly mixes the coin; as `θ -> 0`, `C(θ) -> σ_z` leaves the coin state nearly unchanged so the particle oscillates locally in a Zeno-like trapped state.
- **Follow-up Question**: How does `Inverse IPR` vary with `coin_angle`, and why does `coin_angle = 0` trap the walker at the initial site?

### Experiment 153: Initial Packet Width, Packet Steering, and Entropy
- **Simulation / Preset**: `quantum_walk` — Wide Gaussian Packet (`wide_packet`), Hadamard Ballistic (`hadamard_ballistic`)
- **Parameters to Change**: `initial_width`, pointer left-click, `time_scale`, `seed`
- **Procedure**:
  1. Load `wide_packet` (`initial_width = 8.0, coin_angle = pi/4`) and compare initial `Spread (σ)` and `Entropy` against `hadamard_ballistic` (`initial_width = 0.0`).
  2. Run both to the same `Steps` and compare their spread rate (`Δσ / Δt`) and `Entropy`.
  3. Left-click at different horizontal positions on the canvas to move the packet origin and reset; verify that `Mean Position` tracks the new center.
  4. Increase `time_scale` from `0.25` to `4.0` and observe how the number of discrete steps per frame changes `Spread (σ)`.
- **What to Measure / Observe**: `Spread (σ)`, `Mean Position`, `Entropy`, `Peak Probability`, `Norm`, and `Steps`.
- **Physics / Math**: The initial Gaussian distribution adds spatial variance `σ_0^2` to the walk's ballistic envelope `σ(t)^2 ≈ σ_0^2 + v_ballistic^2 t^2`. The Shannon `Entropy` measures delocalization across the 256 lattice sites and rises as the wave packet spreads toward a broad ballistic distribution, while `Norm = 1` is preserved by the unitary walk.
- **Follow-up Question**: Does changing `initial_width` from `0` to `8` alter the asymptotic ballistic velocity `Δσ / Δt`, and how does `Entropy` differ between the localized and wide initial states?

