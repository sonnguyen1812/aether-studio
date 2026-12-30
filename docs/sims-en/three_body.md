# Three-Body Problem (`three_body`)

## 1. What You See on Screen
Three colored point masses and their fading trails plotted in 2D around the canvas center at a fixed scale of `min(width, height) × 0.14` pixels per world unit:
- **Body 1** (orange-copper), **Body 2** (sky blue), and **Body 3** (pale yellow).
Each body's rendered radius grows with its mass (`3 + 3·m_i` pixels). Trails hold up to `trail_length` past positions (default 400), drawn at 50% opacity.

## 2. Physical & Mathematical Mechanism
The simulation integrates three mutually gravitating point masses under the softened Newtonian law from the metadata:

```
r_i'' = G Σ_{j≠i} m_j (r_j − r_i) / (|r_j − r_i|² + ε²)^{3/2}
```

where `G` is `g`, `m_j` are the three masses, and `ε` is `softening` (default `0.05`), which limits singular accelerations during close encounters. Total mechanical energy is computed as `E = Σ ½ m_i |v_i|² − Σ_{i<j} G m_i m_j / √(|r_j − r_i|² + ε²)`.

Time stepping uses 8 semi-implicit (symplectic) Euler substeps per frame: `h = min(dt · time_scale · 1.5 / 8, 0.005)`, updating velocities from current accelerations and then positions with the new velocities. Clicking the canvas adds a tangential velocity impulse to Body 1 only: `v_1 += (−wy·0.2, wx·0.2)` where `(wx, wy)` is the click mapped to world units around the origin (`±2` across the canvas).

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `g` | Gravity G | 0.1–5.0 (0.1) | 1.0 | Gravitational constant |
| `m1` | Mass 1 | 0.1–5.0 (0.1) | 1.0 | Mass of body 1 |
| `m2` | Mass 2 | 0.1–5.0 (0.1) | 1.0 | Mass of body 2 |
| `m3` | Mass 3 | 0.1–5.0 (0.1) | 1.0 | Mass of body 3 |
| `softening` | Softening | 0.01–0.3 (0.01) | 0.05 | Plummer softening length `ε` in the force denominator |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Multiplier on simulation time per frame |
| `trail_length` | Trail Length | 20–1200 (20) | 400 | Maximum trail points per body |
| `seed` | Seed | 1.0–9999.0 (1.0) | 1337.0 | Stored seed; resetting re-initializes (deterministic) |

**Presets** (each sets `mass = [1, 1, 1]` then loads initial conditions; `burrau` overrides masses to `[3, 4, 5]`):
- `figure_eight` — Figure-Eight Choreography: classic Chenciner–Montgomery orbit (`r_1,2 = ∓(0.970, −0.243)`, `r_3 = 0`, `v_1,2 = (0.466, 0.432)`, `v_3 = (−0.932, −0.865)`).
- `lagrange` — Lagrange Triangle: equilateral triangle of radius 1 rotating at angular rate 0.5.
- `chaotic` — Chaotic Scattering: asymmetric three-body setup with moderate initial velocities.
- `hierarchical` — Hierarchical Binary: close pair at `(±1, 0)` with velocities `(0, ±0.6)` and a distant third body at `(0, 3)` with `(−0.45, 0)`.
- `burrau` — Pythagorean Problem: Burrau's 3–4–5 mass configuration at `(1, 3)`, `(−2, −1)`, `(1, −1)` from rest.

## 4. Metrics & How to Read Them
- **Energy** (primary): total mechanical energy `E` divided by `|E₀|` recorded at reset, so it starts at `±1.0` (sign follows the sign of `E₀`). In an unsoftened conservative system it should remain constant; slow drift indicates numerical error or a live mass/`G`/`softening` change (which does not recompute `E₀` until reset).
- **Steps**: number of simulation frames stepped since reset.

## 5. Guided Experiments
1. **Periodic choreography.** Start from `figure_eight` with `time_scale = 1.0`. Let it run several full cycles and check that **Energy** stays near its initial `±1.0` value. Then click slightly off-center to kick Body 1. *Question:* After the impulse, how quickly does the symmetric figure-eight break into chaotic motion?
2. **Softening and close encounters.** Select `burrau` (masses 3, 4, 5) and watch the close three-body encounter. Repeat with `softening = 0.01` and `0.2`. *Question:* How does stronger softening change the closest-approach trajectories and energy conservation?
3. **Hierarchical stability.** Select `hierarchical` and observe the tight binary pair and the outer body's wide orbit. Try lowering `m3` or raising `g` slightly. *Question:* At what coupling does the outer body destabilize the inner binary?

## 6. Model Limitations
This simulation is currently a stub (`three_body.rs` notes "stub to be expanded"). Integration uses fixed-step semi-implicit Euler with `h ≤ 0.005`, so close encounters without sufficient softening can accumulate energy drift or allow near-singular passes. The system is strictly 2D planar (no out-of-plane motion or collisions), bodies are point masses with no spin or tidal effects, and `seed` has no effect on deterministic dynamics. Changing `m1`–`m3`, `g`, or `softening` live does not re-normalize `energy0` until the next reset.
