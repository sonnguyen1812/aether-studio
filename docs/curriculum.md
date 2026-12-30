# Aether — 8-Week Self-Study Curriculum (Computational Physics)

> An 8-week self-study curriculum built around the **Aether** computational physics studio (Rust → WebAssembly, 89 simulations). Each week pairs one physics domain with a guided tutorial, 2–4 simulations/presets, 2–3 practice exercises, a mini-project deliverable, and checkpoint questions.

## Companion docs & weekly workflow

- **Getting started:** [User Guide](user-guide.md) · [Topic Tutorials](tutorials-en/README.md) · [Simulation Guides](sims-en/README.md) · [Practice Exercises](exercises-en/README.md).
- **Special topics & references:** [Slime Mold *Physarum polycephalum*](slime-mold.md) · [FPU Nonlinear Chain](fpu-chain-vi.md) · [Quantum Walk](quantum-walk-vi.md) · [Experiments](experiments.md) · [Glossary](glossary.md).
- **Vietnamese mirror & source indexes:** [Lộ trình tự học 8 tuần (VI)](lo-trinh-hoc-tap-vi.md) · [Sims VI](sims-vi/README.md) · [Exercises VI](bai-tap-vi/README.md).
- **Weekly routine:**
  1. Read the assigned tutorial and the **Phenomena & Explanation** panel for each simulation.
  2. Run the listed presets, change **one parameter at a time**, record HUD metrics, and save CSV/PNG snapshots to the **Lab Notebook**.
  3. Complete the 2–3 assigned exercises, predicting the outcome before checking the answer.
  4. Produce the weekly mini-project (short write-up with plots/CSV evidence) and answer the checkpoint questions.

## 8-Week Overview

| Week | Topic | Core Tutorial | Core Exercises |
|---|---|---|---|
| 1 | Mechanics & Chaos | [mechanics](tutorials-en/mechanics.md), [chaos](tutorials-en/chaos.md) | [mechanics](exercises-en/mechanics.md), [chaos](exercises-en/chaos.md) |
| 2 | Waves, Optics & Solitons | [quantum_waves](tutorials-en/quantum_waves.md), [fields_optics](tutorials-en/fields_optics.md) | [waves_optics](exercises-en/waves_optics.md) |
| 3 | Fluids, Aerodynamics & Thermo | [fluids](tutorials-en/fluids.md) | [fluids_thermo](exercises-en/fluids_thermo.md) |
| 4 | EM, Field Optics & Plasma | [fields_optics](tutorials-en/fields_optics.md) | [electromagnetism](exercises-en/electromagnetism.md) |
| 5 | Quantum Mechanics | [quantum_waves](tutorials-en/quantum_waves.md) | [quantum](exercises-en/quantum.md) |
| 6 | Statistical Physics & Materials | [materials_stats](tutorials-en/materials_stats.md) | [statistical](exercises-en/statistical.md) |
| 7 | Biology, Complex Systems & Slime Mold | [slime_mold](tutorials-en/slime_mold.md), [biology_emergence](tutorials-en/biology_emergence.md) | [slime_mold](exercises-en/slime_mold.md), [biology](exercises-en/biology.md) |
| 8 | Astronomy, Relativity & Applied Math | [astronomy](tutorials-en/astronomy.md), [mechanics](tutorials-en/mechanics.md) | [astronomy](exercises-en/astronomy.md), [applied_math](exercises-en/applied_math.md) |

---

## Week 1 — Mechanics & Chaos

- **Goals:** Distinguish periodic motion, the separatrix, and deterministic chaos; understand energy conservation, Lyapunov sensitivity, bifurcation diagrams, and 3D rigid-body dynamics.
- **Simulations & presets:**
  - [`double_pendulum`](sims-en/double_pendulum.md) (`chaotic`, `near_separatrix`) · [`rigid_body`](sims-en/rigid_body.md) (`dzhanibekov`, `stable_spin`)
  - [`chaos_map`](sims-en/chaos_map.md) (`logistic_bifurcation`, `period_doubling`, `chaos_windows`) · [`lorenz`](sims-en/lorenz.md) (`lorenz_classic`, `rossler_spiral`)
- **Tutorial:** [mechanics.md](tutorials-en/mechanics.md) (Lessons 1–2) and [chaos.md](tutorials-en/chaos.md) (Lessons 1–3).
- **Exercises:** [mechanics.md](exercises-en/mechanics.md) (Exercises 1, 2, 7) and [chaos.md](exercises-en/chaos.md) (Exercises 1.1, 2.1).
- **Mini-project / deliverable:** Export CSV `Energy` and `Rotational energy` at `damping = 0` for `double_pendulum` (`chaotic`) and `rigid_body` (`dzhanibekov`) to verify conservation; record divergence/`Lyapunov λ` in `lorenz` and map periodic windows in `chaos_map` with screenshots.
- **Checkpoint questions:**
  1. Why does a chaotic system (`λ > 0`) still conserve energy when `damping = 0`?
  2. Why is rotation about the intermediate principal axis `I₂` unstable in the Dzhanibekov effect?
  3. What mechanism triggers the period-2 bifurcation near `r = 3` in the logistic map?

## Week 2 — Waves, Optics & Solitons

- **Goals:** Relate `λ = c/f` to interference patterns; contrast Fraunhofer and Fresnel diffraction; trace Snell's law, thin lenses, and prism dispersion; explain soliton balance between nonlinearity and dispersion.
- **Simulations & presets:**
  - [`wave`](sims-en/wave.md) (`Double Slit`, `Standing Modes`) · [`fourier_optics`](sims-en/fourier_optics.md) (`Single Slit`, `Double Slit`, `Airy Disk`)
  - [`rayoptics`](sims-en/rayoptics.md) (`convex_lens`, `prism`) · [`soliton`](sims-en/soliton.md) (`Single Soliton`, `Two-Soliton Collision`)
- **Tutorial:** [quantum_waves.md](tutorials-en/quantum_waves.md) (Lessons 1, 3) and [fields_optics.md](tutorials-en/fields_optics.md) (Lesson 4).
- **Exercises:** [waves_optics.md](exercises-en/waves_optics.md) (Exercises 4, 8, 9, 12).
- **Mini-project / deliverable:** Tabulate `Wavelength` vs `frequency` in `wave` and `Central Width`/`First Minimum` vs `slit_width` in `fourier_optics`; measure `Focal Estimate` and `Dispersion Angle` in `rayoptics`; capture a `Two-Soliton Collision` kymograph showing elastic scattering (`Peaks = 2`, preserved `Max Amplitude`).
- **Checkpoint questions:**
  1. Why does increasing `slit_width` narrow the central diffraction peak while increasing `slit_separation` packs fringes closer?
  2. What balance sustains a KdV soliton, and why does a collision only shift phase?
  3. When do `propagate_z` and `wavelength` affect the `fourier_optics` pattern?

## Week 3 — Fluids, Aerodynamics & Thermodynamics

- **Goals:** Read Reynolds, Rayleigh, and Nusselt numbers, lift coefficient `Cl`, and thermal efficiency; identify vortex shedding, thermal convection, shock waves, and heat-engine cycles.
- **Simulations & presets:**
  - [`fluid`](sims-en/fluid.md) (`Karman Vortex Street`) · [`rayleigh_benard`](sims-en/rayleigh_benard.md) (`Conduction`, `Onset of Convection`, `Convection Rolls`)
  - [`airfoil`](sims-en/airfoil.md) (`Flat Plate`, `Cambered Wing`) · [`heat_engine`](sims-en/heat_engine.md) (`Carnot`, `Otto`) and [`shock_tube`](sims-en/shock_tube.md) (`Sod Shock Tube`)
- **Tutorial:** [fluids.md](tutorials-en/fluids.md) (Lessons 1, 3, 4, 5).
- **Exercises:** [fluids_thermo.md](exercises-en/fluids_thermo.md) (Exercises 3, 5, 7, 11).
- **Mini-project / deliverable:** Plot `Reynolds Re` and Karman vortex morphology across `Relaxation ω`; tabulate `Nusselt Number` vs `Ra` across `Ra_c ≈ 1708`; verify thin-airfoil scaling `Cl ≈ 2π sin α` in `airfoil` and compare `Carnot` vs `Otto` efficiencies.
- **Checkpoint questions:**
  1. Why is `Nu ≈ 1` below the convection threshold and `Nu > 1` above `Ra_c`?
  2. Why does a cambered wing (`camber > 0`) produce `Cl > 0` even at zero angle of attack?
  3. Why does the Carnot cycle achieve the maximum efficiency between `T_hot` and `T_cold`?

## Week 4 — Electromagnetism, Field Optics & Plasma

- **Goals:** Understand Poisson/Laplace electrostatics and Faraday shielding; 1D/2D Maxwell FDTD waves and dielectric reflection; Boris particle pushers and PIC plasma dynamics (Landau damping, two-stream instability).
- **Simulations & presets:**
  - [`electrostatic`](sims-en/electrostatic.md) (`capacitor`, `faraday_cage`) · [`em_wave`](sims-en/em_wave.md) (`Dielectric Slab`, `Impedance Mismatch`)
  - [`maxwell_2d`](sims-en/maxwell_2d.md) (`Double Slit Interference`, `Dielectric Lens`) · [`plasma_pic`](sims-en/plasma_pic.md) (`landau`, `two_stream`)
- **Tutorial:** [fields_optics.md](tutorials-en/fields_optics.md) (Lessons 1–3) and [quantum_waves.md](tutorials-en/quantum_waves.md) (Lesson 2).
- **Exercises:** [electromagnetism.md](exercises-en/electromagnetism.md) (Exercises 5, 7, 10, 11).
- **Mini-project / deliverable:** Measure `Solver Residual` and `Total Field Energy` vs `solver_iterations` in `faraday_cage`; check `Reflection` in `em_wave` against `(n−1)/(n+1)` across `n_dielectric`; compare `Field Energy` vs kinetic energy in `landau` (decay) and `two_stream` (growth).
- **Checkpoint questions:**
  1. How does a grounded Faraday cage enforce `φ = 0` and screen the exterior field?
  2. Where does wave energy go during collisionless Landau damping in `plasma_pic`?
  3. Why does `maxwell_2d` keep `div B residual` near zero?

## Week 5 — Quantum Mechanics

- **Goals:** Apply unitary evolution and norm conservation, Gaussian wave-packet spreading, barrier tunneling and resonant tunneling, hydrogen orbitals (`E_n`, `Nodes`), Bloch oscillations, and Bose–Einstein condensates.
- **Simulations & presets:**
  - [`quantum`](sims-en/quantum.md) (`Free Packet`, `Barrier Tunneling`, `Resonant Double Barrier`) · [`hydrogen`](sims-en/hydrogen.md) (`1s`, `2p`, `3d`)
  - [`bloch`](sims-en/bloch.md) (`Bloch Oscillation`, `Wannier-Stark Ladder`) · [`gpe`](sims-en/gpe.md) (`Vortex Lattice`)
- **Tutorial:** [quantum_waves.md](tutorials-en/quantum_waves.md) (Lesson 5); optional extension in [quantum-walk-vi.md](quantum-walk-vi.md) for `quantum_walk`.
- **Exercises:** [quantum.md](exercises-en/quantum.md) (Exercises 1.1, 1.2, 2.1, 2.5).
- **Mini-project / deliverable:** Sweep `barrier_height` and `barrier_width` in `quantum` to verify exponential suppression of `Transmitted` while `Norm ≈ 1.000000`; verify `Energy Eₙ = −13.6/n² eV` and `Nodes = n − 1` in `hydrogen`; confirm Bloch period `T_B = 2π/F` between `Bloch Oscillation` and `Wannier-Stark Ladder`.
- **Checkpoint questions:**
  1. Why does split-step Fourier preserve `Norm ⟨ψ|ψ⟩`?
  2. Why does `Resonant Double Barrier` transmit more than a single barrier of equal height?
  3. How does the vortex core change as nonlinearity `g` increases in `gpe`?

## Week 6 — Statistical Physics & Materials

- **Goals:** Measure phase transitions via `Cv`, `χ`, `Binder U4`, and magnetization; interpret the radial distribution function `g(r)`; track Cahn–Hilliard phase separation and coarsening; inspect quasicrystal diffraction.
- **Simulations & presets:**
  - [`ising`](sims-en/ising.md) (`critical`, `paramagnetic`, `wolff_critical`) · [`molecular_dynamics`](sims-en/molecular_dynamics.md) (`gas`, `liquid`, `crystal`)
  - [`cahn_hilliard`](sims-en/cahn_hilliard.md) (`spinodal`, `coarsening`) · [`quasicrystal`](sims-en/quasicrystal.md) (`Five-Fold`, `Diffraction Peaks`)
- **Tutorial:** [materials_stats.md](tutorials-en/materials_stats.md) (Lessons 1–2, 4).
- **Exercises:** [statistical.md](exercises-en/statistical.md) (Exercises 1, 2, 8, 12).
- **Mini-project / deliverable:** Plot `|Magnetization|`, `Cv`, and `χ` near `T_c = 2.269` in `ising` (reset between temperatures); compare `g(r)` peaks for gas, liquid, and crystal in `molecular_dynamics`; track decreasing `Free Energy` and `Domain Count` in `cahn_hilliard`; save the 5-fold FFT Bragg pattern in `quasicrystal`.
- **Checkpoint questions:**
  1. Why does a liquid show sharp `g(r)` peaks without long-range positional order?
  2. Why is `Mean Composition` conserved during Cahn–Hilliard coarsening?
  3. Why can a quasicrystal show 5-fold symmetry while periodic crystals cannot?

## Week 7 — Biology, Complex Systems & Slime Mold Highlight

- **Goals:** Understand self-organization from local rules: *Physarum polycephalum* chemotaxis, Tero–Nakagaki maze solving, Kuramoto-synchronized shuttle streaming, and habituation/anticipation; compare with Boids flocking and Turing patterns.
- **Simulations & presets (slime mold highlight):**
  - [`slime_mold`](sims-en/slime_mold.md) (`Foraging Network`/`foraging_network`, `Maze Shortest Path`/`maze`, `Shuttle Streaming`/`shuttle`, `Habituation & Memory`/`habituation`)
  - [`physarum`](sims-en/physarum.md) (`network`, `aggregation`, `swirl`) · [`boids`](sims-en/boids.md) (`murmuration`, `split`) · [`turing`](sims-en/turing.md) (`spots`, `stripes`)
- **Tutorial:** [slime_mold.md](tutorials-en/slime_mold.md) (Levels 1–5) and [biology_emergence.md](tutorials-en/biology_emergence.md) (Lessons 1–3); see also [slime-mold.md](slime-mold.md) and [slime-mold-lab.md](slime-mold-lab.md).
- **Exercises:** [slime_mold.md](exercises-en/slime_mold.md) (Exercises 4, 5, 11) and [biology.md](exercises-en/biology.md) (Exercises 2, 5, 6).
- **Mini-project / deliverable (slime mold capstone):** Benchmark `slime_mold` `maze` across `flow_gamma` (`1.0`, `1.8`, `2.5`) and `mortality` (`0.05`, `0.35`, `0.80`), logging `Active Veins` and `Path Length` at steps 30–600; trace `Flow Reversal` and `Sync Order` in `shuttle`; record `Habituation` and the `Anticipation` peak in `habituation`; compare with `physarum` PTS metrics (`Heading Entropy`, `Total Trail Mass`).
- **Checkpoint questions:**
  1. Why does `flow_gamma > 1` drive selective pruning between strong and weak veins?
  2. Why does `Flow Reversal` alternate sign while `Sync Order` rises in `shuttle`?
  3. How do `Habituation` and `Anticipation` evolve during periodic salt removal in `memory` mode?

## Week 8 — Astronomy, Relativity & Applied Math

- **Goals:** Understand symplectic energy conservation, the three-body problem, black-hole lensing, gravitational-wave chirps, and discrete/lattice models for traffic, cellular automata, and fractals.
- **Simulations & presets:**
  - [`orbital3d`](sims-en/orbital3d.md) (`Solar System 3D`, `Trojan Asteroids`) · [`three_body`](sims-en/three_body.md) (`Figure-Eight Choreography`, `Pythagorean Problem`)
  - [`blackhole`](sims-en/blackhole.md) (`Einstein Ring`, `Accretion Disk`) · [`grav_wave`](sims-en/grav_wave.md) (`Chirp`)
  - Applied math: [`traffic`](sims-en/traffic.md) (`Free Flow`, `Critical Density`, `Traffic Jam`) · [`celauto`](sims-en/celauto.md) (`Gosper Glider Gun`, `Pulsar`)
- **Tutorial:** [astronomy.md](tutorials-en/astronomy.md) (Lessons 1, 4–5) and [mechanics.md](tutorials-en/mechanics.md) (Lesson 5: `traffic`, `celauto`).
- **Exercises:** [astronomy.md](exercises-en/astronomy.md) (Exercises 2, 9, 11) and [applied_math.md](exercises-en/applied_math.md) (Exercises 1, 7).
- **Mini-project / deliverable:** Measure `Shadow Radius` vs `Mass` and the Einstein ring in `blackhole`; track `GW Frequency` and `Strain Amplitude` in `grav_wave` (`Chirp`); plot the fundamental diagram (`Flow` vs `Density`) across the three `traffic` presets and explain phantom jams; archive a `celauto` or `fractal` capture.
- **Checkpoint questions:**
  1. Why does `Figure-Eight Choreography` maintain `Energy ≈ 1` and `Momentum ≈ 0`?
  2. Why does black-hole `Shadow Radius` scale linearly with mass while the Einstein ring scales as `√M`?
  3. Why does `traffic` `Flow` peak at intermediate density and drop in a jam?

---

## Completion & assessment

- **Weekly portfolio:** Submit a one-page note per week with goals, presets run, 2–3 HUD metrics backed by CSV/PNG evidence, and physical interpretation.
- **Passing bar:** Explain the governing equations, predict one-parameter trends correctly, and answer checkpoint questions for at least 6 of 8 weeks.
- **Capstone extension (optional):** Expand one topic (e.g., `slime_mold`, `lorenz`, or `ising`) into a short 2–3 page investigation using exported Aether telemetry.
