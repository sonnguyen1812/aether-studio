# Boids Flocking (`boids`)

**Category:** Emergence · **Colormap:** copper · **Equation:** `v' = w_s S + w_a A + w_c C,  φ = |Σ v̂_i| / N`

## What You See on Screen

A 2D flock of chevron-shaped boid glyphs (three velocity-aligned segments plus a faint central parchment dot) moves across a dark display. Each boid leaves a short fading trail of past positions, brightening toward the body; trail segments that jump across a toroidal wrap boundary are omitted so no streaks cross the screen. Color encodes speed fraction `t = (|v| - 0.35 v_max) / (0.65 v_max)`: slow boids blend from cyanotype blue to sage green (`t < 0.5`), and fast boids from sage to warm copper (`t ≥ 0.5`). When the pointer field is active, two concentric rings mark its reach and strength — terracotta when attracting, cyanotype when repelling.

## Physical and Mathematical Mechanism

The model is a discrete-time 2D Reynolds flocking system with `N` point-velocity agents. Each step clamps `dt` to `[0.001, 0.05] s` and runs an all-to-all `O(N²)` neighbor scan. Under toroidal wrapping (`wrap = true`), displacement uses the minimum-image convention `Δx -= w · round(Δx / w)`; otherwise walls steer and reflect boids.

Each boid `i` collects neighbors `j` within `vision_radius` (`R`) and computes three steering accelerations that each target a unit direction scaled to `max_speed` (`v_max`), creating a velocity-error gain:

- **Alignment** (`cnt > 0`, gain `2.0 w_a`): sums neighbor velocities `Σ v_j`; steers toward `(Σ v_j / |Σ v_j|) · v_max`.
- **Cohesion** (`cnt > 0`, gain `1.2 w_c`): sums relative offsets `Σ (r_j - r_i)`; steers along the unit direction to the local centroid, `(Σ Δr / |Σ Δr|) · v_max`.
- **Separation** (`d < sep_r`, gain `2.4 w_s`): for `sep_r = max(0.45 R, 12) px`, accumulates repulsion `S = -Σ r̂ · (sep_r - d) / sep_r`; steers toward `(S / |S|) · v_max`.

When the pointer is active within `R_p = 180 px`, it adds `(s · r̂ · v_max - v_i) · 10 · (1 - d / R_p) · pointer_strength`, with `s = +1` for an attractor and `s = -1` for a repeller. If `wrap = false`, a boundary margin `max(0.12 · min(w, h), 30) px` adds inward steering at `8 v_max` and crossing a wall clamps position and reflects the normal velocity. The summed acceleration is capped at `|a| ≤ 4 v_max`, integrated via `v += a dt`, speed is clamped to `[0.35 v_max, v_max]`, and position advances by `x += v dt`. The order parameter is `φ = |Σ v̂_i| / N ∈ [0, 1]`, where `0` is isotropic heading and `1` is globally aligned flight.

## Controls

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `count` | Boids | 40–600 (10) | 300 | Agent count; changing resets the flock |
| `separation` | Separation | 0.0–3.0 (0.05) | 1.4 | Weight `w_s` on short-range repulsion |
| `alignment` | Alignment | 0.0–3.0 (0.05) | 1.5 | Weight `w_a` on neighbor velocity matching |
| `cohesion` | Cohesion | 0.0–3.0 (0.05) | 1.0 | Weight `w_c` on steering toward local centroid |
| `vision_radius` | Vision Radius | 20–160 px (5) | 75 px | Perception radius `R`; sets `sep_r = max(0.45 R, 12)` |
| `max_speed` | Max Speed | 20–300 px/s (5) | 150 px/s | Cruise speed cap; sets floor `0.35 v_max` and `max_force = 4 v_max` |
| `trail_length` | Trail Length | 0–24 (1) | 10 | Past samples drawn per boid (`0` disables trails) |
| `wrap` | Wrap Edges | toggle | on | Toroidal wrapping vs. boundary steering and bounce |

**Pointer:** Primary drag attracts (terracotta), secondary/second-button drag repels (cyanotype), and release deactivates the field. Scrolling adjusts `pointer_strength` in `[0.2, 3.0]` (`×0.85` while a button is held, `×1.15` otherwise), scaling ring radius as `clamp(16√strength, 8, 34) px`.

## Presets

| Preset ID | Name | `count` | `sep` | `align` | `coh` | `vision` | `max_speed` | `trail` | Notes |
|---|---|---|---|---|---|---|---|---|---|
| `murmuration` | Murmuration | 300 | 1.4 | 1.5 | 1.0 | 75 | 150 | 10 | Balanced default (`wrap = true`); evolving traveling waves |
| `vortex` | Vortex | 240 | 1.0 | 1.8 | 1.4 | 90 | 170 | 14 | Ring initialization (`r = 0.12–0.40 min(w,h)`) with tangential velocity |
| `predator` | Predator / Attractor | 260 | 1.6 | 1.6 | 0.7 | 85 | 165 | 12 | Starts with an active repeller at center `(w/2, h/2)` |
| `split` | Split Flock | 300 | 1.8 | 1.4 | 0.25 | 65 | 150 | 9 | Two Gaussian clouds at `0.25w` / `0.75w` moving up / down at `±0.75 v_max` |
| `swarm` | Tight Swarm | 200 | 1.8 | 0.7 | 1.6 | 55 | 110 | 6 | Slow, short-vision cohesive clumps with weak alignment |

## Metrics

- **Boids:** Current population (`40–600`).
- **Order φ (primary):** Global polarization `|Σ v̂_i| / N ∈ [0, 1]`. Approaches `1` when headings align; stays low during isotropic flight, circling, or opposing streams even if local grouping is strong.
- **Mean Speed:** Average speed `(1/N) Σ |v_i|` in `px/s`, bounded in `[0.35, 1.0] × max_speed` (`52.5–150 px/s` at default). High values indicate sustained strong steering pressure.
- **Avg Neighbors:** Mean count of other boids within `vision_radius` per boid (`0.0` right after reset until the first step). Compares local density to perception horizon.
- **Boundary:** `Wrap` for toroidal space or `Steer` for boundary steering and wall bounce.

## Guided Experiments

1. **Alignment-driven order transition:** From `murmuration`, set `separation = 0.0`, `cohesion = 0.0`, `alignment = 2.0`, `vision_radius = 140 px`, `count = 200`. Watch `Order φ` climb from an initially disordered state toward high polarization (`> 0.75`) while boids relax toward near-cruise speed. *Question:* What is the smallest `vision_radius` (try `40`, `75`, `140 px`) at which orientation waves still percolate around the torus? How does `Avg Neighbors` signal the connectivity threshold?
2. **Local swirl vs. global order:** Load `vortex`, then compare with `swarm` (and try `swarm` with `alignment = 0.0`). In `vortex`, trails show coherent rotating lanes and high `Avg Neighbors`, yet `Order φ` stays modest because velocity directions cancel around the loop; in `swarm`, dense tumbling clumps form at lower mean speed (`≤ 110 px/s`). *Question:* Why can local directional coherence coexist with a low `Order φ`, and how does raising `vision_radius` to `160 px` alter the vortex?
3. **Repeller shadows and split streams:** Load `predator` and observe the cyanotype `180 px` repeller clearing the center; drag primary to switch to a terracotta attractor, or secondary to steer a repeller, and scroll to vary strength. Next load `split` and toggle `wrap` off to activate `Steer` mode. *Question:* How does replacing toroidal wrapping with a `12%` boundary margin and wall reflections change `Order φ` and the sharpness of the counter-streaming interface?

## Model Limitations

- Agents are 2D kinematic point masses with direct velocity steering — no rotational inertia, finite turning rate, 3D altitude, or aerodynamic interaction.
- Neighbor search is exact all-to-all `O(N²)` with no spatial index, bounding practical `count` near `600`.
- Separation distance is locked to `0.45 × vision_radius` rather than independently tunable, and cohesion/alignment normalize target vectors to unit length so steering magnitude is distance-independent.
- The pointer uses a fixed `180 px` influence disk with a linear falloff that does not invert near an attractor core (`d → 0`), so boids can pass across the center instead of orbiting smoothly; releasing the pointer clears the initially active `predator` repeller.
- Speeds are strictly clamped above `0.35 v_max` (no hovering) and below `v_max`, with no stochastic noise or blind-angle occlusion.
