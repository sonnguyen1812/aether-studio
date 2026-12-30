# Joukowski Airfoil Flow (`airfoil`)

## What You See on Screen

A 2D cross-section of an airfoil (dark silhouette) immersed in steady ideal flow. The field is rendered on a `5.0 × 3.75` domain (`x ∈ [-2.5, 2.5]`, `y ∈ [-1.875, 1.875]`) using the `copper` colormap. Depending on **View Mode**, the heatmap shows pressure coefficient `Cp` (fixed range `[-2.5, 1.0]`), normalized speed `|V|/U` (`[0.0, 2.5]`), or streamfunction `ψ` (symmetric range `[-ψ_max, ψ_max]`). You can also drag vertically on the canvas to adjust the angle of attack interactively.

## Physical and Mathematical Mechanism

The simulation computes the exact 2D inviscid, incompressible potential flow around a Joukowski airfoil by conformal mapping from the exterior of a circle in the `ζ`-plane to the physical `z`-plane:

- Mapping: `z = ζ + a²/ζ` with `a = 1.0`. A circle of radius `R` centered at `c = (cx, cy) = (-thickness · a, camber · a)` passes through `ζ = a`, mapping to a sharp trailing edge at `z = 2a`. Its radius is `R = sqrt((a - cx)² + cy²)` and geometric angle is `β = atan2(cy, a - cx)`.
- Inverse map: each screen pixel `z` is mapped back to `ζ = (z ± sqrt(z² - 4a²)) / 2`, selecting the root closer to `c`; pixels with `|ζ - c| < R` lie inside the airfoil and are masked out.
- Complex velocity: `dw/dζ = U (e^{-iα} - e^{iα} R² / d²) + i k / d` with `d = ζ - c` and `dz/dζ = 1 - a²/ζ²`, giving `v = (dw/dζ) / (dz/dζ)`.
- Circulation and Kutta condition: `k = circulation_boost · 2 R U sin(α + β)`, corresponding to circulation `Γ = 2πk = 4π R U sin(α + β) · boost`. At `circulation_boost = 1.0`, the rear stagnation point sits at the trailing edge (Kutta condition).
- Field quantities: normalized speed `|V|/U = |v| / U`, pressure coefficient `Cp = 1 - |V|²/U²`, and streamfunction `ψ = Im[U(d e^{-iα} + e^{iα} R² / d)] + k ln|d|`.
- Lift coefficient: `Cl = 4π k / (U · chord)`, where `chord = |2a - z_le|` and `z_le = cx - R + a² / (cx - R)`.

## Controls and Presets

| Key | Label | Type / Range | Step | Default |
|---|---|---|---|---|
| `angle_of_attack` | Angle of Attack | range `-20.0 .. 20.0` ° | `0.5` | `6.0` |
| `camber` | Camber | range `0.0 .. 0.2` | `0.005` | `0.04` |
| `thickness` | Thickness | range `0.02 .. 0.25` | `0.005` | `0.12` |
| `circulation_boost` | Circulation Boost | range `0.0 .. 2.0` | `0.05` | `1.0` |
| `flow_speed` | Flow Speed (`U`) | range `0.5 .. 3.0` | `0.1` | `1.0` |
| `view_mode` | View Mode | `pressure` (Pressure Cp), `speed` (Speed \|V\|/U), `streamfunction` (Streamfunction ψ) | — | `pressure` |
| `resolution` | Resolution | range `64 .. 256` | `32` | `128` |
| `time_scale` | Time Scale | range `0.1 .. 4.0` | `0.1` | `1.0` |
| `seed` | Seed | range `0 .. 9999` | `1` | `1337` |

Dragging vertically on the canvas changes `angle_of_attack` by `(last_y - y) × 0.15` ° per pointer delta, clamped to `[-20°, 20°]`.

Presets reset `flow_speed` to `1.0` and clear the step counter:

| Preset ID | Name | Parameters (`α`, `camber`, `thickness`, `boost`) |
|---|---|---|
| `symmetric_airfoil` | Symmetric Airfoil | `6.0°`, `0.0`, `0.12`, `1.0` |
| `cambered_wing` | Cambered Wing | `4.0°`, `0.08`, `0.12`, `1.0` |
| `high_aoa` | High AoA | `15.0°`, `0.03`, `0.10`, `1.0` |
| `high_circulation` | High Circulation | `8.0°`, `0.05`, `0.12`, `1.8` |
| `flat_plate` | Flat Plate | `6.0°`, `0.0`, `0.02`, `1.0` |

## Metrics

- **Lift Coefficient Cl**: `4π k / (U · chord)`. Positive lift at positive incidence and positive camber; approaches `2π sin(α)` for thin symmetric foils at `boost = 1`.
- **Stagnation Angle**: wrapped value `wrap(α + β + 180°)` in `[-180°, 180°)` derived from incidence and circle geometry angle `β`.
- **Max Speed**: maximum `|V|/U` sampled on an exterior `m × m` grid (`m = clamp(resolution / 4, 16, 64)`).
- **Min Cp**: minimum pressure coefficient on the same exterior grid, marking the suction peak.
- **Steps**: step counter incremented once per simulation tick (the flow field itself is analytical and steady).

## Guided Experiments

1. **Effect of circulation on lift.** Load `symmetric_airfoil` and view `pressure`. Record `Cl` and `Min Cp`, then set `circulation_boost = 0.0`. Observe how the speed asymmetry between upper and lower surfaces disappears and `Cl` collapses to `0`.
2. **Camber produces lift at zero incidence.** Load `symmetric_airfoil`, set `angle_of_attack = 0.0`, and compare `Cl` at `camber = 0.0` (`Cl ≈ 0`) versus `camber = 0.08` (`Cl > 0`). Switch to `streamfunction` and compare streamline deflection upstream and downstream.
3. **Thin-foil lift slope.** Load `flat_plate` (`thickness = 0.02`), set `view_mode = speed`, and vary `angle_of_attack` from `0°` to `12°`. Compare `Cl` against `2π sin(α)` and track how `Max Speed` and `Min Cp` grow over the upper leading edge.

## Model Limitations

- Steady, 2D, inviscid, incompressible potential flow only; no viscosity, drag, boundary-layer separation, stall, or compressibility effects.
- Circulation is set externally by `circulation_boost` rather than determined by solving a viscous or boundary-layer condition.
- Incidence is clamped to `±20°`, and the single Joukowski map fixes `a = 1` with circular-arc camber and a finite-angle trailing edge scaled by `thickness`.
- The analytical field is independent of `time_scale` and `seed`; `step()` only advances the step counter.
