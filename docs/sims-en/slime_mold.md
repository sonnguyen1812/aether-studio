# Slime Mold (*Physarum polycephalum*)

## What You See on Screen
A copper-toned cellular field simulating four distinct *Physarum* behaviors on discrete grids. In **Foraging** and **Memory**, thousands of virtual agents weave glowing nutrient trails that coalesce into branching vein networks connecting food patches (bright spots) around or through a dim bitter-repellent strip. **Maze** shows a braided 48×32 maze whose open corridors brighten where adaptive tubes thicken between source and sink. **Shuttle Streaming** renders a 16×12 vascular lattice where thickened tubes pulse with alternating direction as phase-coupled oscillators drive flow. Left-click stamps food; right-click stamps repellent (in Foraging/Memory modes).

## Physical and Mathematical Mechanism
The simulation implements four coupled sub-models from the `Physarum` literature:

```
dD/dt = |Q|^γ - μ D,    Q = (D/L) Δp,    ∂Φ/∂t = D∇²Φ - δΦ + deposit,    θ' = θ ± Δθ
```

- **Foraging (Jones 2010 PTS):** Each agent senses three points (forward, `±sensor_angle_deg`) at distance `sensor_offset`: `S = trail·(1 + 2·food) - 3·repel·(1 - 0.9·h)`. It keeps heading if forward is largest, turns randomly `±turn_angle_deg` if forward is smallest, or turns toward the larger side. Moving deposits `1 + 0.5·food` into the 160×120 trail field, which then diffuses via a 5-point blur weighted by `diffusion` and decays by `1 - decay·scale`.
- **Maze Solver (Tero–Nakagaki):** A randomized braided maze (`48×32`) connects source `(1,1)` to sink `(45,29)`. Each frame runs 30 Kirchhoff pressure-relaxation sweeps (`c = D/L`, source `b = 1`, sink `0`), computes flux `Q_e = (D_e/L_e)(p_u - p_v)`, and updates conductance `D_e += 0.08·scale·((|Q_e|/Q_ref)^γ - μ·D_e)`, clamped to `[1e-4, 200]`.
- **Shuttle Streaming:** On a 16×12 grid with Poiseuille conductance `c = r^4`, local actomyosin oscillators with phases `φ_i` (natural frequency `ω_i ≈ 2π/60`) generate pressure sources `-v0·ω_i·cos(φ_i)·(0.4 + 0.6x)` at `v0 = 0.6`. Twenty Gauss–Seidel sweeps solve Kirchhoff pressure (`p[0] = 0`); edge radii adapt by shear stress `τ = |Q|/(r^3 + 0.05)`, `r += 0.02·scale·(τ - 0.4r)`, and phases couple via `φ' = ω + 0.8·mean_nbr sin(φ_v - φ_u)`.
- **Memory & Habituation:** PTS agents cross a 9-cell bitter strip toward food at `(85%, 50%)`. Every `stimulus_period` steps, cycles 0–2 deliver a "dry shock" (first 4 steps: speed 0.4, no trail deposit), while cycle 3 withholds it during the last 4 steps. Habituation `h` grows in the strip (`+0.006·scale·(1-h)` when strip is on 6 of 8 cycles) and decays when off (`-0.002·scale·h`), reducing repellent weight to `(1 - 0.9h)`.

## Controls and Presets

| Key | Meaning | Range | Step | Default |
|---|---|---|---|---|
| `behavior_mode` | `foraging`, `maze`, `streaming`, or `memory` | Select | — | `foraging` |
| `agents` | Number of PTS agents (resets Foraging/Memory) | 500–8000 | 500 | 3500 |
| `sensor_angle_deg` | Left/right sensor cone half-angle | 5–90° | 1 | 22.5° |
| `sensor_offset` | Forward sensor distance in cells | 2–30 | 0.5 | 9.0 |
| `turn_angle_deg` | Angle turned per PTS steering decision | 5–90° | 1 | 45° |
| `decay` | Trail evaporation rate δ | 0.005–0.15 | 0.005 | 0.04 |
| `diffusion` | Trail blur/diffusion fraction | 0–1 | 0.05 | 0.35 |
| `flow_gamma` | Tero conductance feedback exponent γ | 1.0–2.5 | 0.05 | 1.8 |
| `mortality` | Tero tube pruning rate μ | 0.05–1.0 | 0.05 | 0.35 |
| `stimulus_period` | Steps per dry-shock cycle in Memory mode | 10–120 | 5 | 30 |
| `time_scale` | Simulation speed multiplier | 0.1–4.0 | 0.1 | 1.0 |
| `seed` | PRNG seed (resets layout) | 1–9999 | 1 | 1337 |

**Presets:**
- `foraging_network` — **Foraging Network:** PTS foraging among three food patches, no repellent.
- `chemotaxis` — **Chemotaxis & Aversion:** Foraging with a vertical repellent barrier splitting the arena.
- `maze` — **Maze Shortest Path:** Tero–Nakagaki adaptive conductance solver on a braided maze.
- `shuttle` — **Shuttle Streaming:** 16×12 peristaltic oscillator network with pressure-driven flow reversal.
- `habituation` — **Habituation & Memory:** Bitter-strip crossing with periodic dry shock, habituation, and anticipation.

## Metrics and How to Read Them
- **Mode:** Active behavior mode; **Steps:** frames elapsed.
- **Trail Mass:** Mean trail value (Foraging/Memory), mean conductance `D` (Maze), or mean tube radius `r` (Streaming).
- **Food Reached:** Fraction of food cells covered by trail (`trail > 0.2`), in Foraging/Memory.
- **Active Veins:** Trail cells `> 0.15` (Foraging/Memory) or edges with `D > 0.1·max(D)` (Maze); primary metric in Maze.
- **Path Length:** BFS hop distance from source to sink over active maze tubes.
- **Mean Flow:** Mean absolute flux `|Q|` (Maze/Streaming); primary metric in Streaming.
- **Flow Reversal:** Normalized net horizontal flow in `[-1, 1]`; sign alternates each streaming cycle.
- **Sync Order:** Kuramoto phase coherence `|Σ e^{iφ}| / N` in `[0, 1]` (Streaming).
- **Habituation / Anticipation:** Mean agent habituation in `[0, 1]` (primary metric in Memory) and withheld-shock indicator (`1.0` during window, then decaying).

## Guided Experiments
1. **Shortest-path pruning:** Run `maze` and watch `Active Veins` and `Path Length` over time while sweeping `flow_gamma` from 1.2 to 2.4. *Question:* How does stronger flux nonlinearity γ accelerate pruning of dead-end loops?
2. **Oscillation reversal:** Start `shuttle` and monitor `Flow Reversal` and `Sync Order`. *Question:* How does the network transition from desynchronized oscillation to coherent, periodically reversing shuttle flow?
3. **Habituation and anticipation:** Run `habituation` and record `Habituation` across several `stimulus_period` cycles, then lower `stimulus_period` to 15. *Question:* Does habituation rise after the shock stops, and how does anticipation appear at the end of cycle 3?

## Model Limitations
- Foraging and Memory use toroidal wrapping (agents exiting one edge re-enter the opposite), while Maze uses a fixed `48×32` topology and Streaming a coarse `16×12` grid.
- Memory mode encodes dry-shock avoidance as a speed/deposit reduction with per-agent habituation scalars, not explicit membrane electrophysiology.
- Tero maze conductance updates use a single fixed `0.08` rate and 30 pressure sweeps per frame rather than full physical time-continuous Poiseuille flow.
- Parameters for inactive modes are stored but only affect their respective mode; changing `behavior_mode` or `agents` resets the active simulation.
