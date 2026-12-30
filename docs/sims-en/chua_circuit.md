# Chua's Circuit (`chua_circuit`)

## 1. What You See on Screen
A slowly rotating 3D phase-space view of the circuit trajectory (`x` horizontal, `y` vertical, `z` depth) tilted by `0.55 rad` and rotating by `0.004 rad/frame`. Trail segments fade with age and are colored by step speed, transitioning from blue/cyan at low speed to orange/yellow above a speed of `0.45`. The current state is marked by a bright yellow dot. A top-right inset shows the 2D `(x, y)` projection on a fixed frame (`±8.5 × ±5.0` for `periodic`, `±2.5 × ±0.8` for `funnel`, `±3.2 × ±1.2` otherwise).

## 2. Physical & Mathematical Mechanism
The simulation integrates the dimensionless autonomous Chua ODEs listed in the metadata:

```
x' = α(y − x − f(x)),   y' = x − y + z,   z' = −βy
f(x) = m1 x + ½(m0 − m1)(|x + 1| − |x − 1|)
```

The piecewise-linear Chua diode `f(x)` has slope `m0` inside `|x| ≤ 1` and slope `m1` outside `|x| > 1`, creating the three-segment negative-resistance characteristic responsible for double-scroll chaos. Parameters `α` and `β` set the circuit time constants and coupling strength.

Each frame advances `total = clamp(dt · time_scale · 3.0, 0, 0.5)` using classical RK4 with adaptive substep count `n = max(ceil(total / 0.005), 1)` and step `h = total / n`. Each coordinate is clamped to `[-20, 20]` after every substep. Changing `alpha`, `beta`, `m0`, or `m1` live clears the trail and restarts drawing from the current state without resetting the state itself. Clicking or dragging on the canvas nudges `(x, y, z)` from the pointer offset relative to screen center (`k = 1.0` on click, `k = 0.2` while dragging); clicking also clears the trail.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `alpha` | Alpha | 5.0–20.0 (0.1) | 15.6 | Circuit coupling parameter α; clears trail |
| `beta` | Beta | 10.0–40.0 (0.5) | 28.0 | Circuit parameter β; clears trail |
| `m0` | Slope m0 | -2.0–-0.2 (0.05) | -1.143 | Inner Chua-diode slope (`|x| ≤ 1`); clears trail |
| `m1` | Slope m1 | -1.0–-0.01 (0.02) | -0.714 | Outer Chua-diode slope (`|x| > 1`); clears trail |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Multiplier on integration speed per frame |
| `trail_length` | Trail Length | 50–2000 (50) | 800 | Maximum stored 3D trail points |
| `seed` | Seed | 1.0–9999.0 (1.0) | 1337.0 | Stored seed (integration is deterministic) |

**Presets:**
- `double_scroll` — Double Scroll: α=15.6, β=28.0, m0=-1.143, m1=-0.714, start `(0.1, 0, 0)`; classic twin-spiral attractor.
- `single_scroll` — Single Scroll: α=10.5, β=14.87, m0=-1.27, m1=-0.68, start `(0.1, 0, 0)`; spiral confined to one lobe.
- `periodic` — Periodic Orbit: α=12.0, β=20.0, m0=-1.0, m1=-0.5, start `(0.87, -2.28, -16.42)`; wide periodic limit cycle.
- `funnel` — Funnel: α=15.6, β=36.0, m0=-1.143, m1=-0.714, start `(0.1, 0, 0)`; funnel-shaped chaotic attractor.
- `chaos_2` — Alternate Chaos: α=14.0, β=24.0, m0=-1.2, m1=-0.6, start `(0.1, 0, 0)`; different chaotic scroll geometry.

## 4. Metrics & How to Read Them
- **x** (primary), **y**, **z**: instantaneous state coordinates.
- **Speed**: Euclidean magnitude of the phase-space velocity vector `√(x'² + y'² + z'²)` evaluated at the current state; high-speed bursts correspond to rapid transitions between scrolls.
- **Steps**: number of simulation frames stepped since the last preset reset.

Because the system is autonomous and dissipative, trajectories stay on a bounded attractor regardless of initial phase; long-lived chaos keeps revisiting both scrolls without exact periodicity.

## 5. Guided Experiments
1. **Double scroll vs. periodic.** Run `double_scroll` for ~600 frames and watch the trajectory alternate between the positive and negative `x` scrolls. Switch to `periodic` (note the larger view extent and inset scale) and observe a clean closed loop with a repeating `x` value. *Question:* How does changing `α` from `15.6` to `12.0` (and `m0`, `m1`) convert chaos into a periodic limit cycle?
2. **Funnel attractor.** Select `funnel` (`β = 36`) and inspect the `(x, y)` inset. Then lower `beta` gradually toward `28`. *Question:* At what `β` does the funnel geometry collapse back into a double scroll?
3. **Sensitive dependence.** Start `double_scroll`, let it settle for ~300 steps, then click near the center to make a tiny state perturbation. *Question:* How quickly does the trajectory diverge into the opposite scroll compared with a small perturbation during `periodic`?

## 6. Model Limitations
Parameters are dimensionless ODE coefficients rather than physical component values (L, C, R), and the circuit diode is idealized as piecewise linear with no saturation beyond the `[-20, 20]` clamp. Numerical integration uses fixed-max-step RK4 (`h ≤ 0.005`), so extreme `time_scale` or parameter settings can hit the per-frame `0.5` time cap. The `seed` control has no effect on the deterministic trajectory.
