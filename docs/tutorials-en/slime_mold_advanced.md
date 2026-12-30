# Advanced Tutorial: Physarum Slime Mold (`slime_mold`)

This hands-on tutorial covers all four models in `slime_mold` — **foraging**, **maze**, **streaming**, and **memory** — on a `160 × 120` toroidal grid (`19,200` cells, `copper` colormap). You will set exact controls, read the live telemetry, and design controlled experiments with reproducible analysis.

---

## 1. Shared Setup and Controls

Every run computes `scale = clamp(dt · 60, 0.25, 2.0) · time_scale`. At `60 fps` (`dt = 1/60`) and `Time Scale = 1.0`, `scale = 1`. Metric magnitudes depend on `dt` and `Time Scale`, so **hold both fixed** for cross-run comparisons.

| Control | Range (step) | Default | Used by |
|---|---|---|---|
| `behavior_mode` | `foraging`, `maze`, `streaming`, `memory` | `foraging` | all |
| `agents` | `500..8000` (500) | `3500` | foraging, memory |
| `sensor_angle_deg` | `5..90` (1) | `22.5` | foraging, memory |
| `sensor_offset` | `2..30` (0.5) | `9` | foraging, memory |
| `turn_angle_deg` | `5..90` (1) | `45` | foraging, memory |
| `decay` | `0.005..0.15` (0.005) | `0.04` | foraging, memory |
| `diffusion` | `0.0..1.0` (0.05) | `0.35` | foraging, memory |
| `flow_gamma` | `1.0..2.5` (0.05) | `1.8` | maze |
| `mortality` | `0.05..1.0` (0.05) | `0.35` | maze |
| `stimulus_period` | `10..120` (5) | `30` | memory |
| `time_scale` | `0.1..4.0` (0.1) | `1.0` | all |
| `seed` | `1..9999` (1) | `1337` | all |

**Presets (5):** `foraging_network` (foraging), `chemotaxis` (foraging + central repel strip), `maze` (maze), `shuttle` (streaming), `habituation` (memory).

**Reset rules:** loading a preset, changing `behavior_mode`, changing `seed`, or changing `agents` (in foraging/memory) resets the run. Sensor, trail, flow, mortality, period, and time-scale edits apply live — press Reset after changing them to start from `Steps = 0`.

**Pointer tools (foraging and memory only):** left-click/drag stamps `food` (radius 8, amount 1.0); right-click/drag stamps `repel` (radius 8, amount 1.0). They are ignored in `maze` and `streaming`.

**Metric vocabulary (11 live fields):** `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`. Blank/unused metrics read `0`; the primary metric is `Trail Mass` (foraging), `Active Veins` (maze), `Mean Flow` (streaming), `Habituation` (memory).

---

## 2. Mode 1 — Foraging (`foraging_network` and `chemotaxis`)

**Model:** Jones (2010) particle transport system. Each agent samples trail `S = Φ(1 + 2F_food) − 3Φ_repel` at front, front-left (`θ − SA`), and front-right (`θ + SA`) at distance `s = sensor_offset`. It keeps heading if `F` is largest, turns randomly by `±RA` if `F` is smallest, and otherwise turns toward the larger side by `RA`. Deposits are `(1 + 0.5F_food)·scale` (capped at `40`); the trail field updates by `((1 − D)Φ + D·blur) · keep`, `keep = 1 − decay·scale`.

**Layout:** three radius-7 food discs at `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; agents spawn on a radius-12 ring around centre. `chemotaxis` adds a full-height `repel = 1` strip at `x ∈ [W/2 − 3, W/2 + 3)` (6 columns).

**Reading metrics:**
- `Trail Mass`: mean trail over all `19,200` cells.
- `Food Reached`: fraction of cells with `food > 0.5` that also have `trail > 0.2`.
- `Active Veins`: count of cells with `trail > 0.15`.

**Controlled experiments:**
1. **Network consolidation (`foraging_network`):** Start from defaults (`Seed = 1337`, `Time Scale = 1.0`, `Agents = 3500`), record at steps `50, 150, 300, 500`. Expect `Trail Mass` to rise then plateau as deposit balances diffusion/decay, `Active Veins` to settle into a web, and `Food Reached` to climb toward `1.00`.
2. **One-factor sweeps:** Run A: `Agents = 500, 1500, 3500, 8000`; Run B: `Trail Decay = 0.005, 0.04, 0.15`; Run C: `Trail Diffusion = 0.0, 0.35, 0.8`. Hold everything else at defaults. Compare plateau `Trail Mass` and `Active Veins` at step 300; high decay or low density starves vein consolidation, while high diffusion blurs veins into a haze.
3. **Sensor regime test:** compare default (`SA = 22.5°`, `RA = 45°`, `SO = 9`) against `SA = 60°, RA = 30°` (moving-wave regime) and `SA = 5°, RA = 60°` (suppressed path following). Record `Food Reached` and `Active Veins` at steps `50, 150, 300`.
4. **Chemotaxis vs aversion:** compare `foraging_network` against `chemotaxis` at steps `50, 100, 200`. Expect slower early `Food Reached` and a no-trail gap across the barrier columns (`−3·repel` dominates). At step 60 in a third run, right-click a repellent band across the side gaps; verify local `Active Veins` dip and redirection.

**Analysis:** Plot `Trail Mass` and `Food Reached` against `Steps`. Since `keep = 1 − decay·scale`, the equilibrium trail scales inversely with `decay`; higher `agents` raises the deposit source per cell and expands `Active Veins`, while `Food Reached` can keep rising after `Active Veins` saturates.

---

## 3. Mode 2 — Maze Solver (`maze`)

**Model:** Tero–Kobayashi–Nakagaki adaptive conductance network on a `48 × 32` grid (`23 × 15` logical cells). A seeded DFS maze is braided by removing ~35% of interior walls, creating loops. Open cells connect by 4-neighbor edges of length `L ∈ [1.0, 1.15)` with initial conductance `D = 1.0`; source is `(1, 1)` and sink is `(45, 29)`. Each step solves pressures via 30 SOR iterations (`ω = 1.5`, `p_sink = 0`, `b = 1` at source), computes `Q_e = (D_e/L_e)(p_u − p_v)`, and updates:

`D_e ← clamp(D_e + 0.08·scale·(min((|Q_e|/q_ref)^γ, 50) − μ·D_e), 1e-4, 200)`

where `q_ref = mean(|Q_e|)`, `γ = flow_gamma`, `μ = mortality`.

**Reading metrics:**
- `Active Veins`: number of edges with `D > 0.1·max(D)` and `D > 1e-3`.
- `Path Length`: BFS hop count from source to sink over active edges (`D ≥ 0.15·max(D)`); falls back to the precomputed `shortest` hop count if disconnected.
- `Trail Mass`: mean conductance `D` across edges.
- `Mean Flow`: the flux reference `q_ref`. `Flow Reversal` and `Sync Order` remain `0`.

**Controlled experiments:**
1. **Nonlinearity bifurcation:** run `maze` with `Mortality μ = 0.35` and `Flow Nonlinearity γ = 1.0` (A), `1.8` (B), `2.5` (C); record at steps `40, 80, 120, 200`. At `γ = 1.0` the mesh stays diffuse with high `Active Veins`; at `γ > 1` high-flux edges are amplified while weak edges decay toward `1e-4`, lowering `Active Veins` and `Trail Mass` and pulling `Path Length` down toward `shortest`.
2. **Maintenance cost:** fix `γ = 1.8`, sweep `μ = 0.05, 0.35, 1.0`. Higher `μ` prunes dead ends faster and lowers steady `Trail Mass`, but check whether `Path Length` jumps back to `shortest` (meaning the active subgraph disconnected).
3. **Seed and time-scale controls:** repeat defaults with `Seed = 42` and `Seed = 2025` (regenerates DFS walls and edge lengths, changing `shortest`); run defaults with `Time Scale = 2.0` and compare trajectories by step count.

**Analysis:** `Mean Flow` should settle positive in all runs. Because `Path Length` is unweighted BFS hops, it can only decrease when active edges prune; compare converged `Path Length` against the seed-specific `shortest` floor, and verify `Time Scale = 2.0` reaches the same qualitative state in about half the steps.

---

## 4. Mode 3 — Shuttle Streaming (`shuttle`)

**Model:** peristaltic actomyosin network on a `16 × 12` grid (`192` nodes, `356` edges) with initial edge radii `r = 0.8`. Each node oscillates at `ω_i = (2π/60)(1 + 0.05(rand − 0.5))` (±2.5% spread; fixed ~60-step period, independent of `stimulus_period`) and couples diffusely via Kuramoto (`K = 0.8`, degree-normalized). Each step solves 20 SOR iterations (`ω = 1.4`, node 0 pinned to `p_0 = 0`) with conductance `c = r^4` and actomyosin source `q_i = −0.6·ω_i·cos(φ_i)·(0.4 + 0.6·x_i)`. Flux `Q_e = c_e(p_u − p_v)` drives wall-shear adaptation:

`τ = |Q_e| / (r_e^3 + 0.05)`,  `r_e ← clamp(r_e + 0.02·scale·(τ − 0.4·r_e), 0.15, 2.2)`

**Reading metrics:**
- `Sync Order`: Kuramoto order parameter `r = |Σ e^{iφ_i}| / 192 ∈ [0, 1]` (starts near `~0.85` from the column phase ramp `φ_i = 0.12x`, then approaches `1`).
- `Mean Flow`: mean `|Q_e|` over edges, oscillating at the ~60-step period.
- `Flow Reversal`: signed horizontal flux ratio `Σ_h Q_e / Σ_h |Q_e| ∈ [-1, 1]`; sign gives global direction and flips each half-cycle.
- `Trail Mass`: mean edge radius `r`. `Active Veins` and `Path Length` remain `0`.

**Controlled experiments:**
1. **Reversal and locking:** run `shuttle` at defaults (`Time Scale = 1.0`, `Seed = 1337`); sample every 5–10 steps through steps `30, 60, 90, 120, 180` to resolve the oscillation. Compare with `Time Scale = 2.0` and `Seed = 42`. Count steps between consecutive `Flow Reversal` zero-crossings and compare to `2π/ω ≈ 60` (reversals occur roughly every half-period).
2. **Radius homeostasis:** run defaults against `Time Scale = 4.0` and `Seed = 7`; record `Trail Mass`, `Mean Flow`, `Flow Reversal`, `Sync Order` at steps `30, 60, 120, 180, 240`. `Trail Mass` starts at `0.800` and drifts toward the equilibrium where average `τ ≈ 0.4·r`, bounded by `[0.15, 2.2]`.

**Analysis:** Check whether `Flow Reversal` amplitude stays large as `Sync Order → 1`; phase locking turns local noise into coherent network-wide reversals. Note `Time Scale` scales both phase evolution and radius update, so higher values compress the same evolution into fewer steps.

---

## 5. Mode 4 — Memory and Habituation (`habituation`)

**Model:** foraging PTS with a full-height bitter strip (`repel = 1`, 9 columns `x ∈ [W/2 − 4, W/2 + 4]`, i.e. columns `76..=84`), a radius-8 food disc at `(0.85W, 0.5H)`, and agents spawned on a radius-8 ring at `(0.34W, 0.5H)`. Let `P = max(round(stimulus_period), 5)`, `cycle = steps / P`, `pos = steps % P`.
- **Strip schedule:** active while `(cycle mod 8) < 6` (6 cycles on, 2 cycles off).
- **Dry-shock windows:** defensive (`speed = 0.4·scale`, no deposit) during `cycle < 3 && pos < 4` (first 4 steps of cycles 0–2) and during the withheld window `cycle == 3 && pos ≥ P − 4`.
- **Habituation:** each agent carries `h_i`. Inside the exposure band `|x − W/2| ≤ 14` (columns `66..=94`) with the strip on, `h_i += 0.006·scale·(1 − h_i)`; while the strip is off, `h_i −= 0.002·scale·h_i`. Avoidance penalty scales as `(1 − 0.9·h_i)`. `Habituation` is the mean `h_i`.

**Reading metrics:**
- `Habituation`: mean per-agent `h_i ∈ [0, 1]`.
- `Anticipation`: `0.00` in cycles 0–2, `1.00` during the withheld window (`3P − 4 … 3P − 1`), otherwise decays `×0.9` per step.
- `Food Reached`, `Trail Mass`, `Active Veins` track foraging coverage across the barrier.

**Controlled experiments:**
1. **Habituation and spontaneous recovery:** set `Stimulus Period = 30`, `Time Scale = 1.0`, `Agents = 3500`, `Seed = 1337`. Record at steps `60, 120, 180` (strip switches off at step 180), `210` (mid-recovery), `240` (strip returns), `270`. `Habituation` rises through cycles 0–5, decays ~11% over the 60-step off window (cycles 6–7), then resumes rising. Check whether `Food Reached` improves as the barrier penalty weakens.
2. **Anticipation period scaling:** run `Stimulus Period = 15`, `30`, and `60` (reset each). Withheld window shifts to steps `3P − 4 … 3P − 1`: `56–59` (`P = 15`), `116–119` (`P = 30`), `176–179` (`P = 60`). Record at `2P` (mid-training), `3P − 5`, `3P − 2`, `3P`, `3P + 5`, `3P + 15`. `Anticipation` should jump to `1.00` for exactly 4 steps and decay geometrically (`0.90, 0.81, 0.73, …`); `Habituation` at the pulse scales with cumulative exposure `~3P`, so `P = 15` is lowest.

**Analysis:** Spontaneous recovery during off cycles and the pre-schedule pulse show that habituation is modelled as reversible scalar memory (`+0.006` gain vs `−0.002` decay), not permanent sensory loss. Because the schedule is hard-coded 6-on/2-off and `Anticipation` is a windowed indicator, use it as a stylized proxy for Boisseau et al. (2016) and Saigusa et al. (2008) rather than a learned predictor.

---

## 6. Good Practice Checklist

- Fix `Seed = 1337`, `Time Scale = 1.0`, and `dt = 1/60` before every comparison; change one control per sweep.
- Press Reset after editing live controls so `Steps` starts at `0`.
- Record only mode-relevant metrics in a table (`Steps` + primary metric + diagnostic metric); treat `0` fields as inapplicable.
- For graph modes, inspect the rendered field alongside telemetry: maze brightness follows `ln(1 + max D)`, streaming brightness combines radius and `tanh(6Q)`.
