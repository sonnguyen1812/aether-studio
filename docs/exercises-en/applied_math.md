# Applied Mathematics in Simulation — Aether Exercises

Aether's simulations are small numerical laboratories: every preset is a concrete
initial-value problem whose behaviour can be predicted with analysis before you
run it. Read the **Metrics** panel after each step to compare theory with the
live number. Quantities are in simulation units unless noted.

## Tier 1 — Conceptual

### 1. Fixed points and stability of the logistic map
**Question.** For $x_{n+1} = r x_n (1-x_n)$, derive the nonzero fixed point
$x^*$ and show it is stable for $1 < r < 3$.

**Steps.** Sim → **Chaos Maps & Bifurcation** → Preset **Logistic Bifurcation** →
drag `r / a / K` to `2.8`, View **Cobweb**.
**Metric.** `Regime` (should read `Period-1`) and `Orbit Mean`.

**Answer.** $x^* = 1 - 1/r$. The multiplier is $f'(x^*) = 2 - r$, so the fixed
point is attracting while $|2-r| < 1$, i.e. $1 < r < 3$. At $r = 2.8$,
$x^* = 1 - 1/2.8 \approx 0.643$, matching `Orbit Mean`; at $r = 3$ the multiplier
hits $-1$ and a period-doubling bifurcation begins the route to chaos.

### 2. Escape time, boundary dimension and Julia sets
**Question.** Why does the Mandelbrot set's boundary look infinitely crinkled at
every zoom, and how does the same iteration produce a Julia set?

**Steps.** Sim → **Fractal Explorer** → Preset **Mandelbrot Seashore**, note
`Interior` and `Mean Escape`; then apply **Julia Spiral**.
**Metric.** `Zoom`, `Interior`, `Mean Escape`.

**Answer.** Points with $|z_n|$ bounded stay in the set (black interior, counted
as `Max Iter`); escaping points are coloured by the smooth escape count
$\mu = i + 1 - \ln(\ln|z|)/\ln 2$. Near the boundary, arbitrarily small
perturbations flip bounded/unbounded orbits, so structure repeats at all scales
(self-similarity). The Mandelbrot set is the parameter slice $c$ of
$z \mapsto z^2 + c$; **Julia Spiral** freezes $c = -0.7269 + 0.1889i$ and
iterates initial $z$ instead, producing a connected Julia set with the same
escape rule.

### 3. Golden angle and uniform disk packing
**Question.** In phyllotaxis, $r_n \propto \sqrt{n}$ and $\theta_n = n\alpha$.
Why does $\alpha = 137.50776^\circ$ maximise spacing?

**Steps.** Sim → **Phyllotaxis Golden Angle** → Preset **Sunflower**; compare with
**Alternate Spiral** (`222.49°`) and **Vortex Flower** (`99.5°`).
**Metric.** `Golden Error` and `Divergence Angle`.

**Answer.** $\sqrt{n}$ gives constant area per primordium (uniform density on the
disc). The angle $\alpha = 360^\circ(1 - 1/\varphi) \approx 137.50776^\circ$ is
the "most irrational" number (its continued fraction is all 1s), so no integer
multiple of $\alpha$ lands near a multiple of $360^\circ$; orbits never line up
on spokes and nearest-neighbour spacing is maximised. Any rational-like angle
gives visible radial spokes and large `Golden Error`.

### 4. Central limit theorem on the Galton board
**Question.** A ball takes $n$ independent left/right steps with right
probability $p$. What are the mean and variance of its bin index, and why does
the histogram look Gaussian?

**Steps.** Sim → **Galton Board & Monte Carlo** → Preset **Fair Galton**
($n=10$, $p=0.5$), let it run; then apply **Biased Board** ($p=0.68$).
**Metric.** `Mean Bin`, `Std Dev`, `Chi² Error`.

**Answer.** Bin index $k \sim \mathrm{Binomial}(n,p)$ has $\mu = np$,
$\sigma^2 = np(1-p)$. Fair: $\mu = 5$, $\sigma = \sqrt{2.5} \approx 1.58$.
Biased: $\mu = 10 \times 0.68 = 6.8$, $\sigma = \sqrt{2.176} \approx 1.48$.
By the de Moivre–Laplace / CLT limit the rescaled binomial approaches
$\mathcal{N}(np, np(1-p))$, which is the cyan curve (`Chi² Error` compares the
bins against it, normalised by degrees of freedom).

## Tier 2 — Applied on Aether

### 5. Period doubling and the Lyapunov exponent
**Question.** Locate the period-2 regime and the chaotic regime, and explain
what the sign of the Lyapunov exponent $\lambda$ means.

**Steps.** **Chaos Maps & Bifurcation** → Preset **Period Doubling**
($r=3.2$, cobweb) → read `Lyapunov λ` and `Regime`; then **Chaos & Windows**
($r=3.9$, Lyapunov view) → read λ; finally set `r` to `4.0` and check
`Orbit Mean`.

**Answer.** At $r=3.2$ the orbit alternates between two values (`Period-2`):
the 2-cycle multiplier is $f'(x_1)f'(x_2) = 4 + 2r - r^2 = 0.16$, so
$\lambda = \tfrac12\ln(0.16) \approx -0.916 < 0$. The logistic map's
period-doubling cascade accumulates at $r_\infty \approx 3.56995$. At $r=3.9$
λ > 0 (`Chaotic`): nearby orbits separate as $e^{\lambda n}$, so long-term
prediction fails. At $r=4$ the map is conjugate to the tent map; its invariant
density is arcsine on $[0,1]$, giving `Orbit Mean` $\approx 0.5$ and
$\lambda = \ln 2 \approx 0.693$.

### 6. Two-soliton KdV collision: speed and elasticity
**Question.** For $u_t + 6u u_x + u_{xxx} = 0$, what speed does a single
soliton of amplitude $A$ travel at, and what survives a two-soliton collision?

**Steps.** **KdV Solitons** → Preset **Single Soliton** ($A=1.2$,
$D=1$, $N=1$) → watch the kymograph slope; then Preset **Two-Soliton Collision**
($A_1=1.4$, $A_2=0.7$).
**Metric.** `Max Amplitude`, `L2 Norm`, `Mass`, `Peaks`.

**Answer.** The exact sech² solution $u = A\,\mathrm{sech}^2\!\big(\kappa(x - ct)\big)$
with $\kappa = \sqrt{N A / 2}$ moves at $c = 2 D N A$ (in the sim's
normalisation $2\cdot\text{disp}\cdot\text{nl}\cdot A$), so the taller soliton
is faster and overtakes the shorter one. The inverse-scattering result is that
KdV collisions are elastic: after interaction both pulses re-emerge with their
original amplitudes and speeds (only a phase shift), so `Peaks` returns to 2,
`Max Amplitude` recovers, and `L2 Norm` / `Mass` stay nearly constant (split-step
Fourier is symplectic up to small stepping error). Set `Damping` > 0 to see
energy leak away and the peaks flatten.

### 7. Point-vortex dipole: zero circulation, nonzero translation
**Question.** The **Vortex Dipole** has total circulation
$\Gamma_{\text{tot}} = \Gamma + (-\Gamma) = 0$. Why does it still move, and
what sets its speed?

**Steps.** **Point Vortex Dynamics** → Preset **Vortex Dipole**; observe both
vortices translating together; vary `Circulation Γ` and `Core Softening`.
**Metric.** `Total Circulation`, `Hamiltonian Energy`, `Momentum`, `Max Speed`.

**Answer.** Each vortex moves in the velocity field of the other:
$\dot x_i = \sum_j \Gamma_j (y_i-y_j)/r_{ij}^2$,
$\dot y_i = -\sum_j \Gamma_j (x_i-x_j)/r_{ij}^2$. For a pair separated by $d$,
each sees speed $\Gamma/(2d)$ (softened: $\Gamma d/(2d^2+\epsilon^2)$), and the
pair translates uniformly perpendicular to its axis. `Total Circulation` stays
0, yet `Momentum` $\big|\sum(-\Gamma y, \Gamma x)\big|$ is nonzero because it
depends on separation, not on the origin. `Hamiltonian Energy`
$H = -\sum_{i<j} \Gamma_i\Gamma_j \ln r_{ij}$ is conserved by the integration.

### 8. Quantum tunnelling through a barrier
**Question.** In the **Barrier Tunneling** preset the packet's kinetic energy
$\langle E \rangle = \hbar^2 k^2/(2m)$ is below the barrier height
$V_0 \cdot \text{Potential Scale}$. Why is `Transmitted` still above zero, and
what happens when you deepen or widen the barrier?

**Steps.** **Quantum Wave Packet** → Preset **Barrier Tunneling**
($\hbar=0.5$, $m=1$, $k=3.2$, $V_0=3.0$, width $0.5$) → let it run and read
`Transmitted`; raise `Barrier Height V₀` toward 12 and `Barrier Width` toward 0.8,
reset, and compare.
**Metric.** `Norm ⟨ψ|ψ⟩`, `Energy ⟨H⟩`, `Transmitted`.

**Answer.** For a rectangular barrier the transmission probability decays
roughly as $T \sim e^{-2\kappa w}$ with
$\kappa = \sqrt{2m(V_0-E)}/\hbar$ (inside the classically forbidden region);
the packet has a spread of momenta and the wavefunction is evanescent rather
than zero, so part leaks through. Increasing height or width increases $\kappa w$
and suppresses `Transmitted` by orders of magnitude, while `Norm` stays ≈ 1 and
the split-step Fourier evolution conserves `Energy`.

### 9. Bloch oscillations: period from force alone
**Question.** A lattice of depth $V_0$ and constant force $F$ gives the
Hamiltonian $i\partial_t\psi = [-\tfrac12\partial_x^2 + V_0\cos(2\pi x/a) - Fx]\psi$.
What period does the packet's centroid oscillate with, and does it depend on
$V_0$ or $a$?

**Steps.** **Bloch Oscillations** → Preset **Bloch Oscillation**
($F=0.35$, $V_0=2.0$, $a=8$); watch `Position` oscillate and `Group Velocity`
change sign; then try **Wannier-Stark Ladder** ($F=0.8$) and
**Band Transport** ($F=0.15$).
**Metric.** `Position`, `Group Velocity`, `Norm`, `Energy`.

**Answer.** The force shifts the crystal momentum linearly,
$\hbar\dot k = F$, so a Bloch electron sweeps the Brillouin zone and returns
after the Bloch period $T_B = 2\pi\hbar/F$ (here $2\pi/F$, since $\hbar=1$ in
the stated equation). Larger $F$ gives a shorter period and smaller spatial
amplitude; the period is independent of lattice depth and initial quasimomentum
(only the oscillation width depends on the band dispersion). `Group Velocity`
is the band-curve slope and moves through zero at the zone edge, while `Norm`
and `Energy` remain constant under split-step Fourier propagation.

### 10. Mandelbulb distance estimator and raymarching
**Question.** How can raymarching find the surface of a 3D fractal that has no
triangle mesh, and why does the step size $t \mathrel{+}= d$ never overshoot?

**Steps.** **Mandelbulb Fractal** → Preset **Classic Mandelbulb**
(power 8, 8 iterations); switch `View Mode` to **Iteration Depth** and
**Orbit Trap**; compare with **Cubic Bulb** (power 3).
**Metric.** `Mean Iterations`, `Surface Fraction`.

**Answer.** The ray iterates $z \mapsto z^p + c$ in spherical coordinates and
carries the derivative $dr$ to estimate the distance to the set,
$d = \tfrac12 |z|\ln|z| / |dz|$ (the "distance estimator"). Because $d$ is
bounded by the true distance to the fractal surface, stepping $t \mathrel{+}= d$
is safe (sphere-tracing); a hit is declared when $d < 0.0025$, within
$MAX\_STEPS = 40$. Higher `power` folds the surface more tightly, raising
`Mean Iterations` and `Surface Fraction`; the orbit trap records the minimum
$|z|$ along the orbit and colours interior structure (the `view_mode="orbit"`
tint).

## Tier 3 — Advanced / Extension

### 11. Lenia growth kernel: where do "organisms" come from?
**Question.** Lenia updates $A \leftarrow \mathrm{clamp}\big(A + \Delta t\,
(2e^{-((K*A-\mu)/\sigma)^2} - 1), 0, 1\big)$, where $K$ is a normalised ring
kernel. Explain the role of $\mu$, $\sigma$, $R$ and $\Delta t$, and why a
glider moves while orbium stays put.

**Steps.** **Lenia Continuous Automata** → Preset **Orbium**; record `Biomass`,
`Center of Mass`, `Entropy`. Then Preset **Glider** and compare; perturb `Growth
Center μ` to `0.2` and `Growth Width σ` to `0.02` to see collapse/explosion.
**Metric.** `Biomass`, `Active`, `Entropy`, `Center of Mass`.

**Answer.** $u = (K*A)$ is the local weighted life density: a ring kernel of
radius $R$ sums neighbours, $\mu$ is the target density for zero growth, and
$\sigma$ controls the tolerance band around $\mu$. The growth map is $\ge 0$ when
$|u-\mu| \lesssim 0.83\sigma$ and negative outside, so
excess/deficit life feeds back via the nonlocal convolution: this is a
pattern-forming reaction–diffusion analogue. If $\mu$ is too high or $\sigma$
too narrow, patterns starve (`Biomass` → 0); too large $\Delta t$ overshoots the
clamp and oscillates. `Entropy` $-\sum p\ln p$ measures spatial concentration.
Orbium is a stationary self-organised ring (its `Center of Mass` is fixed),
whereas the asymmetric **Glider** has a nonzero drift velocity in `Center of Mass`.

### 12. Fourier split-step and dispersion; Monte Carlo error scaling
**Question (a).** In the **Free Packet** preset, what is the packet's group
velocity, and why does `Width σ` grow? **Question (b).** In **Monte Carlo Pi**,
why does the estimate converge slowly, and how does that compare with the 2D
random walk's `Mean Radius`?

**Steps (a).** **Quantum Wave Packet** → Preset **Free Packet**
($\hbar=0.5$, $m=1$, initial $k=(3.0, 0.6)$, packet at $(-3.0, 0)$) → run 120
steps (≈ 2.4 time units). **Steps (b).** **Galton Board & Monte Carlo** → Preset
**Monte Carlo Pi**, read `Pi Estimate`/`Abs Error`; switch Mode to **2D Random
Walk** and read `Mean Radius` vs `Total Steps`.
**Metric.** `Centroid`, `Width σ`, `Energy`; `Pi Estimate`, `Abs Error`, `Mean Radius`.

**Answer (a).** A free Gaussian with central momentum $\hbar k$ moves at
$v_g = \hbar k/m = (1.5, 0.3)$, so after $t=2.4$ the centroid shifts by
$(3.6, 0.72)$ and `Centroid` tracks it. Because kinetic energy is a quadratic
function of $k$, different momentum components acquire different phases at rate
$\hbar k^2/2m$; the wave packet spreads (`Width σ` rises from its initial value)
while `Norm` and `Energy` are conserved by the split-step Fourier scheme.
**Answer (b).** Monte Carlo integrates the indicator of the unit disc in
$[-1,1]^2$; the estimator $4 N_{\text{in}}/N$ has standard error
$\propto 1/\sqrt{N}$ (so 100× more points gives only 10× smaller `Abs Error`).
A 2D random walk with step $a$ after $N$ steps has RMS displacement
$\sqrt{N}\,a$ (`Mean Radius` grows as the square root of `Total Steps`), the same
diffusive $\sqrt{N}$ scaling that governs convergence of stochastic sampling.
