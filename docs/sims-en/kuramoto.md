# Kuramoto Synchronization (`kuramoto`)

**Category:** Emergence · **Model:** `dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j − θ_i)` · **Default colormap:** `copper`

## 1. What You See on Screen

- **Oscillator ring:** `N` fixed dots evenly spaced on the outer reference circle (`base_i = 2πi/N − π/2`). Each dot's **color** encodes its phase `θ_i ∈ [−π, π)` via a cyclic hue map; the dot positions themselves stay fixed around the ring.
- **Phase pointers** (`Show Phase Pointers`): a line from each ring dot to the inner point `0.72R · (cos θ_i, sin θ_i)`. Parallel pointers indicate phase coherence; scattered pointers indicate disorder.
- **Phase ribbon** (`Show Phase Ribbon`): a translucent polyline connecting consecutive oscillators `i → (i+1) mod N` at radial offset `R · (0.55 + 0.4 · (θ_i + π)/(2π))`, revealing spatial phase gradients around the ring.
- **Order parameter vector:** a golden arrow from the center to `rR · (cos ψ, sin ψ)`. Its length is `r` (relative to outer radius `R`) and its direction is the mean phase `ψ`.
- **Frequency histogram:** 24-bin blue bar chart in the bottom-right corner showing the natural-frequency distribution `ω_i` over `[−1.2γ, +1.2γ]` (`γ = freq_spread`).
- **Pointer input:** pressing or dragging on the canvas advances phases of oscillators whose ring slot is angularly close to the pointer direction, scaled by angular/radial proximity (`0.8` on press, `0.25` on drag).

## 2. Physical and Mathematical Mechanism

The model is a network of `N` Kuramoto phase oscillators placed on the circle `S¹`:

```
dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j − θ_i)
```

- `θ_i ∈ [−π, π)` is oscillator `i`'s phase, wrapped after every update.
- `ω_i ∈ [−γ, γ]` is its natural frequency, drawn uniformly via deterministic splitmix64 from `seed + 1` (zero mean, half-width `γ = freq_spread`).
- `K` is the coupling strength (`0` gives independent rotators; large `K` pulls phases together).

**Numerical update:** Each step uses parallel (synchronous) explicit Euler integration with the simulation's own timestep `h = dt`:

`Δθ_i = h · [ ω_i + (K / deg_i) Σ_{j ∈ N(i)} sin(θ_j − θ_i) ]`

where `deg_i = max(|N(i)|, 1)`. The neighbor set `N(i)` depends on topology:
- **All-to-All:** every `j ≠ i` (`deg = N − 1`), using `K/(N−1)` rather than the continuum `K/N`.
- **Ring:** nearest neighbors `(i − 1) mod N` and `(i + 1) mod N` (`deg = 2`, effective coupling `K/2`).
- **Random Graph:** up to `min(4, N − 1)` distinct random neighbors sampled per node (at most `deg · 8` draws).

For all-to-all coupling with uniform frequencies on `[−γ, γ]`, mean-field theory predicts a continuous phase transition at `K_c = 4γ/π ≈ 1.273γ`, above which the order parameter grows as `r ≈ sqrt(1 − K_c/K)`. Finite `N` and bounded-degree topologies smear and shift the transition.

## 3. Controls and Presets

| Control | Key | Range / Options | Default | Notes |
|---|---|---|---|---|
| Oscillators | `count` | `4–200` (step `1`) | `80` | Changing `N` reinitializes phases and frequencies |
| Coupling K | `coupling` | `0.0–12.0` (step `0.05`) | `2.0` | Global coupling strength |
| Freq Spread | `freq_spread` | `0.0–3.0` (step `0.01`) | `1.0` | Half-width `γ` of uniform `ω_i`; updates `ω_i` in place |
| Topology | `topology` | `all`, `ring`, `random` | `all` | Rebuilds neighbor lists without resetting phases |
| Timestep | `dt` | `0.001–0.1` (step `0.001`) | `0.02` | Euler step `h` (clamped to `[0.0005, 0.1]` in `step`) |
| Show Phase Ribbon | `trail` | toggle | `true` | Draws the inner polyline |
| Show Phase Pointers | `show_phase` | toggle | `true` | Draws inward phase lines |
| Seed | `seed` | `1–9999` (step `1`) | `1337` | Changing it resets RNG, phases, frequencies, and `steps` |

| Preset | ID | Settings (`N`, `K`, `γ`, topology) | Initial state / behavior |
|---|---|---|---|
| Desynchronized | `desync` | `100`, `0.2`, `1.5`, `all` | Random phases; `K ≪ K_c`, order vector fluctuates near `0` |
| Critical Transition | `critical` | `120`, `2.0`, `1.0`, `all` | Random phases near the synchronization threshold |
| Synchronized | `sync` | `80`, `8.0`, `0.5`, `all` | Random phases; rapidly locks into a coherent cluster (`r → 1`) |
| Traveling Wave | `traveling` | `100`, `4.0`, `0.4`, `ring` | Uniform gradient `θ_i = 2πi/N`, equal `ω_i = 0.5`; symmetric ring passes a rotating wave |
| Chimera-like | `chimera` | `140`, `3.5`, `1.0`, `ring` | First half `θ_i = 0.15 sin(0.05i)`, `ω_i = 0`; second half `θ_i = 0.7i`, `ω_i ∈ [−1.2, 1.2]` |

All presets set `dt = 0.02`, reset `steps = 0`, reinitialize RNG from `seed + 1`, and leave `trail`, `show_phase`, and `seed` unchanged.

## 4. Metrics

| Metric | Definition | How to read it |
|---|---|---|
| Order Parameter `r` | `(1/N) ||Σ_j e^{iθ_j}|| ∈ [0, 1]` | `0` = dispersed phases; `1` = perfect synchronization; primary metric `order_r` |
| Mean Phase `ψ` | `atan2(Σ sin θ_j, Σ cos θ_j)` (rad) | Direction of the cluster / center of mass; noisy when `r ≈ 0` |
| Phase Spread | `sqrt((1/N) Σ wrap(θ_j − ψ)²)` (rad) | RMS angular dispersion around `ψ`; large (`~π/√3 ≈ 1.8 rad`) when incoherent, small when locked |
| Oscillators | `count` | Current number of oscillators `N` |
| Steps | `steps` | Euler steps since last reset or preset |

## 5. Guided Experiments

1. **Sweep across the transition (`critical`)**
   Start from `Critical Transition` (`N=120, γ=1.0, all`). Step `Coupling K` in increments of `0.5` from `0.5` to `4.0` (or reset between runs) and watch `Order Parameter r` and `Phase Spread`.
   *Question:* Why does `r` rise smoothly near `K ≈ 1.3–2.0` instead of jumping discontinuously, and how does `Phase Spread` track it?

2. **Topology vs. global coupling (`sync` / `traveling`)**
   Load `Synchronized` (`K=8.0, γ=0.5, all`) and note `r`; switch `Topology` to `Ring`, then `Random Graph`. Then load `Traveling Wave` and toggle `Show Phase Ribbon`.
   *Question:* Why does `r` drop sharply on a nearest-neighbor ring at the same `K`, and why does the traveling wave keep `r ≈ 0` while the ribbon and pointers show a coherent spatial gradient?

3. **Coexistence of coherent and drifting domains (`chimera`)**
   Load `Chimera-like` and observe the golden order vector, pointer directions on opposite halves of the ring, and the frequency histogram. Try `Coupling K = 1.0` and `K = 8.0`.
   *Question:* How do the two halves interact through the ring boundaries, and at what `K` does the incoherent half get pulled into (or break away from) the synchronized core?

## 6. Model Limitations

- **Deterministic dynamics:** There is no thermal or stochastic noise term; trajectories depend only on `seed` and initial setup.
- **Explicit Euler integration:** Parallel first-order updates can overshoot or destabilize at large `dt`; reduce `dt` for quantitative accuracy.
- **Topology approximations:** `All-to-All` uses `K/(N−1)` (finite-`N` shift of `K_c`), `Ring` is strictly nearest-neighbor (`K/2`), and `Random Graph` draws independent out-neighbor lists (degree `≤ 4`) without enforcing symmetry.
- **Preset-specific metastability:** `Chimera-like` starts from a hand-constructed two-domain state on a nearest-neighbor ring; coexistence is initial-condition-driven rather than a spontaneously stabilized nonlocal chimera attractor.
