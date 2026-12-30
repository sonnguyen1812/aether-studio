# Point Vortex Dynamics

## 1. What You See on Screen

A 2D field of ideal point vortices moving under mutual advection on a dark canvas. Each vortex is a filled disc with a bright parchment center and a fading trajectory trail. Color encodes the sign of circulation: **copper** for positive (`Γ > 0`, counter-clockwise) and **cyanotype blue** for negative (`Γ < 0`, clockwise). Disc size scales with `√(|Γ|/Γ_ref)` so stronger vortices appear larger.

You can inject vortices by clicking (left = `+Γ`, right = `−Γ`) or stir existing vortices by dragging within a 140 px circular influence radius.

## 2. Physical and Mathematical Mechanism

This is the Hamiltonian point-vortex model for a 2D ideal incompressible fluid, where all vorticity is concentrated at discrete points. A vortex at `(x_j, y_j)` with circulation `Γ_j` induces a velocity at `(x_i, y_i)`:

```
dx_i/dt = Σ_{j≠i} Γ_j (y_i − y_j) / r_ij²
dy_i/dt = −Σ_{j≠i} Γ_j (x_i − x_j) / r_ij²
H = −Σ_{i<j} Γ_i Γ_j ln(r_ij)
```

with softened squared distance `r_ij² = (x_i − x_j)² + (y_i − y_j)² + ε²`, where `ε` is **Core Softening**. Softening regularizes the `1/r` singularity, preventing numerical blow-up when opposite-sign vortices approach.

**Numerical integration:** Each frame advances by `dt_eff = clamp(dt × time_scale, 0.0005, 0.08)` using up to 16 sub-steps (`h = dt_eff / substeps`, target `h ≤ 0.01`). Each sub-step applies the explicit midpoint (RK2) method:

```
k1 = v(x),  x_mid = x + (h/2)·k1,  k2 = v(x_mid),  x ← x + h·k2
```

Positions are clamped to `[-w, 2w] × [-h, 2h]` after each step.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `vortex_count` | Vortices | 2–64 (1) | 24 | Number of vortices; changing it resets the preset |
| `circulation` | Circulation Γ | 10–500 (5) | 120 | Base circulation magnitude for spawned vortices |
| `softening` | Core Softening | 0–20 (0.5) | 3.0 | Core radius `ε`; larger values suppress close-range spikes |
| `dt` | Time Step | 0.001–0.05 (0.001) | 0.016 | Base integration step per frame |
| `trail_length` | Trail Length | 0–80 (1) | 28 | Number of stored trail points (0 clears trails) |
| `time_scale` | Time Scale | 0.1–4.0 (0.1) | 1.0 | Multiplies `dt` for effective step `dt_eff` |
| `seed` | Seed | 1–9999 (1) | 1337 | RNG seed for `turbulence`; changing it resets |
| `reset` | Reset | Button | — | Rebuilds the current preset |

**Presets:**
- `dipole` (**Vortex Dipole**): Two vortices `+Γ` and `−Γ` separated vertically by `0.18h` at screen center; translates steadily along `+x` at speed `Γ/(2d)`.
- `karman` (**Karman Street**): Staggered alternating `±Γ` rows across the width (`vortex_count` clamped to 6–32, min 8).
- `ring` (**Ring Collapse**): Equal `+Γ` vortices arranged on a circle of radius `0.3·min(w,h)` at center (`vortex_count` clamped 6–32, min 8).
- `turbulence` (**Random Turbulence**): Random `±Γ` vortices scattered across the interior (`vortex_count` clamped 8–64), reproducible from `seed`.
- `merger` (**Merger Pair**): Two close `+Γ` vortices paired with two weaker `−0.6Γ` vortices in opposite quadrants.

**Pointer:** Click adds a vortex of `±Γ` (left/right). Dragging rotates nearby vortices (within `R = 140 px`) rigidly by up to `0.12 rad` scaled by `1 − d/R`.

## 4. Metrics and How to Read Them

- **Total Circulation** (`Σ Γ_i`): Conserved under dynamics; changes only when vortices are added or removed.
- **Hamiltonian Energy** (`H = −Σ_{i<j} Γ_i Γ_j · 0.5·ln(r_ij² + ε²)`): Primary conserved quantity; should stay nearly constant for small `dt` and well-resolved separations.
- **Momentum** (`|P| = √((−Σ Γ_i y_i)² + (Σ Γ_i x_i)²)`): Linear impulse vector magnitude, conserved by translational symmetry.
- **Max Speed**: Fastest instantaneous vortex speed in px/s; spikes indicate close encounters or too-large `dt`.
- **Steps**: Cumulative integration frames since last reset.

## 5. Guided Experiments

1. **Dipole translation speed:** Run `dipole` with `softening = 0`, `dt = 0.005`, `time_scale = 1.0`, `trail_length = 40`. Observe the straight horizontal trajectory and check that the pair moves at `Γ/(2d)`.
2. **Karman street vs. count:** Select `karman` with `vortex_count = 8` then `24`. Watch how alternating rows roll up and shed downstream; ask how spacing changes the wake instability.
3. **Energy conservation under soft cores:** Run `turbulence` at `dt = 0.005` vs. `dt = 0.04` with `softening = 1.0` and compare Hamiltonian Energy drift. Question: at what `dt` does RK2 fail to preserve `H`?

## 6. Model Limitations

- Vortices are zero-area point singularities with artificial softening, not finite-radius viscous cores.
- No boundary conditions, viscosity, or background shear: confinement is only a hard clamping box, so trajectories near edges are non-physical.
- Explicit RK2 is non-symplectic and not strictly energy-conserving; long runs drift in `H` without adaptive or symplectic integrators.
- The Karman street is a free-space staggered array rather than a cylinder-wake simulation with no-slip obstacles.
