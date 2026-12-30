# Physarum Slime Mold (`slime_mold`) — Student Lab Worksheet

Explore *Physarum polycephalum* foraging, chemotaxis, adaptive maze solving, peristaltic shuttle streaming, and non-neural memory in Aether's `slime_mold` simulation.

- **Presets**: `Foraging Network`, `Chemotaxis & Aversion`, `Maze Shortest Path`, `Shuttle Streaming`, `Habituation & Memory`.
- **Controls**: `Behavior Mode`, `Agents`, `Sensor Angle`, `Sensor Offset`, `Turn Angle`, `Trail Decay`, `Trail Diffusion`, `Flow Nonlinearity γ`, `Tube Mortality μ`, `Stimulus Period`, `Time Scale`, `Seed`.
- **Pointer tools**: Left-click/drag stamps food (radius 8 cells); right-click/drag stamps repellent (radius 8 cells). Pointer input is ignored in `maze` and `streaming` modes.
- **Reset rules**: Changing `Behavior Mode`/preset, `Agents`, or `Seed` resets the run. Restore `Seed = 1337`, `Time Scale = 1.0`, `Agents = 3500` before each experiment.
- **Telemetry**: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`. Record only the mode-relevant metrics listed in each experiment.

---

## Experiment 1: Reticulate Network Formation (Jones 2010 PTS)

**Objective**: Observe stigmergic trail reinforcement connecting three food blobs and test sensitivity to sensor angle and trail decay.

**Hypothesis**: Per Jones (2010), defaults (`Sensor Angle = 22.5°`, `Turn Angle = 45°`, `Sensor Offset = 9 cells`, `Trail Decay = 0.04`, `Trail Diffusion = 0.35`) form a stable reticulate web linking all three food patches. High `Sensor Angle` with low `Turn Angle` shifts the field into travelling waves, whereas high `Trail Decay` suppresses network consolidation.

**UI Steps**
1. **Run A (baseline)**: Load preset `Foraging Network`; keep defaults (`Agents = 3500`, `Sensor Angle = 22.5°`, `Sensor Offset = 9`, `Turn Angle = 45°`, `Trail Decay = 0.04`, `Trail Diffusion = 0.35`); Reset and run to **50, 150, 300 steps**.
2. **Run B (wave regime)**: Set `Sensor Angle = 60°`, `Turn Angle = 30°`; Reset and run to **50, 150, 300 steps**.
3. **Run C (fast decay)**: Restore `Sensor Angle = 22.5°`, `Turn Angle = 45°`, set `Trail Decay = 0.15`; Reset and run to **50, 150, 300 steps**.

**Metrics to Record**: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Steps`.

**Expected Qualitative Outcome**: Run A expands from the central ring, lays branching veins toward all three food blobs, and plateaus with high `Food Reached`. Run B forms coherent moving rings/waves with slower food coverage. Run C keeps trails thin and faint, lowering `Trail Mass`, `Active Veins`, and `Food Reached`.

**Discussion Questions**
1. Why does indirect coupling through a decaying, diffusing trail create global structure without direct agent-to-agent signalling?
2. How would reducing `Sensor Offset` to `2 cells` alter an agent's ability to bridge gaps between separate food patches?

**Data Table — Experiment 1**

| Run | Sensor Angle / Turn Angle / Decay | Trail Mass (50 → 150 → 300) | Food Reached (50 → 150 → 300) | Active Veins (50 → 150 → 300) | Mode / Steps |
|---|---|---|---|---|---|
| A | 22.5° / 45° / 0.04 | | | | |
| B | 60° / 30° / 0.04 | | | | |
| C | 22.5° / 45° / 0.15 | | | | |

---

## Experiment 2: Positive vs. Negative Chemotaxis

**Objective**: Compare food-directed foraging against aversion around a vertical repellent barrier, and measure perturbation from user-stamped repellent and food.

**Hypothesis**: Because the sensing score reduces repellent readings by `3 × repel`, agents in `Chemotaxis & Aversion` initially hesitate near the central strip and route around its ends, so `Food Reached` lags baseline early before recovering. Right-clicking a repellent stripe across the side passages locally diverts veins around the noxious region.

**UI Steps**
1. **Run A (unobstructed)**: Preset `Foraging Network`, defaults; Reset and run to **50, 100, 200 steps**.
2. **Run B (barrier preset)**: Preset `Chemotaxis & Aversion`, defaults; Reset and run to **50, 100, 200 steps**.
3. **Run C (dynamic aversion)**: Reset `Chemotaxis & Aversion`, run to **step 60**, right-click/drag a repellent disc across both side gaps around the strip (optional: left-click to stamp a new food patch at step 100), then run to **step 200**.

**Metrics to Record**: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Steps`.

**Expected Qualitative Outcome**: Run B shows lower early `Food Reached` than Run A at 50 steps, while trail segments bend and split around the top/bottom of the strip before reconnecting to the three food blobs by 200 steps. In Run C, the added right-click barrier carves a clear no-penetration gap that deflects surrounding trails.

**Discussion Questions**
1. What evolutionary advantage does negative chemotaxis toward bitter or saline patches provide a foraging plasmodium?
2. How does the `−3 × repel` sensing penalty compare to the `× (1 + 2 × food)` attraction boost in guiding route choice?

**Data Table — Experiment 2**

| Run | Preset / Action | Trail Mass (50 → 100 → 200) | Food Reached (50 → 100 → 200) | Active Veins (50 → 100 → 200) | Mode / Steps |
|---|---|---|---|---|---|
| A | Foraging Network | | | | |
| B | Chemotaxis & Aversion | | | | |
| C | + Right-click block @ 60 | | | | |

---

## Experiment 3: Maze Solving & Adaptive Flow Networks (Tero–Nakagaki)

**Objective**: Test how flow nonlinearity `γ` and tube mortality `μ` prune a braided maze into a minimum-length flow pathway.

**Hypothesis**: Per Tero et al. (2007, 2010) and Nakagaki et al. (2000), `Flow Nonlinearity γ = 1.0` remains diffuse with weak pruning; `γ = 1.8–2.5` amplifies high-flux tubes so redundant loops retract (`Active Veins` falls, `Trail Mass` concentrates) and `Path Length` converges toward the shortest source–sink route, with higher `Tube Mortality μ` speeding removal of low-flow branches.

**UI Steps**
1. **Run A (linear)**: Preset `Maze Shortest Path`; set `Flow Nonlinearity γ = 1.0`, `Tube Mortality μ = 0.35`, `Time Scale = 1.0`, `Seed = 1337`; Reset and run to **40, 80, 120 steps**.
2. **Run B (nonlinear default)**: Set `Flow Nonlinearity γ = 1.8`, `Tube Mortality μ = 0.35`; Reset and run to **40, 80, 120 steps**.
3. **Run C (strong pruning)**: Set `Flow Nonlinearity γ = 2.5`, `Tube Mortality μ = 0.80`; Reset and run to **40, 80, 120 steps**.

**Metrics to Record**: `Mode`, `Trail Mass`, `Active Veins`, `Path Length`, `Mean Flow`, `Steps`.

**Expected Qualitative Outcome**: Mean flow remains positive in all runs. Run A retains a broad web of active edges with little `Path Length` improvement. Runs B and C retract dead-end loops, decrease `Active Veins`, concentrate `Trail Mass` into main channels, and shorten `Path Length` toward the shortest source–sink corridor.

**Discussion Questions**
1. Why does `γ > 1` create a bifurcation where a redundant mesh collapses to a tree-like shortest path?
2. How did Tero et al. (2010) demonstrate a trade-off between transport efficiency and fault tolerance in the Tokyo rail network analogue?

**Data Table — Experiment 3**

| Run | γ | μ | Trail Mass (40 → 80 → 120) | Active Veins (40 → 80 → 120) | Path Length (40 → 80 → 120) | Mean Flow (40 → 80 → 120) | Mode / Steps |
|---|---|---|---|---|---|---|---|
| A | 1.0 | 0.35 | | | | | |
| B | 1.8 | 0.35 | | | | | |
| C | 2.5 | 0.80 | | | | | |

---

## Experiment 4: Peristaltic Shuttle Streaming & Synchronization

**Objective**: Track oscillatory `Mean Flow` reversals and Kuramoto phase coherence (`Sync Order`) across time scales and initial seeds.

**Hypothesis**: Per Alim et al. (2017), distributed actomyosin pressure sources drive rhythmic shuttle flow whose direction reverses every half-cycle (~30 steps at base rate). Neighbouring phase oscillators couple diffusively, causing `Sync Order` (`r ∈ [0, 1]`) to climb toward `1` as global reversals emerge; increasing `Time Scale` accelerates both radius adaptation (`Trail Mass`) and phase locking per simulation step, while changing `Seed` alters initial phase jitter and transient ordering.

**UI Steps**
1. **Run A (baseline)**: Preset `Shuttle Streaming`; keep defaults (`Time Scale = 1.0`, `Seed = 1337`, `Stimulus Period = 30`); Reset and run to **30, 60, 120, 180 steps**.
2. **Run B (fast scale)**: Set `Time Scale = 2.0`; Reset and run to **30, 60, 120, 180 steps**.
3. **Run C (new seed)**: Restore `Time Scale = 1.0`, set `Seed = 42`; Reset and run to **30, 60, 120, 180 steps**.

**Metrics to Record**: `Mode`, `Trail Mass` (mean tube radius), `Mean Flow`, `Sync Order`, `Steps`.

**Expected Qualitative Outcome**: Visual veins pulse and reverse brightness as flow changes sign. `Mean Flow` oscillates roughly every 60 steps (~half-cycle at 30, full cycle at 60). `Sync Order` starts below 1 and rises toward 1 in Run A; Run B reaches coherent radius growth and phase locking faster per step; Run C follows a slightly different transient trajectory yet still synchronizes. Note: `Stimulus Period` applies to memory mode in the current build.

**Discussion Questions**
1. What advantage does a distributed array of contractile pressure sources have over a single central pump in an irregular vein network?
2. Why does wall shear stress (`τ_w ∝ |Q| / r³`) combined with homeostatic radius adaptation stabilize tube calibres over many oscillations?

**Data Table — Experiment 4**

| Run | Time Scale / Seed | Trail Mass (30 → 60 → 120 → 180) | Mean Flow (30 → 60 → 120 → 180) | Sync Order (30 → 60 → 120 → 180) | Mode / Steps |
|---|---|---|---|---|---|
| A | 1.0 / 1337 | | | | |
| B | 2.0 / 1337 | | | | |
| C | 1.0 / 42 | | | | |

---

## Experiment 5: Habituation, Recovery & Anticipation

**Objective**: Measure habituation to a bitter barrier, verify spontaneous recovery when the barrier is removed, and detect learned anticipation before periodic withheld pulses.

**Hypothesis**: Per Boisseau et al. (2016), repeated exposure to the central bitter strip increases `Habituation` toward 1; removing the strip causes decay in `Habituation` (spontaneous recovery), followed by re-learning when the strip returns. Per Saigusa et al. (2008), under periodic pulses every `Stimulus Period` steps, `Anticipation` jumps to `1.00` during the 4-step withheld window at the end of cycle 3 (steps `3P − 4` to `3P − 1`), scaling with the trained period.

**UI Steps**
1. **Run A (default period `P = 30`)**: Preset `Habituation & Memory`; defaults (`Agents = 3500`, `Stimulus Period = 30`, `Time Scale = 1.0`, `Seed = 1337`); Reset and record at **60** (mid-training), **118** (inside withheld window 116–119), **120** (post-window), and **185** (cycle 6, bitter strip off since step 180).
2. **Run B (short period `P = 15`)**: Set `Stimulus Period = 15`; Reset and record at **30**, **58** (withheld window 56–59), and **95** (strip off since step 90).
3. **Run C (recovery & re-acquisition, `P = 30`)**: Restore `Stimulus Period = 30`; Reset and record at **180** (strip turns off), **210** (mid recovery), and **245** (cycle 8, strip returns at step 240).

**Metrics to Record**: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Habituation`, `Anticipation`, `Steps`.

**Expected Qualitative Outcome**: In Run A, `Habituation` rises during training; at step 118 `Anticipation` spikes to `1.00` and decays by `0.90` per step once the window ends; from step 180 onward, `Habituation` declines during strip-off cycles 6–7. Run B shows the anticipation pulse shifted to steps 56–59 (`3×15 − 4` to `3×15 − 1`) with lower `Habituation` accumulated at cycle 3. Run C demonstrates spontaneous recovery at 210 and renewed rise at 245.

**Discussion Questions**
1. Why is spontaneous recovery (rather than permanent extinction) a hallmark that separates habituation from motor fatigue or sensory damage?
2. How does the shift of the `Anticipation = 1.00` pulse from step 118 (`P = 30`) to step 58 (`P = 15`) demonstrate temporal learning of the stimulus schedule?

**Data Table — Experiment 5**

| Run | Period / Step | Habituation | Anticipation | Trail Mass | Food Reached | Active Veins | Mode / Steps |
|---|---|---|---|---|---|---|---|
| A | P = 30 @ 60 | | | | | | |
| A | P = 30 @ 118 | | | | | | |
| A | P = 30 @ 120 | | | | | | |
| A | P = 30 @ 185 | | | | | | |
| B | P = 15 @ 30 / 58 / 95 | | | | | | |
| C | P = 30 @ 180 / 210 / 245 | | | | | | |

---

## Consolidated Summary Sheet Template

| Experiment | Mode | Trail Mass | Food Reached | Active Veins | Path Length | Mean Flow | Sync Order | Habituation | Anticipation | Steps |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 — Foraging Network | | | | | | | | | | |
| 2 — Chemotaxis & Aversion | | | | | | | | | | |
| 3 — Maze Shortest Path | | | | | | | | | | |
| 4 — Shuttle Streaming | | | | | | | | | | |
| 5 — Memory & Habituation | | | | | | | | | | |
