# Aether Quick Glossary

Thirty essential one-line definitions for Aether's physics and complex-systems simulations.

## Dynamics & Numerical Methods
- **Chaos** — Sensitive dependence on initial conditions, where nearby phase-space trajectories diverge exponentially.
- **Lyapunov exponent** — Average exponential divergence rate of nearby trajectories; positive values signal chaos.
- **Attractor** — State or set of states in phase space that trajectories converge to, such as fixed points, limit cycles, or strange attractors.
- **CFL condition** — Courant–Friedrichs–Lewy stability limit restricting the time step so waves move at most one grid cell per step.
- **Verlet integration** — Symplectic position-based time-stepper preserving energy well in molecular dynamics and mass-spring cloth.
- **RK4 (Runge–Kutta 4)** — Fourth-order explicit ODE integrator evaluating four slope stages per time step.
- **Bifurcation** — Qualitative change in a system's behavior as a parameter varies, such as the period-doubling route to chaos.

## Fields, Spins & Quantum
- **FDTD (Yee grid)** — Finite-difference time-domain solver updating staggered E and H fields in leapfrog steps for Maxwell's equations.
- **SOR (Successive over-relaxation)** — Iterative Poisson/Laplace solver accelerating Gauss–Seidel convergence via over-relaxation factor ω.
- **Metropolis algorithm** — Monte Carlo update accepting moves with probability min(1, e^(−ΔE/kT)) to sample Boltzmann states.
- **Ising model** — Lattice of binary spins with nearest-neighbor coupling, showing ferromagnetic phase transitions and domain walls.
- **Quantum walk** — Quantum analogue of a random walk where a coin operator mixes internal states and a shift moves the particle.
- **Ballistic spreading** — Coherent wave-packet expansion with width proportional to time (∝ t), unlike diffusive √t spreading.
- **Decoherence** — Loss of quantum phase coherence via environment coupling or measurement, converting ballistic transport into diffusion.
- **Tunneling** — Quantum transmission of a wave packet through a classically forbidden potential barrier.
- **Soliton** — Localized, shape-preserving wave that survives collisions elastically, as in KdV and sine-Gordon systems.

## Fluids, Patterns & Matter
- **Turing pattern** — Spatial spots or stripes emerging from activator–inhibitor reaction–diffusion breaking translational symmetry.
- **Rayleigh–Bénard convection** — Buoyancy-driven convection rolls in a fluid layer heated from below above a critical Rayleigh number.
- **Rayleigh–Taylor instability** — Interfacial instability when heavier fluid sits above lighter fluid in gravity, forming bubbles and spikes.
- **FPU recurrence** — Poincaré-like return of energy from higher modes back into the initial mode in a weakly nonlinear Fermi–Pasta–Ulam chain.
- **Stochastic resonance** — Enhancement of a weak periodic signal by optimal additive noise in a nonlinear double-well system.

## Complex Systems & Networks
- **Kuramoto model** — Coupled phase oscillators that spontaneously synchronize above a critical coupling strength K.
- **PTS** — Physarum adaptive-transport (Tero–Nakagaki) conductance network where veins reinforce with flow and decay with cost.
- **Conductance (vein)** — Flow capacity D of a Physarum vein segment that grows with flow |Q|^γ and decays with a cost term.
- **Habituation** — Learning to ignore a repeated benign stimulus, seen in Physarum's declining response to a bitter barrier with recovery.
- **Anticipation** — Biological memory effect where an organism responds before a predictable periodic stimulus arrives.
- **Kirkwood gap** — Depleted band in the asteroid belt carved by mean-motion orbital resonances with Jupiter pumping eccentricities.
- **Strange attractor** — Fractal chaotic attractor with sensitive dependence on initial conditions, such as Lorenz or Rössler.
- **Emergence** — Complex macroscopic structure arising from simple local interactions, such as flocking, synchronization, or trails.
- **Self-organized criticality** — Tendency of a driven dissipative system to organize into a critical state with scale-free avalanches.
