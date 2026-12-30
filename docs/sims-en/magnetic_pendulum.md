# Magnetic Pendulum Chaos

**Category:** Chaos · **ID:** `magnetic_pendulum` · **Default colormap:** `copper`

## 1. What You See on Screen

A pale-yellow bob moves in a 2D plane above colored magnets (red M1, green M2, blue M3; or two magnets arranged vertically) and leaves a golden-yellow fading trail of its path. The plane is scaled so `x, y ∈ [−1.5, 1.5]` roughly fills the canvas, with the origin at screen center. When **Show Basins** is enabled, a `24 × 18` grid of translucent colored dots fills the background, showing which magnet each initial position eventually falls toward — producing a fractal basin-boundary map. Dragging the bob relocates it and flings it with pointer velocity.

## 2. Physical and Mathematical Mechanism

The bob obeys a damped, nonlinearly coupled 2D equation of motion (dimensionless units):

```
a = −k·pull·r − c·v + Σ s·(m_i − r) / (|m_i − r|² + ε²)^(3/2)
```

where `r` and `v` are position and velocity, `k = pull` (`gravity_pull`) is the central harmonic restoring coefficient, `c = damping` is the drag coefficient, `s = magnet_strength`, and `ε² = 0.015` softens the singularity at each magnet core.

- **Magnets:** with three magnets (default), they sit on a circle of radius `magnet_radius` at angles `π/2`, `π/2 + 2π/3`, `π/2 + 4π/3` (top, lower-left, lower-right). In `two_magnets` mode they sit at `(0, +magnet_radius)` and `(0, −magnet_radius)`.
- **Driven swirl:** in the `driven_swirl` preset, a time-dependent rotational forcing `s(t) = 0.9·sin(1.8t)` adds `(−y·s, +x·s)` to the acceleration, continually stirring the bob.
- **Integration:** classical RK4 with adaptive substepping `sub = clamp(ceil(dt·time_scale / 0.004), 1, 8)` substeps per frame; each substep appends the position to a bounded trail queue of length `trail_length`.
- **Basin map:** for each of `432` cell centers over `[−1.5, 1.5] × [−1.125, 1.125]`, the simulator starts at rest and runs 90 explicit Euler steps (`dt = 0.02`) under the current parameters, coloring the cell by the nearest magnet at the end. Because basins are computed once per reset/parameter toggle, changing parameters without resetting keeps the old basin map until recomputed.

## 3. Controls and Presets

| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `magnet_strength` | Magnet Strength | 0.5–12.0 / 0.1 | 4.0 | Attractive force prefactor `s` for each magnet |
| `magnet_radius` | Magnet Radius | 0.2–1.2 / 0.02 | 0.7 | Distance of magnets from the origin |
| `damping` | Damping | 0–1.0 / 0.01 | 0.12 | Linear velocity drag `c` |
| `gravity_pull` | Gravity Pull | 0–2.0 / 0.02 | 0.35 | Central harmonic restoring pull `k` toward origin |
| `initial_x` | Initial X | −1.2–1.2 / 0.01 | 0.08 | Bob starting x-coordinate (applied on reset) |
| `initial_y` | Initial Y | −1.2–1.2 / 0.01 | 0.0 | Bob starting y-coordinate (applied on reset) |
| `trail_length` | Trail Length | 50–1000 / 10 | 320 | Maximum number of trail points stored |
| `time_scale` | Time Scale | 0.1–3.0 / 0.05 | 1.0 | Multiplier on per-frame elapsed time |
| `show_basins` | Show Basins | Toggle | `false` | Draws the 432-cell fractal basin map |
| `seed` | Seed | 0–9999 / 1 | 1337 | Stored seed (dynamics are deterministic) |

**Presets:**
- `three_magnets` — **Three Magnets:** `s 4.0, radius 0.7, damping 0.12, pull 0.35, start (0.08, 0.0)`, trail `320`; three magnets in a triangle.
- `fractal_basins` — **Fractal Basins:** `s 5.0, radius 0.7, damping 0.02, pull 0.3, start (0.05, 0.02)`, trail `500`, basins shown; low damping reveals intricate basin boundaries.
- `two_magnets` — **Two Magnets:** `s 4.5, radius 0.65, damping 0.14, pull 0.35, start (0.12, 0.0)`, trail `320`; magnets at `(0, ±0.65)`.
- `driven_swirl` — **Driven Swirl:** `s 3.5, radius 0.75, damping 0.06, pull 0.25, start (0.3, 0.0)`, trail `400`, `time_scale 1.2`, swirl drive active.
- `chaotic_swarm` — **Chaotic Swarm:** `s 6.0, radius 0.7, damping 0.02, pull 0.35, start (0.01, 0.0)`, trail `600`; near-undamped three-magnet chaos.

## 4. Metrics and How to Read Them

- **Speed:** `|v|` of the bob; spikes as it whips past a magnet and drops as damping removes energy.
- **Energy:** `½|v|² + ½·pull·|r|² − Σ s / √(|m_i − r|² + ε²)`, combining kinetic, harmonic, and softened magnetic potential energies. With `damping > 0` it decreases monotonically on average; near zero damping it is nearly conserved between driven events.
- **Nearest Magnet / Distance:** index (`M1`–`M3`) and Euclidean distance to the closest magnet; distance near `magnet_radius` means the bob is settling onto a magnet.
- **Trail:** current number of stored trail points (saturates at `trail_length`).
- **Steps:** cumulative RK4 substeps.

## 5. Guided Experiments

1. **Sensitive dependence on initial conditions.** Load `chaotic_swarm`, note the final magnet and trail, then change `initial_x` from `0.01` to `0.015` and press reset. *Question: do the two trajectories diverge and fall to different magnets, and what does `show_basins` predict about those two points?*
2. **Fractal basin boundaries.** Load `fractal_basins` (`show_basins` on) and reduce `magnet_strength` toward `2.0` or raise `damping` to `0.3`, toggling `show_basins` off/on to recompute the map. *Question: how do the colored basin regions change as damping increases or magnetic pull weakens?*
3. **Energy and settling.** Load `three_magnets`, set `damping = 0.45` and `initial_y = 0.12`, and watch `Energy`, `Distance`, and `Speed` as it relaxes. *Question: which magnet captures the bob, and does `Energy` approach a constant well depth?*

## 6. Model Limitations

The magnetic force is an artificial softened inverse-cube law (`ε² = 0.015`) rather than a physical dipole field, and `gravity_pull` is a planar harmonic spring, not true gravitational potential from a pivot. The basin map is low-resolution (`24 × 18`), integrated with coarse Euler steps at `t = 0`, and not recomputed automatically when parameters change. The `seed` control does not influence any dynamics or basin generation.
