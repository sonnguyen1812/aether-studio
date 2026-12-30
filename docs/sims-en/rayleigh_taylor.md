# Rayleigh–Taylor Instability (`rayleigh_taylor`)

**Category:** Fluid · **Grid:** 96×64 (periodic in x) · **Default colormap:** `coolwarm`

## 1. What You See on Screen

A heavy fluid (density 1, red in `coolwarm`) rests above a light fluid (density 0, blue) in gravity. A small cosine ripple on the interface grows into downward fingers of heavy fluid and rising bubbles of light fluid, rolling up into mushroom-like vortices and mixing the two fluids. The field is upscaled from the 96×64 grid to the canvas with nearest-neighbour sampling.

Three view modes (`view_mode`):
- **Density** (default): shows `rho` on a fixed `[0, 1]` range.
- **Vorticity**: shows `vort * 0.1 + 0.5` on `[0, 1]`, highlighting the vortex pairs beside fingers and bubbles.
- **Speed**: in the current code this **falls through to the default branch** and renders `rho` like Density (no velocity field exists).

Left-pressing on the canvas flips density (`rho → 1 - rho`) and adds `+3.0` to vorticity over a 5×5 cell block at the cursor, seeding a local perturbation.

## 2. Physical and Mathematical Mechanism

The equation in `META`:

\[
\frac{\partial \omega}{\partial t} + \mathbf{u}\cdot\nabla\omega = \nu \nabla^2\omega - g A \frac{\partial \rho}{\partial x},\qquad
\frac{\partial \rho}{\partial t} + \mathbf{u}\cdot\nabla\rho = \kappa \nabla^2\rho,\qquad
\nabla^2 \psi = -\omega
\]

The code actually implements only the **linearized diffusion + buoyancy** part on the 96×64 grid:

- `reset()`: `iface(y, x) = 0.35 + perturbation * 0.5 * cos(2π · x / 96)`, with \(y_f = y / 63\), \(x_f = x / 96\). Cells with \(y_f < \text{iface}\) get \(\rho = 1.0\) (heavy fluid on top), the rest \(\rho = 0.0\); `vort = 0`, `psi = 0`, `steps = 0`. An RNG is seeded from `seed` but never used.
- `step()`: `h = min(dt * time_scale * 2.0, 0.2)`; `g = gravity * atwood`; `nu = viscosity`; `kap = diffusion`.
- For interior rows \(y \in [1, 62]\) (rows 0 and 63 are untouched), periodic in \(x\):
  - `d1 = rho(x+1, y) - rho(x-1, y)` (central difference in \(x\)).
  - `lv`, `lr`: 5-point Laplacian of vorticity and density.
  - `vort_new = clamp(vort + h * (nu * lv - g * d1), -80, 80)`
  - `rho_new  = clamp(rho  + h * kap * lr, 0, 1)`
- Then `vort_new = 0` is imposed at columns \(x = 0\) and \(x = 95\) for every row, buffers are swapped, and `steps` increments.
- No Poisson solve for `psi` and no advection term \(\mathbf{u}\cdot\nabla\) are computed; `psi` stays zero forever.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `atwood` | Atwood Number | 0.1 – 0.95 (0.05) | 0.6 | Atwood number \(A\); multiplies `gravity` in the buoyancy term \(gA\). |
| `gravity` | Gravity | 0.1 – 3.0 (0.1) | 1.0 | Gravity strength \(g\). |
| `viscosity` | Viscosity | 0.005 – 0.2 (0.005) | 0.02 | Kinematic viscosity \(\nu\) for vorticity diffusion. |
| `diffusion` | Diffusion | 0.001 – 0.05 (0.001) | 0.005 | Mass diffusivity \(\kappa\) for `rho`. |
| `perturbation` | Perturbation | 0.0 – 0.3 (0.01) | 0.05 | Initial cosine ripple amplitude; changing it calls `reset()`. |
| `time_scale` | Time Scale | 0.1 – 3.0 (0.1) | 1.0 | Simulation speed multiplier. |
| `view_mode` | View Mode | `density` / `vorticity` / `speed` | `density` | Displayed field; `speed` currently draws `rho`. |
| `seed` | Seed | 1 – 9999 (1) | 1337 | Seeds the RNG and calls `reset()`; the RNG is not used to build the field. |

| Preset ID | Name |
|---|---|
| `single_mode` | Single-Mode Mushroom |
| `multi_mode` | Multi-Mode Fingers |
| `bubble_spike` | Bubble & Spike |
| `weak_gravity` | Weak Gravity |
| `turbulent` | Turbulent Mixing |

Important: `apply_preset()` only stores the preset name and calls `reset()`; it **does not change any parameters**, so all five presets currently run with the same defaults.

## 4. Metrics

- **Mixing Fraction**: fraction of grid cells with \(0.2 < \rho < 0.8\) out of \(96 \times 64 = 6144\) cells — also the `primary_metric`. It starts at 0 (sharp interface), rises as diffusion and vortices blend the fluids, and saturates at an equilibrium set by `diffusion` and `viscosity`.
- **Steps**: number of `step()` calls since the last reset.

## 5. Guided Experiments

1. **Single finger and mushroom roll-up.** Run `single_mode` with `view_mode = density` and watch `Mixing Fraction` climb from 0: the single-wavelength cosine grows into a central downward heavy finger and rising bubbles at the sides. Raise `atwood` to 0.9 and reset — the growth of `Mixing Fraction` speeds up noticeably.
2. **Viscosity vs. diffusion.** Run at `viscosity = 0.005`, then 0.2: low viscosity gives sharp vortices, high viscosity smooths vorticity (switch to `view_mode = vorticity`). Raise `diffusion` to 0.05: the interface blurs even without roll-up and `Mixing Fraction` rises steadily.
3. **Mouse seeding.** Set `perturbation = 0.0` (flat interface), run a few steps (almost static), then left-click at a few canvas points to inject 5×5 perturbations. Fingers grow exactly where you clicked; watch `Mixing Fraction` jump.

## 6. Model Limitations

- The reduced model keeps only diffusion and linearized buoyancy; the advection terms \(\mathbf{u}\cdot\nabla\omega\), \(\mathbf{u}\cdot\nabla\rho\) and the Poisson solve \(\nabla^2\psi = -\omega\) are absent, so `psi` is always zero and there is no actual flow.
- Fixed coarse 96×64 grid with low-order finite differences; top/bottom rows are never updated and columns \(x = 0, 95\) force `vort = 0`, breaking \(x\)-periodicity at the edges.
- All five presets have identical parameters because `apply_preset()` loads none; `seed` has no effect on the initial field; `view_mode = speed` displays `rho` because no velocity field is stored.
- Hard clamps `vort ∈ [-80, 80]` and `rho ∈ [0, 1]` bound vortex strength; explicit stepping with `h ≤ 0.2` adds numerical diffusion at high `viscosity` or `time_scale`.
