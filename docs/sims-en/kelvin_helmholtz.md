# Kelvin–Helmholtz Instability

**Simulation ID:** `kelvin_helmholtz` · **Category:** Fluid · **Default Colormap:** `coolwarm`

## 1. What You See on Screen

A 2D shear layer simulated by a chain of discrete point vortices and 120 passive tracer streaks. In **Vorticity** view, red circles (`Γ ≥ 0`) and blue circles (`Γ < 0`) form alternating rows that wind up into a classic Kelvin–Helmholtz cat's-eye billow as the sheet rolls up, then coarsen and interact. In **Particles** view, short tracer streaks curve around the billows, colored red or blue by the local sign of induced vorticity.

## 2. Physical and Mathematical Mechanism

The simulation solves the 2D point-vortex equations via the Biot–Savart law with a regularized core:

$$\frac{dx_i}{dt} = -\frac{1}{2\pi}\sum_{j \neq i}\frac{\Gamma_j (y_i - y_j)}{r_{ij}^2 + \varepsilon^2}, \qquad \frac{dy_i}{dt} = \frac{1}{2\pi}\sum_{j \neq i}\frac{\Gamma_j (x_i - x_j)}{r_{ij}^2 + \varepsilon^2}$$

- **Initial vortex sheet:** `n = vortex_count` vortices are placed across `x ∈ [-0.8, 0.8]` with alternating circulations `±g`, `g = shear / (0.5 n)`, and a sinusoidal vertical displacement `y = perturbation · sin(2π x / 0.8)` plus small random jitter.
- **Core regularization:** `ε² = 0.002 + 0.02 · viscosity` softens the `1/r` singularity; it is a vortex-blob core scale rather than physical viscous diffusion.
- **Integration:** second-order midpoint RK2 for both vortices and tracers; per-step displacement is clamped to `±0.15` and positions to `[-1.5, 1.5]`. Tracers (120 initialized in `[-0.7, 0.7] × [-0.6, 0.6]`) are advected by the induced velocity of all vortices.
- **Pointer interaction:** clicking (`Down`) injects a small counter-rotating vortex dipole (`+g, -g` separated by `0.04` in `x`, with `g = 0.05 · shear`) at the cursor.

## 3. Controls and Presets

| Key | Label | Meaning | Range (Step) | Default |
|---|---|---|---|---|
| `vortex_count` | Vortex Count | Number of vortices in the primary sheet (changing resets) | 64–600 (16) | 240 |
| `shear` | Shear Strength | Total circulation scale; sets `|Γ| = shear / (0.5 n)` | 0.2–3.0 (0.05) | 1.0 |
| `perturbation` | Perturbation | Amplitude of initial sinusoidal displacement of the sheet | 0.0–0.5 (0.01) | 0.08 |
| `viscosity` | Viscosity | Core regularization via `ε² = 0.002 + 0.02 · viscosity` | 0.0–0.2 (0.005) | 0.02 |
| `time_scale` | Time Scale | Global integration speed multiplier | 0.1–3.0 (0.1) | 1.0 |
| `view_mode` | View Mode | `vorticity` (vortex circles) or `particles` (tracer streaks) | select | `vorticity` |
| `seed` | Seed | RNG seed for jitter and tracers (changing resets) | 1–9999 (1) | 1337 |

**Presets:**
- `classic` (**Classic Roll-Up**): `shear = 1.0`, `perturbation = 0.08`, `viscosity = 0.02`.
- `double_shear` (**Double Shear**): classic parameters plus a second parallel sheet at `y = 0.7` with `n/2` vortices of opposite-sign circulations.
- `strong_shear` (**Strong Shear**): `shear = 2.0`, `perturbation = 0.12`, `viscosity = 0.02`.
- `low_noise` (**Low Noise**): `shear = 1.0`, `perturbation = 0.02`, `viscosity = 0.02`; smoother, slower onset.
- `turbulent` (**Turbulent**): `shear = 1.2`, `perturbation = 0.25`, `viscosity = 0.01`; rapid, irregular roll-up.

## 4. Metrics

- **Enstrophy:** discrete sum `Σ Γ_i²` (primary metric). Since individual circulations are conserved during stepping, it remains constant until a click adds vortex dipoles.
- **Circulation:** sum of absolute circulations `Σ |Γ_i|`; likewise conserved during free evolution and increases on click.
- **Max Vorticity:** peak regularized vorticity `max_i |Γ_i| / (π ε²)`; scales inversely with `ε²` and tracks the largest vortex strength.
- **Vortex Count:** current number of point vortices (grows when clicking).
- **Steps:** number of completed simulation ticks.

## 5. Guided Experiments

1. **Perturbation threshold:** Load `low_noise` (`perturbation = 0.02`), then lower `perturbation` toward `0.0` and watch how long the sheet takes to destabilize (or remain nearly flat). *Question:* Why does the initial sinusoidal mode amplitude govern the growth timescale of the roll-up?
2. **Double layer interaction:** Load `double_shear` in `particles` view. Watch the two counter-signed shear layers pair, tilt, and eject tracer filaments. *Question:* What happens to the tracers trapped between the two sheets?
3. **Injecting a dipole:** On `classic`, click in a coherent billow to add a counter-rotating dipole (`+g, -g`). Track the jump in Vortex Count, Circulation, and Enstrophy, then watch the dipole deform the sheet. *Question:* Why does `Enstrophy` change only on click and not during evolution?

## 6. Model Limitations

- Point vortices have fixed circulations with no vortex merging, filamentation, or viscous dissipation; `viscosity` only widens the Biot–Savart core, so `Enstrophy`, `Circulation`, and `Max Vorticity` do not decay during evolution.
- Direct `O(N²)` Biot–Savart sums with clamped step sizes and box boundaries at `±1.5` are not a full Euler or Navier–Stokes grid solver.
- `Vorticity` view renders discrete colored circles with hardcoded red/blue palette rather than a continuous vorticity field; `Particles` view shows only 120 tracer streaks.
- Only `double_shear` alters initialization geometry; `seed` affects the small sheet jitter and tracer placement.
