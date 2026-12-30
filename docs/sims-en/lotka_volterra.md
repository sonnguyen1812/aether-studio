# Lotka–Volterra Predator–Prey (`lotka_volterra`)

## 1. What You See on Screen
A phase portrait plots predator population against prey population over a `[0, 30] × [0, 30]` coordinate frame (prey horizontal, predators vertical). A glowing copper gradient trail (up to 1,500 samples) records the recent trajectory, with the current state marked by a bright yellow-orange dot. An inset in the upper-right corner displays the live time series of both populations on a shared vertical scale: orange for prey, cyan for predators.

## 2. Physical & Mathematical Mechanism
The simulation integrates the coupled Lotka–Volterra ODEs shown in the metadata:

```
dx/dt = αx − βxy,   dy/dt = δxy − γy
```

where `x` is prey density and `y` is predator density. Without preset modifications, the system has a neutral center at `(x*, y*) = (γ/δ, α/β)` surrounded by closed periodic orbits (first integral `H(x, y) = δx − γ ln x + βy − α ln y`). Two presets modify the prey derivative inside `deriv`:

- **damped**: adds a prey self-damping term `−0.08x`.
- **outbreak**: adds a saturating Allee-like term `−0.03x²/(x + 1)`.
- **harvest**: subtracts a constant harvesting rate `−0.55`.

Time stepping uses classical 4th-order Runge–Kutta (RK4). Each frame advances `total = dt · time_scale · 2.0` in 8 substeps of `h = min(total / 8, 0.02)`. Both populations are clamped to `[0.01, 200.0]` after each substep; negative states are floored at `0` inside `deriv`. Clicking the canvas sets `(prey, predators)` directly from the normalized pointer position (`nx·30`, `ny·30`) and clears the trail and history buffers.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `alpha` | Prey Growth α | 0.1–3.0 (0.05) | 1.0 | Exponential prey growth rate |
| `beta` | Predation β | 0.05–2.0 (0.05) | 0.4 | Prey loss per predator encounter |
| `gamma` | Predator Death γ | 0.05–2.0 (0.05) | 0.5 | Natural predator mortality rate |
| `delta` | Predator Growth δ | 0.02–1.5 (0.02) | 0.2 | Predator reproduction per prey consumed |
| `prey0` | Initial Prey | 0.5–30.0 (0.5) | 10.0 | Starting prey; changing resets simulation |
| `pred0` | Initial Predators | 0.5–30.0 (0.5) | 5.0 | Starting predators; changing resets simulation |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Multiplier on integration speed per frame |
| `seed` | Seed | 1.0–9999.0 (1.0) | 1337.0 | Stored seed (integration is deterministic) |

**Presets:**
- `classic` — Classic Cycles: α=1.0, β=0.4, γ=0.5, δ=0.2, prey0=10, pred0=5; closed neutral orbits.
- `stable` — Stable Equilibrium: same parameters, starts at `(γ/δ, α/β) = (2.5, 2.5)` nudged by ×1.002 / ×0.998 on reset to trace a tiny orbit around the fixed point.
- `damped` — Damped Spiral: prey0=12, pred0=6 with extra prey damping `−0.08x`, spiraling toward equilibrium.
- `outbreak` — Prey Outbreak: α=1.2, prey0=24, pred0=1, plus `−0.03x²/(x+1)` term; large boom-and-crash cycle.
- `harvest` — Harvesting: prey0=14, pred0=4 with constant prey harvesting `−0.55`; shifts equilibrium and can drive prey near extinction.

## 4. Metrics & How to Read Them
- **Prey** (primary) and **Predators**: instantaneous values of `x` and `y`.
- **Mean Prey (window)** / **Mean Predators (window)**: running averages over the most recent time-series buffer (up to 240 samples, oldest 80 dropped when full).
- **Steps**: number of simulation frames stepped since the last reset or click.

In the inset, prey peaks consistently precede predator peaks by roughly a quarter cycle, illustrating the delayed feedback between prey abundance and predator growth.

## 5. Guided Experiments
1. **Neutral vs. damped cycles.** Start from `classic`, note the loop in the phase portrait, then switch to `damped`. Observe the spiral inward toward `(2.5, 2.5)` while windowed means converge to `γ/δ = 2.5` and `α/β = 2.5`. *Question:* Why does adding only `−0.08x` break energy conservation and stabilize the focus?
2. **Outbreak & Allee threshold.** Select `outbreak` (prey0=24, pred0=1). Watch prey surge before predators catch up, then test lowering `prey0` toward 5. *Question:* At what initial prey density does the `−0.03x²/(x+1)` term suppress the outbreak?
3. **Harvesting collapse.** Select `harvest` and step through a full cycle. Then increase `gamma` or `beta` slightly. *Question:* Can constant harvesting (`−0.55`) push the trajectory through the saddle near the origin so prey crashes to the `0.01` floor?

## 6. Model Limitations
Populations are continuous deterministic densities (no demographic noise or integer discreteness), despite the `seed` control being exposed. The base model has no carrying capacity (unbounded logistic saturation), and only the preset-specific `damped`, `outbreak`, and `harvest` modes introduce extra terms—those terms remain active only for that selected preset. The `[0.01, 200.0]` clamp prevents negative populations but can artificially bounce trajectories off the lower boundary during extinction events.
