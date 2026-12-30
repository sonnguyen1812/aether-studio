# Aether Physics Puzzles & Paradoxes

Fifteen counterintuitive results from physics, each paired with the exact Aether simulation and preset where you can reproduce it. Read the puzzle, commit to a prediction, then load the sim to test it.

---

### 1. Fermi–Pasta–Ulam–Tsingou recurrence
**Puzzle:** Fermi, Pasta, and Ulam expected energy in a weakly nonlinear 1D lattice to thermalize and equipartition across all modes. Why did their computer run instead return almost exactly to the starting wave?
**Answer:** The chain is near-integrable: weak nonlinearity transfers energy among a few modes, but the system does not ergodically mix; after a long quasi-periodic excursion the mode energy recurs.
**Test in Aether:** `fpu_chain` → `recurrence` — watch the **Recurrence** metric dip and climb back toward `1.0` (compare `alpha_chain` and `beta_chain`).

### 2. Quantum walk spreads ballistically, not diffusively
**Puzzle:** A classical random walk spreads as `σ ∝ √t`. Why does a discrete quantum walk spread as `σ ∝ t`, and what restores `√t`?
**Answer:** The coin-and-shift evolution is unitary, so every path amplitude interferes coherently and probability travels on two ballistic outer fronts. Random phase kicks (dephasing) destroy interference and recover classical diffusion.
**Test in Aether:** `quantum_walk` → `hadamard_ballistic` (linear σ vs steps) versus `decoherent` (sublinear, diffusive σ).

### 3. Slime mold shortest path
**Puzzle:** A brainless plasmodium has no map of a maze. How does it prune dead ends and retain the shortest path?
**Answer:** In the Tero–Nakagaki model, tube conductance adapts as `dD/dt = |Q|^γ − μD` with flow `Q = (D/L)Δp`. High-flow tubes reinforce, low-flow tubes atrophy, so dead ends vanish and the minimal-resistance path survives.
**Test in Aether:** `slime_mold` → `maze` — watch the flow network collapse onto the shortest corridor.

### 4. Maxwell double-slit interference
**Puzzle:** How do two slits create bright and dark fringes when light is evolved from Maxwell's equations rather than drawn as rays?
**Answer:** The slits act as coherent secondary sources; path difference `d sin θ = mλ` makes the superposed `Ez` waves reinforce or cancel. The field equations produce the fringes directly by linear superposition and diffraction.
**Test in Aether:** `maxwell_2d` → `double_slit` — sweep **Source Frequency** to change fringe spacing (compare scalar `wave` → `double_slit`).

### 5. Soliton collision without destruction
**Puzzle:** Ordinary wave pulses disperse or merge on collision. Why do two KdV solitons pass through each other and emerge with unchanged shape and speed?
**Answer:** In `u_t + 6u u_x + u_xxx = 0`, nonlinear steepening balances linear dispersion. The two `sech²` pulses are exact solitary waves; a collision only imparts a phase shift while conserving mass and `L2` norm.
**Test in Aether:** `soliton` → `two_soliton` — the taller, faster soliton overtakes the smaller and both emerge intact (compare `single_soliton`).

### 6. Double pendulum sensitive dependence
**Puzzle:** Two identical double pendulums released from angles differing by only `1e-4 rad` look identical at first. Why do their trajectories separate completely within seconds while total energy stays constant?
**Answer:** The chaotic sea has a positive Lyapunov exponent: separation grows exponentially as `e^(λt)` until it saturates at the size of the bounded phase space. Conservation of energy does not prevent trajectory divergence.
**Test in Aether:** `pendulum` → `sensitivity` — track **Max Divergence** and **Lyapunov λ** while **Energy Drift** stays near zero (compare `near_periodic`).

### 7. Rayleigh–Bénard convection threshold
**Puzzle:** A fluid heated from below stays motionless for small temperature gradients. Why does it suddenly overturn into convection rolls only above a threshold?
**Answer:** Buoyancy destabilizes the conductive state while viscosity and thermal diffusion stabilize it. Linear stability gives `Ra_c ≈ 1708`; above it the conduction state is unstable to rolls that increase heat transport (Nusselt number > 1).
**Test in Aether:** `rayleigh_benard` → `conduction` (Ra = 1000), `onset` (Ra = 1800), then `rolls` (Ra = 8000).

### 8. Dzhanibekov intermediate-axis flip
**Puzzle:** A rigid body spun about its intermediate principal axis is torque-free and conserves both energy and angular momentum. Why does it periodically flip 180° anyway?
**Answer:** Rotation about the intermediate inertia axis is unstable in Euler's equations; a small perturbation grows and the body tumbles between the two stable axes (the tennis-racket theorem) without changing `E` or `|L|`.
**Test in Aether:** `rigid_body` → `dzhanibekov` — watch the flip while **Rotational energy** and **Angular momentum L** stay flat.

### 9. Quantum barrier tunneling
**Puzzle:** How can a particle appear on the far side of a potential barrier taller than its kinetic energy?
**Answer:** The Schrödinger wavefunction decays evanescently inside the classically forbidden wall but remains nonzero at the far edge; a finite-width barrier therefore transmits a fraction of the packet even when `⟨H⟩ < V₀`.
**Test in Aether:** `quantum` → `barrier` — lower **Barrier Height V₀** or **ħ** and watch the transmitted packet grow.

### 10. E×B drift is charge-independent
**Puzzle:** In crossed electric and magnetic fields, positive and negative charges gyrate in opposite senses. Why do both drift in the same direction at the same speed `E/B`?
**Answer:** The Lorentz force `dv/dt = (q/m)(E + v×B)` makes cyclotron rotation reverse with `q`, but the guiding-center drift `v_d = E×B/B²` is independent of charge, mass, and initial speed.
**Test in Aether:** `plasma` → `exb` — flip **Charge q/m** and compare the drift direction and **Cyclotron r_c**.

### 11. Sod shock-tube contact discontinuity
**Puzzle:** In a 1D Riemann problem, why do pressure and velocity stay continuous across the contact surface while density jumps?
**Answer:** The three characteristic families (`u−c_s`, `u`, `u+c_s`) separate a rarefaction fan, a contact discontinuity, and a shock. Across the contact, `u` is constant and mechanical balance requires equal pressure, but entropy (hence density) differs.
**Test in Aether:** `shock_tube` → `sod` — view `density`, `pressure`, and `kymograph` to locate all three waves.

### 12. Twin clock and proper time
**Puzzle:** Time dilation is symmetric between two inertial frames, so why does the traveling twin return younger?
**Answer:** Proper time `∫√(1 − v²/c²) dt` is path-dependent. The stay-at-home twin follows one inertial worldline; the traveler must accelerate and turn around, breaking the symmetry, so the traveler accumulates less proper time.
**Test in Aether:** `relativity` → `twin_clock` — compare the two clocks through the turnaround.

### 13. Einstein ring from a black hole
**Puzzle:** A single black hole sits directly between an observer and a distant star. Why does the observer see a ring instead of a point or nothing?
**Answer:** Spacetime curvature deflects light by `α ≈ 4GM/(c²b) = 4Rs/b`. Axisymmetric lensing maps every ray at the Einstein radius `θ_E = √(4Rs/D)` onto the source, forming a ring.
**Test in Aether:** `blackhole` → `einstein_ring` — adjust **Mass (Rs)** and watch the ring radius scale.

### 14. Faraday cage zero interior field
**Puzzle:** How does a grounded conducting shell cancel an electric field from a charge placed inside it, even though the charge still emits field lines?
**Answer:** Mobile charges on the conductor rearrange until the tangential `E` and the interior field vanish, leaving a constant potential inside. By uniqueness of Laplace's solution with constant boundary data, the field inside is exactly zero.
**Test in Aether:** `electrostatic` → `faraday_cage` — inspect `field` view outside versus inside the shell.

### 15. Sandpile avalanches with no tuning
**Puzzle:** Why do avalanche sizes in a slowly driven sandpile follow a power law without anyone tuning a critical parameter?
**Answer:** The open-boundary abelian sandpile is self-organized critical: slow grain addition drives the pile to a marginally stable state where single-grain perturbations trigger cascades of all scales, from one cell to system-spanning.
**Test in Aether:** `sandpile` → `random_rain` — watch **Last Avalanche** and **Mean Avalanche** vary across orders of magnitude (compare `avalanche`).
