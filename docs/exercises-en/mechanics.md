# Mechanics & Oscillations — Exercises

Hands-on exercises for the mechanics, chaos, and statistical simulations in Aether. Work through each tier in order, select the named preset in the simulator UI, and read the listed live metrics to verify each physical mechanism.

## Tier 1 — Conceptual Foundations

### 1. Normal modes in a coupled pendulum chain (`coupled_pendulums`)
- **Question:** Why does a chain of $N$ identical pendulums linked by springs oscillate at discrete normal-mode frequencies, and why does the fundamental mode oscillate slower than the second mode?
- **UI Steps:** Open `coupled_pendulums` and compare presets **Fundamental Mode** (`fundamental`) and **Second Mode** (`second`) at `Pendulum Count = 24`, `Initial Amplitude = 15°`, `Coupling κ = 0.2`. Watch `Max Angle` and the bottom angle/speed ribbon.
- **Answer:** Linearizing $\theta_i'' = -g\theta_i + \kappa(\theta_{i+1}-2\theta_i+\theta_{i-1})$ for an open chain gives spatial modes $\sin(\pi k i / N)$ with $\omega_k^2 \approx g + 4\kappa\sin^2(\pi k / (2N))$ (for unit length). The fundamental mode ($k=1$) moves nearly in phase so adjacent spring stretches are minimal; the second mode ($k=2$) has an interior node and larger spring restoring forces, so it oscillates faster.

### 2. Intermediate-axis instability (`rigid_body`)
- **Question:** Why does a torque-free rigid body spin stably about its largest and smallest principal axes, but flip erratically about its intermediate axis?
- **UI Steps:** Open `rigid_body` and compare **Stable Spin** (`stable_spin`, $I=[1,2,3]$, $\omega=[0,0,4]$) with **Dzhanibekov Flip** (`dzhanibekov`, $I=[1,2.5,3.5]$, $\omega=[0.25,3,0.05]$). Read `|ω|`, `Rotational energy`, and `Angular momentum L`.
- **Answer:** Euler's equations give $I_1\dot\omega_1=(I_2-I_3)\omega_2\omega_3$, cyclically. For $I_1<I_2<I_3$, a small perturbation in $\omega_2$ satisfies $\ddot\omega_2 \propto -\frac{(I_3-I_2)(I_2-I_1)}{I_1 I_3}\omega_2$, yielding exponential growth and periodic $180^\circ$ body flips. Energy and $|\mathbf{L}|$ remain conserved; only the body-frame components of $\boldsymbol{\omega}$ oscillate.

### 3. Elastic speed conservation vs. chaotic divergence (`billiards`)
- **Question:** Every reflection in an ideal billiard is elastic, so why are Sinai and stadium tables chaotic while a circular table is integrable?
- **UI Steps:** Open `billiards` and compare **Circular (Integrable)** (`circular`) with **Sinai Billiard** (`sinai`) and **Lyapunov Pair** (`lyapunov_pair`). Read `Speed |v|`, `Divergence`, and `Lyapunov λ`.
- **Answer:** Specular reflection $\mathbf{v}'=\mathbf{v}-2(\mathbf{v}\cdot\hat{\mathbf{n}})\hat{\mathbf{n}}$ preserves speed $|\mathbf{v}|$ exactly. Chaos depends on geometry: a circular boundary preserves the incidence angle and angular momentum about the center (Cauchy's theorem), keeping $\lambda \approx 0$. A dispersing obstacle (`sinai`) or curved caps (`stadium`) defocus adjacent rays and amplify angular differences exponentially.

### 4. Binomial pegs to Gaussian bell (`galton`)
- **Question:** Why does a symmetric peg board generate a bell-shaped histogram, and what determines its center and width?
- **UI Steps:** Open `galton` in **Galton Board** mode and run **Fair Galton** (`fair`: 10 rows, `Right Bias = 0.5`) alongside **Gaussian Fit** (`gaussian`: 14 rows, bias 0.5). Read `Balls Landed`, `Mean Bin`, `Std Dev`, and `Chi² Error`.
- **Answer:** Each peg performs an independent Bernoulli trial with right-step probability $p$. After $n$ rows the bin index is $\mathrm{Binomial}(n,p)$ with mean $\mu=np$ and standard deviation $\sigma=\sqrt{np(1-p)}$. By the central limit theorem the distribution approaches a Gaussian as $n$ grows, matched by the overlaid normal curve and `Chi² Error`.

## Tier 2 — Applied on Aether

### 5. Regular vs. chaotic double pendulum (`pendulum`, `double_pendulum`)
- **Question:** How does exponential separation of nearby trajectories distinguish `Near-Periodic` from `Classic Chaotic` motion without violating energy conservation?
- **UI Steps:** In `pendulum`, select **Near-Periodic** (`near_periodic`: $\theta_1=0.28$, $\theta_2=0.34$ rad, 1 ghost at $10^{-4}$ perturbation) and run ~10 s; record `Energy Drift`, `Max Divergence`, and `Lyapunov λ`. Switch to **Classic Chaotic** (`classic`: $\theta_1=2.0$, $\theta_2=2.5$ rad, damping 0) and repeat. Cross-check in `double_pendulum` using **Small Oscillation** (`periodic_small`) vs. **Chaotic** (`chaotic`).
- **Expected Observation:** In `near_periodic`, `Max Divergence` stays small ($\sim 10^{-3}$–$10^{-2}$ m) with `Lyapunov λ` near zero. In `classic`, `Max Divergence` climbs rapidly toward $\sim 1$ m and `Lyapunov λ` settles to a positive plateau ($\sim 1$–$3\ \mathrm{s}^{-1}$), while `Energy Drift` stays near $0\%$.
- **Answer:** Small-angle motion stays near KAM tori where perturbations grow at most linearly; large-angle motion crosses hyperbolic saddles where $d(t)\sim d_0 e^{\lambda t}$. RK4 integration ($h \le 0.004$ s) conserves energy accurately while faithfully tracking the chaotic stretching.

### 6. Energy sloshing in a coupled chain (`coupled_pendulums`)
- **Question:** How do `Coupling κ` and `Damping` control the rate and decay of energy transfer along the chain?
- **UI Steps:** Open `coupled_pendulums`, select **Energy Beat** (`beat`: left half displaced, `Pendulum Count = 24`, `Initial Amplitude = 15°`, `Damping = 0.01`, `Coupling κ = 0.2`). Watch the teal speed ribbon and copper angle ribbon. Reset with `Coupling κ = 0.6`, then compare `Damping = 0.0` vs. `0.2` using `Total Energy`.
- **Expected Observation:** At $\kappa=0.2$ the displaced left half pumps energy into the right half and back in a slow beat. Increasing $\kappa$ to $0.6$ speeds up the wavepacket sweep across the chain because group velocity $v_g = \kappa\sin k/\omega(k)$ increases with $\kappa$. With `Damping = 0.0`, `Total Energy` stays constant; with `0.2`, it decays steadily.
- **Answer:** The half-chain step excites a packet of low-$\kappa$ lattice modes that disperses and reflects at the open ends. Spring coupling acts as a spatial Laplacian diffusing energy, while damping removes mechanical energy proportionally to angular velocity.

### 7. Fractal basins in a magnetic pendulum (`magnetic_pendulum`)
- **Question:** Why can a 0.005 shift in release position send the bob to a different magnet, and how does periodic driving change the final state?
- **UI Steps:** Open `magnetic_pendulum`, select **Fractal Basins** (`fractal_basins`: $m_s=5.0$, $r_m=0.7$, damping $0.02$, pull $0.3$, $x_0=0.05$, $y_0=0.02$, `Show Basins` on). Let the trail settle and read `Nearest Magnet`, `Distance`, and `Speed`. Reset with `Initial X = 0.055`. Compare with **Two Magnets** (`two_magnets`: $m_s=4.5$, damping $0.14$) and **Driven Swirl** (`driven_swirl`: time-dependent forcing).
- **Expected Observation:** In `fractal_basins` the bob settles to `Speed` $\approx 0$ near one magnet, yet `0.05` vs. `0.055` can capture different magnets because the basin boundary is interleaved at all scales. `two_magnets` splits cleanly along $x=0$. In `driven_swirl`, periodic forcing pumps energy continuously so `Speed` never vanishes and `Nearest Magnet` keeps switching.
- **Answer:** Three symmetric potential wells separated by low saddles create sensitive dependence on initial conditions during repeated saddle traversals; low damping leaves the basins fractal. Periodic forcing adds phase space, replacing fixed-point attractors with a bounded attractor.

### 8. Euler buckling and snap-through (`elastic_beam`)
- **Question:** How do compression and bending stiffness govern lateral buckling, and why does an arch snap discontinuously?
- **UI Steps:** Open `elastic_beam` and select **Buckling Column** (`buckling_column`: `Bending Stiffness = 2.0`, `Compression = 0.35`, `Gravity = 0`, `Damping = 0.02`). Record `Max Deflection`, `End Shortening`, `Max Curvature`, and `Mode`. Reset with `Compression = 0.0`, and compare `Bending Stiffness = 0.8` vs. `6.0`. Next load **Snap Arch** (`snap_arch`: stiffness 1.6, gravity 400) and drag a node past the midpoint.
- **Expected Observation:** At compression 0, the column stays nearly flat (`Mode = 1`, small deflection). At 0.35 it buckles laterally (`Max Deflection` rises to tens of px, `Mode` $\ge 2$, nonzero `Max Curvature`). Higher `Bending Stiffness` resists buckling; lower stiffness buckles further. Dragging the `snap_arch` crown past the unstable midpoint snaps it into the inverted shape.
- **Answer:** Elastic bending energy $\frac{1}{2}EI\int\kappa^2\,ds$ balances axial shortening; above the Euler load the straight rod loses stability to a sinusoidal buckled mode. Snap-through is a subcritical instability across an energy barrier separating two stable equilibrium branches.

### 9. Cloth strain, inflation, and tearing (`cloth`)
- **Question:** How do pressure inflation and the tear threshold change a mass-spring sheet from elastic deformation to failure?
- **UI Steps:** Open `cloth`. Load **Pinned Grid** (`pinned_grid`: 16×12, stiffness 0.70, wind 2.5) and read `Strain Ratio`, `Kinetic E`, and `Broken Springs`. Switch to **Balloon Inflate** (`balloon_inflate`: 18×14, gravity 0.4, pressure 1.6) and observe the inflated sheet. Finally load **Torn Strip** (`torn_strip`: 10×22, wind 5.0, tear_strength 0.35, top row pinned) and watch `Broken Springs` and `Springs`.
- **Expected Observation:** In `pinned_grid`, structural, shear, and bend springs stretch under load while `Broken Springs` stays 0. In `balloon_inflate`, positive `Pressure` expands the sheet radially while `Strain Ratio` remains bounded. In `torn_strip`, `Strain Ratio` crosses the tear threshold and springs break (`Broken Springs` increases), splitting the strip.
- **Answer:** Verlet constraint projection solves structural, shear, and bend springs each substep; any spring exceeding $|d-L_{\text{rest}}|/L_{\text{rest}} > \text{tear\_strength}$ is removed, concentrating stress at the tear tip. Positive pressure pushes nodes outward and scales rest lengths, inflating the sheet smoothly.

## Tier 3 — Advanced & Extensions

### 10. Finite-time Lyapunov estimate and ghost ensembles (`pendulum`)
- **Question:** How does the simulator estimate $\lambda$, and how do ghost count, perturbation size, and damping affect the metrics?
- **UI Steps:** Open `pendulum` and load **Coupled Pair / Sensitivity** (`sensitivity`: 4 ghosts, perturbation $10^{-4}$) and **Swarm of 5** (`swarm`: 4 ghosts, perturbation $10^{-3}$). Compare `Max Divergence`, `Lyapunov λ`, and `Energy Drift`. Set `Ghost Pendulums = 0`, then test `Damping = 0.2` and watch `Total Energy`.
- **Expected Observation:** `Lyapunov λ` is computed as $\lambda = \frac{1}{t}\ln(d_{\max}/d_0)$ using the maximum Euclidean bob-2 separation among ghosts; it grows to a positive plateau in chaotic presets and stays near zero in `near_periodic`. With `Ghost Pendulums = 0`, divergence and Lyapunov display `—`. Increasing perturbation to $10^{-3}$ causes earlier saturation. With `Damping = 0.2`, `Total Energy` decays monotonically.
- **Answer:** Exponential separation is intrinsic to the phase-space flow, whereas `Energy Drift` measures only numerical integration error (tiny with RK4 substeps). Finite-time estimates depend on the linear-growth window before nonlinear saturation caps $d_{\max}$.

### 11. Resonant vs. scattering three-body orbits (`three_body`)
- **Question:** Why do `Figure-Eight Choreography` and `Lagrange Triangle` stay periodic while `Pythagorean Problem` and `Chaotic Scattering` produce close encounters, and what does `Softening` do?
- **UI Steps:** Open `three_body`. Run **Figure-Eight Choreography** (`figure_eight`, $G=1$, equal masses, softening 0.05) for ~6 s and read `Energy`, `Momentum`, and `Min Distance`. Compare **Lagrange Triangle** (`lagrange`), **Hierarchical Binary** (`hierarchical`), and **Pythagorean Problem** (`burrau`, masses 3, 4, 5). On `burrau`, lower `Softening` from 0.05 to 0.01 and compare `Min Distance` and `Energy`.
- **Expected Observation:** `figure_eight` and `lagrange` return near their starting geometry with `Momentum` $\approx 0$, `Energy` $\approx 1.0000$, and bounded `Min Distance`. In `burrau` and `chaotic`, close passes make `Min Distance` drop sharply and trajectories become irregular or eject a body. Reducing `Softening` to 0.01 allows closer passes and larger peak accelerations.
- **Answer:** Equal-mass choreographies and Lagrange equilibria lie on stable periodic orbits; hierarchical systems separate inner and outer timescales. Generic scattering undergoes gravitational slingshots converting potential to kinetic energy rapidly. Softening $\varepsilon^2$ in $(r^2+\varepsilon^2)^{3/2}$ caps the force at small $r$ to prevent numerical divergence.

### 12. Binomial scaling and Monte Carlo convergence (`galton`)
- **Question:** Verify $\mu=np$, $\sigma=\sqrt{np(1-p)}$, and the $1/\sqrt{N}$ convergence of Monte Carlo $\pi$ estimation.
- **UI Steps:** In `galton` (Galton Board), run **Fair Galton** (`fair`: $n=10,p=0.5$), **Biased Board** (`biased`: $n=10,p=0.68$), and **Wide Board** (`wide`: $n=16,p=0.5$) until `Balls Landed` $>500$; record `Mean Bin`, `Std Dev`, and `Chi² Error`. Then load **Monte Carlo Pi** (`monte_carlo_pi`) and track `Pi Estimate`, `Abs Error`, and `Total Points`.
- **Expected Observation:** Theoretical values: `fair` $\mu=5.00, \sigma\approx 1.58$; `biased` $\mu=6.80, \sigma\approx 1.48$ (histogram shifted right); `wide` $\mu=8.00, \sigma=2.00$ (broader bell). In `monte_carlo_pi`, `Pi Estimate` $= 4N_{\text{in}}/N_{\text{total}}$ fluctuates around $3.14159$ with typical error $\sim 0.82/\sqrt{N}$ ($\approx 0.008$ at $N=10^4$).
- **Answer:** Independent Bernoulli steps add variances linearly, so widening $n$ scales $\sigma\propto\sqrt{n}$ while bias $p$ shifts $\mu$ linearly. Monte Carlo area estimation converges slowly as $N^{-1/2}$ regardless of dimension, so reducing error by $2\times$ requires $4\times$ more sample points.
