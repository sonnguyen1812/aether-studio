# Galton Board & Monte Carlo

**Category:** Statistical · **Preset metric:** `mean_bin` (Galton), `pi_estimate` (Monte Carlo), `mean_radius` (Random Walk) · **Default colormap:** copper

## What You See on Screen

This simulator has three switchable modes rendered as vector graphics on a dark stage:

- **Galton Board (`galton`):** A triangular array of grey-blue pegs (`rows` rows, `r+1` pegs in row `r`). Copper balls cascade downward, deflecting left or right at each peg, and collect in a bottom histogram of `rows+1` bins. When enabled, a cyan theoretical normal curve is overlaid on the bars.
- **Monte Carlo Pi (`monte_carlo_pi`):** A cyan unit square with a parchment unit circle inscribed. Random points accumulate as cyan dots inside the circle and copper dots outside. Clicking the canvas adds 40 jittered points around the clicked location.
- **2D Random Walk (`random_walk`):** Eight copper walkers start near the origin and trace cyan trails across a crosshair-marked domain, clamped within a square box.

## Physical and Mathematical Mechanism

The core statistical law is the binomial distribution and its normal approximation:

```
B(k) = C(n,k) p^k (1-p)^(n-k),  N(x) ~ exp(-(x-np)^2 / 2np(1-p))
```

- **Galton Board:** Each ball falls at `10 · speed` rows per second. Crossing each of the `n = rows` peg rows deflects it right with probability `p = bias` (`k += 1`, horizontal coordinate `+0.5`) or left (`−0.5`). After `n` trials, `k ∈ {0..n}` increments bin `k`. The theoretical curve uses mean `μ = n·p` and standard deviation `σ = √(n·p(1−p))`, scaled by total `landed` balls. Spawning uses `balls_per_frame` scaled by frame time (up to 600 live balls).
- **Monte Carlo Pi:** Samples uniform points `(x, y) ∈ [-1, 1]²`; a point is inside if `x² + y² ≤ 1`. The ratio of inside points to total estimates `π/4`, so `π ≈ 4 · inside / total`. Each frame samples `balls_per_frame × 4` points (scaled by `dt·60`, capped at 160); the display retains the latest 2600 points.
- **2D Random Walk:** Each frame every walker takes `balls_per_frame × 0.25` isotropic steps of length `0.035` at a uniform random angle, clipped to `[-1.15, 1.15]²`; the trail holds up to 3200 segments.

## Controls and Presets

| Control | Meaning | Range (step) | Default |
|---|---|---|---|
| `rows` | Peg rows `n` and bin count `n+1` (resets) | 4–16 (1) | 10 |
| `balls_per_frame` | Ball spawn rate / sampling rate multiplier | 1–24 (1) | 6 |
| `bias` | Right-deflection probability `p` | 0.0–1.0 (0.01) | 0.5 |
| `speed` | Galton fall speed multiplier | 0.25–3.0 (0.05) | 1.0 |
| `show_curve` | Overlay theoretical normal PDF curve | on/off | on |
| `mode` | `galton`, `monte_carlo_pi`, or `random_walk` (resets) | select | `galton` |
| `seed` | RNG seed (resets) | 1–99999 (1) | 1337 |
| `reset` | Clear counters, balls, samples, and trails | button | — |

**Presets:**

- `fair` (*Fair Galton*): Galton mode, 10 rows, 6 balls/frame, `bias = 0.5`, speed 1.0, curve on.
- `biased` (*Biased Board*): Galton mode, 10 rows, 6 balls/frame, `bias = 0.68`, speed 1.0, curve on.
- `wide` (*Wide Board*): Galton mode, 16 rows, 12 balls/frame, `bias = 0.5`, speed 1.5, curve on.
- `gaussian` (*Gaussian Fit*): Galton mode, 14 rows, 10 balls/frame, `bias = 0.5`, speed 1.0, curve on.
- `monte_carlo_pi` (*Monte Carlo Pi*): Monte Carlo mode, 12 balls/frame (scaled to 48 points/frame), curve off.

## Metrics and How to Read

- **Galton mode:** `Balls Landed` (total count), `Mean Bin` (primary; empirical mean `k`), `Std Dev` (empirical spread of `k`), `Max Bin` (tallest bar), `Chi² Error` (reduced chi-square `χ²/df` comparing bin counts against normal weights over bins with expected count > 0.5).
- **Monte Carlo Pi mode:** `Pi Estimate` (primary; `4·inside/total`), `Abs Error` (`|estimate − π|`), `Points Inside`, `Total Points`.
- **Random Walk mode:** `Walkers` (8), `Total Steps`, `Mean Radius` (primary; mean Euclidean distance from origin).

## Guided Experiments

1. **Fair vs. biased board** — Run `fair` until thousands of balls land (`Mean Bin` ≈ 5.00, `Std Dev` ≈ 1.58), then switch to `biased` (`p = 0.68`). *Observe:* `Mean Bin` shifts toward `n·p = 6.80` and the histogram becomes left-skewed with smaller variance `np(1−p) = 2.18`. *Question:* Why does the normal curve still track the shifted center, and when does the approximation degrade?
2. **Convergence to the Gaussian** — Run `gaussian` (14 rows, 10 balls/frame) for 15–30 seconds. *Observe:* Bars fill out around `k = 7`, `Std Dev` settles near `√(14 × 0.25) ≈ 1.87`, and `Chi² Error` falls toward order 1 as sample size grows. *Question:* How many landed balls are needed before the empirical histogram visually matches the cyan curve?
3. **Monte Carlo convergence** — Apply `monte_carlo_pi`, let it run, then click the canvas to inject 40 extra samples per click. *Observe:* `Pi Estimate` fluctuates around 3.14159 while `Abs Error` shrinks roughly as `1/√N`. *Question:* How does the error behave when you quadruple `balls_per_frame` from 6 to 24 (4× points per frame)?

## Model Limitations

- Galton balls are non-interacting points without ball–ball collisions or physical peg geometry; each deflection is an independent Bernoulli draw.
- The overlaid curve is a continuous normal PDF compared directly to discrete bin counts (without continuity correction), and `bias` is clamped to `[0.01, 0.99]` only for the curve and chi-square calculation.
- Monte Carlo uses a standard PRNG rather than low-discrepancy sequences, and random walkers are artificially clamped at `±1.15` rather than reflecting or wrapping.
