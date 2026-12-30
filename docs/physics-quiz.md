# Aether Physics Quiz

Forty conceptual multiple-choice questions across Aether's physics domains. Answers and one-line explanations follow the questions.

## Questions

1. In a double pendulum, two trajectories starting 10^-4 rad apart diverge roughly as e^(λt). What does λ > 0 signify? (A) RK4 numerical instability (B) Sensitive dependence on initial conditions (chaos) (C) Energy dissipation (D) Quasi-periodic motion
2. The Dzhanibekov (tennis-racket) effect causes a freely spinning rigid body to flip when rotated about which principal axis? (A) Largest inertia axis (B) Smallest inertia axis (C) Intermediate inertia axis (D) Any axis with zero torque
3. As the logistic map parameter r rises past ≈ 3.57, what happens? (A) Orbits become fixed points (B) Period-doubling gives way to chaos (C) Energy is conserved (D) Dynamics becomes linear
4. A negative phase-space divergence (∇·F < 0) in the Lorenz system implies what? (A) Trajectories escape to infinity (B) Motion must be periodic (C) Phase-space volume contracts onto a strange attractor (D) Time-reversal symmetry
5. How does a self-sustained oscillator's limit cycle differ from a conservative periodic orbit? (A) It is not periodic (B) It is isolated and attracts nearby trajectories (C) It has zero amplitude (D) It requires no energy input
6. In a double-slit pattern (Δy = λL/d), doubling the wavelength with L and d fixed does what to fringe spacing? (A) Halves it (B) Leaves it unchanged (C) Doubles it (D) Quadruples it
7. Light going from air (n₁ = 1.0) into glass (n₂ = 1.5) at non-normal incidence bends how? (A) Away from the normal (B) Toward the normal (C) It reflects completely (D) It does not change direction
8. Two localized KdV solitons collide head-on. What happens afterward? (A) They annihilate into heat (B) They merge into one peak (C) They pass through each other retaining shape and speed (D) They disperse into ripples
9. Fabry–Pérot resonant transmission maxima occur when the cavity round-trip condition satisfies which relation? (A) L = λ/4 (B) 2L = mλ (C) L = mλ (D) 4L = mλ
10. Sand on a vibrating Chladni plate collects along nodal lines because those locations have what property? (A) Maximum amplitude (B) Zero vibration amplitude (C) Highest frequency (D) Maximum acceleration
11. A free Gaussian quantum wave packet spreads in width over time because of what? (A) Friction with the grid (B) Loss of probability norm (C) Dispersion of its momentum components (D) Potential energy growth
12. Quantum tunneling through a barrier with E < V₀ occurs because the wavefunction does what? (A) Becomes infinite inside the barrier (B) Decays evanescently and emerges with nonzero amplitude (C) Reflects with 100% probability (D) Violates energy conservation
13. A discrete-time quantum walk with a balanced Hadamard coin spreads how compared to a classical random walk? (A) Stays localized (B) Diffusively, width ∝ √t (C) Ballistically, width ∝ t (D) Exponentially, width ∝ e^t
14. Which equation describes a Bose–Einstein condensate with mean-field interactions? (A) Linear heat equation (B) Gross–Pitaevskii (nonlinear Schrödinger) equation (C) Euler equations (D) Wave equation
15. A quantum wave packet in a periodic lattice under a constant force exhibits Bloch oscillations because of what? (A) Phonon emission (B) Tunneling out of the band (C) Bragg reflection at the Brillouin-zone edge (D) Thermal noise
16. In D2Q9 lattice Boltzmann with ν = (1/ω − 1/2)/3, raising ω toward 1.9 does what? (A) Increases viscosity (B) Decreases viscosity and raises Reynolds number (C) Changes sound speed to zero (D) Conserves dye
17. A heavier fluid resting above a lighter fluid in gravity is unstable to which instability? (A) Kelvin–Helmholtz (B) Rayleigh–Taylor (C) Rayleigh–Bénard (D) Darcy flow
18. In the LBM Kármán preset, lowering ω from 1.9 toward 0.6 raises viscosity. What is the expected wake change? (A) Faster vortex shedding (B) Vortex shedding eventually stops as Re drops (C) Turbulence increases (D) Sound speed diverges
19. What is the stability limit for the explicit 5-point 2D wave solver? (A) c·dt/dx < 2 (B) c·dt/dx < 1/√2 ≈ 0.707 (C) No limit exists (D) c·dt/dx > 1
20. During isothermal expansion of an ideal gas, which quantity remains constant? (A) Pressure (B) Internal energy (C) Entropy (D) Volume
21. In crossed uniform E and B fields, the guiding-center E×B drift velocity is independent of what? (A) E magnitude (B) Charge sign and mass (C) B direction (D) Time
22. In a magnetic mirror, which particles are most likely to reflect in the converging field? (A) Those moving purely along B (B) Those at rest (C) Those with large perpendicular pitch angle (D) Negative charges only
23. What is the defining feature of the Yee staggered grid used in FDTD Maxwell solvers? (A) All fields live at cell centers (B) E and H components are offset by half a cell in space and half a step in time (C) It uses only spectral derivatives (D) It solves only Laplace's equation
24. In static B with E = 0, what does the Boris pusher preserve to machine precision? (A) Position only (B) Nothing (C) Kinetic energy and gyro-radius (exact B-rotation) (D) Magnetic field strength
25. What is Onsager's exact critical temperature for the 2D square-lattice Ising model (J = 1, H = 0)? (A) T_c = J (B) T_c = 4J (C) T_c = 2J / (k_B ln(1 + √2)) ≈ 2.269 J/k_B (D) T_c = 0
26. How does Kawasaki dynamics differ from single-spin-flip Metropolis updates? (A) It uses a different Hamiltonian (B) It swaps neighboring spins and conserves magnetization (C) It works only at T = 0 (D) It is deterministic
27. Spinodal decomposition in the Cahn–Hilliard equation proceeds without a nucleation barrier because of what? (A) External field (B) Linear instability inside the spinodal (∂²f/∂c² < 0) (C) Zero temperature (D) Periodic boundaries
28. The Abelian sandpile exhibits self-organized criticality, meaning avalanche sizes follow what distribution? (A) Gaussian (B) Exponential (C) Power law (D) Uniform
29. In the Tero–Nakagaki Physarum model (dD/dt = |Q|^γ − μD), what does flow reinforcement |Q|^γ − μD produce? (A) Random vein growth (B) Pruning of low-flow veins and reinforcement of high-flow paths (C) Constant conductance everywhere (D) Static network
30. Which behavior defines habituation in the Physarum simulation? (A) Permanent avoidance of food (B) Declining response to a repeated harmless stimulus with spontaneous recovery (C) Instant death (D) Always moving toward light
31. What role does the refractory period play in an excitable medium like FitzHugh–Nagumo? (A) It accelerates diffusion (B) It removes all excitability (C) It blocks backward re-excitation, sustaining unidirectional pulses and spirals (D) It increases viscosity
32. Reynolds' Boids model steers agents with which three local rules? (A) Attraction, repulsion, gravity (B) Separation, alignment, cohesion (C) Diffusion, reaction, decay (D) Advection, viscosity, pressure
33. Why does the Barnes–Hut quadtree reduce N-body gravity from O(N²) to O(N log N)? (A) It drops nearby forces (B) It uses Fourier transforms (C) It approximates distant clusters as center-of-mass multipoles (D) It uses fewer time steps
34. What causes the Kirkwood gaps in the asteroid belt? (A) Collisions with Mars (B) Mean-motion orbital resonances with Jupiter (C) Solar radiation pressure (D) Galactic tides
35. Why are the L4/L5 Trojan points stable locations in the circular restricted three-body problem? (A) They sit at the barycenter (B) They lie 60° ahead/behind the secondary and are stable for sufficient primary/secondary mass ratio (C) They have zero gravity (D) They orbit the primary retrograde
36. As a compact binary inspirals, its gravitational-wave signal "chirps", meaning what? (A) Frequency drops and amplitude falls (B) Signal stops (C) Frequency and amplitude rise as the orbit shrinks (D) Wavelength grows linearly forever
37. Why is symplectic leapfrog (kick-drift-kick) preferred for long N-body runs? (A) It is first-order accurate (B) It bounds energy error with no secular drift on Hamiltonian orbits (C) It removes softening (D) It eliminates chaos
38. Why is Strang split-step Fourier used for the Schrödinger equation? (A) It breaks unitarity (B) It is explicit Euler (C) It applies exact unitary kinetic (Fourier) and potential (real-space) steps, conserving norm and stability (D) It solves only classical waves
39. What is the purpose of a perfectly matched layer (PML) or sponge layer? (A) Reflect waves at boundaries (B) Absorb outgoing waves smoothly to prevent spurious grid reflections (C) Increase wave speed (D) Inject sources
40. What distinguishes a quasicrystal from a periodic crystal? (A) It has no diffraction peaks (B) It has only short-range order (C) It shows long-range quasiperiodic order with sharp non-crystallographic diffraction peaks but no translational symmetry (D) It is always liquid

## Answer Key

1. B — A positive Lyapunov exponent means nearby trajectories diverge exponentially, i.e., sensitive dependence on initial conditions.
2. C — The tennis-racket theorem states torque-free rotation about the intermediate principal axis is unstable.
3. B — Period-doubling accumulates near r ≈ 3.5699, beyond which the logistic map becomes chaotic.
4. C — Negative divergence contracts phase-space volume, so orbits settle onto a fractal strange attractor via stretch-and-fold.
5. B — A limit cycle is an isolated attracting periodic orbit, so small perturbations decay back to it.
6. C — Fringe spacing Δy = λL/d scales linearly with wavelength, so doubling λ doubles the spacing.
7. B — Since n₂ > n₁, Snell's law n₁sinθ₁ = n₂sinθ₂ gives θ₂ < θ₁, bending toward the normal.
8. C — KdV solitons are elastic and emerge unchanged in shape and speed after collision, up to a phase shift.
9. B — Fabry–Pérot transmission peaks when the round-trip phase is 2πm, i.e., 2L = mλ.
10. B — Chladni sand settles where the standing-wave amplitude is zero (nodal lines).
11. C — Free-packet width grows as sqrt(1 + (ħt/(2mσ²))²) because momentum components move at ħk/m.
12. B — The wavefunction decays evanescently inside the barrier and exits with nonzero transmitted amplitude.
13. C — Coherent quantum interference produces ballistic spreading (width ∝ t), unlike classical diffusive √t.
14. B — Gross–Pitaevskii is the nonlinear Schrödinger equation with mean-field interaction g|ψ|²ψ.
15. C — Bragg reflection at the Brillouin-zone edge reverses group velocity, giving periodic Bloch oscillations under a constant force.
16. B — ν = (1/ω − 1/2)/3 decreases as ω rises toward 2, lowering viscosity and raising Reynolds number.
17. B — Heavy-over-light is Rayleigh–Taylor unstable: light bubbles rise and heavy spikes sink, faster for larger Atwood number.
18. B — Lowering ω raises ν, lowering Re until the wake stabilizes and periodic vortex shedding ceases.
19. B — The explicit 2D wave scheme requires c·dt/dx < 1/√2 ≈ 0.707; the sim targets 0.45 to limit dispersion.
20. B — For an ideal gas U depends only on T, so isothermal expansion has ΔU = 0 and heat absorbed equals work done.
21. B — v_d = (E×B)/B² is independent of charge sign and mass, so both charges drift the same way.
22. C — With B increasing, μ = mv_perp²/(2B) forces v_perp up, converting v_parallel until reflection.
23. B — Yee offsets E and H by half a cell in space and half a step in time, yielding second-order centered curl updates.
24. C — Boris uses half E-kick, exact B-rotation, half E-kick; with E = 0 it preserves |v| and gyro-radius.
25. C — Onsager's exact 2D Ising result is k_B T_c / J = 2 / ln(1 + √2) ≈ 2.269.
26. B — Kawasaki swaps neighboring spins and conserves total magnetization; Metropolis flips single spins.
27. B — Inside the spinodal, ∂²f/∂c² < 0 makes the homogeneous state linearly unstable, so unmixing needs no nucleation.
28. C — The Abelian sandpile self-organizes to criticality with scale-free, power-law avalanche sizes.
29. B — Flow reinforcement |Q|^γ minus uniform decay μD prunes unused veins and retains efficient high-flow paths.
30. B — Habituation is a declining response to a repeated harmless stimulus with spontaneous recovery after rest.
31. C — The refractory period prevents backward re-excitation, allowing unidirectional pulses and spiral waves.
32. B — Boids steer by separation (avoid crowding), alignment (match velocity), and cohesion (move toward neighbors' centroid).
33. C — Barnes–Hut groups distant masses into center-of-mass multipoles with a quadtree, cutting O(N²) to O(N log N).
34. B — Mean-motion orbital resonances with Jupiter pump asteroid eccentricities and clear resonant bands.
35. B — L4/L5 sit 60° ahead/behind the secondary and are stable in the circular restricted problem for sufficient mass ratio.
36. C — Radiating energy shrinks the binary orbit, so frequency and amplitude rise until merger.
37. B — Symplectic integrators preserve phase-space structure and keep energy error bounded without secular drift.
38. C — Strang splitting applies exact unitary kinetic (Fourier) and potential (real-space) phase steps, conserving norm and unconditional stability.
39. B — PML/sponge layers damp outgoing waves smoothly before the boundary to prevent spurious reflections.
40. C — Quasicrystals have long-range quasiperiodic order and sharp non-crystallographic diffraction peaks without translational symmetry.
