# Chaos Maps & Bifurcation

## 1. What You See on Screen
A dark-background mathematical plot rendered via a vector draw list with margins (36 px) in four palette accents: copper, cyan, sage, and parchment. Depending on the selected view, you see a **bifurcation diagram** (copper attractor points per parameter column), a **Lyapunov exponent curve** (copper for λ > 0, cyan for λ ≤ 0, sage zero line), or a **cobweb plot** (cyan map curve and sage diagonal with a copper staircase orbit and parchment terminal dot).

## 2. Physical & Mathematical Mechanism
- **Map equations:**
  - **Logistic (`logistic`):** `x_{n+1} = r x_n (1 − x_n)` (`r ∈ [2.4, 4.0]` plotted, effective `r` clamped `[0, 4]`; `x ∈ [0, 1]`).
  - **Tent (`tent`):** `x_{n+1} = r · (x_n if x_n < 0.5 else 1 − x_n)` (`r ∈ [1.0, 2.0]` plotted, clamped `[0, 2]`; `x ∈ [0, 1]`).
  - **Hénon (`henon`):** `x' = 1 − a x² + y, y' = 0.3x` (`r` acts as `a ∈ [0.8, 1.4]`, clamped `[0, 1.5]`; `x ∈ [−1.5, 1.5]`).
  - **Standard map (`standard`):** `p' = p + K sin θ`, `θ' = wrap(θ + p' to [−π, π])` (`r` acts as `K ∈ [0, 2π]`; `x ∈ [−π, π]`).
- **Orbit & Lyapunov computation:** `recompute()` iterates `transient` steps from `(x0, 0)`, then `iterations` steps, storing up to 256 orbit values and tracking a tangent vector separated by `ε = 1e-7` (renormalized every step) to estimate the finite-difference Lyapunov exponent `λ`. `chaotic` is true when `λ > 0.01`; otherwise the period `p` is detected by checking repeatability (tolerance `1e-5`) over the last up to 64 points.
- **Rendering views:**
  - **Bifurcation:** Samples `clamp(w/2, 60, 380)` parameter columns, runs `min(transient, 100) + min(iterations, 60)` steps, then plots `clamp(2·resolution, 1, 8)` copper circles per column.
  - **Lyapunov:** Evaluates `lyap_at()` at `clamp(w/2, 80, 420)` columns over `y ∈ [−2.0, 1.2]`, coloring segments copper (`λ > 0`) or cyan (`λ ≤ 0`).
  - **Cobweb:** Draws `f(x)` over 180 segments, diagonal `y = x`, and up to `iterations` alternating vertical/horizontal steps along the orbit.
- **Interaction:** Left-drag sets `x0` in Cobweb view, or `r` in Bifurcation/Lyapunov views; wheel adjusts `r` by ±0.05.

## 3. Controls & Presets
| Key | Label | Range / Options | Step | Default |
|---|---|---|---|---|
| `map` | Map | `logistic`, `henon`, `standard`, `tent` | — | `logistic` |
| `r` | r / a / K | 0.0–6.5 | 0.001 | 3.7 |
| `x0` | Initial x0 | 0.001–0.999 | 0.001 | 0.4 |
| `iterations` | Iterations | 10–1000 | 10 | 120 |
| `transient` | Transient | 0–1000 | 10 | 200 |
| `view` | View | `bifurcation`, `cobweb`, `lyapunov` | — | `bifurcation` |
| `resolution` | Resolution | 1–4 | 1 | 2 |
| `seed` | Seed | 1–10000 | 1 | 1337 |

**Presets:**
- `logistic_bifurcation` (Logistic Bifurcation): Logistic map, bifurcation view, `r = 3.7`, `x0 = 0.4`, 120 iterations, 200 transient.
- `period_doubling` (Period Doubling): Logistic map, cobweb view, `r = 3.2` (period-2 regime).
- `chaos_windows` (Chaos & Windows): Logistic map, Lyapunov view, `r = 3.9`, 240 iterations.
- `henon_attractor` (Hénon Attractor): Hénon map, cobweb view, `a = 1.4`, `x0 = 0.1`.
- `cobweb_plot` (Cobweb Plot): Logistic map, cobweb view, `r = 3.8`, `x0 = 0.2`.

## 4. Metrics & How to Read Them
- **Map:** Active discrete map name.
- **r / a / K:** Current control parameter value.
- **Lyapunov λ (primary):** Average exponential divergence rate of nearby trajectories; `λ > 0.01` signals chaos, `λ ≤ 0` indicates periodic or fixed-point behavior.
- **Orbit Mean:** Mean of the `x` values across the computed orbit window.
- **Regime:** `Chaotic` if `λ > 0.01`, otherwise `Period-p` from cycle detection (`Period-1` for a fixed point).
- **Points Plotted:** Number of circles/segments emitted by the active view during the last render.

## 5. Guided Experiments
1. **Period-doubling cascade:** Load `logistic_bifurcation`, switch to `view = lyapunov`, and sweep `r` from 2.4 to 4.0 (or watch the curve). Note the negative λ plateaus breaking into period-2, 4, 8, and chaotic bands.
2. **Cobweb fixed point vs 2-cycle:** Load `period_doubling` (`r = 3.2`) and compare with `r = 2.8` by adjusting the slider. In the cobweb plot, observe the staircase spiraling into a 2-cycle versus a single fixed point (`1 − 1/r`).
3. **Hénon strange attractor:** Load `henon_attractor` (`a = 1.4`, `x0 = 0.1`) and vary `x0` between 0.1 and 0.5. Check whether `Orbit Mean` and `Lyapunov λ` remain sensitive to initial conditions.

## 6. Model Limitations
- `step()` does not advance time; orbits and plots recompute only when parameters, presets, or pointer inputs change.
- Bifurcation and Lyapunov views cap transient/iteration counts (100–120) and column counts for interactive speed, so fine periodic windows in the logistic map can be under-sampled.
- `x0` is clamped to `[0.001, 0.999]` and Hénon always uses `b = 0.3`; `seed` is stored without affecting the deterministic maps.
