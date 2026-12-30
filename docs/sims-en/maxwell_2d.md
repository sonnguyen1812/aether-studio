# 2D Maxwell FDTD (TMz)

**Category:** Electromagnetism · **Preset metric:** Field Energy · **Default colormap:** coolwarm

## What You See on Screen

A `128 × 96` electromagnetic grid rendered with the `coolwarm` colormap over the fixed range `[-1.5, 1.5]`. A line source at `x = source_x · 128, y = 48` launches waves to the right that diffract, interfere, or resonate around dielectric barriers:

- **View modes** (`view_mode`): `ez` (electric field `Ez`), `hy` (magnetic field `Hy`), and `energy` (`Ez²`, approximate energy density).
- **Soft absorbing border:** the 4 outer cells (`x < 4`, `y < 4`, `x > 123`, `y > 91`) are multiplied by `0.985` per substep to damp outgoing waves.
- **Built-in obstacles** (`ε = 20.0`) occupy two columns at `bx = 70, 71` (`0.55 · 128`) depending on preset; `lens` and `scattering` place no preset barrier.
- **Mouse interaction:** left-click (or drag) sets `Ez = 2.0` in a `3 × 3` cell patch; right-click (`buttons & 2`) paints a `3 × 3` patch with dielectric constant `epsilon_obs`.

## Physical and Mathematical Mechanism

The TMz Maxwell equations from `META`:

```
∂Hx/∂t = −∂Ez/∂y,   ∂Hy/∂t = ∂Ez/∂x,
∂Ez/∂t = (1/ε)(∂Hy/∂x − ∂Hx/∂y − σEz − Jz)
```

Each frame computes `h = min(dt · time_scale · 8.0, 0.4)` and runs `4` substeps with `c = 0.5`: `Hx` and `Hy` are updated with first-order finite differences, then `Ez` is updated using `curl = (Hy[i] − Hy[i−1]) − (Hx[i] − Hx[i−128])`, divided by `max(ε, 0.2)`, damped by `0.985` in the 4-cell border, and clamped to `[-20, 20]`.

**Source:** at `t = steps`, the source cell is overwritten with `Ez[src_x, src_y] = src`. Mode `cw` emits `sin(0.25 · f · t)`; mode `pulse` emits `exp(−((t − 20)/8)²) · sin(0.25 · f · t)`.

**Preset barriers at `x = 0.55W`:** `double_slit` fills all rows except two 5-cell slits around `y = 48 ± 8`; `waveguide` blocks `y < 20` and `y > 75`; `cavity` blocks the same edge bands but leaves a central aperture `|y − 48| ≤ 6`; `lens` and `scattering` leave the grid clear. `reset()` fills `ε` with `epsilon_bg` and overwrites barrier cells with `20.0`; `epsilon_obs` is only applied by right-click painting.

## Controls and Presets

| Control | Meaning | Range / options | Default |
|---|---|---|---|
| `frequency` | Source frequency `f` (phase factor `0.25`) | 2.0–40.0 (0.5) | 12.0 |
| `epsilon_bg` | Background relative permittivity `εr` | 1.0–4.0 (0.05) | 1.0 |
| `epsilon_obs` | Permittivity of right-click painted cells | 1.0–12.0 (0.5) | 4.0 |
| `source_x` | Source x position as fraction of grid width | 0.1–0.9 (0.01) | 0.2 |
| `time_scale` | Time-step speed multiplier | 0.1–3.0 (0.1) | 1.0 |
| `source_mode` | Continuous wave or Gaussian pulse | `cw`, `pulse` | `cw` |
| `view_mode` | Displayed field | `ez`, `hy`, `energy` | `ez` |
| `seed` | Seed value (stored only; not used in stepping) | 1–9999 (1) | 1337 |

**Presets:** `double_slit` (Double Slit Interference), `lens` (Dielectric Lens), `waveguide` (Waveguide), `scattering` (Scattering), `cavity` (Resonant Cavity). Applying a preset calls `reset()`, which clears fields and rebuilds `eps` but does not alter parameter values.

## Metrics and How to Read

- **Field Energy** (primary): mean `Ez²` over the `128 × 96` grid; rises while the source pumps energy and decays as waves leave through the border.
- **Max |Ez|**: largest `|Ez|` on the grid (bounded by the `20` clamp).
- **Steps**: simulation steps elapsed since the last reset.

## Guided Experiments

1. **Double-slit interference** — Run `double_slit` in `ez` view, then sweep `frequency` from `6` to `24`. *Observe:* increasing frequency shrinks the wavelength and packs the interference fringes more tightly behind the barrier. *Question:* How does the slit spacing relative to wavelength control the fringe angle?
2. **Gaussian pulse and absorption** — Switch `source_mode` to `pulse`, run at `time_scale = 1.0`, and watch in `energy` view. *Observe:* the wave packet travels across the grid and is partially damped at the 4-cell border. *Question:* Why does a soft damping layer still leave a small reflected tail?
3. **Painting a scatterer** — Pick `scattering`, right-drag to paint a patch with `epsilon_obs`, then left-click to inject a local `Ez = 2.0` impulse. *Question:* How does a higher permittivity slow the wave and shorten its wavelength inside the obstacle?

## Model Limitations

- First-order FDTD with fixed `c = 0.5`, `4` substeps, and `h` capped at `0.4`; there is no adaptive CFL check. The border is a simple `0.985` damping sponge (not a PML), so boundary reflections and numerical noise remain.
- Presets `lens` and `scattering` do not place a preset dielectric object; they simply leave the `x = 0.55W` barrier empty. Custom obstacles require right-click painting with `epsilon_obs`.
- Changing `epsilon_bg` after startup does not update the live grid until `reset()` is called; `seed` has no effect on the deterministic solver.
