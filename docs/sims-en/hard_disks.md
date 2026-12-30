# Hard-Disk Molecular Dynamics

**Category:** Statistical · **Preset metric:** Temperature (`⟨v²⟩/2`) · **Default colormap:** copper

## What You See on Screen

A 2D rectangular box on a dark stage containing up to 300 moving hard disks. Disks are colored by speed relative to `3√T`: slow disks are cyan, intermediate speeds are sage green, and fast disks are copper. In the bottom-right corner (when enabled), an inset displays a 24-bin cyan speed histogram overlaid with a parchment theoretical 2D Maxwell–Boltzmann curve.

In specific presets you also see:

- An oscillating copper **piston wall** on the right (`piston`).
- A staggered 4 × 5 array of fixed grey-blue **Lorentz scatterers** (`lorentz`).

Clicking or dragging inside the box applies a radial velocity impulse (up to `1.4`, falling linearly with distance within radius `0.18`) to nearby disks.

## Physical and Mathematical Mechanism

The simulation integrates 2D equal-mass hard disks with elastic collisions, a moving-wall boundary, and a velocity-rescaling thermostat:

```
m v' = m v + 2(v·n)n  (elastic),  T = ⟨v²⟩/2,  f(v) = (v/T) e^{−v²/2T}
```

Each frame is split into `SUBSTEPS = 4` steps over normalized domain `[0,1]²`:

1. **Drift:** advance `x += vx·h`, `y += vy·h`.
2. **Walls and scatterers:** reflect velocity off the left (`x = 0`), bottom (`y = 0`), top (`y = 1`), and right wall at `x = piston_x`. For an oscillating piston, `piston_x = clamp(0.75 + A·sin(phase), 0.45, 0.98)` with `phase += 1.2·h` and wall velocity `wall_u = 1.2·A·cos(phase)`; hitting disks reflect as `vx' = 2·wall_u − vx` when `vx > wall_u`. Fixed scatterers (radius `0.032`) reflect disks elastically along the contact normal.
3. **Disk–disk collisions:** pairs closer than `2r` are pushed apart equally and, if approaching (`rel = (v_i − v_j)·n > 0`), exchange normal velocity components (`v_i' = v_i − rel·n`, `v_j' = v_j + rel·n`).
4. **Thermostat:** setting `temperature` rescales all velocities by `√(T_target / T_current)` (or draws Gaussian velocities if `T ≈ 0`). Collisions themselves conserve kinetic energy.

The 2D Maxwell–Boltzmann speed density with unit mass is `f(v) = (v/T) exp(−v²/(2T))`.

## Controls and Presets

| Control | Meaning | Range (step) | Default |
|---|---|---|---|
| `particle_count` | Number of moving disks (resets) | 10–300 (10) | 120 |
| `radius` | Disk radius in box units (resets) | 0.008–0.04 (0.002) | 0.018 |
| `temperature` | Target temperature `T`; rescales velocities immediately | 0.1–5.0 (0.1) | 1.0 |
| `show_mb_curve` | Show speed histogram and MB curve inset | on/off | on |
| `time_scale` | Integration speed multiplier | 0.1–4.0 (0.1) | 1.0 |
| `seed` | RNG seed for placement and velocities (resets) | 1–9999 (1) | 1337 |
| `reset` | Re-initialize positions, velocities, and counters | button | — |

**Presets:**

- `gas_equilibrium` (*Gas Equilibrium*): 120 disks, `r = 0.018`, `T = 1.0`, closed box, no scatterers.
- `heating` (*Heating*): same as equilibrium but `T = 2.8`.
- `cooling` (*Cooling*): same as equilibrium but `T = 0.35`.
- `piston` (*Piston Compression*): 100 disks, `r = 0.016`, `T = 1.0`, oscillating right wall (`amplitude = 0.2`, starts at `x = 0.75`).
- `lorentz` (*Lorentz Gas*): 10 disks, `r = 0.012`, `T = 1.0`, fixed staggered scatterer lattice.

## Metrics and How to Read

- **Temperature** (primary): `T = ⟨v²⟩ / 2` across all disks; tracks instantaneous kinetic temperature.
- **Kinetic Energy**: total `0.5 · Σ v²`.
- **Pressure**: 2D ideal-gas estimate `N · T / A`, where box area `A = max(piston_x − 0.02, 0.1) · 0.96`.
- **Collisions**: cumulative wall, piston, scatterer, and disk–disk collision count.
- **Mean Speed**: average speed `⟨|v|⟩`; for 2D MB at temperature `T`, theory gives `√(πT/2)` (≈ 1.253 at `T = 1`).

## Guided Experiments

1. **Equilibrium speed distribution** — Run `gas_equilibrium` for several seconds with the inset visible. *Observe:* the cyan histogram fills the parchment MB curve and `Mean Speed` fluctuates around 1.25. Then load `heating` (`T = 2.8`) and `cooling` (`T = 0.35`). *Question:* How do the curve peak position (`√T`) and width change with temperature, and how does `Pressure` scale with `T`?
2. **Piston compression** — Load `piston` (`amplitude = 0.2`, 100 disks) and watch the orange piston oscillate. *Observe:* disks bounce off the moving wall, `Pressure` oscillates with box area, and `Collisions` climbs rapidly. *Question:* When does the moving wall inject vs. extract kinetic energy, and how does `Temperature` drift without a continuous thermostat?
3. **Lorentz billiard and pointer stirring** — Load `lorentz` (10 disks among fixed scatterers) and click/drag to stir disks. *Observe:* disks scatter elastically off fixed obstacles without disk–disk thermalization, and `Mean Speed` stays close to its initial value. *Question:* Why is a single moving disk's speed distribution not guaranteed to settle to the full MB curve in a Lorentz gas, and what changes if you raise `particle_count`?

## Model Limitations

- The thermostat is applied only when `temperature` or `reset` is set; there is no continuous thermostat during integration, so moving walls and pointer impulses change `T` freely.
- Only equal-mass elastic collisions are modeled; pair collision resolution is positional with fixed substeps, so very high densities or speeds can introduce small energy/overlap artifacts.
- `Pressure` uses the 2D ideal-gas law `N·T/A` and ignores excluded-volume (finite-radius) corrections.
