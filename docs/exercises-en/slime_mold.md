# Exercises — *Physarum polycephalum* (`slime_mold`)

Hands-on exercises for the four-mode slime-mold simulation (`160×120` toroidal grid, `copper` colormap). Presets: `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`. Defaults: `agents = 3500`, `sensor_angle_deg = 22.5°`, `sensor_offset = 9`, `turn_angle_deg = 45°`, `decay = 0.04`, `diffusion = 0.35`, `flow_gamma = 1.8`, `mortality = 0.35`, `stimulus_period = 30`, `time_scale = 1.0`, `seed = 1337`.

## A. Biology and Models

### 1. Chemotaxis and aversion in the sensing function
The agent score is `S = Φ·(1 + 2·food) − 3·repel·(1 − 0.9·h)`.
(a) Why is the food multiplier 2 and the repel weight 3?
(b) What happens to the barrier penalty as `h → 1`?
(c) Predict how `chemotaxis` differs from `foraging_network` in `Food Reached` and trail geometry.

**Answer.**
(a) A food cell triples the perceived trail (`1 + 2 = 3`); a repellent cell subtracts up to 3, enough to turn agents away at typical trail levels (~1–3), while a heavily reinforced trail can still override the penalty.
(b) At `h = 1` the penalty shrinks to `3·0.1 = 0.3`, so a habituated agent behaves almost as if the barrier were absent.
(c) `chemotaxis` adds a full-height `repel = 1` strip at `x ∈ [W/2−3, W/2+3)`; agents bend around it, so `Food Reached` grows more slowly and a trail gap forms in the barrier columns. Left-click adds food (disc r=8, clamped to 2); right-click adds repellent and should locally divert veins.

### 2. Shuttle-streaming biology and Poiseuille scaling
Explain why a real *Physarum* plasmodium shuttles endoplasm back and forth, and derive why wall shear stress scales as `τ_w ∝ |Q| / r³` for a tube of radius `r`.

**Answer.** The plasmodium is a syncytium: gel-like ectoplasm forms tubes around fluid endoplasm. Cortical actomyosin contractions generate propagating pressure waves (not a single heart) that push endoplasm at ~1 mm/s and reverse with a period of roughly 60–120 s (~90 s typical, temperature- and size-dependent; Alim et al. 2017).
For laminar Poiseuille flow `Q = π r⁴ Δp / (8 η L)`, so `Δp/L ∝ Q / r⁴` and wall shear `τ_w = (r/2)(Δp/L) ∝ |Q| / r³`. Sustained high shear dilates a tube; low shear constricts it — shear-stress remodelling couples flow to geometry.

### 3. Jones (2010) PTS steering rules
With `SA = 22.5°`, `RA = 45°`, an agent senses `F = 0.2`, `L = 0.5`, `R = 0.1`.
(a) What is its new heading? (b) What happens when `F` is strictly smallest, and why is that step random? (c) Which `(SA, RA)` regimes produce networks versus waves?

**Answer.**
(a) `L > R`, so the agent turns toward the left sensor: `θ' = θ − 45°`. If `F` is strictly largest it keeps heading; ties between `L` and `R` leave it unchanged.
(b) If `F` is strictly smallest, it rotates by `+RA` or `−RA` with probability 0.5 each (symmetry breaking / exploration, Jones 2010).
(c) Networks form at `SA ≈ 22.5°–60°`, `RA ≈ 30°–45°`, moderate offset, slow decay (Aether defaults lie here); high `SA` with low `RA` produces oscillating waves.

### 4. Tero–Nakagaki solver: from Poiseuille to `dD/dt`
Starting from `Q_ij = (D_ij/L_ij)(p_i − p_j)` and Kirchhoff's law `Σ_j Q_ij = 0`, explain how Aether solves for pressures and show the adaptation fixed point is `D = |Q|^γ/μ`. Why does `γ > 1` prune the mesh?

**Answer.** With `c_e = D_e/L_e`, each open node except the sink satisfies `p_u = (b_u + Σ c_e p_v)/Σ c_e` (`b = 1` at `src = (1,1)`, else 0; `p_sink = 0`). Aether runs 30 Gauss–Seidel SOR sweeps (`ω = 1.5`), then `Q_e = c_e(p_u − p_v)`.
Setting `dD/dt = 0` gives `D = |Q|^γ/μ`. For `γ > 1` the positive feedback on high-flux tubes is superlinear: small flux differences amplify until weak tubes decay to `1e-4` and only shortest/high-flux routes survive (bifurcation above a critical `γ`).
Implementation details: gain is `min((|Q_e|/q_ref)^γ, 50)` with `q_ref = mean|Q_e|`, `rate = 0.08·scale`, `D ∈ [1e-4, 200]`, `γ ∈ [1,3]`, `μ ∈ [0.01,2]`.

## B. Hands-On UI and Metrics

### 5. Foraging network: reading Trail Mass, Active Veins, Food Reached
Load `foraging_network`. Sweep `agents` (500→8000), `sensor_angle_deg`, and `turn_angle_deg`. What do the three metrics measure, and what trends should you see?

**Answer.** `Trail Mass` = mean trail over 19,200 cells; `Active Veins` = count of cells with `trail > 0.15`; `Food Reached` = fraction of cells with `food > 0.5` that also have `trail > 0.2`.
Expect `Trail Mass` to rise then plateau at the deposit–diffusion–decay equilibrium, `Active Veins` to grow and stabilise into a reticular network linking the three radius-7 food blobs at `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`, and `Food Reached` to approach 1. Agents spawn on a golden-angle ring (radius 12) at the centre.
Low `agents` or high `decay` shrinks `Active Veins` and lowers `Trail Mass`; changing `agents` or `seed` resets the run.

### 6. Maze solver: pruning, Path Length, and the fallback trap
Run `maze` with `flow_gamma = 1.0`, `1.8`, and `2.5` at `mortality = 0.35`. Read `Active Veins`, `Path Length`, `Mean Flow`, `Trail Mass`. Why is `Path Length` alone not proof of shortest-path convergence?

**Answer.** `Active Veins` = edges with `D > 0.1·max(D)` and `D > 1e-3`; `Trail Mass` = mean `D`; `Mean Flow` = `q_ref`; `Path Length` = BFS hop count from `src (1,1)` to `sink (29,45)` over edges with `D ≥ 0.15·max(D)`.
At `γ = 1.0` pruning is weak: many edges stay active (`Active Veins` and `Trail Mass` high, diffuse network). At `γ = 1.8–2.5` conductance concentrates on high-flux routes, `Active Veins` falls, and `Path Length` drops toward the precomputed `shortest` hop count.
The trap: if the active subgraph disconnects, `maze_bfs` returns `-1` and `Path Length` silently falls back to `shortest`. A low `Path Length` with collapsed `Active Veins` or erratic `Mean Flow` can mean a broken network, not a solved maze — always read the metrics together. `seed` changes the braided DFS maze (`35%` wall removal), so `shortest` itself varies.

### 7. Shuttle streaming: Mean Flow, Flow Reversal, Sync Order
Run `shuttle`. Explain the three telemetry signals and predict the effect of sweeping `stimulus_period` and `time_scale`.

**Answer.** The streaming graph is a `16×12` grid (192 nodes, 356 edges). Each node is a Kuramoto oscillator, `ω_i = (2π/60)(1 + 0.05(rand−0.5))` (±2.5% spread), coupled with `K = 0.8` normalised by degree.
`Sync Order` is the Kuramoto order parameter `r = |Σ e^{iφ_i}|/192 ∈ [0,1]`. It starts high (~0.85) because of the `0.12x` column phase gradient, then rises toward ~1 as coupling locks the phases.
`Mean Flow` = mean `|Q_e|` with `Q_e = r_e⁴(p_u − p_v)` driven by actomyosin sources `−0.6·ω·cos(φ)·(0.4 + 0.6x)`; it oscillates at the ~60-step period. `Flow Reversal` = `Σ_h Q / Σ_h |Q|` over the 180 horizontal edges: the sign gives global direction, `|value| → 1` means coherent reversal.
Traps: `stimulus_period` has no effect in this mode (period is hard-coded to 60 steps) — use `time_scale`. `Active Veins` is 0; `Trail Mass` is mean radius `r`, settling where `|Q|/(r³ + 0.05) ≈ 0.4 r`.

### 8. Memory: Habituation, spontaneous recovery, Anticipation
Run `habituation` with `stimulus_period = 30`. Map the protocol onto the metrics and estimate `Habituation` after cycles 0–5 and after the first off-period (cycles 6–7).

**Answer.** The bitter strip (`repel = 1`, `gx 76..=84`) is on while `(cycle % 8) < 6` and off for cycles 6–7 (steps 180–239). Defensive windows — dry-shock `cycle < 3 && pos < 4` and withheld `cycle == 3 && pos ≥ period−4` — drop speed to `0.4·scale` and suppress deposit.
Per-agent `h_i` grows only in the exposure band `gx 66..=94` during active cycles: `h ← h + 0.006·scale·(1−h)`; during off cycles it decays `h ← h − 0.002·scale·h` (spontaneous recovery). `Habituation` = `mean(h_i)`.
An agent staying in the band reaches `h ≈ 1 − 0.994^180 ≈ 0.66` after 180 active steps (cycles 0–5), then recovers to `≈ 0.66·0.998^60 ≈ 0.59` over cycles 6–7 (~11% drop).
`Anticipation` is `0` in cycles 0–2, `1.0` during the 4-step withheld window at the end of cycle 3, then decays `×0.9` per step. Compare with Boisseau et al. (2016) and Saigusa et al. (2008).

## C. Open Questions and Experiment Design

### 9. Is memory-mode habituation genuine learning?
Critique the memory model: what does `h_i` actually track, and how could you test whether it measures avoidance reduction rather than proximity?

**Answer.** `h_i` increases whenever the agent is in `gx 66..=94` with the strip active, regardless of whether it touches the strip or turns away; the `repel_eff` variable is computed but unused, and the repellent field is static and non-diffusing. Agents spawn at `0.34W` (ring radius 8), outside the band, so growth requires migrating toward the strip.
Test: log strip occupancy over time and compare `Food Reached` against `Habituation`; if `h_i` saturates while occupancy stays flat, it is only an exposure counter. Proposed fix: gate `h_i` growth on actual repellent contact (`repel[idx] > 0`), and add a novel second repellent patch to test dishabituation.

### 10. Anticipation vs schedule artefact
In `memory` mode, `Anticipation` is a hard-coded window indicator. Design an experiment to distinguish learned temporal anticipation from a schedule artefact.

**Answer.** Run two protocols at the same average stimulus rate: (a) the periodic `stimulus_period` schedule, and (b) a jittered/randomised dry-shock schedule. Genuine prediction should appear before the predictable onset and vanish under jitter; the current metric reads `1.0` whenever the withheld window triggers, independent of history.
A stronger test of Saigusa et al. (2008): change `stimulus_period` mid-run (it does not reset the run; the `steps`-based cycle boundaries shift) and check whether anticipatory pre-onset slowing extinguishes. In the code, anticipation would need a slow learned variable (e.g. phase-locked speed modulation) rather than a window flag.

### 11. Fault tolerance and multi-objective networks (Tero et al. 2010)
The maze mode solves one source–sink pair. Sketch an experiment using seeds and edge cuts to test whether the pruned network trades efficiency for fault tolerance.

**Answer.** Sweep `seed` to generate different braided mazes and record `shortest` vs converged `Path Length`. Then, in a modified copy of `build_maze`, cut the highest-conductance edge on the source–sink path after convergence and re-run `step_maze`: a pure minimum-cost tree disconnects (`Path Length` falls back to `shortest`), while a redundant network re-routes with a transient dip in `Mean Flow` before recovery.
Compare `Trail Mass` (construction/maintenance cost) against `Path Length` (transport efficiency) and recovery after cuts — mirroring Tero et al.'s (2010) Tokyo rail analysis of cost, efficiency, and resilience.

### 12. Synchronisation and time-scale invariance
Does `time_scale` change the streaming steady state? Derive what pure time-rescaling would predict, and design a run matrix to test it.

**Answer.** In `step_stream`, `scale` multiplies both the phase update (`dφ/dstep = scale·(ω + coupling)`) and radius adaptation (`0.02·scale`), while the SOR pressure solve is fixed at 20 iterations per step. Pure rescaling predicts `Sync Order` and `Flow Reversal` amplitude are unchanged in step-indexed steady state, with `Mean Flow` oscillating faster in wall-clock time.
In practice, higher `time_scale` advances phases further per SOR solve, so phases can lock before pressures converge, shifting `Sync Order` and peak `|Flow Reversal|`. Run `time_scale ∈ {0.2, 0.5, 1.0, 2.0, 4.0}` at fixed `seed`, compare time-averaged `Sync Order`, `Mean Flow`, and `Flow Reversal` amplitude, and test whether `r → 1` as `K = 0.8` exceeds the `±2.5%` frequency spread.

## References

- Jones, J. D. (2010). Characteristics of pattern formation and evolution in approximations of *Physarum* transport networks. *Artificial Life*, 16(2), 127–153.
- Nakagaki, T., Yamada, H., & Tóth, Á. (2000). Maze-solving by an amoeboid organism. *Nature*, 407, 470.
- Tero, A., Kobayashi, R., & Nakagaki, T. (2007). A mathematical model for adaptive transport network in path finding by true slime mold. *J. Theor. Biol.*, 244(4), 553–564.
- Tero, A., et al. (2010). Rules for biologically inspired adaptive network design. *Science*, 327(5964), 439–442.
- Saigusa, T., Tero, A., Nakagaki, T., & Kuramoto, Y. (2008). Amoebae anticipate periodic events. *Phys. Rev. Lett.*, 100, 018101.
- Boisseau, R. P., Vogel, D., & Dussutour, A. (2016). Habituation in non-neural organisms: evidence from slime moulds. *Proc. R. Soc. B*, 283, 20160446.
- Alim, K., et al. (2017). Random network peristalsis in *Physarum polycephalum* organizes fluid flows across an irregular network. *PNAS*, 114(20), 5136–5141.
- Reid, C. R., et al. (2012). Slime mold uses an externalized spatial "memory" to navigate in complex environments. *PNAS*, 109(42), 17490–17494.
