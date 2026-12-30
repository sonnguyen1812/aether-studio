# Slime Mold (`slime_mold`) — FAQ

Quick answers about the four-mode *Physarum polycephalum* simulation in
`crates/aether-core/src/sims/slime_mold.rs`. For equations, parameter ranges, and numerical
notes, see [`docs/slime-mold.md`](slime-mold.md).

## 1. Is it a fungus?

No. *Physarum polycephalum* is a **plasmodial (acellular) slime mold** in the Amoebozoa
(class Myxogastria), unrelated to true fungi. Its feeding stage, the **plasmodium**, is a giant
multinucleate syncytium: millions of diploid nuclei share one continuous cytoplasm inside a
tubular vein network. Aether renders that network on a `160 × 120` toroidal grid (`copper`).

## 2. Why does it solve mazes without a brain?

Coordination is **stigmergic and physical**, with no central controller. Fluid flow through tubes
obeys a Poiseuille-like law; tubes carrying high flux experience higher wall shear and thicken,
while low-flux tubes narrow and retract. A dead-end corridor carries almost no flow and is pruned,
while the route between food sources carries sustained flow and persists (Nakagaki et al. 2000;
Tero et al. 2007). Aether reproduces this as local conductance feedback, not a search algorithm.

## 3. How does Aether model foraging, maze, shuttle streaming, and memory?

Each `behavior_mode` is a separate model sharing the same `160 × 120` render grid:

- **Foraging (`foraging`, default)** — Jones (2010) Physarum Transport System. 3,500 agents
  (range 500–8,000) sample `trail`, `food`, and `repel` at front/left/right points
  (`sensor_offset = 9` cells, `sensor_angle = 22.5°`, `turn_angle = 45°`), steer toward the
  strongest reading, advance, and deposit trail; trail diffuses (`0.35`) and decays (`0.04`).
  The sense score is `S = Φ·(1 + 2·food) − 3·repel` (reduced by habituation in memory mode).
- **Maze (`maze`)** — Tero–Kobayashi–Nakagaki adaptive flow network on a `48 × 32` grid
  (logical `23 × 15` cells), carved by randomized DFS with 35% wall braiding for loops and
  alternate routes. Source `(1,1)` and sink `(29,45)` are driven by a fixed pressure difference;
  conductance adapts as `dD/dt = |Q|^γ − μD` (defaults `γ = 1.8`, `μ = 0.35`).
- **Shuttle streaming (`streaming`)** — peristaltic actomyosin model on a `16 × 12` grid
  (192 nodes, 356 edges). Each node is a Kuramoto phase oscillator (`ω ≈ 2π/60` steps, ±2.5%
  spread, coupling `K = 0.8`) driving a pressure source `−V0·ω·cos φ` with a left-to-right
  amplitude ramp; flow obeys `Q = r^4 Δp` and radius adapts to wall shear `τ = |Q|/(r^3 + 0.05)`.
- **Memory (`memory`)** — the foraging PTS with a periodic bitter-repellent barrier, per-agent
  habituation `h_i`, and a timed dry-shock / withheld window.

## 4. What is Flow Reversal?

`Flow Reversal` is a streaming-mode metric: the signed ratio of horizontal flux to absolute
horizontal flux over left–right edges, `Σ_h Q / Σ_h |Q|`, clamped to `[-1, 1]`. Positive and
negative values mean net horizontal flow is currently rightward or leftward; it crosses zero as
the oscillators drive a global reversal. `0` means no net horizontal flux.

## 5. What is Sync Order?

`Sync Order` is the Kuramoto order parameter `r = |Σ_i e^{iφ_i}| / N` over the 192 streaming
nodes, in `[0, 1]`. `r ≈ 0` means phases are desynchronized (local, incoherent streaming);
`r → 1` means phases have locked into a coherent contraction wave and network-wide shuttle
streaming. It measures phase coherence, independent of flow magnitude.

## 6. What is Habituation?

In memory mode each agent carries a scalar `h_i ∈ [0, 1]`, initialized to 0. While an agent is
inside the exposure band `|x − W/2| ≤ 14` cells and the repellent strip is on, `h_i` rises as
`h += 0.006·scale·(1 − h)`; when the strip turns off (2 of every 8 cycles), it recovers as
`h -= 0.002·scale·h`. `Habituation` is the mean `h_i` across agents. Higher `h` reduces the
repellent penalty in the sense function by `(1 − 0.9·h)`, so habituated agents cross the strip
toward the food disc at `(0.85W, 0.5H)`.

## 7. What is Anticipation?

`Anticipation` is a memory-mode indicator for the periodic dry-shock protocol. It reads `1.0`
during the **withheld window** — the last 4 steps of cycle 3 (`cycle == 3 && pos ≥ period − 4`),
when the shock is omitted — and `0.0` during cycles 0–2; after cycle 3 it decays geometrically
by `0.9` per step. The first three cycles also carry a 4-step defensive pulse
(`cycle < 3 && pos < 4`). During either defensive window, agent speed drops to `0.4·scale` and
no trail is deposited. `stimulus_period` (default 30 steps) sets the cycle length; the strip
schedule is a hard-coded 6-on / 2-off cycle pattern.

## 8. How do I add food or repellent?

Left-click or drag stamps a **food** disc (radius 8 cells, amount 1.0); right-click or drag
stamps **repellent** (radius 8 cells, amount 1.0). Both are clamped to `[0, 2]` and wrap
toroidally. This works in `foraging` and `memory` modes only — pointer input is ignored in `maze`
and `streaming`. Repellent is a static stamped field with no diffusion or decay, and food is
static too, so repeated clicks accumulate. Presets also stamp food: three radius-7 blobs in
`foraging_network`, or one radius-8 disc at `(0.85W, 0.5H)` in memory. The `chemotaxis` preset
adds a vertical repellent strip at `x ∈ [W/2−3, W/2+3)`.

## 9. Why does the maze converge to a path?

Positive feedback plus pruning. Each step Aether solves node pressures (30 SOR iterations,
`ω = 1.5`) and computes `Q_e = (D_e/L_e)(p_u − p_v)`. Flux is normalized by
`q_ref = mean_e |Q_e|`, and conductance updates as
`D_e += 0.08·scale·(min((|Q_e|/q_ref)^γ, 50) − μ·D_e)`. With `γ > 1`, above-average edges grow
superlinearly while below-average edges lose to `μ·D`, so flow concentrates on the main route;
dead ends and redundant braided loops decay toward `1e-4`. `Path Length` is the BFS hop count
from source to sink over edges with `D ≥ 0.15·max(D)`, falling back to the precomputed unpruned
`shortest` if the active subgraph disconnects. The converged route follows the braided graph's
low-resistance path rather than strictly the minimum hop count, since edge lengths vary
(`1.0–1.15`) and loops exist.

## 10. What are the limits of the model?

- **Decoupled modes**: foraging/memory share a trail grid, while maze and streaming are separate
  graph models; streaming flow never feeds back into the maze, nor do PTS veins become flow tubes.
- **Phenomenological agents**: foraging agents are point particles with no cytoplasm, vein
  cross-section, fusion, or nutrient consumption; food and repellent are static fields.
- **Graph abstractions**: maze has no tube radius; streaming has one scalar radius per edge and a
  single fixed pressure reference node (`p_0 = 0`), with `Q = r^4 Δp` and an approximate shear
  proxy `|Q|/(r^3 + 0.05)`.
- **Inexact solves**: maze uses 30 and streaming 20 SOR iterations per step, not converged linear
  solves.
- **Heuristic memory**: habituation is a per-agent scalar with fixed rates (`0.006`, `0.002`), a
  hard-coded 6-on/2-off strip schedule, and a windowed anticipation indicator rather than a
  learned temporal model.
- **Time scaling**: `scale = clamp(dt·60, 0.25, 2.0)·time_scale` scales all rates together; the
  streaming oscillator is fixed at a 60-step period, not the biological ~90 s. Metric values
  therefore depend on `dt` and `time_scale`.

## 11. What real papers back this?

- **Jones (2010)**, *Artificial Life* 16(2), 127–153 — multi-agent Physarum transport system.
- **Tero, Kobayashi & Nakagaki (2007)**, *J. Theor. Biol.* 244(4), 553–564 — adaptive conductance flow network.
- **Nakagaki, Yamada & Tóth (2000)**, *Nature* 407, 470 — maze-solving by an amoeboid organism.
- **Tero et al. (2010)**, *Science* 327, 439–442 — Tokyo rail network design.
- **Alim et al. (2017)**, *PNAS* 114(20), 5136–5141 — random network peristalsis.
- **Boisseau, Vogel & Dussutour (2016)**, *Proc. R. Soc. B* 283, 20160446 — habituation in slime molds.
- **Boussard et al. (2019)**, *Phil. Trans. R. Soc. B* 374, 20180368 — memory inception and preservation.
- **Saigusa et al. (2008)**, *Phys. Rev. Lett.* 100, 018101 — anticipation of periodic events.
- **Reid et al. (2012)**, *PNAS* 109(42), 17490–17494 — externalized spatial memory via slime trails.

## 12. Where do I read more?

Start with [`docs/slime-mold.md`](slime-mold.md) for the full research reference: governing
equations, numerical method, control table, presets, metrics, guided validation experiments, and
exact implementation notes. The source of truth is `crates/aether-core/src/sims/slime_mold.rs`
(`SlimeMoldSim`, modes in `step_pts`, `step_maze`, `step_stream`, layouts in `build_*`). Related:
`docs/simulations-extended.md` documents the single-mode `physarum` PTS demo.
