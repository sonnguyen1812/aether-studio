# Traffic Flow CA

**Category:** Complex Systems · **Preset metric:** Flow (`cars/cell·step`) · **Default colormap:** copper

## What You See on Screen

A top-down view of a multi-lane ring road divided into 2–6 horizontal lanes, each 160 cells long and wrapping periodically from right to left. Dashed grey lines separate the lanes against a dark asphalt background. Cars appear as colored rectangles spanning roughly one cell:

- **Human-driven cars** are copper/orange, brightening as speed rises toward the speed limit.
- **Autonomous cars** are cyan/blue, shifting from deep blue when slow to bright cyan at high speed.
- **Accident vehicles** (in the `phantom_jam` preset) are bright red and permanently stationary.

Clicking or dragging on the canvas toggles a car at the nearest cell: clicking an empty cell spawns a stopped car (marked autonomous with probability `autonomous_fraction`), and clicking an occupied cell removes it.

## Physical and Mathematical Mechanism

The simulator implements a multi-lane **Nagel–Schreckenberg** cellular automaton on a periodic ring of length `L = 160` per lane, updated in discrete ticks:

```
v ← min(v + 1, v_max, gap); p_brake ⇒ v − 1; x ← x + v (mod L)
```

Each tick runs two phases:

1. **Lane changing** (when enabled): scanning lanes bottom-up, a car checks adjacent lanes `±1` at the same cell. If the adjacent cell is empty and the forward gap in that lane exceeds the current gap by more than 1 cell (`g > best_gap + 1`), it switches to the lane with the largest gap. Accident vehicles do not change lanes.
2. **Speed update and motion**: accident vehicles stay at `v = 0`. Otherwise each car accelerates (`v = min(v + 1, v_max)`), brakes to avoid collision (`v = min(v, gap − 1)`), and — if `v > 0` — brakes randomly with probability `brake_prob` for human drivers or `0.3 · brake_prob` for autonomous cars. The car then advances `v` cells modulo 160; a guard prevents collisions if a target cell is occupied.

Time is accumulated via `dt × time_scale × 20` ticks per second (capped at 16 ticks per frame). Initial placement uniformly samples `density × lanes × 160` cells with initial speeds in `0..=v_max`.

## Controls and Presets

| Control | Meaning | Range (step) | Default |
|---|---|---|---|
| `density` | Fraction of road cells initially occupied (triggers reset) | 0.02–0.85 (0.01) | 0.20 |
| `v_max` | Maximum speed in cells/step (caps existing speeds) | 1–10 (1) | 5 |
| `brake_prob` | Spontaneous random braking probability per tick (human) | 0.0–0.8 (0.01) | 0.20 |
| `lanes` | Number of ring-road lanes (triggers reset) | 2–6 (1) | 4 |
| `autonomous_fraction` | Share of newly placed cars marked autonomous | 0.0–1.0 (0.01) | 0.0 |
| `lane_change` | Enable opportunistic adjacent-lane switching | on/off | on |
| `time_scale` | Simulation speed multiplier | 0.1–8.0 (0.1) | 1.0 |
| `seed` | RNG seed for initial placement and braking (triggers reset) | 1–9999 (1) | 1337 |

**Presets:**

- `free_flow` (*Free Flow*): low density (0.06), `v_max = 5`, low `brake_prob = 0.05`, 4 lanes, no autonomous cars.
- `critical_density` (*Critical Density*): density 0.32, `v_max = 5`, `brake_prob = 0.25`, 4 lanes — near the flow breakdown threshold.
- `traffic_jam` (*Traffic Jam*): density 0.68, `v_max = 5`, `brake_prob = 0.30`, 4 lanes — congested stop-and-go regime.
- `autonomous_mix` (*Autonomous Mix*): density 0.35, `v_max = 6`, `brake_prob = 0.30`, 65% autonomous cars.
- `phantom_jam` (*Phantom Jam*): density 0.25, `v_max = 5`, `brake_prob = 0.30`, 4 lanes, plus a stationary accident vehicle at lane 2, cell 80.

## Metrics and How to Read

- **Average Speed** (`cells/step`): mean speed across occupied cars. Approaches `v_max` in free flow and drops toward 0–1 in jams.
- **Flow** (`cars/cell·step`, primary): sum of all car speeds divided by total road cells (`lanes × 160`). Equals current density × average speed; peaks at intermediate density.
- **Jam Fraction** (`%`): share of cars with speed ≤ 1. Measures how much of the fleet is stalled or crawling.
- **Density**: live occupied-cell fraction (changes if you click the canvas).
- **Steps**: number of discrete cellular-automaton ticks executed.

## Guided Experiments

1. **Fundamental diagram sweep** — Load `free_flow`, record Flow and Average Speed, then switch through `critical_density` and `traffic_jam`. *Observe:* Average Speed falls while density rises; Flow rises to a maximum near critical density and then declines. *Question:* At what density does total throughput peak, and how does `brake_prob` shift that peak?
2. **Autonomous dampening** — Load `critical_density` (density 0.32, `v_max = 5`, no autonomy) and let it settle, then load `autonomous_mix` (density 0.35, `v_max = 6`, 65% autonomous). *Observe:* Cyan cars rarely brake spontaneously and break up stop-and-go waves. *Question:* Try raising `density` in a reset and varying `autonomous_fraction` — how much autonomy delays the onset of congestion?
3. **Obstacle and lane-changing trade-off** — Load `phantom_jam` (red accident at lane 2, cell 80). Watch a queue grow upstream on that lane while cars bypass it. Then turn `lane_change` off and reset the preset. *Observe:* Without lane changing the bottleneck propagates across the whole ring. *Question:* How does a single stationary vehicle create a ring-wide jam, and why does lane changing reduce it?

## Model Limitations

- Each lane is an independent 1D ring of 160 cells; road curvature and on/off-ramps are absent.
- Lane changes are applied sequentially without checking for conflicts with simultaneous neighboring lane changes, and ignore the target lane's rear gap (no collision with approaching rear traffic).
- Autonomous vehicles are modeled solely by scaling `brake_prob` by 0.3; there is no sensing, cooperative braking, or communication.
- The accident vehicle is a static immovable obstacle (`v = 0`), and all cars share the same single-cell-safe-following rule (`v ≤ gap − 1`).
