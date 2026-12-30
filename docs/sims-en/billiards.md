# Chaotic Billiards

**Category:** Chaos · **Preset metric:** Lyapunov λ · **Default colormap:** copper

## What You See on Screen

A 2D billiard table outlined in grey-blue on a dark stage, with a primary ball (parchment white with a copper halo) leaving a fading trail that grades from dark blue tail to bright head over `trail_length` points. When enabled, a second **Lyapunov pair** ball (cyan) starts `1e-5` units away with a slightly rotated velocity and leaves its own cyan trail.

Two tables also contain a terracotta circular obstacle: **Sinai Square** (center `(0, 0)`) and **Sinai Triangular** (center `(0, −0.12)`), both using `obstacle_radius`. A small bottom-right inset (when `show_section` is on) plots bounce records as sage-green dots.

Clicking inside the table repositions the ball and resets trails and Lyapunov accumulators; dragging steers the launch velocity toward the pointer at `ball_speed`. The mouse wheel scales `ball_speed` by ×1.1 (or ×0.9 with button modifier), clamped to 0.2–4.0.

## Physical and Mathematical Mechanism

The particle moves freely at constant speed and reflects specularly off boundaries:

```
p(t+dt) = p + v dt,  v' = v − 2(v·n)n  (|v| conserved)
```

Each frame is integrated in `SUBSTEPS = 16` substeps over `dt · time_scale`. Collisions with the circular obstacle (when present) and table walls reflect the velocity normal component only when moving inward (`v·n` toward the wall), projecting the position back onto the boundary.

**Tables (normalized coordinates):**

- **Sinai Square (`sinai`):** square `|x|, |y| ≤ 0.85` with central obstacle at `(0, 0)`.
- **Bunimovich Stadium (`stadium`):** rectangle `|x| ≤ 0.55, |y| ≤ 0.45` capped by semicircles of radius `0.45` centered at `(±0.55, 0)`.
- **Circular (`circular`):** disk of radius `0.9` (integrable: angular momentum is conserved).
- **Mushroom (`mushroom`):** circular cap of radius `0.55` centered at `(0, 0.2)` atop a stem `|x| ≤ 0.3, y ∈ [−0.78, 0.2]` (mixed regular/chaotic phase space).
- **Sinai Triangular (`triangle`):** triangle with vertices `(0, 0.88)` and `(±0.88, −0.62)` with obstacle at `(0, −0.12)`.

**Lyapunov estimate:** each frame computes pair separation `d = |p₂ − p₁|` and accumulates `ln(d / d_prev)` over elapsed time. Whenever `d > 0.05`, ball 2 is renormalized back to separation `PAIR_EPS = 1e-5` along the separation vector (Benettin rescaling), preventing saturation while measuring exponential divergence `λ = ⟨ln(d/d_prev)⟩ / Δt`.

## Controls and Presets

| Control | Meaning | Range (step) | Default |
|---|---|---|---|
| `table` | Table geometry (`sinai`, `stadium`, `circular`, `mushroom`, `triangle`) | select | `sinai` |
| `ball_speed` | Constant speed `|v|`; rescales current velocities | 0.2–4.0 (0.05) | 1.2 |
| `obstacle_radius` | Radius of Sinai/Triangle central scatterer | 0.05–0.35 (0.01) | 0.18 |
| `trail_length` | Number of stored trail points per ball | 50–1500 (50) | 500 |
| `show_pair` | Show cyan perturbed pair ball and compute λ | on/off | on |
| `show_section` | Show Poincaré section inset | on/off | on |
| `time_scale` | Integration speed multiplier | 0.1–4.0 (0.1) | 1.0 |
| `seed` | RNG seed for initial position and angle (resets) | 1–9999 (1) | 1337 |

**Presets:**

- `sinai` (*Sinai Billiard*): Sinai Square, speed 1.2, obstacle radius 0.18, pair on.
- `stadium` (*Stadium (Bunimovich)*): Bunimovich Stadium, speed 1.3, pair on.
- `circular` (*Circular (Integrable)*): Circular table, speed 1.1, pair on.
- `mushroom` (*Mushroom*): Mushroom table, speed 1.2, pair on.
- `lyapunov_pair` (*Lyapunov Pair*): Sinai Square, speed 1.4, pair and section both on.

## Metrics and How to Read

- **Table**: active table label.
- **Speed |v|**: instantaneous particle speed; remains constant except when rescaled by controls.
- **Bounces**: total primary-ball boundary/obstacle impacts since reset.
- **Wall Hits**: displayed as `wall_hits / obs_hits` (obstacle collisions increment `obs_hits`; in the current code `wall_hits` remains 0).
- **Divergence**: current Euclidean separation between primary and pair balls.
- **Lyapunov λ** (primary): finite-time maximal Lyapunov exponent estimate (clamped ±50); near 0 for integrable motion, clearly positive for chaotic tables.

## Guided Experiments

1. **Integrable vs. chaotic** — Run `circular` for 10 seconds, then switch to `sinai` or `stadium` with the same seed. *Observe:* On the circular table the cyan pair stays close to the white ball and `Lyapunov λ` hovers near 0; on Sinai or Stadium `Divergence` rapidly grows and `λ` becomes strongly positive. *Question:* Why does a circular billiard preserve a caustic and avoid exponential separation?
2. **Lyapunov pair and obstacle size** — Run `lyapunov_pair` (Sinai, speed 1.4) and watch `Divergence` climb from `1e-5` to `0.05` before renormalizing back to `1e-5`. Then vary `obstacle_radius` from `0.05` to `0.35`. *Observe:* A larger scatterer produces more frequent deflections and a higher `λ`. *Question:* How does `ball_speed` affect the exponent when rescaled by time?
3. **Mixed phase space** — Run `mushroom` and compare its trajectory and `λ` to `stadium`. Drag the ball inside the mushroom cap to aim a nearly horizontal trajectory. *Observe:* Orbits trapped in the cap stay regular (low divergence), while stem-colliding orbits become chaotic. *Question:* What role does the Poincaré section inset play, and why do its points currently lie on the horizontal midline?

## Model Limitations

- A single point particle with no spin, friction, or particle–particle interactions; reflections are purely specular.
- Fixed 16 substeps can allow small tunneling/pentration into thin boundaries at very high `ball_speed` or small `obstacle_radius`, though positions are snapped back to the boundary.
- The Poincaré section records boundary position `s` but leaves the tangential velocity component `sec_v = 0`, so plotted points fall along `y = 0.5`; `wall_hits` is likewise not incremented on plain wall reflections, and `λ` is a finite-time single-trajectory estimate reset by pointer clicks.
