# Hopfield Network Memory

**Simulation ID:** `hopfield` · **Category:** Complex Systems · **Default Colormap:** `copper`

## 1. What You See on Screen

A centered `k × k` grid of binary neurons (`s_i ∈ {−1, +1}`, default 8 × 8 = 64) rendered as glowing copper circles for active (`+1`) units and dark slate circles for inactive (`−1`) units. Faint brown ghost circles mark the positive pixels of the target stored glyph (letters from **A, X, T, H, O, C, L, U, Z, E**). Starting from a noisy copy of the target, asynchronous updates relax the grid into a recognizable letter.

## 2. Physical and Mathematical Mechanism

The simulation implements a Hopfield associative memory with Hebbian outer-product weights:

$$w_{ij} = \frac{1}{N}\sum_{\mu=1}^{P} \xi_i^\mu \xi_j^\mu \quad (i \neq j, \; w_{ii} = 0), \qquad E = -\frac{1}{2}\sum_{i \neq j} w_{ij} s_i s_j$$

- **Stored patterns:** the first `P = patterns` glyphs (5 × 5 bitmaps resampled onto the `k × k` grid) are encoded into symmetric weights `w_ij`.
- **Initialization:** the state starts as the target glyph with each neuron flipped (`−ξ_i`) independently with probability `noise`.
- **Asynchronous Glauber update:** each step picks one random neuron `i`, computes its local field `h = Σ_j w_ij s_j`, and sets `s_i = +1` with logistic probability `p = 1 / (1 + exp(−2h / max(T, 1e-3)))`, otherwise `−1`. At low `temperature` (`T → 0`) this reduces to the deterministic rule `s_i ← sign(Σ_j w_ij s_j)` that descends `E`.
- **Update pacing:** each frame accumulates `time_scale · dt · 60` and executes `min(floor(acc), 16)` random neuron updates (1 update per tick at `dt = 1/60`, `time_scale = 1`).
- **Pointer interaction:** clicking a cell flips that neuron's state `s_i ← −s_i` and recomputes the metrics.

## 3. Controls and Presets

| Key | Label | Meaning | Range (Step) | Default |
|---|---|---|---|---|
| `neurons` | Neurons (k×k) | Target neuron count; snaps to `k²` with `k = round(√N) ∈ [5, 10]` (resets) | 25–100 (1) | 64 |
| `patterns` | Stored Patterns | Number of glyphs stored from A, X, T, H, O, C, L, U, Z, E (resets) | 1–10 (1) | 3 |
| `noise` | Input Noise | Fraction of bits flipped in the initial query state (resets) | 0.0–0.6 (0.02) | 0.2 |
| `temperature` | Temperature | Glauber temperature `T`; lower is more deterministic | 0.001–2.0 (0.05) | 0.1 |
| `time_scale` | Time Scale | Updates per frame multiplier | 0.1–3.0 (0.1) | 1.0 |
| `seed` | Seed | RNG seed for noise and neuron selection (resets) | 1–9999 (1) | 1337 |

**Presets:**
- `letter_A` (**Recall Letter A**): target A, `patterns = 3`, `noise = 0.2`, `temperature = 0.1`.
- `letter_X` (**Recall Letter X**): target X, `patterns = 3`, `noise = 0.15`, `temperature = 0.05`.
- `noisy_recall` (**Noisy Recall**): target A, `patterns = 3`, `noise = 0.35`, `temperature = 0.1`; heavy bit corruption.
- `crosstalk` (**Crosstalk**): target A, `patterns = 8`, `noise = 0.25`, `temperature = 0.4`; high load plus thermal noise.
- `energy_descent` (**Energy Descent**): target T, `patterns = 3`, `noise = 0.3`, `temperature = 0.01`; near-deterministic relaxation.

## 4. Metrics

- **Overlap:** normalized correlation `(1/N) Σ s_i ξ_i^target` with the target pattern (primary metric), in `[−1, +1]`; `+1` is exact recall.
- **Recall Accuracy:** percentage of neurons matching the target sign (`s_i ξ_i > 0`).
- **Energy:** `E = −½ Σ_{i≠j} w_ij s_i s_j`; at low temperature, asynchronous updates tend to lower `E` toward stored attractors.
- **Steps:** total asynchronous neuron updates executed so far (not rendered frames).

## 5. Guided Experiments

1. **Noise tolerance:** Load `noisy_recall` (`noise = 0.35`) and watch Overlap climb from negative/weak values toward `+1`. Then set `noise = 0.5` and compare whether recall still converges. *Question:* What approximate fraction of flipped bits is the basin of attraction limit here?
2. **Storage crosstalk:** Compare `letter_A` (`patterns = 3`) against `crosstalk` (`patterns = 8`). Then keep `patterns = 8` and lower `temperature` to `0.05`. Observe whether the network settles to A, another letter, or a spurious blend. *Question:* Why does storing more patterns degrade recall?
3. **Thermal escape:** Load `energy_descent` (`temperature = 0.01`) and raise `temperature` to `0.8`. Watch Energy and Overlap fluctuate rather than lock in. *Question:* At what temperature does the network stop reliably holding the stored letter?

## 6. Model Limitations

- Hebbian storage capacity is roughly `0.138 N` patterns; storing 8–10 patterns on small grids far exceeds capacity and creates spurious attractors.
- Only 10 fixed 5 × 5 letter glyphs resampled to `k × k` are available, with no bias weights, bias patterns, or continuous image inputs.
- `neurons` snaps to the nearest square `k²` (`k = 5..10`), so arbitrary neuron counts are rounded.
- Finite-temperature Glauber updates are stochastic and can occasionally leave a minimum; the `Steps` metric counts individual neuron updates rather than simulation frames.
