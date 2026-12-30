# Aether Teaching Guide — Practical Lesson Plans

This guide provides 7 hands-on lesson modules (45–60 minutes each) using the Aether computational physics studio. Each module lists learning objectives, prerequisites, exact simulations/presets, guided questions, expected observations and HUD metrics, assessment ideas, and links to the companion Vietnamese tutorial/problem-set files and full simulation references.

## Classroom Workflow

- **Small groups (2–3 students per workstation)**: Rotate roles between driver (mouse/keyboard), recorder (HUD metrics and notes), and skeptic (predictions and error checks).
- **Four-step inquiry cycle (12–15 min per experiment)**: (1) Predict before running → (2) Open preset and run 10–20 s → (3) Read live metrics and vary **one** parameter → (4) Explain the physical mechanism and numerical artifacts.
- **Pointer controls**: Left-click/drag usually interacts physically (drag bobs, splash fluid, paint seeds/charges); right-click is a secondary tool (repel boids/slime mold, cut cloth springs, paint dielectrics in `maxwell_2d`); mouse wheel rapidly tunes key parameters or brush radius.
- **Record configurations**: Always log parameter values (`dt`, `ω`, `T`, `F`, `k`, `softening`) because many metrics depend directly on step size and boundary conditions.

---

## Module 1: Chaos & the Double Pendulum

- **Objectives**: Distinguish periodic/quasi-periodic motion from deterministic chaos; quantify sensitive dependence on initial conditions and finite-time Lyapunov exponent; inspect RK4 energy conservation.
- **Prerequisites**: Lagrangian mechanics of coupled pendulums, phase space `(θ, ω)`, mechanical energy `E = T + V`.
- **Simulations & Presets**:
  - Open `pendulum` (Double Pendulum Chaos) → `near_periodic` (`[0.28, 0.34]`) → `classic` (`[2.0, 2.5, 0, 0]`, 1 ghost, perturbation `1e-4`) → `sensitivity` (4 ghosts).
  - Extension: `lorenz` (`lorenz_classic`: `σ=10, ρ=28, β=8/3`) to contrast a 4D mechanical system with a 3D dissipative attractor.
- **Guided Questions**:
  - Why does `near_periodic` appear regular initially before diverging? Which energy regime brings out strong nonlinearity?
  - With an initial offset of `10⁻⁴`, how many seconds until `Max Divergence` reaches `O(1)` m?
  - In `lorenz_classic`, why is phase-space `Divergence` negative while `Lyapunov λ` stays positive?
- **Expected Observations & Metrics**:
  - `Total Energy` (J) and `Energy Drift` (%) stay near zero with `damping = 0` (`RK4`, `h ≤ 0.004 s`); setting `damping = 1.0` and `sensitivity_ghosts = 0` produces clear negative drift.
  - `Max Divergence` grows exponentially from `~10⁻⁴ m` toward `O(l)`; `Lyapunov λ` settles to a positive value (a few `s⁻¹`) before saturating once trajectories separate macroscopically.
  - On `lorenz_classic`, `Lyapunov λ ≈ 0.9` while `Divergence ≈ -13.67 = -(σ + 1 + β)` (volume contraction with stretching along unstable directions).
- **Assessment Ideas**: Plot `ln(d_max / d_0)` vs. time from recorded data to estimate `λ`; compare with dragging bob 2 near `θ₂ ≈ π/2` using left-click.
- **Companion Materials**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#4-double-pendulum-chaos-pendulum).

---

## Module 2: Waves & Interference

- **Objectives**: Explain Young's double-slit interference and wavelength scaling `λ = c / f`; contrast absorbing vs. reflective boundaries; connect CFL substepping to numerical stability.
- **Prerequisites**: 2D scalar wave equation, frequency, wavelength, superposition, and boundary reflections.
- **Simulations & Presets**:
  - Open `wave` → `double_slit` (`c=150, γ=0.22, f=1.4`, absorbing walls, two sources).
  - Compare `ripple_tank` (single pulse, reflective walls) and `standing_modes` (reflective, low damping `γ=0.02`).
  - Extension: `maxwell_2d` → `double_slit` (`ε` barrier at `x = 0.55 W`, slits at `y = GY/2 ± 8`).
- **Guided Questions**:
  - Sweep `frequency` from `1.0` to `3.0 Hz` with the mouse wheel: how does fringe spacing change, and does it match `λ = c / f` on the HUD?
  - Switch `boundaries` to `reflective` in `double_slit`: why do the clean fringes degrade?
  - Why does `sonic_boom` (`plane` source) form straight wavefronts rather than concentric rings?
- **Expected Observations & Metrics**:
  - `Wavelength` (grid cells) scales inversely with `Frequency` (Hz); `Peak |u|` stabilizes once the continuous source reaches steady state.
  - In `standing_modes`, `Wave Energy` exhibits beating oscillations from eigenmode superposition.
  - With `damping = 0` and `source_mode = none`, `Wave Energy` stays nearly constant until waves hit the boundaries.
- **Assessment Ideas**: Record positions of central and ±1 maxima at two frequencies and verify the spacing ratio approximately equals `f₂ / f₁`.
- **Companion Materials**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#3-wave-interference-wave).

---

## Module 3: Slime Mold & Emergent Computation

- **Objectives**: Understand how local chemotactic rules and adaptive vein flow in `Physarum polycephalum` solve network optimization (maze solving) without central control; compare with Reynolds flocking (`boids`).
- **Prerequisites**: Emergence (local rules → global order), trail fields, basic Kirchhoff/Poiseuille flow intuition.
- **Simulations & Presets**:
  - Open `slime_mold` → `foraging_network` (`foraging` mode, 3,500 agents) and `maze` (Tero–Nakagaki adaptive conductance network).
  - Explore `shuttle` (`streaming` peristaltic flow) and `habituation` (memory & aversion).
  - Contrast with `boids` → `murmuration` and `vortex` (tracking `Order φ`).
- **Guided Questions**:
  - In `foraging_network`, how do `decay` and `diffusion` affect pruning of redundant branches?
  - In `maze`, why does superlinear conductance `dD/dt = |Q|^γ - μD` (`flow_gamma ≈ 1.8`) prune dead ends while preserving the shortest route?
  - Compare `slime_mold` (agents + chemical field) with `boids` (steering rules): how do their order metrics behave?
- **Expected Observations & Metrics**:
  - `foraging_network`: `Total Trail Mass` rises then plateaus as veins reinforce; `Heading Entropy` drops as agents funnel toward food sources.
  - `maze`: `path_length` approaches `shortest` while `active_veins` drops through pruning of suboptimal tubes.
  - `boids` `murmuration`: high `Order φ` when `alignment > 0`; setting `alignment = 0` collapses polarization.
- **Assessment Ideas**: Plot `active_veins` and `path_length` over time in `maze` and explain how flow feedback solves shortest-path selection locally.
- **Companion Materials**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#13-boids-flocking-boids), [simulations-extended.md](simulations-extended.md#7-physarum-slime-mold-physarum).

---

## Module 4: Statistical Physics & the Ising Model

- **Objectives**: Observe the 2D order–disorder phase transition at `T_c ≈ 2.269 J/k_B`; interpret domain walls, critical fluctuations, and field-driven domain nucleation/coarsening.
- **Prerequisites**: 2D square-lattice Ising Hamiltonian, Boltzmann factor `exp(-ΔE / T)`, Metropolis detailed balance.
- **Simulations & Presets**:
  - Open `ising` → `ferromagnetic` (`T=1.2, H=0.05`) → `critical` (`T=2.269, H=0`) → `paramagnetic` (`T=4.5, H=0`).
  - Explore `domain_wall` (`T=1.5`, half `+1`/half `-1`) and `nucleation` (`T=2.0, H=0.35`).
  - Extension: `ising_3d` (3D cubic `10×10×10`) or `sandpile` (`random_rain`) for self-organized criticality.
- **Guided Questions**:
  - Use the mouse wheel to heat from `T = 1.2` to `3.5`: where does `|Magnetization|` drop most sharply as `Domain walls` surge?
  - At `T = 2.269` (`critical`), why does `|Magnetization|` fluctuate widely around zero?
  - In `nucleation` or with `field > 0`, why does a domain wall drift in one direction?
- **Expected Observations & Metrics**:
  - Ordered phase (`T < T_c`): high `|Magnetization|` (`≈ 0.9–1.0`), low `Energy / spin`, tiny `Domain walls`.
  - Critical point (`T ≈ 2.269`): scale-free clusters and strong fluctuations in `|Magnetization|`.
  - Disordered phase (`T = 4.5`): `|Magnetization| ≈ 0` (`~1/√N`), `Domain walls ≈ 50%`.
- **Assessment Ideas**: Tabulate mean `|Magnetization|` and `Domain walls` at `T ∈ {1.0, 1.5, 2.0, 2.27, 3.5, 4.5}`, sketch `|m|(T)`, and estimate `T_c` empirically.
- **Companion Materials**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#10-ising-model-ising).

---

## Module 5: Fluid Instabilities

- **Objectives**: Identify canonical hydrodynamic instabilities—von Kármán vortex shedding, Kelvin–Helmholtz shear layers, Rayleigh–Taylor mixing, and Rayleigh–Bénard convection—and link them to Reynolds number and buoyancy forcing.
- **Prerequisites**: Navier–Stokes/Boussinesq intuition, kinematic viscosity `ν`, Reynolds number `Re`, buoyancy.
- **Simulations & Presets**:
  - Open `fluid` (D2Q9 Lattice Boltzmann) → `karman` (`ω=1.72`, view `curl`) → `plume` → `jet` → `dam_break`.
  - Compare `kelvin_helmholtz` (2D point vortices, `Enstrophy`) and `rayleigh_taylor` (`single_mode` vs. `multi_mode`, `Mixing Fraction`).
- **Guided Questions**:
  - In `karman`, lower `ω` from `1.90` toward `0.60`: where does `Re` drop low enough that vortex shedding ceases?
  - In `rayleigh_taylor`, how does raising `atwood` (`0.1 → 0.95`) accelerate `Mixing Fraction` growth?
  - Why does initial perturbation wavelength determine the number of rising fingers in `multi_mode` vs. `single_mode`?
- **Expected Observations & Metrics**:
  - `fluid`: `Viscosity ν = (1/ω - 0.5)/3` rises as `ω` falls, lowering `Re ≈ 0.1·ny/ν`; `Max Speed` stays bounded near low Mach.
  - `rayleigh_taylor`: `Mixing Fraction` (fraction of cells with `0.2 < ρ < 0.8`) grows faster with higher `g·A` and slows under larger `viscosity` or `diffusion`.
  - `kelvin_helmholtz`: `Enstrophy` increases as shear layers roll up into vortex chains.
- **Assessment Ideas**: Plot `Re` vs. `ω` in `karman` and match against `curl` screenshots at three `ω` values to pinpoint the onset of shedding.
- **Companion Materials**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#2-lattice-boltzmann-fluid-fluid), [simulations.md](simulations.md#18-rayleightaylor-instability-rayleigh_taylor).

---

## Module 6: Orbital Mechanics

- **Objectives**: Verify symplectic energy conservation and Keplerian scaling; explore three-body dynamics (Chenciner–Montgomery figure-eight and Burrau's 3-4-5 problem); observe mean-motion resonances and Trojan `L4–L5` libration.
- **Prerequisites**: Newtonian gravity, total mechanical energy, orbital resonance ratios.
- **Simulations & Presets**:
  - Open `nbody` → `figure_eight` and `solar_system`; perturb `dt`, `softening`, and `theta`.
  - Open `three_body` → `burrau` (3-4-5 masses at rest) to observe chaotic close encounters and ejection.
  - Open `orbital_resonance` → `kirkwood` and `trojan` (`L4` cloud).
- **Guided Questions**:
  - In `nbody` `figure_eight`, what happens to `Energy Drift` and the choreography when `dt` is raised to `0.02` or `softening` is dropped to `0.01`?
  - In `solar_system`, why do planets initialized for `G = 1.0` become eccentric or escape when `Gravity G` is lowered to `0.9`?
  - In `orbital_resonance` `kirkwood`, how does increasing `planet_mass` (`0.0005 → 0.01`) widen the gaps?
- **Expected Observations & Metrics**:
  - `nbody`: leapfrog keeps `Energy Drift` small (`< 2%` on `figure_eight` at default step); coarse Barnes–Hut `theta = 1.0` degrades energy accuracy.
  - `three_body`: normalized `Energy = E / |E_0|` stays near `1.0` through chaotic encounters and ejection.
  - `orbital_resonance`: `Resonant Fraction` tracks asteroids near 2:1, 3:1, and 3:2 resonances; `Mean Radius` shifts as gaps clear.
- **Assessment Ideas**: Measure `Energy Drift` across three `(dt, softening)` pairs on `figure_eight` and summarize the accuracy–speed tradeoff.
- **Companion Materials**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#1-n-body-gravity-nbody), [simulations.md](simulations.md#20-orbital-resonances-orbital_resonance).

---

## Module 7: Quantum Walk & FPU Chain

- **Objectives**: Contrast ballistic spreading (`σ ∝ t`) of a discrete quantum walk with diffusive classical spreading (`σ ∝ √t`) under decoherence; understand Fermi–Pasta–Ulam–Tsingou mode mixing and near-recurrence in a nonlinear lattice.
- **Prerequisites**: Two-component quantum coin–shift dynamics, nonlinear spring chains, Fourier eigenmodes.
- **Simulations & Presets**:
  - Open `quantum_walk` → `hadamard_ballistic` (`coin_angle = π/4`, `decoherence = 0`) → `decoherent` and `grover_coin`.
  - Open `fpu_chain` → `recurrence` (128 masses, small `α/β`) → `beta_chain` and `localized_packet`.
  - Extension: `quantum` → `double_slit` and `barrier` (tunneling when `⟨H⟩ < V₀`).
- **Guided Questions**:
  - Why does `Spread (σ)` grow linearly in `hadamard_ballistic` but roughly as `√t` once `decoherence > 0`?
  - In `fpu_chain` `recurrence`, why does energy injected into one mode spread across modes and then nearly return to the initial state?
  - In `quantum` `barrier`, how does probability leak to the right even when `⟨H⟩ < V₀`?
- **Expected Observations & Metrics**:
  - `quantum_walk`: near-linear `Spread (σ)` in `hadamard_ballistic`; raising `decoherence` washes out the outer ballistic peaks toward a diffusive Gaussian profile.
  - `fpu_chain`: `Recurrence` rebounds toward `1.0` after a finite recurrence time in `recurrence`/`alpha_chain`; stronger `beta` thermalizes energy more thoroughly.
  - `quantum`: `Norm ⟨ψ|ψ⟩` stays `≈ 1.0` (unless pointer-injected); `barrier` splits the packet into reflected and transmitted parts.
- **Assessment Ideas**: Compare `σ(t)` (or peak profiles) between `hadamard_ballistic` and `decoherent`; in `fpu_chain`, record the first `Recurrence` maximum and test sensitivity to `α`.
- **Companion Materials**: [tutorials-vi.md](tutorials-vi.md), [bai-tap-vi.md](bai-tap-vi.md), [simulations.md](simulations.md#9-quantum-wave-packet-quantum), [simulations.md](simulations.md#quick-comparison-table).

---

## Suggested Pacing & Assessment Rubric

| Module | Focus | Core Sims | Suggested Time | Primary Metrics |
|---|---|---|---|---|
| 1 | Chaos & Double Pendulum | `pendulum`, `lorenz` | 45–60 min | `Max Divergence`, `Lyapunov λ` |
| 2 | Waves & Interference | `wave`, `maxwell_2d` | 45 min | `Wavelength`, `Wave Energy` |
| 3 | Slime Mold & Emergence | `slime_mold`, `boids` | 45–60 min | `active_veins`, `Order φ` |
| 4 | Statistical Physics & Ising | `ising`, `ising_3d` | 45–60 min | `|Magnetization|`, `Domain walls` |
| 5 | Fluid Instabilities | `fluid`, `rayleigh_taylor`, `kelvin_helmholtz` | 60 min | `Re`, `Mixing Fraction` |
| 6 | Orbital Mechanics | `nbody`, `three_body`, `orbital_resonance` | 60 min | `Energy Drift`, `Resonant Fraction` |
| 7 | Quantum Walk & FPU Chain | `quantum_walk`, `fpu_chain`, `quantum` | 60 min | `Spread (σ)`, `Recurrence` |

**4-level rubric**: (1) *Pass*: opens correct presets and reads HUD metrics; (2) *Proficient*: varies one parameter and describes qualitative trends accurately; (3) *Strong*: connects trends to governing equations and logs consistent data; (4) *Exemplary*: designs controlled comparisons and diagnoses numerical error sources (`dt`, grid resolution, boundaries).

## Related Documentation

- Step-by-step Vietnamese tutorials: [tutorials-vi.md](tutorials-vi.md)
- Vietnamese practice exercises: [bai-tap-vi.md](bai-tap-vi.md)
- Full simulation reference (equations, controls, presets): [simulations.md](simulations.md) and [simulations-extended.md](simulations-extended.md)
