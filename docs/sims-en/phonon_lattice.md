# 2D Phonon Lattice

## What You See on Screen
A 12×12 square grid of masses linked by nearest-neighbor springs. Displaced nodes glow brighter (blue-cyan to warm white) while spring segments color by local strain. Oscillations ripple across the lattice according to the chosen excitation pattern, and clicking or dragging a site injects a local kick. In the lower-right corner, a cyan curve plots the 1D dispersion relation `omega(q)` with an orange dot marking the frequency and wave number of the active normal mode.

## Physical and Mathematical Mechanism
The lattice models 144 point masses (`N = 12`, `N² = 144`) with 2D displacement `u = (u_x, u_y)` coupled to their four nearest neighbors (`a = 1`):

```
m u'' = k sum_nn (u_j - u_i),    omega(k) = 2 sqrt(k/m) |sin(k a / 2)|
```

- **Effective stiffness:** `k_eff = stiffness * coupling`. Each node feels `k_eff * sum(u_nn - u_i)` with free boundaries (missing edge neighbors are omitted).
- **Normal modes:** `k_x = pi * mode_kx / N`, `k_y = pi * mode_ky / N`, and the predicted mode frequency is `2 sqrt(k_eff/m) sqrt(sin^2(k_x/2) + sin^2(k_y/2))`.
- **Initial patterns:** *Acoustic* sets `u_x = u_y = 0.8 sin(k_x x) sin(k_y y)`; *Optical* multiplies by `(-1)^(i+j)` with `u_y = -u_x`; *Wavepacket* applies a Gaussian envelope `exp(-(c_x^2 + c_y^2)/12) cos(1.2 c_x + 0.8 c_y)`; *Defect* initializes like Acoustic but reduces the central mass `(N/2, N/2)` to `0.35 m`; *Thermal* draws Gaussian displacements and velocities scaled by `sqrt(temperature) * 0.5`.
- **Time integration:** Each frame uses two velocity-Verlet substeps of `h = min(dt * time_scale / 2, 0.02)` with velocity damping `exp(-damping * h)` applied during the first half-kick.
- **Dispersion overlay:** The plotted curve samples `omega(q)` at 64 points for `q in (0, pi]`, normalized by the zone-edge maximum `2 sqrt(k_eff/m)`. The orange marker sits at `q_m = asin(min(sqrt(sin^2(k_x/2) + sin^2(k_y/2)), 1))`.

## Controls and Presets

| Key | Meaning | Range | Step | Default |
|---|---|---|---|---|
| `stiffness` | Spring stiffness constant | 0.2–4.0 | 0.05 | 1.0 |
| `coupling` | Coupling multiplier (`k_eff = stiffness * coupling`) | 0.2–2.0 | 0.05 | 1.0 |
| `mass` | Node mass `m` | 0.3–3.0 | 0.05 | 1.0 |
| `mode_kx` | Mode wave number `k_x` (1–11, resets pattern) | 1–11 | 1 | 3 |
| `mode_ky` | Mode wave number `k_y` (1–11, resets pattern) | 1–11 | 1 | 2 |
| `temperature` | Initial thermal amplitude scale (re-inits Thermal) | 0–1 | 0.01 | 0.1 |
| `damping` | Velocity damping rate | 0–0.5 | 0.005 | 0.0 |
| `time_scale` | Simulation speed multiplier | 0.1–3.0 | 0.05 | 1.0 |
| `seed` | PRNG seed for thermal initial state | 1–9999 | 1 | 1337 |

**Presets:**
- `acoustic_mode` — **Acoustic Mode:** In-phase sinusoidal mode (`u_x = u_y`), zero damping.
- `optical_mode` — **Optical Mode:** Alternating-sign checkerboard mode with anti-phase `u_x, u_y`, zero damping.
- `wavepacket` — **Wavepacket:** Localized Gaussian wave packet near the center, zero damping.
- `defect` — **Defect Mode:** Acoustic mode around a light impurity at the center mass (`0.35 m`), zero damping.
- `thermal_vibrations` — **Thermal Vibrations:** Random Gaussian displacements/velocities with `temperature = 0.35` and light damping `0.02`.

## Metrics and How to Read Them
- **Mode Frequency:** Theoretical angular frequency `omega` of the current `(mode_kx, mode_ky)` normal mode.
- **Max Displacement:** Largest node displacement magnitude `sqrt(u_x^2 + u_y^2)`.
- **Kinetic Energy:** Total `sum 0.5 m_i (v_x^2 + v_y^2)` (primary metric); swaps periodically with potential energy in undamped runs.
- **Potential Energy:** Total spring energy summed over horizontal and vertical bonds.
- **Steps:** Number of simulation frames elapsed.

## Guided Experiments
1. **Dispersion law:** Start from `acoustic_mode` with `damping = 0` and increase `mode_kx` from 1 to 11. Compare the oscillation period on the grid with the orange marker moving up the cyan dispersion curve. *Question:* At which `mode_kx` does the curve flatten near the zone boundary, and why?
2. **Stiffness and mass scaling:** Raise `mass` from 1.0 to 3.0, then `stiffness` from 1.0 to 4.0. Watch both the real-time oscillation speed and the orange marker's vertical height. *Question:* How does `omega` scale with `sqrt(k_eff / m)`?
3. **Impurity scattering:** Run `defect` with zero damping, then click near the center to launch a localized pulse. *Question:* How does the light center mass distort the regular acoustic standing wave compared with `acoustic_mode`?

## Model Limitations
- Scalar central-force springs only: displacements in `x` and `y` are decoupled in the equations of motion, so there is no true transverse/longitudinal polarization splitting or non-central shear stiffness.
- Free boundaries on a small `12×12` grid with fixed mass values; no periodic boundary conditions or phonon Brillouin-zone wrap-around.
- The dispersion plot shows only the 1D square-lattice branch along one cut, not the full 2D `(k_x, k_y)` surface.
- Damping is a simple velocity-proportional factor, not a physical bath or thermostat.
