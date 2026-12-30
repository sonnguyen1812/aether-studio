# Reading Aether's Visuals

Aether draws every simulation through one of two render paths, and each path encodes different things. This guide explains the colormaps, the field and DrawList modes, and how to read the markers, trails, rings and pitfalls in the studio.

## Two render paths

`AetherEngine::render(colormap)` in `crates/aether-core/src/engine/mod.rs` first calls `Simulation::render_field`. If it returns `true`, the frame is a w×h RGBA pixel buffer (`render_mode = 0`, alpha always 255) and the colormap selector applies. Otherwise the engine clears a `DrawList` to background `[0.043, 0.055, 0.067]`, calls `render_drawlist` (`render_mode = 1`), and **ignores the colormap selector**.

| Path | Payload | Colormap? | Sims covered here |
| --- | --- | --- | --- |
| RGBA field | `w*h*4` bytes, `write_field` | Yes | `fluid`, `maxwell_2d`, `slime_mold`, `lenia` |
| DrawList | segments: 8 f32 `(x1,y1,x2,y2,r,g,b,a)`; circles: 7 f32 `(x,y,radius,r,g,b,a)`; background RGB | No | `lorenz`, `double_pendulum`, `ising_3d`, `quantum_walk`, `fpu_chain`, `orbital_resonance`, `nbody` |

DrawList colours and alphas are in `[0,1]`; coordinates are in canvas pixels. A simulation may implement both hooks, but the first one returning `true` wins.

## Visual cue cheat sheet

| Cue | Where | What it encodes |
| --- | --- | --- |
| Pixel brightness | RGBA field sims | Position within that view's `[min, max]` window; bright end is "more", dark end is "less" |
| Blue ↔ red hue | `coolwarm` on a symmetric window | Sign around zero; neutral gray is zero |
| Bar height | `quantum_walk` | `sqrt(p / pmax)`, a per-frame normalised probability (not linear, not absolute) |
| Bar hue | `quantum_walk` phase mode | `arg(ψ)` mapped over the hue wheel; height still shows probability |
| Trail brightness | `lorenz`, `nbody` | Recency — the newest segment is the brightest, not the fastest |
| Trail colour | `lorenz` | Age gradient: blue-teal → copper → parchment |
| Circle radius | `double_pendulum`, `nbody` presets, `fpu_chain` nodes | Mass (pendulum bobs, preset bodies) or local energy (FPU nodes) |
| Translucent halo | `nbody`, `lorenz` head, `ising_3d` | Glow or depth cue; carries no extra field value |
| Faint concentric rings | `orbital_resonance` | 3:1, 5:2, 7:3 and 2:1 resonance radii; the grey ring is the planet's orbit |
| Orange Gaussian curve | `quantum_walk` | Classical random-walk reference envelope |
| Cyan line from a body | `nbody` with `show_vectors` | Velocity vector, scaled by `0.18 * scale` |
| Warm orange vs cool cyan | `ising_3d` | Spin `+1` vs spin `−1` |

## Colormap conventions

`crates/aether-core/src/engine/colormaps.rs` defines 12 maps as piecewise-linear RGB stops. `write_field_rgba` normalises each sample with `t = clamp((value - min) / (max - min), 0, 1)` and interpolates between the surrounding stops. Unknown names fall back to `viridis`.

| Name | Character | Typical use |
| --- | --- | --- |
| `coolwarm` | Diverging: blue `[59,76,192]` → neutral gray `[221,221,221]` at 0.5 → red `[180,4,38]` | Signed fields whose min/max are symmetric about zero: fluid `curl`/`pressure`, Maxwell `ez`/`hy` |
| `viridis`, `inferno`, `plasma`, `magma` | Perceptually ordered sequential, dark → bright | Density, probability, energy, positive magnitudes |
| `ocean`, `fire`, `copper`, `cyanotype` | Sequential dark → light with a material tint | Field defaults (`copper` for fluid/slime mold/lenia) |
| `grayscale` | Linear black → white | Raw intensity checks |
| `turbo` | Rainbow-like, 6 stops, ends dark red `[122,4,3]` | Qualitative contrast only; not monotonic in lightness |

Rules of thumb:

- **Diverging maps need a symmetric window.** `coolwarm`'s neutral gray only means zero when `min = -max`. Fluid enforces this for `curl` and `pressure` (`m = max(|lo|,|hi|,1e-3)`, window `[-m, m]`); Maxwell uses fixed `[-2,2]` and `[-1,1]` for `ez` and `hy`.
- **Sequential maps need a zero-based or bounded window.** Applying `coolwarm` to a non-negative field (energy, speed, dye) paints zero blue and max red and invents a midpoint that has no physical meaning. Conversely, `copper` on a signed field puts zero at a mid-brown tone, not a neutral colour, so sign is hard to read; switch to `coolwarm` for signed views.
- **Defaults are per-sim metadata.** `default_colormap` is `coolwarm` for `maxwell_2d`, `inferno` for `fpu_chain`, `viridis` for `quantum_walk`, and `copper` for the rest — but DrawList sims do not consume it.

## Reading field views

### Lattice Boltzmann fluid (`fluid`)

Five `view` modes share one internal grid (`nx` up to 200, `ny` up to 160):

- **`curl`** (default): `0.5 * ((u_y(x+1) - u_y(x-1)) - (u_x(y+1) - u_x(y-1)))`. Sign separates opposite rotation senses; symmetric auto-scale about zero. Best read with `coolwarm`.
- **`speed`**: `|u|`, scaled `0 .. max(speed, 0.05)`. Bright cores are jets, wakes and vortex rims; dark is near-stagnant.
- **`density`**: `rho = Σ f_i`, window clamped to roughly `[0.5, 1.5]` around rest density 1.0. Rest fluid sits near the middle tone; acoustic waves show as thin bands.
- **`pressure`**: `(rho - 1) / 3`, symmetric about zero. Same structure as density but centred on zero for diverging maps.
- **`dye`**: passive scalar advected by the flow and multiplied by `0.999` each step. Positive-only; solid obstacle cells are forced to 0 in every view.

### 2D Maxwell FDTD (`maxwell_2d`)

Fixed 128×96 grid. `ez` is clamped to `[-2, 2]` and `hy` to `[-1, 1]` (both signed). `energy` is `Ez² + Hx² + Hy²` clamped to `[0, 4]` — non-negative, so pick a sequential map rather than `coolwarm`. The outer 6 cells are an absorbing sponge; darkening at the border is the boundary condition, not missing field.

### Slime mold (`slime_mold`)

The rendered field changes with `behavior_mode`:

- **Foraging / memory**: `max(0, 0.45*trail + 1.6*food - 0.7*repel)`, normalised to at most 4.0. Food blobs are bright, trails dim-to-mid, repellent subtracts (dark).
- **Maze**: `ln(1 + max incident conductance) / ln(1 + max conductance)` per corridor cell; walls 0.04, source 1.25, sink 1.15. Bright corridors are reinforced veins; dark ones are pruned.
- **Streaming**: the 16×12 node graph is stroked into a 160×120 buffer. Brightness is `r * (0.85 + 0.65*active) * (0.55 + 0.45*tanh(6q))`, clamped to 2.5 — pulsing bands whose brightness depends on both radius and flow direction (forward flow brightens, reverse dims).

### Lenia (`lenia`)

The life field `A` is strictly in `[0, 1]`, written with a fixed `0..1` window and nearest-neighbour upscaled from a grid whose longest side is at most 150 cells.

### Field window summary

| Sim / view | `[min, max]` window | Signed? |
| --- | --- | --- |
| `fluid` `curl`, `pressure` | `[-m, m]`, `m = max(|lo|, |hi|, 1e-3)` | Yes, symmetric |
| `fluid` `speed`, `dye` | `[0, max(hi, 0.05)]` | No |
| `fluid` `density` | `lo = max(min(lo,1)-0.05, 0.5)`, `hi = min(max(hi,1)+0.05, 1.5)` | No, centred near 1.0 |
| `maxwell_2d` `ez` | `[-2, 2]`, clamped | Yes, fixed |
| `maxwell_2d` `hy` | `[-1, 1]`, clamped | Yes, fixed |
| `maxwell_2d` `energy` | `[0, 4]`, clamped | No, fixed |
| `slime_mold` foraging / memory | `[0, min(mx, 4.0)]` | No |
| `slime_mold` maze | `[0, max(mx, 1.0)]` (source 1.25, sink 1.15, walls 0.04) | No |
| `slime_mold` streaming | `[0, max(mx, 0.5)]`, raw clamped to `[0, 2.5]` | No |
| `lenia` | `[0, 1]`, fixed | No |

## Reading DrawList scenes

- **Lorenz / strange attractors**: three faint axes mark x (sage), y (cyanotype) and z (copper). The trail encodes **age, not speed**: oldest segments fade from blue-teal, through copper, to parchment at the newest end, with alpha growing as `age²`; the head is a parchment dot with two copper glow circles.
- **Double pendulum**: copper rods, warm bobs whose radii encode `m1`/`m2`, light-blue tip trail. The right inset plots θ1 (wrapped to `[-π, π]`) horizontally against ω1 (clamped to ±6 rad/s) vertically — an instantaneous crosshair, not a phase portrait.
- **3D Ising**: 10×10×10 depth-sorted spheres. Warm orange is spin `+1`, cool cyan is spin `−1`; nearer spheres are larger, brighter and more opaque. Colour boundaries are domain walls. Global spin-flip symmetry means all-orange and all-cyan are equivalent.
- **Quantum walk**: 256 bars. Height is `sqrt(p / pmax)` — a per-frame normalised square root that exaggerates low-probability tails. Probability mode uses a hard-coded blue→yellow ramp; phase mode colours each bar by `arg(ψ)` over the full hue wheel. The orange Gaussian is the classical random-walk reference, dots mark bars above `0.30 * pmax`, and the white line/dot marks mean position.
- **FPU chain**: 128 masses as a polyline. Vertical amplitude auto-scales to `max displacement`. Displacement and velocity modes colour nodes by a signed diverging tint relative to canvas amplitude or `vmax`; energy mode uses a heat ramp of `strain²·35 + v²·1.8` and grows node radii. The lower strip is the 32-mode energy spectrum; the bottom bar splits kinetic (orange) and potential (blue) energy.
- **Orbital resonances**: yellow Sun, orange planet, four pale reference rings at the 3:1, 5:2, 7:3 and 2:1 mean-motion resonances, and pale-blue asteroids with short trails (y axis flipped upward). Asteroids that escape past `r > 12` respawn at their initial radius with trails cleared.
- **N-body**: six-colour star palette; in presets circle radius encodes mass, with a translucent halo. Trails fade from 0.06 to 0.28 alpha toward the present. The optional cyan lines are velocity vectors; drag pans and the wheel zooms.

## Pitfalls

1. **Saturation.** `write_field_rgba` clamps `t` to `[0,1]`, so values outside the window flatten at the end colours. Watch fixed windows (`maxwell_2d`), capped windows (`slime_mold` at 4.0 / 2.5, fluid dye and speed) and the fluid density window `[0.5, 1.5]`.
2. **Per-frame auto-normalisation.** Fluid `curl`/`pressure`/`speed`, slime mold and quantum walk rescale to the current frame's extreme, and FPU rescales to `max_disp` and `vmax`. A bright pixel means "near the current maximum", not a fixed physical value; compare against the metrics strip, not across time.
3. **Fixed internal grid vs canvas.** Field sims rasterise a small simulation grid and nearest-neighbour stretch it to the canvas. Maxwell is always 128×96 (aspect stretched), slime mold is 160×120 (48×32 maze, 16×12 streaming), Lenia is at most 150 cells, and fluid derives `nx, ny` from canvas size and resets when resized. Visible pixel blocks are simulation cells, not rendering errors.
4. **Transient vs steady state.** Karman vortex shedding, Maxwell CW fill, slime-mold maze pruning, Ising equilibration and the 240-frame quench ramp all need time. Pointer splashes inject acoustic transients into fluid density/pressure. Judge steady behaviour only after the metrics settle.
5. **Colormap mismatch.** Do not read sign from a sequential map or energy from a diverging one. DrawList sims ignore the selector entirely; unknown colormap names silently fall back to `viridis`.
6. **Orientation and sign.** Screen y points down in the field grids; `orbital_resonance` and `nbody` flip y for mathematical up. Spin up/down and curl signs are conventions, so read relative pattern, not absolute direction.
