# Rayleigh–Bénard Convection

**Simulation ID:** `rayleigh_benard` · **Category:** Fluid · **Default Colormap:** `inferno`

## 1. What You See on Screen

A 64 × 40 Boussinesq convection box heated from below (`T = 1`, bottom) and cooled from above (`T = 0`, top), periodic horizontally. In the default **Temperature** view, near-horizontal color bands (pure conduction) give way to rising warm plumes, sinking cold fingers, and counter-rotating convection rolls as the Rayleigh number increases. **Vorticity** and **Speed** views reveal the circulating vortex cores and jet sheets between rolls.

## 2. Physical and Mathematical Mechanism

The solver integrates 2D Boussinesq thermal convection in vorticity–streamfunction form:

$$\frac{\partial \omega}{\partial t} + \mathbf{u}\cdot\nabla\omega = \nu\nabla^2\omega + \frac{\partial T}{\partial x}, \qquad \frac{\partial T}{\partial t} + \mathbf{u}\cdot\nabla T = \kappa\nabla^2 T, \qquad u = \frac{\partial\psi}{\partial y}, \; v = -\frac{\partial\psi}{\partial x}, \; \nabla^2\psi = -\omega$$

- **Domain and boundaries:** grid spacing `DX = 1/40 = 0.025` (box width `1.6`, height `1.0`), periodic in `x`, free-slip plates at top/bottom (`ψ = 0`, `ω = 0`, fixed `T = 1` at `y = 0`, `T = 0` at `y = GY − 1`).
- **Nondimensional scaling in code:** `Ra_eff = max(rayleigh · buoyancy, 100)`, `Pr = max(prandtl, 0.05)`, `ν = √(Pr / Ra_eff) · max(10 · viscosity, 0.1)`, `κ = 1/√(Pr · Ra_eff) · max(10 · diffusion, 0.1)`. Thus `Ra` enters through the inverse product `1/(νκ)` while `Pr` sets the `ν/κ` ratio.
- **Numerical method:** streamfunction solved each substep by 10 SOR sweeps (`ω_SOR = 1.7`); centered velocity differences; first-order upwind advection for `ω` and `T`; explicit Euler with substeps `h_max = min(0.18·DX²/max(ν, 1e-4), 0.02)` capped at 64. Fields are clamped to `ω ∈ [−200, 200]`, `T ∈ [−0.2, 1.2]`.
- **Initialization:** linear conductive profile `1 − y/H` plus a cosine-in-`x`, sine-in-`y` perturbation (`k = 1` for `rolls`, else `k = 2`) and tiny ±0.005 noise.
- **Pointer interaction:** click/drag paints a 4 × 4 patch. Left click sets `T = 1.0` and adds alternating `±3.0` vorticity; right click sets `T = 0.0` (cold patch).

## 3. Controls and Presets

| Key | Label | Meaning | Range (Step) | Default |
|---|---|---|---|---|
| `rayleigh` | Rayleigh Number | Driving parameter `Ra` (scales `ν` and `κ` inversely) | 500–50,000 (500) | 8000 |
| `prandtl` | Prandtl Number | Momentum-to-thermal diffusivity ratio `Pr` | 0.1–20.0 (0.1) | 1.0 |
| `buoyancy` | Buoyancy | Multiplier on `Ra` (`Ra_eff = rayleigh · buoyancy`) | 0.1–5.0 (0.1) | 1.0 |
| `viscosity` | Viscosity | Scales `ν` via `max(10 · viscosity, 0.1)` | 0.01–0.50 (0.01) | 0.10 |
| `diffusion` | Thermal Diffusion | Scales `κ` via `max(10 · diffusion, 0.1)` | 0.01–0.50 (0.01) | 0.10 |
| `time_scale` | Time Scale | Global simulation speed multiplier | 0.1–3.0 (0.1) | 1.0 |
| `view_mode` | View Mode | `temp`, `vorticity` (`0.25ω + 0.5`), or `speed` (`|u|`) | select | `temp` |
| `seed` | Seed | RNG seed for reset noise (changing resets) | 1–9999 (1) | 1337 |

**Presets:**
- `conduction` (**Conduction**): `rayleigh = 1000`, `buoyancy = 0.5` (`Ra_eff = 500`), `viscosity = 0.1`, `diffusion = 0.1`; stable stratified conduction.
- `onset` (**Onset of Convection**): `rayleigh = 1800`, `buoyancy = 1.0`, `viscosity = 0.1`, `diffusion = 0.1`; marginal onset near critical `Ra`.
- `rolls` (**Convection Rolls**): `rayleigh = 8000`, `buoyancy = 1.0`, `viscosity = 0.1`, `diffusion = 0.1`; single-wavelength (`k = 1`) organized rolls.
- `plumes` (**Thermal Plumes**): `rayleigh = 15000`, `buoyancy = 1.0`, `viscosity = 0.08`, `diffusion = 0.1`; energetic rising plumes.
- `turbulent` (**Turbulent Convection**): `rayleigh = 40000`, `buoyancy = 1.0`, `viscosity = 0.05`, `diffusion = 0.08`, stronger initial amplitude (`0.15`); irregular time-dependent convection.

## 4. Metrics

- **Nusselt Number:** mean bottom heat flux `mean_x[(T(x,0) − T(x,1)) / DX]` divided by conductive flux, clamped `[0, 50]` (primary metric). Stays near `1.0` in pure conduction and exceeds `1.0` once convection steepens the bottom thermal layer.
- **Max Speed:** peak velocity magnitude `max √(u² + v²)` from the previous substep's streamfunction.
- **Kinetic Energy:** spatial mean of `½(u² + v²)` across the grid; grows from `0` as rolls or plumes spin up.
- **Steps:** number of completed simulation ticks.

## 5. Guided Experiments

1. **Conduction to onset:** Load `conduction` (`Ra_eff = 500`), watch Nusselt stay near `1` and Kinetic Energy near `0`. Then raise `rayleigh` slowly through `1500`, `2000`, `4000`. *Question:* At roughly what `rayleigh` does Nusselt rise above `1.05` and rolls spontaneously grow?
2. **Viewing rolls in vorticity and speed:** Load `rolls`, let it settle in `temp`, then switch to `vorticity` and `speed`. *Question:* Where are the strongest vertical jets relative to the warm and cold plumes?
3. **Pr effect:** Load `rolls` and vary `prandtl` between `0.2` and `10.0`, observing Max Speed and Nusselt. *Question:* How does changing the ratio `ν/κ` alter plume sharpness and heat transport?

## 6. Model Limitations

- Coarse 2D 64 × 40 grid with free-slip boundaries (`ψ = 0`), periodic `x`, and only 10 SOR sweeps per substep for the streamfunction Poisson solve.
- First-order upwind advection and explicit Euler with a 64-substep cap introduce numerical diffusion and constrain accuracy at high `rayleigh`.
- `Ra` is encoded through rescaled `ν` and `κ` (`√(Pr/Ra)` and `1/√(Pr·Ra)`) rather than a direct nondimensional forcing term; the vorticity buoyancy source carries unit coefficient `∂T/∂x`.
- Nusselt number is computed solely from the bottom boundary gradient (capped at `50`), and `seed` only perturbs the initial field by ±0.005.
