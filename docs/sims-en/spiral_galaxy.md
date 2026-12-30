# Spiral Galaxy Density Waves

## What You See on Screen
A rotating disk of up to 4,000 stars orbiting a warm glowing core on a copper-toned dark background. Stars trace trailing spiral arms and leave short orbital trails. Stars shift color and radius with a cyclic `age` phase—from blue-white young stars to warm orange old stars—and in the **M51 Interaction** preset a pale blue satellite perturber orbits the disk. Clicking or dragging on the canvas kicks nearby stars tangentially, disturbing the arms.

## Physical and Mathematical Mechanism
This is a 2D Lin–Shu density-wave model in a logarithmic galactic potential (`v_c = 1`):

```
Phi = v_c^2 ln(r) + A cos(m(theta - Omega_p t) - k ln r)
```

- **Flat rotation curve:** The base potential `ln(r)` produces inward acceleration `a_r = -1/r`, so every star starts on a circular orbit with speed `v_c = 1`.
- **Density wave:** The spiral perturbation has wave number `k = m / tan(pitch_angle)`, pattern speed `Omega_p = pattern_speed`, and amplitude scaled by `perturbation * 0.45 * r / (1 + r^2) * sin(psi)`, where `psi = m(theta - pattern_angle) - k ln(r)` and `pattern_angle` advances at `pattern_speed`. Radial and tangential force components are `f_r = s*k/r` and `f_theta = -s*m/r`.
- **Extra presets:** `barred` adds a central harmonic pull `-0.25 exp(-0.5 r^2) r`; `ring` adds a Gaussian ring force centered at `r = 2.1`; `m51_interaction` adds a point-like satellite at `(2.2, 1.4)` with velocity `(-0.35, 0.25)` pulling with `0.9 / d^3`.
- **Initial seeding:** Stars are sampled in `r in [0.15, 2.75]` and biased toward arms by up to 8 rejection trials accepting with probability `0.5 + 0.42 cos(m(theta - arm_phase(r)))`, where `arm_phase(r) = m ln(r) tan(pitch_angle)`.
- **Integration:** Each frame advances `dt = raw_dt * time_scale * 0.25` via two kick-drift-kick (velocity-Verlet) substeps of `h = dt / 2`.

## Controls and Presets

| Key | Meaning | Range | Step | Default |
|---|---|---|---|---|
| `arm_count` | Number of spiral arms `m` | 2–8 | 1 | 2 |
| `pitch_angle` | Spiral tightness in degrees | 5–45 | 1 | 20 |
| `pattern_speed` | Density-wave rotation `Omega_p` | 0–1 | 0.01 | 0.35 |
| `perturbation` | Wave amplitude `A` | 0–1 | 0.01 | 0.25 |
| `star_count` | Number of stars (resets sim) | 200–4000 | 100 | 1200 |
| `trail_length` | Orbital trail points kept | 0–24 | 1 | 8 |
| `time_scale` | Simulation speed multiplier | 0.1–4.0 | 0.1 | 1.0 |
| `seed` | PRNG seed (resets sim) | 1–9999 | 1 | 1337 |

**Presets:**
- `grand_design` — **Grand Design:** 2 arms, 18° pitch, perturbation 0.35, pattern speed 0.30.
- `flocculent` — **Flocculent:** 6 arms, 32° pitch, perturbation 0.45, pattern speed 0.20.
- `barred` — **Barred Spiral:** 2 arms, 22° pitch, perturbation 0.30, central bar force enabled.
- `m51_interaction` — **M51 Interaction:** 2 arms, 25° pitch, perturbation 0.40, orbiting satellite perturber.
- `ring` — **Ring Galaxy:** 3 arms, 12° pitch, perturbation 0.15, Gaussian ring potential at `r = 2.1`.

## Metrics and How to Read Them
- **Pattern Speed:** Current `Omega_p` controlling the wave rotation rate.
- **Arm Contrast:** Phase-binned concentration of stars between `r = 0.4` and `2.8`, computed as `(hi - lo) / hi` across four bins of `cos(m(theta - arm_phase(r)))`. Higher values mean sharper, better-defined arms.
- **Mean Radius:** Average radial distance of all stars from the center (world scale spans out to `2.8`).
- **Energy:** Total star energy `sum(0.5 v^2 + ln r)` divided by initial energy, tracking energy drift or perturbations.
- **Steps:** Number of integration frames elapsed.

## Guided Experiments
1. **Spiral tightness vs. contrast:** Start from `grand_design` and sweep `pitch_angle` from 8° to 40°. Watch how the arms unwrap from tightly wound to open. *Question:* How does arm contrast change as the pitch angle increases, and why?
2. **Wave vs. material orbits:** Set `perturbation` to 0.6 and `trail_length` to 20, then observe individual star trails across the arms. *Question:* Do the arms carry stars around with them, or do stars overtake the wave pattern?
3. **Tidal perturbation:** Run `m51_interaction` and compare with `grand_design` at the same pitch angle. *Question:* How does the satellite's passage distort the outer arm and shift arm contrast over time?

## Model Limitations
- A 2D, fixed-potential collisionless toy model; stars do not interact gravitationally with one another or form a true self-consistent N-body mass distribution.
- Initial conditions pre-bias stars toward the spiral arms rather than growing the wave purely from instability.
- The logarithmic potential and flat rotation curve omit a finite core, bulge dynamics, gas dissipation, and vertical structure.
- Satellites use a softened fixed-mass force and do not back-react on the galaxy potential.
