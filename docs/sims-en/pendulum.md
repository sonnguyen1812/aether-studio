# Double Pendulum Chaos

- **Simulation ID:** `pendulum`
- **Category:** Chaos
- **Primary metric:** Max Divergence (m)
- **Default colormap:** `copper`

## What You See on Screen

A planar double pendulum hangs from a pivot at the center of a dark slate viewport, framed by two faint reach rings (radii `l₁` and `l₁ + l₂`) and orthogonal axes. Two warm ivory rods connect the central pivot to a copper first bob (`m₁`) and a glowing amber second bob (`m₂`). A fading, glowing trail traces the trajectory of the second bob up to `trail_length` samples.

When ghost pendulums are enabled, up to seven semi-transparent copies in distinct colors start from nearly the same configuration and evolve alongside the primary pendulum, each with its own trail. In the lower-right corner, a phase-space inset plots the second pendulum's `(θ₂, ω₂)` trajectory — horizontal `θ₂ ∈ [−π, π]`, vertical `ω₂` auto-scaled to `±1.08 max|ω₂|` (minimum `±6 rad/s`) — for both the primary and ghosts.

**Pointer interaction:** Press and drag more than 4 px near either bob to reposition it (dragging sets the corresponding angle toward the pointer, zeros both angular velocities, clears trails, respawns ghosts, and resets time and energy baseline; drag near bob 1 edits `θ₁`, drag near bob 2 edits `θ₂`). Click without dragging to reset the current preset.

## Physical and Mathematical Mechanism

The state vector is `[θ₁, θ₂, ω₁, ω₂]`, where angles are measured from the downward vertical (`θ = 0` straight down, positive `θ` to the right in `x = l sin θ, y = −l cos θ`). The Lagrangian equations of motion form a coupled 2×2 mass-matrix system whose first row is:

```
(m₁+m₂)l₁²θ̈₁ + m₂l₁l₂ cos(θ₁−θ₂)θ̈₂ = −m₂l₁l₂θ̇₂² sin(θ₁−θ₂) − (m₁+m₂)g l₁ sin θ₁
```

and whose second row is:

```
m₂l₁l₂ cos(θ₁−θ₂)θ̈₁ + m₂l₂²θ̈₂ = m₂l₁l₂θ̇₁² sin(θ₁−θ₂) − m₂g l₂ sin θ₂
```

Linear viscous damping adds `−c·a₁₁·ω₁` and `−c·a₂₂·ω₂` to the right-hand sides, where `a₁₁ = (m₁+m₂)l₁²`, `a₂₂ = m₂l₂²`, `a₁₂ = m₂l₁l₂ cos(θ₁−θ₂)`, and `c = damping`. Each evaluation solves the system with Cramer's rule (`det = a₁₁a₂₂ − a₁₂²`) to obtain `α₁, α₂`.

Time integration uses fourth-order Runge–Kutta (RK4). Each frame's `dt` is clamped to `[0, 0.05] s` and split into `1–16` equal substeps so `h ≤ 0.004 s`. Ghost pendulums are spawned deterministically from a seeded RNG (`seed = 1337` if unset) by perturbing each initial state component by `±ε` (`ε = perturbation`, `1e-4` or `1e-3`), with alternating signs and randomized weights on `θ₁, θ₂, ω₁, ω₂`. Trails and phase samples are recorded once per frame, not per substep.

## Controls

| Key | Label | Type / Range | Step | Default |
| --- | --- | --- | --- | --- |
| `preset` | Preset | select (5 presets) | — | `classic` |
| `m1` | Mass m₁ | `0.2–5.0 kg` | `0.1` | `1.0 kg` |
| `m2` | Mass m₂ | `0.2–5.0 kg` | `0.1` | `1.0 kg` |
| `l1` | Length l₁ | `0.3–2.0 m` | `0.05` | `1.0 m` |
| `l2` | Length l₂ | `0.3–2.0 m` | `0.05` | `1.0 m` |
| `gravity` | Gravity g | `0.5–20.0 m/s²` | `0.1` | `9.81 m/s²` |
| `damping` | Damping | `0.0–2.0 1/s` | `0.01` | `0.0 1/s` |
| `trail_length` | Trail Length | `0–600` | `10` | `260` |
| `sensitivity_ghosts` | Ghost Pendulums | `0–7` | `1` | `1` |

Changing `m1`, `m2`, `l1`, `l2`, or `gravity` refreshes the energy baseline without resetting the motion. Changing `trail_length` trims active trails immediately. Changing `sensitivity_ghosts` triggers a full reset. Changing `damping` does not refresh the energy baseline.

### Presets

All presets set `g = 9.81 m/s²`, `damping = 0.0 1/s`, and reset the simulation.

| ID | Name | Parameters & Initial State `[θ₁, θ₂, ω₁, ω₂]` | Ghosts / Perturbation | Trail |
| --- | --- | --- | --- | --- |
| `classic` | Classic Chaotic | `m₁=m₂=1.0 kg`, `l₁=l₂=1.0 m`, `[2.0, 2.5, 0, 0]` | 1 / `1e-4` | 260 |
| `near_periodic` | Near-Periodic | `m₁=1.2, m₂=0.8 kg`, `l₁=1.0, l₂=0.85 m`, `[0.28, 0.34, 0, 0]` | 1 / `1e-4` | 360 |
| `high_energy` | High Energy | `m₁=1.0, m₂=1.3 kg`, `l₁=0.95, l₂=0.85 m`, `[2.7, 2.3, 3.2, −2.8]` | 2 / `1e-4` | 300 |
| `sensitivity` | Coupled Pair / Sensitivity | `m₁=m₂=1.0 kg`, `l₁=l₂=1.0 m`, `[2.0, 2.5, 0, 0]` | 4 / `1e-4` | 240 |
| `swarm` | Swarm of 5 | `m₁=m₂=1.0 kg`, `l₁=l₂=1.0 m`, `[2.0, 2.5, 0, 0]` | 4 / `1e-3` | 200 |

## Metrics

- **Total Energy (`J`):** Mechanical energy of the primary pendulum with zero potential at the pivot: `T = ½(m₁+m₂)l₁²ω₁² + ½m₂l₂²ω₂² + m₂l₁l₂ω₁ω₂ cos(θ₁−θ₂)` and `V = −(m₁+m₂)g l₁ cos θ₁ − m₂g l₂ cos θ₂`.
- **Energy Drift (`%`):** Relative deviation `(E − E₀) / scale × 100%`, where `scale = max(|E₀|, (m₁+m₂)g l₁ · 10⁻³, 10⁻⁹)`. Near `0%` for an undamped RK4 run; negative under `damping > 0`.
- **Max Divergence (`m`, primary):** Maximum Euclidean distance between the primary second bob and any ghost's second bob; displays `—` when `sensitivity_ghosts = 0`.
- **Lyapunov λ (`s⁻¹`):** Finite-time separation rate `ln((d_max + 10⁻¹²)/(d₀ + 10⁻¹²)) / t` for `t > 0.05 s` (where `d₀` is the initial max bob-2 separation at reset/drag), else `0.00`. Displays `—` with no ghosts.
- **Pendulums:** Total simulated pendulums (`1 + ghosts`).
- **Time (`s`):** Elapsed simulated time since reset or last drag.

## Guided Experiments

1. **Exponential sensitivity (`classic` vs `swarm`):** Start with `classic` (`ε = 1e-4`, 1 ghost) and watch the two second bobs stay visually overlapped for the first few seconds before abruptly separating; `Max Divergence` rises from `~1e-4 m` and `Lyapunov λ` climbs to a positive value. Switch to `swarm` (`ε = 1e-3`, 4 ghosts, 5 pendulums total) and observe faster macroscopic separation and distinct branches in the `(θ₂, ω₂)` inset. *Question:* How much earlier does visible divergence occur when `ε` increases tenfold, and why does `λ` remain roughly comparable once `t > 0.05 s`?
2. **Energy conservation and damping (`classic`):** Run `classic` with `damping = 0.0` and watch `Energy Drift` hover near `0%` while the trajectory is chaotic. Raise `damping` to `0.30 1/s` and observe `Total Energy` decay and `Energy Drift` turn steadily negative as both bobs spiral down to `θ₁ = θ₂ = 0`. *Question:* Once damping damps the pendulum toward rest, what happens to `Max Divergence` and `Lyapunov λ`?
3. **Near-integrable vs. tumbling motion (`near_periodic` vs `high_energy`):** Load `near_periodic` (`θ₁ = 0.28, θ₂ = 0.34`) and observe compact, regular-looking loops in the phase inset with slow ghost drift. Compare with `high_energy` (`ω₁ = 3.2, ω₂ = −2.8`), where the bobs swing through full revolutions, `ω₂` spans a much wider vertical band, and ghosts diverge within seconds. *Question:* Why does `near_periodic` look almost periodic at first, yet its ghost still separates over time?

## Model Limitations

- **Idealized planar dynamics:** Point masses on massless rigid rods; no rod inertia, joint friction, pivot friction, air drag, or out-of-plane motion.
- **Fixed-step RK4:** Substep size is capped at `4 ms` with at most 16 substeps per frame; no adaptive or symplectic integrator, so long runs can accumulate small energy drift and discretization itself perturbs trajectories.
- **Finite-time λ estimate:** Computed from a single initial divergence `d₀` without periodic renormalization; once `Max Divergence` saturates near the pendulum's reach scale, `λ` decays as `ln(d_sat/d₀)/t`.
- **Subsampled trails and partial phase view:** Trails record once per frame, and the inset shows only `(θ₂ mod 2π, ω₂)` rather than the full 4D phase space.
