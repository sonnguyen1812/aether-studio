# N-Body Gravity

**ID:** `nbody` · **Category:** Gravity · **Default colormap:** `copper`

Simulate 2D self-gravitating systems of 3 to 600 point masses—from resonant three-body choreographies and planetary systems to colliding galaxies and collapsing star clusters.

## 1. What You See on Screen

- **Bodies:** Circular particles in six muted star colors (`STAR_COLORS`), each with a soft halo and solid core sized from physical `radius`, viewport scale `min(w/700, h/520) * cam_zoom`, and a `1.2` px minimum.
- **Trails:** When `trail_length > 0`, each body leaves a fading polyline of its last `trail_length` integration-step positions, rendered from alpha `0.06` (oldest) to `0.28` (newest).
- **Velocity vectors:** When `show_vectors` is enabled, a thin blue-gray arrow of length `0.18 * v * scale` shows each body's instantaneous velocity.
- **Camera:** Dragging pans `(cam_x, cam_y)`. The mouse wheel zooms `cam_zoom` within `[0.85, 3.0]`, while the `zoom` slider spans `[0.4, 3.0]`. Resetting restores centered pan and zoom `1.0`.

## 2. Physical and Mathematical Model

The acceleration of body $i$ is a softened Newtonian sum:

$$a_i = \sum_{j \neq i} G m_j \frac{\mathbf{r}_j - \mathbf{r}_i}{\left(|\mathbf{r}_j - \mathbf{r}_i|^2 + \varepsilon^2\right)^{3/2}}$$

- **Softening (`softening`):** A Plummer length $\varepsilon$ regularizes close encounters so accelerations never diverge, with no hard collisions or mergers.
- **Force evaluation:**
  - **Direct summation ($N \le 32$):** Exact $O(N^2)$ pairwise loop exploiting Newton's third law.
  - **Barnes–Hut quadtree ($N > 32$):** The bounding square (expanded by 5%, max depth 28) is split into quadrants storing total mass and center of mass (COM). A cell is treated as a single point mass when its width $w$ satisfies $w^2 < \theta^2 r^2$ ($w/r < \theta$, $r$ = distance to cell COM); otherwise its four children are traversed iteratively, reducing cost to $O(N \log N)$.
- **Integration:** Symplectic **kick–drift–kick leapfrog** with effective step $\Delta t = \text{dt} \times \text{time\_scale}$:
  1. Half-kick: $\mathbf{v} \leftarrow \mathbf{v} + \frac{\Delta t}{2}\mathbf{a}$
  2. Drift: $\mathbf{r} \leftarrow \mathbf{r} + \mathbf{v}\Delta t$
  3. Recompute $\mathbf{a}$ from the new positions
  4. Half-kick: $\mathbf{v} \leftarrow \mathbf{v} + \frac{\Delta t}{2}\mathbf{a}$
  Time-reversibility and symplecticity keep energy error bounded at small $\Delta t$.
- **Diagnostics:** Recomputed every 6 steps (and on reset) with exact $O(N^2)$ pairwise potential energy:
  - $K = \sum \frac{1}{2} m_i |\mathbf{v}_i|^2$, $U = -\sum_{i<j} \frac{G m_i m_j}{\sqrt{|\mathbf{r}_j - \mathbf{r}_i|^2 + \varepsilon^2}}$, $E = K + U$.
  - Virial ratio $2K/|U|$, COM drift from initial COM, and total momentum $|\sum m_i \mathbf{v}_i|$.

## 3. Controls and Presets

### Controls

| Key | Label | Range / Type | Step | Default | Effect |
| --- | --- | --- | --- | --- | --- |
| `preset` | Scenario | select (8 options) | — | `galaxy_collision` | Switches scenario and calls `reset()`. |
| `count` | Bodies | `3.0–600.0` | `1.0` | `260.0` | Target body count (clamped `3–600`); calls `reset()`. |
| `gravity` | Gravity G | `0.1–5.0` | `0.05` | `1.0` | Gravitational constant $G$ (live). |
| `softening` | Softening ε | `0.01–2.0` | `0.01` | `0.25` | Plummer softening length $\varepsilon$ (live). |
| `theta` | Barnes-Hut θ | `0.1–1.2` | `0.05` | `0.55` | Opening criterion $\theta$ for $N > 32$ (live). |
| `dt` | Time Step | `0.001–0.04` | `0.001` | `0.008` | Base integration step (live). |
| `time_scale` | Speed | `0.1–4.0` | `0.1` | `1.0` | Multiplier on `dt` (live). |
| `trail_length` | Trail Length | `0.0–160.0` | `5.0` | `45.0` | Trail points per body; `0` disables trails. |
| `show_vectors` | Velocity Vectors | toggle | — | `false` | Draws velocity arrows. |
| `seed` | Seed | `1.0–9999.0` | `1.0` | `1337.0` | RNG seed for initial conditions; calls `reset()`. |
| `zoom` | Zoom | `0.4–3.0` | `0.05` | `1.0` | Camera zoom factor. |

### Presets

| Preset ID | Name | Overrides (`count`, `ε`, `dt`, `trail`) | Initial configuration |
| --- | --- | --- | --- |
| `galaxy_collision` | Galaxy Collision | `260`, `0.25`, `0.008`, `45` | Two 600-mass cores at `(-140, -35)` and `(140, 35)` with opposite bulk velocities and counter-rotating elliptical disks (net momentum zeroed). |
| `solar_system` | Solar System | `60`, `0.15`, `0.008`, `80` | Central sun (`2400`), `max(count/6, 4)` circular-orbit planets, and up to `min(count/8, 30)` moons (`0.05`). |
| `figure_eight` | Figure-8 Three-Body | `—`, `0.1`, `0.004`, `140` | Three unit masses on the scaled Chenciner–Montgomery figure-8 choreography (always 3 bodies). |
| `binary_planets` | Binary Star Disk | `180`, `0.2`, `0.008`, `40` | Circular binary stars (`900`, `700`, sep `70`) with `max(count-2, 10)` disk particles (`r = 120–330`). |
| `cluster` | Cluster Collapse | `220`, `0.4`, `0.008`, `30` | Cold collapse: `count` bodies in a disk (`r ≤ 230`) with small random velocities `[-6, 6]`. |
| `plummer_cluster` | Plummer Cluster | `240`, `0.3`, `0.008`, `35` | `max(count, 10)` bodies from a Plummer profile (`a = 80`, capped at `360`) with rotation and radial scatter `±0.3 vc`. |
| `galactic_merger` | Galactic Merger | `240`, `0.25`, `0.008`, `45` | Two disks (cores `420` and `380`) at `(-120, -25)` and `(120, 25)` moving with `(4, 9)` and `(-4, -9)`, with counter-rotating stars. |
| `three_body_chaos` | Three-Body Chaos | `3`, `0.1`, `0.004`, `140` | Three unequal masses (`120`, `85`, `55`) with asymmetric positions and velocities. |

## 4. Metrics and How to Read Them

| Metric | Definition | How to read it |
| --- | --- | --- |
| `Bodies` | `bodies.len()` | Active body count (fixed at 3 for `figure_eight` and `three_body_chaos`). |
| `Kinetic E` | $K = \sum \frac{1}{2} m_i v_i^2$ | Total kinetic energy. |
| `Potential E` | $U = -\sum_{i<j} G m_i m_j / \sqrt{r_{ij}^2 + \varepsilon^2}$ | Exact pairwise softened potential energy (always $O(N^2)$). |
| `Total E` | $E = K + U$ | Total mechanical energy. |
| `Energy Drift` | $(E - E_0) / |E_0| \times 100\%$ | Primary metric. Near `0%` for accurate symplectic steps; grows with large `dt`, high `theta`, or close passages. |
| `Virial Ratio` | $2K / |U|$ | Equilibrium check for bound systems; steady near `1.0` in dynamical equilibrium. |
| `COM Drift` | $|\mathbf{r}_{\text{COM}} - \mathbf{r}_{\text{COM},0}|$ | Stays near `0` when net momentum is zero; non-zero momentum causes linear drift. |
| `Momentum` | $|\sum m_i \mathbf{v}_i|$ | Total linear momentum magnitude; conserved in isolated systems. |
| `Steps` | `step_count` | Leapfrog steps completed. |

## 5. Guided Experiments

1. **Symplectic stability and time step (`figure_eight`):**
   - Select `figure_eight` (`dt = 0.004`, `trail_length = 140`) and observe the closed figure-8 trails and small `Energy Drift`.
   - Raise `dt` to `0.02` or `0.04` and watch `Energy Drift` grow as the orbit precesses and eventually breaks apart.
   - **Question:** Why does leapfrog bound energy error at small $\Delta t$, and why does breaking the choreography at large $\Delta t$ reflect truncation error rather than loss of symplecticity?

2. **Barnes–Hut accuracy vs. speed (`galactic_merger`):**
   - Select `galactic_merger` (`count = 240`, quadtree active) and compare `theta = 0.2` against `theta = 1.2`, watching `Energy Drift` and `Virial Ratio`.
   - Lower `count` to `30` to cross the $N \le 32$ threshold and switch to exact direct summation.
   - **Question:** How does increasing $\theta$ trade force accuracy for speed, and why does `Energy Drift` combine integrator error with tree-approximation error for $N > 32$?

3. **Cold collapse vs. Plummer cluster (virial equilibrium):**
   - Run `cluster` (`count = 220`, `ε = 0.4`) and watch `Potential E` and `Virial Ratio` as bodies fall inward and relax.
   - Switch to `plummer_cluster` (`count = 240`, `ε = 0.3`) and compare initial `Virial Ratio`, `COM Drift`, and `Momentum`.
   - **Question:** How does velocity structure separate cold collapse from a quasi-equilibrium cluster, and why does `galactic_merger` show slight `COM Drift` while `galaxy_collision` keeps it near zero?

## 6. Model Limitations

- **Strictly 2D:** Motion is confined to the $(x, y)$ plane with no vertical structure or out-of-plane angular momentum.
- **No collisions or accretion:** Bodies pass through one another; `softening` only smooths forces and rendered radii are visual only.
- **Pure gravity:** No gas pressure, radiation, friction, dark-matter halo, or relativistic effects are included.
- **Fixed internal step:** `step(_dt)` ignores the host frame delta time and advances by `dt * time_scale` per call, so speed varies with frame rate.
- **Quadratic diagnostics:** `compute_energy()` and momentum/COM diagnostics are exact $O(N^2)$ loops run every 6 steps regardless of Barnes–Hut.
- **Approximate forces for $N > 32$:** Barnes–Hut introduces θ-dependent force error and minor momentum non-conservation.
- **Live resets and edge cases:** Changing `preset`, `count`, or `seed` calls `reset()` (resetting camera too); changing `gravity` live does not recompute preset orbital speeds, and `figure_eight` / `three_body_chaos` always spawn 3 bodies regardless of `count`.
