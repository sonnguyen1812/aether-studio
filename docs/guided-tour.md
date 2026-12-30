# Aether Guided Tour — 12 Stops for a First-Time Explorer

This tour walks you through **12 representative simulations** in Aether, spanning mechanics, chaos, biology, statistical physics, fluids, electromagnetism, quantum mechanics, and astronomy. Each stop takes 2–5 minutes to interact with and highlights one core physical idea.

> **Quick UI primer:** pick a simulation from the left list (or top selector, or keys `1`–`9`), choose a **Preset** in the right rail (or press `[` / `]`), drag sliders under **Parameters**, watch live readouts in **Metrics**, and inspect the primary trend in **Metric History** (exportable to CSV). Press `Space` to play/pause, `R` to reset, `.` to step one frame, `F` for fullscreen, `?` for shortcuts.

---

## Stop 1 — Double Pendulum: Sensitivity to Initial Conditions
- **Open:** `double_pendulum` (*Double Pendulum Chaos*) → preset **Chaotic**.
- **Steps:**
  1. Press `Space` and watch the fading phase-space trail of the lower bob.
  2. Switch to **Small Oscillation** and back to **Chaotic**; click on the canvas to inject an angular impulse (right-click injects the opposite impulse).
  3. Raise **Trail Length** to ~400 and set **Damping** to 0 to preserve energy.
- **Notice:** **Energy** stays near 1.000 (RK4 conservation), while **Lyapunov Estimate** fluctuates positive and **Max Angle** spikes during full flips.
- **Why it matters:** deterministic equations still produce exponential divergence from tiny perturbations — the textbook definition of chaos.
- **Go deeper:** [docs/sims-en/double_pendulum.md](sims-en/double_pendulum.md) · [docs/tutorials-en/chaos.md](tutorials-en/chaos.md)

## Stop 2 — Lorenz Attractor: The Butterfly in 3D
- **Open:** `lorenz` (*Strange Attractors*) → preset **Lorenz Butterfly**.
- **Steps:**
  1. Drag on the canvas to orbit the 3D projection and scroll to zoom; toggle **Auto Rotate**.
  2. Increase **Trail Length** to ~3500 to expose both wings.
  3. Lower **ρ / c / d** from 28 toward ~14 and watch trajectories settle into fixed points.
- **Notice:** **Lyapunov λ** flips from positive (chaotic) to near zero/negative; **Divergence** tracks phase-space contraction/expansion while **Position** and **Speed |v|** jump between lobes.
- **Why it matters:** Lorenz is the archetype of nonlinear dynamics and weather predictability limits; the same RK4 engine also hosts Rössler, Aizawa, and Thomas attractors.
- **Go deeper:** [docs/sims-en/lorenz.md](sims-en/lorenz.md) · [docs/tutorials-en/chaos.md](tutorials-en/chaos.md)

## Stop 3 — Physarum Slime Mold: Foraging, Maze, and Streaming
- **Open:** `slime_mold` (*Slime Mold (Physarum polycephalum)*) → try **Foraging Network**, **Maze Shortest Path**, and **Shuttle Streaming**.
- **Steps:**
  1. In **Foraging Network**, left-drag to stamp extra food or right-drag to stamp repellent (in foraging/memory modes).
  2. Switch to **Maze Shortest Path** and watch tubes prune down to the Tero–Nakagaki shortest route.
  3. Switch to **Shuttle Streaming** and track **Mean Flow**, **Flow Reversal**, and **Sync Order** as flow oscillates periodically.
- **Notice:** **Trail Mass**, **Food Reached**, **Active Veins**, and **Path Length** balance pheromone diffusion against tube reinforcement (**Tube Mortality μ**, **Flow Nonlinearity γ**).
- **Why it matters:** decentralized chemotaxis and flow feedback solve network optimization without a central controller — morphological computation in action.
- **Go deeper:** [docs/sims-en/slime_mold.md](sims-en/slime_mold.md) · [docs/slime-mold-lab.md](slime-mold-lab.md)

## Stop 4 — Ising Model: Continuous Phase Transition at Tc ≈ 2.269
- **Open:** `ising` (*Ising Model*) → preset **Critical Point (Tc=2.269)**.
- **Steps:**
  1. Observe spin clusters at all length scales when **Temperature** equals 2.269 J/kB.
  2. Toggle **Domain Walls** on/off, then drag **Temperature** to 3.5 and down to 1.5 to contrast disorder and order.
  3. Switch **Dynamics** to **Wolff Cluster** and try **Wolff Critical** to see faster critical decorrelation.
- **Notice:** **|Magnetization|** drops toward 0 across the transition, while **Specific Heat Cv** and **Susceptibility chi** peak sharply and **Binder U4** separates ordered from disordered phases. Mouse wheel over the canvas nudges temperature.
- **Why it matters:** the canonical lattice model of statistical mechanics and critical phenomena; Wolff cluster updates beat critical slowing down.
- **Go deeper:** [docs/sims-en/ising.md](sims-en/ising.md) · [docs/tutorials-en/materials_stats.md](tutorials-en/materials_stats.md)

## Stop 5 — Rayleigh–Bénard Convection: From Conduction to Rolls
- **Open:** `rayleigh_benard` (*Rayleigh–Bénard Convection*) → preset **Conduction**, then **Convection Rolls**.
- **Steps:**
  1. In **Conduction**, verify **Nusselt Number** ≈ 1.000 (pure thermal conduction).
  2. Switch to **Convection Rolls** or raise **Rayleigh Number** from 8000 to ~20000.
  3. Cycle **View Mode** through **Temperature**, **Vorticity**, and **Speed** to reveal counter-rotating rolls.
- **Notice:** once the Rayleigh threshold is crossed, **Nusselt Number** rises above 1 and **Kinetic Energy** / **Max Speed** switch on from rest.
- **Why it matters:** explains cloud bands, mantle-like flow, and the self-organization of thermal convection above a critical driving parameter.
- **Go deeper:** [docs/sims-en/rayleigh_benard.md](sims-en/rayleigh_benard.md) · [docs/tutorials-en/fluids.md](tutorials-en/fluids.md)

## Stop 6 — 2D Maxwell FDTD: Double-Slit Interference
- **Open:** `maxwell_2d` (*2D Maxwell FDTD*) → preset **Double Slit Interference**.
- **Steps:**
  1. Keep **Source Mode** on **Continuous Wave** and watch bright and dark fringes fan out behind the two slits.
  2. Switch **View Mode** to **Energy Density** and **Magnetic Field Hy** to see orthogonal fields and energy flux.
  3. Raise **Source Frequency** from 12 to 20 (fringes tighten); try **Gaussian Pulse** to watch wave packets split at the slits.
- **Notice:** **Field Energy** and **Max |Ez|** stabilize after startup, and fringe spacing shrinks inversely with frequency (wavelength).
- **Why it matters:** a direct visual proof that Maxwell's equations generate interference and diffraction — the basis of wave optics and RF engineering.
- **Go deeper:** [docs/sims-en/maxwell_2d.md](sims-en/maxwell_2d.md) · [docs/tutorials-en/fields_optics.md](tutorials-en/fields_optics.md)

## Stop 7 — Discrete Quantum Walk: Ballistic Spreading
- **Open:** `quantum_walk` (*Discrete Quantum Walk*) → preset **Hadamard Ballistic**.
- **Steps:**
  1. Watch the two probability peaks separate as **Spread (σ)** grows roughly linearly in time.
  2. Switch to **Dephased / Classical-like** (or raise **Decoherence**) and see spreading slow toward classical √t diffusion.
  3. Try **Localized (Zeno-like)** and switch **View Mode** to **Phase** to inspect phase structure.
- **Notice:** **Spread (σ)** expands much faster in the ballistic regime, **Inverse IPR** and **Entropy** track delocalization, and **Norm** stays ≈ 1.0000.
- **Why it matters:** quantum interference yields quadratic speedup in spread over a classical random walk, powering quantum-walk algorithms.
- **Go deeper:** [docs/sims-en/quantum_walk.md](sims-en/quantum_walk.md) · [docs/tutorials-en/quantum_waves.md](tutorials-en/quantum_waves.md)

## Stop 8 — FPU Nonlinear Chain: Fermi's Recurrence
- **Open:** `fpu_chain` (*FPU Nonlinear Chain*) → preset **Fermi Recurrence**.
- **Steps:**
  1. Run and track **Recurrence** alongside **Mode Energy Spread**.
  2. Switch **View Mode** to **Energy Density** to see energy spread from the seeded mode and flow back.
  3. Compare **Alpha FPU** (quadratic) and **Beta FPU** (quartic), vary **Quartic Nonlinearity** β, and check **Energy Drift** stays near 0%.
- **Notice:** instead of full thermalization, the chain nearly returns to its initial mode (**Recurrence** climbs back toward 1).
- **Why it matters:** a historic surprise that opened the door to solitons and near-integrable behavior in many-body nonlinear lattices.
- **Go deeper:** [docs/sims-en/fpu_chain.md](sims-en/fpu_chain.md) · [docs/tutorials-en/mechanics.md](tutorials-en/mechanics.md)

## Stop 9 — Orbital Resonances: Kirkwood Gaps
- **Open:** `orbital_resonance` (*Orbital Resonances (Restricted 3-Body)*) → preset **Kirkwood Gaps**.
- **Steps:**
  1. Run with **Time Scale** ~1.0–2.0 and watch gaps carve out of the asteroid belt.
  2. Increase **Planet Mass** or try **Trojan Clouds**, **Plutinos (3:2)**, and **Scattered Disk** to see L4/L5 trapping and 3:2 locking.
  3. Lower **Asteroid Spread** to sharpen resonance boundaries.
- **Notice:** **Mean Radius** grows as the belt expands, **Resonant Fraction** climbs over time, and **Escaped Fraction** rises as Jupiter clears resonant orbits.
- **Why it matters:** explains the observed structure of the asteroid belt and mean-motion resonance capture in the Solar System.
- **Go deeper:** [docs/sims-en/orbital_resonance.md](sims-en/orbital_resonance.md) · [docs/tutorials-en/astronomy.md](tutorials-en/astronomy.md)

## Stop 10 — Bose–Einstein Condensate (GPE): Solitons and Vortices
- **Open:** `gpe` (*Bose-Einstein Condensate*) → try **Dark Soliton**, then **Vortex Lattice**.
- **Steps:**
  1. In **Dark Soliton**, watch the dark notch propagate; left-drag to place a potential barrier or right-click to inject a vortex dipole.
  2. Switch **View Mode** to **Phase** to see the π phase jump at vortex/soliton cores.
  3. Switch to **Vortex Lattice** or **Quantum Turbulence** and track **Vortices** and **Peak Density**.
- **Notice:** **Norm (particles)** is tightly conserved; turning on **Dissipation γ** > 0 makes vortices decay and **Energy** drop monotonically.
- **Why it matters:** split-step Fourier GPE simulation demonstrates macroscopic quantum phenomena: quantized vortices, dark solitons, and quantum turbulence.
- **Go deeper:** [docs/sims-en/gpe.md](sims-en/gpe.md) · [docs/tutorials-en/quantum_waves.md](tutorials-en/quantum_waves.md)

## Stop 11 — Turing Patterns: Morphogenesis from Differential Diffusion
- **Open:** `turing` (*Turing Patterns (Morphogenesis)*) → preset **Spots**.
- **Steps:**
  1. Let noise self-organize into regular spots while **Pattern Contrast** climbs.
  2. Cycle **Stripes**, **Labyrinth**, **Inverted Holes**, and **Self-Replication**; paint on the canvas (right-drag seeds inhibitor).
  3. Switch **View Mode** across **Activator a**, **Inhibitor h**, and **Both Fields**, watching **Dominant Wavelength**.
- **Notice:** patterns emerge only when **Inhibitor diffusion** significantly exceeds **Activator diffusion**, locking in a stable dominant wavelength.
- **Why it matters:** Turing's activator–inhibitor mechanism explains animal markings, seashell ribs, and biological self-organization.
- **Go deeper:** [docs/sims-en/turing.md](sims-en/turing.md) · [docs/tutorials-en/biology_emergence.md](tutorials-en/biology_emergence.md)

## Stop 12 — Rayleigh–Taylor Instability: The Mushroom Roll-Up
- **Open:** `rayleigh_taylor` (*Rayleigh–Taylor Instability*) → preset **Single-Mode Mushroom**.
- **Steps:**
  1. Press `Space` and watch the nearly flat interface roll into rising light bubbles and falling heavy spikes.
  2. Switch **View Mode** to **Vorticity**, then **Speed**, to spot the symmetric vortex pair at the mushroom cap.
  3. Raise **Atwood Number** from 0.6 toward 0.85, or try **Multi-Mode Fingers**, **Bubble & Spike**, and **Turbulent Mixing**.
- **Notice:** **Mixing Fraction** grows from 0 as fluids interpenetrate, **Interface Thickness** widens, and **Kinetic Energy** peaks as fingers accelerate before viscosity (**Viscosity**) damps the flow.
- **Why it matters:** governs supernova remnants, inertial-confinement fusion, and inverted-fluid experiments — the classic density-interface instability.
- **Go deeper:** [docs/sims-en/rayleigh_taylor.md](sims-en/rayleigh_taylor.md) · [docs/tutorials-en/fluids.md](tutorials-en/fluids.md)

---

## Where to Go Next
- Structured learning path: [docs/curriculum.md](curriculum.md).
- Full simulation catalog: [docs/simulations.md](simulations.md) and [docs/physics-catalog.md](physics-catalog.md).
- Architecture and adding your own simulation: [docs/code-tour.md](code-tour.md) and [docs/wasm-internals.md](wasm-internals.md).
- Guided experiments and exercises: [docs/experiments.md](experiments.md) and [docs/exercises-en/](exercises-en/).
