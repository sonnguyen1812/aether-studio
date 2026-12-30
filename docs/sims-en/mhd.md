# Magnetohydrodynamics (`mhd`)

**Category:** Plasma · **Equation:** `ω_t + {ψ,ω} = {A,j} + ν∇²ω,  A_t + {ψ,A} = η∇²A`

## 1. What You See on Screen

A 64×64 periodic 2D field rendered across the canvas with bilinear interpolation and min–max normalization to the selected colormap (default `copper`). One of three scalar fields fills the viewport:

- **Current j** (default): out-of-plane current density `j = ∇⁻²A`, revealing current sheets, filaments, and vortex cores.
- **Vorticity ω**: fluid vorticity `ω = ∇²ψ`, showing swirling eddies and shear layers.
- **|B| Field**: magnetic field magnitude `√(Bx² + By²)`, showing flux concentration and magnetic islands.

No vector arrows are drawn; structure is read from bright/dark contrast and evolving filament shapes.

## 2. Physical & Mathematical Mechanism

The model is 2D incompressible magnetohydrodynamics on `[0, 2π)²` in vorticity–flux form `(ω, A)`, where `A` is the out-of-plane magnetic vector potential and `ψ` is the streamfunction. Both Poisson equations are solved in Fourier space with `fft2d` by dividing by `k²` (zero mode set to 0):

- `∇²ψ = ω`, giving incompressible velocity `v = (∂yψ, −∂xψ)` so `∇·v = 0`.
- `∇²j = A`, giving current `j`.
- `B = (∂yA, −∂xA)` scaled by `alfven_speed`; this curl form makes `∇·B ≈ 0` discretely.

The evolution follows the META equation with Poisson brackets `{f,g} = ∂x f ∂y g − ∂y f ∂x g`:

- `−{ψ,ω}`: vorticity advection by the incompressible flow.
- `{A,j}·alfven`: Lorentz force stretching and generating vorticity/current sheets.
- `ν∇²ω`: viscous diffusion of vorticity.
- `−{ψ,A}`: advection/diffusion of magnetic flux by the flow.
- `η∇²A`: resistive diffusion of magnetic field.

Spatial derivatives use 2nd-order periodic central differences (`DX = 2π/64`); Laplacians use a 5-point stencil. Time integration is explicit Heun RK2 with `n = ceil(total / hmax)` substeps clamped to `1..8`, where `hmax = min(dt, cfl_dt)` and `cfl_dt = min(0.2·DX/(vmax + alfven + 1), 0.1·DX²/(ν + η))`.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `resistivity` | Resistivity η | `0.0002..0.05` (0.0002) | `0.002` | Magnetic diffusion coefficient `η` |
| `viscosity` | Viscosity ν | `0.0002..0.05` (0.0002) | `0.002` | Kinematic viscosity `ν` |
| `alfven_speed` | Alfven Speed | `0.1..3.0` (0.1) | `1.0` | Scales `B` (`bx, by`) and the Lorentz bracket `{A,j}` |
| `dt` | Time Step | `0.001..0.02` (0.001) | `0.01` | Base step size before CFL clamping |
| `time_scale` | Time Scale | `0.1..4.0` (0.1) | `1.0` | Multiplier on per-frame elapsed time |
| `view_mode` | View | `current` / `vorticity` / `bmag` | `current` | Scalar field shown (`j`, `ω`, or `|B|`) |
| `seed` | Seed | `1..9999` (1) | `42` | Sets preset phase `ph = (seed % 360)°` and re-applies preset |

**Pointer:** click or drag adds a Gaussian blob of radius `0.35` (in `[0, 2π)` coordinates) to both fields: `ω += s·4g`, `A += s·1.5g`, where `g = exp(−d²/(2·0.35²))` and `s = −1` for right button (`buttons == 2`), `+1` otherwise.

**Presets** (initial `ω` and `A` on `fx = x·DX`, `fy = y·DX`, `ph` from seed):

| ID | Name | Initial condition |
|---|---|---|
| `orszag_tang` | Orszag-Tang Vortex | `ω = cos fx + cos fy`, `A = cos fy + 0.5 cos(2fx)` |
| `current_sheet` | Current Sheet | `u = (fy−π)/0.4`; `ω = 0.08 sin(fx+ph) cos(fy−π)`, `A = 0.4 ln cosh u + 0.04 cos(fx+ph) cos(fy−π)` |
| `kelvin_helmholtz` | Kelvin-Helmholtz | `dy = fy−π`, `sech² = sech²(dy/0.35)`; `ω = −(0.5/0.35) sech² + 0.05 sin(2fx+ph) cos dy`, `A = 0.1 cos fy + 0.03 sin(2fx+ph) cos dy` |
| `magnetosonic` | Magnetosonic Pulse | `g = exp(−((fx−π)/0.45)²)`; `ω = 0.4 g sin(fy+0.3ph)`, `A = 0.3 g cos(fy+ph) + 0.08 sin fy` |
| `taylor_green` | Taylor-Green MHD | `p = 0.2 sin ph`; `ω = 2 sin(fx+p) sin(fy+p)`, `A = 0.25 (cos(fx+p) + cos(fy+p))` |

## 4. Metrics

- **Magnetic Energy:** `0.5 ⟨Bx² + By²⟩` averaged over all 4096 cells; falls under resistivity `η` and can grow via dynamo/stretching.
- **Kinetic Energy:** `0.5 ⟨vx² + vy²⟩` with `vx = ∂yψ`, `vy = −∂xψ`; damps via viscosity `ν`.
- **Max Current:** peak `|j|` across the grid; sharp peaks mark current sheets where dissipation concentrates.
- **div B residual:** RMS of `∂xBx + ∂yBy`; stays near machine precision because `B` is derived from `A` by central differences.
- **Steps:** cumulative RK2 substeps; primary metric is Magnetic Energy.

## 5. Guided Experiments

1. **Resistive decay versus vorticity (`current_sheet`):** Load `current_sheet` and switch `view_mode` between `bmag` and `current`. Run with `resistivity = 0.002` then `0.04`. Observe the thin Harris current sheet `sech²` profile in `|B|` broaden and magnetic energy fall faster at high `η`, while `vorticity` remains nearly unaffected unless `viscosity` is also raised. Question: how do `η` and `ν` independently control magnetic versus kinetic dissipation?
2. **Kelvin–Helmholtz roll-up (`kelvin_helmholtz`):** Load `kelvin_helmholtz` with default `ν = η = 0.002`, `alfven_speed = 1.0`. Watch the shear layer at `y = π` roll into vortices in `vorticity` view; then lower `alfven_speed` to `0.2` and compare the roll-up speed and magnetic suppression. Question: why does a stronger magnetic field (`alfven_speed`) stabilize or slow the shear instability?
3. **Current-sheet formation (`orszag_tang`):** Load `orszag_tang`, view `current` or `bmag`, and watch vortex interactions stretch magnetic flux into thin current sheets; monitor `Max Current` rising while `div B residual` stays tiny. Lower `resistivity` to `0.0005` to sharpen sheets (and note CFL clamping of step size). Question: where does the peak current form relative to the vortex cores?

## 6. Model Limitations

The model is strictly 2D, periodic, and incompressible: it omits density, pressure, compressible magnetosonic waves, gravity, and an explicit forcing or viscosity tensor. `alfven_speed` scales `B` and the Lorentz bracket externally rather than deriving from density. The 64×64 grid and explicit RK2 with at most 8 substeps per frame limit resolution and effective Reynolds numbers, so very low `η`/`ν` runs can be under-resolved or hit the substep cap, and `seed` only rotates the preset phase (and is ignored by `orszag_tang`).
