# Nonlinear Ocean Waves

**Category:** Fluid · **Default colormap:** ocean

## What You See on Screen
A top-down 2D ocean surface height field rendered with the `ocean` colormap, tiled across a domain of size `6λ × 4λ` (where `λ` is the primary `wavelength`). Bright crests and dark troughs combine height shading with a steepness-derived foam highlight on sharp wave slopes. Fourteen small bright white square **buoys** drift across the surface, advected by the wave orbital velocity. Clicking or dragging on the canvas launches a circular **impulse disturbance** (expanding ring wave that fades over 6 time units).

## Physical and Mathematical Mechanism
The sea surface is a superposition of `12` directional **Stokes-like wave components** with gravity–capillary dispersion:

```
ω(k) = √(g·k + σ·k³)
```

- `k₀ = 2π / λ` (`wavelength`); component `i ∈ [0, 11]` gets wavenumber `k_i = k₀·(0.55 + 1.35·i/11 + 0.25·(r − 0.5))`, so the spectrum spans a band of wavelengths around `λ`.
- Direction angles `dir_i = (r − 0.5)·spectrum_width·π` are clustered around the `+x` direction; base amplitudes fall off as `1/(1 + 2.2·i/11)` and are normalized to sum to `wave_height × (1 + 0.8·wind_speed/30)`.
- Surface elevation at `(x, y, t)`:
  `h = Σ A_i [sin θ_i + 0.5·S·cos²θ_i·sin θ_i]`, with phase `θ_i = k_i(x cos dir_i + y sin dir_i) − ω_i t + φ_i` and Stokes steepness `S = min(wave_height·k₀, 0.85)`.
- **Impulses** add `A·exp(−0.25(r − 3τ)²)·cos(3(r − 3τ))·(1 − τ/6)` for age `τ ∈ (0, 6)`, an outward-traveling ring packet at speed `3` units/time.
- **Buoys** move horizontally with velocity `v = 0.35·Σ ω_i A_i cos θ_i · (cos dir_i, sin dir_i)`, wrapped modulo `6λ × 4λ`.
- Rendering blends `0.65·caustic + 0.35·foam`, where `caustic = (0.5 + 0.5·(h−h_min)/(h_max−h_min))^1.4` and `foam = clamp((1.8·slope − 0.18)·2.5, 0, 1)`.

## Controls
| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `wave_height` | Wave Height | 0.05 – 4.0 m, step 0.05 | 0.8 m | Target amplitude sum; rebuilds spectrum |
| `wavelength` | Wavelength | 4.0 – 120.0 m, step 1.0 | 24.0 m | Primary wavelength `λ`; scales domain `6λ×4λ`; rebuilds |
| `wind_speed` | Wind Speed | 0.0 – 30.0 m/s, step 0.5 | 8.0 m/s | Scales amplitudes by `1 + 0.8·wind/30`; rebuilds |
| `spectrum_width` | Spectrum Width | 0.05 – 1.5, step 0.05 | 0.45 | Angular spread of component directions; rebuilds |
| `gravity` | Gravity (`g`) | 0.0 – 20.0, step 0.1 | 9.81 | Gravity in dispersion `g·k`; rebuilds |
| `capillary` | Capillary (`σ`) | 0.0 – 0.2, step 0.001 | 0.074 | Surface tension term `σ·k³`; rebuilds |
| `time_scale` | Time Scale | 0.1 – 3.0, step 0.05 | 1.0 | Simulation speed multiplier |
| `resolution` | Grid Resolution | 32 – 320, step 8 | 160 | Max render grid resolution along width |
| `seed` | Seed | 1 – 9999, step 1 | 1337 | LCG seed for phases, directions, and buoy positions |

### Presets
- **`swell` — Swell** (`h=0.7 m, λ=48 m, wind=5, spread=0.25, cap=0.074`): long, narrow-band, nearly unidirectional swell.
- **`storm_sea` — Storm Sea** (`h=1.8 m, λ=22 m, wind=24, spread=0.9, cap=0.074`): high amplitude, wide directional spread, strong steepness and foam.
- **`rogue_wave` — Rogue Wave** (`h=2.6 m, λ=36 m, wind=14, spread=0.55, cap=0.074`): large-amplitude multi-component interference producing sharp localized crests.
- **`capillary_ripples` — Capillary Ripples** (`h=0.15 m, λ=5 m, wind=2, spread=1.2, cap=0.15`): short wavelengths with elevated surface tension, dominated by capillary dispersion.
- **`ship_wake` — Ship Wake** (`h=0.9 m, λ=14 m, wind=10, spread=0.35, cap=0.074`): includes a decaying ring impulse at `(1.5λ, 2.0λ)` on top of the directional spectrum.

## Metrics and How to Read Them
- **Wave Height:** current `wave_height` parameter in metres.
- **Steepness:** nominal `h·k = 2π·wave_height/wavelength` (capped at `9.99`); values approaching `~0.44` signal wave breaking in real seas.
- **Wave Energy (primary):** `E = Σ ½ g A_i²` in `J/m²` (gravity contribution only). Scales quadratically with wave height.
- **Period:** linear wave period `T = 2π / ω(k₀)` in seconds for the primary wavenumber `k₀`.
- **Steps:** number of simulation frames advanced.

## Guided Experiments
1. **Dispersion: gravity vs. capillary waves.** Load `swell` and note the `Period`. Switch to `capillary_ripples` and compare `Period` and visible ripple spacing. Then set `gravity = 0.0` on `capillary_ripples` and then `capillary = 0.0`. *Question: which term dominates phase speed at short wavelength `λ = 5 m`?*
2. **Steepness and rogue interference.** Load `rogue_wave`, watch the white foam ridges appear on sharp crests. Reduce `spectrum_width` from `0.55` to `0.1` and increase it to `1.5`. *Question: how does narrowing the angular spread change the coherence of large crests?*
3. **Impulse wake and buoy drift.** Load `ship_wake` and watch the expanding ring wave pass through the buoys. Click elsewhere on the canvas to launch a second impulse. *Question: why do the buoys move horizontally with the crests rather than vertically on the 2D top-down view?*

## Model Limitations
- Surface elevation is a closed-form superposition of 12 linear/weakly nonlinear components (not a PDE fluid solver); no wave–wave energy transfer or breaking dissipation.
- Buoys use a simplified horizontal orbital advection `0.35·ω·A·cos θ` on a 2D plane; they do not bob vertically or follow full Gerstner trajectories.
- `Wave Energy` ignores capillary energy and nonlinear cross-terms, and the surface is periodic only visually via wrapping of buoys/render sampling.
- `resolution` changes only the render grid sampling, not the analytic spectrum physics.
