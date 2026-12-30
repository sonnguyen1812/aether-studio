# Darcy Flow in Porous Media

**Category:** Fluid · **Default colormap:** copper

## What You See on Screen
A 2D `64 × 64` porous-medium domain rendered with the `copper` colormap in one of four view modes: **Pressure**, **Permeability**, **Dye + Velocity** (default), or **Speed**. Flow is driven from left to right: the left boundary is held at pressure `p_in = flow_rate` and the right boundary at `p = 0`, with impermeable top and bottom walls. Passive dye injected along the left edge is carried through high-permeability channels, around low-permeability obstacles, and across layered strata. Brighter streaks in `Dye + Velocity` trace fast streamlines.

Left-click paints dye into the medium; right-click toggles a small circular patch between low-permeability barrier (`0.01`) and normal permeability (`1.0`).

## Physical and Mathematical Mechanism
The simulator solves the steady 2D **Darcy** elliptic pressure equation with heterogeneous permeability `K(x, y)` and Darcy velocity:

```
∇·(K ∇p) = 0,   v = −(K/μ) ∇p
```

- Boundary conditions: `p = flow_rate` on the left column (`x = 0`), `p = 0` on the right column (`x = N−1`), zero normal flux at top/bottom (`y = 0, N−1`).
- `solve()` runs 24 sweeps of weighted Gauss–Seidel/Jacobi relaxation (`p ← p + 1.6·(p* − p)`) using harmonic-mean face transmissibilities `f = 2 K_c K_n / (K_c + K_n)` so normal flux is continuous across sharp permeability contrasts.
- `compute_velocity()` evaluates central-difference pressure gradients with `K_eff = perm · 0.5·N / μ` (using `viscosity` clamped `≥ 0.05`).
- **Dye transport** is semi-Lagrangian bilinear advection `dye(x, y) ← dye(x − vx·d, y − vy·d)` with step `d = clamp(dt_frame·60, 0.1, 2.0)·dt·time_scale·4`. Left-column injection adds `dye_rate · d · 8` per step; dye is clamped to `[0, 4]`.

### Permeability Layouts
- `layered`: horizontal strata every 8 rows cycling `[0.25, 1.2, 0.5, 2.2]`.
- `channel`: fast central channel (`3.0` for `|y − 32| < 5`) in a low-permeability background (`0.25`) with sparse diagonal blockers (`0.05` where `(x + y) mod 19 = 0`).
- `obstacle`: background `1.0` with four impermeable discs (`0.01`) at `(20,20) r=8`, `(40,42) r=10`, `(28,48) r=6`, `(46,18) r=7`.
- `random_field`: 8×8 block permeability `0.15 + 2.0·h²` hashed from `seed`.
- `injection`: high-permeability circular core (`2.5`, radius 10 at center) inside `0.6` background.

## Controls
| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `permeability` | Permeability | 0.1 – 5.0, step 0.05 | 1.0 | Scales all base `K` values live |
| `viscosity` | Viscosity (`μ`) | 0.2 – 5.0, step 0.05 | 1.0 | Divides velocity `v = −(K/μ)∇p` |
| `flow_rate` | Flow Rate | 0.1 – 3.0, step 0.05 | 1.0 | Left-boundary pressure `p_in` |
| `dye_rate` | Dye Rate | 0.0 – 2.0, step 0.05 | 0.6 | Left-edge dye injection strength |
| `dt` | Time Step | 0.005 – 0.08, step 0.005 | 0.02 | Advection step scale |
| `time_scale` | Time Scale | 0.1 – 4.0, step 0.1 | 1.0 | Global speed multiplier |
| `view_mode` | View Mode | `pressure`, `permeability`, `dye`, `velocity` | `dye` | Selects rendered scalar field |
| `seed` | Seed | 1 – 9999, step 1 | 1337 | Hashes 8×8 blocks in `random_field` layout |

### Presets
- **`layered` — Layered**: alternating high/low permeability horizontal bands.
- **`channel` — Channel**: narrow high-conductivity central conduit with scattered low-perm obstacles.
- **`obstacle` — Obstacle**: uniform medium with four circular low-permeability inclusions.
- **`random_field` — Random Field**: blocky heterogeneous permeability seeded from `seed`.
- **`injection` — Injection**: high-permeability central circular zone.

## Metrics and How to Read Them
- **Flow Rate (primary):** `Σ_y vx(y, N/2)` across the middle column; proportional to total Darcy flux through the domain.
- **Pressure Drop:** mean `p(y, 1) − p(y, N−2)` across the near-boundary columns; tracks effective macroscopic resistance.
- **Mean Speed:** spatial average `⟨|v|⟩` over all cells; rises with permeability and flow rate, falls with viscosity.
- **Dye Mass:** sum of all dye values in the grid; grows linearly with `dye_rate` and drops if dye leaves through the right boundary.
- **Steps:** number of solve–velocity–advect iterations.

## Guided Experiments
1. **Permeability vs. flux.** Load `channel` in `Dye + Velocity` view. Increase `permeability` from `1.0` to `3.0` and then `0.3`. *Question: does `Flow Rate` scale linearly with `K`, and does the streamline pattern in `Dye + Velocity` change?*
2. **Obstacle flow and barriers.** Load `obstacle` and watch dye split around the four discs. Right-click-drag across the channel to draw a barrier blocking flow, then compare `Pressure Drop` before and after. *Question: why does blocking a high-flow region raise `Pressure Drop` more than blocking a stagnant corner?*
3. **Viscosity vs. flow rate.** Start from `layered`, raise `viscosity` to `4.0` while keeping `flow_rate = 1.0`. Switch to `Speed` view. *Question: why does `Pressure Drop` stay fixed while `Mean Speed` and `Flow Rate` drop proportionally?*

## Model Limitations
- Pressure is relaxed for only 24 fixed iterations per frame (approximate steady state, not an exact direct solver); sharp contrasts can lag transiently.
- Semi-Lagrangian bilinear advection is unconditionally stable but numerically diffusive and does not enforce strict mass conservation at boundaries or grid discontinuities.
- Strictly 2D, single-phase, incompressible Darcy flow with no gravity, dispersion tensor, or pore-scale geometry.
- Preset switches rebuild only the permeability layout and reset fields; current parameter slider values are preserved.
