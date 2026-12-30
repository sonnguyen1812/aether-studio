# Two Sample Exams — Computational Physics with Aether

Reference exams for instructors and students. Each exam has **4 conceptual questions**, **4 applied Aether tasks** (with exact simulation IDs, presets, controls and metrics) and **2 advanced/open questions**, followed by a full answer key. Suggested duration: 90–120 minutes. All preset names and metrics match the actual Aether simulations.

---

## EXAM A — Mechanics, Chaos, Fluids and Statistical Physics

### Part I. Conceptual Questions (4 questions, 20 points)

**Q1 (5 pts).** Contrast symplectic integrators (leapfrog / Velocity Verlet) with classical RK4 regarding long-term energy conservation. Why does `Energy Drift` stay bounded in `nbody` (`figure_eight`) and `fpu_chain` (`recurrence`) when `dt` is small?

**Q2 (5 pts).** Define the largest Lyapunov exponent $\lambda$ and its sign meaning. How is `Lyapunov λ` computed in `lorenz` (variational equation + tangent renormalization)?

**Q3 (5 pts).** Explain why the Nusselt number $Nu \approx 1$ in conduction and $Nu > 1$ once convection sets in. Relate this to the classical Rayleigh threshold $Ra_c \approx 1708$.

**Q4 (5 pts).** Describe the 2D Ising phase transition: ordered phase ($T < T_c$) versus disordered phase ($T > T_c$), the order parameter $|m|$, and the exact $T_c = 2J/\ln(1+\sqrt{2}) \approx 2.269$.

### Part II. Applied Aether Tasks (4 questions, 50 points)

**Q5 (12 pts) — Double Pendulum Chaos (`pendulum`).**
1. Open `pendulum`, select preset `sensitivity` (4 ghost pendulums, $10^{-4}$ perturbation).
2. Observe `Max Divergence` and `Lyapunov λ` over time.
3. Set `sensitivity_ghosts = 0`, `damping = 1.0` and rerun.
- **Tasks:** Record when the two trails visibly separate; explain the negative `Energy Drift` with damping and the `—` reading for `Max Divergence` with no ghosts.

**Q6 (12 pts) — Fluid Flow and Convection (`fluid`, `rayleigh_benard`).**
1. In `fluid`, choose preset `karman` (view `curl`, `omega = 1.72`), then lower `omega` toward `0.6`; record `Reynolds Re`, `Viscosity ν` and where vortex shedding stops.
2. In `rayleigh_benard`, run `conduction` ($Ra_{eff}=500$) and `rolls` ($Ra=8000$); compare `Nusselt Number`, `Kinetic Energy` and `Max Speed`.
- **Tasks:** Link $\nu = (1/\omega - 1/2)/3$ to Reynolds number and explain how `buoyancy`/`viscosity` set $Ra_{eff}$.

**Q7 (13 pts) — Statistical Physics and Self-Organized Criticality (`ising`, `sandpile`).**
1. In `ising`, run `ferromagnetic` ($T=1.2$), then raise `temperature` via mouse wheel through `2.269` to `4.5`; record `|Magnetization|`, `Energy / spin`, `Domain walls`.
2. In `sandpile`, run `random_rain` and observe `Last Avalanche` and `Mean Avalanche`; switch `Pattern Mode` to `topples` on `central_point`.
- **Tasks:** Sketch $|m|(T)$ and explain why power-law avalanche statistics (SOC) differ from the equilibrium Ising transition.

**Q8 (13 pts) — FPU Nonlinear Chain (`fpu_chain`).**
1. Select preset `recurrence` ($\alpha=0.25, \beta=0.15$), track `Recurrence` versus `Steps`, and estimate the dip-and-revival cycle.
2. Set `alpha = 0.0`, `beta = 0.0` and compare with `alpha_chain`/`beta_chain`.
- **Tasks:** Explain Fermi recurrence and the symmetry difference between quadratic ($\alpha$, asymmetric compression/extension) and quartic ($\beta$, symmetric $q \mapsto -q$) springs.

### Part III. Advanced / Open Questions (2 questions, 30 points)

**Q9 (15 pts).** In `fluid` (`plume`), design an experiment sweeping `buoyancy` from `0.005` to `0.04` and `omega` from `1.80` down to `1.20`. Predict and explain the laminar-to-mushrooming/turbulent transition; state which metrics (`Reynolds Re`, `Max Speed`, `Total Dye`) to monitor.

**Q10 (15 pts).** Discuss model limitations of `ising` ($96\times 96$ Metropolis) and `sandpile` (open boundaries, toppling rule $z \ge th$). Why does finite size round the Ising transition, and why must sandpile conservation read `grains_added = sum(grid) + lost_grains`?

---

## ANSWER KEY — EXAM A

**Q1.** Leapfrog/Velocity Verlet is symplectic, so energy oscillates with small amplitude around $E_0$ with no secular drift; RK4 is locally $O(dt^4)$ accurate but not symplectic, so energy can drift. In `nbody` `figure_eight` (`dt = 0.004`, `softening = 0.1`), drift stays below ~2%; in `fpu_chain` `recurrence`, Velocity Verlet ($h \le 0.015$, `damping = 0`) keeps drift tiny.

**Q2.** $\lambda = \lim_{t\to\infty} \frac{1}{t}\ln(\|\delta x(t)\|/\|\delta x(0)\|)$; $\lambda > 0$ indicates chaos. `lorenz` integrates the state $p$ and tangent vector $v$ via the Jacobian $J(p)v$ with RK4, renormalizes $v$ each step and accumulates $\ln|v|$ (Benettin method).

**Q3.** $Nu$ is the ratio of actual heat flux to pure conduction: conduction gives $Nu \approx 1$. For $Ra > Ra_c \approx 1708$, buoyancy overcomes dissipation and convection rolls form, enhancing heat transport ($Nu > 1$, `Max Speed` and `Kinetic Energy` rise from near zero). `conduction` ($Ra_{eff}=500$) stays conductive; `rolls` ($Ra=8000$) shows steady rolls.

**Q4.** Below $T_c$ ferromagnetic coupling dominates, spins align, $|m| \approx 1$, low energy/spin, few domain walls. Above $T_c$ thermal disorder gives $|m| \approx 0$, high energy/spin, many domain walls. At $T_c \approx 2.269$ fluctuations are large; finite $96\times 96$ size rounds the transition.

**Q5.** With $10^{-4}$ offset, trails match for a few seconds then visibly diverge around $t \approx 5\text{–}10\text{ s}$; `Lyapunov λ` is positive. With `damping = 1.0`, friction lowers `Total Energy`, so `Energy Drift` is negative. With `sensitivity_ghosts = 0`, no ghost exists, so `Max Divergence` reads `—`.

**Q6.** In D2Q9 LBM, $\nu = (1/\omega - 1/2)/3$; lowering `omega` raises $\nu$ and lowers `Reynolds Re = 0.1 ny / nu`, eventually damping shedding to steady flow. In `rayleigh_benard`, $Ra_{eff} = \max(Ra \cdot buoyancy, 100)$ controls $\nu, \kappa$: `conduction` has $Nu \approx 1$ and near-zero speed; `rolls` has $Nu > 1$ and rising `Max Speed`/`Kinetic Energy`.

**Q7.** `|Magnetization|` drops from $\approx 1$ ($T=1.2$) through large critical fluctuations ($T=2.269$) to $\approx 0$ ($T=4.5$); `Energy / spin` increases (less negative) and `Domain walls` grows toward ~50%. Sandpile reaches criticality without tuning temperature: most grains trigger tiny avalanches, rare ones span the system (power-law), unlike an equilibrium transition at a fixed $T_c$.

**Q8.** `Recurrence` is the cosine $\langle q, q_0\rangle/(\|q\|\|q_0\|)$: it starts at 1, falls near 0 as energy spreads over modes, then returns near 1 (Fermi recurrence). With $\alpha=\beta=0$ the chain is linear and `Recurrence` oscillates near 1. $\alpha>0$ generates even harmonics and asymmetry; $\beta>0$ preserves $q \mapsto -q$, creates odd harmonics and localized solitons at large amplitude.

**Q9.** Raising `buoyancy` strengthens buoyancy, accelerating the plume (`Max Speed` up); lowering `omega` reduces viscosity (higher Re), making the plume head roll into a mushroom and break up turbulently. `Total Dye` grows continuously from the emitter; `Reynolds Re` rises as $\nu$ falls. At `buoyancy = 0.005` the plume is thin and steady; at `0.04` with low `omega` it is strongly unstable.

**Q10.** Finite $96\times 96$ lattice caps the correlation length $\xi$, rounding $|m|(T)$ and susceptibility peaks near $T_c$. In open-boundary `sandpile`, grains topple to 4 neighbors but boundary grains can leave the grid, and for `threshold > 4` extra `th - 4` grains are lost per topple; hence `grains_added = sum(grid) + lost_grains` (not `sum + 4*topples`, which assumes a closed infinite grid).

---

## EXAM B — Quantum, Biology, Astronomy and Quantum Walks

### Part I. Conceptual Questions (4 questions, 20 points)

**Q1 (5 pts).** Describe the split-step Fourier method used in `quantum` and `gpe`. Why does it preserve $\|\psi\|^2 = 1$ without dissipation?

**Q2 (5 pts).** Compare propagation in the discrete quantum walk (`quantum_walk`) and a classical random walk: $\sigma(t) \propto t$ (ballistic) versus $\sigma(t) \propto \sqrt{t}$ (diffusive). Explain the role of the coin $C(\theta)$ and decoherence.

**Q3 (5 pts).** Explain Physarum network formation (`physarum`): positive feedback among motion, pheromone deposit, three-point sensing (`sensor_offset`, `sensor_angle_deg`) and diffusion–decay (`diffusion_rate`, `decay_rate`).

**Q4 (5 pts).** Contrast the thin-lens Schwarzschild approximation in `blackhole` (`b_crit = (3√3/2)Rs`, `α = 4Rs/b`, `r_ein = 2√Rs`) with Newtonian N-body gravity (`nbody`, `orbital3d`). Why does shadow radius scale linearly with mass while Einstein radius scales as $\sqrt{R_s}$?

### Part II. Applied Aether Tasks (4 questions, 50 points)

**Q5 (12 pts) — Quantum Wave Packets (`quantum`, `gpe`).**
1. In `quantum`, run `free_packet` (`hbar = 0.5`, `mass = 1.0`, `kx = 3.0`); track `Centroid` and `Width σ` and verify group speed $v_x = \hbar k_x / m = 1.5$.
2. Switch to `barrier` ($V_0 = 3$) and raise `barrier_height` to `8`; observe `Energy ⟨H⟩`, transmitted and reflected amplitude.
3. In `gpe`, run `vortex_lattice` (`g = 80`, `vortex_count = 4`), toggle `density`/`phase`, then raise `nonlinearity` to `160`.
- **Tasks:** Explain dispersion of `Width σ`, tunneling when $\langle H\rangle < V_0$, and the $2\pi$ phase winding of vortex cores.

**Q6 (12 pts) — Quantum Walk and Oscillations (`quantum_walk`, `fpu_chain`).**
1. In `quantum_walk`, run `hadamard_ballistic` and record `Spread (σ)` at `Steps ≈ 10, 20, 40`; repeat with `decoherent` (`decoherence = 0.12`).
2. Try `localized` (`coin_angle = 0.001`) and `grover_coin` (`coin_angle ≈ 1.539`); observe `Mean Position`, `Peak Probability`, `Inverse IPR`.
- **Tasks:** Show $\sigma \propto t$ for `decoherence = 0` versus $\sqrt{t}$ under strong decoherence; explain why `localized` keeps the particle nearly pinned.

**Q7 (13 pts) — Physarum Slime Mold (`physarum`).**
1. Run `network`, sweep `diffusion_rate = 0.0`, `0.5`, `1.0` and `decay_rate = 0.01` versus `0.15`; record `Total Trail Mass` and `Heading Entropy`.
2. Run `aggregation` and `swirl`; compare `Heading Entropy` over time.
3. Run `maze` (`sensor_offset = 14`) and right-drag across a forming trail.
- **Tasks:** Explain when the network stays sharp or blurs/breaks, why `maze` needs a larger `sensor_offset` than `aggregation`, and how the colony regrows a detour.

**Q8 (13 pts) — Astronomy and Gravity (`nbody`, `orbital3d`, `blackhole`).**
1. In `nbody`, run `figure_eight` with `dt = 0.004`, `softening = 0.1`, then `dt = 0.02`, `softening = 0.01`; record `Energy Drift`.
2. In `orbital3d`, run `solar_system_3d` at `dt = 0.0005`, then `dt = 0.02`, `time_scale = 4.0`; compare `Energy Drift %`.
3. In `blackhole`, run `einstein_ring` (`mass = 1.6`) then `mass = 2.2`; observe `Lensing Deflection` and `Shadow Radius`.
- **Tasks:** Relate integration error to energy drift; explain $b_{crit} = (3\sqrt{3}/2)R_s$ and `Lensing Deflection` $\approx 32.1^\circ \times mass$.

### Part III. Advanced / Open Questions (2 questions, 30 points)

**Q9 (15 pts).** In `quantum_walk`, design a sweep of `decoherence` from `0.0` to `0.3` (`0.02, 0.06, 0.12, 0.25`) at `coin_angle = 0.785`. Predict and explain changes in `Spread (σ)`, `Peak Probability`, `Inverse IPR` and `Entropy`; estimate the threshold where interference fringes vanish.

**Q10 (15 pts).** Compare `gpe` ($64\times 64$ grid, global `dissipation` multiplying by $e^{-\gamma dt}$) with `quantum` ($128\times 128$ split-step FFT, periodic box). Analyze limitations (coarse grid, periodic boundaries, artificial damping, manual vortex imprinting $\tanh(r/\xi)e^{ic\theta}$) and propose one concrete improvement.

---

## ANSWER KEY — EXAM B

**Q1.** Strang splitting separates half a kinetic step (diagonal in Fourier space), a full potential step, and half a kinetic step. In Fourier space the kinetic step multiplies by $\exp(-i\hbar k^2 dt/(2m))$ (unitary); the potential step multiplies by $\exp(-iVdt/\hbar)$ (unitary). Products of unitary operators preserve $\|\psi\|^2$ to round-off (`< 1e-4`) when `dissipation = 0`; in `gpe`, `dissipation > 0` adds $e^{-\gamma dt}$ so norm decays.

**Q2.** A classical random walk has uncorrelated steps, so variance grows linearly: $\sigma \propto \sqrt{t}$. In a quantum walk, path amplitudes interfere through the unitary coin $C(\theta)$ and shift $S$, producing two ballistic fronts with $\sigma \propto t$. Decoherence adds random phases per step, destroying interference and restoring diffusive $\sigma \propto \sqrt{t}$ behavior.

**Q3.** Each agent samples $\Phi$ at three points (front, left, right) at `sensor_offset`; if one side is stronger it turns by `turn_angle_deg`, else turns randomly slightly. It moves `move_speed` cells and adds `deposit_amount`. The field diffuses via a 3×3 binomial kernel (`diffusion_rate`) and decays (`decay_rate`). Positive feedback reinforces trails into networks; excessive diffusion blurs them and strong decay prevents reinforcement.

**Q4.** `blackhole` uses a per-pixel thin-lens Schwarzschild approximation (no geodesic integration), while `nbody`/`orbital3d` integrate softened Newtonian forces with leapfrog. With `rs = 0.14·mass`, `b_crit = (3√3/2)Rs ≈ 2.598 Rs` so `Shadow Radius` scales linearly with `mass`; `r_ein = 2√Rs` (from $\theta_E = \sqrt{4R_s/D}$, $D=1$) scales as $\sqrt{mass}$. `Lensing Deflection` is $4rs$ radians $\approx 32.1^\circ \times mass$.

**Q5.** In `free_packet`, the centroid moves at $v_x = \hbar k_x/m = 0.5\times 3.0/1.0 = 1.5$; the Gaussian spreads as $\sigma(t) = \sigma_0\sqrt{1+(\hbar t/(2m\sigma_0^2))^2}$, so `Width σ` grows. In `barrier`, even when $\langle H\rangle < V_0$ a transmitted packet appears via tunneling (exponentially decaying evanescent tail), while part reflects; raising $V_0$ reduces transmission. In `gpe`, vortex cores are dark holes in `density` with $2\pi$ phase winding in `phase`; larger `g` widens the cores.

**Q6.** For `hadamard_ballistic`, $\sigma$ grows nearly linearly with `Steps` (ballistic). For `decoherent`, random phases destroy interference and $\sigma$ grows slowly like $\sqrt{t}$ with a near-Gaussian profile. At `localized` ($\theta = 0.001$), $C(\theta)\approx \sigma_z$ pins the particle, giving tiny $\sigma$, high `Peak Probability` and `Inverse IPR ≈ 1`. At `grover_coin` ($\theta \approx \pi/2$), `Mean Position` shifts to one side and `Spread (σ)` grows fast but asymmetrically.

**Q7.** At `diffusion_rate = 0.0`, trails stay isolated; at `1.0` they blur heavily and lose sharpness; at `decay_rate = 0.15` trails vanish before reinforcement, lowering `Total Trail Mass` and breaking the network. `aggregation` collapses inward, lowering `Heading Entropy` quickly; `swirl` forms an ordered ring with moderate entropy drop. `maze` needs `sensor_offset = 14` to sense distant food across the grid; after right-drag cutting, surrounding trails remain so agents can regrow a detour.

**Q8.** In `figure_eight`, `dt = 0.004`, `softening = 0.1` keeps `Energy Drift` small (< ~2%) and the choreography intact; `dt = 0.02` or `softening = 0.01` breaks the orbit and raises drift. In `orbital3d`, `dt = 0.0005` gives near-zero `Energy Drift %`; `dt = 0.02`, `time_scale = 4.0` increases the effective step, causing large drift and distorted/ejected orbits. In `blackhole`, `Lensing Deflection` scales linearly with `mass` (~32.1° × mass) and `Shadow Radius = b_crit · camera_zoom · (rh/2)` grows with `mass`; the Einstein ring lies outside the shadow edge because $b_{crit} \propto R_s$ while $r_{ein} \propto \sqrt{R_s}$.

**Q9.** As `decoherence` rises from 0 to 0.3: `Spread (σ)` shifts from $\propto t$ to $\propto \sqrt{t}$; `Peak Probability` drops (distribution broadens); `Inverse IPR` increases (more effective sites); `Entropy` rises quickly then saturates. Fringes begin to wash out around `0.06–0.12` and essentially disappear by `0.12–0.25` (depending on `Steps`).

**Q10.** `gpe` uses a coarse $64\times 64$ grid on a periodic $16\times 16$ box ($dx = 0.25$), finite differences plus split-step FFT; `dissipation` is a global $e^{-\gamma dt}$ amplitude factor reducing norm rather than modeling finite temperature; imprinting $\tanh(r/\xi)e^{ic\theta}$ is not an equilibrium GPE solution, radiating initial waves; `vortex_count` is unused in `quantum_turbulence` (fixed 6 random pairs). `quantum` uses a $128\times 128$ grid on $[-4,4]^2$ with a periodic box, so fast packets wrap around instead of being absorbed; pointer injection increases `Norm`. Suggested improvement: replace global dissipation with a boundary sponge layer or energy-projection/imaginary-time relaxation, and add absorbing boundary layers in `quantum` to avoid periodic wrap-around.
