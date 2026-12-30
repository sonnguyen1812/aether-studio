# Slime Mold (`slime_mold`) — Quick FAQ

Ten quick answers for `crates/aether-core/src/sims/slime_mold.rs`. Full reference: [`slime-mold-faq.md`](slime-mold-faq.md) and [`slime-mold.md`](slime-mold.md).

## 1. What modes does `slime_mold` offer?
Four separate models selected by `behavior_mode`:
- `foraging` (default) — Jones (2010) multi-agent Physarum Transport System.
- `maze` — Tero–Nakagaki adaptive conductance solver on a braided maze.
- `streaming` — peristaltic actomyosin oscillators driving shuttle flow.
- `memory` — foraging PTS with bitter-barrier habituation and shock anticipation.

## 2. Which presets exist and what do they change?
Five presets: `foraging_network` (default), `chemotaxis`, `maze`, `shuttle`, and `habituation`.
`maze`/`shuttle`/`habituation` switch to `maze`/`streaming`/`memory`; `chemotaxis` stays in `foraging` and adds a vertical repellent strip at `x ∈ [W/2−3, W/2+3)`.

## 3. How does foraging work?
3,500 agents by default (range 500–8,000) on a `160 × 120` toroidal grid sample trail, food, and repellent at forward/left/right sensors (`sensor_offset = 9`, `sensor_angle = 22.5°`, `turn_angle = 45°`). The sense score is `trail·(1 + 2·food) − 3·repel`. Agents steer, advance, and deposit trail, which diffuses (`0.35`) and decays (`0.04`).

## 4. How does the maze solver converge?
On a `48 × 32` grid (randomized DFS maze with 35% wall braiding), Aether runs 30 SOR pressure iterations per step (`ω = 1.5`), computes `Q = (D/L)Δp`, and updates `dD/dt = |Q|^γ − μD` with flux normalized by mean `|Q|` and gain capped at 50 (`γ = 1.8`, `μ = 0.35`). High-flux edges thicken, dead ends decay to `1e-4`, and `Path Length` is the BFS hop count over edges with `D ≥ 0.15·max(D)`.

## 5. How does shuttle streaming work?
A `16 × 12` grid (192 nodes, 356 edges) where each node is a Kuramoto oscillator (`ω ≈ 2π/60`, ±2.5% spread, `K = 0.8`) producing a pressure source `−0.6·ω·cos φ`. Flow follows `Q = r⁴Δp` (20 SOR iterations, `p₀ = 0`) and edge radius adapts to shear `|Q|/(r³ + 0.05)`, clamped to `[0.15, 2.2]`.

## 6. How does memory mode work?
It runs foraging PTS with a repellent strip at `|x − W/2| ≤ 14` and food at `(0.85W, 0.5H)`. Each agent has habituation `h ∈ [0, 1]`, rising (`+0.006·scale·(1−h)`) inside the strip and recovering (`−0.002·scale·h`) when the strip turns off (2 of every 8 cycles). Repellent penalty is scaled by `1 − 0.9·h`. Cycles 0–2 emit a 4-step defensive pulse; cycle 3 withholds the last 4 steps (`Anticipation = 1`), during which speed drops to `0.4` and no trail is deposited. `stimulus_period` defaults to 30 steps.

## 7. Can I interact with the grid?
Yes, in `foraging` and `memory` only: left-click/drag stamps food and right-click/drag stamps repellent (radius 8 cells, amount 1.0, clamped to `[0, 2]`, wrapping toroidally). Both fields are static. Pointer input is ignored in `maze` and `streaming`.

## 8. What metrics are reported?
`Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, and `Steps`.
Primary metrics: `Trail Mass` (foraging), `Active Veins` (maze), `Mean Flow` (streaming), `Habituation` (memory).

## 9. What are the key streaming metrics?
`Flow Reversal` is `Σ_h Q / Σ_h |Q|` over horizontal edges in `[-1, 1]` (sign of net left/right flow). `Sync Order` is the Kuramoto order parameter `|Σ e^{iφ}| / 192` in `[0, 1]`; near 1 means a coherent contraction wave. `Mean Flow` is the mean `|Q|` across edges.

## 10. What are the main limitations?
Modes are decoupled (no feedback between PTS, maze, and streaming), agents are point particles, food/repellent are static, maze/streaming use graph abstractions with inexact SOR solves (30/20 iterations), memory uses fixed-rate habituation and a hard-coded 6-on/2-off strip schedule, and `scale = clamp(dt·60, 0.25, 2.0)·time_scale` makes metric rates depend on `dt` and `time_scale`.
