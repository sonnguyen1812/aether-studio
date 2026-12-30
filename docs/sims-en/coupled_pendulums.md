# Coupled Pendulum Chain (`coupled_pendulums`)

## 1. What You See on Screen
A horizontal row of pendulums suspended from pivots near the top of the canvas, linked bob-to-bob by faint cyan coupling springs. Each bob grows and warms in color (orange to yellow-orange) with its instantaneous angular speed `|ω|`. Along the bottom sits a two-trace spatial ribbon across the chain: a copper curve showing the normalized signed angle `θ_i` and a teal curve showing the normalized angular speed `|ω_i|`.

## 2. Physical & Mathematical Mechanism
The chain integrates the discrete coupled-pendulum lattice given in the metadata:

```
θ_i'' = −(g/L) sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γ θ_i'
```

Here `gravity` plays the role of `g/L` (with unit pendulum length), `coupling` is `κ`, and `damping` is `γ`. The chain has open boundaries: a missing neighbor is replaced by the pendulum itself, so the discrete Laplacian vanishes at both ends (`i = 0` and `i = n − 1`). Small-amplitude oscillations approximate linear normal modes with dispersion `ω(k)² ≈ g + 4κ sin²(k/2)`; finite amplitudes (`1°–60°`) restore the nonlinear `sin θ` restoring force.

Time integration uses velocity-Verlet (symplectic) substeps: each frame advances `total = dt · time_scale` in 4 substeps of `h = min(total / 4, 0.01)`. Per-unit-mass mechanical energy is tracked as `E = Σ [½ω_i² + g(1 − cos θ_i)] + Σ ½κ(θ_{i+1} − θ_i)²`. Clicking the canvas adds an angular-velocity impulse `+2.0 rad/s` to the nearest pendulum `i`.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `count` | Pendulum Count | 8–48 (1) | 24 | Number of pendulums in the chain; resets |
| `coupling` | Coupling κ | 0.0–1.0 (0.02) | 0.2 | Nearest-neighbor spring stiffness |
| `gravity` | Gravity | 1.0–15.0 (0.5) | 9.81 | Gravitational stiffness `g/L` |
| `damping` | Damping | 0.0–0.3 (0.005) | 0.01 | Linear viscous damping coefficient `γ` |
| `amplitude` | Initial Amplitude | 1°–60° (1°) | 15° | Peak initial displacement; resets |
| `initial_mode` | Initial Mode | 5 select options | `beat` | Initial displacement profile; resets |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Multiplier on simulation time per frame |
| `seed` | Seed | 1.0–9999.0 (1.0) | 1337.0 | LCG seed for `random` initial mode; resets |

**Initial modes and presets** (presets set `initial_mode` to the matching id and reset):
- `fundamental` — Fundamental Mode: `θ_i = A sin(π f)`, `f = i/(n−1)`; lowest spatial mode, all bobs in phase.
- `second` — Second Mode: `θ_i = A sin(2π f)`; one internal node with opposite half-chain phase.
- `beat` — Energy Beat: left half displaced to `A`, right half at `0`; energy sloshes between halves.
- `localized` — Localized Wavepacket: Gaussian `A exp(−((i − n/4)/2)²)` centered one quarter along the chain; disperses into waves.
- `random` — Random Phases: `θ_i = A (2·rnd() − 1)` from a deterministic 64-bit LCG seeded by `seed + 1`.

## 4. Metrics & How to Read Them
- **Total Energy** (primary): sum of kinetic, gravitational potential, and spring coupling energy (`E`); decreases monotonically when `damping > 0` and stays nearly constant with velocity-Verlet when `damping = 0`.
- **Max Angle**: largest `|θ_i|` across the chain (radians).
- **Mean Angle**: arithmetic average of `θ_i` (radians); nonzero mean relaxes slowly because the open-boundary `sin θ` term is not linear-symmetric at large amplitudes.
- **Steps**: frames stepped since the last reset.

In the bottom ribbon, a standing wave shows as a fixed spatial envelope in copper; a traveling wavepacket shows as a moving bump; the `beat` mode alternates energy between the left (copper high) and right halves.

## 5. Guided Experiments
1. **Standing modes.** Apply `fundamental` and then `second` with `amplitude = 10°` and `damping = 0`. Observe the bottom copper ribbon. *Question:* How does the zero-crossing pattern of `second` differ from `fundamental`, and how does the oscillation frequency change with `coupling`?
2. **Energy beating.** Select `beat` (`count = 24`, `coupling = 0.2`). Watch the left-half oscillation die down while the right half grows and then reverses. Then raise `coupling` to `0.5` or lower it to `0.05`. *Question:* How does beat period scale with `κ`?
3. **Dispersion and impulse response.** Select `localized`, set `damping = 0`, and watch the wavepacket spread. Then click a single bob at the end of the chain with `coupling = 0.2`. *Question:* Does the wave packet spread faster at higher `coupling`, and does `Total Energy` stay constant with `damping = 0`?

## 6. Model Limitations
Pendulum rods have unit length and no spatial extension; coupling uses the small-angle linear spring approximation `κ(θ_{i+1} − 2θ_i + θ_{i−1})` rather than nonlinear geometric coupling between bobs. There are no external driving forces, collisions, or variable masses, and the open boundary condition omits wall springs. Preset selection only changes `initial_mode`; it does not reset `coupling`, `gravity`, `damping`, or `amplitude`.
