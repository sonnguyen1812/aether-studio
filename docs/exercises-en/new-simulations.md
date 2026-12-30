# Exercises: Newest Simulations

Hands-on exercises for the six newest Aether simulations: **FPU Nonlinear Chain** (`fpu_chain`), **Discrete Quantum Walk** (`quantum_walk`), **2D Maxwell FDTD** (`maxwell_2d`), **Orbital Resonances** (`orbital_resonance`), **Rayleigh–Taylor Instability** (`rayleigh_taylor`), and **Izhikevich Spiking Network** (`izhikevich_network`).

Each tier builds from reading metrics to quantitative comparison and mechanism. All preset IDs, slider names, and metric names come from `crates/aether-core/src/sims/*.rs`.

---

## Tier 1 — Warm-up

### 1.1 FPU: Energy sloshing
- Load **Alpha FPU** (`alpha_chain`, α = 1, β = 0). Switch **View Mode** between **Velocity** and **Energy Density**.
- **Question:** Is **Total Energy** nearly constant? When **Kinetic Energy** peaks, what happens to **Potential Energy**?
- **Hint:** Raise *Time Scale* to 2–3 to see a smaller **Energy Drift**.
- **Answer:** Total energy is conserved to within a small drift (the test requires < 2% over 120 steps); kinetic and potential energy swap back and forth out of phase.

### 1.2 FPU: Fermi recurrence
- Load **Fermi Recurrence** (`recurrence`: α = 0.25, β = 0.15). Watch **Recurrence** (primary metric) and the **Mode Energy Spread** strip.
- **Question:** What is **Recurrence** at start? Does it dip and then rise again?
- **Hint:** Hit *Reset*, raise *Time Scale* to 2–3. In the strip, one tall bar at first spreads across modes.
- **Answer:** Starts at 1.000 with Mode Energy Spread ≈ 0; energy leaks into other modes (spread grows, Recurrence falls), then with weak nonlinearity returns near the initial shape and Recurrence climbs back.

### 1.3 Quantum Walk: Ballistic spreading
- Load **Hadamard Ballistic** (`hadamard_ballistic`, θ = π/4). Note the faint orange classical reference curve (σ_c = √(σ₀² + t)) and the probability bars.
- **Question:** Read **Spread (σ)** around 20 and 60 steps. Does it outrun the classical reference?
- **Hint:** Switch **View Mode** to **Phase**; click the canvas to move the initial center.
- **Answer:** Hadamard spreads ballistically (σ > 5 after 80 steps in the test) while the classical reference only widens like √t; **Norm** stays ≈ 1.000.

### 1.4 Maxwell 2D: Double-slit interference
- Load **Double Slit Interference** (`double_slit`), default **Continuous Wave** (`cw`), frequency 12.
- Cycle **View Mode** through **Electric Field Ez**, **Magnetic Field Hy**, **Energy Density**.
- **Question:** Do you see alternating bright/dark interference fringes past the two slits? What are **Max |Ez|** and **Field Energy** doing?
- **Hint:** Switch **Source Mode** to **Gaussian Pulse** and watch the pulse split through the slits.
- **Answer:** CW produces clear interference fringes; **Field Energy** is the mean of Ez² over the 128×96 grid, and **Max |Ez|** is clamped to [-20, 20].

---

## Tier 2 — Intermediate

### 2.1 FPU: Comparing presets
- Run **Alpha FPU**, **Beta FPU** (`beta_chain`: α = 0, β = 0.3), **Localized Wavepacket** (`localized_packet`), and **Thermalized Bath** (`thermal`).
- **Question:** Which preset has the largest initial **Mode Energy Spread**? Which has the largest **Max Displacement**?
- **Hint:** Read Mode Energy Spread right after *Reset*. The metric is 1 − (max mode energy / total energy across 32 modes).
- **Answer:** **Localized Wavepacket** starts with a high spread (> 0.2 in the test) because a narrow Gaussian excites many modes; **Alpha FPU** (amplitude 5.0) has the largest Max Displacement. Single-mode presets start near spread ≈ 0.

### 2.2 FPU: Damping
- On **Alpha FPU**, raise **Damping** from 0 to 0.02 and 0.05.
- **Question:** How do **Total Energy** and **Recurrence** change? Is **Energy Drift** negative or positive?
- **Hint:** Damping multiplies velocities by (1 − damping·h) each substep.
- **Answer:** Energy decays, so Energy Drift is negative and Max Displacement shrinks; Recurrence no longer returns to 1 because energy is lost before recurrence.

### 2.3 Quantum Walk: Dephasing kills ballistic spread
- Compare **Hadamard Ballistic** and **Dephased / Classical-like** (`decoherent`: θ = π/4, decoherence = 0.15) over the same number of steps.
- **Question:** How much smaller is **Spread (σ)** for the decoherent preset? Try **Decoherence** = 0.05 / 0.15 / 0.3.
- **Hint:** The test requires decoherent spread < 75% of ballistic after 80 steps. Random per-site phase kicks scale with 2.5π·decoherence.
- **Answer:** Dephasing destroys interference, so spreading crosses over from ballistic to diffusive and σ drops clearly (below 0.75×).

### 2.4 Orbital Resonances: Gaps and Trojans
- Run **Kirkwood Gaps** (`kirkwood`), **Trojan Clouds** (`trojan`), and **Plutinos (3:2)** (`plutinos`).
- **Question:** Which preset has the highest **Resonant Fraction**? Around what angle do the Trojan asteroids cluster?
- **Hint:** Trojans start near π/3 (L4) at r ≈ planet_radius. Resonant Fraction counts asteroids whose (R_p/r)^1.5 is near 2, 3, or 1.5 (2:1, 3:1, 3:2).
- **Answer:** **Trojan Clouds** cluster at L4 (π/3 ≈ 60° ahead of the planet); **Plutinos (3:2)** start at r ≈ 3.9 near the 3:2 resonance. Drawn rings mark 3:1, 5:2, 7:3, 2:1.

### 2.5 Maxwell 2D: Dielectric lens and frequency
- Load **Dielectric Lens** (`lens`); raise **Obstacle εr** from 4 to 12, then lower **Source Frequency** from 12 to 6.
- **Question:** Does the lens focus or defocus? As εr rises, how does the wavelength inside the lens change?
- **Hint:** The source sits at y = GY/2, x = source_x·GX (default 0.2). Right-click paints dielectric.
- **Answer:** Higher εr slows the wave and shortens the wavelength (denser fringes); the dielectric circle acts as a converging lens when its index exceeds the background. Lower frequency gives longer, sparser waves.

---

## Tier 3 — Advanced

### 3.1 FPU: Energy drift vs. step size
- On **Fermi Recurrence**, record **Total Energy** at start and after ~200 steps for *Time Scale* = 1.0 and 3.0.
- **Question:** How is **Energy Drift** defined? Why can a larger Time Scale increase drift?
- **Hint:** Total step h = dt·time_scale·60, split into substeps ≤ 0.015 (up to 220), integrated with velocity-Verlet.
- **Answer:** Energy Drift = (E − E₀)/E₀ × 100%, with E₀ captured on the first measure. Larger Time Scale → larger h → more integration error, so drift amplitude grows, though substeps and the symplectic integrator keep it small.

### 3.2 Quantum Walk: Scaling of σ(t)
- With **Hadamard Ballistic**, read **Spread (σ)** at 10, 20, 40, 80 steps (*Time Scale* = 4 runs up to 8 discrete steps per frame).
- **Question:** Does σ scale roughly linearly with t (vs. √t classically)? How do **Inverse IPR** and **Entropy** behave?
- **Hint:** Try **Grover Coin** (θ = 1.57) and **Localized (Zeno-like)** (θ = 0.001) where the coin barely flips direction.
- **Answer:** Hadamard σ grows roughly linearly at short–medium times; Inverse IPR (1/Σp²) and Entropy rise as probability spreads; Localized keeps σ small with high Peak Probability.

### 3.3 Orbital Resonances: Planet mass and eccentricity
- On **Kirkwood Gaps**, raise **Planet Mass** from 0.001 to 0.01, then **Asteroid Spread** (eccentricity) from 0.05 to 0.25.
- **Question:** How does **Escaped Fraction** respond? Do resonance gaps widen with planet mass?
- **Hint:** Asteroids with r > 12 are flagged escaped and respawned at r₀. Drag on the canvas to set planet_radius (1.5–4.0) and watch rings shift.
- **Answer:** Higher planet mass means stronger perturbations: Escaped Fraction rises and resonance gaps widen. Larger eccentricity makes orbits cross the planet more often, also raising escapes.

### 3.4 Rayleigh–Taylor: Atwood number, viscosity, mixing
- Run **Single-Mode Mushroom** (`single_mode`: A = 0.6, g = 1.0, ν = 0.02, κ = 0.005) and **Weak Gravity** (`weak_gravity`: A = 0.2, g = 0.35, ν = 0.03). Compare **Mixing Fraction** after 300 steps.
- **Question:** How is **Mixing Fraction** defined? What do higher **Atwood Number** and lower **Viscosity** do to **Interface Thickness** and **Kinetic Energy**?
- **Hint:** Mixing Fraction is the fraction of cells with 0.2 < ρ < 0.8; buoyancy scales with g·A in the vorticity equation. Use **Vorticity** view to see the mushroom roll-up.
- **Answer:** Mixing Fraction is the mixed area fraction; Interface Thickness = mixed cells / GX (96). Higher A and g grow faster, with more kinetic energy and mixing; higher viscosity slows it. Weak Gravity mixes little and slowly.

### 3.5 Izhikevich: Synchrony and firing rate
- Run **Tonic Spiking**, **Synchronized Burst** (`synchronized_burst`: ratio 0.85, coupling 1.5), **Asynchronous** (`asynchronous`: coupling 0.1, noise 2.5), and **Fast Spiking** (`fast_spiking`).
- **Question:** Rank presets by **Sync Index** and **Firing Rate**. Which is most and least synchronous?
- **Hint:** Sync Index = var / (mean·(1 − mean)) over the 64-step firing-rate window (0 = async, 1 = fully sync). Click a neuron in the 10×10 grid to depolarize it (v = 30).
- **Answer:** Synchronized Burst has the highest Sync Index (> 0.4), Asynchronous the lowest (< 0.2), Chattering in between. Fast Spiking has the highest Firing Rate (> 0.5, at least 0.1 above Tonic); Asynchronous fires more than Tonic despite low synchrony.

### 3.6 Maxwell 2D: Cavity resonance sweep
- Load **Resonant Cavity** (`cavity`: box with an opening on the left wall, y = GY/2 ± 4). Sweep **Source Frequency** through 8, 12, 16, 20, 24, 30 (CW).
- **Question:** At which frequency does the standing-wave amplitude inside the box peak (**Max |Ez|**, **Field Energy**)? Use **Energy Density** view to see antinodes.
- **Hint:** The source sits at x = 0.2·GX outside the box; the opening lets waves in. Left-click adds an Ez pulse to excite the cavity.
- **Answer:** When the frequency matches a cavity mode (set by the box size 0.45–0.85 GX × 0.22–0.78 GY and the dielectric), energy builds up strongly with standing-wave antinodes; off resonance the amplitude stays small and decays.
