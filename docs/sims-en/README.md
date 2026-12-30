# Aether Computational Physics Studio — Simulation Guides

English documentation for all 89 interactive simulations in Aether, grouped by physics domain. Each guide covers what appears on screen, the governing equations and numerical method, controls and presets, metrics, guided experiments, and model limitations.

## Mechanics & Rigid Bodies
- [Mass-Spring Cloth](cloth.md) (`cloth`) — Structural, shear, and bend springs with pinning, tearing, floor, and sphere obstacles.
- [Coupled Pendulum Chain](coupled_pendulums.md) (`coupled_pendulums`) — Spring-coupled pendulum row displaying normal modes and beat energy transfer.
- [Double Pendulum (Lagrange)](double_pendulum.md) (`double_pendulum`) — Exact two-rod Lagrangian double pendulum exposing sensitivity to initial conditions.
- [Elastic Beam Buckling](elastic_beam.md) (`elastic_beam`) — Discrete beam chain showing linear and post-buckling deformation under axial load.
- [FPU Nonlinear Chain](fpu_chain.md) (`fpu_chain`) — 128-particle 1D chain with quadratic α and quartic β springs showing Fermi–Pasta–Ulam recurrence and thermalization.
- [Double Pendulum Chaos](pendulum.md) (`pendulum`) — Chaotic two-link pendulum integrated with RK4 and traced in phase space.
- [Rigid Body Dynamics](rigid_body.md) (`rigid_body`) — 3D torque-free tumbling box illustrating precession and the Dzhanibekov effect.

## Gravity & Astrophysics
- [Gravitational Lensing](blackhole.md) (`blackhole`) — Schwarzschild-like black hole with photon ring, Einstein ring, and accretion disk.
- [Gravitational Wave Chirp](grav_wave.md) (`grav_wave`) — Inspiraling binary system radiating quadrupole gravitational waves with rising frequency.
- [N-Body Gravity](nbody.md) (`nbody`) — Gravitational many-body integrator with softening, halos, and orbital trails.
- [3D Orbital Mechanics](orbital3d.md) (`orbital3d`) — Perspective 3D gravitational sandbox with reference rings and depth-sorted trails.
- [Orbital Resonances](orbital_resonance.md) (`orbital_resonance`) — Restricted three-body system with a Jupiter-like planet: Kirkwood gaps and L4/L5 Trojan clumps.
- [Perihelion Precession](precession.md) (`precession`) — Relativistic perihelion advance under a 1/r⁴ correction (Mercury / S2 star).
- [Relativistic Doppler Effect](relativity.md) (`relativity`) — Moving light source wavefronts with Doppler shift, aberration, and time dilation.
- [Spiral Galaxy Density Waves](spiral_galaxy.md) (`spiral_galaxy`) — Rotating stellar disk forming trailing spiral density arms around a core.
- [Three-Body Problem](three_body.md) (`three_body`) — Three mutually attracting point masses: figure-eight orbit, Lagrange triangle, and chaotic scattering.

## Fluids & Soft Matter
- [Joukowski Airfoil Flow](airfoil.md) (`airfoil`) — 2D ideal potential flow around a conformal-mapped lifting airfoil.
- [Lattice Boltzmann Fluid](fluid.md) (`fluid`) — 2D D2Q9 LBM fluid with BGK collision, obstacles, dye advection, and buoyancy.
- [Kelvin–Helmholtz Instability](kelvin_helmholtz.md) (`kelvin_helmholtz`) — Shear-layer roll-up driven by discrete point vortices and passive tracers.
- [Nonlinear Ocean Waves](ocean_wave.md) (`ocean_wave`) — Directional Gerstner/Stokes ocean wave spectrum with gravity–capillary dispersion and a drifting buoy.
- [Magnetohydrodynamics](mhd.md) (`mhd`) — 2D MHD coupling vorticity and magnetic potential with Lorentz forces.
- [Darcy Porous Flow](porous_flow.md) (`porous_flow`) — 2D Darcy flow through heterogeneous porous media with dye transport.
- [Rayleigh–Bénard Convection](rayleigh_benard.md) (`rayleigh_benard`) — 2D Boussinesq thermal convection transitioning from conduction to rolls and plumes.
- [Rayleigh–Taylor Instability](rayleigh_taylor.md) (`rayleigh_taylor`) — Heavy fluid over light fluid on a 96×64 grid forming fingers and mushroom vortices.
- [SPH Fluid Particles](sph.md) (`sph`) — Boxed 2D smoothed-particle hydrodynamics tank with interactive stirring.
- [Point Vortex Dynamics](vortex.md) (`vortex`) — Ideal 2D point vortices advected by Biot–Savart mutual velocity.

## Waves, Optics & Acoustics
- [Chladni Plate Modes](chladni.md) (`chladni`) — Resonant plate standing waves with sand grains migrating to nodal lines.
- [1D Maxwell EM Waves](em_wave.md) (`em_wave`) — Coupled electric and magnetic wave propagation shown in split panels.
- [Fourier Optics & Diffraction](fourier_optics.md) (`fourier_optics`) — 2D Fraunhofer and Fresnel diffraction computed via FFT of apertures.
- [Ray Optics Lab](rayoptics.md) (`rayoptics`) — 2D geometric ray tracing with mirrors, refraction, and optical elements.
- [2D Seismic Elastic Waves](seismic.md) (`seismic`) — P- and S-wave propagation with reflections and refractions at crust interfaces.
- [1D Euler Shock Tube](shock_tube.md) (`shock_tube`) — Riemann shock-tube solver with space-time density kymograph and profiles.
- [KdV Solitons](soliton.md) (`soliton`) — Scrolling space-time kymograph of solitary waves and elastic collisions.
- [Sine-Gordon Solitons](sine_gordon.md) (`sine_gordon`) — 1D Sine-Gordon kinks, antikinks, and breathers on a periodic chain.
- [Wave Interference](wave.md) (`wave`) — 2D scalar wavefield with slit diffraction, obstacles, and Gaussian pulse injection.

## Electromagnetism & Plasma
- [2D Electrostatics](electrostatic.md) (`electrostatic`) — Poisson potential relaxation with draggable charges and grounded conductors.
- [2D Maxwell FDTD (TMz)](maxwell_2d.md) (`maxwell_2d`) — 128×96 TMz FDTD grid with dielectric barriers, absorbing border, and Ez/Hy/energy views.
- [Charged Particle Plasma](plasma.md) (`plasma`) — 2D charged particles driven by electric and magnetic fields.
- [Plasma PIC (1D)](plasma_pic.md) (`plasma_pic`) — 1D electrostatic particle-in-cell plasma with self-consistent electric field.

## Quantum Physics & Condensed Matter
- [Bloch Oscillations](bloch.md) (`bloch`) — Wave-packet oscillations in a periodic lattice under a uniform force.
- [Bose-Einstein Condensate](gpe.md) (`gpe`) — 2D Gross–Pitaevskii condensate with quantized vortices and barriers.
- [Hydrogen Atom Orbitals](hydrogen.md) (`hydrogen`) — Static 2D cross-sections of hydrogenic wavefunctions `ψ_nlm` with phase tinting.
- [2D Phonon Lattice](phonon_lattice.md) (`phonon_lattice`) — Spring-coupled 12×12 mass grid displaying acoustic lattice vibrations.
- [Quantum Wave Packet](quantum.md) (`quantum`) — 2D split-step Fourier Schrödinger evolution with wave packets and vortices.
- [Quantum Walk](quantum_walk.md) (`quantum_walk`) — Quantum walk wave-packet spreading and interference, contrasted with classical random-walk diffusion.
- [Spin Waves & Magnons](spin_wave.md) (`spin_wave`) — 1D Landau–Lifshitz–Gilbert spin chain with magnons and external drive.

## Chaos, Dynamical Systems & Fractals
- [Chaotic Billiards](billiards.md) (`billiards`) — Shaped billiard trajectories demonstrating Lyapunov divergence and ergodicity.
- [Chaos Maps & Bifurcation](chaos_map.md) (`chaos_map`) — 1D map bifurcation diagrams, Lyapunov exponents, and cobweb orbits.
- [Chua's Circuit](chua_circuit.md) (`chua_circuit`) — 3D phase-space double-scroll chaotic attractor of Chua's circuit.
- [Fractal Explorer](fractal.md) (`fractal`) — Complex-plane maps of eight fractal families (Mandelbrot, Julia, Burning Ship, etc.).
- [Strange Attractors](lorenz.md) (`lorenz`) — Four classical 3D chaotic attractors integrated with RK4.
- [Magnetic Pendulum](magnetic_pendulum.md) (`magnetic_pendulum`) — 2D magnetic pendulum with periodic drive, damping, and fractal basins of attraction.
- [Lotka–Volterra Predator–Prey](lotka_volterra.md) (`lotka_volterra`) — Phase portrait and time series of oscillating predator–prey populations.
- [Mandelbulb Fractal](mandelbulb.md) (`mandelbulb`) — 3D raymarched Mandelbulb using spherical-coordinate distance estimation.
- [3D Raymarched Fractals](raymarch3d.md) (`raymarch3d`) — Sphere-traced SDF fractals and solids with shadows and ambient occlusion.
- [Rössler Attractor](rossler_attractor.md) (`rossler_attractor`) — 3D Rössler system integrated with RK4, tracing its band-like chaotic attractor.
- [Quasicrystal & Diffraction](quasicrystal.md) (`quasicrystal`) — Aperiodic quasicrystal fields and corresponding FFT diffraction patterns.

## Statistical Physics & Thermodynamics
- [Brownian Motion & Langevin](brownian.md) (`brownian`) — Langevin particle ensemble with active self-propulsion and optical trap.
- [Galton Board & Monte Carlo](galton.md) (`galton`) — Galton bean machine, Monte Carlo π estimation, and random walks.
- [Hard-Disk Molecular Dynamics](hard_disks.md) (`hard_disks`) — 2D elastic hard-disk gas tracking temperature and collision dynamics.
- [Heat Engine](heat_engine.md) (`heat_engine`) — Ideal-gas piston engine with P–V diagram and hot/cold thermal reservoirs.
- [Heat Flow](heat_flow.md) (`heat_flow`) — Heterogeneous 2D thermal diffusion with sources, sinks, and brush painting.
- [Ising Model](ising.md) (`ising`) — 2D spin lattice with four Monte Carlo update rules and phase transitions.
- [3D Ising Model](ising_3d.md) (`ising_3d`) — 3D cubic Ising model via Metropolis: spontaneous magnetization, domain walls, and Tc ≈ 4.51 J.
- [Lennard-Jones Molecular Dynamics](molecular_dynamics.md) (`molecular_dynamics`) — 2D interacting particles with live radial distribution `g(r)`.
- [Percolation & Clusters](percolation.md) (`percolation`) — 96×96 site percolation with cluster detection and threshold marker.
- [Abelian Sandpile](sandpile.md) (`sandpile`) — Toppling relaxation exhibiting self-organized criticality and avalanches.
- [Stochastic Resonance](stochastic_resonance.md) (`stochastic_resonance`) — Particle in a double-well potential under periodic drive, damping, and Gaussian noise.

## Pattern Formation & Reaction–Diffusion
- [Belousov–Zhabotinsky Reaction](bz_reaction.md) (`bz_reaction`) — Excitable reaction–diffusion medium with spirals and target waves.
- [Cahn–Hilliard Phase Separation](cahn_hilliard.md) (`cahn_hilliard`) — Spinodal decomposition and coarsening of a binary mixture on a 64×64 periodic grid.
- [Dendritic Crystal Growth](crystal_growth.md) (`crystal_growth`) — Anisotropic diffusion-limited dendritic solidification on a square grid.
- [Diffusion-Limited Aggregation](dla.md) (`dla`) — Random-walk aggregation fractal clusters and scaling dimension `D_f`.
- [Lenia Continuous Automata](lenia.md) (`lenia`) — Continuous cellular automata with ring-kernel growth and motile organisms.
- [Phyllotaxis Golden Angle](phyllotaxis.md) (`phyllotaxis`) — Botanical primordia rosette growing at the golden angle.
- [Physarum Slime Mold](physarum.md) (`physarum`) — Agent-based transport network formation via decaying pheromone trails.
- [Reaction-Diffusion](reaction.md) (`reaction`) — 2D Gray-Scott/Turing pattern formation on a toroidal grid.
- [Turing Patterns](turing.md) (`turing`) — Gierer–Meinhardt reaction–diffusion with short-range activation and long-range inhibition forming spots, stripes, and labyrinths.

## Complex Systems, Life & Emergence
- [Boids Flocking](boids.md) (`boids`) — Reynolds flocking with separation, alignment, and cohesion weights.
- [Cellular Automata Zoo](celauto.md) (`celauto`) — Six rule sets including Conway Life, HighLife, Rule 110, Wireworld, and Langton's Ant.
- [Spatial Epidemic SIR](epidemic.md) (`epidemic`) — Spatial susceptible–infected–recovered spread with intervention controls.
- [FitzHugh–Nagumo Excitable Medium](fitzhugh_nagumo.md) (`fitzhugh_nagumo`) — Two-variable excitable neuron on a 2D medium: action potential pulses, refractory trails, and rotating spiral waves.
- [Hopfield Memory Network](hopfield.md) (`hopfield`) — Recurrent Hopfield network storing letter patterns via Hebbian weights and recovering them from noisy states.
- [Izhikevich Spiking Network](izhikevich_network.md) (`izhikevich_network`) — 100-neuron network with excitatory/inhibitory synapses: membrane potentials, spikes, and synchrony.
- [Kuramoto Synchronization](kuramoto.md) (`kuramoto`) — Coupled phase oscillators showing order-parameter synchronization transitions.
- [Physarum polycephalum Slime Mold Special](slime_mold.md) (`slime_mold`) — Four biological modes: foraging, Tero–Nakagaki maze solving, shuttle streaming, and memory.
- [Traffic Flow CA](traffic.md) (`traffic`) — 1D traffic cellular automaton modeling density–flow jams and waves.

## Geophysics & Granular Media
- [Hydraulic Terrain Erosion](erosion.md) (`erosion`) — Rainfall-driven hydraulic erosion sculpting ridges, valleys, and sediment.
- [Falling Sand Automaton](falling_sand.md) (`falling_sand`) — Granular sandbox with sand, water, stone, oil, fire, steam, and plants.
- [Wildfire Spread CA](wildfire.md) (`wildfire`) — Wind-driven wildfire propagation across hilly fuel, embers, and firebreaks.
