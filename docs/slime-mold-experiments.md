# Slime Mold (`slime_mold`) — Structured Experimental Protocols

Ten reproducible protocols for the four-mode *Physarum polycephalum* model in `crates/aether-core/src/sims/slime_mold.rs`.
All telemetry names match `SlimeMoldSim::metrics()`: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`.
Primary metric by mode: `Trail Mass` (foraging), `Active Veins` (maze), `Mean Flow` (streaming), `Habituation` (memory).

**Shared setup.** Restore `Seed = 1337`, `Time Scale = 1.0`, `Agents = 3500` before each protocol unless overridden. At 60 fps (`dt = 1/60`) and `Time Scale = 1.0`, `scale = 1`; metric values depend on `dt` and `Time Scale`, so hold both fixed for cross-run comparison. Loading a preset or changing `Behavior Mode`, `Seed`, or `Agents` (in foraging/memory) resets the run; `sensor_*`, `turn_angle_deg`, `decay`, `diffusion`, `flow_gamma`, `mortality`, `stimulus_period`, and `time_scale` apply live, so press Reset after changing them to start from `Steps = 0`. Pointer tools (ignored in `maze`/`streaming`): left-click/drag stamps `food` (radius 8, amount 1.0), right-click/drag stamps `repel` (radius 8, amount 1.0). Record only mode-relevant metrics; blank/unused metrics read `0`.

---

### Protocol 1 — Reticulate Network Formation (`foraging_network`)
- **Objective**: Establish the baseline stigmergic network linking three food blobs and measure its approach to equilibrium.
- **Preset & setup**: `Foraging Network` (`behavior_mode = foraging`); defaults `Agents = 3500`, `Sensor Angle = 22.5°`, `Sensor Offset = 9 cells`, `Turn Angle = 45°`, `Trail Decay = 0.04`, `Trail Diffusion = 0.35`.
- **Steps**: Reset; record at **50, 150, 300, 500 steps**. Note initial food blobs are radius-7 discs at `(0.22W,0.28H)`, `(0.78W,0.30H)`, `(0.50W,0.78H)`; agents spawn on a radius-12 ring around centre.
- **Metrics**: `Trail Mass`, `Food Reached`, `Active Veins`, `Mode`, `Steps`.
- **Expected observations**: `Trail Mass` rises from ~0 then plateaus as deposit balances diffusion and decay; `Active Veins` (cells with `trail > 0.15`) grows and stabilizes as a branching web; `Food Reached` (fraction of `food > 0.5` cells with `trail > 0.2`) climbs toward 1.
- **Analysis questions**: At what step does `Trail Mass` plateau, and how does plateau level track `Agents`? Does `Active Veins` saturate while `Food Reached` is still rising?
- **Biological interpretation**: Indirect coordination through an external slime trail (stigmergy) produces a transport reticulum without direct agent signalling (Jones 2010).

### Protocol 2 — Agent Density and Trail Persistence (`foraging_network`)
- **Objective**: Test how agent number, trail evaporation, and diffusion control network extent.
- **Preset & setup**: `Foraging Network`; sweep (a) `Agents = 500, 1500, 3500, 8000` (each resets), (b) `Trail Decay = 0.005, 0.04, 0.15` with `Agents = 3500`, (c) `Trail Diffusion = 0.0, 0.35, 0.8`.
- **Steps**: Reset after each change; record at **50, 150, 300 steps**.
- **Metrics**: `Trail Mass`, `Food Reached`, `Active Veins`, `Steps`.
- **Expected observations**: Low `Agents` or high `Trail Decay` lowers `Trail Mass` and `Active Veins` (thin, faint trails, slower `Food Reached`); high `Diffusion` blurs trails into a diffuse haze and reduces sharp vein contrast; low decay preserves long-lived veins.
- **Analysis questions**: Which control changes steady-state `Trail Mass` more strongly per unit change, `Agents` or `Trail Decay`? Does `Diffusion = 0.0` stall exploration or sharpen paths?
- **Biological interpretation**: Vein persistence reflects the balance between slime deposition, spreading, and degradation; low density or fast decay prevents consolidation into tubes.

### Protocol 3 — Sensor Geometry Regimes: Network vs. Travelling Waves (`foraging_network`)
- **Objective**: Reproduce Jones (2010) pattern regimes by sweeping sensor angle, sensor offset, and turn angle.
- **Preset & setup**: `Foraging Network`; Run A defaults (`SA = 22.5°`, `SO = 9`, `RA = 45°`); Run B `Sensor Angle = 60°`, `Turn Angle = 30°`; Run C `Sensor Angle = 22.5°`, `Turn Angle = 15°`, `Sensor Offset = 20`; Run D `Sensor Angle = 5°`, `Turn Angle = 60°`.
- **Steps**: Reset each run; record at **50, 150, 300 steps** and inspect the field.
- **Metrics**: `Trail Mass`, `Food Reached`, `Active Veins`, `Steps`.
- **Expected observations**: Run A forms a stable reticulate network; Run B (wide sensor angle, small turn) tends toward coherent moving rings/waves with lower `Food Reached`; large `Sensor Offset` makes agents respond to distant trails; very narrow sensor angle with large turn suppresses smooth path following.
- **Analysis questions**: Which `(Sensor Angle, Turn Angle)` combination maximizes `Food Reached` per unit `Active Veins`? How does `Sensor Offset` trade gap-bridging against local responsiveness?
- **Biological interpretation**: The pseudopod senses chemoattractant ahead and laterally; the sensor geometry sets the exploratory–exploitative balance of the plasmodium.

### Protocol 4 — Positive vs. Negative Chemotaxis (`foraging_network` vs `chemotaxis`)
- **Objective**: Compare food attraction against aversion to a vertical repellent strip and measure live pointer perturbations.
- **Preset & setup**: Run A `Foraging Network`; Run B `Chemotaxis & Aversion` (`chemotaxis` preset adds `repel = 1` strip at `x ∈ [W/2−3, W/2+3)` across full height); Run C = Run B, then at **step 60** right-click/drag a repellent band across both side gaps (optional left-click a new food patch at step 100).
- **Steps**: Reset; record at **50, 100, 200 steps**. Note sensing score is `S = trail·(1 + 2·food) − 3·repel` (memory off), so the strip penalty outweighs trail attraction.
- **Metrics**: `Trail Mass`, `Food Reached`, `Active Veins`, `Steps`.
- **Expected observations**: Run B shows lower early `Food Reached` than Run A as trails split around the strip; by 200 steps routes rejoin toward the food blobs; Run C's added repellent carves a clear no-trail gap that deflects surrounding veins.
- **Analysis questions**: How does the `−3·repel` term compare quantitatively with the `×(1 + 2·food)` boost in steering decisions? Does the stamp perturbation leave a lasting scar in `Trail Mass`?
- **Biological interpretation**: *Physarum* performs positive chemotaxis to nutrients and negative chemotaxis to bitter, saline, or noxious substrates, rerouting transport around hazards.

### Protocol 5 — Maze Solving: Nonlinearity Bifurcation (`maze`)
- **Objective**: Show how `Flow Nonlinearity γ` drives collapse of a braided maze network onto high-flux routes.
- **Preset & setup**: `Maze Shortest Path` (`behavior_mode = maze`; 48×32 grid, 23×15 logical cells, randomized DFS + ~35% braided walls, source at `(1,1)`, sink at `(45,29)`, initial `D_e = 1.0` on all edges). Run A `Flow Nonlinearity γ = 1.0`; Run B `γ = 1.8`; Run C `γ = 2.5`; keep `Tube Mortality μ = 0.35`.
- **Steps**: Reset each run; record at **40, 80, 120, 200 steps**. (`Mean Flow` is the mean-flux reference `q_ref`; `Trail Mass` is mean conductance `D`.)
- **Metrics**: `Active Veins`, `Path Length`, `Trail Mass`, `Mean Flow`, `Steps`.
- **Expected observations**: `Mean Flow` stays positive in all runs. Run A (`γ = 1`) keeps a broad web of active edges (`D > 0.1·max(D)` and `> 1e-3`) with little pruning; Runs B and C prune low-flux edges, reduce `Active Veins`, and shorten `Path Length` (BFS hops over edges with `D ≥ 0.15·max(D)`) toward the precomputed `shortest` hop count.
- **Analysis questions**: Why does `γ > 1` amplify flux heterogeneity (gain `(|Q|/q_ref)^γ`, capped at 50)? At what `γ` does `Path Length` first reach the shortest route, and does it ever fall back to `shortest` because the active subgraph disconnected?
- **Biological interpretation**: Tero–Kobayashi–Nakagaki (2007) feedback `dD/dt = |Q|^γ − μD` explains how dead-end tubes retract and the plasmodium leaves the shortest path in a maze (Nakagaki et al. 2000).

### Protocol 6 — Maze Maintenance Cost, Seed Robustness, and Fault Tolerance (`maze`)
- **Objective**: Measure pruning speed vs. `Tube Mortality μ` and check robustness across maze topologies.
- **Preset & setup**: `Maze Shortest Path`; Run A `μ = 0.05`, Run B `μ = 0.35`, Run C `μ = 1.0` at fixed `γ = 1.8`; Run D `Seed = 42`, Run E `Seed = 2025` at defaults (`γ = 1.8`, `μ = 0.35`); Run F `γ = 1.8`, `μ = 0.35`, `Time Scale = 2.0`.
- **Steps**: Reset each run; record at **40, 80, 120, 200 steps**. Changing `Seed` regenerates the DFS maze, edge lengths (`1.0–1.15`), and thus `shortest`.
- **Metrics**: `Active Veins`, `Path Length`, `Trail Mass`, `Mean Flow`, `Steps`.
- **Expected observations**: Higher `μ` accelerates removal of low-flow branches (`−μ·D`) and lowers steady `Trail Mass`; across seeds, converged `Path Length` varies with `shortest` but pruning trends persist; `Time Scale = 2.0` reaches the same qualitative steady state in half as many steps.
- **Analysis questions**: Why is `Path Length` a hop count rather than a length-weighted path? Does higher `μ` risk disconnecting the active subgraph before pruning completes?
- **Biological interpretation**: Real plasmodia balance transport efficiency, total tube length, and fault tolerance (Tero et al. 2010); high mortality trades redundancy for cheap, lean networks.

### Protocol 7 — Shuttle Streaming: Phase Synchronization and Reversals (`shuttle`)
- **Objective**: Track Kuramoto phase locking and periodic flow reversals on the 16×12 vein grid.
- **Preset & setup**: `Shuttle Streaming` (`behavior_mode = streaming`; 192 nodes, 356 edges, `r = 0.8`, `ω_i ≈ 2π/60` ±2.5%, coupling `K = 0.8` normalized by degree; `stimulus_period` has no effect here). Run A defaults (`Time Scale = 1.0`, `Seed = 1337`); Run B `Time Scale = 2.0`; Run C `Seed = 42`.
- **Steps**: Reset each run; record at **30, 60, 90, 120, 180 steps** (sample every 5–10 steps to resolve the ~60-step oscillation in `Mean Flow` and sign changes in `Flow Reversal`).
- **Metrics**: `Mean Flow`, `Flow Reversal`, `Sync Order`, `Trail Mass`, `Steps`.
- **Expected observations**: `Mean Flow` (mean `|Q_e|`) oscillates with the ~60-step natural period; `Flow Reversal` (signed horizontal flux ratio `Σ_h Q_e / Σ_h |Q_e| ∈ [−1,1]`) alternates between positive and negative as `cos φ_i` changes sign. `Sync Order` starts high (~0.85, because initial phases form a left-to-right ramp `φ_i = 0.12x` with small jitter) and approaches 1 as coupling locks phases. Run B reaches the same evolution in fewer steps; Run C shows a different transient.
- **Analysis questions**: How many steps between consecutive `Flow Reversal` zero-crossings, and how does that compare with `2π/ω ≈ 60`? What happens to the amplitude of `Flow Reversal` as `Sync Order → 1`?
- **Biological interpretation**: Distributed actomyosin oscillators generate peristaltic pressure waves; above a critical coupling, phases lock and produce network-wide shuttle streaming with reversals every ~half-period (Alim et al. 2017).

### Protocol 8 — Shear-Stress Radius Homeostasis in Streaming (`shuttle`)
- **Objective**: Measure tube-radius adaptation under the wall-shear proxy `τ = |Q| / (r³ + 0.05)` and its equilibrium.
- **Preset & setup**: `Shuttle Streaming`; Run A defaults (`Time Scale = 1.0`); Run B `Time Scale = 4.0` (speeds radius update `0.02·scale·(τ − 0.4r)` and phase evolution together); Run C `Seed = 7`.
- **Steps**: Reset each run; record at **30, 60, 120, 180, 240 steps**. (`Trail Mass` in streaming is the mean edge radius `r`, bounded `[0.15, 2.2]`.)
- **Metrics**: `Trail Mass`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Steps`.
- **Expected observations**: `Trail Mass` starts at 0.8 and moves toward a steady radius where average shear `τ ≈ 0.4·r`; high-flow edges dilate, low-flow edges constrict. `Mean Flow` oscillates around a stable envelope; `Sync Order` approaches 1.
- **Analysis questions**: Does the mean radius converge or keep drifting as `r` changes conductance `c = r⁴`? How does `Time Scale` change the number of steps to reach the same radius?
- **Biological interpretation**: Wall shear stress drives adaptive remodelling of tube calibre, coupling flow history to network geometry and stabilising tube radii over many contractions.

### Protocol 9 — Habituation, Spontaneous Recovery, and the 6-on/2-off Cycle (`habituation`)
- **Objective**: Observe decrement of avoidance to a bitter barrier, recovery when the barrier switches off, and re-learning.
- **Preset & setup**: `Habituation & Memory` (`behavior_mode = memory`; food disc radius 8 at `(0.85W,0.5H)`, bitter strip `x ∈ [W/2−4, W/2+4]` (9 columns, full height), agents spawn on radius-8 ring at `(0.34W,0.5H)`). Set `Stimulus Period = 30`, `Time Scale = 1.0`. Schedule: strip active when `(cycle mod 8) < 6` (cycles 6–7 off, steps 180–239); a defensive dry-shock window (`cycle < 3` and `pos < 4`, i.e. steps 0–3, 30–33, 60–63) drops speed to 0.4 and halts deposition. Per-agent `h_i` grows `+0.006·scale·(1−h_i)` while inside `|x − W/2| ≤ 14` (columns 66–94) and the strip is on, and decays `−0.002·scale·h_i` while the strip is off; avoidance penalty is scaled by `(1 − 0.9·h_i)`.
- **Steps**: Reset; record at **60, 120, 180 (strip turns off), 210 (mid recovery), 240 (strip returns), 270**.
- **Metrics**: `Habituation`, `Anticipation`, `Food Reached`, `Trail Mass`, `Active Veins`, `Steps`.
- **Expected observations**: `Habituation` rises during cycles 0–5 toward 1 (exponential approach, time constant ~167 steps) and falls slowly during off cycles 6–7 (`×exp(−0.002)` per step, ~11% over 60 steps); as `Habituation` grows, the strip penalty weakens and `Food Reached` should improve; `Habituation` resumes rising after step 240.
- **Analysis questions**: How much does `Habituation` drop in the two strip-off cycles, and does `Food Reached` track it? Does the 3-cycle dry-shock pulse delay early `Habituation` growth?
- **Biological interpretation**: Habituation to quinine barriers (Boisseau et al. 2016) is non-associative learning; spontaneous recovery after stimulus removal distinguishes it from fatigue or sensory damage.

### Protocol 10 — Anticipation Timing and Period Scaling (`habituation`)
- **Objective**: Test whether the `Anticipation` signal scales with the trained `Stimulus Period` and decays after the withheld window.
- **Preset & setup**: `Habituation & Memory`; Run A `Stimulus Period = 30`; Run B `Stimulus Period = 15`; Run C `Stimulus Period = 60`. Keep `Agents = 3500`, `Time Scale = 1.0`, `Seed = 1337`. Withheld window occurs during `cycle == 3` for the last 4 steps: steps `3P−4 … 3P−1` (116–119 for `P = 30`; 56–59 for `P = 15`; 176–179 for `P = 60`). `Anticipation` is `0.0` for cycles 0–2, `1.0` during the withheld window, and multiplies by `0.9` per step afterwards.
- **Steps**: Reset after setting `Stimulus Period`; record at **mid-training (`2P`), just before window (`3P−5`), inside window (`3P−2`), and after (`3P`, `3P+5`, `3P+15`)**.
- **Metrics**: `Anticipation`, `Habituation`, `Food Reached`, `Steps`.
- **Expected observations**: `Anticipation` reads 0.00 until `3P−4`, jumps to 1.00 for 4 steps, then decays geometrically (`0.90, 0.81, 0.73, …` per step) — the pulse shifts with `P` (`56–59` at `P = 15`, `116–119` at `P = 30`, `176–179` at `P = 60`). `Habituation` accumulated by cycle 3 scales with total exposure steps (`~3P`), so Run B has the lowest value at the pulse.
- **Analysis questions**: Does shifting `P` move the pulse exactly to `3P−4 … 3P−1`? Why is `Anticipation` implemented as a windowed indicator with fixed decay rather than a learned predictor?
- **Biological interpretation**: Saigusa et al. (2008) showed *Physarum* anticipates periodic drying; in Aether the anticipation diagnostic is a stylised proxy demonstrating schedule-dependent pre-stimulus response, not a general temporal-learning model.
