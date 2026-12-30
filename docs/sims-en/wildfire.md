# Wildfire Spread CA

## 1. What You See on Screen
A 140×100 cellular-automaton map of a hilly landscape rendered in a custom terrain-and-fire palette: height-shaded green/brown unburned fuel, bright yellow-orange active fire whose hue tracks heat, dark orange embers, gray ash, and deep-blue water/firebreaks. Fire spreads outward from an ignition point, throws downwind embers, and leaves a charred ash scar behind.

## 2. Physical & Mathematical Mechanism
- **Spread probability equation:** `P(burn) = p0 * fuel * (1 - moisture) * (1 + w·u) * exp(k * dh)`.
- **Terrain heightmap:** Generated deterministically from `seed` by summing 6 directional sine octaves (`amplitude ×0.55`, `frequency ×1.9` per octave) normalized to `[-1, 1]`.
- **Cell states:** `0` unburned fuel, `1` burning, `2` ember, `3` ash, `4` water/firebreak. Initial fuel occupies each cell with probability `fuel_density`; the rest starts as water.
- **Burn calculation:** For each unburned cell, the simulation sums over its 8 Moore neighbors that are burning or embers:
  - `base = 0.18 · max(1 − 0.9·moisture, 0.05) · (0.35 + 0.9·fuel_density)`
  - Wind alignment `max(1 + wstr · (dx/dist·cos θ + dy/dist·sin θ), 0.05)` where `wstr = clamp(wind_speed/30, 0, 1)·1.6` and θ = `wind_dir`.
  - Slope factor `clamp(1 + 4·slope_effect·(h_i − h_ni), 0.2, 4.0)` (upslope promotes spread).
  - Source strength `0.5 + 0.5·heat_ni` (or `0.6` for embers), weighted by `1/dist`. Total ignition probability is capped at `0.95` per step; newly ignited fuel starts at `heat = 0.75 + 0.25·fuel_density`.
- **Burnout & embers:** Burning cells lose `0.085` heat per step and turn to ash at `heat ≤ 0`. When `wind_speed > 2.0`, burning cells sporadically launch sparks `2–7` cells downwind into unburned fuel (`ember` state, `heat = 0.6`, decaying `0.3`/step). Unburned fuel also ignites spontaneously with probability `ignition_rate · 0.0004` per step.
- **Interaction:** Left-drag ignites fuel/ash in a radius-3 circle (`heat = 0.9`); right-drag paints water/firebreak; mouse wheel shifts `wind_dir` by ±10°.

## 3. Controls & Presets
| Key | Label | Range | Step | Default |
|---|---|---|---|---|
| `wind_dir` | Wind Direction | 0–360 deg | 1 | 45° |
| `wind_speed` | Wind Speed | 0–30 m/s | 0.5 | 8.0 m/s |
| `moisture` | Moisture | 0.0–1.0 | 0.01 | 0.25 |
| `fuel_density` | Fuel Density | 0.05–0.95 | 0.01 | 0.65 |
| `slope_effect` | Slope Effect | 0.0–2.0 | 0.05 | 1.0 |
| `ignition_rate` | Ignition Rate | 0.0–1.0 | 0.01 | 0.05 |
| `time_scale` | Time Scale | 0.25–8.0× | 0.25 | 1.5× |
| `seed` | Seed | 1–9999 | 1 | 1337 |
| `reset` | Reset | button | — | — |

**Presets:**
- `forest_fire` (Forest Fire): 45° wind at 8 m/s, moisture 0.25, fuel 0.65, slope 1.0, ignition 0.05, center ignition.
- `wind_driven` (Wind-Driven): 20° wind at 24 m/s, moisture 0.15, fuel 0.75, ignited on the left edge `(12, 50)`.
- `firebreak` (Firebreak Containment): 0° wind at 12 m/s, moisture 0.2, fuel 0.8, with a vertical 5-cell water firebreak at `x = 70` and ignition at `(35, 50)`.
- `crown_fire` (Crown Fire): 60° wind at 26 m/s, moisture 0.08, fuel 0.92, slope 1.6, ignition 0.15.
- `island_volcano` (Island Volcano): 180° wind at 10 m/s, moisture 0.2, fuel 0.9, surrounded by an elliptical ocean ring and ignited at the island center.

## 4. Metrics & How to Read Them
- **Burning Cells (primary):** Count of cells currently in state `1`; peaks during rapid spread and decays to 0 once fuel runs out.
- **Burned Fraction:** Percentage of the 14,000-cell grid in burning, ember, or ash states (`1, 2, 3`).
- **Perimeter:** Burning cells with fewer than 4 burning orthogonal neighbors; a rough proxy for fire-front length and fragmentation.
- **Peak Intensity:** Maximum `heat` among burning cells (starts near 0.75–0.95, drops as cells burn out).
- **Steps:** Total CA updates executed (`time_scale · dt` accumulator runs up to 8 steps per frame).

## 5. Guided Experiments
1. **Firebreak effectiveness:** Load `firebreak` and watch `Burned Fraction` as the front hits the vertical water strip. Now lower `wind_speed` to 0 or raise it to 25 m/s — when do embers jump the break?
2. **Moisture threshold:** Load `forest_fire` and raise `moisture` from 0.25 to 0.9 while keeping `wind_speed = 8`. Observe how `base` shrinks and the front stalls before consuming the map.
3. **Upslope vs downslope:** Load `crown_fire` and set `wind_speed = 0`, varying `slope_effect` between 0.0 and 2.0. Watch which ridges burn faster and how `Perimeter` reflects fingering along terrain contours.

## 6. Model Limitations
- Fire spread is a probabilistic discrete-neighbor CA, not a coupled fluid/combustion PDE; heat only lives on burning/ember cells and does not diffuse through air or terrain.
- Fuel does not regenerate after burning, and the heightmap is a smooth synthetic sine sum rather than real topography.
- `wind_dir` uses screen coordinates (`0°` = right, `90°` = down), and rendering uses a fixed terrain palette rather than the selected colormap.
