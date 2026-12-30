# Orbital Resonances (Restricted 3-Body)

**Category:** Gravity · **Preset metric:** Mean Radius · **Default colormap:** copper

## What You See on Screen

A top-down orbital plane with the Sun at the center (yellow disc `[0.98, 0.8, 0.35]`, radius `5` px), a Jupiter-like planet on a circular orbit of radius `planet_radius` (orange disc `[0.95, 0.5, 0.3]`, radius `3.5` px), and up to `600` asteroids (light blue-grey discs radius `1.6` px) with fading blue-grey trails (`[0.45, 0.7, 0.85]`, alpha `0.3`, length `trail_length`). The scene uses `sc = min(width, height) · 0.16`, centered at `(width/2, height/2)` with y pointing up.

Watch for concentric rings, cleared Kirkwood gaps, a clump of Trojans trailing at `~60°` (L4), and scattered orbits flying outward. **Mouse:** left-clicking anywhere sets `planet_radius` to the pointer's distance from the center in world units spanning `±5` (clamped `1.5–4.0`) and resets the system.

## Physical and Mathematical Mechanism

The restricted three-body equation in `META` (`GM_sun = 1`):

```
r'' = −GM_sun r/r³ + GM_p[(r_p − r)/|r_p − r|³ − r_p/|r_p|³]
```

- **Planet:** advanced on an exact circular orbit each substep by rotating `(px, py)` through `ω · h` with `ω = 1 / sqrt(planet_radius³)`.
- **Asteroid integrator:** each frame sets `total = dt · time_scale · 0.6`, `h = min(total / 4, 0.02)`, and runs `4` kick-drift (semi-implicit Euler) substeps: `av += h · f`, then `a += h · av`.
- **Acceleration:** solar gravity `−r/r³` plus direct planetary gravity `GM_p (r_p − r)/|r_p − r|³` minus the indirect term `GM_p r_p / R_p³`; squared distances are floored at `1e-4` for softening.
- **Initialization:** asteroids start on circular prograde orbits at radius `r`, angle `θ`, with speed `v = 1/sqrt(r)`; the planet starts at `(R_p, 0)` with `v = (0, 1/sqrt(R_p))`.
- **Preset spreads (`u ∈ [0, 1]`):** `kirkwood` `r = 1.6 + 2.0u`; `trojan` `r = R_p(1 + 0.02(u − 0.5))`, `θ = 1.0472 ± 0.35 rad` (L4); `plutinos` `r = 3.9 ± 0.05`; `inner_belt` `r = 1.5 + 0.5u`; `scattered` `r = 2.0 + 3.5u`. Other presets use random `θ ∈ [0, 2π)`.

## Controls and Presets

| Control | Meaning | Range (step) | Default |
|---|---|---|---|
| `asteroids` | Number of asteroids (resets) | 50–600 (50) | 300 |
| `planet_mass` | Planet mass `GM_p` | 0.0005–0.01 (0.0005) | 0.001 |
| `planet_radius` | Planet orbital radius `R_p` (resets) | 1.5–4.0 (0.1) | 2.5 |
| `eccentricity` | "Asteroid Spread" (stored only; not used in stepping) | 0.0–0.25 (0.01) | 0.05 |
| `time_scale` | Time-speed multiplier | 0.1–3.0 (0.1) | 1.0 |
| `trail_length` | Trail points stored per asteroid | 0–120 (10) | 40 |
| `seed` | RNG seed for initial positions (resets) | 1–9999 (1) | 1337 |

**Presets:** `kirkwood` (Kirkwood Gaps), `trojan` (Trojan Clouds), `plutinos` (Plutinos 3:2), `inner_belt` (Inner Belt), `scattered` (Scattered Disk). Presets only change the initial distribution; other parameters persist.

## Metrics and How to Read

- **Mean Radius**: mean heliocentric radius `mean(sqrt(x² + y²))` across asteroids; tracks expansion or contraction of the belt.
- **Resonant Fraction**: fraction of asteroids whose orbital ratio `planet_radius / r` lies within `0.05` of `2.0` or `3.0`, or within `0.04` of `1.5` (2:1, 3:1, and 3:2 resonances).
- **Steps**: elapsed simulation steps.

## Guided Experiments

1. **Kirkwood gaps** — Run `kirkwood` with `asteroids = 600`, `trail_length = 80`, `time_scale = 3.0`. *Observe:* cleared bands appear near `r = R_p/2` (2:1) and `r = R_p/3` (3:1). *Question:* Why does repeated resonant kicks deplete those radii?
2. **Trojan clouds at L4** — Run `trojan`, compare `planet_mass = 0.0005` against `0.01`. *Observe:* a heavier planet confines the `60°` cloud more tightly until perturbations spread it. *Question:* How does libration around L4 depend on the planet-to-Sun mass ratio?
3. **Moving the planet** — On `plutinos` or `scattered`, click near radius `1.8` then near `3.8`. *Observe:* every resonance radius scales with `R_p`. *Question:* Where do the 3:2, 2:1, and 3:1 resonances move for each choice?

## Model Limitations

- The planet moves on a fixed circular orbit; `eccentricity` ("Asteroid Spread") is stored and displayed but never read by `reset()` or `step()`.
- Asteroids do not interact with each other and do not collide with the planet (point-mass gravity with `1e-4` softening), so collision-driven trapping and scattering are absent.
- Fixed kick-drift with `h ≤ 0.02` and `4` substeps accumulates integration drift over long runs and loses accuracy very close to the planet or Sun.
- In `metrics()`, a local `mean_semi` shadows `self.mean_semi` without assigning it, so `primary_metric()` currently always reports `0.0`; read `Mean Radius` from the metrics list instead.
