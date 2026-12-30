# Percolation & Clusters

**Category:** Statistical · **ID:** `percolation` · **Default colormap:** `copper`

## 1. What You See on Screen

A fixed `96 × 96` square lattice of sites is drawn as colored circles with connecting lines between adjacent occupied neighbors. Clusters are colored individually using a golden-ratio hue sequence, with brightness scaled by cluster size. The largest cluster is highlighted in cyan, and any cluster spanning opposite edges of the lattice is highlighted in yellow. A thin horizontal bar below the lattice shows a green marker for the current occupancy `p` and a red marker for the square-lattice percolation threshold `p_c ≈ 0.5927`. Clicking or dragging toggles individual sites, and `Invasion`/`Sweep` modes animate lattice changes over time.

## 2. Physical and Mathematical Mechanism

The simulation studies 2D percolation on a square lattice of `N = 96² = 9216` sites, centered around the site percolation threshold:

```
p_c(site, square) = 0.592746,    P_∞ = S_max / N
```

- **Random number generation:** a seeded xorshift64 generator fills a per-site random weight vector in `[0, 1)` (seed mixed with the golden-ratio constant `0x9e3779b97f4a7c15`).
- **Site mode:** each site is occupied independently with probability `p = occupancy`.
- **Bond mode:** each site draws two random numbers to decide whether it connects to its right neighbor (bit 1) and lower neighbor (bit 2) with probability `p`; endpoint sites are marked occupied. Cluster connectivity follows only open bonds.
- **Invasion mode:** starts from site `(0,0)` and grows a cluster by repeatedly invading the boundary (frontier) site with the smallest random weight — 4-neighbor invasion percolation. Growth per frame is `dt_eff · growth_rate` sites.
- **Sweep mode:** automatically ramps `occupancy` up and down by `0.02` between `0` and `1`, regenerating the site lattice each step, with rate `dt_eff · growth_rate · 0.05`.
- **Cluster labeling:** a union-find pass over occupied sites links each site to its left and upper connected neighbors. A cluster is **spanning** if it touches both left and right edges (`c = 0` and `c = 95`) or both top and bottom edges (`r = 0` and `r = 95`).

## 3. Controls and Presets

| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `occupancy` | Occupancy p | 0–1 / 0.005 | 0.5927 | Site/bond occupation probability; regenerates lattice |
| `seed` | Seed | 1–9999 / 1 | 1337 | RNG seed for lattice and weights; regenerates |
| `cell_size` | Cell Size | 2–12 px / 1 | 6.0 | Pixel spacing and circle radius of lattice cells |
| `show_spanning` | Show Spanning | Toggle | `true` | Colors edge-to-edge spanning clusters yellow |
| `mode` | Mode | 4 options | `site` | `site`, `bond`, `invasion`, or `sweep`; regenerates |
| `growth_rate` | Growth Rate | 0.1–20.0 / 0.1 | 2.0 | Rate of invasion additions or sweep steps |
| `highlight_largest` | Highlight Largest | Toggle | `true` | Colors the largest non-spanning cluster cyan |
| `time_scale` | Time Scale | 0–4.0 / 0.05 | 1.0 | Multiplier on animation speed |
| `reset` | Reset | Button | — | Re-seeds and regenerates the lattice |

**Presets:**
- `random_site` — **Random Site:** `occupancy = 0.5927` (critical `p_c`), `site` mode, spanning and largest highlights on.
- `spanning` — **Spanning Cluster:** `occupancy = 0.68`, `site` mode; supercritical lattice with a well-developed giant cluster.
- `threshold` — **Near Threshold:** same parameter setup as `random_site` (`p = 0.5927`, `site` mode), giving a fresh near-critical configuration.
- `invasion` — **Invasion Growth:** `occupancy = 0.55`, `invasion` mode, `growth_rate = 4.0`, pre-seeded with 80 invaded sites before relabeling.
- `lattice` — **Lattice Clusters:** `occupancy = 0.5`, `bond` mode; bond-percolation lattice with open/closed bonds.

## 4. Metrics and How to Read Them

- **Occupied Fraction:** `occ / N`, the realized site occupancy (fluctuates around `p` on finite lattices; in bond mode counts sites touched by bonds).
- **Cluster Count:** total number of connected components; peaks at intermediate `p` and drops sharply above `p_c` as clusters merge.
- **Largest Cluster:** site count `S_max` of the biggest component. Near `p_c` it exhibits large fluctuations and power-law growth.
- **Spanning:** `1` if any cluster connects opposite boundaries, `0` otherwise. On finite lattices spanning can appear near or slightly below `p_c`.
- **Order Parameter:** `P_∞ = S_max / N`, the percolation order parameter; near zero below `p_c`, rising continuously above it.
- **Steps:** sites invaded in `invasion` mode, sweep cycles in `sweep` mode, or `0` in static modes.

## 5. Guided Experiments

1. **Locate the threshold.** Load `random_site` (`p = 0.5927`), then step `occupancy` down in increments of `0.02` to `0.55` and up to `0.64`, pressing `Reset` (or changing `seed`) each time. *Question: over what narrow band of `p` does the yellow spanning cluster appear and disappear?*
2. **Finite-size fluctuations at criticality.** With `threshold` selected, change only `seed` several times and record `Largest Cluster`, `Cluster Count`, and `Spanning`. *Question: why does `Spanning` change between seeds even at the exact same `p = 0.5927`?*
3. **Invasion vs. site percolation.** Load `invasion`, let growth run until the frontier fills the lattice, then compare with `spanning` at `occupancy = 0.68`. *Question: what fraction of the lattice does the invasion cluster occupy when it first spans, and how does that compare with the random `p = 0.68` cluster?*

## 6. Model Limitations

The lattice is fixed at `96 × 96` with 4-neighbor connectivity and open (non-periodic) boundaries, so threshold measurements suffer finite-size rounding and no critical exponents are fitted. `random_site` and `threshold` are identical in the code; `occupancy` has no effect on invasion generation; and pointer edits assume an `800 × 600` canvas layout. The default `copper` colormap is not used by the custom cluster coloring.
