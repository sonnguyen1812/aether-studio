# Falling Sand Automaton

## 1. What You See on Screen
A 2D cellular-automaton particle sandbox on a coarse grid (up to 140×100 cells) rendered with a fixed material palette: tan sand grains, blue water, gray stone walls, dark brown oil, orange/white-hot fire, pale blue-white steam, green plant, and a dark background. Grains fall, pile, flow, burn, evaporate, condense, and grow in real time as you paint with the mouse.

## 2. Physical & Mathematical Mechanism
- **Automaton update:** `x(t+1) = F(x(t), neighbors); sand/water/oil settle downward, fire/steam rise`.
- **Substeps & ordering:** Each frame runs `clamp(round(steps_per_frame · time_scale), 1, 8)` substeps. Each substep uses alternating left/right scan parity to avoid directional bias, with two passes:
  1. **Bottom-to-top:** Sand, Water, and Oil move (swapping into movable targets, guarded by a `moved` mask).
  2. **Top-to-bottom:** Fire, Steam, and Plant update.
- **Powder & liquids:** Sand moves straight down (or diagonally down-left/right in random order) into Empty, Water, Oil, or Steam, so it sinks through fluids. Water falls and spreads horizontally up to 4 cells (biased by `wind` beyond ±0.25); Oil spreads up to 2 cells. When `gravity ∈ (0, 1)`, sand movement is gated stochastically with probability `gravity`; `gravity = 0` freezes sand.
- **Combustion & phase change:** Fire checks 4 neighbors: ignites Oil with probability `0.28·temperature` and Plant with `0.22·temperature`; touching Water turns fire into Steam and converts water to Steam with probability `0.6·temperature`. Otherwise fire loses 1 life per substep and vanishes at `life ≤ 1`.
- **Steam & growth:** Steam rises (wind-biased when `|wind| > 0.15`), decrements life, and condenses back to Water at `life ≤ 1`. Plant consumes an adjacent Water cell into Plant with probability `0.004·temperature` per substep.
- **Interaction:** Left-drag paints the selected material with a circular brush (`brush_radius`); right-drag erases to Empty; mouse wheel changes brush radius by ±1.

## 3. Controls & Presets
| Key | Label | Range / Options | Step | Default |
|---|---|---|---|---|
| `material` | Material | `sand`, `water`, `wall`, `oil`, `fire`, `steam`, `plant`, `empty` | — | `sand` |
| `brush_radius` | Brush Radius | 1–20 | 1 | 5 |
| `gravity` | Gravity | 0.0–2.0 | 0.1 | 1.0 |
| `steps_per_frame` | Steps / Frame | 1–4 | 1 | 2 |
| `wind` | Wind | −1.0–1.0 | 0.05 | 0.0 |
| `temperature` | Temperature / Life | 0.2–2.0 | 0.1 | 1.0 |
| `time_scale` | Time Scale | 0.25–4.0 | 0.25 | 1.0 |
| `seed` | Seed | 1–9999 | 1 | 1337 |
| `clear` | Clear Grid | button | — | — |

**Presets:**
- `hourglass` (Hourglass): Funnel walls with a narrow neck and sand reservoir in the upper chamber (default on reset).
- `waterfall` (Waterfall): Basin with ledges, left-side reservoir, and a falling stream channel.
- `terrarium` (Terrarium): Enclosed tank with a wavy sand bed, central water pool, plants, and oil pocket.
- `volcano` (Volcano): Sloped mountain walls holding an oil chamber ignited by fire at the summit, flanked by water pools.
- `oil_fire` (Oil & Fire): Layered oil-over-water basin with two fire blocks and a nearby plant structure.
- `sandbox` (Sandbox): Split chamber with sand, water, oil, and plant blocks for open-ended testing.

## 4. Metrics & How to Read Them
- **Sand / Water / Fire / Steam:** Current cell counts of each reactive material; tracks mass conservation (sand/water) and active combustion/evaporation.
- **Active Cells (primary):** Cells that swapped or updated during the last substep; drops toward 0 once a scene settles.
- **Steps:** Total substeps executed since reset.
- **Mean Fill:** Percentage of grid cells that are non-empty (walls, fluids, solids, and gases combined).

## 5. Guided Experiments
1. **Mass conservation in `hourglass`:** Run with `steps_per_frame = 2`, then raise `steps_per_frame = 4` and `time_scale = 2.0`. Compare the `Sand` count before and after flow — does the discrete swap rule conserve mass exactly?
2. **Wind-driven steam advection:** Load `volcano` or paint `fire` next to `water` with `temperature = 1.5`. Set `wind = -1.0`, then `+1.0`. Watch `Steam` rise diagonally and note how `wind` also biases liquid horizontal spreading.
3. **Freezing / slow-motion granularity:** Load `sandbox` and lower `gravity` to 0.2 while keeping `steps_per_frame = 2`. Observe how sand piles flatten more smoothly or stall, and how `Active Cells` behaves as motion becomes intermittent.

## 6. Model Limitations
- Cell transitions are discrete swap/overwrite rules on a 2D grid rather than Navier–Stokes or rigid-body mechanics; there is no pressure, inertia, viscosity, or heat diffusion field.
- Liquid spreading uses a fixed horizontal range (4 cells for water, 2 for oil) per substep and depends on scan order, producing approximate rather than true hydrostatic equilibrium.
- `gravity > 1.0` behaves identically to `gravity = 1.0` (always moving), and `temperature` scales probabilistic reaction rates and initial fire lifetimes rather than modeling thermal transport.
