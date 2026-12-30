# 1D Maxwell EM Waves

## 1. What You See on Screen

A split two-panel view of a 1D electromagnetic wave in a copper colormap:
- **Upper two-thirds:** a scrolling space-time kymograph of the electric field `E_y(x, t)` over 160 recorded steps (time flowing downward). Diagonal streaks show wavefronts propagating rightward (incident/transmitted) and leftward (reflected).
- **Lower third:** the instantaneous spatial profile of `E_y` (with a `0.5·B_z` contribution) across the 400-cell domain. A brighter vertical band marks the dielectric slab when `slab_width > 0`.

Clicking injects a Gaussian electric pulse at the pointer position; dragging paints a continuous train of half-amplitude pulses.

## 2. Physical and Mathematical Mechanism

The solver integrates the 1D Maxwell curl equations for transverse electric (`E_y`) and magnetic (`B_z`) fields in a medium with relative permittivity `ε = n²`:

```
∂B_z/∂t = −∂E_y/∂x
∂E_y/∂t = −(1/ε) ∂B_z/∂x
```

**Yee FDTD scheme:** Each step advances with Courant number `s = c·Δt/Δx` (the `dt` control, stability requires `s ≤ 1`):
```
B[i] ← B[i] − s · (E[i+1] − E[i])
E[i] ← E[i] − (s / ε[i]) · (B[i] − B[i−1])
```
Outer cells use first-order Mur absorbing boundaries `E_0 ← E_1^old + ((s−1)/(s+1))(E_1 − E_0^old)` (and symmetrically on the right), unless the `standing_wave` preset enables reflecting PEC walls (`E_0 = E_{N−1} = 0`).

**Sources & damping:** In `pulse` mode, reset injects a Gaussian `exp(−0.5((i−x_c)/w)²)` centered near `x = 24` with seed-dependent shift `((seed mod 7) − 3)·0.5`. In `continuous` mode, cell `x = 24` is driven each step by `0.4·sin(2π·f·t)·s`. Both `E` and `B` are multiplied by `(1 − damping)` per step. Each frame runs `clamp(round(dt·60·time_scale), 1, 4)` Yee steps.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `source_mode` | Source | `pulse` / `continuous` | `pulse` | Gaussian pulse vs. sinusoidal continuous wave |
| `pulse_freq` | Pulse Freq | 0.01–0.15 (0.005) | 0.04 | Normalized driving frequency for continuous wave |
| `pulse_width` | Pulse Width | 4–40 (1) | 12.0 | Gaussian width `σ` in grid cells |
| `n_dielectric` | Index n | 1.0–4.0 (0.1) | 2.0 | Refractive index of slab; sets `ε = n²` |
| `slab_width` | Slab Width | 0–200 (5) | 60.0 | Slab thickness in grid cells (centered; 0 = no slab) |
| `damping` | Damping | 0–0.02 (0.0005) | 0.0005 | Fractional field loss per Yee step |
| `dt` | CFL dt | 0.1–0.9 (0.05) | 0.5 | Courant number `s = cΔt/Δx` |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Scales Yee steps per frame (1–4) |
| `seed` | Seed | 1–9999 (1) | 42 | Shifts initial pulse center slightly via `seed mod 7` |

**Presets:**
- `vacuum_pulse` (**Vacuum Pulse**): `n = 1`, `slab_width = 0`, `damping = 0.0002`; clean free-space Gaussian propagation.
- `dielectric_slab` (**Dielectric Slab**): `n = 2.0`, `slab_width = 60`; partial reflection at entry and exit faces.
- `fabry_perot` (**Fabry-Perot Cavity**): `n = 2.5`, `slab_width = 90`, continuous wave at `f = 0.035`, low damping `0.0001`.
- `standing_wave` (**Standing Wave**): `n = 1`, `slab_width = 0`, continuous wave at `f = 0.02`, reflecting walls (`reflective = true`), `damping = 0`.
- `impedance_mismatch` (**Impedance Mismatch**): `n = 3.5`, narrow slab `slab_width = 30`, `pulse_width = 10`; strong contrast reflection.

## 4. Metrics and How to Read Them

- **E Energy** (`0.5 Σ E_i²`) and **B Energy** (`0.5 Σ B_i²`): Partitioned electric and magnetic field energy; near equal in a traveling wave (`E = cB` in vacuum units).
- **Total Energy** (primary): `E Energy + B Energy`; decays gently via `damping`, or stays flat at `damping = 0` between pulses.
- **Reflection**: Fraction of total `E² + B²` to the left of the slab (`i < slab_start`); rises after the first reflection.
- **Transmission**: Fraction of total `E² + B²` to the right of the slab (`i ≥ slab_end`). Energy inside the slab is counted in neither ratio, so `Reflection + Transmission ≤ 1`.
- **Steps**: Cumulative Yee FDTD steps.

## 5. Guided Experiments

1. **Free-space speed:** Run `vacuum_pulse` with `damping = 0`, `dt = 0.5`. Measure the diagonal slope of the ridge in the kymograph; verify it moves at 1 grid cell per step (`c = 1`).
2. **Fresnel reflection vs. index:** Run `dielectric_slab` at `n_dielectric = 1.5` then `3.5` (or `impedance_mismatch`). Watch the reflected ridge grow and compare the jump in **Reflection** with Fresnel amplitude `r = (n − 1)/(n + 1)`.
3. **Resonance in a Fabry-Perot slab:** Start from `fabry_perot` (`n = 2.5`, `slab_width = 90`) and sweep `pulse_freq` near `0.035`. Ask why certain frequencies build a high internal standing wave and spike transmission.

## 6. Model Limitations

- 1D scalar `E_y`/`B_z` polarization only: no oblique incidence, Brewster angle, dispersion, or magnetic permeability `μ ≠ 1`.
- Relative permittivity jumps abruptly at cell edges without sub-pixel smoothing, causing minor staircasing reflections.
- `pulse_freq` is a discrete angular driving rate (`2π·f` per unit step), so resonance spacing depends on the integer grid geometry rather than physical cavity length in SI units.
- Damping is a uniform per-step multiplicative factor applied to both fields, not a physical conductivity σ localized to walls or a slab.
