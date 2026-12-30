# Phyllotaxis Golden Angle

## What You See on Screen
A spiraling botanical rosette of primordia growing outward from a golden central meristem. As time advances, new nodes emerge near the center and older nodes push outward. Consecutive nodes are connected by faint lines, and each node is also linked to the node 13 steps earlier, revealing the characteristic spiral parastichies (spiral families) of a sunflower head or cactus crown. Dragging horizontally across the canvas sweeps the divergence angle across `0–360°` in real time.

## Physical and Mathematical Mechanism
This is a deterministic Vogel-style phyllotaxis model:

```
r_n = sqrt(n / N),    theta_n = n · alpha
```

- **Angle rule:** Primordium `n` is placed at `theta_n = seed * 0.0137 + n * divergence_angle` (in radians).
- **Radial growth with spiral pull:** The code modifies the classical square-root radial law to:
  `r_n = (sqrt(n) / sqrt(N)) * (1 - 0.3 * pull) + pull * 0.35 * (n / N)^0.75`,
  where `N = particle_count` and `pull = spiral_pull`. At `pull = 0`, the radius is the standard `sqrt(n/N)` disk packing; increasing `pull` shrinks the inner disk term and adds an outer `n^0.75` term that pushes older primordia into steeper spiral bands.
- **Growth dynamics:** Each frame advances `dt_eff = dt * time_scale` and accumulates `growth_rate * dt_eff`; each full unit spawns one new primordium with `seq = last.seq + 1`, removing the oldest when the active count exceeds `particle_count`. Reset seeds the innermost `min(particle_count, 24)` nodes immediately.
- **Optimal packing:** The golden angle `137.507764...°` is the most irrational fraction of a full turn (`1 - 1/phi`), preventing nearby primordia from aligning along radial spokes.
- **Rendering links:** Lines connect node `i-1` to `i` (alpha 0.35) and node `i-13` to `i` (alpha 0.16) once `i >= 13`, highlighting 13-step Fibonacci parastichy neighbors.

## Controls and Presets

| Key | Meaning | Range | Step | Default |
|---|---|---|---|---|
| `divergence_angle` | Angular step between successive primordia | 0–360° | 0.01 | 137.5078° |
| `growth_rate` | Primordia spawned per second (at `time_scale = 1`) | 1–120 | 1 | 24 |
| `particle_count` | Target capacity `N` of the head | 32–800 | 1 | 320 |
| `spiral_pull` | Strength of radial reshaping toward spiral bands | 0–1 | 0.01 | 0.25 |
| `color_mode` | Palette: `age`, `spiral`, or `mono` | Select | — | `age` |
| `time_scale` | Simulation speed multiplier | 0.1–4.0 | 0.05 | 1.0 |
| `seed` | Initial phase offset (`seed * 0.0137` rad) | 0–1000 | 1 | 42 |

**Presets:**
- `sunflower` — **Sunflower:** Golden angle, rate 20, 400 nodes, pull 0.15, `age` palette.
- `fibonacci` — **Fibonacci 610:** Golden angle, rate 16, 610 nodes, pull 0.05, `spiral` palette.
- `vortex_flower` — **Vortex Flower:** 99.5° angle, rate 30, 480 nodes, pull 0.65, `spiral` palette, time scale 1.2.
- `cactus` — **Cactus:** 136.5° angle, rate 14, 260 nodes, pull 0.45, `mono` palette, time scale 0.8.
- `alternate_spiral` — **Alternate Spiral:** 222.4922° angle, rate 28, 360 nodes, pull 0.30, `age` palette.

## Metrics and How to Read Them
- **Divergence Angle:** Current angular step `alpha` in degrees.
- **Golden Error:** Shortest circular distance in degrees between `alpha` and `137.5078°` (also the primary metric). Small values indicate near-optimal packing; large values produce radial spokes and gaps.
- **Particle Count:** Number of primordia currently drawn.
- **Radius:** Maximum `r_n` among active primordia (normalized to the display disk).
- **Steps:** Number of simulation frames elapsed.

## Guided Experiments
1. **Near-golden deviations:** Start from `sunflower` and nudge `divergence_angle` from `137.51°` to `137.0°`, then to `135.0°`. Watch the clean spiral families collapse into distinct radial spokes. *Question:* How small a change in Golden Error is enough to break the uniform parastichy packing?
2. **Spiral pull reshaping:** Compare `fibonacci` (`pull = 0.05`) with `vortex_flower` (`pull = 0.65`) and sweep `spiral_pull` at fixed golden angle. *Question:* How does the radial profile shift from a flat disk to a funnel-like vortex, and what happens to node spacing near the outer rim?
3. **Alternate lattice:** Run `alternate_spiral` (`222.4922°`, which is `360° - 137.5078°`) and compare its handedness and mirror symmetry with `sunflower`. *Question:* Why does negating the golden angle produce a mirror-image spiral with the same packing quality?

## Model Limitations
- A purely geometric placement model with fixed angular step; there is no physical mutual repulsion, auxin transport, or elastic deformation between primordia.
- Radius depends only on sequence index `n` and parameters, so nodes do not push each other outward dynamically.
- The 13-step parastichy overlay is hardcoded; other Fibonacci counts (e.g., 21 or 34) are not drawn automatically.
- Color modes are purely visual encodings of age or sequence, not biological differentiation.
