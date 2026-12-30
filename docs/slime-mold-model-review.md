# Critical Scientific Review — Aether's *Physarum polycephalum* Model

> Target: `crates/aether-core/src/sims/slime_mold.rs` (`slime_mold`, toroidal `160 × 120` grid, `copper` colormap).
> Companion docs: `slime-mold-vi.md`, `slime-mold-math-notes.md`, `slime-mold-faq-vi.md`.

---

## 1. Scope and Verdict

The simulation packs four **decoupled phenomenological modes** into one struct: `foraging` (Jones 2010 PTS), `maze` (Tero–Nakagaki adaptive conductance), `streaming` (peristaltic oscillators + Kirchhoff + Kuramoto + shear-stress radius adaptation), and `memory` (habituation + periodic anticipation). All four share only `scale = clamp(60·dt, 0.25, 2.0)·time_scale` and a 64-bit LCG seed; switching `behavior_mode` or preset resets fields in `init_layout`. There is no unified plasmodium state, no cytoplasm mass, and no bridge between the agent field and the graph modes.

Overall: `maze` is the most mathematically faithful; `foraging` is a fair PTS re-implementation with Aether-specific chemotaxis bolted on; `streaming` and `memory` are illustrative phenomenology rather than predictive biophysical models.

---

## 2. `foraging` — Jones (2010) PTS

**Faithful to Jones (2010):** three sensors (forward θ, left θ−α, right θ+α) at distance `sensor_offset`; discrete steering ±`turn_angle_deg`; coin-flip when both sides exceed forward; defaults `SA = 22.5°`, `RA = 45°`, `s = 9`, `decay = 0.04`, `diffusion = 0.35` sit in Jones' network-forming regime. Trail update is one explicit Jacobi step with 5-point blur `(4c+l+r+u+d)/8`, mixed by `diffusion` and multiplied by `clamp(1 − decay·scale, 0, 1)`, matching a discretized `∂Φ/∂t = D∇²Φ − δΦ + deposit`.

**Aether-specific additions (not in Jones 2010):** the sense function `trail·(1 + 2·food) − 3·repel·(1 − 0.9·hab)` injects chemotaxis as a scalar bias on trail, not as a chemical gradient; deposit is boosted by `(1 + 0.5·food)·scale` (capped at 40); `food` and `repel` are static stamped fields clamped to `[0, 2]` with no consumption or decay.

**Scientific gap:** agents are point particles on a shared scalar field — no cytoplasm volume, no tube cross-section, no anastomosis/fusion, no mechanical coupling. It reproduces network *morphology* qualitatively, not flow or pressure dynamics. No nutrient depletion or metabolic maintenance links foraging to growth.

---

## 3. `maze` — Tero–Nakagaki Adaptive Conductance Network

**Equation fidelity:** Poiseuille `Q_e = (D_e/L_e)(p_u − p_v)` and Kirchhoff weighted Laplacian `(Σc_e)p_u − Σc_e p_v = b_u` with `b_src = 1`, `p_sink = 0`, `c_e = D_e/L_e`. Conductance update `D_e ← clamp(D_e + 0.08·scale·(min((|Q_e|/q_ref)^γ, 50) − μD_e), 1e-4, 200)` follows the form `dD/dt = |Q|^γ − μD`.

**Numerical deviations from Tero (2007/2010):**
- Flux is normalized each step by `q_ref = max(Σ|Q|/E, 1e-9)`, removing absolute units so `μ` becomes a relative decay rate rather than a physical time constant.
- Pressure is solved with 30 fixed Gauss–Seidel/SOR sweeps (`ω = 1.5`) with no residual check; with `D` up to 200 the contrast is high and early-step `Q_e` is approximate.
- Edge lengths are randomized `L_e = 1.0 + 0.15·rand ∈ [1, 1.15)`, which is the sole symmetry-breaker on equal-hop routes. This is realistic noise but makes path selection seed-dependent.

**Experiment mapping:**
- **Nakagaki et al. (2000, *Nature*) maze:** qualitatively correct — `γ = 1.8 > 1` destabilizes the uniform state, low-flux edges drain to the `1e-4` floor, and the active network (`D ≥ 0.15·max_d`) collapses to a short path between `(1,1)` and `(45,29)`. However, the maze is a braided DFS grid (`48×32`, 23×15 logical cells, ~35% walls removed) with **one** source–sink pair; the experiment had two food ends and an initial spreading phase, whereas Aether starts uniform `D = 1`.
- **Tero et al. (2010, *Science*) Tokyo rail:** **not reproduced.** No multi-terminal (36 stations) layout, no geographic graph, and no cost/fault-tolerance/transport-efficiency trade-off. This is the largest gap relative to published work.
- `Path Length` is a BFS hop count over active edges while conductance competition is length-weighted; the two metrics are on different scales.

---

## 4. `streaming` — Shuttle Streaming

**Implemented:** `16 × 12` grid (`SN = 192`, 356 edges), `r_e = 0.8`, initial phases `φ_i = 0.12x_i + 0.1(rand−0.5)`, `ω_i = (2π/60)(1 + 0.05(rand−0.5))`. Pressure source `src_i = −0.6·ω_i·cos(φ_i)·(0.4 + 0.6x_i)`, Poiseuille conductance `c_e = r_e^4`, 20 SOR sweeps (`ω = 1.4`), `p[0] = 0` gauge, `Q_e = c_e(p_u − p_v)`. Shear adaptation `τ_e = |Q_e|/(r_e^3 + 0.05)`, `r_e ← clamp(r_e + 0.02·scale·(τ_e − 0.4r_e), 0.15, 2.2)`. Plain Kuramoto `φ̇_u = ω_u + 0.8·(Σ sin(φ_v−φ_u))/deg_u`; `sync_order = |Σ e^{iφ_i}|/SN`.

**vs real syncytium biology (Kamiya 1950; Tero 2010):** real shuttle streaming is a **traveling actomyosin contraction wave** along tube walls, period ~90 s (1–3 min), peak velocity ~1 mm/s. Aether hard-codes a 60-step period with no physical seconds, no propagating wave, no tube elasticity or viscoelastic wall lag, and no hydrodynamic viscosity coupling.

**Key internal tension:** the source uses `cos(φ_i)` while Kuramoto coupling uses `sin(φ_v − φ_i)`. Strong locking (`K = 0.8`, `r → 1`) aligns every source in phase (global reversal) but erases the initial spatial gradient `0.12x` that would carry a propagating contraction wave; weak coupling preserves local peristalsis but weakens `flow_reversal`. Wave speed and synchronization cannot be controlled independently.

**Other idealizations:** `Σ src_i ≠ 0`, so pinned node `p[0]` absorbs net flux — a pressure gauge, not a physical reservoir. The `(0.4 + 0.6x)` ramp breaks left–right symmetry heuristically. No memory or anticipation mechanism exists in this mode despite Saigusa (2008)/Reid (2012) being cited elsewhere.

---

## 5. `memory` — Habituation and Anticipation

**Implemented:** reuses `step_pts` on `160×120` with food disc (radius 8) at `(0.85W, 0.5H)`, static 9-column `repel = 1.0` strip at `gx ∈ [W/2−4, W/2+4]`, agents spawned at `(0.34W, 0.5H)` radius 8. Schedule with `period = max(round(stimulus_period), 5)`, `cycle = steps/period`, `pos = steps%period`:
- `strip_on = (cycle mod 8) < 6`
- `pulse = cycle < 3 && pos < 4`
- `withheld_window = cycle == 3 && pos ≥ period − 4`
- `defensive = pulse || withheld_window` → speed 0.4, no trail deposit.
Per-agent `h_i ∈ [0,1]`: inside `|gx − W/2| ≤ 14` and `strip_on`, `h_i += 0.006·scale·(1−h_i)`; when `!strip_on`, `h_i −= 0.002·scale·h_i` (spontaneous recovery). Effective repel weight is `1 − 0.9·h_i`.

**vs Boisseau et al. (2016):** qualitatively captures habituation to repeated harmless salt/caffeine — `h_i` reduces avoidance so agents cross faster.

**vs Boussard et al. (2019):** fails to capture the **distributed, network-encoded** memory. `h_i` lives per agent, not in vein topology or flow; fragmentation/memory loss is not modelled. Moreover:
- Exposure is **positional** (`|gx − W/2| ≤ 14`, wider than the 9-column strip), not sensory — no check that `repel` is actually sensed.
- The `repel` field is **never toggled**; `strip_on` only gates `h_i` dynamics, so "recovery" is decay of `h_i` during 2 off-cycles while the barrier remains physically present.
- `anticipation` is a **fixed event flag** (`1.0` during `withheld_window`, `0.0` for `cycle < 3`, else `×0.9` per step) — not a phase learner. It reports `1.0` regardless of whether agents turn toward food, and cannot reproduce Reid et al. (2012)'s skipped-period result. `pulse` is likewise a hard-coded 3-cycle window.

---

## 6. Parameter Scaling and Observables Mapping

**Scaling choices:**
- Time: `scale = clamp(dt·60, 0.25, 2.0)·time_scale`; `dt` enters nowhere else. Oscillator period is fixed at 60 steps; `stimulus_period` is in simulation steps (10–120), not seconds. No physical units (grid cell ↔ mm, step ↔ s) are defined.
- Space: toroidal `160×120` for PTS/memory; fixed `48×32` maze and `16×12` streaming grid, independent of window size.
- Stability clamps (`gain ≤ 50`, `D ∈ [1e-4, 200]`, `r ∈ [0.15, 2.2]`, trail cap 40) are numerical guards, not biology. Explicit Euler with fixed `scale` and fixed SOR sweeps means large `time_scale` can push updates past accuracy without any convergence monitor.

**Metrics → experimental observables:**

| Metric | Code definition | Experimental analogue | Fidelity |
|---|---|---|---|
| `Trail Mass` | Mean `trail` / `D` / `r` | Network biomass / total vein length | Qualitative, unnormalized |
| `Food Reached` | Fraction of `food > 0.5` cells with `trail > 0.2` | Foraging success / connectivity | Reasonable proxy |
| `Active Veins` | Cells `trail > 0.15` / edges `D > 0.1·max_d` | Active vein count, pruning extent | Good for `maze` |
| `Path Length` | BFS hops over active edges | Optimal path length (Nakagaki 2000) | Discrete hops, not mm |
| `Mean Flow` | `q_ref` (maze) / mean `|Q|` (streaming) | Mean streaming velocity (~1 mm/s) | No physical units |
| `Flow Reversal` | `Σ_h Q / Σ_h |Q|` over horizontal edges | ~90 s reversal cycle | Sign only, not frequency |
| `Sync Order` | `|Σ e^{iφ_i}|/SN` | Global phase coherence | Correct Kuramoto order parameter |
| `Habituation` | Mean `h_i` | Reduced avoidance over repetitions | Qualitative |
| `Anticipation` | Window flag + 0.9 decay | Turning toward food before feeding | **Does not map** to behavior; pure flag |

Only `Sync Order` (and partly `Active Veins`/`Path Length`) has a mathematically grounded counterpart; `Mean Flow`, `Flow Reversal`, `Habituation`, and `Anticipation` are unitless proxies requiring calibration before quantitative comparison.

---

## 7. Idealizations vs Real Syncytium Biology

1. **No cytoplasm mass/volume:** point agents; no redistribution of endoplasm between tubes.
2. **No anastomosis:** PTS agents never fuse into tubes with cross-section; the "network" is only a blurred scalar field.
3. **No wall elasticity:** `streaming` radius adapts instantaneously to shear; no viscoelastic lag.
4. **No nutrient depletion or metabolic cost:** `food`/`repel` static; no energy budget links foraging to network maintenance.
5. **Artificial timescales:** 60-step oscillator, step-based `stimulus_period`; `time_scale` rescales all processes uniformly.
6. **Uncontrolled convergence:** 30/20 fixed SOR sweeps, explicit Euler on `D_e` and `φ_i`; clamps mask potential overshoot at large `scale`.
7. **No structured biological noise:** single LCG; no temperature, humidity, or blue-light fluctuations.
8. **Four isolated modes:** no state handoff; changing mode wipes fields.

---

## 8. Prioritized Recommendations

1. **`memory`:** gate `h_i` update on sensed `repel`; let the barrier actually turn off during off-cycles; replace `anticipation` with a phase predictor and measure pre-window heading bias toward food (to address Saigusa 2008 / Reid 2012).
2. **`maze`:** add SOR residual or sparse direct solve; align `path_length` weighting with `len_e`; support multi-source/multi-sink graphs to approach Tero (2010).
3. **`streaming`:** add Sakaguchi phase lag `sin(φ_v − φ_u − α)` or couple source to local phase gradient so wave speed and synchronization decouple; add finite propagation delay along edges.
4. **`foraging`:** add food consumption and trail maintenance cost; introduce agent mass/fusion or couple trail field to graph conductance.
5. **Whole model:** define physical unit mappings (cell ↔ mm, step ↔ s) so `Mean Flow` and `Path Length` can be compared with experiment.

---

## 9. Conclusion

Aether models *Physarum* as four **separate phenomenological simulations**, not one plasmodium. `maze` is the most faithful to Tero–Nakagaki (2007) and qualitatively solves Nakagaki (2000), but does not reach the multi-terminal optimal network of Tero (2010). `streaming` captures shuttle flow and shear-stress adaptation qualitatively while lacking traveling peristaltic waves and containing the `cos(φ)` vs `sin(Δφ)` tension. `foraging` follows Jones (2010) at its core with Aether-specific chemotaxis. `memory` illustrates Boisseau (2016) habituation but not Boussard (2019) network-distributed memory, and `anticipation` is currently only a timing flag. The accompanying docs already state many of these limits honestly; this review ties them to the published experiments and ranks the highest-value fixes.
