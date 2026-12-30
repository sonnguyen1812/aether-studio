# Aether Concept Map

A cross-cutting map of all 89 registered simulations in [`physics-catalog.md`](physics-catalog.md), grouped by shared mathematical structure and physical principles rather than UI category. Core entries live in [`simulations.md`](simulations.md); extended entries in [`simulations-extended.md`](simulations-extended.md).

## High-Level Dependency Tree

```text
Aether Computational Physics (89 sims)
├── 1. Waves & PDEs (hyperbolic / dispersive / coherent propagation)
│   ├── Linear & coupled waves: wave, em_wave, maxwell_2d, seismic, chladni, ocean_wave, grav_wave, relativity
│   ├── Nonlinear solitons & condensates: soliton, sine_gordon, gpe, spin_wave
│   └── Quantum & optical waves: quantum, bloch, quantum_walk, hydrogen, fourier_optics, rayoptics, quasicrystal, blackhole
├── 2. Nonlinear Dynamics & Chaos (stretch-fold, bifurcations, integrability)
│   ├── Low-D ODEs & discrete maps: lorenz, rossler_attractor, chua_circuit, pendulum, double_pendulum, chaos_map, lotka_volterra
│   └── Hamiltonian & lattice chaos: billiards, magnetic_pendulum, rigid_body, fpu_chain, coupled_pendulums, phonon_lattice
├── 3. Conservation Laws, Mechanics & Continua (action, momentum, energy, mass)
│   ├── Gravitational & orbital mechanics: nbody, three_body, orbital3d, orbital_resonance, precession, spiral_galaxy
│   └── Elasticity, fluids & thermo: cloth, elastic_beam, fluid, sph, shock_tube, vortex, kelvin_helmholtz, airfoil, porous_flow, heat_engine
├── 4. Fields & Potential Theory (Poisson / Maxwell / advection-diffusion)
│   ├── Electrostatics & plasma: electrostatic, plasma, plasma_pic, mhd
│   └── Buoyancy & transport fields: heat_flow, rayleigh_benard, rayleigh_taylor
├── 5. Statistical Mechanics & Stochasticity (detailed balance, criticality, noise)
│   ├── Lattice spin & critical models: ising, ising_3d, sandpile, percolation
│   └── Particle kinetics & noise: hard_disks, molecular_dynamics, brownian, stochastic_resonance, galton
├── 6. Reaction–Diffusion, Patterns & Emergence (symmetry breaking, self-organization)
│   ├── Pattern PDEs & growth: reaction, turing, bz_reaction, fitzhugh_nagumo, cahn_hilliard, crystal_growth, dla, erosion
│   └── Continuous/discrete emergence & fractals: lenia, celauto, falling_sand, phyllotaxis, fractal, mandelbulb, raymarch3d
├── 7. Networks, Agents & Collective Behavior (order parameters, excitable graphs)
│   ├── Flocking, slime & synchrony: boids, physarum, slime_mold, kuramoto, izhikevich_network, hopfield
│   └── Spatial spreading & transport CAs: epidemic, traffic, wildfire
└── 8. Numerical Methods & Computational Backbone (shared discretizations)
    ├── Symplectic & high-order ODEs: leapfrog/Verlet, RK4, Boris pusher, variational tangents
    ├── Grid, spectral & particle PDEs: FDTD, finite-difference, LBM, SOR, split-step FFT, SPH, PIC
    └── Stochastic, graph & raymarch kernels: Metropolis MC, union-find, CA stencils, SDF sphere tracing
```

## Thematic Clusters & Doc Cross-Links

### 1. Waves & PDEs
- **Shared core**: Wave equation, dispersion relations ($\omega(k)$), reflection/interference, unitary/energy-preserving evolution.
- **Linear & macroscopic waves**: `wave` (2D scalar), `em_wave` & `maxwell_2d` (Yee FDTD), `seismic` (P–SV elastic), `chladni` (plate eigenmodes), `ocean_wave` (Stokes/Gerstner), `grav_wave` (quadrupole chirp), `relativity` (Doppler wavefronts).
- **Dispersive & nonlinear waves**: `soliton` (KdV), `sine_gordon` (kinks/breathers), `gpe` (Gross–Pitaevskii), `spin_wave` (LLG magnons).
- **Quantum & optics**: `quantum` (2D Schrödinger), `bloch` (lattice Bloch oscillations), `quantum_walk` (discrete coin–shift), `hydrogen` (analytic orbitals), `fourier_optics` (FFT diffraction), `rayoptics` (geometric Snell), `quasicrystal` (n-fold diffraction), `blackhole` (Schwarzschild ray bending).
- **Cross-links**: [`tutorials-en/quantum_waves.md`](tutorials-en/quantum_waves.md), [`tutorials-en/fields_optics.md`](tutorials-en/fields_optics.md), [`so-sanh/song-luong-tu-vi.md`](so-sanh/song-luong-tu-vi.md), [`quantum-walk-vi.md`](quantum-walk-vi.md).

### 2. Nonlinear Dynamics & Chaos
- **Shared core**: Positive Lyapunov exponents, phase-space volume contraction, period-doubling bifurcations, sensitive dependence, recurrence.
- **Attractors & maps**: `lorenz`, `rossler_attractor`, `chua_circuit`, `chaos_map` (logistic, Hénon, standard, tent), `pendulum`, `double_pendulum`, `lotka_volterra` (neutral closed orbits).
- **Conservative & geometric chaos**: `billiards` (elastic reflections), `magnetic_pendulum` (fractal basins), `rigid_body` (Dzhanibekov flip), `fpu_chain` (Fermi–Pasta–Ulam recurrence), `coupled_pendulums`, `phonon_lattice` (linear dispersion limit).
- **Cross-links**: [`tutorials-en/chaos.md`](tutorials-en/chaos.md), [`chuyen-sau/hon-loan-va-hap-dan-vi.md`](chuyen-sau/hon-loan-va-hap-dan-vi.md), [`fpu-chain-vi.md`](fpu-chain-vi.md), [`so-sanh/co-hoc-hon-loan-vi.md`](so-sanh/co-hoc-hon-loan-vi.md).

### 3. Conservation Laws, Mechanics & Continua
- **Shared core**: Symplectic/Hamiltonian energy invariants, momentum exchange, mass/enthalpy balance, constitutive laws.
- **Gravity & orbits**: `nbody` (Barnes–Hut), `three_body` (choreographies), `orbital3d`, `orbital_resonance` (restricted 3-body), `precession` ($1/r^4$ advance), `spiral_galaxy` (Lin–Shu density wave).
- **Solids & fluids**: `cloth` (spring mesh), `elastic_beam` (elastica), `fluid` (D2Q9 LBM), `sph` (smoothed particles), `shock_tube` (Euler HLL), `vortex` & `kelvin_helmholtz` (point-vortex Hamiltonian), `airfoil` (conformal Joukowski), `porous_flow` (Darcy), `heat_engine` (thermodynamic cycle).
- **Cross-links**: [`tutorials-en/mechanics.md`](tutorials-en/mechanics.md), [`tutorials-en/fluids.md`](tutorials-en/fluids.md), [`tutorials-en/astronomy.md`](tutorials-en/astronomy.md), [`chuyen-sau/thien-van-va-trong-luc-vi.md`](chuyen-sau/thien-van-va-trong-luc-vi.md).

### 4. Fields & Potential Theory
- **Shared core**: Scalar/vector potentials, Poisson/Laplace inversion, Lorentz/induction coupling, buoyancy-driven advection-diffusion.
- **Electrostatics & plasma**: `electrostatic` (Poisson/Laplace), `plasma` (Boris Lorentz drift), `plasma_pic` (electrostatic PIC), `mhd` (vorticity–flux plasma).
- **Transport & convection fields**: `heat_flow` (heterogeneous diffusion), `rayleigh_benard` (Boussinesq rolls), `rayleigh_taylor` (variable-density vorticity–density roll-up).
- **Cross-links**: [`chuyen-sau/dien-tu-va-plasma-vi.md`](chuyen-sau/dien-tu-va-plasma-vi.md), [`chuyen-sau/chat-long-va-bat-on-dinh-vi.md`](chuyen-sau/chat-long-va-bat-on-dinh-vi.md), [`so-sanh/chat-long-dien-tu-vi.md`](so-sanh/chat-long-dien-tu-vi.md).

### 5. Statistical Mechanics & Stochasticity
- **Shared core**: Microstate ensembles, detailed balance, free-energy / order-parameter transitions, fluctuation–dissipation, diffusion scaling.
- **Spin & critical systems**: `ising` (2D Metropolis/Wolff/Kawasaki), `ising_3d`, `sandpile` (self-organized criticality), `percolation` (union-find clusters).
- **Kinetics & noise**: `hard_disks` (Maxwell–Boltzmann), `molecular_dynamics` (Lennard-Jones), `brownian` (Langevin MSD), `stochastic_resonance` (double-well noise), `galton` (binomial/Monte Carlo).
- **Cross-links**: [`tutorials-en/materials_stats.md`](tutorials-en/materials_stats.md), [`chuyen-sau/vat-ly-thong-ke-va-vat-lieu-vi.md`](chuyen-sau/vat-ly-thong-ke-va-vat-lieu-vi.md), [`so-sanh/thong-ke-sinh-hoc-thien-van-vi.md`](so-sanh/thong-ke-sinh-hoc-thien-van-vi.md).

### 6. Reaction–Diffusion, Patterns & Emergence
- **Shared core**: Activator–inhibitor symmetry breaking, excitable wavefronts, anisotropic/diffusion-limited growth, self-similar iteration.
- **PDE patterns & growth**: `reaction` (Gray–Scott & excitable), `turing` (Gierer–Meinhardt), `bz_reaction` (Oregonator), `fitzhugh_nagumo` (nerve tissue), `cahn_hilliard` (spinodal coarsening), `crystal_growth` (dendrites), `dla` (aggregation), `erosion` (hydraulic carving).
- **Discrete emergence & fractals**: `lenia` (continuous CA), `celauto` (Life/Rule 110/Wireworld), `falling_sand`, `phyllotaxis` (golden angle), `fractal`, `mandelbulb`, `raymarch3d`.
- **Cross-links**: [`tutorials-en/biology_emergence.md`](tutorials-en/biology_emergence.md), [`physics.md`](physics.md), [`chuyen-sau/sinh-hoc-va-he-phuc-hop-vi.md`](chuyen-sau/sinh-hoc-va-he-phuc-hop-vi.md).

### 7. Networks, Agents & Collective Behavior
- **Shared core**: Local interaction rules, order parameters, associative energy landscapes, threshold/contagion dynamics.
- **Agents & networks**: `boids` (Reynolds polarization), `physarum` & `slime_mold` (chemotaxis + Tero–Nakagaki flow), `kuramoto` (phase locking), `izhikevich_network` (spiking), `hopfield` (Hebbian energy descent).
- **Spatial spreading**: `epidemic` (SIR/SEIR), `traffic` (Nagel–Schreckenberg jams), `wildfire` (percolation-like spread).
- **Cross-links**: [`slime-mold.md`](slime-mold.md), [`slime-mold-math-notes.md`](slime-mold-math-notes.md), [`tutorials-en/slime_mold.md`](tutorials-en/slime_mold.md).

### 8. Numerical Methods Backbone
- **ODE & symplectic integrators**: Leapfrog/Verlet (`nbody`, `three_body`, `orbital3d`, `cloth`, `fpu_chain`), Boris pusher (`plasma`, `plasma_pic`), RK4 + variational tangent (`lorenz`, `rossler_attractor`, `pendulum`).
- **Grid, spectral & particle PDEs**: FDTD (`maxwell_2d`, `em_wave`, `seismic`), 5-point FD (`wave`, `reaction`, `turing`, `fitzhugh_nagumo`), LBM (`fluid`), SPH (`sph`), split-step FFT (`quantum`, `bloch`, `fourier_optics`), SOR (`electrostatic`), HLL (`shock_tube`), spectral Poisson (`mhd`).
- **Stochastic, CA & raymarch kernels**: Metropolis MC (`ising`, `ising_3d`, `hard_disks`, `molecular_dynamics`), union-find (`percolation`), CA stencils (`celauto`, `falling_sand`, `sandpile`), SDF sphere tracing (`mandelbulb`, `raymarch3d`, `fractal`).
- **Cross-links**: [`numerical-methods.md`](numerical-methods.md), [`validation-catalog.md`](validation-catalog.md), [`benchmarks.md`](benchmarks.md), [`reading-visuals.md`](reading-visuals.md), [`glossary.md`](glossary.md).

## Cross-Cutting Bridges

- **FDTD / wave-in-box bridge**: `wave`, `em_wave`, `maxwell_2d`, `seismic`, `chladni` (eigenmodes, CFL bounds, boundary reflections).
- **Diffusion–advection bridge**: `heat_flow`, `reaction`, `turing`, `rayleigh_benard`, `rayleigh_taylor`, `cahn_hilliard` (Laplacian + source/drift).
- **Discrete ↔ continuum bridge**: `celauto`/`falling_sand` vs `fluid`/`sph`; `ising`/`sandpile` vs `brownian`/`percolation`; `vortex`/`kelvin_helmholtz` vs `fluid`.
- **Mean-field & chaos bridge**: `kuramoto`, `boids`, `hopfield`, `izhikevich_network`, `lotka_volterra` (order parameters, coupling graphs, bifurcations).
