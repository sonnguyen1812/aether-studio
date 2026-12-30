# Chaos & Strange Attractors

Deterministic chaos is bounded, non-repeating motion governed by exact equations with no random input. Nearby trajectories separate exponentially until they are as far apart as the attractor itself. In Aether, five interactive simulations let you observe this stretch-and-fold geometry across ODE flows, mechanical systems, nonlinear circuits, and discrete maps.

## Learning Goals

- Read 3D strange attractors and identify stretch-and-fold structure across Lorenz, Rössler, Aizawa, Thomas, and Chua systems.
- Measure sensitive dependence on initial conditions and interpret live Lyapunov exponent estimates (`λ`).
- Trace bifurcations and period-doubling cascades with parameter sweeps, Lyapunov curves, and cobweb plots.
- Separate physical chaos from numerical artifacts caused by coarse integration steps.
- Compare autonomous flows (`lorenz`, `rossler_attractor`, `chua_circuit`), Hamiltonian mechanics (`double_pendulum`), and discrete maps (`chaos_map`).

## Setup & Studio UI

Open the Aether studio (`http://127.0.0.1:4173/` when running the local server) and pick any Chaos simulation from the sidebar: `lorenz` (Strange Attractors), `double_pendulum` (Double Pendulum Chaos), `chua_circuit` (Chua's Circuit), `rossler_attractor` (Rössler Attractor), or `chaos_map` (Chaos Maps & Bifurcation).

- **English / Vietnamese UI:** switch languages from the header toggle. The live **Phenomenon & Explanation** panel (Vietnamese: **Hiện tượng & Giải thích**) explains the active simulation's mechanism and visible behavior.
- **Presets and controls:** choose a preset or adjust sliders in the control panel. Live metrics appear in the side rail with the primary metric highlighted on the telemetry plot.
- **Lyapunov coverage:** `lorenz`, `double_pendulum`, and `chaos_map` compute a live Lyapunov readout (`Lyapunov λ` or `Lyapunov Estimate`). `chua_circuit` and `rossler_attractor` report state coordinates, `Speed`, and `Steps` only.
- **Workflow tools:** save states in the Lab Notebook, export PNG/CSV, and share URL hash state.

## Guided Tutorials

### 1. Lorenz Butterfly and Parameter Bifurcation (`lorenz`)

1. Select `lorenz` and apply `lorenz_classic` (Lorenz Butterfly: σ=10, ρ=28, β=8/3, `dt`=0.004, `trail_length`=2200, `zoom`=1.0).
2. Drag to orbit the 3D projection and scroll to zoom. Watch the copper-to-cream trail switch unpredictably between two lobes.
3. Note `Divergence` = `-13.67` (`-σ - 1 - β`) and let `Lyapunov λ` settle near ~0.9.
4. Switch to `lorenz_wide` (σ=16, ρ=45.92, β=4.0, `zoom`=0.85). The wings widen, lobe switching accelerates, and `Lyapunov λ` rises.
5. Return to `lorenz_classic` and step `rho` down through 24, 20, 15, 5, and 1 while watching the trail and `Lyapunov λ`.

**What to observe:** The classic two-lobe attractor has negative divergence (volume contracts) yet stretches along unstable directions. Below `rho` ≈ 24.74 the wings stop switching and trajectories settle onto stable fixed points; for `rho` < 1 they collapse to the origin and `Lyapunov λ` drops to zero or negative.

**Mechanism:** Fixed-step RK4 integrates `dx/dt = σ(y - x)`, `dy/dt = x(ρ - z) - y`, `dz/dt = xy - βz` with 4 substeps per frame. A tangent vector evolved through the Jacobian estimates the largest Lyapunov exponent via renormalization.

**Question:** At what approximate `rho` do wing switches stop, and how does `Lyapunov λ` behave across that transition?

### 2. Double Pendulum Sensitivity and Damping (`double_pendulum`)

1. Select `double_pendulum` and run `periodic_small` (θ1 ≈ 14°, θ2 ≈ -6°). Observe the repeating swing, clean tip trail, `Energy` near `1.000`, and `Lyapunov Estimate` near zero or negative.
2. Switch to `chaotic` (θ1 = 120°, θ2 = 0°). Watch the tip trace a dense web, `Max Angle` cross `π` during flips, and `Lyapunov Estimate` climb.
3. Apply `near_separatrix` (θ1 ≈ 138°, θ2 ≈ -11°). Let it run briefly, then nudge `theta1` by `1°` (or left-click the canvas for a velocity kick `w1 += 1.5, w2 -= 1.05`; right-click kicks backward).
4. On `chaotic`, raise `damping` from `0.0` to `0.2` and watch `Energy` fall below `1.000`.

**What to observe:** The phase-space inset on the right plots `(theta1, w1)` with an orange crosshair. A `1°` shift produces a visibly different orbit after a few swings while undamped `Energy` stays constant.

**Mechanism:** Exact coupled Lagrangian equations are integrated with RK4 (`h ≤ 0.002` substeps). A shadow trajectory offset by `1e-6` rad in `theta1` runs alongside the main state to update the smoothed finite-time `Lyapunov Estimate`.

**Question:** How does a `1°` change in `theta1` alter the `(theta1, w1)` inset, and why does `damping` > 0 eventually suppress chaos?

### 3. Chua's Circuit and Rössler Stretch-and-Fold (`chua_circuit`, `rossler_attractor`)

1. Open `chua_circuit` with `double_scroll` (α=15.6, β=28.0, m0=-1.143, m1=-0.714). Watch the trail alternate between positive and negative `x` scrolls while speed coloring shifts from cyan to yellow during lobe jumps.
2. Switch to `periodic` (α=12.0, β=20.0, m0=-1.0, m1=-0.5) for a closed limit cycle. Then test `funnel` (α=15.6, β=36.0) and lower `beta` toward 28. Click the canvas to perturb `(x, y, z)`.
3. Open `rossler_attractor` and compare `classic` (`a`=0.2, `b`=0.2, `c`=5.7) with `period_doubling` (`c`=4.0), `funnel` (`a`=0.1, `b`=0.1, `c`=14.0), and `sparse` (`c`=6.5). Click the canvas to nudge `(x, y)` and lift `z += 1.5`.

**What to observe:** Chua's circuit shows twin spirals around `x = ±1` with rapid `Speed` bursts between scrolls. Rössler's orbit spirals outward in `(x, y)` inside the bottom-right inset, then spikes in `z` whenever `x` approaches `c`.

**Mechanism:** Chua's diode `f(x)` is piecewise linear with inner slope `m0` (`|x| ≤ 1`) and outer slope `m1` (`|x| > 1`), supplying local negative resistance. Rössler's `z' = b + z(x - c)` folds trajectories upward once the spiral exceeds `x = c` and drops them back into the inner loop.

**Question:** Neither simulation reports a Lyapunov exponent. Which readouts (`x`, `y`, `z`, `Speed`, loop closure) let you distinguish periodic orbits from chaos in each?

### 4. Bifurcation Cascade, Lyapunov Curve, and Cobweb Plot (`chaos_map`)

1. Select `chaos_map` and load `logistic_bifurcation` (Logistic, Bifurcation view, `r`=3.7). Drag across the canvas or scroll the wheel (±0.05 steps) to inspect the period-doubling cascade and chaotic bands, including the periodic window near `r` ≈ 3.83.
2. Apply `period_doubling` (Cobweb view, `r`=3.2) and compare with `r`=2.8 (Period-1 fixed point `1 - 1/r`, λ < 0) and `r`=3.5 (Period-4). Check `Regime` and `Lyapunov λ`.
3. Apply `chaos_windows` (Lyapunov view, `r`=3.9, 240 iterations). Copper segments mark `λ > 0`; cyan dips mark periodic windows. Set `r`=4.0 and confirm `Lyapunov λ > 0.3` and `Orbit Mean` near `0.5`.
4. Apply `henon_attractor` (Hénon, Cobweb view, `a`=1.4, `x0`=0.1) and vary `x0` between `0.1` and `0.5`.

**What to observe:** Each cobweb staircase steps between `y = x` and `x_{n+1} = f(x_n)`. A single attractor splits into 2, 4, 8, and more branches as `r` rises, with narrow gaps where order briefly returns.

**Mechanism:** Discrete maps discard `transient` iterations, then measure `Lyapunov λ` from a tangent pair separated by `1e-7` renormalized every step. Values above `0.01` report `Chaotic`; otherwise cycle detection reports `Period-p`.

**Question:** Why do sharp downward spikes appear inside the chaotic bands of the Lyapunov view, and where do they match on the bifurcation diagram?

### 5. Step-Size Sensitivity and Numerical Shadowing (`lorenz`)

1. Return to `lorenz` with `lorenz_classic` (`dt`=0.004) and let `Lyapunov λ` settle.
2. Raise `dt` to `0.02`, watch the trail distort or reset silently via the blow-up guard (`‖p‖² > 1e8`), then lower `dt` to `0.0005`.
3. Compare other presets and attractors: `rossler_spiral` (Rössler, `dt`=0.008), `aizawa_bubble` (Aizawa, `dt`=0.006), and `thomas_cyclone` (Thomas, `dt`=0.012).

**What to observe:** At `dt`=0.02, wing-switch timing drifts and the orbit can fail to shadow the true ODE solution even though the overall butterfly shape looks plausible. At `dt`=0.0005 the local orbit is smoother and resets are rare.

**Mechanism:** Fixed-step RK4 error scales with `dt` raised to the fifth power locally, but a positive Lyapunov exponent amplifies truncation error exponentially over time. Long-term wing switches depend on details below floating-point and step-size resolution.

**Question:** Why does changing `dt` alter individual wing-switch timings while leaving the attractor's geometric shape nearly unchanged?

## Tips & Common Pitfalls

- **Let Lyapunov averages converge:** finite-time `Lyapunov λ` starts noisy after `reset()`. On `double_pendulum`, the shadow copy is not periodically renormalized, so `Lyapunov Estimate` is a qualitative diagnostic that can saturate.
- **Check which metrics exist:** `chua_circuit` and `rossler_attractor` do not compute Lyapunov exponents; judge them from trail geometry, coordinate jumps, and `Speed`.
- **`chaos_map` is static between edits:** its `step()` does not advance time. Change `r`, `x0`, or view, or drag on the canvas to recompute.
- **`seed` scope:** `seed` is stored only on `double_pendulum`, `chua_circuit`, `rossler_attractor`, and `chaos_map` (plus randomized starts on `lorenz`). Deterministic trajectories do not change when you edit `seed`.
- **Attractor parameter mapping on `lorenz`:** `sigma`, `rho`, and `beta` remap to `a`/`c`/`b` on Rössler, `a`/`d`/`b` on Aizawa (with fixed `c`=0.6, `e`=0.25, `f`=0.1), and only `beta` on Thomas (`sigma` and `rho` are unused).
- **Live edits on `chua_circuit`:** changing `alpha`, `beta`, `m0`, or `m1` clears the trail from the current state without resetting. Apply a preset to restore initial conditions.
- **Sampling limits on `chaos_map`:** Bifurcation and Lyapunov views cap transient and iteration steps (100–120) for responsiveness, so very narrow periodic windows can appear under-sampled.

## Related Docs

- [Strange Attractors (`lorenz`)](../sims-en/lorenz.md)
- [Rössler Attractor (`rossler_attractor`)](../sims-en/rossler_attractor.md)
- [Chua's Circuit (`chua_circuit`)](../sims-en/chua_circuit.md)
- [Double Pendulum Chaos (`double_pendulum`)](../sims-en/double_pendulum.md)
- [Chaos Maps & Bifurcation (`chaos_map`)](../sims-en/chaos_map.md)
- [Physics & Governing Equations](../physics.md)
- [Guided Experiments](../experiments.md)
- [User Guide](../user-guide.md)
