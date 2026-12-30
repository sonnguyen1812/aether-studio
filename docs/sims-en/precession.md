# Orbital Precession

## What You See on Screen
A single test body orbiting a glowing central mass on a dark inferno-palette canvas, leaving a luminous comet-like trail. Instead of closing into a static ellipse, the orbit traces a slowly rotating rosette whose perihelion direction drifts forward. Each recent perihelion passage is marked by an orange dot and a faint radial spoke from the central mass, making the angular advance immediately visible. Clicking on the canvas nudges the body's velocity toward the clicked point.

## Physical and Mathematical Mechanism
The simulation integrates a relativistic perihelion-advance model using a `1/r^4` correction added to Newtonian gravity:

```
a = -GM r / r^3 - g * GM * h^2 * r / r^5
```

- **Force law:** With specific angular momentum `h = x v_y - y v_x`, the code computes `k = -M/r^3 - g M h^2 / r^5` and acceleration `(a_x, a_y) = k (x, y)`. Setting `g = gr_strength = 0` recovers the closed Newtonian Kepler orbit.
- **Initial orbit:** The body starts at perihelion `r_p = max(a(1 - e), 0.05)` on the positive x-axis with speed `v_p = sqrt(M(1 + e) / r_p)`, where `a = semi_major` and `e = eccentricity`.
- **Integrator:** Classical fourth-order Runge–Kutta (RK4) performs 8 substeps per frame with step `h = dt * 3 * time_scale / 8`.
- **Perihelion detection:** Each substep tracks radial velocity `r_dot = x v_x + y v_y`. A perihelion crossing occurs when `r_dot` changes from negative to positive; the crossing angle `theta` and time are linearly interpolated. The wrapped angle difference `wrap(theta_n - theta_{n-1})` accumulates into `Perihelion Advance`, and the elapsed time between crossings gives `Orbital Period`.
- **Scaling:** The view scale adapts to `0.42 * min(w, h) / max(a(1 + e), 0.6)` so the aphelion fits on screen.

## Controls and Presets

| Key | Meaning | Range | Step | Default |
|---|---|---|---|---|
| `gr_strength` | Relativistic correction strength `g` | 0.0–0.2 | 0.001 | 0.02 |
| `eccentricity` | Orbital eccentricity `e` (resets orbit) | 0.0–0.9 | 0.01 | 0.2056 |
| `semi_major` | Semi-major axis `a` (resets orbit) | 0.5–2.5 | 0.05 | 1.0 |
| `mass` | Central mass parameter `GM` (resets orbit) | 0.5–3.0 | 0.05 | 1.0 |
| `time_scale` | Simulation speed multiplier | 0.1–5.0 | 0.05 | 1.0 |
| `trail_length` | Number of trail points retained | 100–4000 | 50 | 1500 |
| `seed` | PRNG seed (deterministic orbit; no dynamic effect) | 1–999 | 1 | 1 |

**Presets:**
- `mercury` — **Mercury:** `g = 0.015`, `e = 0.2056`, `a = 1.0`, `M = 1.0`, time scale 1.0.
- `s2_star` — **S2 Star:** `g = 0.008`, `e = 0.884`, `a = 1.0`, `M = 1.0`, time scale 1.4.
- `binary_pulsar` — **Binary Pulsar:** `g = 0.012`, `e = 0.617`, `a = 0.9`, `M = 1.3`, time scale 1.1.
- `eccentric_comet` — **Eccentric Comet:** `g = 0.01`, `e = 0.8`, `a = 1.3`, `M = 1.0`, time scale 0.8.
- `newtonian_control` — **Newtonian Control:** `g = 0.0`, `e = 0.5`, `a = 1.0`, `M = 1.0`, time scale 1.0.

## Metrics and How to Read Them
- **Perihelion Advance:** Cumulative prograde angle gained per perihelion passage, in degrees (primary metric). Zero for a closed Newtonian orbit; positive for the `1/r^4` correction.
- **Orbital Period:** Time elapsed between the two most recent perihelion crossings (starts at the Kepler estimate `2 pi sqrt(a^3 / M)`).
- **Eccentricity:** Instantaneous osculating eccentricity computed from the state vector via `e = |(v_y h / M - x/r, -v_x h / M - y/r)|`.
- **Energy:** Newtonian specific orbital energy `0.5 v^2 - M/r`. Under `g > 0` it oscillates slightly with radius because the conserved energy also includes a `1/r^3` correction.
- **Steps:** Total RK4 integration substeps executed (8 per frame).

## Guided Experiments
1. **Relativistic vs. Newtonian:** Run `newtonian_control` (`g = 0`) for several orbits, then compare with `mercury` (`g = 0.015`). *Question:* Does the Newtonian ellipse close on itself while Mercury's rosette advances per orbit?
2. **Scaling with eccentricity:** Switch to `s2_star` (`e = 0.884`) and gradually lower `eccentricity` to `0.2` at fixed `gr_strength = 0.008`. *Question:* Why does the perihelion advance per orbit grow strongly as the orbit becomes more eccentric and dives deeper into the `1/r^4` well?
3. **Perturbing the orbit:** While running `mercury`, click off-axis to kick the body and watch `Eccentricity` and `Orbital Period` respond. *Question:* How does a sudden impulse reshape the rosette, and does the orbit remain bound?

## Model Limitations
- Uses a phenomenological `1/r^4` force correction rather than solving full general-relativistic Schwarzschild geodesics; spin, frame dragging, and gravitational radiation are omitted.
- Models a single test particle in a fixed central potential; no second body, tidal effects, or mass loss.
- `Orbital Period` reflects the instantaneous interval between the last two perihelia and may jitter slightly right after an impulse or when crossings are sparse.
- `Energy` reports only the Newtonian part, so it is not exactly conserved when `gr_strength > 0`.
