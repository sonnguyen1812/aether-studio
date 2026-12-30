# Hands-On: The Six Newest Simulations in Aether

> Step-by-step tutorials for `fpu_chain`, `quantum_walk`, `maxwell_2d`, `orbital_resonance`, `rayleigh_taylor`, and `izhikevich_network`. Each walkthrough covers the simulation and preset to load, UI actions with exact controls and metrics, what to notice, and a short explanation.

## 0. Quick Setup

- Open Aether, filter the left sidebar by simulation id, and pick a **Preset** in the right rail. Press `Space` to run/pause, `R` to reset, `.` to step one frame, and `[` / `]` to cycle presets.
- The header language toggle switches between **English** and **Tiếng Việt**. Control and metric names below use the English UI labels.
- Tip: record the primary metric and `Steps` at three moments (start, middle, end) in the **Lab Notebook** or export CSV to compare runs.

---

## 1. FPU Nonlinear Chain (`fpu_chain`) — Fermi Recurrence & Modal Energy

**Load:** `fpu_chain`, preset `recurrence` (**Fermi Recurrence**: sets `alpha = 0.25`, `beta = 0.15`, `q_i = 0.35·sin(πi/127)`).

1. Run with `Time Scale = 1.0`, `Damping = 0.0`, `View Mode = Displacement`. Watch the initial sine wave disperse and then **nearly return** to its starting shape; read `Recurrence` drop far below `1` and climb back toward `1.000`.
2. Switch `View Mode` to `Energy Density` and inspect the **32-mode energy spectrum strip** above the bottom bar. Initially only a few low modes are lit; later many bars grow. Track `Mode Energy Spread` rising from near `0.000`.
3. Load preset `alpha_chain` (**Alpha FPU**: `alpha = 1.0`, `beta = 0.0`, amplitude `5.0`), then lower `alpha` to `0.05–0.25` with `beta = 0.0`. Compare `Total Energy`, `Kinetic Energy`, `Potential Energy`, and `Energy Drift` (near `0%` with `Damping = 0.0`).
4. Try `beta_chain` (**Beta FPU**: `alpha = 0.0`, `beta = 0.3`, amplitude `0.6`) and `localized_packet` (**Localized Wavepacket**: Gaussian around `i = 64`, `g = exp(-(i-64)²/50)`, `q = 0.35g`, `v = 0.6g`). In `localized_packet`, switch to `Velocity` or `Energy Density` to follow the packet.
5. Click the **upper** or **lower** half of the chain to inject a Gaussian velocity kick (amplitude `(0.5 − y/H)·2.4`, width `exp(-d²/10)`). Then raise `Damping` to `0.005–0.02` and watch the energy bar shrink.

**Observe:** `Recurrence` (primary, cosine overlap between current `q` and initial `q₀`), `Mode Energy Spread` (`1 − max mode energy / sum of 32 mode energies`), `Total Energy`, `Energy Drift`, `Max Displacement`. The bottom bar shows **orange = kinetic**, **blue = potential**.

**Why:** A fixed-end chain of 128 masses with quadratic (`α`) and quartic (`β`) springs is integrated by velocity Verlet substeps. Weak nonlinearity transfers energy across normal modes and returns it near the initial mode (Fermi recurrence); `Damping` dissipates energy.

**Question:** Why does `alpha_chain` at `alpha = 0.05` recur on a longer cycle than at `alpha = 0.5`, while `thermal` (Gaussian noise `σ = 0.14` from `seed`) starts with `Recurrence` near `0`?

---

## 2. Discrete Quantum Walk (`quantum_walk`) — Ballistic vs. Decoherent

**Load:** `quantum_walk`, preset `hadamard_ballistic` (**Hadamard Ballistic**: `coin_angle = π/4 ≈ 0.785`, `decoherence = 0.0`, `initial_width = 0.0`).

1. Run with `Time Scale = 1.0` and `View Mode = Probability`. Two sharp fronts race outward from `x = 128`; record `Spread (σ)` at `Steps` ≈ `10`, `20`, `40` to see `σ` grow nearly linearly (`σ ∝ t`).
2. Compare with the thin **orange Gaussian curve** (classical random-walk reference `σ_c = √(σ₀² + t)`), which spreads much more slowly. The thin white vertical line marks `Mean Position`.
3. Load preset `decoherent` (**Dephased / Classical-like**: `decoherence = 0.15`, `coin_angle = π/4`) or drag `Decoherence` from `0.0` to `0.30` (step `0.005`). Interference fringes vanish and the profile turns Gaussian-like; record `Spread (σ)`, `Peak Probability`, `Inverse IPR`, and `Entropy`.
4. Set `View Mode = Phase` on `hadamard_ballistic` to see alternating phase bands between the two fronts. Then try `grover_coin` (`coin_angle = 1.57`), `localized` (`coin_angle = 0.001`, nearly frozen Zeno-like), and `wide_packet` (`initial_width = 8.0`).
5. Click anywhere on the canvas to relocate the starting center (clamped to `4..251`) and reset; click near an edge to watch `Norm` drop as amplitude exits the open lattice.

**Observe:** `Spread (σ)` (primary), `Mean Position`, `Norm` (`1.0000` until reaching edges), `Peak Probability`, `Inverse IPR` (effective number of sites), `Entropy`, `Steps`. Bar height scales as `√(p/p_max)` with dots at peaks above `0.30·p_max`.

**Why:** Each step applies the coin `C(θ)` then shift `S` (`|L⟩` left, `|R⟩` right). Interference cancels the center and builds ballistic fronts (`σ ∝ t`). With `Decoherence > 0`, a random phase kick of strength `decoherence·2.5π` per site breaks interference and restores diffusive `√t` spreading.

**Question:** Why does `localized` keep `Inverse IPR` near `1`, while `decoherent` raises `Entropy` faster than `hadamard_ballistic`?

---

## 3. 2D Maxwell FDTD (`maxwell_2d`) — Double Slit & Waveguide

**Load:** `maxwell_2d`, preset `double_slit` (**Double Slit Interference**), `Source Frequency = 12.0`, `Source Mode = cw`, `View Mode = ez`.

1. Run: the source at `source_x = 0.2` emits a plane wave that hits the dielectric wall at columns `x = 70, 71` with two 7-cell slits around `y = 38` and `y = 58`; bright and dark interference bands fan out behind it.
2. Drag `Source Frequency` from `6.0` to `24.0` (step `0.5`): wavelength shortens and fringes become finer. Watch `Field Energy` and `Max |Ez|` fluctuate as waves build up.
3. Cycle `View Mode` through `hy` and `energy` (`Ez² + Hx² + Hy²`): `Ez` and `Hy` nodal lines interleave, while `energy` brightens where fields are strongest.
4. Switch to preset `waveguide` (14-cell dielectric walls at `y < 14` and `y ≥ 82`): the wave is guided in the `y = 14..81` channel with transverse standing modes. Try raising `Obstacle εr` from `4.0` to `8.0–12.0` (changing `epsilon_obs` or `epsilon_bg` resets the grid).
5. Try `lens` (dielectric circle radius `0.34H` at `x ≈ 0.6W`), `scattering` (5 dielectric cylinders), and `cavity` (resonant box with a central opening). Right-click/drag paints dielectric cells (`3×3`) with `ε = epsilon_obs`; left-click/drag adds `Ez = +1.0` over `3×3`.

**Observe:** `Field Energy` (primary, mean `Ez²`), `Max |Ez|` (clamped at `20`), `Steps`. The `128×96` grid renders `ez` on `[-2, 2]`, `hy` on `[-1, 1]`, and `energy` on `[0, 4]`; 6 border cells form a soft absorbing sponge.

**Why:** The TMz FDTD solver updates `Hx, Hy` from gradients of `Ez`, then `Ez` from the curl of `H` divided by `ε` (4 substeps per frame). The `cw` source is `sin(0.04·f·t)·0.8`; the `pulse` source is a Gaussian packet `exp(-((t-20)/8)²)·cos(0.04·f·(t-20))` at `(source_x, 48)`.

**Question:** In `waveguide`, why does a higher `Source Frequency` add more transverse nodes inside the channel? With `Source Mode = pulse` and `View Mode = energy`, where does energy concentrate relative to the `Ez` peak?

---

## 4. Orbital Resonances (`orbital_resonance`) — Kirkwood Gaps & Trojans

**Load:** `orbital_resonance`, preset `kirkwood` (**Kirkwood Gaps**, `r ∈ [1.6, 3.6]`), then set `Asteroids = 600`, `Trail Length = 80`, `Time Scale = 3.0`.

1. Run and watch the asteroid trails; notice the **4 faint resonance rings** (3:1, 5:2, 7:3, 2:1 at `r = R_p / k^{2/3}`) and the cleared gaps around the orange planet.
2. Raise `Planet Mass` from `0.001` to `0.005–0.01` (step `0.0005`): stronger perturbations widen the gaps and scatter more bodies. Track `Mean Radius`, `Resonant Fraction`, and `Escaped Fraction` (asteroids with `r > 12` are flagged and respawned at their initial `r₀`).
3. Load preset `trojan` (**Trojan Clouds**): bodies gather near `60°` (`π/3`) ahead of the planet (`r = R_p(1 + 0.04(u−0.5))`, `θ = π/3 + 0.24(u−0.5)`). Lower `Planet Mass` to `0.0005` and then raise it to `0.01` to compare how tightly the L4 cloud holds together.
4. Try `plutinos` (**Plutinos (3:2)**, narrow ring near `r ≈ 3.9`), `inner_belt` (`r ∈ [1.4, 2.0]`), and `scattered` (`r ∈ [2.0, 5.5]`). Change `Asteroid Spread` (default `0.05`) and press `R`: it scales initial velocity scatter on reset.
5. Click or drag on the canvas at a distance from the center: `Planet Orbit Radius` is set from that distance in world units (`±5`, clamped `1.5–4.0`) and the system resets. Move the planet orbit to shift the 2:1 and 3:1 resonance rings.

**Observe:** `Mean Radius` (primary, mean heliocentric radius), `Resonant Fraction` (fraction with `k = (R_p/r)^{3/2}` within `2.0 ± 0.10`, `3.0 ± 0.14`, or `1.5 ± 0.10`, i.e. the interior 2:1, 3:1, and 3:2 resonances), `Escaped Fraction`, `Steps`.

**Why:** In the circular restricted three-body problem, the planet orbits exactly at `ω = 1/√(R_p³)` and massless asteroids feel solar gravity plus direct and indirect planetary terms, integrated by 4 leapfrog substeps. Repeated kicks at mean-motion resonances pump eccentricity and clear Kirkwood gaps.

**Question:** If you move `Planet Orbit Radius` from `2.5` to `3.5`, where does the 2:1 ring (`r = R_p/2^{2/3}`) move? Why does `Resonant Fraction` change when the planet radius changes?

---

## 5. Rayleigh–Taylor Instability (`rayleigh_taylor`) — Mushroom Instability

**Load:** `rayleigh_taylor`, preset `single_mode` (**Single-Mode Mushroom**: `atwood = 0.6`, `gravity = 1.0`, `viscosity = 0.02`, `diffusion = 0.005`, `perturbation = 0.05`).

1. Run with `View Mode = Density`: heavy fluid (`ρ = 1`, red) sits above light fluid (`ρ = 0`, blue); the initial cosine ripple grows into a falling heavy **spike** and a rising light **bubble** that rolls into a mushroom head. Watch `Mixing Fraction` climb from `0.000`.
2. Switch `View Mode` to `Vorticity` to see counter-rotating vortex pairs beside the spike and bubble, then to `Speed` to locate the fastest flow. Read `Interface Thickness` and `Kinetic Energy`.
3. Drag `Atwood Number` from `0.1` to `0.95` (step `0.05`) and press `R`: growth accelerates sharply. Raise `Viscosity` to `0.2` and `Diffusion` to `0.05` to smooth vortices and blur the interface.
4. Load `multi_mode` (3 cosine modes), `bubble_spike` (localized Gaussian perturbation), `weak_gravity` (`atwood = 0.2`, `gravity = 0.35`), and `turbulent` (`atwood = 0.75`, `gravity = 1.3`, 8 random-phase modes from `seed`). Change `Seed` on `turbulent` for new phases.
5. Set `Perturbation = 0.0` (flat interface) and run a few frames; then left-click or drag on the canvas to **flip `ρ` and add `+4` vorticity** over a `5×5` patch (right-click adds `−4`) and watch fingers grow where you touched.

**Observe:** `Mixing Fraction` (primary, share of cells with `0.2 < ρ < 0.8` on `96×64`), `Interface Thickness` (mixed cells per column), `Kinetic Energy` (mean `½(u²+v²)` from streamfunction `ψ`), `Steps`.

**Why:** A Boussinesq streamfunction–vorticity solver on a `96×64` grid: `∇²ψ = −ω` is relaxed by 12 SOR sweeps per substep, `ω` evolves with upwind advection, viscosity `ν`, and buoyancy `g·A·∂ρ/∂x`, while `ρ` advects upwind with diffusion `κ`. Side walls are free-slip (`ω = 0`), top/bottom are no-slip.

**Question:** Why do higher `Atwood Number` or `Gravity` speed up the rise of `Mixing Fraction`, whereas `Viscosity = 0.2` slows the mixing down?

---

## 6. Izhikevich Spiking Network (`izhikevich_network`) — Tonic vs. Burst vs. Sync

**Load:** `izhikevich_network`, preset `tonic_spiking` (**Tonic Spiking**: `excitatory_ratio = 0.8`, `input_current = 6.5`, `noise = 2.2`, `coupling = 0.25`; excitatory cells use RS, inhibitory use LTS).

1. Run and watch the `10×10` grid (warm copper = excitatory, cool blue = inhibitory, pale-yellow flash on spikes) plus the **64-column raster strip** below. Read `Firing Rate`, `Sync Index`, and `Mean Voltage`.
2. Load `synchronized_burst` (**Synchronized Burst**: `ratio = 0.85`, `input = 5.0`, `noise = 0.3`, `coupling = 1.5`, connectivity `0.5`): the whole grid flashes in collective waves, the raster shows vertical bands, `Sync Index` rises high, and `Firing Rate` jumps between bursts.
3. Load `asynchronous` (`input = 8.0`, `noise = 2.5`, `coupling = 0.1`): scattered firing, speckled raster, low `Sync Index`. Compare `chattering` (CH cells, `c = −50`, `d = 2`) and `fast_spiking` (FS cells, `a = 0.1`).
4. Sweep `Synaptic Coupling` from `0.0` to `2.0` and `Noise` from `0.0` to `5.0` on `tonic_spiking`: stronger coupling with low noise drives synchrony, while high noise or zero coupling breaks it. Drop `Input Current` to `0.0` and watch `Firing Rate` fall to `0.000`.
5. Click a cell in the `10×10` grid to set `v[i] = 30 mV`: that neuron flashes on the next step and appears in the raster, sending a coupled kick through its random synaptic weights.

**Observe:** `Firing Rate` (primary, fraction of neurons that spiked in the current frame, 3 decimals), `Sync Index` (variance of the last 64 frames' `Firing Rate` divided by `mean·(1−mean)`, clamped `[0, 1]`), `Mean Voltage` (mV), `Steps`. `Time Scale` multiplies simulated milliseconds per frame (`~16 ms/frame` at `1.0`); changing `Excitatory Ratio` or `Seed` resets and re-seeds the network.

**Why:** 100 Izhikevich neurons obey `v' = 0.04v² + 5v + 140 − u + I(t)`, `u' = a(bv − u)`; at `v ≥ 30 mV`, `v ← c` and `u ← u + d`. Synaptic weights are random (`0.3–0.7` magnitude, preset connectivity), synaptic current decays by `exp(-0.5/5) ≈ 0.905` per substep, and each spike adds `coupling × 0.5 × w` to targets.

**Question:** Why is `Sync Index` near `1` when the network fires in bursts but near `0` in `asynchronous`? After lowering `Excitatory Ratio` to `0.5` and changing `Seed`, how do `Mean Voltage` and `Firing Rate` shift?

---

## 7. Tips & Common Pitfalls

- **`fpu_chain` looks frozen:** check `Time Scale` and `Damping`; `localized_packet` uses `alpha = 0.25`, `beta = 0.05`, so the packet spreads slower if `beta` is reduced.
- **`quantum_walk` loses `Norm`:** the lattice has open boundaries; reset with `R` or click near the center to recenter. `Seed` matters only when `Decoherence > 0`.
- **`maxwell_2d` resets on `epsilon_obs` / `epsilon_bg` changes:** the permittivity grid is rebuilt; `frequency` and `source_x` apply live.
- **`orbital_resonance` `Asteroid Spread` seems inert:** it takes effect on reset (`R` or re-select preset). Clicking the canvas also resets and sets `Planet Orbit Radius` from cursor distance.
- **`rayleigh_taylor` `Perturbation` triggers a reset:** `atwood`, `gravity`, `viscosity`, and `diffusion` update live.
- **`izhikevich_network` presets keep `Seed` and `Time Scale`:** change `Seed` after picking a preset for a fresh network; canvas clicks only hit neurons inside the `10×10` grid.

## 8. Related Documentation

- Simulation references: [fpu_chain](../sims-en/fpu_chain.md) · [quantum_walk](../sims-en/quantum_walk.md) · [maxwell_2d](../sims-en/maxwell_2d.md) · [orbital_resonance](../sims-en/orbital_resonance.md) · [rayleigh_taylor](../sims-en/rayleigh_taylor.md) · [izhikevich_network](../sims-en/izhikevich_network.md)
- Exercises: [Newest Simulations exercises](../exercises-en/new-simulations.md)
- Guides: [Aether User Guide](../user-guide.md) · [Guided Tour](../guided-tour.md) · [Simulations Reference](../simulations.md)
