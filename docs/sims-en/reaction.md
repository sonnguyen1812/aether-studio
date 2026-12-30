# Reaction-Diffusion (`reaction`)

**Category:** Patterns · **Default colormap:** `copper`

> Gray-Scott, FitzHugh-Nagumo, Brusselator, and Barkley excitable media forming coral, mitosis, maze, solitons, and spiral waves. Left-drag paints/excites; right-drag draws pacing barriers.

## 1. What You See on Screen

A 2D grid with its longest side fixed at 180 cells (shorter side 32–180 cells matching viewport aspect) and periodic (toroidal) boundaries, rendered through the active colormap in one of four visualization modes (`b`, `u`, `diff`, or `activity`).

- Under **Gray-Scott** and **Brusselator**, chemical patches grow, split, branch, or stabilize into coral, mitosis, maze, spots, or travelling solitons.
- Under **FitzHugh-Nagumo** and **Barkley**, an initialized broken wavefront curls into self-sustaining spiral waves (scroll waves) across an excitable resting medium.

## 2. Physical & Mathematical Mechanism

All four models couple two scalar fields `u(x, y)` and `v(x, y)` via reaction kinetics and diffusion, integrated by explicit forward Euler (`dt = 1` per substep) with the 5-point finite-difference Laplacian `lap(x) = N + S + E + W - 4x`. Every substep clamps updated values to the model bounds and records `activity = |u_new - u_old| + |v_new - v_old|`.

From `META.equation`:
`GS: u_t=Du*lap(u)-u*v^2+F(1-u), v_t=Dv*lap(v)+u*v^2-(F+k)v | FHN/Barkley: excitable spiral waves`

Exact update rules in code:

- **Gray-Scott (`gray_scott`, bounds `[0, 1.2]`):**
  `u_t = Du*lap(u) - u*v^2 + F*(1 - u)`, `v_t = Dv*lap(v) + u*v^2 - (F + k)*v`
- **FitzHugh-Nagumo (`fitzhugh_nagumo`, bounds `[-2.5, 2.5]`):**
  `a = 0.12 + 1.2*(F - 0.005)`, `eps = 0.08 + 2.0*(k - 0.03)`, `I_ext = 0.35`
  `u_t = Du*lap(u) + u - u^3/3 - v + I_ext`, `v_t = 0.25*Dv*lap(v) + eps*(u + a - 0.7*v)`
- **Brusselator (`brusselator`, bounds `[0, 4.0]`):**
  `a = clamp(20*F, 0.6, 2.2)`, `b = clamp(45*k, 1.5, 3.4)`
  `u_t = Du*lap(u) + a - (b + 1)*u + u^2*v`, `v_t = Dv*lap(v) + b*u - u^2*v`
- **Barkley Excitable (`barkley`, bounds `[0, 1.2]`):**
  `a = 0.75`, `b = 0.02 + 0.5*(k - 0.03)`, `eps = 0.08`
  `u_t = Du*lap(u) + (1/eps)*u*(1 - u)*(u - (v + b)/a)`, `v_t = 0.25*Dv*lap(v) + u - v`
  (`F` is not used by Barkley.)

Rest states are `(1, 0)` for Gray-Scott, `(-1.2, -0.6)` for FitzHugh-Nagumo, `(1, 1)` for Brusselator, and `(0, 0)` for Barkley. On reset, Gray-Scott and Brusselator stamp a center blob plus six seeded blobs (RNG seeded from `seed ^ 0x5DEECE66D`); FitzHugh-Nagumo and Barkley call `init_spiral` to place an excited quadrant against a resting barrier.

## 3. Controls & Presets

| Key | Meaning | Range / Options | Default |
|---|---|---|---|
| `model` | Reaction-diffusion system (changing resets grid) | `gray_scott`, `fitzhugh_nagumo`, `brusselator`, `barkley` | `gray_scott` |
| `viz` | Displayed field | `b` (V), `u` (U), `diff` (U - V), `activity` (`|Δu| + |Δv|`) | `b` |
| `feed` | Feed `F` (Gray-Scott); maps to `a` in FHN/Brusselator; unused in Barkley | `0.005–0.12` (step `0.001`) | `0.0545` |
| `kill` | Kill `k` (Gray-Scott); maps to `eps` (FHN), `b` (Brusselator, Barkley) | `0.03–0.075` (step `0.0005`) | `0.062` |
| `diffusion_u` | Diffusion coefficient `Du` | `0.05–0.35` (step `0.005`) | `0.16` |
| `diffusion_v` | Diffusion coefficient `Dv` (multiplied by `0.25` in FHN/Barkley) | `0.02–0.2` (step `0.002`) | `0.08` |
| `steps_per_frame` | Euler substeps executed per frame | `1–12` (integer) | `4` |
| `brush_radius` | Paint/barrier radius in cells (mouse wheel also steps ±1) | `1–20` (integer) | `5` |
| `seed` | Random seed for initial blob layout (changing resets grid) | `0–9999` (integer) | `1337` |

**Pointer tools:** Left-drag stamps excited/seed values: `(0.25, 0.95)` in Gray-Scott/Brusselator, `(1.5, -0.2)` in FitzHugh-Nagumo, `(1.0, 0.0)` in Barkley. Right-drag stamps pacing barriers: rest state in Gray-Scott/Brusselator, `(-2.0, 1.5)` in FHN, `(0.0, 1.0)` in Barkley.

**Presets:**

- `spiral` (**Spiral Wave**): FitzHugh-Nagumo, `F=0.05`, `k=0.055`, `Du=0.18`, `Dv=0.04`; broken wavefront curls into a spiral.
- `scroll_pair` (**Scroll Pair**): Barkley, `k=0.062`, `Du=0.22`, `Dv=0.02`; dual broken fronts and circular barriers produce paired scroll waves.
- `coral` (**Coral**): Gray-Scott, `F=0.0545`, `k=0.062`, `Du=0.16`, `Dv=0.08`; branching coral growth.
- `mitosis` (**Mitosis**): Gray-Scott, `F=0.0367`, `k=0.0649`, `Du=0.16`, `Dv=0.08`; dividing cell-like blobs.
- `maze` (**Maze**): Gray-Scott, `F=0.029`, `k=0.057`, `Du=0.16`, `Dv=0.08`; labyrinthine stripes.
- `spots` (**Spots**): Gray-Scott, `F=0.03`, `k=0.062`, `Du=0.16`, `Dv=0.08`; stable isolated spots.
- `solitons` (**Solitons**): Gray-Scott, `F=0.014`, `k=0.045`, `Du=0.16`, `Dv=0.08`; sparse travelling soliton spots.

## 4. Metrics & How to Read Them

- **Model:** active system name.
- **V mass:** sum of `v` over all cells (also the primary metric); tracks total second-species mass as patterns grow or decay.
- **Peak V:** maximum `v` value; collapses toward rest when patterns extinguish.
- **Coverage:** percentage of cells with `v` above threshold (`0.15` Gray-Scott/Barkley, `0.1` FHN, `1.4` Brusselator); measures the active spatial fraction.
- **Feed F / Kill k:** active control values.
- **Steps:** cumulative Euler substeps executed.

## 5. Guided Experiments

1. **Bifurcation sweep (Coral to Spots):** Load `coral` and let it evolve for a few seconds, noting `Coverage` and `V mass`. Then set `feed = 0.03` (keeping `kill = 0.062`, `Du = 0.16`, `Dv = 0.08`). How does lowering `F` reshape the pattern and change `Coverage`?
2. **Pinning a spiral wave:** Load `spiral`, switch `viz` to `activity` to see the thin wavefront, then right-drag a short barrier across the rotating wave tip. Can you pin or break the spiral, and how do `Peak V` and `Coverage` respond?
3. **Diffusion-ratio control:** Load `mitosis` (`F = 0.0367`, `k = 0.0649`), lower `diffusion_v` from `0.08` to `0.03`, and raise `steps_per_frame` to `8`. How does the larger `Du / Dv` ratio alter spot splitting and `V mass` growth?

## 6. Model Limitations

- Forward Euler at unit step (`dt = 1`) with periodic wrapping and per-step clamping can saturate bounds or destabilize at extreme `Du`/`Dv` and reaction rates.
- `feed` and `kill` are heuristic reparameterizations across models (`F` is unused in Barkley, and `Dv` is scaled by `0.25` in FHN/Barkley).
- Grid resolution is capped at 180 cells on the longest axis and time advances in discrete substeps, so results are in grid units rather than calibrated physical units.
- Brushes overwrite cell values directly instead of injecting a smooth source, and only scalar fields (not flux or wave phase) are displayed.
