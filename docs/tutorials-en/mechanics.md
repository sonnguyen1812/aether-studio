# Mechanics & Structures — Practical Tutorial

A hands-on tour of 17 Aether simulations spanning oscillations and chaos, deformable structures, collisions, orbits, vortices, networks, excitable media, and emergent flow. Every experiment runs live in the Rust + WebAssembly studio.

## 1. Introduction & Learning Goals

This chapter groups the studio's **Mechanics**, **Chaos**, **Complex Systems**, **Fluid**, **Neuroscience**, **Statistical**, **Gravity**, and **Patterns** simulations into one practical progression:

- **Oscillations & chaos:** `double_pendulum`, `pendulum`, `coupled_pendulums`, `magnetic_pendulum`.
- **Structures & collisions:** `elastic_beam`, `cloth`, `rigid_body`, `billiards`.
- **Orbits & vortices:** `three_body`, `vortex`.
- **Networks & biology:** `hopfield`, `izhikevich_network`, `fitzhugh_nagumo`, `lotka_volterra`, `lenia`.
- **Statistics & flow:** `galton`, `traffic`.

By the end you will be able to:
1. Explain the mechanism behind each phenomenon using the on-screen model and metrics.
2. Pick presets and parameter sweeps that expose sensitivity to initial conditions, resonance, buckling, tearing, synchronization, and traffic breakdown.
3. Tell conservative systems (energy conserved, `damping = 0`) apart from dissipative and chaotic ones.
4. Form a quantitative hypothesis and test it with live metrics, the telemetry plot, and CSV export.

---

## 2. Setup & English/Vietnamese UI (Phenomenon & Explanation Panel)

1. Open Aether in a modern browser (`http://127.0.0.1:4173/` for the local studio) and choose a simulation from the left rail by category.
2. Toggle the interface language between **English** and **Tiếng Việt** with the top-bar language button or the **L** key. The right-rail **Phenomenon & Explanation** panel (**Hiện tượng & Giải thích** in Vietnamese) updates with the active simulation to explain the physical model, equations, and pointer tips.
3. Useful shortcuts: `Space` play/pause, `R` reset, `.` single step, `[` / `]` cycle presets, `P` cycle colormap, `/` search, `?` shortcut help, `1–9` jump to a simulation.
4. Keep the right-rail **Presets**, **Controls**, **Colormap**, and **Metrics** visible. Metrics update live and feed the history plot; **Copy Metrics** exports the table as CSV, and **Lab Notebook** saves parameter/metric snapshots.
5. Canvas pointer behavior is simulation-specific (left/right click, drag, wheel). Read the pointer line in the **Phenomenon & Explanation** panel before experimenting.
6. Note that `double_pendulum` (Mechanics, with `theta1`/`theta2` sliders and a Lyapunov estimate) and `pendulum` (Chaos, with **Ghost Pendulums** and energy drift) both display the title "Double Pendulum Chaos" — pick by ID.

---

## 3. Step-by-Step Guided Tutorials

### Exercise 1 — Oscillations & Chaos (`double_pendulum`, `pendulum`, `magnetic_pendulum`)

- **Simulation & preset:** `double_pendulum` → **Chaotic** (`theta1 = 120°`, `theta2 = 0°`, `damping = 0`). Set `trail_length = 300`, `time_scale = 1.0`.
- **Steps:** (A) Run **Chaotic** and note **Energy** (stays near `1.000`), **Max Angle**, and **Lyapunov Estimate**. (B) Load **Small Oscillation** (`theta1 ≈ 14°`, `theta2 ≈ −6°`) and compare with **Near Separatrix** (`theta1 ≈ 138°`, `theta2 ≈ −11°`) and **High Energy** (`theta1 ≈ 175°`, `theta2 ≈ 3°`). (C) Return to **Chaotic**, raise `damping` to `0.05`, then `0.20`. (D) Left-click the canvas to add `+1.5 rad/s` to `ω1` and `−1.05 rad/s` to `ω2` (right-click kicks the opposite way).
- **What to observe:** Undamped `Energy` stays pinned near `1.000` while the tip trail is irregular; `Small Oscillation` traces compact, nearly repeating loops, while `Near Separatrix` and `High Energy` whip over the pivot and diverge quickly. With `damping = 0.20`, both bobs spiral down toward rest.
- **Mechanism:** `double_pendulum` integrates the exact Lagrangian equations of the two-rod pendulum with RK4 and tracks `E/E₀`, `Max Angle`, `Tip Speed`, and a finite-time Lyapunov estimate. Chaos redistributes energy between the rods; damping removes it monotonically.
- **Question:** Why can `Energy` stay conserved in a chaotic run, and why does raising `damping` erase the difference between presets?
- **Bridge (`pendulum`):** Open `pendulum` → **Coupled Pair / Sensitivity** (4 ghost pendulums perturbed by `ε = 1e-4`), then **Swarm of 5** (`ε = 1e-3`). Watch **Max Divergence** grow from `~1e-4 m` and **Lyapunov λ** settle positive; try `damping = 0.30` and see `Energy Drift` go negative as the ghosts converge to rest.
- **Bridge (`magnetic_pendulum`):** Open `magnetic_pendulum` → **Fractal Basins** (`Magnet Strength = 5.0`, `Damping = 0.02`, `Show Basins` on). Drag and release the bob near a color boundary; it flings into one of the three magnets unpredictably. Compare **Two Magnets** (`Damping = 0.14`) and **Driven Swirl** (`time_scale = 1.2`).

### Exercise 2 — Structures & Rigid Bodies (`elastic_beam`, `cloth`, `rigid_body`)

- **Simulation & preset:** `elastic_beam` → **Buckling Column** (`stiffness = 2.0`, `compression = 0.35`, `damping = 0.02`, `gravity = 0`).
- **Steps:** (A) Sweep `compression` from `0.05` to `0.50` (use **Reset Beam** after changes) and watch **Mode** and **End Shortening**. (B) Raise `stiffness` from `2.0` to `8.0` and compare. (C) Load **Driven Oscillator** (`drive_amp = 18`, `drive_freq = 1.2`, `gravity = 200`) and sweep `drive_freq` through `0.6`, `1.2`, and `2.5`. (D) Open `cloth` → **Flag in Storm** (`wind = 15`, `turbulence = 1.5`, `tear_strength = 1.6`); switch **Pointer Mode** to `cut` (or right-drag) to slice the fabric, or lower `tear_strength` to `0.3` to watch the edge tear itself. Try **Balloon Inflate** (`pressure = 1.6`, unpinned) and scroll to adjust pressure. (E) Open `rigid_body` → **Dzhanibekov Flip** (`I = [1.0, 2.5, 3.5]`, `ω = [0.25, 3.0, 0.05]`), then **Stable Spin** (`ω = [0, 0, 4]`) and **Precessing Gyro** (`gravity_torque = 1.5`). Right-drag on the canvas to inject `ω1`/`ω2` impulses; left-drag rotates the camera.
- **What to observe:** In `elastic_beam`, below the Euler threshold the beam stays straight (`Mode = 1`, `End Shortening = 0`); past it the beam snaps sideways (`Mode ≥ 2`, warm curvature colors), and higher `stiffness` raises the load needed to buckle. In `cloth`, wind ripples the flag until strain exceeds `tear_strength` and `Broken Springs` rises; positive `pressure` inflates the sheet to a bounded equilibrium. In `rigid_body`, the box flips `180°` about its intermediate-inertia axis `I₂` while **Rotational energy** and **Angular momentum L** stay constant.
- **Mechanism:** `elastic_beam` uses a discrete elastica (bending energy `½·k_b·Σ|d_i|²`, `k_b = 45·stiffness`) with inextensible segments and Gauss–Seidel projection; `cloth` is a Verlet mass-spring network with structural, shear, and bend springs, `iterations` constraint passes, and a strain-based tear threshold; `rigid_body` integrates the 3D Euler equations with a quaternion orientation and per-substep renormalization.
- **Question:** Why does the beam buckle only after a threshold `compression` and low enough `stiffness`? Why is spinning around the intermediate axis `I₂` unstable while `I₁`/`I₃` spins are stable?

### Exercise 3 — Collisions, Orbits & Vortices (`billiards`, `three_body`, `vortex`)

- **Simulation & preset:** `billiards` → **Circular (Integrable)** (speed `1.1`), then **Sinai Billiard** (speed `1.2`, `obstacle_radius = 0.18`), **Stadium (Bunimovich)** (speed `1.3`), and **Lyapunov Pair** (Sinai, speed `1.4`, pair and section on).
- **Steps:** (A) Drag inside the table to place the ball and aim its velocity; scroll to rescale `ball_speed`. (B) Compare the Poincaré section and the cyan pair separation in `circular` versus `sinai`/`stadium`; raise `obstacle_radius` from `0.18` to `0.30`. (C) Open `three_body` → **Figure-Eight Choreography**; let it run several cycles, then click slightly off-center to kick Body 1. Compare **Lagrange Triangle**, **Chaotic Scattering**, **Hierarchical Binary**, and **Pythagorean Problem** (masses `3, 4, 5`, zero initial velocity). (D) Open `vortex` → **Vortex Dipole**, then **Karman Street**, **Merger Pair**, **Ring Collapse**, and **Random Turbulence**. Left-click adds `+Γ`, right-click adds `−Γ`; drag to stir vortices within `140 px`.
- **What to observe:** In `circular` the pair stays together and the Poincaré section is smooth; in `sinai` and `stadium` the pair separates exponentially and the section fills the plane. `figure_eight` keeps **Energy** near its initial `±1.0` and **Min Distance** bounded until the click breaks the choreography. A dipole of `±Γ` translates together; alternating-sign Kármán vortices form a staggered street; same-sign pairs orbit and merge.
- **Mechanism:** Billiards reflect elastically (`v' = v − 2(v·n)n`, `|v|` conserved); `three_body` advances 8 symplectic substeps of Newtonian gravity with `softening`; `vortex` evolves 2D point vortices as a Hamiltonian system (`H = −Σ ΓᵢΓⱼ ln rᵢⱼ`) conserving `Total Circulation` and `Hamiltonian Energy` at small `dt`.
- **Question:** Why is the circular table integrable while a single central bump in Sinai makes it chaotic? How does `Core Softening` prevent numerical blow-up when two vortices pass close?

### Exercise 4 — Networks & Memory (`coupled_pendulums`, `hopfield`, `izhikevich_network`)

- **Simulation & preset:** `coupled_pendulums` → **Energy Beat** (default `count = 24`, `coupling = 0.2`, `damping = 0.01`, `amplitude = 15°`).
- **Steps:** (A) Run **Energy Beat** (left half displaced, right half at rest) and watch energy slosh across the chain. Vary `coupling` from `0.05` to `0.8`; set `damping = 0` to check **Total Energy**. Load **Localized Wavepacket** and **Fundamental Mode**; click a bob to add `+2.0 rad/s`. (B) Open `hopfield` → **Recall Letter A** (`64` neurons, `3` patterns, `noise = 0.2`, `temperature = 0.1`); watch **Overlap** approach `+1`. Try **Noisy Recall** (`noise = 0.35`), **Crosstalk** (`8` patterns, `temperature = 0.4`), and **Energy Descent** (`temperature = 0.01`). Click a cell to flip a neuron. (C) Open `izhikevich_network` and tune sliders directly: start at defaults (`input_current = 5`, `noise = 1.0`, `coupling = 0.5`, `excitatory_ratio = 0.8`), then lower `noise` to `0.2` and raise `coupling` to `1.5`–`2.0`, or lower `excitatory_ratio` to `0.55`. Click the canvas to force a neuron to `30 mV`.
- **What to observe:** Higher `coupling` speeds up energy transfer in the pendulum chain and spreads the wavepacket faster; `damping = 0` keeps **Total Energy** flat. Hopfield settles to the stored letter at low noise/low temperature, while `Crosstalk` shows lower **Overlap** because 8 patterns crowd the 64-neuron network's capacity. In the Izhikevich network, high coupling + low noise pushes **Sync Index** toward `1.0` (population bursts), while high noise or low `excitatory_ratio` keeps firing asynchronous.
- **Mechanism:** `coupled_pendulums` integrates `θ_i'' = −(g/L)sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γθ_i'` with velocity-Verlet; `hopfield` stores patterns in Hebbian weights `w_ij = (1/N)Σξ_iξ_j` and updates asynchronously via Glauber dynamics, descending `E = −½Σw_ij s_i s_j`; `izhikevich_network` simulates 100 all-to-all excitatory/inhibitory neurons (`v' = 0.04v² + 5v + 140 − u + I`, spike reset at `v ≥ 30 mV`).
- **Question:** Why does storing too many patterns degrade recall, and why does decreasing noise while increasing `coupling` synchronize the spiking network?
- **Caveat:** `izhikevich_network` presets are currently stub resets — all five reset the same 100-neuron network using the current control values, so adjust sliders directly rather than expecting preset-specific regimes.

### Exercise 5 — Excitable Media, Ecology, Artificial Life & Flow (`fitzhugh_nagumo`, `lotka_volterra`, `lenia`, `galton`, `traffic`)

- **Simulation & preset:** `fitzhugh_nagumo` → **Traveling Action Potential** (default `diffusion = 0.3`), then **Spiral Wave**, **Quiescent**, and **Depressed / Refractory**.
- **Steps:** (A) Watch the wave sweep the `96×96` periodic tissue and track **Excited Fraction** and **Mean Recovery**; switch **View Mode** to `Recovery w` to see the refractory tail. In **Quiescent**, left-click to write `v = 1.5` in a 4×4 block and ignite a wave; right-drag ahead of it to write `w = 1.5` and block it. Lower `diffusion` to `0.08`. (B) Open `lotka_volterra` → **Classic Cycles** (`α = 1.0`, `β = 0.4`, `γ = 0.5`, `δ = 0.2`, `prey0 = 10`, `pred0 = 5`); compare **Stable Equilibrium** (`prey0 = γ/δ = 2.5`, `pred0 = α/β = 2.5`), **Damped Spiral**, **Prey Outbreak**, and **Harvesting** (subtracts `0.55` from prey growth). Click the canvas to set `(prey, predators)` from the pointer position. (C) Open `lenia` → **Orbium** (`μ = 0.10`, `σ = 0.035`, `R = 13`, `dt = 0.1`); nudge `μ` to `0.12` or `σ` to `0.015`, then restore and try **Glider** (`μ = 0.11`), **Rings**, **Bubbles**, and **Maze**. Drag to paint life; scroll to change brush radius. (D) Open `galton` → **Fair Galton** (`10` rows, `bias = 0.5`); compare **Biased Board** (`bias = 0.68`), **Wide Board** (`16` rows), **Gaussian Fit** (`14` rows), and **Monte Carlo Pi** (click to add 40 points per click). (E) Open `traffic` → **Free Flow** (`density = 0.06`, `brake_prob = 0.05`), **Critical Density** (`0.32`, `brake_prob = 0.25`), **Traffic Jam** (`0.68`, `brake_prob = 0.30`), **Autonomous Mix** (`0.35` density, `65%` autonomous), and **Phantom Jam** (`0.25` density plus a stationary accident at lane 2, cell 80).
- **What to observe:** FitzHugh–Nagumo waves annihilate against refractory regions; lowering `diffusion` slows or breaks propagation. Lotka–Volterra `Classic Cycles` orbits are closed and out of phase; `Stable Equilibrium` sits at `(2.5, 2.5)`; `Harvesting` lowers the cycle's baseline; `Prey Outbreak` spikes then collapses. Lenia organisms dissolve if `μ`/`σ` leave the stable band. Galton's histogram converges to the normal curve (`Chi² Error` falls), `Biased Board` shifts **Mean Bin** right, and `Wide Board` widens `Std Dev` as `√(npq)`. Traffic `Flow` peaks near critical density and collapses into stop-and-go jams above it; phantom jams grow upstream from a single blockage.
- **Mechanism:** FitzHugh–Nagumo solves `∂v/∂t = v − v³/3 − w + D∇²v + I` and `∂w/∂t = ε(v + β − γw)` with periodic boundaries; Lotka–Volterra integrates `dx/dt = αx − βxy`, `dy/dt = δxy − γy` with RK4 and preset-specific extra terms; Lenia convolves a ring kernel `K*A` and applies `g(U) = 2exp(−((U−μ)/σ)²) − 1`; Galton samples binomial `B(k) = C(n,k)p^k(1−p)^(n−k)`; traffic runs the Nagel–Schreckenberg rule `v ← min(v+1, v_max, gap)`, random braking, and lane changes on a ring road.
- **Question:** Why can a single stationary car in `Phantom Jam` create congestion without any bottleneck, and why does adding autonomous cars in `Autonomous Mix` help or hurt flow?

---

## 4. Tips & Common Pitfalls

- **Which controls reset?** In `double_pendulum`, changing `theta1`, `theta2`, or `seed` resets the run; in `pendulum`, changing `sensitivity_ghosts` resets and respawns ghosts; in `coupled_pendulums`, changing `count`, `amplitude`, `initial_mode`, or `seed` resets; in `cloth` and `elastic_beam`, presets rebuild the mesh/nodes (use the **Reset Beam** button in `elastic_beam` after changing compression or seed); in `galton`, changing `rows`, `mode`, or `seed` resets; in `traffic`, changing `density`, `lanes`, or `seed` resets; in `lenia`, changing `init_mode` or `seed` reseeds. Prefer continuous sliders (`damping`, `coupling`, `stiffness`, `wind`, `mu`, `input_current`) for immediate response.
- **Energy conservation check:** Set `damping = 0` (and `gravity_torque = 0` in `rigid_body`) and confirm `Energy` / `Total Energy` stays flat. Chaos does not mean energy is lost; dissipation does.
- **Numerical stability:** In `vortex`, lower `dt` (default `0.016`) or raise `Core Softening` (default `3.0`) if vortices shoot off; in `three_body`, lower `time_scale` during close encounters; in `elastic_beam`/`cloth`, lower `time_scale` or raise `iterations` if the mesh rings wildly; in `fitzhugh_nagumo`, avoid high `diffusion` combined with high `time_scale` (the explicit Euler step can overshoot).
- **Pointer mix-ups:** `rigid_body` uses right-drag for `ω` kicks and left-drag for camera orbit; `fitzhugh_nagumo` right-drag writes refractoriness (`w = 1.5`) while left-drag excites (`v = 1.5`); `vortex` right-click adds negative circulation; `double_pendulum` right-click kicks opposite to left-click; `cloth` right-click always cuts regardless of **Pointer Mode**.
- **Hopfield not converging?** High `temperature` (`Crosstalk`, `T = 0.4`) makes updates probabilistic. Drop `Temperature` to `0.01–0.1` or reduce `Stored Patterns` to see clean recall.
- **Lenia dissolving immediately?** Expected outside the stable parameter band of the seeded species. Return to **Orbium** or **Glider** and change `μ`/`σ` in small steps (`0.005–0.01`).
- **Traffic presets:** `Phantom Jam` adds a stationary accident vehicle in addition to density and brake settings; watch **Jam Fraction** and **Average Speed**, not just the primary **Flow** metric.
- **Read the panel first:** The **Phenomenon & Explanation** panel states the equations, units, and pointer rules for the active simulation; use **Lab Notebook** to save snapshots and **Copy Metrics** for CSV analysis.

---

## 5. Related Docs

- User guide & interface: [user-guide.md](../user-guide.md) · FAQ: [faq.md](../faq.md) · Glossary: [glossary.md](../glossary.md) · Experiments: [experiments.md](../experiments.md)
- Vietnamese companion tutorial: [tutorials-vi/mechanics.md](../tutorials-vi/mechanics.md)
- Other English tutorials: [Fields, Plasma, Optics & Waves](fields_optics.md) · [Slime Mold](slime_mold.md)
- Per-simulation reference cards in `docs/sims-en/`:
  [double_pendulum](../sims-en/double_pendulum.md) · [pendulum](../sims-en/pendulum.md) · [coupled_pendulums](../sims-en/coupled_pendulums.md) · [magnetic_pendulum](../sims-en/magnetic_pendulum.md) · [elastic_beam](../sims-en/elastic_beam.md) · [cloth](../sims-en/cloth.md) · [rigid_body](../sims-en/rigid_body.md) · [billiards](../sims-en/billiards.md) · [three_body](../sims-en/three_body.md) · [vortex](../sims-en/vortex.md) · [hopfield](../sims-en/hopfield.md) · [izhikevich_network](../sims-en/izhikevich_network.md) · [fitzhugh_nagumo](../sims-en/fitzhugh_nagumo.md) · [lotka_volterra](../sims-en/lotka_volterra.md) · [lenia](../sims-en/lenia.md) · [galton](../sims-en/galton.md) · [traffic](../sims-en/traffic.md)
