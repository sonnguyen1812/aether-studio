# Aether — Computational Physics & Chaos Studio

A zero-dependency Rust workspace and browser studio for exploring computational physics in real time. The simulation engine is pure safe Rust with no external crates, compiled both natively (CLI and HTTP server) and to `wasm32-unknown-unknown` for the browser via a small C ABI. The browser studio is vanilla ES modules with Canvas2D rendering, a dark instrument theme, an Archive Paper light theme, offline service-worker caching, and self-hosted fonts.

## Architecture

- **`crates/aether-core`** — Pure safe Rust simulation engine (zero external crates):
  - `math/`: `Vec2`, `Vec3`, seeded `Rng`, RK4 / Velocity Verlet / symplectic leapfrog integrators, radix-2 1D/2D FFT, value noise and fBm.
  - `engine/`: `Simulation` trait, `SimMeta` / `ParamSpec` / `PresetSpec` metadata, `DrawList` flat `f32` geometry buffer, 12 scientific colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`), `AetherEngine` facade, and JSON metadata/metrics serializers.
  - `sims/`: 89 registered simulations (all implemented), listed below.
- **`crates/aether-wasm`** — `cdylib` built for `wasm32-unknown-unknown`. Exposes a C ABI over a single global `Mutex<AetherEngine>` that writes RGBA pixels or `DrawList` float buffers directly into WASM linear memory; strings pass through a 4096-byte scratch buffer. No `wasm-bindgen`.
- **`crates/aether-cli`** — Native CLI for metadata inspection, headless runs, benchmarks, convergence studies, preset reports, validation, fuzzing, gallery generation, and PPM frame export.
- **`crates/aether-server`** — Zero-dependency HTTP/1.1 server serving `web/` and `.audit/credit_latest.json` at `/credit.json`.
- **`web/`** — Vanilla ES module browser studio (`index.html`, `app.js`, `styles.css`, `sw.js`, self-hosted Newsreader and IBM Plex fonts, `aether_core.wasm`). Renders field simulations via RGBA `ImageData` and particle/vector simulations via Canvas2D from `DrawList` buffers. Includes controls, presets, live metrics, telemetry plot, URL hash state, PNG/CSV export, theme toggle, Lab Notebook, and service-worker offline caching.
- **`tests/`** — Node 22+ ESM checks: `wasm_abi.mjs` and `ui_e2e.mjs`.
- **`tools/`** — PowerShell scripts for WASM builds, full check runs, and credit ledger monitoring.
- **`docs/`** — Architecture, physics, user guide, benchmark methodology, performance notes, design system, experiments, and simulation references.

## Simulations (89 registered)

### Gravity (8)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `nbody` | N-Body Gravity | DrawList | Barnes-Hut quadtree (`N > 32`; direct sum for `N <= 32`), symplectic leapfrog, trails, camera pan/zoom |
| `blackhole` | Gravitational Lensing | Field (RGBA) | Per-pixel Schwarzschild ray bending: shadow, photon ring, Einstein ring, starfield lensing, Doppler-beamed accretion disk |
| `orbital3d` | 3D Orbital Mechanics | DrawList | Perspective 3D orbital sandbox with symplectic leapfrog gravity and projected 3D orbit trails |
| `grav_wave` | Gravitational Waves Chirp | DrawList | Quadrupole binary inspiral: chirp mass, frequency/phase evolution, strain waveform, orbit trails, merger/ringdown; GW150914/BNS/SMBH/EMRI presets |
| `spiral_galaxy` | Spiral Galaxy Density Waves | DrawList | Softened 2D galactic disk with rotating spiral density-wave potential (`m`-armed logarithmic spirals), epicyclic orbits, trails, corotation diagnostics; grand-design, barred, flocculent, two-arm, disk-shock presets |
| `precession` | Relativistic Orbit Precession | DrawList | Post-Newtonian / Schwarzschild `1/r^3` relativistic central-force orbit integration (RK4) showing prograde perihelion advance rosette, periapsis markers, ISCO plunge; Mercury, strong-field, comet, Newtonian-limit presets |
| `three_body` | Three-Body Problem | DrawList | Direct O(N^2) softened 3-body gravity (8 substeps, h <= 0.005), trails, normalized energy metric; figure-eight choreography, Lagrange triangle, chaotic scattering, hierarchical binary, Pythagorean problem presets |
| `orbital_resonance` | Orbital Resonances (Restricted 3-Body) | DrawList | Restricted three-body asteroid belt under Sun and Jupiter-like planet (4 kick-drift substeps, indirect planet term); mean-motion resonances carve Kirkwood gaps, trap Trojans at L4/L5, scatter chaotic orbits; Kirkwood gaps, Trojan clouds, Plutinos (3:2), Inner belt, Scattered disk presets |

### Fluid (11)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `fluid` | Lattice Boltzmann Fluid | Field (RGBA) | D2Q9 LBM, BGK collision, streaming, bounce-back obstacles, dye advection, thermal buoyancy, drag forcing |
| `sph` | SPH Fluid Particles | DrawList | 2D SPH with Poly6 density, Spiky pressure, viscosity, and spatial hash grid |
| `vortex` | Point Vortex Dynamics | DrawList | Hamiltonian 2D point vortices with softened cores, midpoint integration, circulation-coloured trails, dipole/Kármán/ring/merger/turbulence presets |
| `airfoil` | Joukowski Airfoil Flow | Field (RGBA) | Conformal Joukowski potential flow around cambered/thick airfoil; Kutta circulation, pressure C_p, speed, streamfunction views; pointer adjusts angle of attack |
| `shock_tube` | 1D Euler Shock Tube | Field (RGBA) | 1D compressible Euler finite-volume solver with HLL/Rusanov flux and CFL substepping; density/pressure/velocity kymograph and profile; Sod, Lax, blast, strong-shock, rarefaction presets |
| `heat_flow` | 2D Heat Conduction | Field (RGBA) | 2D explicit heat equation on a 5-point Laplacian with Dirichlet/Neumann/periodic boundaries; hot-spot, hot-plate, insulated, ring, two-source presets; temperature and flux views |
| `ocean_wave` | Nonlinear Ocean Waves | Field (RGBA) | 2D spectral/directional nonlinear ocean surface wave solver (JONSWAP spectrum, Stokes/weakly nonlinear dispersion, wave steepness, breaking dissipation); significant wave height and elevation/steepness views |
| `porous_flow` | Darcy Flow in Porous Media | Field (RGBA) | 2D Darcy flow through heterogeneous porous media; permeability field, pressure Poisson solve, Darcy flux, and tracer transport; channeling, layered, fracture, seepage, injection presets |
| `kelvin_helmholtz` | Kelvin–Helmholtz Instability | DrawList | 2D discrete point-vortex shear layer with regularized cores, billow roll-up, and vortex merging; classic, double shear, strong shear, low noise, turbulent presets |
| `rayleigh_benard` | Rayleigh–Bénard Convection | Field (RGBA) | 2D Boussinesq thermal convection (96x64) between hot bottom and cold top plates: vorticity–temperature evolution, buoyancy forcing, conduction/onset/rolls/plumes/turbulent presets; temperature, vorticity, and speed views |
| `rayleigh_taylor` | Rayleigh–Taylor Instability | Field (RGBA) | Wave 35 full implementation: 2D variable-density Boussinesq vorticity–density solver (96x64) with heavy fluid over light fluid: buoyancy forcing `-g A ∂ρ/∂x`, viscosity/diffusion, cosine interface perturbation, mixing fraction; single-mode, multi-mode, bubble & spike, weak gravity, turbulent presets; density, vorticity, and speed views |

### Waves (3)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `wave` | Wave Interference | Field (RGBA) | 2D damped wave equation finite differences, CFL substepping, harmonic sources, double-slit barrier, reflections, Mach cones |
| `soliton` | KdV Solitons | Field (RGBA) | Split-step Fourier + RK4 nonlinear KdV solver; elastic two-soliton collisions, soliton train, turbulence, wave breaking; scrolling kymograph |
| `sine_gordon` | Sine-Gordon Solitons | Field (RGBA) | 1D/2D damped sine-Gordon equation `u_tt = c^2 u_xx - sin(u) - gamma u_t + drive`; kink/antikink collisions, breather, pendulum chain, fluxon lattice; kymograph and profile |

### Chaos (7)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `pendulum` | Double Pendulum Chaos | DrawList | RK4 coupled Lagrangian double pendulum, trails, sensitivity ghost ensemble |
| `lorenz` | Strange Attractors | DrawList | RK4 on Lorenz, Rössler, Aizawa, and Thomas systems; 3D perspective projection, yaw/pitch/zoom |
| `billiards` | Chaotic Billiards | DrawList | Elastic reflections across Sinai square, Bunimovich stadium, circular, mushroom, and triangular tables; Lyapunov pair and Poincaré section |
| `chaos_map` | Chaos Maps & Bifurcation | DrawList | Logistic, tent, Hénon, and standard maps; bifurcation diagram, Lyapunov curve, and cobweb orbit views with period/chaos diagnostics |
| `magnetic_pendulum` | Magnetic Pendulum Chaos | DrawList | RK4 magnetic pendulum over 3 magnets (inverse-cube attraction), fractal basin map, damping, trails, driven/swirl presets |
| `chua_circuit` | Chua's Circuit | DrawList | RK4 Chua circuit with piecewise-linear Chua diode; double-scroll, single-scroll, periodic, funnel, alternate chaos presets |
| `rossler_attractor` | Rössler Attractor | DrawList | RK4 Rössler system (`x' = -y - z`, `y' = x + a y`, `z' = b + z(x - c)`) with 12 substeps/frame, 3D projected trail, auto-rotation, parameter controls `a`/`b`/`c`; classic, period-doubling, funnel, Möbius band, sparse chaos presets |

### Patterns (6)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `reaction` | Reaction-Diffusion | Field (RGBA) | Gray-Scott, FitzHugh-Nagumo, Brusselator, and Barkley excitable media; pointer painting and pacing barriers |
| `lenia` | Lenia Continuous Automata | Field (RGBA) | Radial ring kernel convolution on toroidal grid with Gaussian growth function; pointer painting |
| `crystal_growth` | Dendritic Crystal Growth | Field (RGBA) | Anisotropic diffusion-limited dendritic growth with supercooling depletion, 6-fold/4-fold/isotropic symmetry, click seeding |
| `quasicrystal` | Quasicrystal & Diffraction | Field (RGBA) | Quasiperiodic n-fold plane-wave superposition (n = 5, 7, 8, 10, 12); real-space pattern and log-scaled 2D FFT diffraction views |
| `cahn_hilliard` | Cahn-Hilliard Phase Separation | Field (RGBA) | 2D fourth-order Cahn-Hilliard spinodal decomposition via semi-implicit spectral/Laplacian solver; chemical potential, mobility, interface width, noise seeding; spinodal, droplet, bicontinuous, coarsening presets |
| `phyllotaxis` | Phyllotaxis Golden Angle | DrawList | Vogel spiral primordia packing `θ_n = n α`, `r_n = c sqrt(n)` with golden angle `137.5078°`, Fibonacci parastichy overlays, divergence-angle and radial-power controls; sunflower, pinecone, lily, rational-angle, mutant presets |

### Chemistry (1)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `bz_reaction` | Belousov–Zhabotinsky Reaction | Field (RGBA) | 128x128 Oregonator reaction-diffusion on a toroidal grid (activator u, inhibitor v); spiral waves, target waves, turbulence, broken wave, pacemaker presets; pointer excites u or paints v |

### Electromagnetism (4)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `plasma` | Charged Particle Plasma | DrawList | Boris-pushed particles in E/B fields: ExB drift, magnetic mirror, Penning trap, dipole and Coulomb orbits |
| `electrostatic` | 2D Electrostatics | Field (RGBA) | 2D Poisson/Laplace solver with SOR relaxation; draggable charges and grounded conductor cells |
| `em_wave` | 1D Maxwell EM Waves | Field (RGBA) | 1D Yee-grid FDTD solver with Mur absorbing boundaries, dielectric slab reflection/transmission, Fabry-Perot cavity, standing waves; kymograph + waveform |
| `maxwell_2d` | 2D Maxwell FDTD | Field (RGBA) | 2D TMz Yee-grid FDTD Maxwell solver on a 128x96 grid with obstacle permittivity and border damping; CW/Gaussian pulse sources, Ez/Hy/energy views; double-slit interference, dielectric lens, waveguide, scattering, resonant cavity presets |

### Magnetism (1)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `spin_wave` | Spin Waves & Magnons | DrawList | 1D Heisenberg spin chain evolved with Landau-Lifshitz-Gilbert dynamics; exchange, field, anisotropy, damping, drive; projected 3D spin arrows and magnetization bar |

### Plasma (2)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `mhd` | Magnetohydrodynamics | Field (RGBA) | 2D incompressible resistive MHD (vorticity-streamfunction + vector potential) on a 64x64 periodic grid with FFT Poisson solves; Orszag-Tang, reconnection, Kelvin-Helmholtz, magnetosonic, Taylor-Green presets |
| `plasma_pic` | 1D Electrostatic Plasma PIC | DrawList | 1D periodic electrostatic PIC on 64-cell grid: CIC charge deposition, cumulative Poisson E, leapfrog push; phase-space scatter, E(x) strip; Landau damping, two-stream, plasma oscillation, bump-on-tail, ion sheath presets |

### Fractals (3)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `fractal` | Fractal Explorer | Field (RGBA) | Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Celtic, Phoenix, Multibrot; smooth escape-time coloring; pan and zoom |
| `raymarch3d` | 3D Raymarched Fractals | Field (RGBA) | Sphere-traced 3D SDF studio: Mandelbulb, Mandelbox, Menger sponge, Gyroid, Torus Knot; soft shadows and AO |
| `mandelbulb` | Mandelbulb Fractal | Field (RGBA) | Raymarched 3D Mandelbulb via spherical-coordinate `z <- z^p + c` iteration and distance-estimator shading; orbit-trap and depth views, rotation, light angle; classic, cubic, high-detail, close-up, satellite presets |

### Quantum (5)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `quantum` | Quantum Wave Packet | Field (RGBA) | 2D split-step Fourier Schrödinger solver using radix-2 `fft2d` on a 128x128 complex grid |
| `hydrogen` | Hydrogen Atom Orbitals | Field (RGBA) | Analytic hydrogenic ψ_nlm cross-sections (n ≤ 4) with Laguerre radial functions, real spherical harmonics, phase hue, nodal contours, hybrid superposition |
| `gpe` | Bose-Einstein Condensate | Field (RGBA) | 2D Gross-Pitaevskii equation via Strang split-step Fourier on a 64x64 grid; vortex lattices, dark solitons, breathing/dipole modes, quantum turbulence |
| `bloch` | Bloch Oscillations | DrawList | 1D tight-binding lattice wave packet under constant force `F` (Bloch oscillations `omega_B = F a / hbar`, Wannier-Stark localization, Landau-Zener tunneling); band/position/velocity views |
| `quantum_walk` | Discrete Quantum Walk | DrawList | 1D discrete-time quantum walk (256 sites) with tunable coin `C(θ)` and shift `S`: ballistic spreading `σ ∝ t` vs classical `√t`, dephasing, phase view; Hadamard Ballistic, Grover Coin, Localized, Dephased, Wide Packet presets |

### Statistical (10)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `ising` | Ising Model | Field (RGBA) | 2D Metropolis, checkerboard, Kawasaki, and Wolff cluster dynamics with running observables |
| `sandpile` | Abelian Sandpile | Field (RGBA) | Toppling at threshold 4, avalanche tracking, self-organized criticality, grain conservation |
| `galton` | Galton Board & Monte Carlo | DrawList | Peg-board binomial histogram with theoretical normal curve; Monte Carlo Pi and 2D random walk modes |
| `hard_disks` | Hard-Disk Molecular Dynamics | DrawList | Elastic disk-disk and wall collisions, velocity rescaling thermostat, Maxwell-Boltzmann comparison |
| `brownian` | Brownian Motion & Langevin | DrawList | Overdamped 2D Langevin particles with drag, thermal noise, drift, optical trap, active self-propulsion; trails and MSD(t) vs 4Dt inset |
| `percolation` | Percolation & Clusters | DrawList | 96x96 site/bond/invasion/sweep percolation with union-find cluster labeling, spanning detection, and p vs p_c ≈ 0.5927 threshold bar |
| `molecular_dynamics` | Lennard-Jones Molecular Dynamics | DrawList | 2D periodic-box Lennard-Jones MD: velocity Verlet, 2.5σ cutoff, Berendsen/Langevin thermostat, speed-colored particles, optional g(r) inset; gas/liquid/crystal/coexistence/cluster_collapse presets |
| `stochastic_resonance` | Stochastic Resonance | DrawList | Overdamped Langevin dynamics in a double-well potential with periodic forcing and seeded white noise; Kramers escape rate, SNR vs noise, switch rate, residence time |
| `phonon_lattice` | 2D Phonon Lattice | DrawList | 2D coupled mass-spring lattice evolved with Velocity Verlet (square/triangular/honeycomb/diatomic); coherent wave packets, plane waves, local impulses, Langevin thermal bath, dispersion and equipartition metrics |
| `ising_3d` | 3D Ising Model | DrawList | 10x10x10 cubic-lattice Metropolis Monte Carlo with spontaneous magnetization, domain walls, and ferromagnetic transition near `Tc ≈ 4.51 J`; ferromagnetic, critical, paramagnetic, domain wall, quench presets |

### Mechanics (6)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `cloth` | Mass-Spring Cloth | DrawList | Verlet integration with structural, shear, and bend constraints; gravity, wind, pressure, tearing, collisions |
| `rigid_body` | Rigid Body Dynamics | DrawList | RK4 Euler equations with quaternion orientation, Dzhanibekov flip, principal-axis wireframe, rotational energy and angular momentum diagnostics |
| `elastic_beam` | Elastic Beam Buckling | DrawList | Discrete elastica (bending stiffness + inextensible constraints), Verlet stepping, cantilever sag, Euler buckling, bridge sag, driven oscillator, snap arch |
| `double_pendulum` | Double Pendulum Chaos | DrawList | Exact coupled Lagrangian double pendulum (explicit midpoint substeps), fading tip trail, energy/max-angle diagnostics; chaotic, small oscillation, flip, high energy, near separatrix presets |
| `coupled_pendulums` | Coupled Pendulum Chain | DrawList | Chain of up to 48 pendulums linked by weak springs (symplectic Euler substeps): normal modes, beating energy transfer, dispersive wavepackets; fundamental, second, beat, localized, random presets |
| `fpu_chain` | FPU Nonlinear Chain | DrawList | Fermi–Pasta–Ulam–Tsingou lattice of 128 masses with quadratic `α` and quartic `β` springs: mode energy spreading, Fermi recurrence, energy bar; alpha, beta, localized wavepacket, thermalized bath, recurrence presets |

### Emergence (3)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `boids` | Boids Flocking | DrawList | Reynolds separation, alignment, cohesion, vision radius, attractor/repeller, wrap or steer |
| `kuramoto` | Kuramoto Synchronization | DrawList | Coupled phase oscillators on a circle; spontaneous synchronization and order parameter |
| `physarum` | Physarum Slime Mold | Field (RGBA) | Slime-mold agents sense trails at three angles, steer, deposit pheromone, and diffuse on a toroidal grid |

### Biology (2)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `slime_mold` | Slime Mold (Physarum polycephalum) | Field (RGBA) | 160x120 toroidal multi-agent plasmodium with 4 behavior modes (`foraging`, `maze`, `streaming`, `memory`): chemotactic network formation, Tero–Nakagaki adaptive flow maze solver, peristaltic shuttle streaming, and habituation/anticipation memory; copper colormap |
| `turing` | Turing Patterns (Morphogenesis) | Field (RGBA) | 128x128 toroidal Gierer–Meinhardt activator–inhibitor reaction–diffusion producing spots, stripes, labyrinthine, inverted hole, and self-replication morphogenesis patterns; both/a/h views, viridis colormap |

### Optics (2)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `rayoptics` | Ray Optics Lab | DrawList | 2D geometric ray tracing: mirrors, thin lenses, Snell refraction, prism dispersion, total internal reflection |
| `fourier_optics` | Fourier Optics & Diffraction | Field (RGBA) | FFT scalar diffraction on a 64x64 grid: single/double slit, Airy disk, hexagonal aperture, grating; Fraunhofer/Fresnel propagation, log intensity |

### Growth (1)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `dla` | Diffusion-Limited Aggregation | Field (RGBA) | Random-walk walkers stick to a cluster; radial DLA, tree DLA, Eden growth, percolation, directed DLA |

### Complex Systems (7)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `traffic` | Traffic Flow CA | Field (RGBA) | Nagel-Schreckenberg multi-lane ring-road CA with autonomous vehicles, lane changing, phantom jams |
| `epidemic` | Spatial Epidemic SIR | Field (RGBA) | Spatial SIR/SEIR cellular epidemic (S/I/R/V); left-drag infects, right-drag isolates |
| `falling_sand` | Falling Sand Automaton | Field (RGBA) | Powder and fluid sandbox: sand piles, water flow, fire combustion, evaporation, steam, plant growth |
| `celauto` | Cellular Automata Zoo | Field (RGBA) | Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld, Langton's Ant with paint brushes |
| `wildfire` | Wildfire Spread CA | Field (RGBA) | 140x100 terrain-heightmap forest-fire CA: fuel, burning, wind-blown embers, ash, water firebreaks; wind/slope/moisture; left ignites, right paints firebreak |
| `hopfield` | Hopfield Network Memory | DrawList | Hebbian outer-product associative memory on a k×k spin grid with asynchronous stochastic spin updates descending the energy landscape; letter recall, noisy recall, crosstalk, energy descent presets |
| `lotka_volterra` | Lotka–Volterra Predator–Prey | DrawList | RK4 coupled predator–prey ODEs with phase-space trajectory and delayed out-of-phase population cycles; classic, stable, damped, outbreak, harvest presets |

### Neuroscience (2)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `izhikevich_network` | Izhikevich Spiking Network | DrawList | Wave 35 full implementation: 100-neuron Izhikevich spiking network with excitatory/inhibitory synapses, noise, and all-to-all coupling; tonic spiking, synchronized burst, asynchronous, chattering, fast spiking presets |
| `fitzhugh_nagumo` | FitzHugh–Nagumo Excitable Medium | Field (RGBA) | 96x96 periodic two-variable FitzHugh–Nagumo nerve tissue (`∂v/∂t = v - v³/3 - w + D∇²v + I`, `∂w/∂t = ε(v + β - γw)`); traveling action potential, spiral wave, periodic oscillation, quiescent, refractory presets; membrane/recovery/both views |

### Geophysics (2)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `erosion` | Hydraulic Terrain Erosion | Field (RGBA) | Procedural fractal heightmap eroded by water droplets that carve sediment, deposit it, and evaporate |
| `seismic` | 2D Seismic Elastic Waves | Field (RGBA) | 2D P-SV staggered-grid FDTD elastic waves with free surface, sponge margins, layered crust, basin amplification, fault rupture, Lamb's problem |

### Acoustics (1)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `chladni` | Chladni Plate Modes | Field (RGBA) | Rectangular and circular plate eigenmodes with modal superposition and sand settling on nodal lines |

### Thermodynamics (1)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `heat_engine` | Thermodynamic Heat Engine | DrawList | Quasi-static piston-cylinder cycles (Carnot, Otto, Diesel, Stirling); P-V indicator diagram, work shading, heat flows, entropy; live thermal vs Carnot efficiency |

### Relativity (1)

| ID | Name | Render Mode | Method / Notes |
| --- | --- | --- | --- |
| `relativity` | Special Relativity Doppler | DrawList | Lorentz-boosted wavefronts and worldlines; relativistic Doppler shift, aberration, time dilation, length contraction, relativistic beaming; approaching, receding, transverse, twin paradox, headlight presets |

Field simulations (`render_field`) write RGBA pixels into `AetherEngine::pixel_buf` using scientific colormaps. DrawList simulations (`render_drawlist`) emit flat `f32` arrays in screen pixels: segments `[x1, y1, x2, y2, r, g, b, a]` and circles `[x, y, radius, r, g, b, a]`. Simulations implementing both methods render in field mode when `render_field` returns `true`.

## Build, Test & Run

On Windows, add Cargo to `PATH` in the current PowerShell session if it is not already available:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

Ensure the WASM target is installed once:

```powershell
rustup target add wasm32-unknown-unknown
```

Common commands:

```powershell
# Run all Rust tests (unit + integration)
cargo test --workspace

# Build the WASM engine and copy it to web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# Verify the WASM C ABI and smoke-test every registered simulation (Node 22+)
node tests/wasm_abi.mjs

# Build release native CLI and server
cargo build --release -p aether-cli -p aether-server

# Start the local studio server (defaults: port 4173, web root web/)
.\target\release\aether-server.exe 4173 web

# Run browser UI end-to-end smoke test against the running server (Node 22+)
node tests/ui_e2e.mjs

# Run the full local check script (cargo test, WASM build, ABI test, release build; add -Ui for UI test)
powershell -NoProfile -File tools/check-all.ps1
powershell -NoProfile -File tools/check-all.ps1 -Ui

# Open http://127.0.0.1:4173/
```

## Tests

- **`cargo test --workspace`** — Rust unit and integration tests covering physics invariants, conservation checks, determinism, presets, and rendering across implemented simulations.
- **`node tests/wasm_abi.mjs`** — Zero-dependency Node 22+ ESM check of `web/aether_core.wasm`: exported ABI functions, scratch-buffer bounds, metadata JSON, parameter/preset/pointer calls, field and DrawList buffers, metrics JSON, and fresh memory views after growth.
- **`node tests/ui_e2e.mjs`** — Zero-dependency Node 22+ ESM browser smoke test (via dev-browser) against `http://127.0.0.1:4173/`: verifies app boot, simulation list, transport/export/random controls, and console/page errors. Requires `aether-server` serving `web/` on port 4173.

## CLI

Build the CLI with `cargo build --release -p aether-cli` and invoke `.\target\release\aether-cli.exe`:

```powershell
# List registered simulation IDs
.\target\release\aether-cli.exe list

# Print JSON metadata for all simulations (controls, presets, equations, colormaps)
.\target\release\aether-cli.exe meta

# Run one simulation headless at 800x600, seed 1337, dt = 1/60
.\target\release\aether-cli.exe run nbody 120 figure_eight

# Benchmark all registered simulations at 640x480, seed 1337 (default 60 steps)
.\target\release\aether-cli.exe bench 60

# Multi-repeat timing suite: min / median / mean msPerStep, renderMs, buffer bytes
.\target\release\aether-cli.exe bench-suite 60

# Numerical convergence study: RK4 order, Velocity Verlet drift, FFT scaling, figure-8 drift
.\target\release\aether-cli.exe convergence

# Run all simulations across presets and collect metrics/timings (optional JSON file)
.\target\release\aether-cli.exe report bench_report.json

# Smoke-check create/reset/step/render/finite metrics for every simulation
.\target\release\aether-cli.exe check-all
.\target\release\aether-cli.exe validate

# Deterministic random parameter and pointer stress test across all simulations
.\target\release\aether-cli.exe fuzz 8

# Export a 480x360, 45-step gallery (PPM for field sims, JSON for drawlist sims, index.html)
.\target\release\aether-cli.exe gallery gallery

# Export a field simulation frame to binary PPM (P6)
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
.\target\release\aether-cli.exe render quantum 60 quantum.ppm double_slit 320 240 cyanotype
```

`check-all` steps each simulation 15 frames at 480x360 and checks buffers and finite metrics; `validate` does the same for 20 frames at 320x240. `render` rejects DrawList simulations because they do not produce RGBA pixel buffers. `check-all`, `validate`, and `fuzz` exit non-zero on failure. See [docs/benchmarks.md](docs/benchmarks.md) for methodology and [docs/performance.md](docs/performance.md) for performance architecture and limits.

## Browser Studio Features

- **Theme toggle**: switches between the dark oxidized-copper theme and the Archive Paper light theme (`data-theme="paper"`), persisted in `localStorage` (`aether-theme`).
- **Vietnamese localization**: bilingual Vietnamese/English interface (`web/i18n*.js`).
- **Phenomenon explanations panel**: live "Hiện tượng & Giải thích" panel explaining the observed physics and mechanics for the active simulation.
- **Lab Notebook**: save, restore, delete, and export simulation snapshots from the right rail; snapshots persist in `localStorage` (`aether-notebook-v1`) and export as `aether-notebook.json`.
- **Offline caching (PWA)**: `web/sw.js` registers a service worker (cache `aether-v3`) that caches the app shell, WASM engine, fonts, and icon while bypassing `/credit.json`.
- **Telemetry, history & export**: live metrics, primary telemetry plot, **metrics history chart** with **CSV export** (`#metric-history-panel`), PNG and CSV export, and clipboard metrics CSV.
- **Share link & command palette**: one-click **share link** copy (`#share-link-btn`) of the full URL state, and a searchable **command palette** (`Ctrl+K` or the `Lệnh` button) to jump to simulations or run actions.
- **Controls**: URL hash state, random seed/parameter controls, preset cycling, keyboard shortcuts, and fullscreen.

## WASM Build Script

`tools/build-wasm.ps1` adds Cargo to `PATH`, builds `aether-wasm` in release mode for `wasm32-unknown-unknown`, and copies `target\wasm32-unknown-unknown\release\aether_wasm.wasm` to `web\aether_core.wasm`:

```powershell
powershell -NoProfile -File tools/build-wasm.ps1
```

The web client fetches `./aether_core.wasm` and instantiates it directly with `WebAssembly.instantiate(bytes, {})`. JavaScript reads output buffers via pointer/length getters and recreates typed-array views on each call because `wasm.memory.buffer` may detach when Rust grows memory.

## Credit Monitoring Tool

`tools/credit_watch.ps1` logs into the Delify API (`https://ai.delify.vn/api/public/login`), reads `/api/account/ledger?page=1`, computes balance, 15-minute and 60-minute spend, burn rates, and projected exhaustion hours, then writes `.audit/credit_latest.json` and appends to `.audit/credit_history.tsv`.

Credentials are read from environment variables `DELIFY_EMAIL` / `DELIFY_PASSWORD` or from `~/.delify_monitor.json` outside the repository.

```powershell
# Print current summary as JSON (also updates .audit/ unless -NoLog is passed)
pwsh -NoProfile -File tools/credit_watch.ps1 -Json

# Read-only check without writing audit files
pwsh -NoProfile -File tools/credit_watch.ps1 -NoLog -Json
```

The server maps `/credit.json` to `.audit/credit_latest.json`, and the studio header refreshes it every 15 seconds.

## Project Structure

```text
.
├── Cargo.toml
├── CHANGELOG.md
├── crates/
│   ├── aether-core/        # Pure Rust engine: math, engine contracts, 89 registered sims, tests
│   ├── aether-wasm/        # wasm32-unknown-unknown C ABI wrapper
│   ├── aether-cli/         # Native CLI: list, meta, run, bench, bench-suite, convergence, report, validate, check-all, fuzz, gallery, render
│   └── aether-server/      # Zero-dependency HTTP server for web/ and /credit.json
├── web/                    # Browser studio: index.html, app.js, styles.css, sw.js, fonts, aether_core.wasm
├── tests/
│   ├── wasm_abi.mjs        # Node 22+ WASM ABI and smoke test
│   └── ui_e2e.mjs          # Node 22+ browser UI smoke test
├── tools/
│   ├── build-wasm.ps1      # Build WASM release and copy to web/aether_core.wasm
│   ├── check-all.ps1       # Run cargo test, WASM build, ABI test, release build, optional UI test
│   └── credit_watch.ps1    # Delify credit ledger monitor
├── docs/
│   ├── architecture.md     # Simulation trait, render modes, WASM ABI
│   ├── physics.md          # Governing equations and invariants per simulation
│   ├── user-guide.md       # Studio controls, shortcuts, and headless usage
│   ├── benchmarks.md       # Benchmark methodology, CLI workflow, and result template
│   ├── performance.md      # Performance architecture, resolution caps, profiling, known limits
│   ├── design.md           # Visual language, tokens, components, accessibility
│   ├── experiments.md      # Guided experiments and challenges
│   ├── simulations.md      # Per-simulation controls, presets, metrics, and experiments
│   └── simulations-extended.md # Extended simulation reference
└── .audit/                 # Generated credit_latest.json and credit_history.tsv
```

## Documentation

**Learn & explore (EN / VI)**
- [docs/user-guide.md](docs/user-guide.md) · [docs/huong-dan-vi.md](docs/huong-dan-vi.md) — studio layout, controls, shortcuts, and CLI usage.
- [docs/tutorials-en/](docs/tutorials-en/) · [docs/tutorials-vi/](docs/tutorials-vi/) — topic-by-topic tutorials (astronomy, chaos, fluids, quantum, etc.).
- [docs/exercises-en/](docs/exercises-en/) · [docs/bai-tap-vi/](docs/bai-tap-vi/) — hands-on practice exercises and challenges.
- [docs/sims-en/](docs/sims-en/) · [docs/sims-vi/](docs/sims-vi/) — per-simulation guides for all 89 simulations (equations, parameters, presets, metrics).
- [docs/chuyen-sau/](docs/chuyen-sau/) — deep dives on chaos, fluids, mechanics, quantum, EM/plasma, astronomy, statistical physics, biology/complex systems, methodology.
- [docs/so-sanh/](docs/so-sanh/) — comparison tables across simulation families.
- [docs/experiments.md](docs/experiments.md) · [docs/experiments-vi.md](docs/experiments-vi.md) — guided experiments and challenges.
- [docs/references.md](docs/references.md) · [docs/tai-lieu-tham-khao.md](docs/tai-lieu-tham-khao.md) — annotated references and further reading.

**Teaching & assessment (EN / VI)**
- [docs/teaching-guide.md](docs/teaching-guide.md) · [docs/giao-an-giang-day-vi.md](docs/giao-an-giang-day-vi.md) — practical lesson plans.
- [docs/lab-workbook.md](docs/lab-workbook.md) · [docs/so-tay-thi-nghiem-vi.md](docs/so-tay-thi-nghiem-vi.md) — lab workbook.
- [docs/sample-exams.md](docs/sample-exams.md) · [docs/de-thi-mau-vi.md](docs/de-thi-mau-vi.md) — two sample exams.
- [docs/curriculum.md](docs/curriculum.md) · [docs/lo-trinh-hoc-tap-vi.md](docs/lo-trinh-hoc-tap-vi.md) — 8-week self-study curriculum.

**Reference & guides (EN / VI)**
- [docs/cheatsheet.md](docs/cheatsheet.md) · [docs/cheatsheet-vi.md](docs/cheatsheet-vi.md) — quick reference cheatsheets.
- [docs/faq.md](docs/faq.md) · [docs/faq-vi.md](docs/faq-vi.md) — frequently asked questions.
- [docs/glossary.md](docs/glossary.md) · [docs/thuat-ngu-vi.md](docs/thuat-ngu-vi.md) — physics, math, and Aether glossary.
- [docs/numerical-methods.md](docs/numerical-methods.md) · [docs/phuong-phap-so-vi.md](docs/phuong-phap-so-vi.md) — survey of numerical methods.
- [docs/code-tour.md](docs/code-tour.md) · [docs/code-tour-vi.md](docs/code-tour-vi.md) — guided tour of the Rust and web source code.
- [docs/wasm-internals.md](docs/wasm-internals.md) · [docs/wasm-internals-vi.md](docs/wasm-internals-vi.md) · [docs/wasm-abi.md](docs/wasm-abi.md) — WASM memory layout, C ABI, and build internals.
- [docs/cli-server-guide.md](docs/cli-server-guide.md) · [docs/cli.md](docs/cli.md) — CLI and local server practical guide.
- [docs/benchmarks.md](docs/benchmarks.md) · [docs/benchmark-report.md](docs/benchmark-report.md) · [docs/benchmark-report-vi.md](docs/benchmark-report-vi.md) — benchmarking methodology and architecture performance report.
- [docs/performance.md](docs/performance.md) — performance architecture, internal resolution caps, spatial acceleration, profiling commands, known limits.
- [docs/khac-phuc-su-co-vi.md](docs/khac-phuc-su-co-vi.md) — troubleshooting guide (Vietnamese).
- [docs/contributing.md](docs/contributing.md) · [docs/dong-gop-vi.md](docs/dong-gop-vi.md) — contribution guide.

**Architecture, simulation & slime mold reference**
- [docs/architecture.md](docs/architecture.md) — engine contracts, render modes, WASM ABI.
- [docs/physics.md](docs/physics.md) — algorithms, equations, and invariants.
- [docs/simulations.md](docs/simulations.md) — detailed controls, presets, metrics, and experiment notes.
- [docs/simulations-extended.md](docs/simulations-extended.md) — extended simulation reference.
- [docs/design.md](docs/design.md) — studio visual system, tokens, typography, accessibility, anti-slop rules.
- [docs/slime-mold.md](docs/slime-mold.md) · [docs/slime-mold-vi.md](docs/slime-mold-vi.md) — Physarum polycephalum simulation reference.
- [docs/slime-mold-lab.md](docs/slime-mold-lab.md) · [docs/slime-mold-lab-vi.md](docs/slime-mold-lab-vi.md) — slime mold lab worksheets.
- [docs/slime-mold-faq.md](docs/slime-mold-faq.md) · [docs/slime-mold-faq-vi.md](docs/slime-mold-faq-vi.md) — slime mold FAQ.
- [docs/slime-mold-math-notes.md](docs/slime-mold-math-notes.md) — slime mold mathematical notes.
- [CHANGELOG.md](CHANGELOG.md) — version and phase history.
