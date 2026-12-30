# Spatial Epidemic SIR

**Category:** Complex Systems · **Preset metric:** Active infected count `I` · **Default colormap:** copper

## What You See on Screen

A top-down lattice of up to 120 × 90 cells (aspect-matched to the canvas) where each cell is a pixel-colored individual in one of four compartments:

- **S — Susceptible**: dark slate blue `(42, 58, 84)`.
- **I — Infected**: bright red `(238, 64, 56)`.
- **R — Recovered**: emerald green `(54, 196, 138)`.
- **V — Vaccinated**: sky blue `(68, 148, 238)`.

Infected red clusters expand outward in irregular fronts, leave green recovered patches behind, and slow when they hit blue vaccinated regions or the toroidal borders.

**Pointer tools:** Left-drag paints infection (`S`/`V` → `I`) with a circular brush (default radius 5 cells, interpolated along the drag path); right-drag isolates/recover cells (`I`/`S` → `R`). The mouse wheel adjusts brush radius from 1 to 16 cells.

## Physical and Mathematical Mechanism

The model approximates a spatial SIR/SEIR-style compartmental system on a periodic 2D grid:

```
dS/dt=-beta*S*I/N-v, dI/dt=beta*S*I/N-gamma*I, dR/dt=gamma*I, Reff=R0*S/N
```

Each discrete step runs synchronously into a double buffer:

1. **Recovery:** every `I` cell increments its infection age; when `age ≥ recovery_steps`, it becomes `R`.
2. **Transmission:** each non-infected cell counts infected von Neumann neighbors `k ∈ {0..4}`. It is infected with probability `p = 1 − (1 − β)^k` scaled by susceptibility: `1.0` for `S`, `0.5` for `R` and `0.25` for `V` (only when `reinfection` is enabled; otherwise `0`). With reinfection on, recovered cells also wane back to `S` with probability `0.004` per step.
3. **Mobility:** `⌊mobility · N · 0.12⌋` random trials pick a cell and one of its 4 neighbors and swap their states/ages if different.
4. **Indicators:** instantaneous reproduction is estimated as `inst = new_infections · recovery_steps / active_before`, smoothed into `Reff ← 0.85·Reff + 0.15·inst`. The heuristic basic reproduction number is `R0 = 4 · β · (0.4 + 0.6·mobility) · recovery_steps · 0.35`, and the herd-immunity threshold is `1 − 1/R0` (0 if `R0 ≤ 1`).

Initial placement shuffles all cells, assigns `round(N · vaccination)` to `V`, then marks `initial_infected` remaining cells as `I`. Each frame advances `time_scale` steps.

## Controls and Presets

| Control | Meaning | Range (step) | Default |
|---|---|---|---|
| `transmission` | Per-neighbor transmission probability `β` | 0.02–0.9 (0.01) | 0.22 |
| `recovery_steps` | Steps an infected cell stays infectious before `R` | 4–40 (1) | 18 |
| `mobility` | Rate of random adjacent cell swaps | 0.0–1.0 (0.01) | 0.25 |
| `vaccination` | Initial vaccinated fraction `V` (resets) | 0.0–0.95 (0.01) | 0.10 |
| `initial_infected` | Seed infected count at reset (resets) | 1–200 (1) | 15 |
| `reinfection` | Allow `R`/`V` reinfection and `R → S` waning | on/off | off |
| `time_scale` | Discrete steps per frame | 1–8 (1) | 2 |
| `seed` | RNG seed for placement, mobility, transmission (resets) | 0–9999 (1) | 1337 |

**Presets:**

- `covid_wave` (*COVID-like Wave*): `β = 0.22`, recovery 18, mobility 0.25, vaccination 10%, 15 initial infected.
- `fast_flu` (*Fast Flu*): `β = 0.45`, recovery 8, mobility 0.45, vaccination 2%, 25 initial infected, 3 steps/frame.
- `high_vaccination` (*High Vaccination*): `β = 0.25`, recovery 18, mobility 0.25, vaccination 70%, 12 initial infected.
- `superspreader` (*Superspreader Hub*): `β = 0.30`, recovery 16, mobility 0.55, vaccination 8%, 45 initial infected.
- `second_wave` (*Second Wave / Reinfection*): `β = 0.28`, recovery 14, mobility 0.30, vaccination 12%, 15 initial infected, reinfection enabled.

## Metrics and How to Read

- **S / I / R / V**: live counts and percentages of each compartment; `I` is the primary metric.
- **R0**: heuristic basic reproduction number from `β`, mobility, and recovery duration.
- **Reff**: smoothed effective reproduction number; sustained `Reff < 1` signals epidemic decline.
- **Peak**: maximum simultaneous infected cells reached since reset.
- **Herd immunity**: theoretical threshold `1 − 1/R0` (`%`) for `R0 > 1`.
- **Steps**: cumulative discrete epidemic steps.

## Guided Experiments

1. **Wave speed and duration** — Run `covid_wave` to completion, then `fast_flu` with the same seed. *Observe:* `fast_flu` produces a much taller, earlier `I` peak and leaves far fewer susceptible cells. *Question:* Which parameter — `transmission` or `recovery_steps` — changes `R0` and total attack rate more sharply?
2. **Vaccination vs. herd immunity** — Start from `covid_wave`, set `vaccination = 0.0` and record `Peak`; reset with `vaccination = 0.60`, then run `high_vaccination` (70%). *Observe:* `Peak` drops dramatically once coverage nears the displayed Herd immunity threshold. *Question:* What happens when vaccination is slightly below vs. slightly above `1 − 1/R0`?
3. **Reinfection and second waves** — Run `second_wave`, then toggle `reinfection` off and reset. *Observe:* With reinfection on, `Reff` rebounds after the first wave as `R` wanes to `S` and partially susceptible `R`/`V` cells are re-infected, producing a second peak. *Question:* How does the 0.4% waning rate interact with `recovery_steps`? Also try left-dragging an outbreak and right-dragging a cordon around it.

## Model Limitations

- Transmission occurs only across the 4 nearest neighbors (plus random local swaps); there is no long-range travel network or explicit latent/exposed (`E`) compartment despite the "SEIR" label in the description.
- `R0` is an empirical formula (`4 · β · (0.4 + 0.6·mobility) · recovery_steps · 0.35`), not a derived next-generation value, and `Reff` is a smoothed heuristic based on new infections over currently active cases.
- Reinfection susceptibility (`0.5` for `R`, `0.25` for `V`) and waning (`0.004`/step) are fixed constants, not exposed as controls; recovery duration is deterministic (`recovery_steps`), with no stochastic clinical variability.
