# Plasma PIC (1D) (`plasma_pic`)

**Category:** Plasma · **Equation:** `dE/dx = rho - n0,  dv/dt = E,  dx/dt = v`

## 1. What You See on Screen

Two stacked panels over a periodic domain of length `L = 2π`:

- **Top panel (phase space):** particles plotted as `(x, v)` dots inside a framed box with a horizontal `v = 0` midline. Dot color runs from blue for negative velocities to red for positive velocities, with `vmax = max(1.5, max|v|)·1.1`.
- **Bottom panel (electric field):** an orange polyline showing the 64-cell electric field `E(x)` oscillating around a center line, scaled by `emax = max(0.5, max|E|)`.

Together they show coherent plasma waves, phase-space vortex formation, and streaming instabilities in real time.

## 2. Physical & Mathematical Mechanism

This is a 1D periodic electrostatic particle-in-cell (PIC) simulation of one mobile species (electrons, charge-to-mass `Q/M = 0.015625 = 1/64`) against a uniform immobile neutralizing background `n0 = N/L` on `N_CELL = 64` cells (`dx = L/64`):

1. **Cloud-in-cell deposition:** each particle at `x` (cell index `c`, fraction `f`) deposits `(1−f)/dx` and `f/dx` into adjacent cells.
2. **Poisson solve:** `dE/dx = ρ − n0` is integrated by a cumulative sum around the periodic ring (`e[c] = e[c−1] + (ρ[c−1] − n0)·dx`), then the spatial mean of `E` is subtracted to enforce zero net voltage drop.
3. **Field interpolation:** `E(x)` is linearly interpolated between adjacent cells.
4. **Leapfrog push (kick–drift–kick):** `v += (Q/M)·E(x)·h/2`, `x += v·h` wrapped modulo `L`, deposit and recompute `E`, then `v += (Q/M)·E(x)·h/2`.

Each frame advances `total = dt_frame × time_scale` using `nsub = ceil(total / dt)` fixed substeps of size `h = total/nsub`. Changing any parameter triggers a full reset with new initial conditions.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `particle_count` | Particles | `200..400` (8) | `256` | Number of macro-particles `N` (clamped `200..400`) |
| `temperature` | Temperature | `0.01..2.0` (0.05) | `0.15` | Velocity spread parameter `T` (sets thermal width `√T`) |
| `drift` | Drift | `-3.0..3.0` (0.05) | `0.0` | Mean bulk velocity added to non-beam particles |
| `beam_fraction` | Beam Fraction | `0.0..0.5` (0.01) | `0.0` | Fraction of particles assigned to the fast beam |
| `dt` | dt | `0.005..0.05` (0.001) | `0.02` | Fixed PIC substep size `h` |
| `time_scale` | Time Scale | `0.1..3.0` (0.1) | `1.0` | Multiplier on per-frame elapsed time |
| `seed` | Seed | `1..9999` (1) | `1337` | RNG seed for initial positions and velocities |

**Initial state:** positions `x_i = (i+0.5)L/N + jitter + A·sin(u0)` with density amplitude `A = 0.02` (`plasma_osc`) or `0.05` (others). Velocities use a triangular/Gaussian-like random `g` scaled by `√T`; beam particles (`i/N < beam_fraction`) get `beam_v + 0.5·g·√T` where `beam_v = 3.2` (`bump_on_tail`), `2.0` (`ion_sheath`), or `1.6` otherwise.

**Pointer:** click or drag inside the phase-space box kicks nearby particles (`|x − wx| < 0.25L`) by `dv·(1 − d/(0.25L))`, with `dv = −1.5` in the top half (`y < height/2`) and `+1.5` in the bottom half, then recomputes `E`.

**Presets:**

| ID | Name | Parameters and initialization |
|---|---|---|
| `landau` | Landau Damping | `T = 1.0, beam_frac = 0, drift = 0, dt = 0.02, N = 256`; small density wave damps |
| `two_stream` | Two-Stream Instability | `T = 0.05`, half particles at `v = +0.9`, half at `v = −0.9`, `dt = 0.02` |
| `plasma_osc` | Plasma Oscillation | `T = 0.01`, density perturbation amplitude `0.02`, `dt = 0.02` |
| `bump_on_tail` | Bump-on-Tail | `T = 0.25, beam_frac = 0.2, beam_v = 3.2, drift = 0, dt = 0.02` |
| `ion_sheath` | Ion Sheath | `T = 0.2, beam_frac = 0.25, beam_v = 2.0, drift = 0.5, dt = 0.02` |

## 4. Metrics

- **Field Energy:** `½·dx·Σ_c E_c²`; measures wave energy stored in the electrostatic field.
- **Kinetic Energy:** `½·Σ_i v_i²`; particle energy.
- **Total Energy:** Field Energy + Kinetic Energy; fluctuates slightly with time-step discretization.
- **Momentum:** `Σ_i v_i`; conserved in periodic electrostatic dynamics.
- **Field Peak:** `max_c |E_c|`; tracks peak wave amplitude.
- **Steps:** cumulative PIC substeps; primary metric is Field Energy.

## 5. Guided Experiments

1. **Landau damping (`landau`):** Load `landau` (`T = 1.0`, `A = 0.05`). Watch the bottom `E(x)` wave amplitude shrink while phase-space filaments stretch near `v ≈ ω/k` (resonant particles). Track `Field Energy` decaying monotonically while `Total Energy` stays roughly constant and `Momentum` stays near zero. Question: how does raising `T` to `2.0` change the damping rate?
2. **Plasma oscillation frequency (`plasma_osc`):** Load `plasma_osc` (`T = 0.01`, `N = 256`). Watch `E(x)` oscillate sinusoidally with almost no phase-space mixing. Count the oscillation period against `ω_p = √(Q/M · n0) = √(0.015625 · 256/2π) ≈ 0.798`. Then vary `particle_count` and verify the frequency scales with `√N`. Question: why does the oscillation frequency depend on density rather than amplitude?
3. **Two-stream instability and bump-on-tail (`two_stream` / `bump_on_tail`):** Load `two_stream` and watch the two counter-streaming bands in phase space buckle into a chain of vortices while `Field Energy` grows exponentially. Then load `bump_on_tail` (`beam_frac = 0.2`, `beam_v = 3.2`) and watch the fast bump drive waves at its resonant phase velocity. Question: how does the growth rate change when you adjust `beam_fraction` or `temperature`?

## 6. Model Limitations

The code simulates a single electrostatic species on a 1D periodic ring with a fixed uniform neutralizing background; there are no mobile ions, magnetic fields, collisions, ionization, or radiation damping (the `ion_sheath` preset is an initial-velocity beam/drift setup, not a self-consistent two-species sheath). Linear CIC deposition on only 64 cells introduces grid heating and noise, the cumulative Poisson integration is first-order, and changing any control or the seed resets the simulation rather than continuing from the current state.
