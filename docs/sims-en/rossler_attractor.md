# Rössler Attractor (`rossler_attractor`)

**Category:** Chaos · **Space:** 3D projected to 2D · **Default colormap:** `copper`

## 1. What You See on Screen

A glowing copper trail spirals outward in the \((x, y)\) plane around a single unstable focus, then abruptly folds upward along \(z\) and falls back into the inner loop, tracing the characteristic band-like chaotic attractor of the Rössler system. The current point is drawn as a brighter circle; the tail is a polyline of the most recent `trail_length` points.

The projection is fixed: `angle` advances by `0.002 rad` per step (rotation about the \(z\)-axis), the \(y\)-axis is squashed by `0.35`, \(z\) by `0.8`, the origin is offset down by `0.12 × height`, and the scale is `0.05 × min(width, height)`. A left click on the canvas perturbs the state by `x += 0.2`, `z += 0.2`.

## 2. Physical and Mathematical Mechanism

The equation in `META`:

\[
\dot{x} = -y - z,\qquad \dot{y} = x + a y,\qquad \dot{z} = b + z(x - c)
\]

- In the \((x, y)\) plane the system is an unstable linear oscillator for \(a > 0\) (an outward spiral). Once \(x\) exceeds \(c\), \(\dot{z}\) grows exponentially; the \(b > 0\) term pulls \(z\) back down, producing the stretch-and-fold mechanism responsible for chaos.
- Integration uses classical **RK4** with 12 substeps per frame:
  - `total = dt * time_scale * 3.0`; if `total ≤ 0`, the step is skipped.
  - `h = min(total / 12, 0.01)` — the substep is capped at `0.01` for numerical stability.
  - After each substep, coordinates are clamped to \(x, y \in [-60, 60]\) and \(z \in [-10, 80]\).
- After the 12 substeps the new point is pushed onto `trail`; if `trail.len() > trail_length` the oldest point is removed, `steps` is incremented, and `angle` is advanced modulo \(2\pi\).
- `reset()` restores \(x = 0.1, y = 0, z = 0\), clears `trail` and `steps` (it does not reset `angle`). Note: `seed` is stored but **never used** — every run starts from the same state.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `a` | Parameter a | 0.05 – 0.4 (0.01) | 0.2 | Outward growth rate of the \((x, y)\) spiral; larger → faster stretching. |
| `b` | Parameter b | 0.05 – 1.0 (0.01) | 0.2 | Drives \(z\) upward; smaller → rarer folds, larger → stronger \(z\) kicks. |
| `c` | Parameter c | 1.0 – 12.0 (0.1) | 5.7 | Threshold \(x = c\) where \(z\) takes off; sets the band width. |
| `time_scale` | Time Scale | 0.1 – 3.0 (0.1) | 1.0 | Multiplier on simulation speed (`total` and `h`). |
| `trail_length` | Trail Length | 50 – 2000 (50) | 900 | Maximum number of trail points drawn. |
| `seed` | Seed | 1 – 9999 (1) | 1337 | Stored only; does not affect the trajectory. |

| Preset ID | Name | \((a, b, c)\) |
|---|---|---|
| `classic` | Classic Rössler | `0.2, 0.2, 5.7` |
| `period_doubling` | Period Doubling | `0.2, 0.2, 4.0` |
| `funnel` | Funnel Chaos | `0.1, 0.1, 14.0` |
| `möbius` | Möbius Band | `0.1, 0.1, 4.0` |
| `sparse` | Sparse Chaos | `0.2, 0.2, 6.5` |

Every preset calls `reset()` after setting parameters. Unknown IDs fall back to `classic` (note the umlaut in `möbius`).

## 4. Metrics

- **x, y, z**: current trajectory coordinates (3 decimals). `z` is the `primary_metric`.
- **Steps**: number of `step()` calls since the last reset.
- Reading: a periodic orbit shows repeating `z` peaks; in the chaotic band `z` jumps irregularly between high spikes (around 20–30 at `c = 5.7`) and troughs near 0.

## 5. Guided Experiments

1. **Chaos map in `c`.** Run `classic` (`c = 5.7`) and watch the trail fill the band. Lower `c` toward 4.0 (`period_doubling`) or 3.5: the trajectory passes from chaos to periodic loops and period doubling. Record `z` peaks to see period 1, 2, 4.
2. **Funnel vs. Möbius.** Compare `funnel` (`a = b = 0.1, c = 14.0`) with `möbius` (`0.1, 0.1, 4.0`). Large `c` widens the band and lifts the folds; small `a` slows the outward spiral so the orbit hugs a twisted strip.
3. **Sensitivity and trail length.** Lower `trail_length` to 150 to see the instantaneous orbit shape, raise it to 2000 for the full pattern. Left-click once (`+0.2` to \(x\) and \(z\)) and watch the orbit diverge from the original — a direct demonstration of sensitive dependence on initial conditions.

## 6. Model Limitations

- The fixed factor `3.0` in `dt * time_scale * 3.0` and the `h ≤ 0.01` cap mean large `time_scale` values saturate rather than speed up linearly.
- `seed` is unused: the initial condition is always \((0.1, 0, 0)\), with no randomized start.
- Coordinates are hard-clamped (`±60`, \(z \in [-10, 80]\)); parameters outside the chaotic regime can hit the clamps and diverge from the true ODE solution.
- The 2D projection has fixed squash factors and no mouse zoom/rotate; `pointer()` only adds `0.2` to \(x\) and \(z\) on press.
- No Lyapunov exponent, Poincaré section, or spectrum is computed; only four state readouts are exposed.
