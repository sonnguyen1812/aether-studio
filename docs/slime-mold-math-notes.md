# Slime Mold Math Notes — `slime_mold`

Technical companion to [slime-mold.md](slime-mold.md), exact to `crates/aether-core/src/sims/slime_mold.rs`.
Four decoupled modes share one `160 x 120` toroidal grid (`N_CELLS = 19,200`) and one time factor
`scale = clamp(60·dt, 0.25, 2.0) · time_scale`; `dt` enters only through `scale`.

---

## 1. Tero–Nakagaki Adaptive Flow Network (`maze`)

Graph: `MW=48, MH=32` (`MN=1536`), braided DFS maze on a `23 x 15` logical cell grid, 4-neighbor edges with
randomized length `L_e = 1.0 + 0.15·rand ∈ [1, 1.15)`, source `src = MW+1` (cell `(1,1)`), sink
`sink = (MH-3)·MW + (MW-3)`, initial conductance `D_e = 1`.

### Poiseuille flux and Kirchhoff law

Each edge carries flux proportional to the pressure drop across it, with conductance `D_e` and length `L_e`:

```text
c_e   = D_e / L_e
Q_e   = c_e · (p_u − p_v)                       (Poiseuille)
Σ_{e ∋ u} Q_e = b_u,   b_src = 1, b_u = 0 else  (Kirchhoff current law, p_sink ≡ 0)
```

Eliminating `Q_e` gives the weighted graph Laplacian `L c Lᵀ p = b`:

```text
(Σ_{e ∋ u} c_e) p_u − Σ_{v ~ u} c_e p_v = b_u
⇒ p_u = (b_u + Σ_{v ~ u} c_e p_v) / Σ_{e ∋ u} c_e   (Jacobi/Gauss–Seidel target)
```

### SOR iteration

`step_maze` runs 30 sweeps of Gauss–Seidel with over-relaxation `ω = 1.5` (stable for SPD Laplacian since
`0 < ω < 2`), skipping closed cells and the sink (`p_sink` stays 0). Sweep order is raster `u = 0..MN`:

```text
p_u ← p_u + ω · (target_u − p_u)
```

30 sweeps on a `48 x 32` grid is a deliberate cost compromise: it damps low-frequency pressure modes but does
not solve the Laplacian to machine precision, so `Q_e` is approximate early in a step. Because the Laplacian
is M-matrix diagonally dominant, each Gauss–Seidel sweep is contractive and the iteration stays bounded.

### Flux normalization and adaptation stability

After the solve, fluxes are computed and normalized by their mean magnitude:

```text
q_ref = max( (1/E) Σ_e |Q_e|, 1e-9 )
qn_e  = |Q_e| / q_ref
gain  = min( qn_e^γ, 50 )
D_e  ← clamp( D_e + 0.08·scale · (gain − μ·D_e), 1e-4, 200 )
```

The normalization makes the update scale-invariant: it removes dependence on absolute pressure units and the
magnitude of `b_src`, leaving only the relative flux distribution `qn_e`. Fixed points satisfy
`D_e* = qn_e^γ / μ` (modulo clamping), with linear relaxation rate `μ` per unit `scale`: for the default
`μ = 0.35` and `0.08·scale`, the explicit Euler contraction factor is `1 − 0.028·scale` (stable for all
`scale ∈ [0.25, 8]`). The `gain ≤ 50` cap and `D ∈ [1e-4, 200]` clamp bound the step even at large `scale`,
where `0.08·scale·50` could otherwise overshoot; those clamps are load-bearing stability guards, not biology.

### Why `γ > 1` breaks symmetry

Consider a redundant loop with equal conductances carrying equal-magnitude flux. Perturb one edge by `δD`.
The resulting perturbation in flux scales roughly as `δQ/Q ∝ (γ)·δD/D` after feedback, so the linearized
growth rate of an asymmetry mode is proportional to `(γ − 1)`:

- `γ = 1`: `gain = |Q|/q_ref` is linear in `|Q|`; the feedback gain equals the loss, heterogeneous and
  homogeneous networks are neutrally stable, and conductance stays spread across the mesh.
- `γ > 1`: `d(|Q|^γ)/d|Q| = γ|Q|^{γ-1}` is superlinear; edges with above-average flux receive more than
  proportional reinforcement, edges below average are drained by `−μD` toward the `1e-4` floor. The uniform
  state is unstable, loops collapse to a tree, and dead-end branches retract — the Tero et al. (2007)
  bifurcation. Randomized `L_e ∈ [1, 1.15)` seeds a deterministic, seeded asymmetry so that geometrically
  equal-length routes break ties instead of remaining in a symmetric saddle.

Telemetry: `active_veins` = edges with `D > 0.1·max(D)` and `D > 1e-3`; `path_length` = BFS hop count over
edges with `D ≥ 0.15·max(D)` (fallback `shortest`); `mean_flow = q_ref`; `trail_mass = mean(D)`.

---

## 2. Jones PTS Sensory Update (`foraging`)

Each agent `(x, y, θ)` samples a composite chemotactic field at three points offset `s = sensor_offset`
along angles `θ` and `θ ± SA`:

```text
S(x, y) = Φ(x, y) · (1 + 2·F_food(x, y)) − 3·Φ_repel(x, y) · (1 − 0.9·h_i)
F = S(x + s cos θ,       y + s sin θ)
L = S(x + s cos(θ − SA), y + s sin(θ − SA))
R = S(x + s cos(θ + SA), y + s sin(θ + SA))
```

Food amplifies the trail weight by up to `3x` (`1 + 2·food`); repellent subtracts a penalty attenuated by the
agent's habituation `h_i ∈ [0, 1]` (`1 − 0.9·h_i`, so at full habituation the penalty drops to 10% of `3`).
Chemotaxis bias therefore enters through the sense function, not through steering directly — agents still
follow pure trail-following logic on the biased scalar field.

### Steering and deposit

```text
if F > L and F > R:        θ unchanged
else if F < L and F < R:   θ ← θ ± RA   (coin flip, symmetry breaking)
else if L > R:             θ ← θ − RA
else if R > L:             θ ← θ + RA
x ← (x + v·cos θ) mod W,   y ← (y + v·sin θ) mod H,   v = scale·speed
```

Default `speed = 1.0`; `RA = turn_angle_deg`, `SA = sensor_angle_deg` (clamped ≥ 0.01 rad). Agents deposit
`(1 + 0.5·food)·scale` into `trail` at the arrival cell (capped at `40`). Trail evolves by one explicit Jacobi
step per frame:

```text
blur_i = (4·Φ_i + Φ_{i−1} + Φ_{i+1} + Φ_{j−1} + Φ_{j+1}) / 8
Φ_i' = ((1 − D)·Φ_i + D·blur_i) · keep,   keep = clamp(1 − δ·scale, 0, 1)
```

This is a 5-point discrete Laplacian `∂Φ/∂t = D∇²Φ − δΦ + deposit`; the `4c + 4 neighbors` weights are the
standard isotropic 9-point smoothing kernel with center weight 1/2. Defaults `SA = 22.5°`, `RA = 45°`,
`s = 9`, `δ = 0.04`, `D = 0.35` sit in Jones' (2010) network-forming regime.

---

## 3. Shuttle Streaming (`streaming`)

Graph: `SW=16, SH=12` (`SN=192`) 4-neighbor grid, 356 undirected edges. Initial radius `r_e = 0.8`;
phases `φ_i = 0.12·x_i + 0.1·(rand − 0.5)`; natural frequencies `ω_i = (2π/60)·(1 + 0.05·(rand − 0.5))`
(≈60-step period, ±2.5% spread).

### Peristaltic source and Kirchhoff solve

Each node is an actomyosin pressure source driven by its oscillator phase, ramped left-to-right:

```text
x_i   = (i mod SW) / (SW − 1)
q_i   = −V0 · ω_i · cos(φ_i) · (0.4 + 0.6·x_i),   V0 = 0.6
c_e   = r_e^4                                     (Poiseuille, radius^4)
```

Pressures solve `Σ_{e ∋ u} c_e (p_u − p_v) = q_u` with SOR: 20 iterations, `ω = 1.4`, raster sweep
`u = 1..SN`, `target = (q_u + Σ c_e p_v)/Σ c_e`, `p_u ← p_u + 1.4·(target − p_u)`, then node 0 is pinned as
the gauge reference `p_0 = 0`. Because `q_i` does not sum to zero, the pinned node 0 absorbs the net source;
this is a pressure gauge, not a physical reservoir. Flux per edge is `Q_e = c_e (p_u − p_v)`.

### Shear-stress radius adaptation

```text
τ_e   = |Q_e| / (r_e^3 + 0.05)
r_e  ← clamp( r_e + 0.02·scale · (τ_e − 0.4·r_e), 0.15, 2.2 )
```

`τ ∝ |Q|/r^3` is the Poiseuille wall-shear scaling; the `+0.05` floor prevents division by zero as `r → 0.15`.
The homeostatic set point is `τ = 0.4·r`, so sustained high shear dilates and low shear constricts. Since
`c = r^4` and `τ ∝ |Q|/r^3`, dilation raises conductance and lowers shear simultaneously — a negative feedback
loop that stabilizes `r` near `(0.4)^(-1)·...` equilibrium without explicit regularization.

### Phase coupling and observables

Phases follow **plain Kuramoto** (no Sakaguchi phase lag; `K = 0.8`, normalized by degree, not `1/N`):

```text
deg_u = max(degree(u), 1)
dφ_u/dt = ω_u + 0.8 · (1/deg_u) · Σ_{v ~ u} sin(φ_v − φ_u)
φ_u ← (φ_u + scale · dφ_u/dt) mod 2π
```

The mean-field order parameter `r = |Σ_i e^{iφ_i}| / SN ∈ [0, 1]` measures coherence. `flow_reversal` is the
signed horizontal-flux ratio `Σ_h Q_e / Σ_h |Q_e|` over edges `(u, u+1)` with `u mod SW + 1 < SW`, clamped
to `[-1, 1]` (0 if `Σ_h |Q_e| ≤ 1e-12`). `mean_flow = mean |Q_e|`, `trail_mass = mean r_e`.

---

## 4. Memory & Habituation (`memory`)

Reuses `step_pts` with `memory = true`. Layout: food disc radius 8 at `(0.85W, 0.5H)`, static repellent strip
`repel = 1` at `gx ∈ [W/2 − 4, W/2 + 4]` (columns `76..=84`), agents spawned on a radius-8 golden-angle ring
at `(0.34W, 0.5H)`.

### Protocol schedule

Let `period = max(round(stimulus_period), 5)`, `cycle = steps / period`, `pos = steps % period`:

```text
strip_on         = (cycle mod 8) < 6            (6 cycles on, 2 off)
pulse            = cycle < 3 and pos < 4        (dry-shock onset, first 4 steps of cycles 0..2)
withheld_window  = cycle == 3 and pos ≥ period − 4
defensive        = pulse or withheld_window      (speed 0.4, no trail deposit)
```

Important precision: the `repel` field itself is **never** toggled — the bitter strip stays physically present
for the whole run. `strip_on` gates only the habituation dynamics; `pulse`/`withheld_window` act as behavioral
stress windows (slowed motion, suppressed deposit) rather than modifying the field.

### Habituation variable

Per-agent scalar `h_i ∈ [0, 1]`:

```text
in_strip = |gx − W/2| ≤ 14                     (gx ∈ [66, 94], wider than the 9-column strip)
if in_strip and strip_on:   h_i ← clamp(h_i + 0.006·scale·(1 − h_i), 0, 1)
else if not strip_on:       h_i ← clamp(h_i − 0.002·scale·h_i, 0, 1)
```

This is exponential approach to 1 (habituation) with rate `0.006·scale` during exposure, and exponential decay
to 0 (spontaneous recovery) with rate `0.002·scale` during off cycles anywhere in the domain. Exposure is
purely positional (`|x − W/2| ≤ 14`, no check that the agent actually senses high `repel`), and `h_i` feeds
back only through the `(1 − 0.9·h_i)` factor in the sense function. `habituation = mean_i h_i`.

`anticipation` is a windowed indicator with geometric decay: `1.0` during `withheld_window`, `0.0` during
`cycle < 3`, otherwise `anticipation ← 0.9·anticipation` each step (per step, not per `scale`). Note that
`repel_eff = 1 − 0.9·h` is computed but unused at the call site (`let _ = repel_eff`) — dead code.

---

## 5. Honest Critique and Limitations

- **Phase coherence vs. flow trade-off.** The peristaltic source is `∝ cos(φ_i)` while coupling is
  `∝ sin(φ_v − φ_i)`. Strong Kuramoto locking (`K = 0.8`, `r → 1`) drives all `φ_i` to the same phase, which
  makes every source switch sign together (good global reversals) but erases the initial spatial phase gradient
  `0.12·x` that produces a propagating contraction wave. Conversely, a weak coupling or large gradient yields
  local peristalsis with weak global `flow_reversal`. The model has no separate control of wave speed vs.
  synchronization, so coherent global reversals and traveling peristaltic waves trade off directly.
- **Spatial source ramp is heuristic.** `(0.4 + 0.6·x)` breaks left-right symmetry artificially; without it
  the network has no preferred direction. It is a stand-in for an organism-level contraction gradient, not
  derived from actomyosin mechanics.
- **Equal-length path symmetry breaking.** In `maze`, all grid edges would otherwise have identical length
  `L = 1`. The randomized `L_e ∈ [1, 1.15)` is the only thing that breaks exact ties on equal-hop routes;
  it makes the selected path seed-dependent, which is realistic (real plasmodia are noisy) but means
  `shortest` is hop count while conductance competition is length-weighted.
- **Phenomenological PTS.** Foraging agents are point particles on a shared diffusing scalar field; there is
  no cytoplasm mass, vein cross-section, or fusion, and no coupling between trail and graph modes. The
  `blur` kernel is a fixed 9-point stencil with no `scale`-dependent diffusion stability analysis.
- **Phenomenological memory.** Habituation is a single per-agent exponential with hard-coded gains
  (`0.006`, `0.002`), positional exposure rather than sensory exposure, and a fixed 6-on/2-off schedule; the
  bitter field never turns off. `anticipation` is an event flag with decay, not a learned predictor, and the
  metric reads `1.0` only during the withheld window regardless of any anticipatory behavior. Disruption /
  novel-context effects are not modelled.
- **No adaptive time step.** Explicit Euler updates on `D_e` and `φ_i` use a fixed `scale`; large `time_scale`
  can push `0.08·scale·gain` or `scale·ω` past accuracy limits, hidden by `gain ≤ 50`, `D ∈ [1e-4, 200]`,
  and phase wrapping. SOR is fixed at 30 / 20 sweeps with `ω = 1.5 / 1.4`, so convergence is not monitored.
- **No nutrient depletion or metabolic cost.** `food` and `repel` are static stamped fields clamped to `[0, 2]`;
  no consumption, saturation, or energy budget links foraging to growth or network maintenance.
- **Biological timescales not matched.** Oscillator period is hard-coded to 60 steps (`2π/60`), unrelated to
  the real ~90 s shuttle period; `time_scale` rescales all processes uniformly.

### Suggested improvements

1. Couple the streaming source to a local phase gradient (`q_i ∝ −ω_i cos(φ_i − α_i)` or include a Sakaguchi
   phase lag `sin(φ_v − φ_i − α)`) so wave propagation and synchronization are independent controls.
2. Replace the positional habituation band with a sensory-driven update (gate on sensed `repel`), expose
   gain/decay/schedule parameters, and let the strip actually switch off during off cycles to test recovery.
3. Add length regularization or noise annealing in `maze` so `γ` can be swept without relying solely on random
   edge lengths to break ties; add a convergence residual for SOR.
4. Introduce nutrient consumption (`food` decreases under agents/trail) and a metabolic maintenance term to
   close the energy loop.
5. Use semi-implicit or sub-stepped updates for `D_e` and `φ_i` to allow larger `time_scale` without clamping
   artifacts.
