# Aether Physics Reference

## Gravity — N-Body (`nbody`)
- **Algorithm**: Barnes-Hut quadtree (`O(N log N)`), direct sum for `N <= 32`.
- **Integrator**: Symplectic leapfrog (kick-drift-kick), 1 acceleration evaluation per step.
- **Force**: `a_i = Σ_j G m_j (r_j - r_i) / (|r_j - r_i|² + ε²)^{3/2}`
- **Presets**: Galaxy Collision (two zero-momentum disks), Solar System (Keplerian orbits + moons), Figure-8 Three-Body Choreography (Chenciner-Montgomery), Binary Star Disk, Cluster Collapse.
- **Invariants tested**: energy drift `< 2%` on figure-8, `< 5%` on solar system.

## Fluid — Lattice Boltzmann (`fluid`)
- **Algorithm**: 2D D2Q9 Lattice Boltzmann Method with BGK collision, streaming, bounce-back / obstacle walls, buoyancy force, and mouse force injection.
- **Observables**: density, velocity field, vorticity/curl magnitude, dye advection.

## Waves — 2D Wave Equation (`wave`)
- **Algorithm**: explicit finite-difference wave equation `∂²u/∂t² = c² ∇²u` with damping and boundary conditions.
- **Features**: mouse pulse injection, continuous harmonic sources, double-slit barrier, presets for interference and reflection.

## Chaos — Double Pendulum (`pendulum`)
- **Algorithm**: RK4 integration of coupled Lagrangian equations for two/three-link pendulums.
- **Observables**: total mechanical energy, energy drift, phase-space trajectories, Lyapunov-like divergence between nearby initial conditions.

## Chaos — Strange Attractors (`lorenz`)
- **Systems**: Lorenz (`σ, ρ, β`), Rössler, Aizawa, Thomas.
- **Algorithm**: RK4 with 3D perspective projection (`Vec3::project`) and pointer-controlled yaw/pitch/zoom.

## Patterns — Reaction-Diffusion (`reaction`)
- **Algorithm**: Gray-Scott two-species reaction-diffusion `∂u/∂t = Du ∇²u - uv² + F(1-u)`, `∂v/∂t = Dv ∇²v + uv² - (F+k)v`.
- **Presets**: Coral, Mitosis, Maze, Spots, Worms, Solitons.

## Electromagnetism — Plasma (`plasma`)
- **Algorithm**: Boris pusher / RK4 for charged particles in uniform E/B (ExB drift), magnetic mirror bottle, Penning trap, current-wire dipole, and Coulomb interaction.

## Fractals (`fractal`)
- **Sets**: Mandelbrot, Julia, Burning Ship, Newton.
- **Coloring**: smooth escape-time iteration count mapped through scientific colormaps; interactive pan and zoom.

## Quantum — Wave Packet (`quantum`)
- **Algorithm**: 2D split-step Fourier method (`crate::math::fft::fft2d`) for `iħ ∂ψ/∂t = -ħ²/(2m) ∇²ψ + Vψ`.
- **Potentials**: free dispersion, harmonic trap, double slit, barrier tunneling, vortex pair.
- **Invariants tested**: probability norm conservation (`< 1e-4` drift), dispersion, harmonic confinement.

## Statistical Mechanics — Ising Model (`ising`)
- **Algorithm**: 2D Metropolis Monte Carlo with periodic boundary conditions, coupling `J`, external field `H`, temperature `T`; critical temperature `Tc ≈ 2.269 J/kB`.
- **Observables**: magnetization `|m|`, energy per spin, domain walls.

## Statistical Mechanics — Abelian Sandpile (`sandpile`)
- **Algorithm**: Abelian sandpile toppling at threshold 4 with avalanche tracking and self-organized criticality.
- **Invariant tested**: total grain conservation (`added = Σheight + 4·topplings`).

## Mechanics — Mass-Spring Cloth (`cloth`)
- **Algorithm**: Verlet integration with structural, shear, and bend constraints; gravity, wind, damping, pinned nodes, pointer interaction.

## Emergence — Boids Flocking (`boids`)
- **Algorithm**: Reynolds flocking (separation, alignment, cohesion, vision radius, speed limits, mouse attractor/repeller, wrap or boundary steering).
- **Observables**: polarization/order parameter, mean speed, neighbor count.
