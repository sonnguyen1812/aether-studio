# SPH Fluid Particles (`sph`)

## 1. What You See on Screen

A 2D boxed tank filled with hundreds of colored circular particles representing a fluid. Particle color encodes speed and local density: fast particles turn warm (higher red, lower blue), while dense packed regions brighten green. Drag inside the canvas to stir and fling fluid with the pointer; scroll to change gravity.

## 2. Physical & Mathematical Mechanism

2D Smoothed Particle Hydrodynamics (SPH) with spatial hashing:

```
ρ_i = Σ m W_poly6(r,h),  a_i = -Σ m (P_i/ρ_i² + P_j/ρ_j²) ∇W_spiky + μ Σ m (v_j-v_i)/ρ_j ∇²W
```

- **Spatial hash grid**: Particles are bucketed into cells of width `h = smoothing_radius`; each step inspects the 3×3 neighboring cells and builds a unique pair list once.
- **Density (Poly6)**: For pairs with `r < h`, `W = 4/(π h⁸) · (h² - r²)³` with `m = 1`, accumulated symmetrically into both `ρ_i` and `ρ_j`.
- **Equation of state**: Reference density is re-estimated every step as `ρ₀ = 0.6 · mean(ρ)`, with floor `ρ_i ≥ 0.25 ρ₀`. Pressure is linear and clamped non-negative: `P_i = max(0, k · 250 · (ρ_i - ρ₀))`, so particles resist compression but not tension.
- **Pressure & viscosity forces**: Pair force uses Spiky gradient magnitude `30/(π h⁵) · (h - r)² / r`, scaled by `P_i/ρ_i² + P_j/ρ_j²`. Viscosity applies symmetric velocity damping `μ · min((h - r)/(h r · ½(ρ_i + ρ_j)), 4) · 0.05`.
- **Integration**: Semi-implicit Euler with velocity damping `(1 - damping · 60 · dt)`, downward gravity `+g` on `vy`, speed capped at 900, and box walls (`pad = 5`) reflecting at restitution 0.35. Effective step is `dt_eff = clamp(dt · time_scale, 0.0001, 0.02)`.
- **Pointer stirring**: Dragging injects velocity impulses `18 · Δp` within `2.5h` and adds a decaying body-force puff (`×0.08`) within `3h`.

## 3. Controls & Presets

| Key | UI Label | Range / Step | Default | Meaning |
|---|---|---|---|---|
| `preset` | Scenario | 5 presets | `dam_break` | Loads layout and resets |
| `particle_count` | Particles | 80–1400 (step 20) | 500 | Target particle count; resets |
| `smoothing_radius` | Smoothing h | 8–40 (0.5) | 16.0 | Kernel support radius $h$ (also grid cell size) |
| `stiffness` | Stiffness | 50–1200 (10) | 450.0 | Pressure response coefficient $k$ |
| `viscosity` | Viscosity | 0–60 (0.5) | 8.0 | Pairwise velocity smoothing $\mu$ |
| `gravity` | Gravity | 0–900 (10) | 300.0 | Downward acceleration (+y) |
| `dt` | Time Step | 0.0005–0.008 (0.0005) | 0.003 | Base physics step |
| `time_scale` | Speed | 0.1–3.0 (0.1) | 1.0 | Multiplier on `dt` (clamped to 0.02) |
| `damping` | Damping | 0–0.1 (0.001) | 0.004 | Global velocity decay per second (`×60·dt`) |

Pointer: drag to stir; wheel multiplies `gravity` by `1.08` (or `0.92` with modified click), clamped to `[0, 900]`.

**Presets** (each sets `count`, `gravity`, `viscosity`, `stiffness`):
- `dam_break`: 500 particles in a bottom-left rectangular column (`v = 0`), `g = 300`, `μ = 8`, `k = 450`. Collapses and sloshes rightward.
- `droplet_impact`: 520 particles: a circular droplet near top center descending at `vy = 180` (`g = 420`, `μ = 6`, `k = 520`) onto a shallow floor pool.
- `fountain`: 360 particles in a bottom-center square launched upward at `vy = -220` (`g = 480`, `μ = 4`, `k = 420`).
- `wave_pool`: 600 particles in a wide mid-height block moving right at `vx = 80` (`g = 280`, `μ = 10`, `k = 380`).
- `two_cluster`: Two 230-particle blocks on left and right moving toward each other at `±140` (`g = 120`, `μ = 8`, `k = 460`).

## 4. Metrics

- **Particles**: Active SPH particle count.
- **Kinetic E**: Total `Σ ½|v_i|²` (primary bar shows per-particle `KE / N`).
- **Mean Speed**: Average `|v|` across particles; drops during sloshing/settling.
- **Density Min / Density Max**: Smallest and largest SPH density `ρ_i`; spikes reveal over-compression or particle clumping.
- **Steps**: Physics steps since reset.

## 5. Guided Experiments

1. **Viscosity transition**: Apply `two_cluster`, run with `viscosity = 8`, then reset with `viscosity = 0` and `viscosity = 40`. Watch Mean Speed and Kinetic E over time — how does viscosity change splashing vs. coalescence?
2. **Pressure instability**: Apply `dam_break` and raise `stiffness` to `1200` while dropping `dt` to `0.0005`, then try `stiffness = 1200` at `dt = 0.008`. Does Density Max spike or particles explode through walls? What is the stability limit for `dt`?
3. **Smoothing radius vs. resolution**: In `droplet_impact` with `particle_count = 800`, compare `smoothing_radius = 10` and `smoothing_radius = 30` at fixed `dt = 0.002`. Which produces smoother pressure and fewer clumps, and what happens to Density Max?

## 6. Model Limitations

- Strictly 2D with unit particle mass and no free-surface tension, phase change, or solid boundary particles (only simple box-wall reflection).
- Reference density `ρ₀` is recomputed each step as `0.6 · mean(ρ)`, so absolute density is not fixed; the fluid self-adjusts to packing rather than conserving a prescribed rest density.
- Linear, tension-clamped equation of state (`P ≥ 0`) and heuristic clamped viscosity kernel are simplified compared to full Tait/Physical SPH.
- Explicit semi-implicit Euler with hard speed cap (900), wall restitution (0.35), and fixed `damping`; large `stiffness` or `time_scale` can destabilize quickly.
- Changing `smoothing_radius` or `particle_count` does not re-pack particles mid-run (`count` resets, `h` does not), so initial spacing may mismatch `h`.
