# Survey of Numerical Methods in Aether

This document surveys the numerical methods actually implemented in
`crates/aether-core/src/sims/` and the simulation loop in
`crates/aether-core/src/engine/mod.rs`. Everything described here is verified
against the source; methods that do not exist in the code are called out as such.

## 1. Simulation architecture and time stepping

- `AetherEngine` owns a single `Box<dyn Simulation>` and calls `step(dt: f32)` per
  frame with a frame `dt` supplied by the host (nominally 60 Hz in the UI).
- The `Simulation` trait exposes `meta`, `resize`, `reset`, `step`, `set_param`,
  `param`, `apply_preset`, `pointer`, `metrics`, `primary_metric`, `render_field`,
  and `render_drawlist`.
- Field/lattice sims store state in `f32` for memory and throughput; trajectory
  integrators (Lorenz, double pendulum, N-body, molecular dynamics, three-body,
  orbital resonance) keep state in `f64` to reduce phase and energy drift.
- The frame `dt` is only wall-time; sims rescale by `time_scale`, choose substeps
  internally, and clamp substep counts (typically 1–64) to stay stable under slider
  changes.

## 2. ODE integrators

### 2.1 Fourth-order Runge–Kutta (RK4)

- **Lorenz and 3D attractors** (`lorenz.rs`): `rk4` advances both the state `p` and
  the tangent vector `v` using `deriv(p)` and the Jacobian-vector product
  `jac_vec(p, v)`. The tangent is renormalized each step (`ln|v|` accumulated into
  `lyap_sum`) for the Lyapunov exponent; blow-up triggers `reset()`. Each frame runs
  `STEPS_PER_FRAME` steps. A unit test checks RK4 against a 200× refined reference
  (`err < 1e-6`, ≥1000× better than Euler).
- **Double pendulum** (`double_pendulum.rs`, `pendulum.rs`): `rk4_step` on
  `(θ₁, θ₂, ω₁, ω₂)` with accelerations from the Lagrangian. Substeps satisfy
  `h ≤ 0.002`, capped at 64. A shadow trajectory offset by `1e-6` in `θ₁` runs in
  parallel for online Lyapunov estimation.
- **Other RK4 users**: `magnetic_pendulum.rs`, `chua_circuit.rs`, and the nonlinear
  step of `soliton.rs` (split-step Fourier + RK4).
- **Accuracy/conservation**: RK4 is 5th-order local, 4th-order global, but **not
  symplectic** — energy drifts over long runs. It is therefore reserved for short
  horizon systems or chaos diagnostics (where phase error is the observable), not
  for long-time energy-conserving dynamics.

### 2.2 Velocity Verlet and symplectic leapfrog

- **Velocity Verlet** (`molecular_dynamics.rs`, `three_body.rs`, `phonon_lattice.rs`,
  `sine_gordon.rs`):
  - MD: `step_verlet` does `v += ½h·F`, `x += h·v` (minimum-image wrapped), recompute
    forces, `v += ½h·F`. Step `h = dt.max(0.0005)` with an accumulator `accum` and at
    most 12 substeps per frame. Lennard-Jones forces use a cutoff `rc` with shifted
    potential `u_cut` and virial `(2KE + W)/2L²` for pressure.
  - Three-body (`three_body.rs`): position–velocity equivalent of leapfrog
    (`x += vh + ½a h²`, recompute `a_new`, `v += ½(a + a_new)h`), 8 substeps with
    `h ≤ 0.002`, softened by `softening`.
  - `phonon_lattice.rs` and `sine_gordon.rs` use the same Verlet scheme for lattice
    and kink dynamics.
- **Kick–drift–kick leapfrog** (`nbody.rs`, `orbital3d.rs`, `orbital_resonance.rs`,
  `plasma_pic.rs`):
  - N-body: `v += ½h·a`, `x += h·v`, recompute accelerations, `v += ½h·a`. For
    `N ≤ 32` it uses direct `O(N²)` pair summation; for `N > 32` it builds a Barnes–Hut
    quadtree (`quadtree.accumulate_force`) with opening criterion `w² < θ² r²` and
    softening `ε²`.
  - Orbital resonance: the planet advances analytically on its circular orbit
    (`pangle += ωh`); massless asteroids use kick–drift–kick, 4 substeps, `h ≤ 0.015`;
    escaped bodies (`r > 12`) respawn.
  - `plasma_pic.rs` pushes particles with leapfrog using CIC deposition and a Poisson
    solve.
- **Conservation**: symplectic schemes preserve phase-space volume and bound energy
  error (oscillatory, no secular drift). Drawbacks: only 2nd-order global accuracy and
  small `h` required when forces vary fast (LJ close encounters, orbital perihelion).

## 3. Grid methods for continuous fields

### 3.1 FDTD Maxwell (Yee) with CFL and absorbing boundaries

- **1D** (`em_wave.rs`): Yee grid for `(E_y, B_z)`, updates `B` then `E` with Courant
  number `s = cfl ∈ [0.05, 0.95]` (default 0.5) and permittivity `eps[i]` for slabs.
  Boundaries are reflective Dirichlet or **1st-order Mur** absorbing with
  `mur = (s−1)/(s+1)`. A test checks finite energy at the stable CFL.
- **2D TMz** (`maxwell_2d.rs`): interleaved `(E_z, H_x, H_y)` updates. Time step is
  clamped by the 2D CFL `h ≤ 0.7/(√2·C)` with `C = 0.5`, and also by
  `min(dt·8, 0.99)`, with 4 iterations per frame. Absorbing boundary is a **sponge
  layer** of `SPONGE = 6` cells with damping `1 − 0.28·t²` where `t` falls linearly
  from 1 at the edge; `E_z` is clamped to `±20`.
- **Seismic** (`seismic.rs`): 2D P-SV staggered-grid velocity–stress FDTD with a free
  surface.
- **Strengths/limitations**: Yee FDTD approximately conserves EM energy without
  sources/damping and has 2nd-order numerical dispersion (phase error at short
  wavelengths), with a strict CFL limit; sponge/Mur layers are cheap but leave small
  reflections.

### 3.2 2D wave equation

- `wave.rs` uses the 5-point Laplacian and a damped leapfrog:
  `u^{n+1} = [2u^n − (1−γΔt)u^{n−1} + c²Δt²∇²u^n] / (1+γΔt)`.
- Substeps are chosen by **CFL**: `n_sub = ceil(c·Δt / 0.45)`, clamped to 1–64. The
  outer boundary is Dirichlet zero (absorbing) or Neumann mirror (reflective); a mask
  provides `WALL_SOLID` and `WALL_SPONGE` (multiplied by 0.94 per step).
- Harmonic sources (single, double, plane) are added directly to the next state.

### 3.3 Vorticity–streamfunction with SOR

- **Rayleigh–Bénard** (`rayleigh_benard.rs`): solves `∇²ψ = −ω` by **SOR** (10 sweeps,
  relaxation `1.7`), with `ψ = 0` on both plates and periodicity in `x`. Velocity is
  `u = ∂ψ/∂y`, `v = −∂ψ/∂x`. The ω and T equations use **1st-order upwind** advection,
  central differences for diffusion and buoyancy `∂T/∂x`, and explicit Euler. The
  Nusselt number is computed from the bottom heat gradient.
- **Rayleigh–Taylor** (`rayleigh_taylor.rs`): SOR with 12 sweeps (`1.75`, clamp
  `|ψ| ≤ 500`), free-slip side walls (`ω = 0`) and **Thom's formula** for no-slip
  top/bottom walls (`ω = −2ψ_1/Δx²`), buoyancy `g_eff·∂ρ/∂x`, clamped fields.
- **Step control**: RB uses `h_max = min(0.18·Δx²/ν, 0.02)`; RT uses
  `h_max = max(0.045/√(0.5+g_eff), 0.015)`, capped at 64/12 substeps. SOR is only
  iterated (10–12 sweeps), so `∇·u = 0` holds approximately each step; cost is `O(N²)`
  per sweep but it is simple and FFT-free.

### 3.4 Lattice Boltzmann (D2Q9 BGK)

- `fluid.rs` implements **D2Q9 LBM** with BGK collision
  `f_i ← f_i + ω(f_i^{eq} − f_i)` and
  `f_i^{eq} = w_i ρ (1 + 3 c_i·u + ½(3c_i·u)² − 1.5 u²)`; `ω` is a user parameter
  (0.6–1.9, default 1.72).
- Pull streaming with **bounce-back** on solids (rest state `W`), CIC dye advection,
  thermal buoyancy, and inflow/outflow. This is **not** a Chorin-style pressure
  projection; Aether has no separate incompressible projection step for this fluid.
- Alternative elliptic solvers appear in `mhd.rs` (spectral Poisson via FFT for `ψ` and
  `J`), `electrostatic.rs` (SOR Poisson/Laplace), and `rayleigh_benard/taylor` (SOR).
- **Strengths/limitations of LBM**: good local mass conservation and easy complex
  boundaries, but stability depends on `ω` (stiff as `ω → 2`, unstable at low Mach/low
  viscosity); viscosity and forcing are clamped manually (`u` clamped to ±0.3).

## 4. Particle methods: SPH and MD

- **SPH** (`sph.rs`): spatial hash grid finds pairs within radius `h`.
  - **Poly6** density kernel: `W = 4/(πh⁸)·(h² − r²)³`.
  - **Spiky** pressure gradient: `∇W = 30/(πh⁵)·(h − r)²/r · r̂`.
  - Simple linear Tait-like EOS: `p = max(0, k·250·(ρ − ρ₀))`, `ρ₀ = 0.6·ρ̄`.
  - Symmetric pairwise pressure forces, artificial viscosity `μ`, damping, velocity clamp
    `900`, and elastic walls.
  - Time integration is **semi-implicit explicit Euler** (`v += a·dt`, `x += v·dt`),
    not symplectic; stability requires `dt ∈ [1e-4, 0.02]`, depending directly on `h`
    and stiffness `k`.
- **Molecular Dynamics** (`molecular_dynamics.rs`): **Lennard-Jones 12–6** cutoff at
  `rc ≥ 1.2`, shifted energy `u_cut`, force clamp `FMAX`, softening `r² ≥ 0.36`,
  minimum-image periodic boundaries. Velocity Verlet + thermostat: **Langevin**
  (`c1 = exp(−2.5h)`, `c2 = √((1−c1²)T)`, Gaussian noise) or **Berendsen** (velocity
  scaling `λ = √(1 + (h/0.18)(T/T_inst − 1))`, clamped 0.7–1.3). Berendsen does not
  sample the canonical ensemble exactly; Langevin does. Temperature, virial pressure,
  and `g(r)` are measured directly.

## 5. Monte Carlo for the Ising model

- **2D Ising** (`ising.rs`, 96×96): four modes:
  - **Random-scan Metropolis**: `ΔE = 2s(J_avg·Σnbr + H)`, accept if `ΔE ≤ 0` or
    `rand < exp(−ΔE/T)`; `J_avg` supports bond disorder.
  - **Checkerboard**: even/odd sublattice updates without conflicts (same flip kernel).
  - **Kawasaki**: swap two random spins (conserves magnetization, models diffusion).
  - **Wolff**: cluster growth with `p_add = 1 − exp(−2J/T)`, DFS on the periodic
    lattice, flip whole cluster — mitigates critical slowing down.
- **3D Ising** (`ising_3d.rs`, `L = 10`): Metropolis with a precomputed
  **`exp_tab[spin][Σnbr]`** lookup (13 values) instead of per-attempt `exp`; 6 neighbors;
  the "quench" preset ramps temperature smoothly from 7.0 to 1.5 over 240 frames.
- Sweep counts use a floating accumulator and are clamped (24 for 2D, 10 for 3D).
  The Markov chain satisfies **detailed balance**; statistical error scales as
  `1/√N_sweep`, and autocorrelation time grows sharply near `T_c`.

## 6. Spectral and split-step methods

- **2D Schrödinger** (`quantum.rs`, 128² grid): **Strang split-step Fourier**:
  half potential phase `exp(−iVΔt/2ħ)` → FFT2D → kinetic phase
  `exp(−i ħ k² Δt/(2m))` → IFFT2D → half potential phase. Exactly unitary (norm
  `‖ψ‖²` conserved to round-off) with absorbing edges absent; local splitting error
  `O(Δt³)`. Kinetic energy is computed via Parseval's theorem.
- **2D Gross–Pitaevskii** (`gpe.rs`, 64² grid): same Strang split-step; kinetic step is
  the `k²` phase in Fourier space, potential–nonlinear step `V_trap + g|ψ|²` in real
  space with dissipation `exp(−diss·Δt)`.
- **Cahn–Hilliard** (`cahn_hilliard.rs`): **semi-implicit Fourier spectral** scheme:
  `ĉ^{n+1} = [ĉ^n − a·F̂(c^n)] / [1 + a(1 + κk²)]` with `a = Δt·M·k²` and `F = c³ − 2c`.
  The linear 4th-order operator is fully implicit, so it is stable at much larger `Δt`
  than explicit schemes; the nonlinearity is 1st-order explicit.
- **2D MHD** (`mhd.rs`): vorticity–flux `(ω, A)` form with spectral FFT Poisson solve;
  CFL time step `0.2·Δx/(v_max + v_A + 1)` combined with a diffusion limit.
- **Split-step Fourier + RK4** (`soliton.rs`), **split-step Fourier** (`bloch.rs`,
  `fourier_optics.rs`).
- **Strengths/limitations**: spectral accuracy (exponentially small dispersion error)
  and `O(N log N)` cost via FFT; requires periodic boundaries, 2D FFTs dominate cost on
  large grids, and explicit nonlinear steps still impose a `Δt` limit from field
  amplitude.

## 7. Phase-oscillator and biological solvers

### 7.1 Kuramoto

- `kuramoto.rs`: ring-neighbor network; `dθ_i/dt = ω_i + (K/deg_i)·Σ_j sin(θ_j − θ_i)`,
  integrated with **explicit Euler** at `h = dt.clamp(0.0005, 0.1)` and angles wrapped to
  `[0, 2π)`. Order parameter `R = |Σ e^{iθ_j}|/N` is computed each step. Explicit Euler
  is adequate because phases evolve slowly and `h` is small; global error is `O(h)`.
- `slime_mold.rs` (`step_stream`) also uses Kuramoto coupling on the streaming grid graph
  (`dφ = ω + 0.8·(1/deg)Σ sin(φ_v − φ_u)`).

### 7.2 PTS (Physarum Transport Network) and Tero–Nakagaki

- **PTS** (`slime_mold.rs::step_pts`, `physarum.rs`): hundreds/thousands of agents sense
  chemoattractant at three points (front, left, right) offset by `sensor_offset`, turn
  toward the strongest trail (`turn_angle`), move, and **deposit pheromone** on the
  `trail` grid. The trail field is diffused by `(4u + Σnbr)/8` (discrete Laplacian) and
  decayed by `keep = 1 − decay·scale`. The grid is periodic; the "memory" mode adds
  habituation and anticipation.
- **Tero–Nakagaki** (`slime_mold.rs::step_maze`): adaptive conductive network for maze
  solving:
  1. Solve the graph **pressure** by Gauss–Seidel (30 sweeps, relaxation `1.5`), with
     conductance `c_e = D_e / L_e` (Hagen–Poiseuille form), source at `src`, sink at
     `sink`.
  2. Flow `q_e = c_e (p_u − p_v)`.
  3. Update conductance by the birth–death ODE
     `dD_e/dt = rate·[(|q_e|/q_ref)^γ − μ·D_e]`, clamped to `[1e-4, 200]`.
  The network self-organizes into near-shortest pipes; stability relies on clamping and
  the step `rate = 0.08·scale`.

## 8. Discrete-time quantum walk

- `quantum_walk.rs`: two complex amplitudes `(L, R)` at `N = 256` sites.
  1. **Coin** (unitary): `L' = cosθ·L + sinθ·R`, `R' = sinθ·L − cosθ·R` (generalized
     Hadamard).
  2. **Conditional shift**: `L` left, `R` right, with zero (absorbing) boundaries.
  3. Optional **dephasing**: random per-site phase `U(±decoherence·2.5π)` to move from
     ballistic (`σ ∝ t`) to diffusive (`σ ∝ √t`) spreading.
- There is no physical time step; each `step` runs 1–8 discrete steps
  (`round(dt·60·time_scale)`). Norm is conserved exactly without dephasing/boundaries;
  dephasing is a stochastic unitary kick per site, so total norm is preserved step-wise.

## 9. Stability and conservation summary

| Method family | Representative sims | Stability / step constraint | Conservation |
|---|---|---|---|
| RK4 | lorenz, double_pendulum, pendulum, chua | `h ≤ 0.002`; small `dt` for chaos | 4th order, non-symplectic |
| Velocity Verlet / leapfrog | nbody, three_body, molecular_dynamics, orbital_resonance, sine_gordon | `h ≤ 0.002–0.015`, 8–12 substeps | Symplectic; bounded energy oscillation |
| FDTD Yee | em_wave, maxwell_2d, seismic | CFL `s ≤ 0.95`, `h ≤ 0.7/(√2 C)` | Approximate EM energy |
| 2D wave | wave | CFL 0.45, 1–64 substeps | Damped leapfrog |
| Vorticity–ψ SOR | rayleigh_benard, rayleigh_taylor | `h ~ Δx²/ν`, 10–12 SOR sweeps | Approximate `∇·u`; field clamps |
| LBM D2Q9 | fluid | `ω < 2`, `|u| ≤ 0.3` | Good local mass conservation |
| SPH | sph | `dt ∈ [1e-4, 0.02]`, depends on `k, h` | Non-symplectic; velocity clamp |
| MD LJ | molecular_dynamics | `h ≥ 0.0005`, ≤12 substeps | Verlet + thermostat |
| Metropolis MC | ising, ising_3d | sweeps clamped 10–24/frame | Detailed balance (statistical) |
| Split-step Fourier | quantum, gpe, cahn_hilliard, mhd, soliton | nonlinear `Δt`; CH linear part unconditionally stable | Unitary (Schrödinger/GPE) |
| Kuramoto | kuramoto, slime_mold stream | `h ∈ [0.0005, 0.1]` | Phase wrapping |
| PTS / Tero–Nakagaki | slime_mold, physarum | 20–30 Gauss–Seidel sweeps, clamp `D` | Explicit clamps |
| Quantum walk | quantum_walk | 1–8 steps/frame | Unitary (without dephasing) |

## 10. Design observations

- Aether prioritizes **interactive 60 FPS** over strict convergence: most sims clamp
  substeps, clamp fields/velocities, and use `f32` for grids.
- Notable strengths: unitary split-step Fourier for quantum/GPE, symplectic
  Verlet/leapfrog for gravity and MD, precomputed `exp` tables for 3D Ising, Wolff
  clusters near criticality, and Tero–Nakagaki for network optimization.
- Notable limitations: SOR does not fully converge each step (approximate Poisson
  solutions), SPH uses explicit Euler and a simple linear EOS, LBM uses BGK with manual
  velocity clamping, RK4 is not energy-conserving over long horizons, and there is no
  Chorin-style pressure projection solver for incompressible fluids.
