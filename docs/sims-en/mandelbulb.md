# Mandelbulb Fractal

**ID:** `mandelbulb` · **Category:** Fractals · **Default colormap:** `copper` · **Equation:** `z_{n+1} = z_n^p + c` (`p = 8`, spherical coordinates), `DE = ½ |z| ln|z| / |dz|`

## 1. What You See on Screen

A real-time 3D raymarched Mandelbulb rotating slowly against a dark vertical gradient background, rendered in the `copper` colormap. The bulb's lobed, self-similar ridges and cavities are lit by a directional light with diffuse and rim shading. Drag to orbit the camera around the fractal and scroll to zoom in and out. Switching `View Mode` recolors the surface by lighting (`Shaded`), minimum orbit-trap radius (`Orbit Trap`), or escape-iteration depth (`Iteration Depth`). The scene is evaluated on a fixed internal `160 × 120` grid and nearest-neighbor upscaled to the display, so fine fractal edges show slight blockiness at large canvas sizes.

## 2. Mathematical Mechanism

Each pixel casts a ray from an orbiting camera at distance `dist = 3.2 / zoom` along `(yaw, pitch)`:

- Camera origin `ro = [dist cos(pitch) sin(yaw), dist sin(pitch), dist cos(pitch) cos(yaw)]`, with `pitch` defaulting to `0.3` (dragging clamps `pitch` to `[-1.3, 1.3]`).
- Ray direction `rd = normalize(fwd + right · 0.72u + up · 0.72v)`, where `(u, v)` span `[-1, 1]` with aspect correction.

For a sample point `p = ro + rd · t`, the distance estimator iterates `z ← z^p + c` (with `z_0 = p`, `c = p`) up to `iterations` times:

- Convert `z` to spherical coordinates: `r = |z|`, `θ = arccos(z_z / r)`, `φ = atan2(z_y, z_x)`.
- Escape test: stop early if `r > 2.0`.
- Power map: `r' = r^p`, `θ' = pθ`, `φ' = pφ`, `z' = [r' sin θ' cos φ' + c_x, r' sin θ' sin φ' + c_y, r' cos θ' + c_z]`.
- Derivative accumulation: `dr ← (r^p / r) · p · dr + 1` (starting from `dr = 1`).
- Orbit trap: track the minimum `r` encountered (`trap`).

After the loop, interior (non-escaping) points return `d = 0` and `iter = iterations`. Escaped points return the distance estimate `d = max(0, 0.5 · ln(r) · r / max(dr, 1e-5))` and `iter = i + 1`.

**Raymarching and shading.** Each ray takes up to `40` steps: if `d < 0.0025` the ray hits the surface; otherwise it advances `t ← t + d` and stops past `t > 5.5`. Surface normals come from forward finite differences of `d` with step `ε = 0.0025`. Lighting uses `light = normalize([0.8 cos(la), 0.75, 0.8 sin(la)])` from `light_angle` (`la`), with diffuse `diff = max(n · light, 0)` and rim `rim = (1 - |n · (-rd)|)^3`, giving `shade = clamp(0.14 + 0.78 diff + 0.22 rim, 0, 1)`.

**View modes.**

- `shaded`: field value `shade`.
- `orbit`: `ot = clamp(trap / 1.4, 0, 1)` (or `0.5` if `trap > 1e8`), value `(0.2 + 0.8 ot)(0.55 + 0.45 shade)`.
- `depth`: value `(0.15 + 0.85 · hit_iter / iterations)(0.6 + 0.4 shade)`, with background set to `0.0` instead of the gradient.

## 3. Controls and Presets

| Key | Label | Type / range | Step | Default | Meaning |
|---|---|---|---|---|---|
| `power` | Mandelbulb Power | 2.0 – 12.0 | 0.1 | 8.0 | Exponent `p` in the spherical power map `z^p + c` |
| `iterations` | Iterations | 3 – 14 (integer) | 1 | 8 | Maximum DE iteration depth per ray sample |
| `zoom` | Zoom | 0.5 – 4.0 | 0.05 | 1.6 | Camera distance is `3.2 / zoom` |
| `rotation_speed` | Rotation Speed | 0.0 – 1.0 | 0.02 | 0.15 | Auto-orbit yaw speed multiplier |
| `light_angle` | Light Angle | 0.0 – 360.0 (deg) | 5.0 | 45.0 | Azimuth of the directional light around the scene |
| `time_scale` | Time Scale | 0.1 – 3.0 | 0.1 | 1.0 | Multiplier on simulation time / yaw rotation |
| `view_mode` | View Mode | `shaded`, `orbit`, `depth` | — | `shaded` | Surface shading mode (`Orbit Trap` or `Iteration Depth`) |
| `seed` | Seed | 1 – 9999 | 1.0 | 1337 | Stored RNG seed (does not alter deterministic geometry) |

**Pointer interaction.** Left-drag changes `yaw` by `0.01 rad/px` and `pitch` by `0.01 rad/px`; the mouse wheel multiplies `zoom` by `1.1` (or `0.9` when a modifier button is held). Auto-rotation advances `yaw` by `dt · 60 · time_scale · 0.01 · rotation_speed` radians per frame.

**Presets** (each resets `yaw = 0`, `pitch = 0.3`, `steps = 0` and sets `power`, `iterations`, `zoom`):

| Preset id | Name | `power` | `iterations` | `zoom` |
|---|---|---|---|---|
| `classic` | Classic Mandelbulb | 8.0 | 8 | 1.6 |
| `power3` | Cubic Bulb | 3.0 | 9 | 1.8 |
| `detail` | High Detail | 8.0 | 12 | 1.7 |
| `zoom` | Close-Up Zoom | 8.0 | 10 | 3.0 |
| `satellite` | Satellite Bulb | 9.0 | 10 | 2.2 |

## 4. Metrics and How to Read Them

- **Power** — current exponent `p` (`power`), formatted to one decimal place.
- **Mean Iterations** (primary metric) — average DE iteration count accumulated over all `160 × 120 = 19,200` pixels (misses contribute `0`; hits contribute `hit_iter`, which equals `iterations` for bounded interior points). Higher values indicate denser surface coverage and deeper iteration along hit rays.
- **Surface Fraction** — fraction of the `160 × 120` rays that hit the fractal (`d < 0.0025` within `40` steps and `t ≤ 5.5`). Increases with `zoom` or higher `power` when the bulb fills more of the viewport.
- **Steps** — total simulation `step(dt)` ticks since creation or the last reset.

## 5. Guided Experiments

1. **Power morphing (`classic` → `power3`).** Load `classic` (`power = 8`, `iterations = 8`) and step `power` down through `6`, `4`, and `3` while watching `Surface Fraction` and the silhouette. Compare with `power3` (`Cubic Bulb`). *Question:* how do the spherical power map's lobes and cavities change as `p` moves from the classic octic bulb (`p = 8`) to the cubic bulb (`p = 3`)?
2. **Iteration budget vs. detail (`detail` vs. `classic`).** Load `detail` (`iterations = 12`), then lower `iterations` to `4` and `3`, and compare `Mean Iterations` and edge crispness against `classic` (`iterations = 8`). *Question:* why do low iteration counts flatten small surface features and reduce `Mean Iterations`, and where does the DE start underestimating the true distance?
3. **Orbit trap vs. iteration depth (`orbit`, `depth`).** On `satellite` (`power = 9`, `iterations = 10`), cycle `View Mode` through `shaded`, `orbit`, and `depth` while rotating the view. *Question:* why does `Orbit Trap` highlight thin filaments and valleys by minimum orbit radius, while `Iteration Depth` separates fast-escaping exterior shells from bounded interior regions?

## 6. Model Limitations

- The internal raymarch buffer is fixed at `160 × 120` and upscaled nearest-neighbor, so fine fractal filigree and distant cavities alias at high display resolutions.
- Raymarching is capped at `40` steps with hit threshold `0.0025` and max travel `t > 5.5`; grazing rays can overstep or miss thin features, and `iterations` is capped at `14`.
- The spherical-coordinate power map (`θ → pθ`, `φ → pφ`) is an approximate 3D Mandelbrot generalization and exhibits axis-seam artifacts (especially at the polar axis `z_x = z_y = 0` and for non-integer `power`).
- The `seed` parameter is stored and reported but never used in the distance estimator, camera, or rendering; the geometry is fully deterministic.
- `light_angle` is not reset by `apply_preset`, so lighting settings carry over when switching presets.
