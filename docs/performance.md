# Aether Performance Architecture

This document describes how Aether keeps **85 registered simulations** (active implementations plus metadata stubs; `aether-cli list` is authoritative) interactive across native Rust and WebAssembly, how individual simulations bound their internal work, how to measure WASM/UI frame cost, and where the expected bottlenecks are (`seismic`, `mhd`, `gpe`, `percolation`, `cahn_hilliard`, `slime_mold`, and others). Benchmark methodology and result-table templates live in [benchmarks.md](benchmarks.md). No measured timings are fabricated here; bottleneck notes are analytical estimates/methodology.

Metadata stubs currently registered with `Pending implementation` are `phonon_lattice`, `phyllotaxis`, `precession`, and `spiral_galaxy`. Previously stubbed `mhd`, `fourier_optics`, and `magnetic_pendulum` are now active implementations (`mhd` and `fourier_optics` use field mode; `magnetic_pendulum` uses drawlist mode).

## 1. Runtime Architecture

### Shared pure-Rust core

`crates/aether-core` is the single simulation implementation compiled for both native targets (`aether-cli`, `aether-server`) and `wasm32-unknown-unknown` (`aether-wasm`). It has no external crate dependencies. The release profile uses `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`.

### WASM linear memory and zero-copy buffers

`crates/aether-wasm` exposes a C ABI without `wasm-bindgen` over a single global `Mutex<AetherEngine>` (`OnceLock<Mutex<AetherEngine>>`). Output data is written directly into WASM linear memory and read by JavaScript through pointer/length getters:

- **Field output**: `aether_pixel_ptr`, `aether_pixel_len`, `aether_pixel_width`, `aether_pixel_height`. Rust fills `AetherEngine::pixel_buf` with `width * height * 4` RGBA bytes. JavaScript creates a fresh `Uint8Array` view on every call because `wasm.memory.buffer` detaches when Rust grows memory, copies into `imageData.data` via `.set(...)`, uploads with `putImageData` to an offscreen canvas, and scales to the display canvas with `drawImage` (`imageSmoothingEnabled = true`).
- **DrawList output**: `aether_segments_ptr`, `aether_segments_len`, `aether_circles_ptr`, `aether_circles_len`, and `aether_background`. Segments are flat `f32` quads `[x1, y1, x2, y2, r, g, b, a]` (8 floats each); circles are `[x, y, radius, r, g, b, a]` (7 floats each). JavaScript recreates `Float32Array` views per frame, formats `rgba(...)` strings, buckets primitives by style into `Path2D` objects, then strokes/fills each bucket.
- **Strings**: inputs pass through a 16-byte aligned 4096-byte scratch buffer (`aether_scratch_ptr`, `aether_scratch_len`) as `(ptr, len)` pairs; metadata JSON is serialized once into a `OnceLock<Vec<u8>>` (`aether_list_meta_ptr/len`).
- **Metrics**: `aether_metrics_ptr/len` returns a UTF-8 JSON object (`metrics`, `plotKey`, `plotValue`); `aether_render(colormap_id)` returns `0` for field pixels or `1` for drawlist.

No pixel or primitive data is serialized through JSON. Per-frame WASM-side cost is limited to Rust field/drawlist generation; browser-side cost adds typed-array view creation, upload/rasterization (field) or style bucketing and Canvas2D stroke/fill (drawlist).

### Measuring WASM render cost vs native `renderMs`

Native `aether-cli bench`/`bench-suite` reports `renderMs` for the Rust render call alone. To measure the full WASM + browser render cost (methodology; no fixed numbers assumed):

1. Build the WASM module in release mode (`cargo build --release --target wasm32-unknown-unknown -p aether-wasm`) and copy to `web/aether_core.wasm`. Time `aether_step(dt)` and `aether_render(colormapId)` separately around the WASM calls with `performance.now()` to isolate WASM step/render cost from JS drawing. In `web/app.js`, the rAF loop passes `dt = Math.min(0.05, (ts - lastTs) / 1000)`; also test a fixed `1/60` dt for comparability with native benchmarks.
2. For field mode (`aether_render` returns `0`), add the JS cost of `aether_pixel_width/height/ptr/len`, creating a fresh `Uint8Array` view over `aether_pixel_ptr/len`, `imageData.data.set(...)`, `offCtx.putImageData(imageData, 0, 0)`, and `ctx.drawImage(offscreen, 0, 0, pw, ph, 0, 0, stageW, stageH)`.
3. For drawlist mode (`aether_render` returns `1`), add the JS cost of `aether_background(scratchPtr)`, recreating `Float32Array` views over `aether_segments_ptr/len` and `aether_circles_ptr/len`, the per-primitive loops that format `rgba(...)` style strings and build `Map<string, Path2D>` buckets (`moveTo`/`lineTo` for segments; `moveTo`/`arc` with `Math.max(0.5, radius)` for circles), plus `ctx.stroke(path)` per segment bucket and `ctx.fill(path)` per circle bucket under `globalCompositeOperation = "lighter"`.
4. Measure full `requestAnimationFrame` callback duration (median and p95 over steady state) or use Chrome DevTools Performance tracing to attribute time across WASM step, WASM render, buffer view/upload or Path2D build+stroke/fill, metrics polling (`updateMetrics(false)` is throttled to 160 ms: `TextDecoder` + `JSON.parse` on `aether_metrics_ptr/len`, DOM updates, plot redraw), and browser compositing. Compare against native `msPerStep + renderMs` to see how much time is WASM vs JS/Canvas2D/UI/compositing.

### Canvas sizing

`web/app.js` caps device pixel ratio at `Math.min(window.devicePixelRatio || 1, 2)` and clamps the stage to at least `200x200` CSS pixels. The canvas backing store is `stageW * dpr x stageH * dpr`; `aether_resize(stageW, stageH)` is called with CSS pixel dimensions (`stageW`, `stageH`). Field simulations render into their internal grid or the simulation `width x height` and scale to the display canvas; drawlist simulations emit primitives in CSS pixel coordinates. Resizing the stage changes `width x height` for simulations that solve at the display resolution (`seismic`, `wave`, `erosion`, `chladni`, etc.).

## 2. Render Modes

`AetherEngine::render` calls `render_field` first. If it returns `true`, `render_mode = 0` (field) and `pixel_buf` is the output. Otherwise `render_mode = 1` (drawlist): the engine clears `drawlist` to `[0.043, 0.055, 0.067]`, calls `render_drawlist`, and exposes the flat float buffers.

- **Field mode (active simulations)**: `airfoil`, `blackhole`, `bloch`, `bz_reaction`, `cahn_hilliard`, `celauto`, `chladni`, `crystal_growth`, `dla`, `electrostatic`, `em_wave`, `epidemic`, `erosion`, `falling_sand`, `fitzhugh_nagumo`, `fluid`, `fourier_optics`, `fractal`, `gpe`, `grav_wave`, `heat_flow`, `hydrogen`, `ising`, `lenia`, `mandelbulb`, `mhd`, `ocean_wave`, `physarum`, `porous_flow`, `quantum`, `quasicrystal`, `rayleigh_benard`, `rayleigh_taylor`, `raymarch3d`, `reaction`, `sandpile`, `seismic`, `shock_tube`, `sine_gordon`, `slime_mold`, `soliton`, `traffic`, `turing`, `wave`, `wildfire`. Rust maps a scalar field or RGBA image to `width * height * 4` bytes using one of 12 scientific colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`). Cost scales with output pixel count plus field extraction. In the browser, field mode uploads a single RGBA buffer (`ImageData`) instead of per-primitive Canvas2D calls, though it pays `O(width * height)` pixel mapping, buffer view creation, `imageData.data.set`, and `putImageData`/`drawImage` scaling costs.
- **DrawList mode (active simulations)**: `billiards`, `boids`, `brownian`, `chaos_map`, `chua_circuit`, `cloth`, `coupled_pendulums`, `double_pendulum`, `elastic_beam`, `galton`, `hard_disks`, `heat_engine`, `hopfield`, `ising_3d`, `izhikevich_network`, `kelvin_helmholtz`, `kuramoto`, `lorenz`, `lotka_volterra`, `magnetic_pendulum`, `molecular_dynamics`, `nbody`, `orbital3d`, `pendulum`, `percolation`, `plasma`, `plasma_pic`, `rayoptics`, `relativity`, `rigid_body`, `rossler_attractor`, `sph`, `spin_wave`, `stochastic_resonance`, `three_body`, `vortex`. Rust emits segments and circles. Cost scales with primitive count (bodies, trails, springs, rays, particles, percolation cells/edges). In the browser, each primitive is formatted into an `rgba(...)` string and bucketed into `Path2D` objects by style; Canvas2D strokes/fills each bucket, so JS loop/string/Path2D overhead can dominate even when native step time is small.
- **Metadata stubs (currently 4)**: `phonon_lattice`, `phyllotaxis`, `precession`, `spiral_galaxy` are registered with `Pending implementation` metadata; `render_drawlist` returns `true` without emitting primitives or stepping.

## 3. Internal Resolution Caps for Heavy Fields

Per-pixel or per-cell simulations bound their internal work independently of the display canvas size where possible:

| Simulation | Internal resolution / bound | Notes |
| --- | --- | --- |
| `fluid` | `nx = clamp(w / scale, 32, 200)`, `ny = clamp(h / scale, 32, 160)` | D2Q9 populations (`f`, `f_next`), `solid` mask, `dye` scalar |
| `quantum` | Fixed `128x128` complex grid | Two 2D radix-2 FFTs per step + phase passes |
| `gpe` | Fixed `64x64` complex grid | 4 2D FFTs per step + `sin_cos`/`atan2` diagnostics and vortex counting |
| `mhd` | Fixed `64x64` grid (`N = 64`) | RK2 with up to 8 substeps; spectral Poisson solves (`fft2d`), up to ~68 2D FFTs/step + allocations |
| `cahn_hilliard` | Fixed `64x64` grid (`N = 64`) | 3 2D FFTs per step; `metrics()` runs `domain_count()` flood fill |
| `seismic` | Solves at simulation `width x height` (no internal cap) | 9 `f32` grids; up to 8 CFL substeps/frame; ~41 full-grid passes/frame at default `earthquake` |
| `percolation` | Fixed `96x96` lattice (`9,216` cells) | Drawlist up to ~27.6k primitives; invasion/sweep modes can spike step time |
| `reaction` | Aspect-preserving grid, max dimension 180 (`clamp(32, 180)`) | `steps_per_frame` clamped to `1..12` |
| `lenia` | Aspect-preserving grid, max dimension 150 (`clamp(32, 150)`) | Kernel radius `4..20`; substeps clamped to `0..8` |
| `physarum` | Fixed `160x120` trail grid (`GW = 160`, `GH = 120`) | Agent count `200..12000` |
| `slime_mold` | Fixed `160x120` trail grid (`19,200` cells), `48x32` maze (`1,536` cells), `16x12` streaming (`192` cells, `356` edges) | 4 modes (`foraging` default `3,500` agents `500..8000`, `maze` `30` SOR iter, `streaming` `20` SOR iter, `memory`); upscaled field render |
| `electrostatic` | Fixed `128x96` grid (`GW = 128`, `GH = 96`) | SOR relaxation |
| `celauto` | Fixed `140x100` grid (`GW = 140`, `GH = 100`) | Up to 32 steps per frame |
| `blackhole` | Render grid width capped at 220, height capped at 400 | Scaled to output resolution |
| `raymarch3d` | Render grid capped at 180 on each axis | `detail_steps` clamped to `16..96` |
| `wave` | Solves at simulation `width x height` | CFL substepping, `max_courant = 0.45`, substeps clamped to 64 |
| `erosion` | Solves at simulation `width x height` | `droplets_per_frame` clamped to `1..256` |
| `chladni` | Solves at simulation `width x height` | Eigenmode index `m` capped at 14 |
| `traffic` | Fixed ring `ROAD_LEN` cells per lane | Multi-lane Nagel-Schreckenberg CA |
| `epidemic`, `falling_sand`, `dla` | Grid dimensions derived from canvas size via `grid_dims` | Resampled to output on render |
| `fourier_optics` | Fixed `64x64` complex grid | FFT recompute when dirty; upscaled field render |
| `shock_tube` | Fixed `N = 256` spatial cells + `192` history | Explicit solver; substeps up to 16 |
| `sine_gordon` | Fixed `N = 256` spatial cells + `192` history | Explicit solver; substeps up to 32 |
| `bloch` | Fixed `N = 256` spatial cells + `96` history | Lattice/quantum evolution; field render |
| `heat_flow` | Resolution `32..128` | Diffusive solver; up to 12 substeps |
| `quasicrystal` | Resolution `64` or `128` | Fold `3..14`, wave number `1..24` |
| `airfoil` | Resolution `64..256` | Flow solver + field render |
| `ocean_wave` | Field render resolution `32..320` | `WAVES = 12` wave spectrum |
| `porous_flow` | Fixed `64x64` grid | Darcy pressure/velocity + dye advection |
| `molecular_dynamics` | `16..400` particles | Pair forces + thermostat; drawlist |
| `plasma_pic` | `200..400` particles, `64`-cell field grid | Particle push/deposition; drawlist |
| `stochastic_resonance` | `120..300` particles | Double-well dynamics + trails; drawlist |
| `grav_wave` | Internal grid derived from height (`16..h/2`) | Binary inspiral + wave field |
| `bz_reaction` | Fixed `128x128` Oregonator grid (`16,384` cells) | Up to 4 substeps/frame; upscaled field render |
| `double_pendulum` | Drawlist (small RK4 state) | Up to 8 RK4 substeps/frame; trails drive primitive count |
| `kelvin_helmholtz` | Point vortices `O(N^2)`, up to `600` vortices | Velocity summation + trail segments; drawlist |
| `turing` | Fixed `128x128` grid (`16,384` cells) | Gierer-Meinhardt reaction-diffusion; 4 substeps/step; upscaled field render |
| `hopfield` | `N <= 100` neurons (`MAXN = 100`, `25..100`) | Drawlist; one random neuron update + `O(N^2)` energy/overlap recompute per step |
| `rayleigh_benard` | Fixed `96x64` grid (`6,144` cells) | SOR Poisson solve for streamfunction; upscaled field render |
| `rayleigh_taylor` | Fixed `96x64` grid (`6,144` cells) | SOR Poisson solve; upscaled field render |
| `ising_3d` | `L = 10` cubic lattice (`10^3 = 1,000` spins) | `sweeps` `1..10` (default `4`); drawlist `1,000` circles |
| `lotka_volterra` | Drawlist (small 2D RK4 state) | `8` RK4 substeps/step (`h <= 0.02`); trail up to `2,000` segments |
| `chua_circuit` | Drawlist (small 3D RK4 state) | `12` RK4 substeps/step (`h <= 0.01`); `trail_length` `50..2000` (default `800`) segments |
| `rossler_attractor` | Drawlist (small 3D RK4 state) | `12` RK4 substeps/step; trail/marker segments drive drawlist emission |
| `coupled_pendulums` | `N <= 48` pendulum chain (`count` `8..48`, default `24`) | `4` semi-implicit Euler substeps/step; per-substep `acc` `Vec<f64>` allocation; drawlist |
| `izhikevich_network` | Fixed `N = 100` neurons | Spike routing `O(fired * N)` (up to `10,000` updates/step); 100 neurons + raster drawlist |
| `three_body` | Drawlist (`3` bodies) | `8` substeps/step; trails/markers drive primitive count |
| `fitzhugh_nagumo` | Fixed `96x96` two-field grid (`9,216` cells x 2 fields) | FitzHugh-Nagumo reaction-diffusion; upscaled field render |
| `mandelbulb` | Internal raymarch grid `160x120` (`19,200` rays) | Per-pixel fractal raymarch; upscaled field render |

## 4. Spatial Acceleration, Numerics, and Heavy-Sim Bottlenecks

- **N-body (`nbody`)**: `N <= 32` uses exact pairwise direct sum `O(N^2)`. For `N > 32`, a 2D quadtree over the body bounding box is built in a flat `Vec` arena, subtree mass and center of mass are aggregated, and each body traverses the tree using `w^2 < theta^2 * r^2` (default `theta = 0.55`). Integration uses kick-drift-kick symplectic leapfrog; total energy is recomputed every 6 steps. Cost shifts from tree build to traversal as `theta` decreases.
- **Seismic (`seismic`)**: 2D P-SV velocity-stress staggered-grid FDTD at `width x height`. Per step, `total_dt_req = dt_arg.clamp(0, 0.05) * time_scale`, `cfl = 0.55 / (vp_max * sqrt(2))`, `sub_dt = self.dt.clamp(0.0001, 0.01).min(cfl)`, and `n_sub = ceil(total_dt_req / sub_dt).clamp(1, 8)`. Each substep runs velocity, normal-stress, shear-stress, free-surface, and sponge-damping passes over the full grid; `update_diagnostics()` scans the full grid once per `step()`. Default `earthquake` parameters (`dt = 0.002`, `vp = 140`, `layer_contrast = 1.7`, `time_scale = 1.0`, `1/60` frame `dt`) hit the `8`-substep clamp. **Expected bottleneck**: step time and render scale linearly with `width * height * n_sub`; at `640x480` with 8 substeps this is ~41 full-grid passes (~12.6M cell visits/frame, analytical estimate), making it one of the heaviest native/WASM step workloads, plus a double scan in `render_field` and full-frame RGBA upload. Reducing `time_scale`, `vp`, or `layer_contrast` lowers substep count.
- **MHD (`mhd`)**: Fixed `64x64` 2D incompressible MHD in vorticity-flux form. `step()` chooses `n = ceil(total / hmax).clamp(1, 8)` and runs `rk2_step`. Each `rk2_step` calls `rhs` twice; each `rhs` calls `solve_poisson` twice; each `solve_poisson` performs a forward and inverse `fft2d` — up to 8 2D FFTs per substep, up to 64 per step, plus 4 in `refresh()` (~68 2D FFTs/step worst case). Hot paths allocate `Vec`s repeatedly (`solve_poisson`, `rhs`, `rk2_step`). `render_field` allocates `vec![0.0f32; w*h]`, bilinearly samples `64x64` to output, and calls `write_field`. **Expected bottleneck**: FFT count and allocator churn in step; full-output bilinear render and browser RGBA upload in render. Lowering `time_scale`/`dt` reduces substeps.
- **GPE (`gpe`)**: Fixed `64x64` split-step Fourier with 4 `fft2d` calls per step, `potential_step` with `sin_cos`/`exp` per cell, and `update_diagnostics()` every step including `trap_potential` (`sqrt`/`powi`/`exp`) and `count_vortices()` with up to 4 `atan2` per above-threshold cell (~16k `atan2` calls/step worst case). `render_field` resamples `64x64` to output and writes RGBA. **Expected bottleneck**: transcendental math (`sin_cos`, `atan2`, `sqrt`, `powi`) plus FFTs in step; full-output render/upload in browser; WASM math implementations can amplify transcendental cost.
- **Percolation (`percolation`)**: Fixed `96x96` lattice (`9,216` cells), drawlist mode. `site`/`bond` steps are near-zero; `invasion` does up to 256 `invade_one()` per step with `O(frontier)` scans (`frontier.contains`) plus union-find `relabel()`; `sweep` periodically regenerates/relabels. `render_drawlist` emits one circle per occupied cell, up to two segments per occupied cell, and legend lines (up to ~27.6k primitives at `p = 1`). **Expected bottleneck**: browser JS loop formatting `rgba(...)` strings and building/stroking/filling `Path2D` buckets (color/alpha diversity from per-cluster HSV), not native stepping in default modes.
- **Cahn-Hilliard (`cahn_hilliard`)**: Fixed `64x64` periodic grid. `advance()` runs two forward `fft2d` calls plus one inverse (`3` FFTs/step). `metrics()` computes free energy/interface length/mean and `domain_count()` flood fill over 4,096 cells; `primary_metric()` calls `stats()` again. `render_field` upscales `64x64` to output (nearest neighbor); `mu` view adds `compute_mu()` 5-point stencil. **Expected bottleneck**: 3 FFTs/step, full-output render/upload, and metrics/domain flood fill when UI polls (160 ms throttle) or `report`/`validate` run.
- **FFT simulations (`quantum`, `gpe`, `mhd`, `cahn_hilliard`)**: `math::fft` provides radix-2 Cooley-Tukey `fft1d` and `fft2d`. `quantum` (`128x128`) performs half-step potential phase, forward 2D FFT, kinetic phase (`sin_cos()` per cell), inverse 2D FFT, half-step potential phase, and a spectral kinetic-energy pass each step (`O(N^2 log N)` + `O(N^2)`). `gpe` (`64x64`) uses split-step Fourier with 4 FFTs/step. `mhd` (`64x64`) runs RK2 spectral Poisson solves (up to ~68 FFTs/step). `cahn_hilliard` (`64x64`) runs 3 FFTs/step. `aether-cli convergence` benchmarks `fft1d` round-trip sizes `256..16384` for native-vs-WASM scaling checks.
- **SPH (`sph`)**: Spatial hash grid with cell size `h_rad.max(4.0)`; neighbor pairs are collected by scanning the 3x3 surrounding cells before Poly6 density, Spiky pressure, and viscosity kernels. Particle speed is capped at 900.
- **Boids (`boids`)**: Vision-radius neighbor checks scale quadratically with the configured boid count (`40..600`) unless counts and trail lengths are reduced.
- **Hard disks (`hard_disks`)**: Elastic disk-disk collision checks are pairwise `O(N^2)` per step.
- **Cloth (`cloth`) / Elastic beam (`elastic_beam`)**: Verlet/spring constraint passes multiply spring count (`structural + shear + bend`); cost multiplies with constraint iterations; tearing reduces active springs.
- **Wave (`wave`)**: Explicit finite-difference stencil with CFL-limited substepping (`n_sub = raw_steps.clamp(1, 64)`).
- **Reaction / Lenia / Physarum**: Fixed or capped 2D grids with toroidal or bounded stencils; `reaction` and `lenia` multiply cost by their per-frame substep count.
- **Slime mold (`slime_mold`)**: Field-mode Physarum solver with fixed internal grids and four `behavior_mode` options (`foraging`, `maze`, `streaming`, `memory`; five presets `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`). **Foraging / Memory**: `160x120` trail grid (`N_CELLS = 19,200`), default `3,500` agents (`500..8000`). Each step allocates a `Vec<f64>` `rands` of length `n`, evaluates 3 sensor samples (plus move heading) with up to 8 scalar `cos`/`sin` calls per agent (~28k/step at default) and `rem_euclid` wrapping, deposits trails, runs a full `19,200`-cell toroidal diffusion/decay pass with buffer swap, and (for `foraging`/`memory`) calls `update_foraging_metrics()` scanning all `19,200` cells twice per step (`memory` also averages `hab`). **Maze**: `48x32` grid (`MN = 1,536`), braided DFS maze (~35% interior walls removed); each step runs `30` SOR iterations (`omega = 1.5`) over open-node adjacency lists, computes edge flows, updates conductance with per-edge `powf(gamma)`, and runs `maze_bfs` (allocating `vec![-1i32; MN]` and `VecDeque`). **Streaming**: `16x12` grid (`SN = 192`, `356` edges); each step allocates `src`/`c` (`r.powi(4)` per edge), runs `20` SOR iterations (`omega = 1.4`), clones `phi` for Kuramoto `sin` coupling, and computes sync order with `cos`/`sin`. **Render**: all modes use `render_field` (field mode, `copper` default colormap); `render_buf` is resized to full output `w * h`, nearest-neighbor upscaled from the fixed internal grid (`160x120` trails in foraging/memory, `48x32` nodes in maze, or 9-point edge splat into `160x120` in streaming), and converted via `write_field` over every output pixel. **Expected bottleneck** (analytical estimate, not measured): `foraging`/`memory` step cost scales linearly with `agents` (trig + `rem_euclid` + `rands` Vec allocation) plus fixed `19,200`-cell diffusion and double metrics scan per step; `maze` scales with `30` SOR iterations + `powf` + BFS; `streaming` is small in native step cost (192 nodes / 356 edges) though `render_field` does 9-point edge splatting; browser render/browser cost scales with output pixels (`w * h`) RGBA conversion and `ImageData` upload, not internal grid size.
- **Turing (`turing`)**: Field mode on a fixed `128x128` grid (`16,384` cells) running Gierer-Meinhardt activator/inhibitor reaction-diffusion with `4` substeps per step. Each substep evaluates toroidal 4-neighbor Laplacians and reaction terms for both fields over all `16,384` cells and swaps double buffers. `render_field` resizes `field` to `w * h`, nearest-neighbor resamples the fixed grid, and calls `write_field` (`viridis` default). **Expected bottleneck**: `cells * substeps` stencil/reaction work in step; full-output resampling and RGBA upload in browser render.
- **Hopfield (`hopfield`)**: Drawlist mode with `N <= 100` neurons (`MAXN = 100`, `neurons` `25..100`, `k x k` grid `k = 5..10`). Each step selects one random neuron and sums its `O(N)` weighted inputs, then calls `compute()`, which recomputes energy (`O(N^2)` double loop over `weights`) and overlap (`O(N)`) every step; `render_drawlist` emits `N` circles. **Expected bottleneck**: `O(N^2)` energy recomputation per step at `N = 100` (`10,000` weight accesses), plus per-circle `rgba(...)`/`Path2D` bucketing in the browser; small native workload.
- **Rayleigh-Benard (`rayleigh_benard`)**: Field mode on a fixed `96x64` grid (`6,144` cells) solving 2D Boussinesq convection (`temp`, `vort`, streamfunction `psi`). Each step updates interior vorticity/temperature cells with Laplacian/buoyancy stencils, applies hot-bottom/cold-top and side boundary conditions, and runs an SOR Poisson solve for the streamfunction (`O(cells * SOR iterations)`); `metrics()` scans the grid for max speed and kinetic energy. `render_field` nearest-neighbor resamples the `96x64` field to `w * h` and writes RGBA (`inferno` default). **Expected bottleneck**: SOR Poisson iterations dominate step cost; render scales with output pixels (`w * h`) and browser upload.
- **Rayleigh-Taylor (`rayleigh_taylor`)**: Field mode on a fixed `96x64` grid (`6,144` cells) with an SOR Poisson solve and upscaled field render. **Expected bottleneck** (analytical estimate, not measured): SOR Poisson iterations plus per-cell stencil passes dominate step cost (`O(cells * SOR iterations)`); `render_field` resamples `96x64` to `w * h` and writes RGBA, so browser cost scales with output pixels (`w * h`) and `ImageData` upload.
- **3D Ising (`ising_3d`)**: Drawlist mode on a `L = 10` cubic lattice (`10^3 = 1,000` spins). Each step runs `sweeps` (`1..10`, default `4`) Metropolis sweeps of `1,000` spin proposals, each summing 6 neighbors and evaluating an `exp` acceptance test, followed by `compute()` scanning all `1,000` spins with 6 neighbors each for magnetization/energy. `render_drawlist` projects all `1,000` spins into rotated circles. **Expected bottleneck**: `1,000 * sweeps` proposals with `exp` plus `compute()` per step; browser drawlist cost scales with `1,000` emitted circles (`7` floats each) and style bucketing.
- **Double pendulum (`double_pendulum`)**: RK4 integration with up to 8 substeps per frame; the state is small, so native step cost is dominated by small RK4 passes while trail segments drive drawlist emission and browser `Path2D` bucketing.
- **Lotka-Volterra (`lotka_volterra`)**: Drawlist mode with a 2D RK4 predator-prey ODE. Each step runs `8` fixed RK4 substeps (`h = (dt * time_scale * 2 / 8).min(0.02)`, 4 `deriv` evaluations each) and appends to a trail capped at `2,000` points plus `300`-sample history buffers; `render_drawlist` emits axes, trail segments, and a phase-space marker. **Expected bottleneck (analytical estimate, not measured)**: native step is tiny (fixed `32` `deriv` calls); browser drawlist cost scales with up to `~2,000` trail segments and `Path2D` bucketing.
- **Chua circuit (`chua_circuit`)**: Drawlist mode with a 3D RK4 ODE and piecewise-linear diode (`abs()`). Each step runs `12` fixed RK4 substeps (`h = (dt * time_scale * 3 / 12).min(0.01)`, 4 `deriv` calls each = `48`/step) and appends to a trail capped at `trail_length` (`50..2000`, default `800`). `render_drawlist` projects the 3D trail with `cos`/`sin` rotation to segments plus a marker. **Expected bottleneck**: tiny native step (`48` `deriv` calls); browser drawlist scales with `trail_length` segments (`~800` default) and per-segment `rgba(...)`/`Path2D` bucketing.
- **Rössler attractor (`rossler_attractor`)**: Drawlist mode with a 3D RK4 ODE integrated with `12` fixed substeps per step (`4` RK4 stages per substep, `48` derivative evaluations/step; analytical estimate, not measured). Trail/marker segments drive `render_drawlist` emission. **Expected bottleneck**: tiny native step (fixed small ODE state); browser drawlist cost scales with emitted trail segments and per-segment `rgba(...)`/`Path2D` style bucketing.
- **Coupled pendulums (`coupled_pendulums`)**: Drawlist mode with `N <= 48` pendulums (`count` `8..48`, default `24`). Each step runs `4` semi-implicit Euler substeps (`h = (dt * time_scale / 4).min(0.01)`), evaluating `sin(theta)` and neighbor springs for all `N` pendulums and allocating `vec![0.0f64; n]` `acc` per substep. **Expected bottleneck**: linear in `N` (`<= 48`) with `4 * N` `sin` calls per step plus per-substep heap allocation; browser drawlist scales with the `N` chain links/pendulums and emitted primitives.
- **Izhikevich network (`izhikevich_network`)**: Drawlist mode with a fixed `100`-neuron Izhikevich network (`N = 100`). Each step updates all `100` neurons with RNG noise and a `0.5`-step quadratic membrane/synaptic update, allocates `vec![false; n]` `spiked`, and for every firing neuron loops over all `N` targets (`O(fired * N)`, up to `10,000` updates/step if all fire), followed by `O(N)` firing-rate/mean-voltage/sync metrics. `render_drawlist` emits voltage traces plus a spike raster. **Expected bottleneck**: `O(N)` base update plus `O(fired * N)` spike-routing bursts on synchronous presets; browser drawlist scales with `100` neurons plus raster/trace primitives and `Path2D` style bucketing.
- **Three-body (`three_body`)**: Drawlist mode with `3` bodies integrated using `8` substeps per step. **Expected bottleneck (analytical estimate, not measured)**: native step cost is tiny (fixed `3`-body pairwise forces x `8` substeps); trails/markers drive drawlist emission, so browser cost scales with trail length and `Path2D` style bucketing.
- **FitzHugh-Nagumo (`fitzhugh_nagumo`)**: Field mode on a fixed `96x96` two-field grid (`9,216` cells x 2 fields). **Expected bottleneck (analytical estimate, not measured)**: step cost scales linearly with `cells` and field count for stencil/reaction updates; `render_field` upscales `96x96` to `w * h` and writes RGBA, so browser cost scales with output pixels and `ImageData` upload.
- **Mandelbulb (`mandelbulb`)**: Field mode with per-pixel 3D fractal raymarching on an internal `160x120` grid (`19,200` rays). **Expected bottleneck (analytical estimate, not measured)**: CPU-bound per-ray fractal iteration/transcendental math dominates step/render; the `160x120` field is upscaled to output, so browser upload scales with output pixels (`w * h`).
- **BZ reaction (`bz_reaction`)**: fixed `128x128` Oregonator reaction-diffusion grid (`16,384` cells) with up to 4 substeps per frame; expected step cost scales with `cells * substeps` plus per-cell nonlinear reaction evaluations, and `render_field` upscales to output and writes RGBA.
- **Kelvin-Helmholtz (`kelvin_helmholtz`)**: `O(N^2)` point-vortex velocity summation up to `600` vortices (analytical estimate: ≈180k unordered pairs / ~360k directed interactions per step at max count) plus trail emission; lowering vortex count or trail length cuts both step and drawlist cost.
- **Molecular dynamics (`molecular_dynamics`)**: `16..400` particles, pair forces/neighbor loops, thermostat updates, and drawlist emission; high counts increase both step and drawlist cost.
- **Plasma PIC (`plasma_pic`)**: `200..400` particles on a fixed `64`-cell grid; particle push/deposition plus drawlist emission.
- **Fourier optics (`fourier_optics`)**: Fixed `64x64` complex grid; FFT recompute when dirty, then upscaled field render.
- **Shock tube / Sine-Gordon / Bloch**: Fixed `N = 256` spatial cells with history buffers (`192`/`192`/`96`), explicit substeps up to `16`/`32`; render maps field + history to output.
- **Quasicrystal / Airfoil / Ocean wave / Heat flow / Porous flow**: Resolution-controlled or fixed-grid solvers; field render scales with output pixels (`quasicrystal` `64`/`128`, `airfoil` `64..256`, `ocean_wave` `32..320`, `heat_flow` `32..128`, `porous_flow` `64x64`).
- **Drawlist ensembles (`magnetic_pendulum`, `stochastic_resonance`, `heat_engine`, `relativity`)**: Cost scales with emitted circles/segments/particles/trails and browser `Path2D` bucketing.

## 5. Profiling and Validation Commands

Always build `aether-cli` in release mode (`cargo build --release -p aether-cli`) before measuring:

```powershell
# Single pass across all registered simulations at 640x480, seed 1337, 60 steps
.\target\release\aether-cli.exe bench 60

# Multi-repeat timing suite: 3 repeats, min / median / mean msPerStep, renderMs, renderMode, outputBufferBytes
.\target\release\aether-cli.exe bench-suite 60

# Numerical convergence and simulation invariant studies: RK4 order, Velocity Verlet drift,
# FFT round-trip & scaling, figure-8 drift, plus soliton/em_wave/hydrogen/brownian/seismic/
# percolation/gpe/molecular_dynamics/plasma_pic/cahn_hilliard/... conservation studies
.\target\release\aether-cli.exe convergence

# Smoke checks across all registered simulations (320x240/20 steps for validate; 480x360/15 steps for check-all)
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe check-all
.\target\release\aether-cli.exe fuzz 8

# Single-simulation metrics at explicit steps/dt/resolution/preset (CSV default; --format json)
.\target\release\aether-cli.exe metrics nbody --steps 600 --preset figure_eight --format json
.\target\release\aether-cli.exe metrics seismic --steps 60 --width 640 --height 480 --format json
.\target\release\aether-cli.exe metrics mhd --steps 60 --format json
.\target\release\aether-cli.exe metrics gpe --steps 120 --preset vortex_lattice --format json
.\target\release\aether-cli.exe metrics percolation --steps 60 --format json
.\target\release\aether-cli.exe metrics cahn_hilliard --steps 120 --preset spinodal --format json
.\target\release\aether-cli.exe metrics slime_mold --steps 60 --preset foraging_network --format json
.\target\release\aether-cli.exe metrics slime_mold --steps 120 --preset maze --format json
.\target\release\aether-cli.exe metrics slime_mold --steps 120 --preset shuttle --format json

# Preset sweep with metrics and energy/norm extraction (30 steps, 640x480)
.\target\release\aether-cli.exe report bench_report.json

# Render gallery and single field frame export
.\target\release\aether-cli.exe gallery gallery
.\target\release\aether-cli.exe render fluid 120 fluid.ppm

# Single simulation run at 800x600 (default 120 steps, optional preset, copper colormap)
.\target\release\aether-cli.exe run nbody 120 figure_eight
.\target\release\aether-cli.exe run slime_mold 120 foraging_network

# List registered simulations or dump metadata JSON
.\target\release\aether-cli.exe list
.\target\release\aether-cli.exe meta
```

- `bench [steps]` times `steps` calls to `engine.step(1.0 / 60.0)` and one `engine.render(colormap_name(0))` (`viridis`) with `std::time::Instant` and prints JSON plus a table.
- `bench-suite [steps]` repeats runs per simulation (`repeats = 3`) and reports `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs` (median), `renderMode`, and `outputBufferBytes`.
- `convergence` measures observed RK4 order on a harmonic oscillator, Velocity Verlet max/final energy drift and order, FFT round-trip error and `ns/(N log N)` scaling for sizes 256..16384, N-body figure-8 energy drift over 600 steps, and simulation-specific studies (`soliton`, `em_wave`, `hydrogen`, `brownian`, `crystal_growth`, `seismic`, `rigid_body`, `percolation`, `gpe`, `elastic_beam`, `spin_wave`, `molecular_dynamics`, `plasma_pic`, `quasicrystal`, `airfoil`, `shock_tube`, `heat_flow`, `stochastic_resonance`, `grav_wave`, `cahn_hilliard`, `sine_gordon`, `bloch`, `ocean_wave`, `porous_flow`, `heat_engine`, `relativity`).
- `validate` / `check-all` / `fuzz` verify buffers and finite metrics across all registered simulations.
- `metrics <sim_id> [--steps N] [--dt D] [--format csv|json] [--width W] [--height H] [--preset ID]` prints per-simulation metrics for targeted conservation checks (defaults: 120 steps, `dt = 1/60`, 800x600, seed 1337, CSV).
- Native timings cover Rust step and render work only. Browser frame time additionally includes WASM glue, JS typed-array views, `ImageData` upload, `putImageData`, `drawImage`, `Path2D` construction, Canvas2D stroke/fill calls, metrics JSON polling (`TextDecoder` + `JSON.parse` at 160 ms throttle), and compositing.

## 6. Known Limits

- A single global `Mutex<AetherEngine>` means one active simulation per WASM instance; there is no multi-threaded stepping, SIMD, or WebGL/GPU backend.
- DrawList rendering degrades with long trails and high body/particle counts: `web/app.js` formats `rgba(...)` strings per primitive and builds `Path2D` buckets per frame, so JS loop, string, Map/Path2D, and Canvas2D stroke/fill costs can dominate even when native `msPerStep` is small. `percolation` is the clearest example (up to ~27.6k primitives on a fixed `96x96` lattice).
- Field rendering pays `O(width * height)` RGBA conversion plus an `ImageData` upload each frame; per-pixel simulations (`blackhole`, `raymarch3d`, `mandelbulb`) are CPU-bound and rely on internal resolution caps (`<= 220x400`, `<= 180` per axis, and `160x120` respectively) to stay interactive. `seismic` is not internally capped below the canvas size and scales with `width * height * n_sub`.
- Fixed-grid spectral simulations (`mhd`, `gpe`, `cahn_hilliard`, `quantum`, `fourier_optics`) have small internal grids but still pay full-output upscaling and RGBA upload in `render_field`; `mhd` additionally performs up to ~68 2D FFTs/step with repeated heap allocations, `gpe` has heavy transcendental diagnostics (`sin_cos`, `atan2`, `sqrt`, `powi`), and `cahn_hilliard` runs a domain flood fill when metrics are polled. `slime_mold` has fixed internal grids (`160x120` trails, `48x32` maze, `16x12` streaming) but its `foraging`/`memory` modes combine `3,500` agent trig/`rem_euclid` updates with `19,200`-cell diffusion and double metrics scans per step, and `render_field` still resamples and writes every output pixel (`w * h`). `turing` (`128x128`, 4 substeps), `rayleigh_benard`, and `rayleigh_taylor` (`96x64` with an SOR Poisson solve) also use fixed internal grids with full-output upscaling, while `hopfield` (`N <= 100` circles) and `ising_3d` (`1,000` circles) are drawlist simulations; `izhikevich_network` also uses drawlist mode (`100` neurons plus spike raster primitives); `fitzhugh_nagumo` uses a fixed `96x96` two-field grid with full-output upscaling; and `three_body` uses drawlist mode (`3` bodies, `8` substeps/step, trails/markers).
- Scalar transcendental calls (`sin_cos`, `exp`, `sqrt`, `atan2`) in `quantum`, `gpe`, `raymarch3d`, `blackhole`, `seismic`, and particle integrators dominate hot loops and may behave differently in WASM vs native builds.
- Step-time spikes can occur in `sandpile` during large cascading avalanches, in `wave` at high wave speeds (CFL substeps), in `seismic` at high `time_scale`/`vp`/`layer_contrast` (up to 8 CFL substeps per frame over `width x height`), in `percolation` in `invasion`/`sweep` modes, in `mhd` at high substep counts, in `reaction`/`lenia`/`bz_reaction` at high substep settings, in `double_pendulum` and `three_body` when hitting 8 substeps/frame, in `coupled_pendulums` at `count = 48` with per-substep `acc` allocation, in `izhikevich_network` during synchronous firing bursts (`O(fired * N)` spike routing), in `ising_3d` at high `sweeps` (`1..10`, default `4`), and in `slime_mold` at high `agents` (`500..8000` in `foraging`/`memory`, combined with `time_scale`).
- Quadratic `O(N^2)` scaling remains in `boids`, `hard_disks`, and `kelvin_helmholtz` (up to `600` point vortices), and in `hopfield`'s per-step energy recomputation (`N <= 100`); `izhikevich_network` spike routing scales as `O(fired * N)` (up to `10,000` updates/step at `N = 100`); Barnes-Hut `nbody` cost shifts from tree build to traversal as `theta` decreases; `molecular_dynamics` and `plasma_pic` scale with particle count.
- Determinism is guaranteed per target and build profile; native `x86_64` and `wasm32-unknown-unknown` can differ in last-bit floating-point results due to FMA contraction and transcendental implementations.
- Metadata stubs (`phonon_lattice`, `phyllotaxis`, `precession`, `spiral_galaxy`) have no stepping or rendering work; `mhd`, `fourier_optics`, and `magnetic_pendulum` are now active and should be benchmarked like other simulations.
- Do not publish fabricated timings; record hardware, OS, Rust version, resolution, seed, preset, step count, browser/DPR, and whether metrics/plot UI is active alongside any measured table.
