# Lenia Continuous Automata (`lenia`)

## 1. What You See on Screen

A glowing copper-on-black 2D field of continuous "life" values `A ∈ [0, 1]` evolving on a toroidal grid (up to 150 cells on the longer side, aspect-preserved). Smooth ring-like organisms drift, pulse, merge, or dissolve as a ring-shaped convolution kernel measures local density and a Gaussian growth rule pushes values up or down. Paint new life directly onto the field with the pointer.

## 2. Physical & Mathematical Mechanism

Lenia is a continuous generalization of Conway's Game of Life:

```
A(t+1) = clamp(A + dt * (2*exp(-((K*A - mu)/sigma)^2) - 1), 0, 1)
```

- **Kernel `K`**: A normalized radial ring over radius `R = kernel_radius`: Gaussian weight `exp(-((d - 0.5R) / w)²)` with `w = max(0.8, 0.15R)`, truncated at `d ≤ R` and `w > 1e-4`, then normalized to sum `1`.
- **Convolution `K * A`**: Each cell computes `U = Σ K(dx, dy) · A(x+dx, y+dy)` over the toroidal grid.
- **Growth rule**: `g(U) = 2·exp(-((U - μ)/σ)²) - 1 ∈ [-1, 1]`. When local potential `U` is near `μ`, life grows; when far from `μ`, it decays; `σ` sets tolerance width.
- **Substepping**: Each animation frame adds `clamp(dt, 0, 0.05) · 60 · time_scale` to an accumulator, executes up to 8 discrete `step_once()` updates, and retains the fractional remainder (capped at 2.0).

## 3. Controls & Presets

| Key | UI Label | Range / Step | Default | Meaning |
|---|---|---|---|---|
| `mu` | Growth Center μ | 0.02–0.5 (0.005) | 0.10 | Preferred convolution potential `μ` |
| `sigma` | Growth Width σ | 0.005–0.08 (0.001) | 0.035 | Width of growth peak `σ` |
| `kernel_radius` | Kernel Radius R | 4–20 (step 1) | 13 cells | Ring kernel radius (rebuilds kernel) |
| `dt` | Timestep dt | 0.02–0.25 (0.005) | 0.1 | Update step inside growth equation |
| `time_scale` | Time Scale | 0.1–4.0 (0.1) | 1.0 | Multiplier on substeps per frame |
| `init_mode` | Seed Pattern | 7 options | `orbium` | `orbium`, `glider`, `multi`, `rings`, `bubbles`, `maze`, `blobs`; resets |
| `seed` | Seed | 0–9999 (step 1) | 1337 | RNG seed for procedural layouts; resets |
| `brush_radius` | Brush Radius | 2–28 (step 1) | 8 cells | Paint disk radius |

Pointer: drag paints life (`+1.0` with falloff `1 − 0.35·d²/r²`, stroke interpolated every `0.5·brush_radius`); wheel steps `brush_radius` (`−1` / `+1` modified), clamped to `2–28`.

**Presets** (each sets `mu`, `sigma`, `kernel_radius`, `dt`, `time_scale = 1.0`, `brush_radius = 8`, and `init_mode`):
- `orbium`: `μ = 0.10, σ = 0.035, R = 13, dt = 0.1`; single modulated ring centered on the grid — a classic self-sustaining Lenia orbium.
- `glider`: `μ = 0.11, σ = 0.035, R = 13, dt = 0.1`; modulated ring plus an off-center disk (`0.85`) that launches a moving glider.
- `multi_orbium`: `μ = 0.10, σ = 0.035, R = 13, dt = 0.1`; five jittered rings spread across two rows (`multi`) that drift and interact.
- `rings`: `μ = 0.10, σ = 0.04, R = 12, dt = 0.1`; four nested concentric rings expanding outward from center.
- `bubbles`: `μ = 0.11, σ = 0.04, R = 11, dt = 0.12`; fourteen random disks scattered in the central region.
- `maze`: `μ = 0.12, σ = 0.04, R = 9, dt = 0.12`; horizontal solid/dashed bars forming labyrinth corridors.

## 4. Metrics

- **Biomass** (primary): Total life `Σ A`; tracks growth, death, and stability.
- **Max Value**: Peak `A` on the grid (bounded by `1.0`).
- **Active**: Percentage of cells with `A > 0.1`.
- **Entropy**: Unnormalized Shannon entropy `−Σ p ln p` with `p = A_i / Biomass`; higher when life spreads uniformly, lower for compact organisms.
- **Center of Mass**: Mass-weighted centroid `(cx, cy)` normalized to `[0, 1]`; shows glider drift.
- **Kernel R / Steps**: Current kernel radius and cumulative discrete updates.

## 5. Guided Experiments

1. **Glider locomotion**: Apply `glider`, set `time_scale = 2.0`, and watch Center of Mass and Biomass. Does the organism maintain steady mass while drifting? What happens if you change `σ` from `0.035` to `0.02`?
2. **Parameter sensitivity of μ**: Apply `orbium`, then vary `μ` from `0.10` to `0.06` and `0.18`. Observe whether the orbium expands, pulses, or collapses, and record Biomass and Active%.
3. **Painting life**: In `maze` (or empty `blobs`), draw a thick ring with `brush_radius = 14`. Does the new shape self-organize into a stable colony, dissolve, or eat the maze bars? How does `dt` affect the outcome?

## 6. Model Limitations

- Single-species, single-ring kernel Lenia (2D toroidal scalar field); no multi-channel or multi-kernel variants, and `A` is hard-clamped to `[0, 1]`.
- Changing `kernel_radius` rebuilds the convolution kernel but does not re-seed the layout until `reset`, `seed`, or `init_mode` is changed.
- Substep execution is capped at 8 per frame, so high `time_scale` under low frame rates advances slower than the nominal multiplier.
- Entropy is unnormalized natural-log entropy over all cells rather than a normalized `[0, 1]` spatial entropy.
