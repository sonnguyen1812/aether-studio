# Quiz: *Physarum polycephalum* Slime Mold and Aether's `slime_mold` Model

A 20-question quiz (14 multiple choice A–D and 6 short essay) on *Physarum polycephalum* biology and Aether's four-mode model in `crates/aether-core/src/sims/slime_mold.rs`, grounded in [slime-mold-vi.md](slime-mold-vi.md). Answers and explanations are at the end.

---

## Part I. Biology of *Physarum polycephalum*

**Q1.** What structural feature characterizes the vegetative stage of *Physarum polycephalum*?
A. Aggregates of septate uninucleate cells · B. A coenocytic/syncytial plasmodium with many nuclei and no internal cell walls · C. Multicellular fungal hyphae with chitin walls · D. A symbiotic bacterial colony

**Q2.** What drives "shuttle streaming" inside plasmodial tubes, and what are its typical speed and reversal period?
A. Passive water diffusion, ~1 s cycle · B. Peristaltic waves of the actin–myosin cortex creating pressure gradients, peak speed ~1 mm/s and reversal cycle ~90 s · C. Thermal convection, ~10 min cycle · D. Na⁺/K⁺ ion pumps, ~24 h cycle

**Q3.** How does the plasmodium respond to blue light or harmful NaCl concentrations?
A. Positive chemotaxis and phototaxis · B. Negative chemotaxis / blue-light photoavoidance · C. Immediate sporulation · D. Permanent arrest of movement

**Q4.** What did Nakagaki, Yamada & Tóth's 2000 (*Nature*) maze experiment demonstrate?
A. Plasmodium has a central nervous system · B. It spreads throughout the maze, then prunes dead-end branches and retains the shortest path between two food sources · C. It always takes the longest route · D. It only survives in light

**Q5.** How does habituation in *Physarum* (Boisseau et al. 2016) manifest, and what happens when the stimulus stops?
A. Avoidance grows forever; no recovery · B. After repeated exposure to a harmless stimulus, the plasmodium crosses faster; when stimulation stops, the original avoidance response returns (spontaneous recovery) · C. The plasmodium dies on first exposure · D. It learns by forming neural synapses

**Q6.** What predictive ability did Saigusa et al. (2008) and Reid et al. (2012) find in *Physarum*?
A. Predicting maze layout sight unseen · B. Moving toward the food source ahead of feeding time when food is delivered periodically · C. Predicting ambient temperature · D. Counting spores

## Part II. Jones 2010 Model (mode `foraging`)

**Q7.** In Jones's 2010 multi-agent model, where does each agent sample the trail field $\Phi$?
A. Left, right, behind · B. Ahead ($\theta$), left ($\theta-\alpha$), and right ($\theta+\alpha$) at distance `sensor_offset` cells · C. Above, below, center · D. Only one forward sensor

**Q8.** In Aether's `step_pts`, how is the sensed value of a cell computed?
A. `trail + food - repel` · B. `trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)` · C. `trail*food/repel` · D. `food - 0.5*trail`

**Q9.** What steering rule applies when both the left and right sensors exceed the forward sensor?
A. Keep heading · B. Turn randomly by $\pm\Delta\theta$ (50/50 probability) · C. Reverse 180° · D. Pause for one step

**Q10.** How is the `trail` field on the 160 × 120 toroidal grid blurred and decayed each step?
A. 5-point blur `(4c + l + r + u + d)/8` blended by `diffusion`, then multiplied by `clamp(1 - decay*scale, 0, 1)` · B. 9×9 Gaussian blur then multiplied by `decay` · C. It never decays · D. The whole field is cleared every step

## Part III. Tero–Nakagaki Maze Solver (mode `maze`)

**Q11.** What is the conductance update equation of the Tero–Nakagaki (2007) model, and what happens when $\gamma > 1$?
A. $dD/dt = \mu D - |Q|^\gamma$; all branches stay equal · B. $dD/dt = |Q|^\gamma - \mu D$; nonlinear positive feedback lets one tube dominate while weak ones shrink to zero (bifurcation) · C. $D = \text{const}$; no selection · D. $dD/dt = Q^2$; all tubes grow without bound

**Q12.** How is the 48 × 32 maze in `step_maze` generated, and where are source and sink?
A. Perfect loop-free maze; source (0,0), sink (47,31) · B. DFS backtracker followed by ~35% braiding (`rand < 0.35`) to create loops; source `src = (1,1)`, sink `sink = (45,29)` · C. 50% random grid; source at center · D. A fixed hand-written maze

**Q13.** How is pressure solved in `step_maze`, and how is edge flow `Q` computed?
A. Exact Gaussian elimination; $Q = d \cdot \Delta p$ · B. 30 SOR sweeps (`omega = 1.5`), Dirichlet `p[src] → 1`, `p[sink] = 0`; $Q_e = (d_e/len_e)(p_u - p_v)$ · C. One sweep; $Q = p_u + p_v$ · D. Monte Carlo simulation

## Part IV. Shuttle Streaming (mode `streaming`)

**Q14.** In `step_stream`, how are hydraulic edge conductance and the oscillating pressure source computed?
A. $c_e = r_e^2$; constant source · B. $c_e = r_e^4$ (Poiseuille); `src_i = -0.6 * omega_i * cos(phi_i) * (0.4 + 0.6*x)` · C. $c_e = r_e$; source linear in time · D. $c_e = 1/r_e^4$; zero source

**Q15.** (Short essay) Describe the Kuramoto model in `step_stream`: phase update, coupling constant $K$, `sync_order`, and `flow_reversal`.

**Q16.** (Short essay) State the shear-stress radius adaptation rule for `r_e` in `step_stream` ($\tau$ formula, update equation, clamp range).

## Part V. Memory, Habituation and Anticipation (mode `memory`)

**Q17.** In `step_pts(scale, true)` for mode `memory`, how are `pulse`, `withheld_window`, and `strip_on` defined?
A. `pulse`: `cycle < 3 && pos < 4`; `withheld_window`: `cycle == 3 && pos >= period - 4`; `strip_on`: `(steps/period) % 8 < 6` · B. Always on · C. `pulse` only in cycle 0; no withheld window · D. `strip_on` is always false

**Q18.** How does per-agent habituation `hab` change in mode `memory`, and how does it affect `repel`?
A. Never changes; `repel` unchanged · B. Inside `|gx - W/2| ≤ 14` with `strip_on`: `hab += 0.006*scale*(1 - hab)`; when `!strip_on`: `hab -= 0.002*scale*hab` (spontaneous recovery); effective repel weight `1 - 0.9*hab` · C. `hab` grows linearly unbounded · D. `hab` depends only on `seed`

**Q19.** (Short essay) Explain the defensive response `defensive = pulse || withheld_window` in `step_pts`: speed, trail deposition, and how `anticipation` is computed.

**Q20.** (Short essay) List the four `behavior_mode` modes with their corresponding `primary_metric`.

---

## Answer Key and Explanations

**Q1 – B.** The plasmodium is a coenocytic/syncytial mass of protoplasm with thousands to millions of nuclei sharing one membrane, forming an anastomosing tubular network with fan-shaped growth fronts.
**Q2 – B.** Peristaltic actomyosin waves in tube walls drive pressure differences; peak speed is ~1 mm/s (roughly 0.5–1.5 mm/s) with reversal period around ~90 s (1–3 min depending on sample).
**Q3 – B.** *Physarum* shows negative chemotaxis to salts/toxins and blue-light photoavoidance; Aether represents this via the `repel` field.
**Q4 – B.** Nakagaki et al. (2000) showed the plasmodium prunes redundant branches and keeps the shortest path between two food sources — non-neural computation in a biological network.
**Q5 – B.** Boisseau, Vogel & Dussutour (2016) demonstrated habituation; Boussard et al. (2019) linked it to network/flow remodeling; spontaneous recovery and loss of memory after fragmentation show memory is distributed in the network.
**Q6 – B.** Saigusa et al. (2008, *Phys. Rev. Lett.*) and Reid et al. (2012) showed anticipatory movement toward periodically delivered food; Aether models this with `stimulus_period` and `anticipation`.
**Q7 – B.** Three sensors at `sensor_offset` along $\theta$, $\theta-\alpha$ (`sensor_angle_deg`), $\theta+\alpha$; defaults $\alpha = 22.5°$, $s = 9$ cells, $\Delta\theta = 45°$.
**Q8 – B.** `sense = trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)`; deposition is `(1 + 0.5*food)*scale` (clamped at `40.0`), and `hab` is only used in mode `memory`.
**Q9 – B.** When `f < l && f < r`, the agent turns randomly by `-ta` or `+ta` (50/50 via `rands[i] < 0.5`) to escape dead ends; otherwise it turns toward the larger sensor.
**Q10 – A.** `blur = (4c + l + r + u + d)/8` on the toroidal grid; `trail_next = (trail*(1 - diff) + blur*diff) * clamp(1 - decay*scale, 0, 1)` with `diff = clamp(diffusion, 0, 1)`.
**Q11 – B.** Tero, Kobayashi & Nakagaki (2007): $Q_{ij} = (D_{ij}/L_{ij})\Delta p_{ij}$ (Poiseuille), Kirchhoff $\sum Q_{ij}=0$ at nodes, $dD/dt = |Q|^\gamma - \mu D$; $\gamma > 1$ gives bifurcation toward selected tubes (`flow_gamma`, `mortality`).
**Q12 – B.** `build_maze` runs a randomized DFS backtracker on a 23 × 15 logical grid, then braids ~35% of interior walls (`rand < 0.35`); `src = MW + 1 = (1,1)` and `sink = (MH-3)*MW + (MW-3) = (45,29)`; edge lengths `len_e = 1.0 + 0.15*rand`.
**Q13 – B.** 30 SOR sweeps with `omega = 1.5`, `b = 1.0` at `src` and `0` elsewhere (walls and `sink` skipped); `Q_e = (d_e/len_e)*(p_u - p_v)`; update `d_e += 0.08*scale*(min(|Q_e|/q_ref)^γ, 50) - μ*d_e`, clamped `[1e-4, 200]`.
**Q14 – B.** `c_e = r_e^4` (Poiseuille); 16 × 12 grid (192 nodes, 356 edges), initial `r_e = 0.8`, `omega_i ≈ 2π/60`, `src_i = -0.6 * omega_i * cos(phi_i) * (0.4 + 0.6*x)`; 20 SOR sweeps with relaxation `1.4`, anchor `p[0] = 0`.
**Q15 (essay).** `dphi_u = omega_u + 0.8 * Σ sin(phi_v - phi_u) / deg(u)` with coupling $K = 0.8$ (degree-normalized), update `new_phi = (phi + scale*dphi) mod 2π`; `sync_order = |Σ e^{iφ_i}| / SN ∈ [0,1]`; `flow_reversal = clamp(h_net/h_abs, -1, 1)` over horizontal edges (`v == u+1` and `u % 16 + 1 < 16`), `0.0` if `h_abs ≤ 1e-12`.
**Q16 (essay).** Shear stress $\tau = |Q_e| / (r^3 + 0.05)$; radius update `r_e ← clamp(r + 0.02*scale*(τ - 0.4*r), 0.15, 2.2)` — high-flow tubes dilate, low-flow tubes shrink.
**Q17 – A.** `period = max(round(stimulus_period), 5)`, `cycle = steps/period`, `pos = steps % period`; `pulse = memory && cycle < 3 && pos < 4`; `withheld_window = memory && cycle == 3 && pos >= period - 4`; `strip_on = (steps/period) % 8 < 6`.
**Q18 – B.** Contact zone `in_strip = |gx - W/2| ≤ 14`; when `strip_on`, habituation grows saturating `hab += 0.006*scale*(1 - hab)`; when `!strip_on` (2 rest cycles), spontaneous recovery `hab -= 0.002*scale*hab`, clamped `[0, 1]`; `repel_eff = 1 - 0.9*hab`; `habituation` is the mean of `hab`.
**Q19 (essay).** While `defensive = pulse || withheld_window` is active, speed drops to `0.4` (from `1.0`) and agents deposit **no** trail; `anticipation = 1.0` in `withheld_window`, `0.0` when `cycle < 3`, otherwise decays `×0.9` per step.
**Q20 (essay).** Four modes: `foraging` → `Trail Mass`; `maze` → `Active Veins`; `streaming` → `Mean Flow`; `memory` → `Habituation`. Presets are `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`; secondary metrics include `Food Reached`, `Path Length`, `Flow Reversal`, `Sync Order`, `Anticipation`.
