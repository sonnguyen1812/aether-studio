# Aether — Topic Tutorials (English)

A set of **topic-based tutorials** for the **Aether** computational physics studio (89 simulations, Rust → WebAssembly engine). Each tutorial walks through a group of simulations in the same field, suggests an exploration order, and highlights the phenomena and parameters worth watching.

Related documentation:
- [Aether User Guide](../user-guide.md) — interface, keyboard shortcuts, canvas interaction, Lab Notebook, and export/import.
- [Simulation Guides (English)](../sims-en/README.md) — a dedicated page for every simulation: governing equations, parameters, metrics, and guided experiments.

---

## 1. Tutorial list

### [mechanics.md](mechanics.md) — Classical Mechanics & Rigid Bodies
- **Topics:** pendulums, coupled oscillations, large-deflection elastic beams, mass-spring cloth, the nonlinear FPU chain, and torque-free rigid-body rotation (Dzhanibekov effect).
- **Related sims:** [pendulum](../sims-en/pendulum.md), [double_pendulum](../sims-en/double_pendulum.md), [coupled_pendulums](../sims-en/coupled_pendulums.md), [elastic_beam](../sims-en/elastic_beam.md), [fpu_chain](../sims-en/fpu_chain.md), [cloth](../sims-en/cloth.md), [rigid_body](../sims-en/rigid_body.md).

### [chaos.md](chaos.md) — Chaos & Strange Attractors
- **Topics:** sensitive dependence on initial conditions, discrete maps and bifurcation diagrams, strange attractors, chaotic billiards, the magnetic pendulum, and fractal worlds.
- **Related sims:** [chaos_map](../sims-en/chaos_map.md), [lorenz](../sims-en/lorenz.md), [double_pendulum](../sims-en/double_pendulum.md), [billiards](../sims-en/billiards.md), [magnetic_pendulum](../sims-en/magnetic_pendulum.md), [chua_circuit](../sims-en/chua_circuit.md), [rossler_attractor](../sims-en/rossler_attractor.md), [fractal](../sims-en/fractal.md), [mandelbulb](../sims-en/mandelbulb.md), [raymarch3d](../sims-en/raymarch3d.md).

### [quantum_waves.md](quantum_waves.md) — Quantum Mechanics & Nonlinear Waves
- **Topics:** Schrödinger wave packets, quantum walks, Bose–Einstein condensates, Bloch oscillations, hydrogen atom orbitals, and nonlinear waves (solitons).
- **Related sims:** [quantum](../sims-en/quantum.md), [quantum_walk](../sims-en/quantum_walk.md), [gpe](../sims-en/gpe.md), [bloch](../sims-en/bloch.md), [hydrogen](../sims-en/hydrogen.md), [wave](../sims-en/wave.md), [soliton](../sims-en/soliton.md), [sine_gordon](../sims-en/sine_gordon.md).

### [fluids.md](fluids.md) — Fluids & Aerodynamics
- **Topics:** lattice Boltzmann flow (LBM), SPH fluid particles, Joukowski airfoil flow, point vortices, Kelvin–Helmholtz instability, ocean waves, thermal convection, and the Euler shock tube.
- **Related sims:** [fluid](../sims-en/fluid.md), [sph](../sims-en/sph.md), [airfoil](../sims-en/airfoil.md), [vortex](../sims-en/vortex.md), [kelvin_helmholtz](../sims-en/kelvin_helmholtz.md), [ocean_wave](../sims-en/ocean_wave.md), [shock_tube](../sims-en/shock_tube.md), [rayleigh_benard](../sims-en/rayleigh_benard.md), [rayleigh_taylor](../sims-en/rayleigh_taylor.md), [porous_flow](../sims-en/porous_flow.md).

### [biology_emergence.md](biology_emergence.md) — Biology, Patterns & Complex Systems
- **Topics:** self-organization and emergent behavior: reaction–diffusion, Turing patterns, excitable neurons, flocking, continuous cellular automata, and biological networks.
- **Related sims:** [reaction](../sims-en/reaction.md), [turing](../sims-en/turing.md), [bz_reaction](../sims-en/bz_reaction.md), [fitzhugh_nagumo](../sims-en/fitzhugh_nagumo.md), [izhikevich_network](../sims-en/izhikevich_network.md), [hopfield](../sims-en/hopfield.md), [boids](../sims-en/boids.md), [lenia](../sims-en/lenia.md), [kuramoto](../sims-en/kuramoto.md), [lotka_volterra](../sims-en/lotka_volterra.md), [epidemic](../sims-en/epidemic.md), [phyllotaxis](../sims-en/phyllotaxis.md), [dla](../sims-en/dla.md), [celauto](../sims-en/celauto.md).

### [astronomy.md](astronomy.md) — Astronomy, Gravity & Relativity
- **Topics:** N-body gravity, the three-body problem, 3D orbital mechanics, perihelion precession, black-hole lensing, gravitational waves, and relativistic effects.
- **Related sims:** [nbody](../sims-en/nbody.md), [three_body](../sims-en/three_body.md), [orbital3d](../sims-en/orbital3d.md), [orbital_resonance](../sims-en/orbital_resonance.md), [precession](../sims-en/precession.md), [blackhole](../sims-en/blackhole.md), [grav_wave](../sims-en/grav_wave.md), [relativity](../sims-en/relativity.md), [spiral_galaxy](../sims-en/spiral_galaxy.md).

### [materials_stats.md](materials_stats.md) — Materials, Statistical Physics & Thermodynamics
- **Topics:** material structure and statistical physics: crystal growth, Cahn–Hilliard phase separation, phonons, quasicrystals, Ising models, molecular dynamics, heat transfer, and stochastic processes.
- **Related sims:** [crystal_growth](../sims-en/crystal_growth.md), [cahn_hilliard](../sims-en/cahn_hilliard.md), [phonon_lattice](../sims-en/phonon_lattice.md), [quasicrystal](../sims-en/quasicrystal.md), [ising](../sims-en/ising.md), [ising_3d](../sims-en/ising_3d.md), [molecular_dynamics](../sims-en/molecular_dynamics.md), [hard_disks](../sims-en/hard_disks.md), [heat_flow](../sims-en/heat_flow.md), [heat_engine](../sims-en/heat_engine.md), [brownian](../sims-en/brownian.md), [galton](../sims-en/galton.md), [sandpile](../sims-en/sandpile.md), [percolation](../sims-en/percolation.md), [stochastic_resonance](../sims-en/stochastic_resonance.md).

### [fields_optics.md](fields_optics.md) — Electromagnetism, Optics & Plasma
- **Topics:** electric and magnetic fields, FDTD Maxwell waves, geometric and Fourier optics, Chladni plates, seismic waves, MHD, particle/PIC plasmas, and spin waves.
- **Related sims:** [electrostatic](../sims-en/electrostatic.md), [maxwell_2d](../sims-en/maxwell_2d.md), [em_wave](../sims-en/em_wave.md), [rayoptics](../sims-en/rayoptics.md), [fourier_optics](../sims-en/fourier_optics.md), [chladni](../sims-en/chladni.md), [wave](../sims-en/wave.md), [seismic](../sims-en/seismic.md), [mhd](../sims-en/mhd.md), [plasma](../sims-en/plasma.md), [plasma_pic](../sims-en/plasma_pic.md), [spin_wave](../sims-en/spin_wave.md).

### [slime_mold.md](slime_mold.md) — *Physarum polycephalum* Slime Mold Special
- **Topics:** a transport network without a brain: foraging, Tero–Nakagaki maze solving, shuttle streaming, and memory/habituation.
- **Related sims:** [slime_mold](../sims-en/slime_mold.md), [physarum](../sims-en/physarum.md), [dla](../sims-en/dla.md), [reaction](../sims-en/reaction.md).

### [new-simulations.md](new-simulations.md) — Newly Added Simulations
- **Topics:** a guided tour of the simulations added to Aether beyond the original topic groups, with an exploration order and parameters and phenomena worth watching.
- **Related sims:** the newly added simulations covered in the tutorial (see the full catalog in [sims-en/README.md](../sims-en/README.md)).

---

## 2. Suggested learning order for newcomers

1. [mechanics.md](mechanics.md) — an intuitive mechanics foundation (pendulums, rigid bodies); start with [pendulum](../sims-en/pendulum.md) and [rigid_body](../sims-en/rigid_body.md).
2. [chaos.md](chaos.md) — move from the double pendulum to sensitive dependence on initial conditions; try [chaos_map](../sims-en/chaos_map.md) then [lorenz](../sims-en/lorenz.md).
3. [fields_optics.md](fields_optics.md) — easy-to-see waves, optics, and electromagnetism; try [wave](../sims-en/wave.md), [rayoptics](../sims-en/rayoptics.md), [em_wave](../sims-en/em_wave.md).
4. [fluids.md](fluids.md) — visualizing flow; try [fluid](../sims-en/fluid.md), [vortex](../sims-en/vortex.md), [airfoil](../sims-en/airfoil.md).
5. [quantum_waves.md](quantum_waves.md) — an introduction to quantum mechanics; try [quantum](../sims-en/quantum.md), [hydrogen](../sims-en/hydrogen.md), [gpe](../sims-en/gpe.md).
6. [materials_stats.md](materials_stats.md) — materials and statistical thermodynamics; try [ising](../sims-en/ising.md), [crystal_growth](../sims-en/crystal_growth.md), [molecular_dynamics](../sims-en/molecular_dynamics.md).
7. [astronomy.md](astronomy.md) — astronomical scales and relativity; try [orbital3d](../sims-en/orbital3d.md), [nbody](../sims-en/nbody.md), [blackhole](../sims-en/blackhole.md).
8. [biology_emergence.md](biology_emergence.md) — emergent behavior and pattern formation; try [boids](../sims-en/boids.md), [turing](../sims-en/turing.md), [lenia](../sims-en/lenia.md).
9. [slime_mold.md](slime_mold.md) — capstone special; start with the foraging-network preset in [slime_mold](../sims-en/slime_mold.md), then try [physarum](../sims-en/physarum.md).

> **Tip:** every simulation includes presets, parameter sliders, and a metrics table; use the Lab Notebook to save snapshots and export CSV/PNG. See also [user-guide.md](../user-guide.md) and [sims-en/README.md](../sims-en/README.md).

## 3. Short tracks by goal

- **Quick introduction:** [mechanics.md](mechanics.md) → [chaos.md](chaos.md) → [slime_mold.md](slime_mold.md).
- **Classical physics & engineering:** [mechanics.md](mechanics.md) → [fluids.md](fluids.md) → [fields_optics.md](fields_optics.md) → [materials_stats.md](materials_stats.md).
- **Complex systems & biology:** [biology_emergence.md](biology_emergence.md) → [chaos.md](chaos.md) → [slime_mold.md](slime_mold.md).
- **Universe & quantum:** [quantum_waves.md](quantum_waves.md) → [astronomy.md](astronomy.md) → [materials_stats.md](materials_stats.md).
- **Explore new simulations:** [new-simulations.md](new-simulations.md) — simulations added beyond the topic groups.
