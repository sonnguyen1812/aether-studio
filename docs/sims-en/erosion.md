# Hydraulic Terrain Erosion

**Category:** Geophysics · **Preset metric:** Total Eroded · **Default colormap:** copper

## What You See on Screen

A top-down hill-shaded heightmap (colored with the active colormap, default copper) where high ridges appear bright and valleys dark. Slope-based directional lighting emphasizes carved channels, while cells with accumulated water are tinted bright blue `(40, 140, 230)` as temporary wet streaks tracing recent droplet paths.

Left-clicking or dragging injects concentrated water droplets at the pointer (6 on click, 3 per drag move, and 8 jittered droplets per frame while held). The mouse wheel adjusts the global droplet spawn rate (`droplets_per_frame`) in steps of ±8.

## Physical and Mathematical Mechanism

The simulator applies particle-based hydraulic erosion to a procedural fractal heightmap generated from 5-octave fBm value noise:

```
capacity = max(-Δh · v · w, c_min); erode = min((capacity − s)·k_e, −Δh)
```

Each spawned droplet starts at a random grid cell with `speed = 1`, `water = 1`, `sediment = 0`, and `direction = (0, 0)`, then takes up to 48 unit steps:

1. **Gradient steering:** sample bilinear height and gradient `(gx, gy)` at the current cell; update `dir = inertia·dir − (1 − inertia)·grad` and normalize. Exit if the gradient vanishes or the next position leaves `[0, w−2) × [0, h−2)`.
2. **Height change:** compute `Δh = h_next − h_cur` along the step and flow capacity `capacity = max(−Δh · speed · water · 4, 0.001)`.
3. **Deposit or erode:**
   - If uphill (`Δh > 0`) or carrying more than capacity (`sediment > capacity`), deposit via bilinear spread: `min(Δh, sediment)` when climbing, otherwise `min((sediment − capacity)·k_d, sediment)`.
   - Otherwise erode `min((capacity − sediment)·k_e·0.5, −Δh)` and add it to carried sediment.
4. **Speed and water:** `speed = min(√(speed² + 4·(−Δh)), 8)`; `water ← water·(1 − evaporation)`; exit if `water < 0.01`. Mark the water overlay at the new cell.
5. **End of path:** deposit half of any remaining sediment at the final position.

Between frames, the water overlay decays by `×0.985` and `droplets_per_frame` new droplets are launched. Terrain heights are clamped to `[0, 4]`.

## Controls and Presets

| Control | Meaning | Range (step) | Default |
|---|---|---|---|
| `droplets_per_frame` | Random droplets spawned each frame | 1–256 (1) | 96 |
| `erosion_rate` | Erosion coefficient `k_e` | 0.05–1.0 (0.01) | 0.35 |
| `deposition_rate` | Deposition coefficient `k_d` | 0.05–1.0 (0.01) | 0.25 |
| `evaporation` | Fraction of water lost per droplet step | 0.001–0.1 (0.001) | 0.01 |
| `inertia` | Momentum vs. downhill steering (0 = pure gradient) | 0.0–0.99 (0.01) | 0.05 |
| `terrain_roughness` | Roughness weight in procedural terrain (resets) | 0.0–1.0 (0.01) | 0.6 |
| `seed` | Noise seed for terrain generation (resets) | 1–9999 (1) | 1337 |
| `reset` | Regenerate terrain from current preset, seed, roughness | button | — |

**Presets:**

- `alpine_peaks` (*Alpine Peaks*): ridged fBm peaks; 96 drops, `k_e = 0.35`, `k_d = 0.25`, evap 0.01, inertia 0.05, roughness 0.6.
- `canyon_river` (*Canyon River*): diagonal river valley; 128 drops, `k_e = 0.45`, `k_d = 0.20`, evap 0.008, inertia 0.02, roughness 0.45.
- `volcanic_island` (*Volcanic Island*): central cone with crater; 104 drops, `k_e = 0.35`, `k_d = 0.30`, evap 0.012, inertia 0.08, roughness 0.5.
- `sand_dunes` (*Sand Dunes*): periodic dune ridges; 48 drops, `k_e = 0.15`, `k_d = 0.50`, evap 0.02, inertia 0.25, roughness 0.35.
- `badlands` (*Badlands*): terraced plateaus; 128 drops, `k_e = 0.50`, `k_d = 0.15`, evap 0.006, inertia 0.01, roughness 0.55.

## Metrics and How to Read

- **Total Eroded** (primary): cumulative sediment carved from the heightmap.
- **Sediment in Transit**: erode-minus-deposit balance currently un-deposited (clamped ≥ 0).
- **Mean Height / Max Height**: global average and peak elevation.
- **Roughness Variance**: global height variance `⟨h²⟩ − ⟨h⟩²`.
- **Droplets / Steps**: total droplets simulated and frames elapsed.

## Guided Experiments

1. **Peaks to valleys** — Run `alpine_peaks` (96 drops/frame) for several seconds, then `badlands` (128 drops/frame, high erosion 0.50, low deposition 0.15). *Observe:* bright ridges are lowered (`Max Height` falls) while fine dendritic channels and blue flow trails form; `Total Eroded` climbs steadily. *Question:* Why does `Roughness Variance` first change rapidly and later evolve more slowly as valleys fill with sediment?
2. **Dune smoothing vs. river carving** — Compare `sand_dunes` (low erosion 0.15, high deposition 0.50, high inertia 0.25) against `canyon_river` (erosion 0.45, deposition 0.20, inertia 0.02). *Observe:* `sand_dunes` smooths ridges into shallow troughs, whereas `canyon_river` cuts a sharp winding channel into the central diagonal valley. *Question:* How does increasing `inertia` change whether streams follow steepest descent or overshoot into meanders?
3. **Hand-carved gully** — In `alpine_peaks`, hold left-click along a ridge and scroll the wheel up to boost `droplets_per_frame`. *Observe:* a blue wet halo and incised channel appear directly under the cursor. *Question:* What happens to deposition downstream when you raise `evaporation` from 0.01 to 0.08 — do droplets stop sooner and dump sediment closer to the source?

## Model Limitations

- Droplets are independent particles processed sequentially; there is no coupled shallow-water PDE, pressure-driven flow, or flow-accumulation field, and the water buffer is purely visual.
- `terrain_roughness` only affects initial procedural generation at reset, not erosion dynamics; terrain height is artificially bounded in `[0, 4]`, and there is no uplift, thermal talus erosion, or real drainage boundaries.
