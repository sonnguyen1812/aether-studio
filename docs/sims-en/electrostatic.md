# 2D Electrostatics (`electrostatic`)

## 1. What You See on Screen

A 128×96 heatmap of a 2D electrostatic field with the `coolwarm` colormap. Conductors appear as crisp white (positive) or dark (grounded) pixels, and optional pale-yellow arrows overlay the electric field direction and relative strength. Charges are interactive: you can drag or place positive and negative charges, or paint grounded conductor blocks, while the potential field relaxes continuously every frame.

## 2. Physical & Mathematical Mechanism

The solver relaxes the 2D Poisson/Laplace equation on a 128×96 grid:

```
∇²φ = -ρ/ε₀,  E = -∇φ,  U = ½∫|E|² dA
```

- **Charge deposition**: Each point charge `(x, y, q)` is bilinearly splatted into the source grid `rho` with scale `charge_strength × 8.0`, clamped to the interior. Deposits into fixed conductor cells are ignored.
- **SOR relaxation**: Each sweep updates every free interior cell via Jacobi-style 5-point average with successive over-relaxation `ω = 1.85`:
  `avg = 0.25 * (φ_left + φ_right + φ_up + φ_down + ρ)`, `φ += ω * (avg - φ)`.
  Boundary cells stay fixed at 0, and conductor cells (`fixed` non-NaN) are Dirichlet constraints held at their assigned potential.
- **Gradients & energy**: Electric field uses central differences `Ex = ½(φ[x+1] - φ[x-1])`, `Ey = ½(φ[y+1] - φ[y-1])`. Field energy sums `½(Ex² + Ey²)` over all free interior cells.
- **Execution**: Reset performs 30 warm-up sweeps; each animation step performs `solver_iterations` SOR sweeps.

## 3. Controls & Presets

| Key | UI Label | Range / Step | Default | Meaning |
|---|---|---|---|---|
| `preset` | Preset | 5 presets | `dipole` | Loads a scenario and resets |
| `charge_strength` | Charge Strength | 0.2–5.0 (0.1) | 1.5 | Scales deposited charge density `ρ` |
| `potential_mode` | Display Mode | select | `potential` | `potential`, `field`, or `equipotential` |
| `solver_iterations` | SOR Iterations/Step | 1–120 (step 1) | 20 | SOR sweeps per step (`sweeps`) |
| `show_vectors` | Field Vectors | toggle | `true` | Overlay `-∇φ` arrows every 8 cells |
| `symmetry` | Mirror Symmetry | toggle | `false` | Mirrors all charges across the vertical centerline |
| `seed` | Seed | 0–9999 (step 1) | 1337 | Stored scenario seed (no random placement) |

**Display modes**: `potential` maps `φ` symmetrically over `[-max|φ|, +max|φ|]`; `field` maps `|E|` over `[0, Emax]`; `equipotential` quantizes `φ` into bands of width `max|φ|/8` mapped to `[-8, 8]`.

**Pointer**: Left-drag near a charge (within 6 grid cells) moves it; left-click empty space adds a `+1` charge; middle/modifier click (`buttons & 4`) adds `-1`; right-click (`buttons & 2`) toggles a 2×2 block of grounded conductor cells (`φ = 0`).

**Presets**:
- `dipole`: Opposite charges `+1` at `(cx-20, cy)` and `-1` at `(cx+20, cy)`.
- `capacitor`: Two 3-cell-wide parallel plates at `x = GW/3` and `2GW/3`, spanning `y ∈ [GH/5, 4GH/5]`, held at `+0.6` and `-0.6`.
- `quadrupole`: Four charges at `(±14, ±14)` around center with alternating signs `+ − − +`.
- `faraday_cage`: A 2-cell-thick grounded rectangular shell (`48×44` cells) enclosing a single `+1` charge at center.
- `point_pair`: Two like positive charges (`+1`, `+1`) at `(cx-16, cy)` and `(cx+16, cy)`.

## 4. Metrics

- **Total Field Energy** (primary): Discrete `½ Σ |E|²` over free interior cells; rises as fields intensify and converges as SOR settles.
- **Max |Potential|**: Largest absolute `φ` on the interior grid; sets the `potential`/`equipotential` color scale.
- **Charge Count**: Number of user/point charges (conductors excluded).
- **Solver Residual**: Maximum per-cell update `|Δφ|` during the most recent sweep; drops toward zero as the field converges.
- **Steps**: Number of solver frames executed since reset.

## 5. Guided Experiments

1. **SOR convergence speed**: Load `quadrupole`, set `solver_iterations = 1`, and observe Solver Residual and Field Energy over time. Increase `solver_iterations` to `60` — how does the residual decay rate change, and why is `ω = 1.85` faster than plain Jacobi?
2. **Faraday shielding**: Apply `faraday_cage` and switch Display Mode to `field`. Observe the dark zero-field interior around the central charge. Right-click to punch a small hole in the grounded wall — how far does the external field leak into the cavity?
3. **Capacitor fringe fields**: Apply `capacitor` with `equipotential` mode and Field Vectors on. Note the uniform parallel bands between the plates and bulging fringes near the plate ends. What happens to Total Field Energy if you drag the plates closer or increase `charge_strength`?

## 6. Model Limitations

- Strictly 2D (charges behave like infinite line charges perpendicular to the plane); no 3D Coulomb falloff.
- Fixed 128×96 grid with zero-potential Dirichlet outer boundaries: field lines terminate at the border rather than extending to infinity, distorting far fields.
- Charges are bilinearly smeared onto 1–4 cells with no singular self-potential, and relaxation uses fixed `ω = 1.85` without multigrid or adaptive acceleration.
- `symmetry` mirrors charges only (not hand-drawn conductors), and `seed` does not influence any layout.
- No dielectric permittivity variation or mobile induced surface charges beyond fixed-potential conductors.
