# Ray Optics Lab

**Simulation ID:** `rayoptics` · **Category:** Optics · **Default colormap:** `copper`

## What You See on Screen

A 2D optical bench centered on a horizontal optical axis (`x` from `-1.0` to `+1.0` world units, `y` pointing downward). An amber ring marks the point source, and up to 21 colored rays (cycling through a five-color spectrum) trace straight paths through optical elements drawn in cyan:

- **Convex Lens / Lens Bench:** a vertical thin-lens segment at `lens_pos.x` spanning `±0.55 u`, with amber focal-point markers at `x = lx ± f`.
- **Concave Mirror:** a parabolic mirror spanning `rx ∈ [-0.35, 0.35]` and its focus at `x = 0.18 - f`.
- **Prism:** an isosceles glass triangle (`(0, -0.22)`, `(-0.26, 0.22)`, `(0.26, 0.22)`) dispersing incoming rays.
- **Total Internal Reflection:** a glass block entrance wall (`x = -0.25`) and slanted upper interface from `(-0.25, -0.30)` to `(0.55, -0.10)`.

Clicking anywhere outside the optical element moves the light source (clamped to `x ∈ [-0.9, 0.6]`, `y ∈ [-0.6, 0.6]`). Clicking and dragging near the lens or mirror modifies its focal length / curvature and position (see Controls).

## Physical and Mathematical Mechanism

The simulation displays the governing equations `n1 sin(theta1) = n2 sin(theta2)` and `1/f = 1/do + 1/di`, and is static (re-traced on every parameter change, preset switch, or drag).

- **Vector refraction and reflection:** Refraction implements Snell's law in vector form, `k = 1 - eta^2 (1 - c_i^2)` where `c_i = -d · n` and `eta = n1 / n2`; if `k < 0`, total internal reflection occurs (`refract` returns `None`). Otherwise `d_out = norm(eta d + n (eta c_i - sqrt(k)))`. Reflection uses `d - 2(d · n)n`.
- **Thin lens (`trace_lens`):** Rays span `t ∈ [-1, 1]`, hit `(lx, y0)` with `y0 = t * 0.55`, and exit with paraxial slope `dir = norm((1, -(y0 - lens_pos.y) / f))`, where `f = max(lens_focal, 0.04)`. Each outgoing ray is drawn in steps of `2.5 u` up to `Max Bounces` segments, stopping once `|x| > 1.5` or `|y| > 1.2`. In `bench`, the lens starts at `x = -0.15` instead of `0.0`.
- **Concave mirror (`trace_mirror`):** Parabolic surface `y = -rx^2 / (4f)` centered at `cx = 0.18`, with focal length `f = max(mirror_curvature, 0.05)`. Rays aim toward `(0.18, 0.28 t)` and reflect off the exact quadratic intersection with surface normal `n = norm((rel.x / (2f), 1))` for up to `Max Bounces` bounces.
- **Prism dispersion (`trace_prism`):** Ray index `i` maps to normalized wavelength `lam = i / max(n - 1, 1) ∈ [0, 1]`. Glass index varies linearly: `n_g = 1.52 + dispersion * (lam - 0.5) * 4.0`, ranging from `1.44` to `1.60` at the default `dispersion = 0.04`. Rays refract at the left face, cross the prism, and refract out of the right/base face (falling back to reflection if TIR occurs).
- **Total internal reflection (`trace_tir`):** Medium has `n_g = 1.50` (critical angle `arcsin(1/1.5) ≈ 41.8°`). Horizontal rays enter through the vertical wall, refract into the glass, and hit the slanted top interface. Using `sin_i = |d_in - n_use (d_in · n_use)|`, the ray reflects when `sin_i > 1 / n_g` and refracts into air otherwise, then continues straight for up to `min(Max Bounces, 4)` segments of `0.6 u`.

## Controls and Presets

| Control | Key | Type | Range / Step | Default | Meaning |
|---|---|---|---|---|---|
| Scene | `scene` | select | 5 presets | `convex_lens` | Active optical setup |
| Rays | `ray_count` | range | `3`–`21`, step `2` | `9` | Number of traced rays |
| Dispersion | `dispersion` | range | `0.0`–`0.12`, step `0.005` | `0.04` | Prism index spread (`n_g` multiplier) |
| Lens Focal | `lens_focal` | range | `0.10`–`0.45`, step `0.01` | `0.22` | Thin-lens focal length `f` (world units) |
| Mirror Curvature | `mirror_curvature` | range | `0.15`–`0.80`, step `0.01` | `0.32` | Concave mirror focal length `f` (world units) |
| Max Bounces | `bounces` | range | `1`–`12`, step `1` | `6` | Segment/bounce budget per ray |
| Show Normals | `show_normals` | toggle | `true` / `false` | `true` | Draw surface normal at first mirror/TIR hit |

**Pointer adjustment:** Dragging near the lens/mirror sets `mirror_curvature` (in `concave_mirror`) or moves `lens_pos` within `[-0.5, 0.5] × [-0.4, 0.4]` and couples `lens_focal`.

| Preset ID | Name | Setup |
|---|---|---|
| `convex_lens` | Convex Lens Focus | Thin lens at `x = 0`, source at `(-0.70, 0)` |
| `concave_mirror` | Concave Mirror | Parabolic mirror at `x = 0.18` |
| `prism` | Prism Rainbow Dispersion | Dispersive glass triangle at origin |
| `tir` | Total Internal Reflection | `n = 1.50` block with slanted top face |
| `bench` | Lens Bench | Thin lens shifted left to `x = -0.15`, source at `(-0.70, 0)` |

## Metrics and How to Read Them

- **Rays Traced:** Number of rays processed in the current trace (matches `Rays`).
- **Max Bounces:** Maximum interaction count reached across rays (fixed to `Max Bounces` for the thin lens, actual bounce depth for the mirror, `2` for the prism, and `min(Max Bounces, 4) + 1` or less for TIR).
- **Focal Estimate (`u`):** Primary metric. Reads `max(lens_focal, 0.04)` in lens/bench scenes, `max(mirror_curvature, 0.05)` in the mirror scene, and `0.000 u` in prism/TIR.
- **Dispersion Angle (`°`):** Angular spread between the minimum and maximum exiting ray angles (`atan2(d2.y, d2.x)`). Nonzero only in the `prism` scene (`0.00°` elsewhere).

## Guided Experiments

1. **Focal convergence (`convex_lens`, `lens_focal = 0.22`):** Start with the default preset. Observe that all rays meet at the amber focal marker `(0.22, 0)` regardless of source position (click to move the source). Now slide `lens_focal` to `0.10` and `0.45`. *Question:* Why does the ray bundle converge closer to or farther from the lens as `f` changes, and how does `Focal Estimate` track it?
2. **Critical angle in glass (`tir`, `ray_count = 9`):** Sweep `ray_count` from `3` to `21` and toggle `Show Normals`. Watch which rays escape through the slanted top interface (shallow incidence) versus bounce back into the medium (steep incidence). *Question:* At `n = 1.50`, what incident angle separates refraction from reflection, and how close is it to `arcsin(1/1.50) ≈ 41.8°`?
3. **Chromatic dispersion (`prism`):** Set `ray_count = 21`, compare `dispersion = 0.0`, `0.04`, and `0.12`. Watch the exit fan separate and read `Dispersion Angle`. *Question:* With `dispersion = 0.0`, why do all rays with different colors still follow the same exit angle, and how does `n_g = 1.52 + 4 · dispersion · (lam - 0.5)` control the spread?

## Model Limitations

- **Thin-lens approximation:** `trace_lens` uses the ideal paraxial mapping `y' = -y/f` independent of the incoming ray angle or source position; spherical aberration does not occur.
- **Paraxial/scripted TIR:** `trace_tir` evaluates only the first hit on the slanted interface and then extends one straight segment path up to `min(Max Bounces, 4)` times without solving further wall intersections. The concave mirror uses a true parabola (`-rx^2 / 4f`), while `Focal Estimate` simply reports parameter values rather than fitting ray intersections.
- **Linear dispersion & fixed geometry:** Prism uses an idealized linear `n_g(lam)` over five visual colors with no Fresnel reflection losses; `bounces`, `dispersion`, and `show_normals` have no effect on scenes where they are unused, and the simulation has no time evolution (`step` is a no-op).
