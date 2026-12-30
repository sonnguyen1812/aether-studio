# Dendritic Crystal Growth

## 1. What You See on Screen

An anisotropic diffusion-limited dendritic crystal growing on a `140 × 140` grid rendered in the copper colormap. A single seed at the grid center nucleates branches that propagate into a supercooled background. Three views let you inspect different physical fields:
- **Crystal Mass (`mass`):** crystal cells are bright; uncrystallized regions show `0.25·T` (dimmer where heat has been depleted).
- **Crystal Age (`age`):** crystal cells are shaded by normalized birth step (`birth / max_birth`), showing growth chronology.
- **Supercooling (`temperature`):** the full scalar temperature field `T`, showing cold depleted halos around the growing tips.

Left-clicking anywhere seeds a new crystal (including its rotational copies when symmetry is enabled).

## 2. Physical and Mathematical Mechanism

The model couples discrete diffusion of supercooling `T` with stochastic anisotropic attachment:

```
dT/dt = D ∇²T
P_attach ~ p · [(1 − A) + A·(0.5·cos(nθ) + 0.5)³] · S · T_cell
```

- **Thermal diffusion:** Explicit 4-neighbor update `T_next = clamp(T + D·(avg_4 − T), 0, 1)` with Dirichlet ambient boundary `T = 1.0` outside the grid. Crystallized cells are pinned to cold sink `T = 0.05`.
- **Frontier growth:** Each step draws `growth_rate` random cells from the 8-neighbor frontier of existing crystal cells. For cell `(x, y)` at angle `θ = atan2(y−cy, x−cx)`, anisotropy weight is `(1−A) + A·lobe³` with `lobe = 0.5·cos(nθ) + 0.5` (`A = anisotropy`, `n = 6` or `4`; `weight = 1` for isotropic). Attachment probability is `p = clamp(attach · weight · supercooling · T_cell, 0, 0.98)`.
- **Rotational symmetry:** Accepted cells are replicated at `k·2π/n` (`k = 1…n−1`) around center, each set to `T = 0.05` and added to the frontier. Rejected cells return to the frontier.
- **Stepping:** Each frame executes `clamp(round(dt·60·time_scale), 1, 8)` sub-steps, each running `diffuse()` then `grow_step()`.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `anisotropy` | Anisotropy | 0.0–1.0 (0.01) | 0.65 | Branch sharpness `A`; higher sharpens tips along symmetry axes |
| `supercooling` | Supercooling | 0.1–2.0 (0.05) | 1.0 | Multiplier `S` on attachment probability |
| `attachment_prob` | Attachment Prob | 0.05–1.0 (0.01) | 0.55 | Base attachment probability `p` |
| `diffusion` | Diffusion | 0.0–0.24 (0.01) | 0.12 | Explicit heat-diffusion coefficient `D` |
| `symmetry` | Symmetry | `6` / `4` / `none` | `6` | 6-fold hexagonal, 4-fold square, or isotropic |
| `growth_rate` | Growth Rate | 1–200 (1) | 48 | Frontier attempts per sub-step |
| `time_scale` | Time Scale | 0.25–4.0 (0.05) | 1.0 | Sub-steps per frame (`1–8`) |
| `view` | View | `mass` / `age` / `temperature` | `mass` | Rendered scalar field |
| `seed` | Seed | 1–9999 (1) | 1337 | PRNG seed (resets crystal) |
| `reset` | Reset Crystal | Button | — | Clears grid and restores center seed |

**Presets:**
- `snowflake` (**Snowflake**): `A=0.7, S=1.0, p=0.55, D=0.12, sym=6, rate=48, view=mass`.
- `dendrite` (**Dendrite**): `A=0.9, S=1.2, p=0.45, D=0.15, sym=4, rate=60, view=age`.
- `hoarfrost` (**Hoarfrost**): `A=0.3, S=0.8, p=0.70, D=0.05, sym=6, rate=80, view=temperature`.
- `sea_ice` (**Sea Ice**): `A=0.15, S=1.4, p=0.80, D=0.20, sym=none, rate=100, view=mass`.
- `coral` (**Coral Crystal**): `A=0.5, S=0.7, p=0.35, D=0.08, sym=4, rate=30, view=age`.

## 4. Metrics and How to Read Them

- **Crystal Fraction** (primary): Percentage of the `140×140` grid occupied by crystal.
- **Radius**: Maximum Euclidean distance of any crystal cell from grid center (reported in px units).
- **Branches / Tips**: Count of crystal cells with 1 or 2 crystal neighbors in their 8-neighborhood; measures tip proliferation.
- **Mean Symmetry**: Fraction of crystal cells whose rotated copies under `k·2π/n` are also crystal; stays near `1.0` for symmetric presets and `0` for isotropic.
- **Steps**: Cumulative simulation sub-steps.

## 5. Guided Experiments

1. **Anisotropy controls branching:** Run `snowflake`, then lower `anisotropy` to `0.1` and raise it to `0.95` (same seed, `diffusion = 0.0` or `0.12`). Compare **Branches / Tips** and compare how rounded vs. needle-like the arms become.
2. **Diffusion vs. dendritic shape:** Compare `hoarfrost` (`D=0.05`) with `sea_ice` (`D=0.20`, isotropic) in the `temperature` view. Observe the cold depletion halo around tips and ask why faster heat diffusion suppresses tip instability.
3. **Breaking rotational symmetry:** Start from `snowflake` (`symmetry = 6`), switch to `view = age`, then click off-center to seed a second crystal. Watch how the new seed's copies grow with their own birth timestamps.

## 6. Model Limitations

- A simplified cellular-automaton / kinetic Monte Carlo attachment model, not a full phase-field or Stefan free-boundary PDE solver; the META equation is schematic and the actual anisotropy kernel uses `((cos(nθ)+1)/2)³`.
- Explicit 4-neighbor diffusion requires `D ≤ 0.25` (control caps at `0.24`) and ignores latent heat release beyond pinning crystal temperature to `0.05`.
- Global rotational replication forces exact `n`-fold symmetry for single seeds, suppressing spontaneous symmetry breaking except via pointer-placed seeds or noise.
- The grid is fixed at `140×140` with no surface tension, curvature undercooling (Gibbs–Thomson), or crystallographic facet orientation beyond cosine lobes.
