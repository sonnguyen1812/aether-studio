# Diffusion-Limited Aggregation (`dla`)

Category: **Growth** · Default colormap: `copper` · Governing scaling: $N(R) \sim R^{D_f}$

Diffusion-Limited Aggregation models how random-walking particles cluster irreversibly upon contact with a growing boundary. The simulation implements five lattice growth regimes—radial DLA, tree DLA, Eden growth, site percolation, and directed DLA—on a 2D pixel grid.

## What You See on Screen

A single seed cell starts at the grid center (amber/gold pixel). Within seconds, a fractal aggregate spreads outward from the seed while bright cyan pixels show active random walkers moving in the surrounding space. Empty cells map to zero (dark); occupied cells are shaded by the active **View Mode** across the `copper` colormap:

- **Growth Time (`time`)**: each occupied cell is colored by the frame number when it stuck, revealing the chronological wave of growth from the seed outward.
- **Local Density (`density`)**: each cell displays the count of occupied pixels in its 5×5 neighborhood (0–25), distinguishing dense interior cores from porous outer tips.
- **Cluster ID (`id`)**: occupied cells render their integer branch/cluster ID, revealing genealogy (especially clear in `DLA Tree`).

In `Eden Growth` and `Site Percolation`, no active walkers are drawn because growth samples the cluster boundary directly instead of tracking free particles.

## Physical and Mathematical Mechanism

At the diffusion limit, a particle's mean-squared displacement grows linearly with time ($\langle r^2 \rangle \propto t$). When arriving particles stick quickly on first contact, local diffusive screening creates depleted zones behind protruding tips, producing self-similar fractal scaling:

$$N(R) \sim R^{D_f}$$

where $N(R)$ is the particle count within radius $R$ and $D_f$ is the fractal dimension. A walker sticks with probability $p$ (`stick_probability`) upon 4-neighbor contact with the occupied cluster.

Each simulation step increments the internal frame counter and dispatches by mode:

- **Radial / Tree (`step_walkers`)**: Maintains `walkers_per_frame` active walkers. Replacement walkers spawn on a ring outside the current radius $R_{\max}$—radius $0.85 R_{\max} + 2 + U(0, 3.5)$ for Radial and $0.75 R_{\max} + 2 + U(0, 3.5)$ for Tree—and take up to 4 uniform 4-neighbor random steps per frame; walking past the grid border respawns them. Tree mode scales the sticking probability by $0.85$ and assigns each newly stuck cell a fresh branch ID.
- **Directed (`step_walkers`)**: Walkers spawn along the top or bottom edge and bias steps toward the seed—45% vertical toward the seed, 35% horizontal toward the seed (falling back to uniform 4-neighbor when already aligned), 20% uniform random 4-neighbor; border hits are clamped rather than escaped.
- **Eden Growth (`step_eden`)**: Runs `walkers_per_frame` attempts per frame by sampling a uniformly random occupied site from `occ_list` and occupying a random empty 4-neighbor with probability $p$, producing compact growth without diffusive screening.
- **Site Percolation (`step_percolation`)**: Samples `walkers_per_frame` locations uniformly in area within a disk around the seed of radius $\max(R_{\max} + 5, 7)$ and occupies empty cells that already have an occupied 4-neighbor with probability $p$.

## Controls and Presets

| Control | Key | Type / Range | Default | Effect |
|---|---|---|---|---|
| Growth Mode | `mode` | select (`radial`, `tree`, `eden`, `percolation`, `directed`) | `radial` | Selects growth rule; clears active walkers without resetting the cluster. |
| Walkers / Frame | `walkers_per_frame` | range 1–64 (step 1) | `12` | Live walkers (or growth attempts per frame in Eden/Percolation). |
| Stick Probability | `stick_probability` | range 0.05–1.0 (step 0.01) | `0.6` | Sticking probability $p$ on 4-neighbor contact ($0.85p$ in Tree mode). |
| View Mode | `view` | select (`time`, `density`, `id`) | `time` | Scalar field mapped onto the colormap. |
| Seed | `seed` | range 1–9999 (step 1) | `1337` | PRNG seed; updates RNG immediately (reset with Clear Cluster or a preset to restart deterministically). |
| Clear Cluster | `clear` | button | — | Resets the grid to a single seed at the current seed coordinate. |

**Pointer interaction**: Left-click sets the seed coordinate to the clicked pixel and resets the cluster. Left-dragging while held paints occupied cells (ID 1) onto empty cells without resetting.

### Presets

| Preset ID | Name | Mode | Walkers/Frame | Stick $p$ | View |
|---|---|---|---|---|---|
| `dla_radial` | DLA Radial | `radial` | 12 | 0.60 | `time` |
| `dla_tree` | DLA Tree | `tree` | 10 | 0.50 | `id` |
| `eden_growth` | Eden Growth | `eden` | 24 | 0.85 | `time` |
| `percolation` | Percolation | `percolation` | 32 | 0.70 | `density` |
| `directed_dla` | Directed DLA | `directed` | 16 | 0.60 | `time` |

Every preset re-centers the seed at `(width/2, height/2)` and resets the grid.

## Metrics and How to Read Them

- **Mode**: Active growth mode label.
- **Particles Stuck** *(primary metric)*: Total occupied cells $N$ (includes the initial seed).
- **Cluster Radius**: Maximum Euclidean distance $R_{\max}$ in pixels from the seed to any occupied cell.
- **Fractal Dimension**: Single-scale estimate $\mathrm{clamp}(\ln N / \ln R_{\max}, 0.5, 2.0)$ (returns `1.0` when $N < 4$ or $R_{\max} < 1.5$). Radial DLA typically sits near $\sim 1.7$, while compact Eden clusters approach $2.0$.
- **Active Walkers**: Current count of live walkers (equals `walkers_per_frame` in walker modes; `0` in Eden and Percolation).

## Guided Experiments

1. **Screening and sticking probability (`dla_radial`)**: Load `dla_radial`, run until ~500 particles stick in `Growth Time` view, and note `Fractal Dimension`. Raise `stick_probability` to `1.0` and click `Clear Cluster`. *Question*: How does changing sticking probability reshape diffusive screening, branch sparsity, and measured $D_f$?
2. **Compact vs. fractal growth (`eden_growth` vs. `dla_radial`)**: Load `eden_growth` and grow a disk of comparable radius to your DLA run, switching `view` to `density`. *Question*: Why does `eden_growth` converge toward $D_f \approx 2$ while DLA stays near $1.7$, even at high sticking probability?
3. **Directional bias and branch genealogy (`directed_dla` and `dla_tree`)**: Load `directed_dla` and observe the fan-like aggregate advancing from the top/bottom boundaries. Next load `dla_tree` (which switches to `Cluster ID` view) and run. *Question*: How does directional bias break rotational symmetry, and how does `dla_tree` distinguish newly nucleated branches from the parent tree?

## Model Limitations

- `Fractal Dimension` uses a single ratio $\ln N / \ln R_{\max}$ rather than multi-scale box-counting or radius-of-gyration regression, so finite-size effects and a single protruding branch skew the estimate; it is also clamped to $[0.5, 2.0]$.
- `Directed DLA` uses a local 45/35/20 directional bias toward the seed with clamped borders rather than a global ballistic flux or open boundaries.
- Cluster IDs use a `u8` counter (`next_id` wraps modulo 256), so `DLA Tree` branch IDs recycle after 255 branches.
- `Local Density` recomputes an unweighted 5×5 neighborhood sum over the entire grid on every render pass, costing $O(W H)$ per frame regardless of cluster size.
