# Abelian Sandpile

A 2D Abelian sandpile cellular automaton that relaxes to stability after every grain drop, revealing power-law avalanches, self-organized criticality, and intricate multi-scale toppling patterns.

## What You See on Screen

The canvas shows a 2D grid of sand columns rendered with the `copper` colormap (minimum 64×64 cells). In **Final Height** mode, colors encode the stable grain count per cell from `0` up to `threshold − 1`. In **Topple Count** mode, colors show cumulative topples per cell on a logarithmic scale normalized to the busiest cell. When **Avalanche Highlight** is enabled, every cell that toppled during the current frame is blended 65% toward warm orange `(204, 108, 64)`, tracing active cascades across the grid.

## Physical & Mathematical Mechanism

Each cell `(x, y)` stores an integer height `z(x, y)`. A cell becomes unstable when its height reaches the topple threshold `th` (default `4`), governed by the toppling rule:

```
z(x, y) ≥ 4 ⇒ z(x, y) −= 4, z(neighbors) += 1
```

On each frame, the simulator adds `add_rate` grains one at a time from the selected source and fully relaxes the pile after every grain before adding the next:

1. **Bulk toppling:** A FIFO queue holds unstable cells. Popping cell `i` computes `k = floor(z / th)`, sets `z = z mod th`, records `k` topples, and sends `k` grains to each of its four orthogonal (von Neumann) neighbors. Any neighbor already at or above `th` is re-enqueued. Because toppling commutes, the final stable state (`z < th`) is independent of relaxation order.
2. **Sink dissipation:** Grains sent past the grid boundary are counted in `Lost to Sink`. When `th > 4`, each topple removes `th` grains but distributes only `4k` to four neighbors, so the excess `(th − 4)k` is also dissipated to the sink even in the interior.
3. **Initial conditions (`reset_mode`):** `empty` starts at `0`; `noise` fills cells randomly with `th − 1` (68%) or `th − 2` (32%); `inverted` fills everything outside a central disk of radius `0.22 · min(w, h)` to `th − 1` while leaving the disk at `0`.

## Controls & Presets

| Control | Key | Type / Range | Default | Effect |
|---|---|---|---|---|
| Source | `source` | select: `center`, `random`, `two`, `inverted` | `center` | `center` drops at grid center; `random` picks uniform cells; `two` alternates at `w/3` and `2w/3` on row `h/2`; `inverted` samples uniformly inside a central disk of radius `0.22 · min(w, h)` |
| Grains / Frame | `add_rate` | range 1–64 | 12 | Number of single-grain drops and relaxations per step |
| Topple Threshold | `threshold` | range 4–8 | 4 | Instability threshold `th`; values above 4 dissipate `(th − 4)k` per topple |
| Pattern Mode | `pattern_mode` | select: `height`, `topples` | `height` | Renders current stable height or log-scaled cumulative topples |
| Seed | `seed` | range 1–9999 | 1337 | Deterministic RNG seed for `random`/`inverted` sources and `noise` prefill |
| Reset Mode | `reset_mode` | select: `empty`, `noise`, `inverted` | `empty` | Initial configuration applied on reset |
| Avalanche Highlight | `avalanche_highlight` | toggle | on | Tints cells toppled during the current frame orange |

**Pointer and wheel:** Left-clicking adds 4 grains at the cursor cell, then continues dropping grains at the held pointer cell instead of the automatic source; dragging adds 1 grain on each newly entered cell. Mouse wheel adjusts `add_rate` by ±2 (clamped 1–64).

| Preset | ID | Configuration | Description |
|---|---|---|---|
| Central Point | `central_point` | `center`, `empty`, rate 24, `height` | Grows a symmetric pile from the center until it reaches the boundary |
| Random Rain | `random_rain` | `random`, `empty`, rate 32, `height` | Uniform stochastic deposition across the grid |
| Two Sources | `two_sources` | `two`, `empty`, rate 24, `topples` | Interfering piles from two horizontal sources; reveals topple-count fractals |
| Inverted Hole | `inverted_hole` | `inverted`, `inverted`, rate 16, `height` | Prefilled ring around an empty central cavity, fed along a disk |
| Avalanche | `avalanche` | `center`, `noise`, rate 32, `topples` | Nearly critical prefill triggered at the center to trigger large cascades |

Applying any preset resets the grid, sets `threshold` to `4`, and turns `avalanche_highlight` on.

## Metrics & How to Read Them

- **Source:** Active deposition pattern label.
- **Grains Added:** Total grains introduced, including prefill grains from `noise` or `inverted` resets.
- **Total Topples:** Cumulative single-cell topples across the whole simulation.
- **Last Avalanche:** Number of topples triggered by the most recent single-grain relaxation (also the primary metric `Avalanche Size`).
- **Mean Avalanche:** Average topples per relaxation over a rolling window of up to 512 relaxations; includes `0`-topple drops.
- **Lost to Sink:** Grains absorbed at the boundary or via `threshold > 4` bulk dissipation. Always satisfies `Grains Added = sum(grid) + Lost to Sink`.

## Guided Experiments

1. **Self-organized criticality (`avalanche` preset):** Run with default settings (`threshold = 4`, `add_rate = 32`) and watch `Last Avalanche` and `Mean Avalanche`. Notice how the prefill sits near criticality and a single grain at the center can cascade across a large fraction of the grid. *Question:* Why does the mean avalanche settle to a steady value even as total topples grow?
2. **Threshold and bulk dissipation:** Apply `central_point`, switch `pattern_mode` to `topples`, and compare `threshold = 4` against `threshold = 6`. Watch the spatial topple pattern and `Lost to Sink`. *Question:* How does interior dissipation `(th − 4)k` shrink the reachable radius of the pile and change `Total Topples`?
3. **Seed sensitivity of pattern formation:** Apply `two_sources` and compare `seed = 1337` with another seed while monitoring the `topples` view. Observe whether the macro-scale geometry stays symmetric while local fluctuations shift. *Question:* Which features are invariant under the Abelian toppling rule, and which depend on grain arrival order?

## Model Limitations

- Deterministic cellular automaton: grains are discrete and move only to four orthogonal neighbors, with no inertia, friction, angle of repose, or time-resolved transport velocity.
- Every grain is relaxed completely before the next is added, so simultaneous multi-grain interactions within a frame are sequential rather than truly parallel.
- Thresholds above `4` act as an artificial bulk sink `(th − 4)k` rather than redistributing the full `th` grains, altering large-scale conservation compared with standard closed sandpiles.
- `Mean Avalanche` averages over all relaxations including zeros, so its value depends on `add_rate` and drop frequency relative to cascade size.
