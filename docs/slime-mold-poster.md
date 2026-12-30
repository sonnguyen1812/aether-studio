# Physarum polycephalum — Slime Mold Simulation Poster

**Simulation** `slime_mold` · **Category** Biology · **Grid** `160 × 120` toroidal (`19,200` cells) · **Colormap** `copper` · **Source** `crates/aether-core/src/sims/slime_mold.rs`

---

## 1. Biology in Brief

- **Plasmodium**: a giant multinucleate syncytium of *Physarum polycephalum* (Amoebozoa, Myxogastria) — a single continuous cytoplasm with millions of diploid nuclei in a gel-like ectoplasmic tube network.
- **Chemotaxis**: expands toward nutrients (glucose, oat flakes, peptones, amino acids) and avoids noxious regions (high salt, bitter quinine, blue light, desiccation).
- **Adaptive veins**: tubes carrying high flux thicken and persist; low-flux tubes narrow and are pruned, yielding transport networks that balance efficiency against construction and maintenance cost.
- **Shuttle streaming**: endoplasm oscillates back and forth inside tubes at ~1 mm/s with a reversal period near ~90 s (60–120 s, temperature- and size-dependent); wall shear stress remodels tube radius.
- **Non-neural memory**: habituation to harmless bitter barriers (Boisseau et al. 2016), anticipation of periodic drying (Saigusa et al. 2008), and externalized spatial memory via slime trails (Reid et al. 2012).

## 2. Model at a Glance

- **Four decoupled modes** in one struct: `foraging`, `maze`, `streaming`, `memory`. Changing `behavior_mode`, `seed`, or a preset resets the layout; `agents` resets only in `foraging`/`memory`.
- **Time scaling**: every step uses `scale = clamp(dt · 60, 0.25, 2.0) · time_scale`; `dt` enters nowhere else. Fields are `f32`; metrics accumulate in `f64`; a 64-bit LCG (`state·6364136223846793005 + 1442695040888963407`) seeds all randomness.
- **Rendering**: `maze` draws log-scaled max incident conductance per node (closed `0.04`, source `1.25`, sink `1.15`); `streaming` rasterizes each edge at 9 samples with flow direction `tanh(6Q)`; `foraging`/`memory` composite `0.45·trail + 1.6·food − 0.7·repel` (floored at 0).

## 3. The Four Behavior Modes

### 3.1 Foraging — Jones (2010) Physarum Transport System

- **Agents**: `agents` particles (default 3500) on a `160×120` toroidal grid; spawn on a radius-12 golden-angle ring at domain centre; each carries `(x, y, θ)`.
- **Sensing**: `S = Φ·(1 + 2·food) − 3·repel·(1 − 0.9·h)` sampled at front `θ`, left `θ−SA`, right `θ+SA`, offset `s` cells ahead (`SA = 22.5°`, `s = 9`, `RA = 45°` defaults).
- **Steering**: keep heading if `F` is strictly largest; random `±RA` coin-flip if `F` is strictly smallest; otherwise rotate `±RA` toward the larger of `L`/`R`.
- **Deposit & field**: move `scale` cells, wrap, deposit `(1 + 0.5·food)·scale` into `trail` (cap 40); one Jacobi step `trail' = ((1−D)·trail + D·blur)·keep`, `blur = (4c+L+R+U+D)/8`, `keep = clamp(1 − decay·scale, 0, 1)`.
- **Layout**: three radius-7 food discs at `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; `chemotaxis` preset adds a full-height `repel = 1` strip at `x ∈ [W/2−3, W/2+3)` (6 columns).

### 3.2 Maze — Tero–Nakagaki Adaptive Conductance Network

- **Graph**: `48×32` cell grid (`1,536` nodes; `23×15` logical cells) built by seeded randomized DFS (recursive backtracker), then braided by removing each interior east/south wall with probability `0.35`; 4-neighbor edges with randomized lengths `L_e = 1.0 + 0.15·rand`; `src = (1,1)`, `sink = (45,29)`; initial `D_e = 1.0`.
- **Flow**: Poiseuille `Q_e = (D_e / L_e)(p_u − p_v)`; Kirchhoff pressure solved by 30 SOR sweeps (`ω = 1.5`), source pressure `1`, sink `0`.
- **Adaptation**: `q_ref = max(mean|Q_e|, 1e-9)`; `D_e ← clamp(D_e + 0.08·scale·(min((|Q_e|/q_ref)^γ, 50) − μ·D_e), 1e-4, 200)`; `γ = flow_gamma` (default 1.8, clamped `[1,3]`), `μ = mortality` (default 0.35, clamped `[0.01,2]`).
- **Behavior**: `γ > 1` amplifies flux heterogeneity so redundant tubes decay to the floor and the active network (`D ≥ 0.15·max D`) collapses onto a short source–sink route.

### 3.3 Streaming — Shuttle Streaming

- **Graph**: `16×12` 4-neighbor grid (`192` nodes, `356` undirected edges); initial radii `r = 0.8`; phases `φ_i = 0.12·x + 0.1·(rand−0.5)`; frequencies `ω_i = (2π/60)·(1 + 0.05·(rand−0.5))` (≈60-step period, ±2.5% spread); node `0` is the pressure reference `p_0 = 0`.
- **Pressure sources**: actomyosin contraction drives `src_i = −0.6·ω_i·cos(φ_i)·(0.4 + 0.6·x_i)` with left-to-right amplitude ramp.
- **Flow**: Poiseuille conductance `c_e = r_e^4`; 20 SOR sweeps (`ω = 1.4`); `Q_e = c_e(p_u − p_v)`.
- **Radius adaptation**: wall-shear proxy `τ = |Q_e| / (r_e^3 + 0.05)`; `r_e ← clamp(r_e + 0.02·scale·(τ − 0.4·r_e), 0.15, 2.2)`.
- **Kuramoto coupling**: `φ_u ← (φ_u + scale·(ω_u + 0.8·Σ_v sin(φ_v − φ_u)/deg_u)) mod 2π`; order parameter `r = |Σ_i e^{iφ_i}| / SN`.

### 3.4 Memory — Habituation & Anticipation

- **Setup**: reuses `step_pts` with `memory = true`; food disc (radius 8) at `(0.85W, 0.5H)`; static 9-column `repel = 1` strip at `gx ∈ [W/2−4, W/2+4]`; agents spawn on a radius-8 ring at `(0.34W, 0.5H)`.
- **Schedule**: `period = max(round(stimulus_period), 5)`, `cycle = steps / period`, `pos = steps % period`; strip "on" while `(cycle mod 8) < 6` (6 on / 2 off); dry-shock pulse during `cycle < 3 && pos < 4`; withheld window during `cycle == 3 && pos ≥ period − 4`.
- **Defensive response**: during either window, agent speed drops to `0.4·scale` and no trail is deposited.
- **Habituation**: per-agent `h_i ∈ [0,1]` grows by `0.006·scale·(1−h_i)` while inside `|gx − W/2| ≤ 14` and strip is on, decays by `0.002·scale·h_i` while strip is off (spontaneous recovery); effective repel weight is `1 − 0.9·h_i`.
- **Telemetry**: `Habituation = mean(h_i)`; `Anticipation = 1.0` in the withheld window, `0.0` for `cycle < 3`, else `×0.9` per step.

## 4. Presets, Controls & Interaction

| Preset ID | Name | Mode | Layout / purpose |
|---|---|---|---|
| `foraging_network` | Foraging Network | `foraging` | Three food blobs; reticular network formation |
| `chemotaxis` | Chemotaxis & Aversion | `foraging` | Vertical repellent strip splitting the domain |
| `maze` | Maze Shortest Path | `maze` | Braided DFS maze; conductance pruning |
| `shuttle` | Shuttle Streaming | `streaming` | Peristaltic pressure-source flow + reversals |
| `habituation` | Habituation & Memory | `memory` | Bitter barrier, dry-shock pulse, recovery |

- **Controls** (`ParamSpec`): `behavior_mode`; `agents` 500–8000 (500, 3500); `sensor_angle_deg` 5–90° (22.5); `sensor_offset` 2–30 cells (9); `turn_angle_deg` 5–90° (45); `decay` 0.005–0.15 (0.04); `diffusion` 0–1 (0.35); `flow_gamma` 1–2.5 (1.8); `mortality` 0.05–1 (0.35); `stimulus_period` 10–120 steps (30); `time_scale` 0.1–4 (1.0); `seed` 1–9999 (1337).
- **Pointer** (foraging/memory only): left-click/drag stamps food, right-click/drag stamps repellent (disc radius 8, amount 1.0, clamped `[0,2]`).

## 5. Metrics & Telemetry

| Metric | Definition | Active in |
|---|---|---|
| `Mode` | Active `behavior_mode` label | all |
| `Trail Mass` | Mean `trail` / mean `D_e` / mean `r_e` | foraging/memory, maze, streaming |
| `Food Reached` | Fraction of `food > 0.5` cells with `trail > 0.2` | foraging, memory |
| `Active Veins` | Cells `trail > 0.15` / edges `D > 0.1·max D ∧ D > 1e-3` | foraging/memory, maze |
| `Path Length` | BFS hops over active edges (`D ≥ 0.15·max D`), fallback `shortest` | maze |
| `Mean Flow` | `q_ref` (maze) / mean `|Q_e|` (streaming) | maze, streaming |
| `Flow Reversal` | `Σ_h Q_e / Σ_h |Q_e| ∈ [-1, 1]` over horizontal edges | streaming |
| `Sync Order` | `|Σ_i e^{iφ_i}| / SN ∈ [0, 1]` | streaming |
| `Habituation` | Mean per-agent `h_i` | memory |
| `Anticipation` | Withheld-window flag with `0.9`/step decay | memory |
| `Steps` | Total simulation steps | all |

- **Primary metric**: `Active Veins` (maze), `Mean Flow` (streaming), `Habituation` (memory), `Trail Mass` (foraging).

## 6. Fidelity & Limitations

- **Verdict**: `maze` is the most mathematically faithful mode; `foraging` is a fair Jones (2010) PTS implementation with Aether-specific chemotaxis added; `streaming` and `memory` are illustrative phenomenology rather than predictive biophysical models.
- **Foraging**: no cytoplasm volume, tube cross-section, anastomosis/fusion, or mechanical coupling; `food` and `repel` are static stamped fields with no consumption, decay, or gradient diffusion; chemotaxis enters as a scalar bias on trail rather than a chemical gradient.
- **Maze**: flux is normalized every step by `q_ref`, so `μ` is a relative decay rate rather than a physical time constant; pressure uses 30 fixed SOR sweeps with no residual check; randomized edge lengths `1.0–1.15` are the sole symmetry breaker, making path choice seed-dependent; single source–sink pair starts from uniform `D = 1` and does not reproduce the multi-terminal Tokyo rail network of Tero et al. (2010); `Path Length` is BFS hops while conductance competition is length-weighted.
- **Streaming**: oscillator period hard-coded to 60 steps with no physical seconds, no traveling contraction wave, no viscoelastic wall lag, and no hydrodynamic viscosity; `cos(φ_i)` sources vs `sin(φ_v − φ_i)` Kuramoto coupling create an internal tension — strong locking aligns sources globally but erases the initial `0.12·x` phase gradient; `Σ src_i ≠ 0` means the pinned node `p_0` absorbs net flux (a gauge, not a reservoir); the `(0.4 + 0.6x)` ramp is heuristic.
- **Memory**: `h_i` is a per-agent scalar, not network-distributed memory (Boussard et al. 2019); exposure is positional (`|gx − W/2| ≤ 14`, wider than the 9-column strip) rather than sensory; the `repel` field is never toggled — `strip_on` only gates `h_i` dynamics; `anticipation` is a fixed timing flag (`1.0` in the withheld window, geometric decay otherwise), not a learned phase predictor, and does not map to pre-stimulus turning behavior.
- **Shared idealizations**: four isolated modes with no state handoff; no nutrient depletion or metabolic cost; no physical unit mapping (cell ↔ mm, step ↔ s); explicit Euler with fixed SOR sweeps and clamps (`gain ≤ 50`, `D ∈ [1e-4, 200]`, `r ∈ [0.15, 2.2]`, trail cap 40) mask overshoot at large `time_scale`; single LCG noise source.

## 7. Suggested Experiments

1. **Foraging network formation** (`foraging_network`): sweep `agents` 500→8000, `sensor_angle_deg`, `turn_angle_deg`. Expect `Trail Mass` to rise and plateau, `Active Veins` to settle into a reticular network linking the three food blobs, and `Food Reached → ~1`; compare with high-`SA` / low-`RA` wave regime.
2. **Chemotaxis vs aversion** (`chemotaxis` vs `foraging_network`): verify slower `Food Reached` growth and a trail gap across the central repellent strip; right-click additional repellent mid-field and watch local `Trail Mass` fall and veins divert.
3. **Maze pruning** (`maze`): sweep `flow_gamma` (1.0 / 1.8 / 2.5) and `mortality`. Expect `Active Veins` to fall sharply and `Trail Mass` to drop as `γ > 1` concentrates conductance; `Path Length` should approach the precomputed `shortest` hop count; at `γ = 1` the network stays diffuse.
4. **Shuttle streaming & synchronization** (`shuttle`): sweep `time_scale` and `seed`. Track `Mean Flow` oscillation near the 60-step period and `Flow Reversal` sign changes; expect `Sync Order` to climb toward 1 as phases lock and `Trail Mass` (mean radius) to settle near `τ ≈ 0.4·r`.
5. **Habituation & anticipation** (`habituation`): run at fixed `stimulus_period` (e.g. 30). Expect `Habituation` to grow over active cycles, decay during the 2 off-cycles, and `Anticipation` to read `1.0` only in the withheld window at the end of cycle 3 before decaying `×0.9`/step; check whether `Food Reached` improves as `Habituation` rises.
6. **Seed & robustness sweep**: vary `seed` to change DFS maze topology and `shortest`; confirm qualitative trends (pruning with `γ`, synchronization in streaming, positive finite metrics) hold; keep `dt` and `time_scale` fixed for cross-run metric comparisons.

---

**References**: Jones (2010, *Artif. Life*); Nakagaki, Yamada & Tóth (2000, *Nature*); Tero, Kobayashi & Nakagaki (2007, *J. Theor. Biol.*); Tero et al. (2010, *Science*); Alim et al. (2017, *PNAS*); Boisseau, Vogel & Dussutour (2016, *Proc. R. Soc. B*); Boussard et al. (2019, *Phil. Trans. R. Soc. B*); Saigusa et al. (2008, *Phys. Rev. Lett.*); Reid et al. (2012, *PNAS*).
**Companion docs**: `docs/slime-mold.md` (full reference) · `docs/slime-mold-model-review.md` (critical review).
