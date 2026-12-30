# Mass-Spring Cloth

**Category:** Mechanics · **Simulation ID:** `cloth` · **Default colormap:** `copper`

## 1. What You See on Screen

A rectangular `cols × rows` grid of point masses connected by three classes of springs fills the center 62% × 60% of the viewport: bright parchment **structural** springs (horizontal/vertical), translucent cyan **shear** springs (cell diagonals), and faint sage **bend** springs (two-cell skip links). Pinned nodes appear as copper dots; a grabbed node highlights as a larger parchment dot. Springs turn copper when approaching their tear limit and terracotta when strain exceeds 18% (or right after cutting). An optional sage floor line sits at `y = height - 28 px`, and an optional cyan sphere obstacle sits at `(0.5 W, 0.56 H)` with radius `max(0.16 min(W, H), 24) px`.

## 2. Physical and Mathematical Mechanism

The metadata equation is:

```text
x_{t+1} = 2x_t - x_{t-1} + a·Δt²;   F = -k(|p_j - p_i| - L₀) + P·n̂
```

- **Substepped Verlet integration:** Each frame clamps `dt` to `[1e-4, 0.05] s`, splits into `ceil(dt / 0.006)` substeps (1–8), and advances free nodes with damped Verlet velocity `v_t = (x_t - x_{t-1})·(1 - damping)` plus acceleration `a·h²`. Pinned nodes hold fixed.
- **Forces and accelerations (pixel units):**
  - Gravity: `ay = gravity · 900` px/s² downward (`+y`).
  - Wind: `ax = wind · (1 + gust)`, where `gust = (0.5 sin(2.1t) + 0.25 sin(5.3t)) · turbulence`, plus per-node x-jitter `12·turbulence·sin(3t + 0.35·(i mod cols))`.
  - Pressure: `pressure` both scales every spring's effective rest length by `rest_scale = clamp(1 + 0.10·pressure, 0.25, 2.5)` and adds a radial outward acceleration `4500·pressure` from the alive-node center of mass (`P·n̂` in 2D).
- **Constraint relaxation:** `iterations` Gauss–Seidel passes project each alive spring toward `L = s.rest · rest_scale`. If `tear_strength > 0` and `|d - L| / L > tear_strength`, the spring breaks permanently. Otherwise, pinned nodes carry inverse mass 0 and free nodes 1, and positions move by `diff · (stiffness / 2)` split by inverse-mass weights. All spring kinds use the same solver; `kind` only changes rendering.
- **Collisions:** Floor clamps `y` at `height - 28`, reflects with 45% bounce and 12% horizontal friction. Sphere obstacle projects nodes to its boundary retaining 30% velocity. Self-collision uses an 18 px spatial hash with 8 px separation, skipping grid neighbors within ±2 indices.

## 3. Controls and Presets

| Key | Label | Range / Options | Default | Effect |
| :--- | :--- | :--- | :--- | :--- |
| `cols` | Columns | 4–32 (step 1) | 16 | Grid width; changing resets cloth |
| `rows` | Rows | 4–32 (step 1) | 12 | Grid height; changing resets cloth |
| `stiffness` | Stiffness | 0.05–1.0 | 0.55 | Per-iteration correction factor `k/2` |
| `gravity` | Gravity g | 0.0–25.0 m/s² | 9.81 | Downward acceleration (`× 900` px/s²) |
| `wind` | Wind | -18.0–18.0 | 0.0 | Signed horizontal wind (`+` rightward) |
| `turbulence` | Wind Turbulence | 0.0–2.0 | 0.5 | Gust modulation and per-node jitter |
| `damping` | Damping | 0.0–0.4 | 0.03 | Verlet velocity damping per substep |
| `pressure` | Pressure / Inflate | -1.5–3.0 | 0.0 | Rest-length scaling and radial inflation force |
| `tear_strength` | Tear Strength | 0.0–6.0 | 0.0 | Strain threshold to snap springs (`0` = off) |
| `iterations` | Iterations | 1–12 (step 1) | 5 | Constraint solver passes per substep |
| `floor` | Floor Collision | toggle | off | Floor plane at `height - 28 px` |
| `obstacle` | Sphere Obstacle | toggle | off | Fixed circle at `(0.5 W, 0.56 H)` |
| `self_collide` | Self Collision | toggle | off | Spatial-hash node repulsion |
| `interaction` | Pointer Mode | `grab`, `cut`, `gust`, `inflate` | `grab` | Left-click tool (right-click always cuts) |

**Pointer tools:** `grab` pins the nearest node within 36 px to the cursor; `cut` severs alive springs whose midpoint is within 22 px; `gust` pushes radially outward (90 px, 1.5×) plus rightward wind; `inflate` puffs nodes outward (100 px, 2.2×). Mouse wheel adjusts `pressure` (±0.15) in `inflate` mode, otherwise `wind` (±0.6).

| Preset ID | Name | Key Configuration |
| :--- | :--- | :--- |
| `hanging_curtain` | Hanging Curtain | 16×14, k=0.60, g=9.81, damp=0.03, iter=5, top corners pinned |
| `flag_in_wind` | Flag in Wind | 20×12, k=0.50, g=6.0, wind=9.0, damp=0.025, iter=6, left edge pinned |
| `pinned_grid` | Pinned Grid | 16×12, k=0.70, g=9.81, wind=2.5, damp=0.05, iter=6, four corners pinned |
| `low_gravity` | Low Gravity | 14×12, k=0.45, g=1.6, wind=1.5, damp=0.015, iter=5, top corners pinned |
| `stiff_sheet` | Stiff Sheet | 18×14, k=0.95, g=12.0, wind=4.0, damp=0.08, tear=2.2, iter=10, top row pinned |
| `flag_in_storm` | Flag in Storm | 20×12, k=0.55, g=7.5, wind=15.0, turb=1.5, tear=1.6, iter=6, left edge pinned |
| `balloon_inflate` | Balloon Inflate | 18×14, k=0.70, g=0.4, turb=0.2, damp=0.06, pressure=1.6, iter=6, unpinned |
| `curtain_drop` | Curtain Drop | 18×14, k=0.55, g=12.0, wind=0.8, damp=0.02, iter=5, unpinned, floor on |
| `net_catch` | Net Catch | 20×14, k=0.85, g=14.0, turb=0.3, damp=0.06, tear=3.2, iter=8, 4 corners, floor on |
| `torn_strip` | Torn Strip | 10×22, k=0.45, g=11.0, wind=5.0, turb=0.9, tear=0.35, iter=5, top row pinned |

## 4. Metrics

Primary metric: **Kinetic Energy**.

| Metric | Meaning |
| :--- | :--- |
| `Nodes` | Total grid nodes (`cols × rows`) |
| `Springs` | Alive / total springs |
| `Broken Springs` | Springs torn by strain or cut by pointer |
| `Kinetic E` | `Σ 0.5(vx² + vy²)` over alive unpinned nodes (px²/s²) |
| `Max Speed` | Peak speed among alive unpinned nodes (px/s) |
| `Strain Ratio` | Max `|d - L_eff| / L_eff` across alive springs |
| `Center of Mass` | Mean `(x, y)` of alive nodes (px) |
| `Mean Depth` | Mean `y` of alive unpinned nodes (px, downward) |
| `Wind` / `Pressure` | Current signed wind and pressure values |

## 5. Guided Experiments

1. **Wind, edge strain, and tearing:** Load `flag_in_wind`, let it settle, then switch `wind` from `9` to `-9` and increase `turbulence` to `1.5`. Next, lower `tear_strength` from `0` to `0.35`. Watch `Strain Ratio` peak near the pinned left edge (copper/terracotta lines) and springs snap from the anchor outward. *Question:* Why do the highest-strain springs occur near the cantilever support rather than the free trailing edge?
2. **Solver convergence vs. stiffness:** Load `hanging_curtain`, record `Mean Depth` and `Strain Ratio` at `iterations = 5`, then test `iterations = 1` and `12` and `stiffness = 0.20` vs `0.95`. Observe how low iteration counts and low stiffness allow visible stretch and deeper sag. *Question:* How does `iterations` improve constraint convergence while `stiffness` changes each individual projection step?
3. **Pressure inflation and pointer forces:** Load `balloon_inflate` (`pressure = 1.6`, unpinned), select `Inflate / Pressure`, hold over the sheet to puff nodes outward, and scroll to vary `pressure` including negative values (down to `-1.5`). *Question:* Why does positive pressure produce a bounded equilibrium size rather than unbounded expansion?

## 6. Model Limitations

- **2D approximation:** "Pressure" is a 2D radial force from center of mass plus uniform rest-length scaling, not a true 3D normal/volume solver; the sheet cannot enclose a volume.
- **Pixel-scaled units & uniform mass:** Gravity uses `gravity × 900` px/s²; every node has unit mass and all spring kinds share one stiffness law.
- **Simple tearing:** Failure is an instantaneous strain threshold with no plasticity or energy-based crack propagation; broken springs never heal.
- **Approximate collisions:** Self-collision is a fixed-radius spatial hash skipping immediate ±2 grid neighbors; the sphere is fixed in position and size.
