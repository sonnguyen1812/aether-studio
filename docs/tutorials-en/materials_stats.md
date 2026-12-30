# Materials & Statistical Physics Tutorial

## 1. Introduction & Learning Goals

Statistical physics explains how simple microscopic rules — spin flips, colliding disks, random walks, and local phase fluxes — give rise to macroscopic materials behavior: phase transitions, domain coarsening, crystal order, diffusion, and mechanical failure. In Aether Studio, the **Statistical**, **Patterns**, and **Mechanics** suites bring twelve complementary simulations together into one interactive laboratory.

By completing this tutorial you will be able to:

- Locate critical points and spontaneous symmetry breaking in 2D and 3D Ising models (`ising`, `ising_3d`), percolation clusters (`percolation`), and self-organized avalanches (`sandpile`).
- Compare kinetic theory, Langevin diffusion, Lennard-Jones fluids, and continuum phase separation (`hard_disks`, `brownian`, `molecular_dynamics`, `cahn_hilliard`).
- Inspect aperiodic crystal order in real and reciprocal space (`quasicrystal`) and connect stochastic micro-rules to binomial/Gaussian statistics (`galton`).
- Explore macroscopic material mechanics — Euler buckling, elastic snap-through, and torque-free rigid-body stability (`elastic_beam`, `rigid_body`).

## 2. Setup & English/Vietnamese UI

1. **Launch & Select a Simulation**: Open Aether Studio in your browser (WASM build) or run the desktop/web client. Filter the sidebar by category (**Statistical**, **Patterns**, or **Mechanics**) or pick a simulation ID from the presets below.
2. **English / Vietnamese Interface**: Use the language selector in the top bar to switch between English (`EN`) and Vietnamese (`VI`). All labels, metrics, and documentation panels update immediately.
3. **Phenomenon & Explanation Panel**: For every simulation, the **Phenomenon & Explanation** panel summarizes the governing equation, physical mechanism, and how to read the live observables in your chosen language. Keep it open while tuning sliders to connect equations to visuals.
4. **Canvas & Controls**: Each simulation has a **Controls** panel (range sliders, selectors, toggles, preset buttons), a live **Metrics** readout, and a canvas. Use **Play / Pause / Step / Reset** to control time; canvas pointer gestures vary per simulation (painting spins, drawing phases, dragging beam nodes, or applying torque).

## 3. Step-by-Step Guided Tutorials

### Exercise 1 — Critical Fluctuations & Domain Coarsening (`ising`, `ising_3d`)

1. **2D Critical Point**: Open **Ising Model** (`ising`) and select preset **Critical Point (Tc=2.269)** (`Dynamics`: `Checkerboard`, `Temperature`: `2.269 J/kB`, `Domain Walls`: on).
2. **Observe**: Fractal clusters of up/down spins continually form and dissolve while cyan domain-wall lines percolate across the 96×96 grid. Watch `|Magnetization|` hover near zero while `Susceptibility chi` and `Specific Heat Cv` spike.
3. **Compare Dynamics**: Switch to preset **Wolff Critical** (`Dynamics`: `Wolff Cluster`, `T = 2.269`). Large correlated domains flip as single clusters, avoiding critical slowing down. Then load **First-Order Quench** (`T = 0.5`, `Metropolis`): random spins rapidly coarsen into ordered domains. Try **Spin Glass (Random J)** (`J Disorder = 0.7`) to see bond frustration block long-range order, and switch `Dynamics` to `Kawasaki` to conserve total magnetization (droplet condensation).
4. **3D Crossover**: Open **3D Ising Model** (`ising_3d`) with preset **Near Critical Point** (`Temperature = 4.5 J`, close to the 3D cubic $T_c \approx 4.51\,J$). Run **Thermal Quench**, which ramps temperature from `7.0` down to `1.5` over 240 frames, and watch cubic domains nucleate and align. Click the 3D lattice to flip a 3×3×3 block of spins and trigger a local domain avalanche.
5. **Mechanism**: Below $T_c$, ferromagnetic coupling ($J>0$) outweighs entropic disorder; near $T_c$ the correlation length diverges, amplifying $C_v \propto \mathrm{Var}(E)/T^2$ and $\chi \propto \mathrm{Var}(M)/T$.
6. **Question**: Why do Wolff cluster updates relax a critical Ising lattice much faster than single-spin Metropolis sweeps?

### Exercise 2 — Percolation, Self-Organized Criticality & Langevin Diffusion (`percolation`, `sandpile`, `brownian`)

1. **Percolation Threshold**: Open **Percolation & Clusters** (`percolation`) in `Site` mode. Load **Near Threshold** (`Occupancy p = 0.5927`) and then **Spanning Cluster** (`p = 0.68`). Watch the yellow spanning cluster snap across the grid and the `Order Parameter` ($S_{\max}/N$) jump sharply near the red marker ($p_c \approx 0.592746$). Compare with **Lattice Clusters** (`Bond` mode, `p = 0.5`) and **Invasion Growth** (`Mode`: `Invasion`, `Growth Rate = 4.0`).
2. **Self-Organized Criticality**: Open **Abelian Sandpile** (`sandpile`) and choose preset **Avalanche** (`Reset Mode`: `Random Prefill`, `Grains / Frame = 32`, `Pattern Mode`: `Topple Count`, `Topple Threshold = 4`). Watch orange avalanche highlights cascade through a near-critical background while `Last Avalanche` and `Mean Avalanche` fluctuate widely with no external tuning. Try **Two Sources** (`Source`: `Two Sources`, `Pattern Mode`: `Topple Count`) to see Abelian superposition of sandpile patterns.
3. **Brownian Diffusion**: Open **Brownian Motion & Langevin** (`brownian`) with preset **Free Diffusion** (`Temperature T = 6.0`, `Drag γ = 0.6`). Watch the top-right inset compare empirical `MSD` against the cyan line $\mathrm{MSD}(t) = 4Dt$ with $D = kT/\gamma$. Double `Drag γ` to `1.8` (slower diffusion) or raise `Temperature T` to `12.0` (faster diffusion) to verify the slope scales with $T/\gamma$.
4. **Confinement & Active Matter**: Switch to **Optical Trap** (`Optical trap k = 3.5`, `T = 4.0`) and observe MSD bend into a plateau as the harmonic restoring force balances thermal noise (the blue circle shows the trap scale). Switch to **Active Matter** (`Active speed = 55.0`, `T = 3.0`) to see cyan self-propelled particles move in persistent runs instead of passive random walks.
5. **Mechanism**: Percolation is a geometric continuous transition; sandpiles self-organize to threshold 4 without tuning; overdamped Langevin motion satisfies the Einstein relation $\mathrm{MSD}(t) = 4(kT/\gamma)t$.
6. **Question**: How does the percolation order parameter $S_{\max}/N$ near $p_c \approx 0.5927$ mirror a continuous thermodynamic order parameter near $T_c$?

### Exercise 3 — Kinetic Theory, Molecular Fluids & Phase Separation (`hard_disks`, `molecular_dynamics`, `cahn_hilliard`)

1. **2D Maxwell-Boltzmann Gas**: Open **Hard-Disk Molecular Dynamics** (`hard_disks`) with **Gas Equilibrium** (`Particles = 120`, `Disk Radius = 0.018`, `Temperature = 1.0`, `Show MB Curve` on). Confirm the cyan speed histogram tracks the parchment 2D Maxwell-Boltzmann curve $f(v)=(v/T)e^{-v^2/(2T)}$. Switch to **Heating** (`T = 2.8`) and **Cooling** (`T = 0.35`) to watch the peak shift and broaden. Run **Piston Compression** (oscillating right wall, 100 disks) to see `Pressure` oscillate inversely with area, then **Lorentz Gas** (10 disks in a hexagonal scatterer array) to observe trapping and ballistic corridors.
2. **Lennard-Jones Fluid, Crystal & Coalescence**: Open **Lennard-Jones Molecular Dynamics** (`molecular_dynamics`, `Show g(r)` on). Compare **Gas** (`Density = 0.08`, `T = 1.8`), **Liquid** (`Density = 0.72`, `T = 0.9`), and **Crystal** (`Density = 0.85`, `T = 0.15`, hexagonal lattice). Inspect the $g(r)$ inset: a gas relaxes to 1 immediately, a liquid shows broad coordination shells, and the crystal shows sharp peaks. Load **Coexistence** (`Density = 0.45`, `T = 0.75`) to watch a dense droplet coexist with vapor, and **Cluster Collapse** (`Density = 0.12`, `T = 0.25`) to watch surface tension round a circular cluster. Left-drag a particle to inject energy; right-drag repels neighbors.
3. **Spinodal Decomposition**: Open **Cahn-Hilliard Phase Separation** (`cahn_hilliard`) with **Spinodal Decomposition** (`Mean composition = 0.0`, `Noise amplitude = 0.2`, `Mobility M = 1.0`, `Interface kappa = 1.0`). Watch `Free Energy` drop as `Interface Length` grows and `Domain Count` falls (coarsening). Compare **Droplets** (`Mean composition = -0.35`, `Noise amplitude = 0.04`) and **Wetting Film** (`-0.5`, `0.05`). Switch `View` from `Composition c` to `Chemical potential` and paint (+1) or erase (-1) with left/right drag.
4. **Mechanism**: Hard disks test exact elastic momentum/energy conservation; Lennard-Jones forces balance short-range Pauli repulsion ($r^{-12}$) and van der Waals attraction ($r^{-6}$); Cahn-Hilliard evolves $\partial c/\partial t = M\nabla^2\mu$ with $\mu = c^3 - c - \kappa\nabla^2 c$, conserving mean composition while lowering free energy.
5. **Question**: Why does spinodal decomposition produce bicontinuous domains spontaneously with no nucleation barrier, whereas droplet growth starts from distinct islands?

### Exercise 4 — Quasicrystals & Statistical Sampling (`quasicrystal`, `galton`)

1. **Aperiodic Order**: Open **Quasicrystal & Diffraction** (`quasicrystal`) with **Five-Fold** (`Fold (n) = 5`, `Wave Number = 6.0`). Observe the quasiperiodic interference pattern in `Real Space`, then switch `Mode` to `Diffraction (FFT)` (or load **Diffraction Peaks**). Sharp Bragg-like peaks appear with exact 5-fold symmetry — impossible for any periodic Bravais lattice.
2. **Tuning Folds & Phason**: Try **Seven-Fold**, **Eight-Fold**, and **Ten-Fold** (`Fold (n)` = 7, 8, 10). Sweep `Phason Shift` or `Amplitude Mod` (`0.25`) and drag on the canvas to shift the pattern origin and phase. Switch `Resolution` to `128 x 128` to sharpen peaks.
3. **Galton Board & Central Limit**: Open **Galton Board & Monte Carlo** (`galton`) with **Fair Galton** (`Rows = 10`, `Right Bias = 0.5`, `Normal Curve` on). Wait for hundreds of balls to land in the binomial histogram and fit the normal curve. Raise `Rows` to `14` (**Wide Board**) to see relative width shrink as $1/\sqrt{n}$. Set `Right Bias = 0.65` (**Biased Board**) to shift the peak to $np = 6.5$. Switch `Mode` to `Monte Carlo Pi` or `2D Random Walk` to verify stochastic estimation and $\sqrt{N}$ spreading.
4. **Mechanism**: Quasicrystals have long-range orientational order without translational periodicity (projected from higher-dimensional hypercubes); the Galton board demonstrates independent Bernoulli trials converging to $\mathcal{N}(np, np(1-p))$.
5. **Question**: What do the sharp diffraction spots in `Diffraction (FFT)` reveal about the difference between long-range order and periodic translational symmetry?

### Exercise 5 — Elastic Instability & Rigid-Body Dynamics (`elastic_beam`, `rigid_body`)

1. **Euler Buckling**: Open **Elastic Beam Buckling** (`elastic_beam`) with **Buckling Column** (`Bending Stiffness = 2.0`, `Compression = 0.35`, `Damping = 0.02`, `Gravity = 0.0`). Reset `Compression` to `0.0` and slowly increase it toward `0.35`–`0.45`. Observe the straight column remain symmetric until it crosses the critical Euler load, then buckle laterally: `Max Deflection` and `Mode` jump sharply while `End Shortening` increases.
2. **Cantilever, Bridge & Snap-Through**: Compare **Cantilever Sag** (`Gravity = 500`, `Stiffness = 2.5`), **Bridge Span** (`Stiffness = 3.0`, `Gravity = 700`), and **Driven Oscillator** (`Drive Amp = 18.0`, `Drive Freq = 1.2`). Load **Snap Arch** (`Stiffness = 1.6`, `Gravity = 400`) and drag a mid-span node downward with the pointer to trigger a sudden snap-through to the inverted arch (bistable elastic energy landscape).
3. **Dzhanibekov Flip**: Open **Rigid Body Dynamics** (`rigid_body`) with **Dzhanibekov Flip** (`Inertia I1 = 1.0, I2 = 2.5, I3 = 3.5`, `Spin ω2 = 3.0`, `Damping = 0`, `Gravity Torque = 0`). Watch the box spin about its intermediate axis $I_2$ and periodically flip 180° while `Rotational energy` and `Angular momentum L` stay constant to 4+ digits and `Quat norm error` remains $\sim 10^{-16}$. Compare **Stable Spin** ($\omega_3 = 4.0$, max inertia) and **Precessing Gyro** (`Gravity Torque = 1.5`). Use right-drag to kick the angular velocity.
4. **Mechanism**: Discrete elastica balances bending stiffness ($EI\partial^2 u/\partial x^2$) against compressive axial load; Euler's equations $I_1\dot\omega_1 = (I_2-I_3)\omega_2\omega_3$ make the intermediate-axis rotation unstable to small perturbations, causing the famous tennis-racket / Dzhanibekov flip.
5. **Question**: Why are rotations about the smallest ($I_1$) and largest ($I_3$) principal axes stable in torque-free 3D motion while the intermediate axis ($I_2$) flips?

## 4. Tips & Common Pitfalls

- **Wait for steady state**: Early frames in `ising`, `cahn_hilliard`, and `molecular_dynamics` still reflect initial conditions. Let equilibration run before comparing `Cv`, `chi`, `g(r)`, or `Free Energy`.
- **Critical slowing down**: Near $T_c = 2.269$ in `ising`, single-spin `Metropolis` sweeps correlate slowly; switch to `Wolff Cluster` or raise `Sweep Speed` when measuring fluctuations.
- **Thermostat vs conservation**: In `molecular_dynamics`, `Berendsen`/`Langevin` regulate temperature while `None` isolates Hamiltonian energy; keep `Timestep <= 0.004` to avoid Verlet blow-up when injecting energy by dragging.
- **Parameter changes that reset state**: In `hard_disks`, changing `Particles` or `Disk Radius` re-initializes positions; in `elastic_beam`, changing `Nodes` rebuilds the beam. Adjust `Temperature` or `Bending Stiffness` live when you want continuous comparison.
- **View modes matter**: In `cahn_hilliard`, `Composition c` shows phase domains while `Chemical potential` highlights interface curvature; in `sandpile`, `Final Height` shows static patterns while `Topple Count` reveals fractal activity history.
- **Pointer gestures vary**: Left-drag flips spins (`ising`), toggles sites (`percolation`), paints/erases phases (`cahn_hilliard`), pushes disks (`hard_disks`), drags beam nodes (`elastic_beam`), or orbits/torques (`rigid_body` right-drag).

## 5. Related Docs Links

- Phase transitions & criticality: [Ising Model](../sims-en/ising.md), [3D Ising Model](../sims-en/ising_3d.md), [Percolation & Clusters](../sims-en/percolation.md), [Abelian Sandpile](../sims-en/sandpile.md)
- Fluids, diffusion & crystals: [Hard-Disk Molecular Dynamics](../sims-en/hard_disks.md), [Brownian Motion & Langevin](../sims-en/brownian.md), [Lennard-Jones Molecular Dynamics](../sims-en/molecular_dynamics.md), [Cahn-Hilliard Phase Separation](../sims-en/cahn_hilliard.md), [Quasicrystal & Diffraction](../sims-en/quasicrystal.md)
- Statistics & materials mechanics: [Galton Board & Monte Carlo](../sims-en/galton.md), [Elastic Beam Buckling](../sims-en/elastic_beam.md), [Rigid Body Dynamics](../sims-en/rigid_body.md)
