# *Physarum polycephalum* Slime Mold — Practical Tutorial

## 1. Introduction & Learning Goals

*Physarum polycephalum* is a brainless acellular slime mold whose plasmodium builds transport networks, solves mazes, pumps fluid back and forth, and habituates to bitter barriers. In Aether you can explore this behavior through two complementary simulations:

- **`slime_mold` — Slime Mold (Physarum polycephalum)** (Biology): the full four-mode research model on a `160 × 120` toroidal grid with a copper colormap (`behavior_mode`: `foraging`, `maze`, `streaming`, `memory`).
- **`physarum` — Physarum Slime Mold** (Emergence): the classic single-mode Jones (2010) particle-trail (PTS) sandbox with five visual presets and wheel-scaled pointer steering.

By the end of this tutorial you will be able to:
1. Explain how stigmergy (indirect trail reinforcement) forms foraging veins from 3,500+ blind agents.
2. Use left-click/drag food and right-click/drag repellent to redirect plasmodial routes on the fly.
3. Trace how Tero–Nakagaki adaptive flow networks prune a braided maze to its shortest path.
4. Read Kuramoto synchronization and flow reversals in peristaltic shuttle streaming.
5. Interpret habituation, spontaneous recovery, and periodic anticipation without neurons.

---

## 2. Setup & English/Vietnamese UI (Phenomenon & Explanation Panel)

1. Launch the browser studio (`http://127.0.0.1:4173/`) or the desktop server and open the simulation selector.
2. Choose **Slime Mold (Physarum polycephalum)** (`slime_mold`) for the four-mode guide, or **Physarum Slime Mold** (`physarum`) for PTS network pattern experiments.
3. Switch between **English** and **Vietnamese** using the studio language control (`web/i18n*.js`). The live **Phenomenon & Explanation** panel (**Hiện tượng & Giải thích** in Vietnamese) updates with the active simulation to summarize the governing mechanics alongside the canvas.
4. Keep the right-rail **metrics**, **preset picker**, and **telemetry plot** visible. Before each run, confirm `Seed = 1337`, `Time Scale = 1.0`, and `Agents = 3500` (`slime_mold`) or `4000` (`physarum`) so runs stay reproducible.
5. Remember the reset rules in `slime_mold`: changing `Behavior Mode` or a preset resets the run; changing `Agents` (in `foraging`/`memory`) or `Seed` also resets; `maze` and `streaming` ignore pointer clicks.

---

## 3. Step-by-Step Guided Tutorials (5 Difficulty Levels)

### Level 1 — Foraging Network (Starter): Stigmergy in Action
- **Simulation & preset:** `slime_mold` → **Foraging Network** (`foraging_network`). Defaults: `Agents = 3500`, `Sensor Angle = 22.5°`, `Sensor Offset = 9.0 cells`, `Turn Angle = 45°`, `Trail Decay = 0.04`, `Trail Diffusion = 0.35`.
- **Steps:** Run to **50, 150, and 300 steps** (baseline Run A). Reset, set `Sensor Angle = 60°` and `Turn Angle = 30°` (Run B, wave regime). Reset again, restore `Sensor Angle = 22.5°`, `Turn Angle = 45°`, set `Trail Decay = 0.15` (Run C, fast decay).
- **What to observe:** In Run A, a golden-angle ring of agents at the centre branches into bright copper veins linking all three food blobs at `(22%, 28%)`, `(78%, 30%)`, and `(50%, 78%)`. `Trail Mass` rises and plateaus while `Food Reached` approaches `1.00`. Run B forms moving rings/waves with slower food coverage. Run C produces faint, short-lived trails with low `Trail Mass` and `Active Veins`.
- **Mechanism:** Each agent samples three points at `sensor_offset` (front, `±sensor_angle_deg`) using `S = trail·(1 + 2·food) − 3·repel`. Agents keep heading if forward is largest, turn randomly `±turn_angle_deg` if forward is smallest, and otherwise turn toward the stronger side. Moving deposits `1 + 0.5·food` into the trail field, which diffuses and decays each step.
- **Question:** Why does raising `Sensor Angle` to `60°` while lowering `Turn Angle` to `30°` shift the network from a static web into travelling waves?

### Level 2 — Chemotaxis, Aversion & Pointer Food/Repellent (Easy)
- **Simulation & preset:** `slime_mold` → **Chemotaxis & Aversion** (`chemotaxis`), which adds a vertical `repel = 1` barrier at `x ∈ [W/2−3, W/2+3)` separating the centre from the food blobs. Compare with **Foraging Network** at **50, 100, and 200 steps**.
- **Pointer experiment:** At step 60, right-click/drag across the top and bottom gaps around the barrier to stamp repellent discs (radius 8 cells), or left-click/drag to place a fresh food patch in a side corridor. Then let it run to step 200.
- **Pointer tips:** In `slime_mold`, **left-click/drag** stamps food (`+1.0`, radius 8 cells) and **right-click/drag** stamps repellent (`+1.0`, radius 8 cells); stamps cap at `2.0` and neither diffuses. Try the same gesture in `physarum`: left-drag steers nearby agents inward and stamps food (`+2.0/step`), right-drag steers them away without depositing, and the **mouse wheel** scales pointer strength (`0.25–4.0`).
- **What to observe:** Compared to `foraging_network`, `Food Reached` lags early because agents deflect around the central strip, then splits around the top and bottom before reconnecting. Right-clicked repellent carves a clear dark gap that bends adjacent veins; left-clicked food pulls nearby trails toward the new patch.
- **Mechanism:** Positive chemotaxis multiplies trail sensing by `(1 + 2·food)` and deposit by `(1 + 0.5·food)`, whereas negative chemotaxis subtracts `3·repel·(1 − 0.9·h)` per sensor probe—making aversion three times stronger than bare trail and stronger than single food boost.
- **Question:** How does the balance between `+2·food` attraction and `−3·repel` aversion shape the route around a narrow barrier compared with an open field?

### Level 3 — Adaptive Maze Solver (Intermediate): Tero–Nakagaki Flow Network
- **Simulation & preset:** `slime_mold` → **Maze Shortest Path** (`maze`). The solver runs on a randomized, 35%-braided `48 × 32` maze from source `(1,1)` to sink `(45,29)`.
- **Steps:** Run three configurations and record `Active Veins`, `Path Length`, `Trail Mass`, and `Mean Flow` at **40, 80, and 120 steps**:
  - Run A: `Flow Nonlinearity γ = 1.0`, `Tube Mortality μ = 0.35`.
  - Run B: `Flow Nonlinearity γ = 1.8`, `Tube Mortality μ = 0.35`.
  - Run C: `Flow Nonlinearity γ = 2.5`, `Tube Mortality μ = 0.80`.
- **What to observe:** At `γ = 1.0`, bright corridors remain a diffuse mesh and `Path Length` barely shortens. At `γ = 1.8` and `γ = 2.5`, dead-end loops fade, `Active Veins` drops sharply, conductance concentrates onto a single luminous path between the bright source and sink corners, and `Path Length` converges toward the shortest route.
- **Mechanism:** Thirty SOR pressure sweeps solve Kirchhoff flow `Q = (D/L)Δp`; each edge updates `dD/dt = (|Q|/q_ref)^γ − μD`. Because `γ > 1` amplifies flow heterogeneity while `−μD` prunes low-flux tubes, redundant loops collapse above a bifurcation threshold.
- **Question:** How would increasing `Tube Mortality μ` alone (keeping `γ = 1.0`) fail to prune the mesh as cleanly as raising `γ`?

### Level 4 — Peristaltic Shuttle Streaming (Advanced): Phase Synchronization
- **Simulation & preset:** `slime_mold` → **Shuttle Streaming** (`shuttle`), a `16 × 12` lattice of actomyosin pressure oscillators. Note that `Stimulus Period` affects `memory` mode, not streaming; the natural oscillator period is fixed near **60 steps**.
- **Steps:** Record `Mean Flow`, `Flow Reversal`, `Sync Order`, and `Trail Mass` (mean tube radius) at **30, 60, 120, and 180 steps** for: (A) defaults (`Time Scale = 1.0`, `Seed = 1337`); (B) `Time Scale = 2.0`; (C) `Time Scale = 1.0`, `Seed = 42`.
- **What to observe:** Tubes pulse and brighten/dim as horizontal flow flips sign roughly every 30 steps (`Flow Reversal` alternates positive and negative). `Sync Order` climbs toward `1.0` as neighboring oscillators lock phases. Run B reaches coherent radius growth and phase locking faster per step; Run C takes a slightly different transient yet still synchronizes.
- **Mechanism:** Local phase oscillators drive pressures via `−v0·ω·cos(φ)·(0.4 + 0.6x)`, Poiseuille conductance `c = r^4` sets flux, wall shear `τ = |Q|/(r^3 + 0.05)` adapts radius toward equilibrium `τ ≈ 0.4r`, and Kuramoto coupling `K = 0.8` aligns phases into global reversals.
- **Question:** Why does distributed peristaltic pumping let an irregular vein lattice reverse flow globally without a central heart or valve?

### Level 5 — Memory, Habituation & Anticipation (Challenge) + `physarum` Bridge
- **Simulation & preset:** `slime_mold` → **Habituation & Memory** (`habituation`). Agents at `(34%, 50%)` cross a 9-column bitter strip toward food at `(85%, 50%)`.
- **Steps:** (A) Keep `Stimulus Period = 30`; record `Habituation`, `Anticipation`, `Food Reached`, and `Active Veins` at **60**, **118** (inside the withheld window `116–119`), **120**, and **185** (strip off since step 180). (B) Set `Stimulus Period = 15`; check **30**, **58** (withheld `56–59`), and **95**. (C) Restore `Stimulus Period = 30` and sample **180**, **210**, and **245** to track spontaneous recovery and re-acquisition.
- **What to observe:** During cycles 0–2, early defensive dry-shock windows (`pos < 4`) slow agents to `0.4×` speed with no trail deposit. In cycle 3 (`116–119`), `Anticipation` spikes to `1.00` *before* the shock arrives, then decays (`×0.9/step`). `Habituation` rises while the strip is on (reducing repellent weight via `1 − 0.9h`) and declines during off cycles 6–7 (`180–239`), showing spontaneous recovery before rising again at step 240. Shortening `Stimulus Period` to `15` shifts the anticipation spike to **56–59**.
- **Mechanism:** Per-agent scalar `h` grows inside the exposure band while the strip is active (`+0.006·scale·(1−h)`) and decays when off (`−0.002·scale·h`), approximating Boisseau et al. (2016) habituation and Saigusa et al. (2008) periodic anticipation.
- **Bridge to `physarum`:** Open `physarum`, cycle through **Network**, **Aggregation**, **Maze Solver**, **Swirl**, and **Two Blobs**. Watch **Heading Entropy** (`0–1`) drop as `Aggregation` aligns headings faster than `Network`, then left-drag midway between the two clusters in `Maze Solver` for ~20 steps and release—does the bridge persist or fade once stamping stops?
- **Question:** What distinguishes habituation (spontaneous recovery when the strip turns off) from simple sensory fatigue or permanent damage?

---

## 4. Tips & Common Pitfalls

- **Watch the right mode's metrics:** `slime_mold` computes `Trail Mass`, `Food Reached`, and `Active Veins` differently across modes (`Trail Mass` is mean conductance `D` in `maze` and mean radius `r` in `streaming`; `Active Veins` stays `0` in `streaming`). Ignore metrics from other modes.
- **Presets override controls:** Applying a preset in `physarum` resets all 8 parameters, while `slime_mold` presets switch `behavior_mode` and rebuild the layout (`maze`, `shuttle`, `habituation`, `foraging_network`, `chemotaxis`). Always reset after changing `Behavior Mode` or `Agents`.
- **Pointer input is mode-gated:** In `slime_mold`, left/right stamps work only in `foraging` and `memory`; clicks are ignored in `maze` and `streaming`. In `physarum`, the mouse wheel adjusts pointer radius/steering strength (`0.25–4.0`), while in `slime_mold` the wheel is unused.
- **Don't confuse the two "maze" presets:** `slime_mold` → `maze` is a true Tero–Nakagaki adaptive graph maze solver; `physarum` → `maze` is a two-source bridging layout on a torus without obstacle walls.
- **Toroidal wrapping:** Foraging and memory grids wrap around edges; trails or agents exiting one side re-enter the opposite side. Keep test stamps away from corners unless testing wrap-around.
- **Fix `dt` and `time_scale` for comparisons:** `slime_mold` scales agents, diffusion, decay, adaptation, and phases by `time_scale`, so changing speed mid-experiment shifts step counts.

---

## 5. Related Docs

- [docs/slime-mold.md](../slime-mold.md) — Full research reference: biology, Jones (2010) PTS, Tero–Nakagaki solver, shuttle streaming, memory protocols, and exact implementation constants.
- [docs/slime-mold-lab.md](../slime-mold-lab.md) — Student lab worksheet with data tables, hypotheses, and discussion questions for all five presets.
- [docs/sims-en/slime_mold.md](../sims-en/slime_mold.md) — Concise English simulation card (`slime_mold` controls, presets, metrics, and model limits).
- [docs/sims-en/physarum.md](../sims-en/physarum.md) — Concise English simulation card for the single-mode `physarum` PTS demo.
- [docs/slime-mold-vi.md](../slime-mold-vi.md) — Vietnamese research reference for *Physarum polycephalum*.
