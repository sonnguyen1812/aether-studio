# Gravitational Lensing (`blackhole`)

## 1. What You See on Screen

A dark, high-contrast rendered view of a Schwarzschild-like black hole in front of a procedural starfield. At the center sits a pure-black circular shadow bounded by a bright photon ring and a faint Einstein ring. When enabled, an elliptical, Doppler-brightened accretion disk glows around the horizon. Stars near the hole stretch and shift azimuthally due to gravitational deflection. Drag to pan the camera; scroll to zoom.

## 2. Physical & Mathematical Mechanism

A per-pixel analytic thin-lens ray-bending shader rendered on a reduced internal grid (max 220×400 px) and upscaled:

```
alpha = 4GM/(c^2 b),  b_crit = (3*sqrt(3)/2) Rs,  theta_E = sqrt(4 Rs / D)
```

- **Screen geometry**: Each pixel maps to aspect-corrected world coordinates `(wx, wy)` divided by `camera_zoom` plus pan `(pan_x, pan_y)`. The hole's screen radius scale is `rs = 0.14 · mass`.
- **Shadow**: Pixels with impact parameter `d1 < b_crit = 2.598076 · rs` are blocked (black). In `binary_blackhole`, a secondary hole at `(0.62, 0.12)` with `rs₂ = 0.75·rs` adds its own shadow and lens.
- **Deflection & remap**: Unblocked pixels use `α = 4·rs / d1` (plus `4·rs₂ / d2` in binary) and Einstein radius `r_E = 2√rs`. The source radius is remapped to `|d1 − r_E²/d1|` (or the secondary's `d2` if closer), rotated by `θ + α`, and sampled from a two-scale procedural hash starfield modulated by `starfield_density`.
- **Accretion disk**: Flattened ellipse `ty = max(0.08, 1 − 0.82·tilt)`, `ρ = hypot(wx, wy/ty)`, spanning `inner = 2.6·rs` to `outer = inner + 0.85`. Brightness uses radial profile `(1−t)^1.4 · min(1, t/0.06)`, azimuthal beaming `max(0.12, 1 + 0.36·cosφ)^2.6`, and color shift `max(0.2, 1 + (0.5 − color_shift)·0.8·cosφ)`, plus a thin inner glow near `ρ = inner`.
- **Rings**: Optional photon ring adds two Gaussians at `1.05·b_crit` and `1.16·b_crit`; a faint Einstein ring sits at `r_E`. Total intensity `val = clamp(stars + disk + ring + ein, 0, 1.8)` is mapped via the colormap.

## 3. Controls & Presets

| Key | UI Label | Range / Step | Default | Meaning |
|---|---|---|---|---|
| `mass` | Mass (Rs) | 0.3–2.5 (0.05) | 1.0 | Scales screen `rs = 0.14·mass`, shadow, and deflection |
| `disk_intensity` | Disk Intensity | 0.0–2.0 (0.05) | 0.9 | Brightness multiplier for accretion disk |
| `disk_tilt` | Disk Tilt | 0.0–1.0 (0.02) | 0.55 | Flattens disk ellipse (`ty = max(0.08, 1 − 0.82·tilt)`) |
| `starfield_density` | Starfield Density | 0.0–1.0 (0.02) | 0.6 | Star occupancy probability and brightness |
| `camera_zoom` | Camera Zoom | 0.5–2.5 (0.05) | 1.0 | View magnification |
| `color_shift` | Doppler Shift | 0.0–1.0 (0.02) | 0.35 | Controls azimuthal brightness/color asymmetry |
| `photon_ring` | Photon Ring | toggle | `true` | Draws bright photon-ring Gaussians at `~1.05–1.16 b_crit` |
| `seed` | Seed | 1–999 (step 1) | 42 | Hash seed for procedural starfield |

Pointer: drag pans the camera; wheel zooms by `clamp(1 + clamp(delta, −60, 60)·0.002, 0.8, 1.25)`, clamped to `[0.5, 2.5]`.

**Presets**:
- `starfield_lens`: Defaults with `starfield_density = 0.7`, `disk_intensity = 0.35` — mostly starfield lensing with a subtle disk.
- `einstein_ring`: `mass = 1.6`, `disk_intensity = 0.0`, `starfield_density = 0.85`, `camera_zoom = 0.9`, photon ring on; highlights the Einstein ring and lensed stars.
- `accretion_disk`: `mass = 1.1`, `disk_intensity = 1.5`, `disk_tilt = 0.35`, `starfield_density = 0.35`, `color_shift = 0.45`; bright, near face-on disk.
- `binary_blackhole`: `mass = 0.85`, `disk_intensity = 0.9`, `disk_tilt = 0.6`, `starfield_density = 0.65`, `binary = true`; adds a secondary shadow and lens at `(0.62, 0.12)`.
- `extreme_shadow`: `mass = 2.2`, `disk_intensity = 0.7`, `disk_tilt = 0.25`, `starfield_density = 0.5`, `camera_zoom = 1.35`, `color_shift = 0.8`; large shadow and strong beaming contrast.

## 4. Metrics

- **Lensing Deflection** (primary): Reported as `(4·rs)` converted to degrees — a proxy for lensing strength that grows linearly with `mass`.
- **Shadow Radius**: Projected shadow size `b_crit · zoom · (rh/2)` in internal pixels.
- **Disk Flux**: Mean per-pixel disk brightness across the internal grid multiplied by 100; rises with `disk_intensity` and `disk_tilt` (less squashed area).
- **Photon Steps**: Displays `24` (25 when at least one unblocked pixel is rendered); nominal ray-step budget of the shader.

## 5. Guided Experiments

1. **Mass scaling**: Apply `starfield_lens` and sweep `mass` from `0.3` to `2.5`. Watch Shadow Radius and the stretching of background stars. How do the Einstein ring and shadow boundary scale with `mass`?
2. **Einstein ring**: Apply `einstein_ring` (`disk_intensity = 0`, `mass = 1.6`). Pan slightly with the pointer so the background alignment shifts — when does the circular Einstein ring break into arcs?
3. **Doppler beaming & disk tilt**: Apply `accretion_disk`, set `color_shift = 0.0` vs `1.0`, and vary `disk_tilt` between `0.0` and `1.0`. Which side of the disk brightens, and how does Disk Flux respond to tilt?

## 6. Model Limitations

- Uses an analytic thin-lens screen-space remapping (`α = 4·rs/d`, `r_E = 2√rs`) rather than integrating null geodesics in curved spacetime, despite the `Photon Steps` metric.
- Accretion disk and rings are painted in screen coordinates over the shadow test rather than truly lensed around the hole; no secondary images of the disk are ray-traced.
- Binary preset simply adds a second circular shadow and deflection term at a fixed offset with no orbital motion or two-body metric.
- `step()` is a no-op (static render), internal resolution is capped at 220×400 with nearest-neighbor upscaling, and `Lensing Deflection` reports `4·rs` in degrees rather than the impact-parameter-dependent `α`.
