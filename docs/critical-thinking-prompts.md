# Critical-Thinking Prompts for Computational Modeling in Aether

Fifteen discussion prompts grounded in specific Aether simulations and presets. Each prompt pairs a concrete run configuration with questions about hidden assumptions, visual artifacts, numerical sensitivity, empirical validation, and the distinction between chaos, randomness, and emergence.

---

## 1. N-Body Gravity (`nbody`, `figure_eight` / `galaxy_collision`) — Softening and Tree Approximations
- **Run:** Figure-8 Three-Body (`eps = 0.1`, `dt = 0.004`, `count = 3`) vs Galaxy Collision (`eps = 0.25`, `theta = 0.55`, `count = 260`).
- **Probe:** Softening `eps` replaces the singular `1/r` potential with a bounded one; for `N > 32`, Barnes-Hut aggregates distant bodies with `w^2 < theta^2 r^2`. What close-encounter physics does `eps` hide, and how does increasing `theta` from `0.1` to `1.0` trade physical force accuracy for speed?
- **Validate:** Compare total energy drift on `figure_eight` against an analytic Kepler/periodic baseline—when does apparent orbital stability reflect the integrator rather than the true equations?

## 2. Lattice Boltzmann Fluid (`fluid`, `karman` / `plume`) — Mesoscopic Assumptions and Viewport Artifacts
- **Run:** Karman Vortex Street (`omega = 1.72`, `ux = 0.10`, `view = curl`) vs Thermal Plume (`buoyancy = 0.02`, `omega = 1.80`).
- **Probe:** The D2Q9 BGK solver clamps velocity to `[-0.3, 0.3]`, copies the last-2 columns as an outflow, and estimates `Re = 0.1 * ny / nu`. Which flow features are consequences of Navier–Stokes physics and which come from viewport-sized grids and artificial boundary conditions?
- **Validate:** Sweep `omega` from `1.9` down to `0.6` to locate the shedding threshold. How would you map `Re` and shedding frequency to a real cylinder experiment without a physical unit system?

## 3. Wave Interference (`wave`, `double_slit` / `standing_modes`) — When Field Plots Mislead
- **Run:** Double Slit (`c = 150`, `f = 1.4`, `absorbing`) vs Standing Modes (`gamma = 0.02`, `reflective`, `source_mode = none`).
- **Probe:** `Wave Energy` reports `0.5 * mean(u^2)` (potential proxy only, no kinetic term), and the absorbing boundary applies `u *= 0.94` per substep. How can a smooth colormap of displacement or vorticity look physically exact while hiding missing energy components or sponge reflections?
- **Compare:** Contrast this scalar wave `double_slit` with the Schrödinger `double_slit` (`quantum`, `V0 = 8`). Why do identical fringe geometries appear even though one field is classical and deterministic and the other encodes complex probability amplitude?

## 4. Double Pendulum Chaos (`pendulum`, `classic` / `swarm`) — Chaos vs Numerical Divergence
- **Run:** Classic Chaotic (1 ghost, perturbation `1e-4`) vs Swarm of 5 (4 ghosts, `1e-3`), both RK4 with `h <= 0.004 s`.
- **Probe:** The reported Lyapunov estimate `ln((d_max + 1e-12)/(d_0 + 1e-12)) / t` is never renormalized periodically and saturates once divergence reaches `O(l)`. How can you tell whether two ghost trails split because the system is chaotic or because RK4 truncation error is growing?
- **Validate:** Halve `h` and re-run `classic`: if the macroscopic divergence time shifts, was the experiment measuring dynamics or discretization error?

## 5. Strange Attractors (`lorenz`, `lorenz_classic` / `rossler_spiral`) — Projection and "Solidity"
- **Run:** Lorenz Butterfly (`sigma = 10, rho = 28, beta = 8/3`, `dt = 0.004`) vs Rössler Spiral (`a = 0.2, c = 5.7, b = 0.2`, `dt = 0.008`).
- **Probe:** The trajectory is a 3D orbit rendered through a rotatable 2D perspective projection with a finite `trail_length` and warmup. When auto-rotation makes the attractor look like a solid woven sheet, what false intersections or apparent density can projection and trail persistence create?
- **Analyze:** Lorenz reports negative phase-space divergence (`div(F) < 0`), meaning volumes contract while trajectories never repeat. Why is "bounded, non-periodic, positive Lyapunov `lambda`" a more precise definition of chaos than visual complexity?

## 6. Reaction-Diffusion (`reaction`, `coral` / `spots` / `maze`) — Parameter Fine-Tuning and Seeds
- **Run:** Spots (`F = 0.03, k = 0.062`) vs Maze (`F = 0.029, k = 0.057`) on the `180`-cell periodic Gray–Scott grid with 7 seeded circular patches.
- **Probe:** A `0.001` shift in `Feed F` or a `0.005` shift in `Kill k` switches islands into labyrinths, and values are clamped to `[0, 1.2]` under explicit Euler. How much of the resulting morphology is robust physics versus seed placement, grid resolution, or Euler discretization?
- **Validate:** Repeat with multiple seeds and altered `diffusion_u`/`diffusion_v`. What biological mechanisms (cell motility, nutrient depletion, non-toroidal geometry) does Gray–Scott omit when compared with real morphogenesis?

## 7. Charged Particle Plasma (`plasma`, `exb` / `coulomb`) — Pusher Accuracy and Boundary Policy
- **Run:** ExB Drift (`B = 1.0, E = 0.6, q/m = 1.0`, periodic wrap) vs Coulomb Orbit (`B = 0, E = 1.0, q/m = -1.0`, respawn at `r^2 > 2500`).
- **Probe:** Boris integration preserves kinetic energy in static `B` when `|q/m| B dt < 2`, and `exb` wraps particles while other modes randomly respawn escaping particles. How does coarse `dt` distort gyro-radius or phase, and how does the respawn rule bias observed scattering statistics?
- **Validate:** Sweep `dt` from `0.002` to `0.04` at `B = 3.0`: does measured `Cyclotron r_c = v_avg / (|q/m| |B|)` remain accurate, or do boundary wraps mask drift error?

## 8. Fractal Explorer (`fractal`, `seahorse_valley` / `newton`) — Iteration Caps and Coloring Bias
- **Run:** Seahorse Valley (`(-0.745, 0.11)`, `zoom = 25.0`, `max_iter = 280`) vs Newton (`max_iter = 64`).
- **Probe:** `Interior %` counts pixels that simply fail to escape before `max_iter`, and smooth escape-time `sin(0.12 mu)` maps iteration count through a colormap. Raising `max_iter` from `160` to `400` shrinks `Interior %`—how can finite computational budgets create false boundaries or false texture bands?
- **Analyze:** When does a smooth colormap highlight genuine self-similarity versus an artifact of the color transfer function?

## 9. Quantum Wave Packet (`quantum`, `double_slit` / `barrier`) — Periodic Box and Split-Step Error
- **Run:** Double Slit (`V0 = 8`, `kx = 5.0`, `dt = 0.015`) vs Barrier Tunneling (`V0 = 3`, `kx = 3.2`, `dt = 0.015`) on a periodic `[-4, 4]^2` `128x128` FFT grid.
- **Probe:** The domain is periodic so fast packets wrap instead of exiting, Strang splitting carries `O(dt^2)` error (energy drifts ~1% at `dt = 0.02`), and pointer injection adds amplitude without renormalizing `Norm <psi|psi>` above `1.0`. How can wraparound or non-unit norm contaminate an interference or tunneling measurement?
- **Validate:** Vary `dt` and `hbar` in `barrier` when `<H> < V0`: how would you separate genuine evanescent tunneling from splitting error or periodic re-entry?

## 10. Ising Model (`ising`, `critical` / `nucleation`) — Randomness, Finite Size, and Update Order
- **Run:** Critical (`T = 2.269`, `H = 0`, checkerboard, 4 sweeps/frame) vs Nucleation (`T = 2.0`, `H = 0.35`, random order, 8 sweeps/frame) on a `96x96` lattice.
- **Probe:** `T_c ≈ 2.269` is exact only in the thermodynamic limit, and critical slowing down stretches autocorrelation times while `sweep_speed` controls sampling rate. How can a short run or single frame look like random fluctuation when it is finite-size rounding of a sharp phase transition?
- **Distinguish:** Metropolis flips are stochastic, yet ensembles obey deterministic detailed balance. How does randomness here differ from deterministic chaos in `pendulum`?

## 11. Abelian Sandpile (`sandpile`, `random_rain` / `central_point`) — Criticality and Hidden Dissipation
- **Run:** Random Rain (`source = random`, `threshold = 4`, open boundaries) vs `threshold = 6` with `Central Point`.
- **Probe:** Queue relaxation is fully abelian, so toppling order cannot alter the final stable state; yet open boundaries leak `grains_added = sum(grid) + lost_grains`, and `threshold > 4` silently loses `th - 4` extra grains per topple. How does that artificial dissipation alter steady-state height and avalanche distributions?
- **Probe:** Is self-organized criticality here an emergent property of the bulk rule, or an artifact of the open sink and driving rate `add_rate`?

## 12. Mass-Spring Cloth (`cloth`, `hanging_curtain` / `stiff_sheet`) — Solver Stiffness vs Material Properties
- **Run:** Hanging Curtain (`16x14`, `stiffness = 0.60`, 5 iterations) vs Stiff Sheet (`18x14`, `stiffness = 0.95`, `tear = 2.2`, 10 iterations).
- **Probe:** Position-based Verlet with Gauss–Seidel projection (`iterations = 1..12`) approximates inextensible springs iteratively, and damping multiplies velocity each substep. When `iterations = 1` vs `12` changes sag and bounce, is the change a physical stiffness effect or an unconverged constraint solver?
- **Validate:** Vary `cols x rows` at fixed parameters: how does mesh spacing change apparent bending stiffness and which spring family tears first?

## 13. Boids Flocking (`boids`, `murmuration` / `split`) — Emergence vs Clamping and Metrics
- **Run:** Murmuration (`300` boids, `sep = 1.4, ali = 1.5, coh = 1.0`, `wrap = true`) vs Split Flock (`coh = 0.25`, two opposing groups).
- **Probe:** Explicit Euler clamps speed to `[0.35 v_max, v_max]` and acceleration to `|a| <= 4 v_max`, and polarization `phi` reduces a complex spatial pattern to one number. Can high `Order phi` be achieved without genuine information transfer between boids, or be suppressed by toroidal wrap?
- **Distinguish:** Boids are deterministic (apart from initial RNG), yet produce macroscopic order unseen in any single boid. How does emergence differ from randomness and deterministic chaos?

## 14. Slime Mold (`slime_mold`, `maze` / `streaming` / `memory`) — Phenomenology vs Predictive Validation
- **Run:** Maze (`48x32` braided grid, 30 SOR sweeps, `L_e ∈ [1, 1.15)`), Streaming (`16x12`, 60-step oscillator), and Memory (`anticipation` flag).
- **Probe:** In `maze`, flux is normalized by `q_ref` and `Path Length` is a BFS hop count rather than physical millimetres; in `streaming`, `cos(phi)` sources conflict with `sin(dphi)` Kuramoto coupling; in `memory`, `anticipation` is a hard-coded window flag rather than measured heading bias. When does a model cross from illustrative phenomenology to a predictive scientific claim?
- **Validate:** How would you test `maze` against Nakagaki (2000) and Tero (2010) using measurable units (cell ↔ mm, step ↔ s) rather than qualitative visual resemblance?

## 15. Rayleigh–Taylor Instability (`rayleigh_taylor`, `single_mode` / `turbulent`) — Mixing Metrics and Numerical Diffusion
- **Run:** Single-Mode Mushroom (`perturbation = 0.05`, `atwood = 0.6`, `viscosity = 0.02`) vs Turbulent Mixing (high perturbation, low viscosity/diffusion) on `96x64`.
- **Probe:** Explicit Euler clamps vorticity to `[-80, 80]`, and `Mixing Fraction` counts cells with `0.2 < rho < 0.8`. How much of the reported mixing growth comes from physical advection and diffusion versus numerical diffusion and clipping?
- **Synthesize:** Compare a single run across `seed` changes in `turbulent` with two nearly identical initial states in `pendulum` (`1e-4` offset) and two `ising` Monte Carlo runs at `critical`: when do deterministic chaos, stochastic randomness, and collective emergence produce observations that look indistinguishable in a plot?
