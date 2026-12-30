# Fractal Explorer

**ID:** `fractal` · **Category:** Fractals · **Default colormap:** `copper` · **Equation:** `z_{n+1} = z_n^2 + c`

## 1. What You See on Screen

A full-viewport complex-plane map of one of eight fractal families, rendered on a static frame (the simulation has no time evolution; every parameter, drag, or wheel change re-evaluates the field). Interior points — orbits that never escape (or never converge, for Newton) within `Max Iterations` — map to the zero end of the colormap (black/dark copper). Escaping points are shaded with smooth escape-time bands that ripple through the copper gradient, controlled by `Palette Shift`. The field is computed at up to 360 pixels wide and nearest-neighbor upscaled to the display, so fine filaments show slight blockiness at full resolution.

## 2. Mathematical Mechanism

Each pixel `(px, py)` maps to a complex coordinate inside a window centered on `(Center Re, Center Im)`:

- `half_h = 1.5 / zoom`, `half_w = half_h * (width / height)`
- `c = center + ((px + 0.5) * dx, (py + 0.5) * dy)` with `Im` increasing upward.

The active family determines the iteration and its starting point:

| Fractal | Map | Initial state |
|---|---|---|
| Mandelbrot / Julia / Multibrot | `z -> z^2 + c` (or `z^p + c` when `Multibrot Power > 2`) | `z_0 = 0`, `c = pixel` (Mandelbrot) or `z_0 = pixel`, `c = julia_c` (Julia) |
| Burning Ship | `z -> (|Re z| + i|Im z|)^2 + c` | `z_0 = 0`, `c = pixel` |
| Tricorn | `z -> conj(z)^2 + c` | `z_0 = 0`, `c = pixel` |
| Celtic | `z -> |Re(z^2)| + i Im(z^2) + c` | `z_0 = 0`, `c = pixel` |
| Phoenix | `z_{n+1} = z_n^2 + c + p * z_{n-1}`, `p = julia_c` | `z_0 = 0`, `z_{-1} = 0`, `c = pixel` |
| Newton | `z -> z - (z^3 - 1) / (3 z^2)` | `z_0 = pixel`; converges when step^2 < 1e-14 |

**Escape test.** Non-Newton families stop when `|z|^2 > 4` (escape radius 2) or `i = Max Iterations`. Points that hit the cap are interior (`value = 0`).

**Smooth coloring.** For escaped points the continuous iteration count is
`mu = max(0, i + 1 - ln(ln|z| / base) / base)`, where `base = ln(2)` (or `ln(p)` for Multibrot with `p > 2`).
The normalized field value is `0.5 + 0.5 * (0.65 sin(phase) + 0.35 sin(phase/2 + 0.02 mu))` with `phase = 0.12 mu + 2 pi * palette_shift`. Newton colors instead by convergence basin (`0.18`, `0.48`, `0.78` for the three cube roots of unity, selected by `atan2(Im z, Re z)`) plus a `0.10 * cos(it/4)` ring, shifted by `Palette Shift`.

**Viewport interaction.** Left-drag pans by the pixel delta scaled by the current view span; the mouse wheel multiplies zoom by `1.18` (or `0.85` when `buttons != 0`, i.e. a modifier button held).

## 3. Controls and Presets

| Control key | Label | Type / range | Step | Default | Meaning |
|---|---|---|---|---|---|
| `fractal` | Fractal | select: `mandelbrot`, `julia`, `burning_ship`, `newton`, `tricorn`, `celtic`, `phoenix`, `multibrot` | — | `mandelbrot` | Active fractal family |
| `max_iter` | Max Iterations | 16 – 512 | 8 | 160 | Iteration cap; also boundary between interior and exterior |
| `zoom` | Zoom | 0.2 – 200 | 0.1 | 1.0 | Magnification (view half-height is `1.5 / zoom`) |
| `center_x` | Center Re | -2.5 – 1.5 | 0.001 | -0.5 | Real part of viewport center |
| `center_y` | Center Im | -1.5 – 1.5 | 0.001 | 0.0 | Imaginary part of viewport center |
| `julia_cx` | Julia c Re | -2.0 – 2.0 | 0.005 | -0.7269 | Real part of `c` for Julia, and `p` for Phoenix |
| `julia_cy` | Julia c Im | -2.0 – 2.0 | 0.005 | 0.1889 | Imaginary part of `c` for Julia, and `p` for Phoenix |
| `exponent` | Multibrot Power | 2 – 6 (rounded to integer) | 1 | 2 | Power `p` in `z^p + c` for Multibrot |
| `palette_shift` | Palette Shift | 0.0 – 1.0 | 0.01 | 0.0 | Phase offset of the escape-time color ramp |

**Presets** (each starts from the reset state, then overrides the listed fields):

| Preset id | Name | Settings |
|---|---|---|
| `mandelbrot_seashore` | Mandelbrot Seashore | Default reset state: Mandelbrot, `max_iter` 160, zoom 1.0, center (-0.5, 0.0) |
| `seahorse_valley` | Seahorse Valley | Mandelbrot, `max_iter` 280, zoom 25.0, center (-0.745, 0.11) |
| `julia_spiral` | Julia Spiral | Julia, `max_iter` 200, zoom 1.2, `julia_c` = -0.7269 + 0.1889i |
| `burning_ship` | Burning Ship | Burning Ship, `max_iter` 180, zoom 1.2, center (-0.5, -0.5) |
| `newton` | Newton | Newton, `max_iter` 64, zoom 1.1, center (0.0, 0.0) |
| `tricorn` | Tricorn | Tricorn, `max_iter` 200, zoom 1.2, center (0.0, 0.0), `palette_shift` 0.15 |
| `multibrot_cubic` | Multibrot Cubic | Multibrot, `exponent` 3, `max_iter` 180, zoom 1.2, center (0.0, 0.0), `palette_shift` 0.5 |

(Celtic and Phoenix are selectable via the `fractal` control and also have internal preset handlers, but are not listed in the preset menu.)

## 4. Metrics

- **Fractal** — display label of the active family.
- **Max Iter** — current iteration cap (`max_iter`).
- **Zoom** — current magnification formatted as `N.NNx`.
- **Center** — `(Center Re, Center Im)` to four decimal places.
- **Interior** — percentage of pixels that reached `max_iter` without escaping/converging. At high zoom on the Mandelbrot boundary, expect this to grow unless you raise `Max Iterations`.
- **Mean Escape** (primary metric) — average iteration count over *exterior* pixels only (escaped points, or converged basins for Newton); interior pixels are excluded. A low value means most of the view escapes quickly; a value near `Max Iter` signals a view dominated by boundary detail.

## 5. Guided Experiments

1. **Seahorse Valley resolution sweep.** Load `seahorse_valley` (zoom 25x, `max_iter` 280). Read the `Interior` percentage, then lower `Max Iterations` to 64 and watch the dark interior region swallow detail and `Mean Escape` drop. *Question:* which points were falsely classified as interior at 64 iterations, and how does the boundary sharpen as you raise the cap toward 512?
2. **Julia parameter exploration.** Load `julia_spiral` (`julia_c` = -0.7269 + 0.1889i) and step `julia_cy` or `julia_cx` in small increments. Note how the connected spiral can break into disconnected dust (Dendrite/Douady-rabbit-like regimes) and how `Palette Shift` only rotates colors without changing `Interior` or `Mean Escape`. *Question:* why do those two metrics stay identical while the picture changes color?
3. **Burning Ship vs. Multibrot.** Compare `burning_ship` (center (-0.5, -0.5)) with `multibrot_cubic` (`exponent` 3). Then switch Multibrot's `exponent` through 2, 4, 5, 6 and zoom into the center. *Question:* how does the symmetry order of the central lobes track the power `p`, and why does the escape-time smoothing use `ln(p)` as its base?

## 6. Model Limitations

- Complex plane coordinates are `f64`, but zoom is capped at 200x and the view center is clamped to `[-2.5, 1.5] x [-1.5, 1.5]`; deep-zoom precision limits are never reached, yet arbitrary deep zoom is also not supported.
- The field is sampled at a fixed internal width of at most 360 pixels and upscaled with nearest-neighbor, so sub-pixel filaments alias and the displayed image is not resolution-independent.
- `step(dt)` is a no-op: the explorer is purely static, with no animation, orbit tracing, or continuous zoom interpolation.
- Newton mode always solves `z^3 - 1 = 0` (fixed roots at `1, e^{±2πi/3}`) and has no parameter for other polynomials.
- Phoenix reuses the Julia `c` fields as its second-order parameter `p`, so switching between Julia and Phoenix carries over whichever `julia_cx/julia_cy` values are active.
- The interior test (`iters >= max_iter`) is an iteration cap, not a proof of boundedness; low `Max Iterations` misclassifies slow-escaping boundary points as interior.
