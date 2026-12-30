# Aether — Practice Exercises (English)

A set of hands-on **practice exercises** for the **Aether** computational physics studio (Rust → WebAssembly, 89 simulations). Each topic file groups exercises into three levels — **Level 1** (core concepts), **Level 2** (guided application with specific presets and parameters), and **Level 3** (extension and open-ended investigation) — and references the simulation IDs, presets, sliders, and HUD metrics used in the studio.

Related documentation:
- [Aether User Guide](../user-guide.md) — interface, keyboard shortcuts, canvas interaction, Lab Notebook, and export/import tools.
- [Topic Tutorials (English)](../tutorials-en/README.md) — guided walkthroughs by physics domain before attempting exercises.
- [Simulation Guides (English)](../sims-en/README.md) — governing equations, parameters, metrics, and guided experiments for every simulation.
- [Slime Mold Special](../slime-mold.md) — biology, mathematical model, and interactive labs for `slime_mold`.

---

## Exercise files

| File | Topics | Key related sims |
|---|---|---|
| [mechanics.md](mechanics.md) | Classical mechanics, rigid bodies & FPU chain | `pendulum`, `double_pendulum`, `coupled_pendulums`, `elastic_beam`, `cloth`, `rigid_body`, `fpu_chain` |
| [chaos.md](chaos.md) | Chaos & nonlinear dynamics | `double_pendulum`, `chaos_map`, `lorenz`, `billiards`, `magnetic_pendulum`, `chua_circuit`, `fractal` |
| [waves_optics.md](waves_optics.md) | Waves, optics & solitons | `wave`, `chladni`, `rayoptics`, `fourier_optics`, `soliton`, `sine_gordon`, `seismic` |
| [quantum.md](quantum.md) | Quantum walks, quantum & atomic physics | `quantum`, `quantum_walk`, `hydrogen`, `gpe`, `bloch` |
| [fluids_thermo.md](fluids_thermo.md) | Fluids, aerodynamics & thermal physics | `fluid`, `sph`, `airfoil`, `vortex`, `kelvin_helmholtz`, `ocean_wave`, `shock_tube`, `rayleigh_benard`, `porous_flow`, `heat_flow`, `heat_engine` |
| [electromagnetism.md](electromagnetism.md) | Electromagnetism, plasma & spin waves | `electrostatic`, `em_wave`, `maxwell_2d`, `plasma`, `plasma_pic`, `mhd`, `spin_wave` |
| [statistical.md](statistical.md) | Statistical physics & materials | `ising`, `ising_3d`, `molecular_dynamics`, `hard_disks`, `percolation`, `brownian`, `galton`, `sandpile`, `phonon_lattice`, `crystal_growth`, `cahn_hilliard`, `quasicrystal` |
| [biology.md](biology.md) | Biology, patterns & complex systems | `reaction`, `turing`, `bz_reaction`, `fitzhugh_nagumo`, `izhikevich_network`, `hopfield`, `boids`, `lenia`, `kuramoto`, `lotka_volterra`, `epidemic`, `dla`, `physarum`, `slime_mold` |
| [astronomy.md](astronomy.md) | Astronomy, gravity & relativity | `nbody`, `three_body`, `orbital3d`, `precession`, `blackhole`, `grav_wave`, `relativity`, `spiral_galaxy` |
| [applied_math.md](applied_math.md) | Applied math, cellular automata & geophysics | `celauto`, `traffic`, `erosion`, `wildfire`, `falling_sand`, `fractal`, `mandelbulb`, `raymarch3d`, `quasicrystal` |
| [new-simulations.md](new-simulations.md) | Six newest simulations: FPU chain, quantum walk, 2D Maxwell FDTD, orbital resonances, Rayleigh–Taylor & Izhikevich network | `fpu_chain`, `quantum_walk`, `maxwell_2d`, `orbital_resonance`, `rayleigh_taylor`, `izhikevich_network` |
| [slime_mold.md](slime_mold.md) | *Physarum polycephalum* slime mold special | `slime_mold` |

---

## How to use these exercises

### High-school students
- Start with **Level 1** exercises to build intuition for visible phenomena (pendulums, waves, interference, ray optics, flocking, epidemic spread).
- Open the linked simulation from the [Simulation Guides](../sims-en/README.md), choose the suggested preset, observe the motion, and write down a prediction before reading the answer.
- After each exercise, change exactly one slider and predict the outcome before running the simulation again.

### University & engineering students
- Work sequentially through **Level 1 → Level 2 → Level 3**, comparing the governing equations in the simulation guides with live HUD measurements.
- Use telemetry plots, CSV/PNG export, or Lab Notebook snapshots to compare parameter sets and verify scaling laws, energy conservation, or phase transitions.
- For chaotic and stochastic exercises, repeat runs with different seeds to separate statistical trends from fluctuations.

### Teachers & instructors
- Use a topic file as a ready-made lab worksheet or group activity; link directly to the matching `sims-en/<id>.md` page and exercise file for a lesson.
- For inquiry-based assessments, hide the **Answer** section so students derive conclusions from the simulation itself.
- Collect screenshots, exported CSV data, or Aether state JSON files alongside student write-ups to assess both exploration and analysis.

---

## Conventions
- Every exercise includes a **Question**, **Guided steps** (simulation name, ID, preset, sliders, and HUD metrics), and an **Answer** (physics explanation and expected observation).
- Simulation IDs in the table refer to detail pages indexed in [docs/sims-en/README.md](../sims-en/README.md); if you are new to Aether, begin with [docs/user-guide.md](../user-guide.md) and [docs/tutorials-en/README.md](../tutorials-en/README.md).
- The Vietnamese counterpart of this collection lives in [docs/bai-tap-vi/README.md](../bai-tap-vi/README.md).
