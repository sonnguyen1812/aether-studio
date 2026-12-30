# 3D Orbital Mechanics (`orbital3d`)

## 1. What You See on Screen

A perspective-projected 3D gravitational sandbox on a dark canvas. Faint reference axes and two tilted reference rings frame the origin, while glowing spheres (largest body haloed) move through space leaving fading 3D trails behind them. Bodies are depth-sorted back-to-front by rotated `z`, so nearer bodies draw on top and slightly brighter. Drag to orbit the camera; scroll to zoom.

## 2. Physical & Mathematical Mechanism

The simulator solves the softened N-body problem:

```
a_i = Σ_j G m_j (r_j - r_i) / (|r_j - r_i|² + ε²)^{3/2}
```

- **Force evaluation**: An $O(N^2)$ symmetric pair loop computes `f = G / r_softened³` once per pair $(i, j)$ and applies equal-and-opposite accelerations `m_j f d` and `-m_i f d`, where $d = r_j - r_i$ and $r_{\text{softened}} = \sqrt{|d|^2 + \varepsilon^2}$.
- **Time integration**: Symplectic velocity Verlet (kick–drift–kick). Each step advances by `h = dt * time_scale`: half-kick velocities by `0.5h`, drift positions by `h`, recompute all accelerations, then half-kick velocities again. Trails record positions up to `trail_length` points.
- **Potential energy**: `PE = -Σ_{i<j} G m_i m_j / sqrt(|r_i - r_j|² + ε²)`, paired with kinetic energy `KE = Σ ½ m_i |v_i|²`.
- **Circular-orbit setup**: Planets are initialized with speed `v = sqrt(G (M + m) / r)` in tilted orbital planes (`incl`, `phase`). Changing `preset`, `count`, or `gravity` triggers a reset; `softening`, `dt`, `time_scale`, `trail_length`, and camera settings apply live.

## 3. Controls & Presets

| Key | UI Label | Range / Step | Default | Meaning |
|---|---|---|---|---|
| `preset` | Scenario | 5 presets | `solar_system_3d` | Loads scenario and resets |
| `count` | Planets / Bodies | 3–120 (step 1) | 8 | Body count (clamped per preset); resets |
| `gravity` | Gravity G | 0.1–5.0 (0.05) | 1.0 | Gravitational constant $G$; resets |
| `softening` | Softening ε | 0.0–5.0 (0.05) | 0.5 | Plummer softening length $\varepsilon$ |
| `dt` | Time Step | 0.0005–0.02 (0.0005) | 0.003 | Base integration step |
| `time_scale` | Speed | 0.1–4.0 (0.1) | 1.0 | Multiplier on step size $h = dt \cdot \text{time\_scale}$ |
| `trail_length` | Trail Length | 0–300 (step 10) | 120 | Stored trail points per body |
| `yaw` | Camera Yaw | -3.1416–3.1416 (0.02) | 0.6 | Horizontal orbit angle (rad) |
| `pitch` | Camera Pitch | -1.4–1.4 (0.02) | 0.45 | Vertical orbit angle (rad) |
| `zoom` | Camera Zoom | 0.25–5.0 (0.05) | 1.0 | Projection scale multiplier |
| `auto_rotate` | Auto Rotate | toggle | `true` | Slowly yaws camera at 0.22 rad/s |

Pointer: drag orbits camera (`yaw += dx·0.01`, `pitch += dy·0.01`), wheel zooms (`×1.1` / `×0.9`).

**Presets** (each adjusts `count`, `softening`, `dt`, `trail_length`):
- `solar_system_3d`: Central star (`m = 1000`) plus `clamp(count, 4, 14)` planets (`m ∈ [0.4, 2.8]`) on near-coplanar orbits at `r = 30 + 14i`, inclination `0.04 + 0.025i`.
- `binary_stars`: Two stars (`m = 420`, `340`, separation 60) in a tilted circular binary (`0.5 rad`) plus up to `count - 2` low-mass (`0.2`) circumbinary bodies at `r ≈ 95 + 6i`.
- `figure_eight_3d`: Exact Chenciner–Montgomery three-body figure-8 choreography (`m = 1`, scale 50) tilted `0.35 rad` into 3D (`softening = 0.05`, `dt = 0.002`, trail 220).
- `trojan_asteroids`: Sun (`1000`) + Jupiter (`20`) at `r = 85`, `incl = 0.12`, with `clamp(count, 8, 120)` test particles (`m = 1e-4`) bunched around L4 (`+π/3`, green) and L5 (`-π/3`, purple) with ±0.22 rad, ±6% radius, and ±4 vertical scatter.
- `inclined_planets`: Sun (`1000`) + `clamp(count, 3, 14)` planets (`m ∈ [0.5, 3.5]`) at `r = 28 + 13i` with strong inclinations `0.15 + |sin(0.55i)| · 0.85 rad`.

## 4. Metrics

- **Bodies**: Active particle count.
- **Total Energy**: Current `KE + PE` (scientific notation). For bound systems this should stay negative and nearly constant.
- **Energy Drift** (primary): `(E - E₀) / |E₀| × 100%`, refreshed every 4 steps; bounded oscillation near 0% indicates healthy symplectic integration.
- **Camera Yaw / Pitch**: Current view orientation in radians.
- **Steps**: Total integration steps since reset.

## 5. Guided Experiments

1. **Symplectic conservation vs. step size**: Load `solar_system_3d`, set `auto_rotate = false`, `softening = 0.0`. Run at `dt = 0.003` and watch Energy Drift; then raise `dt` to `0.02`. Does the orbit still close, and how does Energy Drift grow?
2. **Figure-8 choreography**: Apply `figure_eight_3d` (`softening = 0.05`, `dt = 0.002`). Observe the tilted periodic weave. Now increase `softening` to `2.0` or `gravity` to `1.5` — what breaks the choreography first, and why does Energy Drift stay small even after the trajectory diverges?
3. **L4/L5 stability**: Apply `trojan_asteroids`. Note the two green/purple clouds librating around ±60° from Jupiter. Increase `count` to 120 and raise `dt` to `0.01` — do the Trojans stay trapped or leak out, and how does Energy Drift react?

## 6. Model Limitations

- Pure Newtonian gravity: no relativistic perihelion precession, radiation reaction, or frame dragging.
- O(N²) direct summation with no collisions, mergers, or mass loss; bodies pass through each other when `softening` is small.
- Softening modifies short-range attraction and is included in the reported potential energy, so it is not exact point-mass gravity unless `ε = 0`.
- Fixed step size with `time_scale` scaling `h` directly: raising Speed degrades accuracy and energy conservation.
- Rendering is a fixed-scale (`k = 1/150`) perspective projection with no depth-buffer occlusion; trails use back-to-front sort only for body discs.
