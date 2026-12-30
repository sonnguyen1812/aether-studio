# 3D Raymarched Fractals

## 1. What You See on Screen
A real-time 3D sphere-traced scene rendered in the `copper` colormap. You see a lit fractal or analytic solid—Mandelbulb, Mandelbox, Menger Sponge, Gyroid, Torus Knot, or Sphere—with soft cast shadows, ambient occlusion, specular highlights, and rim lighting against a subtle dark gradient background. Drag to orbit and scroll to zoom.

## 2. Physical & Mathematical Mechanism
- **Signed Distance Field (SDF) equation:** `p_{k+1} = p_k^n + c;  d(p) ≈ 0.5 ln(r) r / dr`.
- **Shape evaluation (`eval(p)`):** Coordinates are scaled by `q = p / scale` before evaluating the SDF (then multiplied back by `scale`):
  - **Mandelbulb (`mandelbulb`):** 5 iterations of spherical-coordinate power `n = power` (`z → r^n·(sin(nθ)cos(nφ), sin(nθ)sin(nφ), cos(nθ)) + q`), tracking derivative `dr`, returning `0.5·ln(r)·r / dr` (escape radius `r² > 4`).
  - **Mandelbox (`mandelbox`):** 5 iterations of box fold (`clamp(z, -1, 1)*2 - z`), sphere fold (`r² < 0.25` scales by 4; `r² < 1` scales by `1/r²`), and scale `s = -(1.5 + 0.5·scale)` plus offset `q`.
  - **Menger Sponge (`menger`):** 3 iterations of domain-repeated cross-subtraction (`rem_euclid(2) - 1`, scale ×3) combined via `max`.
  - **Gyroid (`gyroid`):** Rotating around Y by `time·0.5`, `|sin(1.7x)cos(1.7y) + sin(1.7y)cos(1.7z) + sin(1.7z)cos(1.7x)| - 0.32`, scaled by 0.42.
  - **Torus Knot (`torusknot`):** Rotating around Y by `time·0.5`, tube distance to a trefoil curve `rho - (0.72 + 0.3 cos 3θ)`, `z - 0.3 sin 3θ`, minus tube radius 0.17.
  - **Sphere (`sphere`):** `len(q) - 0.95`.
- **Sphere tracing:** Rays originate at `dist = 3.4 / zoom` along `(yaw, pitch)` and advance `t += d · 0.78` until `d < 0.0015` or `t > 6.5`, capped at `detail_steps` iterations (internal buffer max width 180 px).
- **Shading:** 4-tap tetrahedral normal (`ε = 0.002`), 10-step soft shadow (`8h/t`, `t ≤ 3`), 3-tap ambient occlusion, diffuse + `pow 20` Blinn-Phong specular + rim term, depth tint `0.85 + 0.15 sin(0.35 t)`.
- **Interaction:** Drag changes `camera_yaw`/`camera_pitch` by `0.01 rad/px` (pitch clamped `±1.4`); wheel multiplies `zoom` by `0.9` or `1.1`. Auto-rotate advances yaw at `0.25 rad/s`.

## 3. Controls & Presets
| Key | Label | Range / Options | Step | Default |
|---|---|---|---|---|
| `shape` | Shape | `mandelbulb`, `mandelbox`, `menger`, `gyroid`, `torusknot`, `sphere` | — | `mandelbulb` |
| `power` | Power | 2.0–12.0 | 0.25 | 8.0 |
| `scale` | Scale / Fold | 0.5–3.0 | 0.05 | 1.0 |
| `detail_steps` | Detail Steps | 16–96 | 4 | 36 |
| `camera_yaw` | Camera Yaw | −3.1416–3.1416 | 0.02 | 0.7 |
| `camera_pitch` | Camera Pitch | −1.4–1.4 | 0.02 | 0.35 |
| `zoom` | Zoom | 0.4–3.0 | 0.05 | 1.0 |
| `light_intensity` | Light Intensity | 0.2–2.5 | 0.05 | 1.2 |
| `time_scale` | Time Scale | 0.0–3.0 | 0.05 | 0.6 |
| `auto_rotate` | Auto Rotate | toggle | — | `true` |
| `seed` | Seed | 1–999 | 1 | 42 |

**Presets:**
- `mandelbulb` (Mandelbulb): `mandelbulb`, power=8, scale=1, 36 steps, yaw=0.7, pitch=0.35.
- `mandelbox` (Mandelbox): `mandelbox`, scale=1, 40 steps, yaw=0.9, pitch=0.3.
- `menger` (Menger Sponge): `menger`, 38 steps, yaw=0.6, pitch=0.45, light=1.25.
- `gyroid` (Gyroid): `gyroid`, 34 steps, yaw=0.5, pitch=0.25, light=1.3.
- `torusknot` (Torus Knot): `torusknot`, 38 steps, yaw=0.8, pitch=0.5, light=1.25.

## 4. Metrics & How to Read Them
- **Shape:** Active SDF geometry name.
- **Raymarch Steps Avg (primary):** Mean sphere-tracing iterations per pixel in the last rendered frame. Higher values indicate grazing angles, thin fractal detail, or tighter gaps near the surface.
- **Distance:** Mean ray hit distance `t` for pixels that hit the object (or camera distance if nothing hits).
- **Camera Yaw / Camera Pitch:** Current orbit angles in radians.
- **Steps:** Total simulation frames elapsed.

## 5. Guided Experiments
1. **Escape radius vs detail budget:** Load `mandelbulb` at `detail_steps = 20`, then raise to `80`. Watch `Raymarch Steps Avg` and the silhouette: how do missing iterations truncate fine bulbs, and when does visual quality plateau?
2. **Fold scale in Mandelbox:** Load `mandelbox` and vary `scale` from 0.5 to 2.5 while keeping `detail_steps = 40`. Observe how internal folding changes surface roughness and `Raymarch Steps Avg`.
3. **Temporal rotation in Gyroid vs Torus Knot:** Load `gyroid` and `torusknot` with `time_scale = 1.5` and `auto_rotate = false`. Compare how `time` drives the SDF geometry (Y-rotation at `0.5·time`) rather than camera motion, and inspect shadow/AO continuity.

## 6. Model Limitations
- Rendering uses a low-resolution internal buffer (max width 180 px) upscaled nearest-neighbor, so fine fractal filigree is softened.
- Fixed 5-iteration Mandelbulb/Mandelbox and 3-iteration Menger loops, plus a conservative step factor `0.78`, can cause slight overstepping or banding at high detail.
- `power` affects only the Mandelbulb, and `seed` is stored without perturbing the deterministic geometry.
