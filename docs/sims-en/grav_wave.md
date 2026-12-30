# Gravitational Wave Chirp (`grav_wave`)

## What You See on Screen

A two-part visualization rendered with the `plasma` colormap over `[-1.0, 1.0]`. The upper four-fifths shows two orbiting compact bodies (bright cores) surrounded by a rotating quadrupole spiral wave pattern whose wavelength tightens as the orbit shrinks. The bottom fifth is a scrolling chirp waveform strip whose oscillation frequency sweeps upward with inspiral progress. You can click or drag in the play area to scrub orbital phase `φ` (horizontal) and separation `a` (vertical).

## Physical and Mathematical Mechanism

The simulation models a compact binary inspiral emitting quadrupole gravitational waves using Newtonian Keplerian and Peters-style inspiral scaling:

- Orbital and GW frequency: with total mass `M = max(m1 + m2, 1e-3)` and separation `a`,
  `f_orb = sqrt(M / a³) · freq_scale`, and the emitted gravitational-wave frequency is `f_gw = 2 f_orb`.
- Inspiral rate: `da/dt = 0.015 · (64/5) · m1 · m2 · M / [a³ · (1 - e²)^3.5] · time_scale`, with `1 - e²` floored at `0.04`. Separation decreases each step (`a ← a - (da/dt) · dt`, `dt` clamped to `[0, 0.1]`) until merger at `a = 0.28`.
- Chirp rate: `df_gw/dt = 1.5 · f_gw · (da/dt) / a` (since `f_orb ∝ a^{-3/2}`).
- Strain amplitude: `h = [0.25 M / a] / max(distance, 0.05) · 1 / max(1 - e², 0.05) · exp(-2.5 · ringdown)`.
- Ringdown and reset: when `a ≤ 0.28`, `a` clamps to `0.28` and `ringdown` starts at `1e-4`, advancing each step while `h` decays as `exp(-2.5 · ringdown)` and orbital phase keeps advancing; once `ringdown > 3.0`, the simulation resets to `a = 1.4`.
- Rendered wave pattern: on the play area, `env = h · (a / (r + 0.35)) · exp(-0.45 r)`, `dφ = 2(θ - φ) + k r` with `k = 2π f_gw / 1.4`, and near-field term `near = cos(2θ - 2φ) · h · a / (r² + 0.18)`. `strain` mode draws `(0.75 cos dφ + 0.45 cos(dφ + π/2)) env + 0.45 near`; `chirp` draws `0.55 cos(dφ) env + 0.35 near`; `ringdown` draws `0.7 cos(2θ) cos(0.85 dφ) env + 0.3 near`. Bodies sit at barycentric offsets `r1 = a·m2/M`, `r2 = a·m1/M` along angle `φ`.

## Controls and Presets

Pointer `Down` / `Move` sets `phi = nx · 2π`, `a = clamp(0.25 + (1 - ny) · 1.75, 0.25, 2.0)`, and clears `ringdown = 0`.

| Key | Label | Type / Range | Step | Default |
|---|---|---|---|---|
| `mass1` | Primary Mass | range `0.2 .. 3.0` | `0.05` | `0.6` |
| `mass2` | Secondary Mass | range `0.2 .. 3.0` | `0.05` | `0.5` |
| `eccentricity` | Eccentricity | range `0.0 .. 0.85` | `0.01` | `0.1` |
| `distance` | Distance | range `0.25 .. 3.0` | `0.05` | `1.0` |
| `frequency_scale` | Frequency Scale | range `0.2 .. 3.0` | `0.05` | `1.0` |
| `time_scale` | Time Scale | range `0.1 .. 4.0` | `0.05` | `1.0` |
| `view_mode` | View Mode | `strain` (Quadrupole Strain), `chirp` (Chirp Waveform), `ringdown` (Ringdown) | — | `strain` |
| `seed` | Seed | range `0 .. 9999` | `1` | `42` |

| Preset ID | Name | `m1, m2, e, d, f_scale, t_scale`, view, `a`, `ringdown` |
|---|---|---|
| `binary_inspiral` | Binary Inspiral | `0.6, 0.5, 0.1, 1.0, 1.0, 1.0`, `strain`, `a = 1.4`, `rd = 0.0` |
| `chirp` | Chirp | `0.8, 0.7, 0.0, 0.8, 1.5, 2.0`, `chirp`, `a = 0.95`, `rd = 0.0` |
| `ringdown` | Ringdown | `0.7, 0.6, 0.0, 1.0, 1.2, 1.0`, `ringdown`, `a = 0.32`, `rd = 0.15` |
| `circular_orbit` | Circular Orbit | `0.6, 0.5, 0.0, 1.0, 0.7, 0.25`, `strain`, `a = 1.15`, `rd = 0.0` |
| `extreme_mass_ratio` | Extreme Mass Ratio | `1.8, 0.2, 0.2, 1.2, 1.0, 1.0`, `strain`, `a = 1.5`, `rd = 0.0` |

## Metrics

- **GW Frequency**: `2 · sqrt(M / a³) · freq_scale` in Hz; climbs steeply as `a` decreases.
- **Strain Amplitude**: dimensionless proxy `h`, scaling as `(M/a)/D` with eccentricity boost and ringdown decay.
- **Chirp Rate**: `1.5 · f_gw · (da/dt) / a` in Hz/s; positive throughout inspiral and grows sharply near merger.
- **Separation**: current orbital separation `a` in `R` units (minimum `0.28` at merger).
- **Steps**: total simulation steps since reset.

## Guided Experiments

1. **Chirp acceleration to merger.** Load `chirp` and let it run. Watch `GW Frequency` rise, `Separation` fall toward `0.28`, and the bottom waveform compress from wide cycles into rapid oscillations. How does `Chirp Rate` scale as `a` shrinks?
2. **Distance and eccentricity scaling.** From `binary_inspiral`, double `distance` from `1.0` to `2.0` and confirm `Strain Amplitude` drops by half. Next raise `eccentricity` from `0.1` to `0.7` and compare inspiral duration and `Chirp Rate`: why does eccentricity accelerate inspiral (`(1 - e²)^{-3.5}`)?
3. **Ringdown and reset.** Load `ringdown` (`a = 0.32`, `ringdown = 0.15`) and observe `Strain Amplitude` decaying exponentially while `GW Frequency` stays near its merger value, until `ringdown > 3.0` triggers an automatic reset to `a = 1.4`.

## Model Limitations

- Phenomenological Newtonian quadrupole inspiral only; no relativistic spin, post-Newtonian corrections, or orbital eccentricity evolution (`e` enters algebraically).
- Merger is a hard cutoff at `a = 0.28` followed by an exponential ringdown and automatic reset; no final black-hole mass, spin, or quasinormal mode spectrum.
- The rendered spiral is an illustrative quadrupole angular pattern with exponential radial decay, not a full retarded-time numerical-relativity waveform.
- `seed` is stored but unused by the deterministic dynamics.
