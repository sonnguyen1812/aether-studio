# Chaos & Nonlinear Dynamics — Exercises

Hands-on exercises for the chaos simulations in Aether (`lorenz`, `double_pendulum`, `chua_circuit`, `rossler_attractor`, `chaos_map`, `magnetic_pendulum`). Every question uses built-in presets and live telemetry; read the named metric after the orbit settles (or after one integration step for discrete maps).

---

## Tier 1 — Conceptual

### 1. Phase-space volume contraction vs. stretching and folding
**Question:** How can the Lorenz system keep trajectories bounded while all three spatial directions contract on average?
**Aether steps:** Open **Strange Attractors** → **Lorenz Butterfly**; read **Divergence** (`−13.67`) and **Lyapunov λ** (positive, around `0.9`).
**Answer:** The Lorenz divergence is constant and negative (`∇·f = −σ − 1 − β ≈ −13.67`), so every phase-space volume shrinks exponentially as `e^{−13.67t}`. Boundedness and chaos coexist because the flow stretches trajectories along one unstable direction while folding them back into a thin, fractal sheet of dimension between `2` and `3`.

### 2. Sensitive dependence and the Lyapunov exponent
**Question:** What does a positive largest Lyapunov exponent `λ` mean physically, and why does exponential separation not blow trajectories to infinity?
**Aether steps:** Compare **Strange Attractors** → **Lorenz Butterfly** (**Lyapunov λ ≈ 0.9**) with **Chaos Maps & Bifurcation** → **Period Doubling** (`r = 3.2`, **Lyapunov λ < 0**, **Regime = Period-2**).
**Answer:** `λ > 0` means nearby orbits separate at rate `e^{λt}`, erasing predictability beyond the Lyapunov time `1/λ`. On an attractor this separation saturates at the finite attractor size and is folded back, so orbits remain trapped yet never repeat periodically.

### 3. Pitchfork bifurcation and the Lorenz chaos threshold
**Question:** Why does Lorenz at `ρ = 0.5` collapse to the origin, while `ρ = 28` produces two-wing chaos?
**Aether steps:** Open **Strange Attractors** → **Lorenz Butterfly**; lower **ρ / c / d** to `0.5` (collapse to origin), sweep to `10` (two fixed points), then `28` (chaos); read **Position** and **Lyapunov λ**.
**Answer:** For `ρ < 1` the origin is the sole stable equilibrium. At `ρ = 1` a pitchfork bifurcation creates two symmetric fixed points `C± = (±√(β(ρ−1)), ±√(β(ρ−1)), ρ−1)`. They destabilize near the subcritical Hopf point `ρ_H ≈ 24.74`, generating transient chaos at `ρ ≈ 24.06` and sustained two-lobe chaos at `ρ = 28`.

### 4. Conservative double pendulum: reversible yet unpredictable
**Question:** With zero damping the double pendulum conserves energy, so why is it still chaotic?
**Aether steps:** Open **Double Pendulum Chaos** → **Chaotic** (`Damping = 0.0`); verify **Energy** stays near `1.000`, then nudge **Theta 1** by `0.1°`, reset, and compare flips via **Max Angle** and **Lyapunov Estimate**.
**Answer:** Exact energy conservation restricts motion to a 3D constant-energy manifold in 4D phase space, which still supports hyperbolic stretching and folding. Tiny differences in initial angle or round-off grow exponentially and change the flip sequence without altering total energy.

---

## Tier 2 — Applied on Aether

### 5. Wide-wing Lorenz scaling
**Question:** How do phase-space contraction, fixed-point separation, and instability change in the wide-parameter Lorenz preset?
**Aether steps:** Open **Strange Attractors** → **Lorenz Wide Wing** (`σ = 16, ρ = 45.92, β = 4`); read **Position**, **Speed |v|**, **Divergence**, and **Lyapunov λ**. Compare against **Lorenz Butterfly**.
**Answer:** Divergence becomes `−16 − 1 − 4 = −21`, speeding volume contraction. The fixed points move outward to `x = y ≈ ±13.40, z = 44.92`, widening the wings; larger `σ` and `ρ` also raise circulation speed and the positive Lyapunov exponent while keeping the orbit bounded.

### 6. Period-doubling cascade in the logistic map
**Question:** Trace the route from a fixed point to chaos in the logistic map and identify a periodic window inside the chaotic regime.
**Aether steps:** Open **Chaos Maps & Bifurcation** → **Period Doubling** (`r = 3.2`, Cobweb): read **Regime = Period-2**, **Lyapunov λ < 0**. Raise **r / a / K** to `3.5` (`Period-4`) and `3.7` (`Chaotic`). Apply **Chaos & Windows** (`r = 3.9`, Lyapunov view) and inspect the negative spike near `r ≈ 3.83`.
**Answer:** The fixed point `x* = 1 − 1/r` loses stability at `r = 3` when `f'(x*) = 2 − r = −1`, doubling period to `2, 4, 8, …` until accumulation at `r_∞ ≈ 3.56995` (Feigenbaum `δ ≈ 4.6692`). Above `r_∞`, chaos dominates (`λ > 0`), broken by windows like period-3 near `r ≈ 3.83` where `λ` dips below zero.

### 7. Rössler stretch-and-fold transition across `c`
**Question:** How does varying `c` move the Rössler system from a periodic orbit to sparse band chaos and a funnel?
**Aether steps:** Open **Rössler Attractor**; compare **Period Doubling** (`a = 0.2, b = 0.2, c = 4.0`), **Classic Rössler** (`c = 5.7`), **Sparse Chaos** (`c = 6.5`), and **Funnel Chaos** (`a = 0.1, b = 0.1, c = 14.0`); read **z**, **Speed**, and the 3D plus `x–y` inset trails.
**Answer:** While `x < c`, `z` stays near `0` and the orbit spirals outward in the `x–y` plane. Once `x > c`, `z' = b + z(x − c)` turns positive and lifts the orbit into a fold that reinjects it. At `c = 4.0` the orbit locks into a periodic loop; at `c = 5.7` the fold creates single-band chaos; at `c = 14.0` with smaller `a = 0.1` the spike makes large `z` excursions before returning as a funnel.

### 8. Chua's circuit: double scroll vs. periodic orbit and funnel
**Question:** What creates scroll switching in Chua's circuit, and what changes in the periodic and funnel presets?
**Aether steps:** Open **Chua's Circuit**; compare **Double Scroll** (`α = 15.6, β = 28, m0 = −1.143, m1 = −0.714`), **Periodic Orbit** (`α = 12, β = 20, m0 = −1, m1 = −0.5`), and **Funnel** (`α = 15.6, β = 36`); watch **x**, **y**, **z**, **Speed**, and the top-right `x–y` inset.
**Answer:** The piecewise-linear Chua diode `f(x)` switches slope between `m1` (`|x| < 1`) and `m0` (`|x| > 1`), producing three unstable equilibria. In **Double Scroll** the orbit spirals around one lobe and unpredictably crosses to the other; **Periodic Orbit** locks onto a stable closed loop; raising `β` to `36` contracts the outer turns into a funnel.

---

## Tier 3 — Advanced / Extension

### 9. Fractal basin boundaries in the magnetic pendulum
**Question:** Why do arbitrarily small shifts in initial position send the magnetic pendulum to different magnets, and how do damping and field strength control this?
**Aether steps:** Open **Magnetic Pendulum Chaos** → **Fractal Basins** (`magnet_strength = 5.0, magnet_radius = 0.7, damping = 0.02, gravity_pull = 0.3`); inspect the three-color basin dots and read **Nearest Magnet**, **Distance**, and **Speed**. Compare **Three Magnets** (`damping = 0.12`, `initial_x = 0.08`) and **Chaotic Swarm** (`magnet_strength = 6.0`, `initial_x = 0.01`).
**Answer:** Each magnet is a potential well. Low damping (`0.02`) lets the bob traverse saddle ridges between wells repeatedly before settling, stretching and folding the basin boundary into a fractal where tiny perturbations diverge exponentially. Higher damping (`0.12`) kills transient chaos and smooths basin borders; stronger magnets (`6.0`) sharpen the ridges.
**Hint:** Under **Fractal Basins**, compare `initial_x = 0.05` and `0.06` at `initial_y = 0.02` to see a capture flip.

### 10. Numerical estimation of Lyapunov exponents
**Question:** How does Aether estimate the largest Lyapunov exponent in `lorenz` and `double_pendulum`, and why must perturbations be renormalized?
**Aether steps:** In **Strange Attractors** → **Lorenz Butterfly**, watch **Lyapunov λ** converge; reduce **Time Step** from `0.004` to `0.001` and compare. In **Double Pendulum Chaos**, compare **Lyapunov Estimate** for **Chaotic** vs. **Small Oscillation** (`θ1 ≈ 14.3°`).
**Answer:** `lorenz` integrates a tangent vector `δ` via `dδ/dt = J(p)δ` and renormalizes each step, accumulating `λ = (1/T) Σ ln|δ_k|`. `double_pendulum` evolves a shadow trajectory starting `1e-6 rad` away in `θ1`. Without renormalization `|δ|` overflows or underflows exponentially; **Small Oscillation** stays regular with near-zero/negative growth, while **Chaotic** rapidly develops positive `λ`.
**Hint:** If `λ` is stable across `dt = 0.004` and `dt = 0.001`, RK4 resolution error is negligible.

### 11. Separatrices, flips, and energy barriers in the double pendulum
**Question:** Why do **Near Separatrix** and **High Energy** exhibit markedly different dynamics from **Small Oscillation**?
**Aether steps:** Open **Double Pendulum Chaos**; step through **Small Oscillation** (`θ1 ≈ 14.3°`), **Near Separatrix** (`θ1 ≈ 137.5°, θ2 ≈ −11.5°`), **Full Flip** (`θ1 ≈ 160.4°`), and **High Energy** (`θ1 ≈ 174.8°`); read **Energy**, **Max Angle**, **Tip Speed**, and **Lyapunov Estimate**.
**Answer:** **Small Oscillation** stays near the linearized harmonic regime (`θ1'' ≈ −(g/l)θ1`) with slow regular motion. Near the upright saddle (`θ1 = π`), the Jacobian has near-zero/saddle structure so orbits linger and amplify perturbations (**Near Separatrix**). Past the inverted potential barrier, **Full Flip** and **High Energy** permit full rotations with strong nonlinear coupling and larger Lyapunov growth.
**Hint:** Set **Damping** to `0.2` under **Chaotic** and watch **Energy** drop below `1.000` as chaos decays toward rest.

### 12. Area-preserving standard map vs. dissipative Hénon map
**Question:** How does the standard map (`p' = p + K sin θ`) differ from the Hénon map (`x' = 1 − a x² + y, y' = 0.3x`), and what happens as `K` increases?
**Aether steps:** Open **Chaos Maps & Bifurcation** → **Hénon Attractor** (`a = 1.4`, Cobweb): read **Lyapunov λ** and **Regime**. Switch **Map** to `Standard` (`K = 1.2`, Lyapunov view), then increase **r / a / K** toward `2.0`; read **Lyapunov λ** and **Orbit Mean**.
**Answer:** The Hénon map has constant Jacobian determinant `−0.3`, contracting area onto a fractal attractor each step (dissipative chaos). The standard map has unit determinant (`det J = 1`) and preserves phase-space area, so it has no attractor: for small `K` KAM tori confine orbits quasi-periodically, while above `K ≈ 0.9716` global chaos spreads across the cylinder and stability islands persist.
**Hint:** Sweep `K` from `0.5` to `2.0` in the Lyapunov view and watch `λ` cross zero near `K ≈ 0.97`.
