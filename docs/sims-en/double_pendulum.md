# Double Pendulum Chaos

## What You See on Screen
Two rigid rods joined at a fixed pivot, with copper-toned bobs sized by mass and a fading blue-gray trace following the lower bob. Depending on initial conditions, the pendulum settles into a small repeating swing, executes full over-the-top flips, or tumbles erratically through a dense chaotic web. On the right, a phase-space inset plots `theta1` against angular velocity `w1`, with an orange crosshair tracking the current state. Left-clicking kicks the rods forward (`w1 += 1.5, w2 -= 1.05`); right-clicking kicks them backward.

## Physical and Mathematical Mechanism
The simulation solves the exact coupled Lagrangian equations of a planar double pendulum (angles measured from the downward vertical):

```
θ1'' = (−g(2m1+m2)sinθ1 − m2 g sin(θ1−2θ2) − 2sin(θ1−θ2)m2(θ2'^2 l2 + θ1'^2 l1 cos(θ1−θ2))) / (l1(2m1+m2−m2cos2(θ1−θ2)))
```

- **Second coordinate:** The code solves the companion equation
  `θ2'' = 2 sin(θ1−θ2)(w1^2 l1(m1+m2) + g(m1+m2)cosθ1 + w2^2 l2 m2 cos(θ1−θ2)) / (l2(2m1+m2−m2cos2(θ1−θ2)))`,
  with denominator floored at `1e-6`. Optional linear damping subtracts `damping * w1` and `damping * w2`.
- **Coordinates:** Bob positions are `(l1 sinθ1, l1 cosθ1)` and `(l1 sinθ1 + l2 sinθ2, l1 cosθ1 + l2 cosθ2)`.
- **Integrator:** Fourth-order Runge–Kutta (RK4) with substeps `ceil(total / 0.002)` clamped to `1–64`, where `total = dt * time_scale`. Without damping, energy is conserved to high precision.
- **Shadow trajectory and Lyapunov estimate:** A shadow copy `(s_theta1, s_w1)` starts at `theta1 + 1e-6` and is integrated alongside `(theta2, w2)`. After each frame, the relative angle separation `sep = max(|theta1 - s_theta1|, 1e-12)` updates a smoothed estimate: `lyapunov = 0.995 * lyapunov + 0.005 * max(ln(sep / 1e-6), -5) / total`.
- **Mechanical energy:** `KE = 0.5 m1 v1 + 0.5 m2 v2` with `v1 = w1^2 l1^2` and `v2 = v1 + w2^2 l2^2 + 2 l1 l2 w1 w2 cos(θ1−θ2)`, and `PE = −(m1+m2)g l1 cosθ1 − m2 g l2 cosθ2 + (m1+m2)g l1 + m2 g l2` (zero at rest hanging down).

## Controls and Presets

| Key | Meaning | Range | Step | Default |
|---|---|---|---|---|
| `m1` | Upper bob mass | 0.2–5.0 | 0.1 | 1.0 |
| `m2` | Lower bob mass | 0.2–5.0 | 0.1 | 1.0 |
| `l1` | Upper rod length | 0.3–2.0 | 0.05 | 1.0 |
| `l2` | Lower rod length | 0.3–2.0 | 0.05 | 1.0 |
| `gravity` | Gravitational acceleration `g` | 0.0–20.0 | 0.1 | 9.81 |
| `damping` | Linear angular velocity damping | 0.0–1.0 | 0.01 | 0.0 |
| `theta1` | Initial upper angle (resets) | -180–180° | 1 | 120° |
| `theta2` | Initial lower angle (resets) | -180–180° | 1 | 0° |
| `trail_length` | Number of tip trail points kept | 0–600 | 10 | 240 |
| `time_scale` | Simulation speed multiplier | 0.1–3.0 | 0.1 | 1.0 |
| `seed` | PRNG seed (deterministic dynamics; resets) | 1–9999 | 1 | 1337 |

**Presets:**
- `chaotic` — **Chaotic:** `theta1 = 2.094 rad (120°)`, `theta2 = 0°`.
- `periodic_small` — **Small Oscillation:** `theta1 = 0.25 rad (~14°)`, `theta2 = -0.1 rad (~-6°)`.
- `flip` — **Full Flip:** `theta1 = 2.8 rad (~160°)`, `theta2 = 0.2 rad (~11°)`.
- `high_energy` — **High Energy:** `theta1 = 3.05 rad (~175°)`, `theta2 = 0.05 rad (~3°)`.
- `near_separatrix` — **Near Separatrix:** `theta1 = 2.4 rad (~138°)`, `theta2 = -0.2 rad (~-11°)`.

## Metrics and How to Read Them
- **Energy:** Total mechanical energy divided by initial energy magnitude (primary metric). Stays near `1.000` without damping; drops when `damping > 0`.
- **Max Angle:** Largest `max(|theta1|, |theta2|)` observed since reset, in radians; exceeds `pi` when a rod flips over the top.
- **Tip Speed:** `|w1 l1| + |w2 l2|`, a proxy for how violently the lower bob is moving.
- **Lyapunov Estimate:** Smoothed finite-time divergence rate of the `1e-6` shadow trajectory; large positive values indicate sensitive dependence, small or near-zero values indicate regular motion.
- **Steps:** Frames elapsed since reset.

## Guided Experiments
1. **Regular vs. chaotic:** Run `periodic_small` for a few seconds, then switch to `chaotic`. Compare the trail geometry, `Max Angle`, and `Lyapunov Estimate`. *Question:* What happens to the phase-space inset and Lyapunov estimate when the orbit leaves the small-angle regime?
2. **Energy conservation and damping:** With `chaotic` active, keep `damping = 0` for 30 seconds, then raise `damping` to `0.2`. *Question:* Does `Energy` remain at `1.000` undamped, and how quickly does the pendulum settle once damped?
3. **Near-separatrix sensitivity:** Apply `near_separatrix`, let it run briefly, then nudge `theta1` by `1°`. *Question:* How quickly do the two trajectories diverge, and how does that match the rise in `Lyapunov Estimate`?

## Model Limitations
- Planar 2D motion only; no out-of-plane swinging, rod elasticity, or air drag beyond simple linear damping.
- The shadow trajectory is not periodically renormalized, so the Lyapunov estimate is a finite-time diagnostic that can saturate or drift rather than a converged maximal exponent.
- `seed` has no dynamical role because the equations are fully deterministic.
- The phase-space inset shows only the `(theta1, w1)` projection, hiding `(theta2, w2)`.
