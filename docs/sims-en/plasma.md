# Charged Particle Plasma

Category: Electromagnetism · Colormap: `copper` · Equation: `m dv/dt = q (E + v x B),  dx/dt = v`

## 1. What you see on screen

A 2D side-on slice (world height = 20 units, zoomable 0.4–3.0) of charged particles tracing
luminous trails over a faint 5-unit grid. Each particle is drawn as a dot whose size grows with
speed, plus a soft halo, and cycles through a five-colour palette (copper, cyan, sage, terracotta,
parchment). Trail alpha ramps up toward the head (`0.08 + 0.72 t²`), so recent motion is brightest.
Field geometry is sketched per mode: cyan E-field arrows on the left in ExB mode; copper mirror
coils at `x = ±7` in mirror mode; a sage ring and axes in Penning mode; a copper wire ring and
cyan outer ring in dipole mode; two grey radius rings and a terracotta central source in Coulomb
mode. Clicking sends a radial velocity pulse (white ring flash), dragging leaves a weaker trail of
pulses, and the mouse wheel zooms.

## 2. Physical and mathematical mechanism

The simulation integrates the Lorentz force with the **Boris pusher**, a second-order
symplectic-style scheme that conserves kinetic energy in a pure magnetic field:

1. Half electric kick: `v += (h/2) (q/m) E`
2. Magnetic rotation: `t = (h/2) (q/m) B`, `s = 2t / (1 + |t|²)`,
   `v' = v + (v + v × t) × s`
3. Second half electric kick, then `x += v h`

Here `q/m` is the `charge` parameter, `h` is the substep size, and `E`, `B` are evaluated at the
particle position before each substep (`field_at`). Fields per `field_mode`:

- **exb** — uniform `B = (0, 0, b)`, `E = (e, 0, 0)`. Particles drift along `E × B` (here the y-axis)
  while gyrating; leaving the world bounds wraps periodically and clears the trail.
- **mirror** — `B = (b(1 + 0.12x²), -0.12 b x y, -0.12 b x z)`, `E = 0`: a parabolic magnetic bottle
  with field strength increasing toward `|x| = 7`, reflecting particles whose pitch angle exceeds
  the loss cone.
- **penning** — `B = (0, 0, b)`, `E = (-0.35 e x, -0.35 e y, 0)`: axial field plus a radial
  quadrupole electric field that traps charges in combined cyclotron/magnetron motion.
- **dipole** — `B = (0, 0, b · 64 (32 - r²) / (2 (16 + r²)^(5/2)))` with `r² = x² + y²`, `E = 0`: the
  out-of-plane field of a current loop of radius ~4, reversing sign near `r = √32 ≈ 5.66`.
- **coulomb** — `B = 0`, `E = 10 e (x, y, z) / (r² + 0.25)^(3/2)`: a softened central inverse-square
  field, attracting for `e < 0` and repelling for `e > 0`.

Frame stepping: `total = dt_frame * time_scale`, split into
`n = clamp(ceil(total / dt), 1, 32)` equal substeps. In non-ExB modes, any particle whose
position becomes non-finite or exceeds `r² > 2500` is respawned from a mode-specific distribution
(`spawn_particle`). Initial velocities are seeded per mode (mirror uses random pitch angles,
Penning/dipole start on near-circular azimuthal orbits, Coulomb uses `v ≈ sqrt(10 |e q| / r)`).

## 3. Controls and presets

| Control | Key | Range / options | Default | Meaning |
|---|---|---|---|---|
| Field Mode | `field_mode` | `exb`, `mirror`, `penning`, `dipole`, `coulomb` | `exb` | Selects field configuration; changing it resets particles |
| Magnetic Field B | `b_strength` | 0.0–3.0 T (step 0.05) | 1.0 | Scales `B` in all magnetic modes |
| Electric Field E | `e_strength` | 0.0–2.0 V/m (step 0.05) | 0.6 | Scales `E` (or source strength in Coulomb mode) |
| Charge q/m | `charge` | −2.0–2.0 (step 0.25) | 1.0 | Charge-to-mass ratio; sign flips gyration direction |
| Step dt | `dt` | 0.002–0.04 s (step 0.001) | 0.01 | Target substep size (substeps capped at 32/frame) |
| Trail Length | `trail_length` | 0–300 points (step 10) | 110 | History length; 0 disables trails |
| Particles | `particle_count` | 1–48 (step 1) | 18 | Number of particles; changing it resets |
| Time Scale | `time_scale` | 0.1–4.0 (step 0.1) | 1.0 | Multiplier on frame `dt` |

Presets (all reset zoom to 1.0 and particles):

- **exb** — *ExB Drift*: mode `exb`, B = 1.0, E = 0.6, q = 1.0, 20 particles, trail 120.
- **mirror** — *Magnetic Mirror*: mode `mirror`, B = 1.2, E = 0, q = 1.0, 18 particles, trail 120.
- **penning** — *Penning Trap*: mode `penning`, B = 1.6, E = 0.8, q = 1.0, 20 particles, trail 140.
- **dipole** — *Dipole Loop*: mode `dipole`, B = 1.2, E = 0, q = 1.0, 20 particles, trail 120.
- **coulomb** — *Coulomb Orbit*: mode `coulomb`, B = 0, E = 1.0, q = −1.0, 20 particles, trail 120.

Pointer: click applies a radial impulse (strength 2.8) within 3.2 world units of the cursor;
drag applies strength 0.35 pulses; wheel zooms (×0.9 / ×1.1, clamped 0.4–3.0).

## 4. Metrics

- **Mode** — active `field_mode` string.
- **Particles** — live particle count.
- **Avg Speed** — mean `|v|` across particles.
- **Cyclotron r_c** — `v_avg / (|q| |B|)`, the mean Larmor radius implied by the current fields
  (uses `max(1e-6)` floors, so it is still printed when `B = 0`).
- **Cyclotron ω_c** — `|q| |B|` in rad/s, the non-relativistic gyrofrequency.
- **Mean Kinetic E** — `0.5 · mean(|v|²)`, the primary metric; constant in static magnetic fields
  (ExB with E = 0, mirror, dipole) and a check on Boris energy conservation.

## 5. Guided experiments

1. **Energy conservation in a pure B field.** Choose preset *ExB Drift*, then set E = 0, q = 1,
   B = 1.5. Watch *Mean Kinetic E* stay flat while *Cyclotron r_c* matches the drawn orbit radius.
   Question: why does the Boris rotation leave `|v|` unchanged even at the largest allowed `dt`?
2. **E × B drift vs. charge sign.** Load *ExB Drift* (B = 1.0, E = 0.6). Note the drift direction,
   then set `charge = -1.0`. Observe that gyration reverses but the drift direction does not.
   Question: derive the drift velocity `E × B / B²` and check it is independent of `q/m` and speed.
3. **Mirror reflection.** Load *Magnetic Mirror*. Lower `time_scale` to 0.3 and watch individual
   particles bounce between the coils at `x = ±7`; then set `charge = 2.0`. Observe tighter gyration
   and shorter bounce period. Question: which particles pass the coils (loss cone) and why does
   the mirror field `1 + 0.12x²` turn fast parallel-moving particles back?

## 6. Model limitations

- `q/m` is a single normalized ratio; mass and charge magnitude are not separate.
- Fields are prescribed analytical functions — there are no self-consistent fields, no
  particle–particle Coulomb forces (the `coulomb` mode is a fixed central `1/r²` field with
  softening 0.25), and no current feedback.
- The mirror and dipole fields are simplified 2D/paraxial approximations; the mirror field is not
  divergence-free.
- The integrator is non-relativistic, and when a frame requires more than 32 substeps `h` grows
  beyond `dt`, which can degrade accuracy at high `time_scale` or large `dt`.
- Non-ExB particles leaving `r² > 2500` (radius 50) are silently respawned, discarding their
  state and trail.
