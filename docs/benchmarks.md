# Aether Benchmarks & Validation

This document describes how Aether measures simulation step cost, render cost, conservation invariants, and determinism across all **85 registered simulations** (active implementations plus metadata stubs; run `aether-cli list` for the live registry), and how to record results without conflating native engine timings with browser frame time or WASM render cost.

No measured numbers are fabricated here. All timing tables use `TBD` placeholders; fill them from actual CLI and browser output on your machine. Complexity notes and expected bottlenecks below are analytical **methodology/estimates**, not measured results.

Metadata stubs currently registered with `Pending implementation` perform no stepping or rendering work: `phonon_lattice`, `phyllotaxis`, `precession`, and `spiral_galaxy`. Previously stubbed `mhd`, `fourier_optics`, and `magnetic_pendulum` are now active implementations (`mhd` and `fourier_optics` are field-mode; `magnetic_pendulum` is drawlist-mode).

## 1. Methodology

### Step time (`simMs`, `msPerStep`)

- `aether-cli bench [steps]` creates each registered simulation at `640x480` with seed `1337` and default constructor parameters, then times `steps` calls (default `60`) to `engine.step(1.0 / 60.0)` using `std::time::Instant`. It reports total `simMs` and `msPerStep`. It does not call `reset()` explicitly; each simulation's constructor initializes its default state.
- `aether-cli bench-suite [steps]` runs the same workload for `3` independent fresh-engine repeats per simulation (default `60` steps, `640x480`, seed `1337`) and reports `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs` (median across repeats), `renderMode`, and `outputBufferBytes`. Use `bench-suite` for published numbers because the first steps include one-time allocations and cold caches.
- `aether-cli run <sim_id> [steps] [preset]` creates the simulation at `800x600` (seed `1337`, optional preset, default `120` steps), times the step loop, renders with `copper`, and reports `ms`, `msPerStep`, `renderMode`, and metrics JSON.

This measures native Rust simulation work only: force/grid updates, integrators, constraint passes, allocations, and internal bookkeeping.

- A 60 Hz frame budget is `16.67 ms`. Native step time is a lower bound on frame time; browser JS, metrics polling, WASM glue, and Canvas2D rasterization add overhead on top.
- Always benchmark a `--release` build and use the median of at least three runs (`bench-suite` automates 3 repeats).

### Render time (`renderMs`)

After the step loop, `bench` and `bench-suite` call `engine.render(colormap_name(0))` (`viridis`) once and time it; `run` uses `copper`, and `report` uses each simulation's `default_colormap`:

- **Field mode (`renderMode = 0`)**: Rust maps the simulation grid or scalar field to `width * height * 4` RGBA bytes in `pixel_buf` using the selected colormap (`write_field` / `write_field_rgba`). Cost scales with output pixel count plus per-simulation field extraction (for example, curl/speed/dye extraction in `fluid`, iteration coloring in `fractal`, peak scan plus velocity magnitude in `seismic`, density/phase in `gpe`, bilinear sampling of a fixed `64x64` MHD grid into the output resolution, resampling a fixed `64x64` `cahn_hilliard` grid, resampling the fixed `96x96` two-field `fitzhugh_nagumo` grid, tracing `mandelbulb` at its internal `160x120` raymarch grid, or nearest-neighbor resampling of the fixed `160x120` trail / `48x32` maze / `16x12` streaming grids in `slime_mold`). `outputBufferBytes` in `bench-suite` equals `pixel_len()` (`width * height * 4` for normal field renders).
- **DrawList mode (`renderMode = 1`)**: Rust clears and fills flat `f32` arrays for segments (`[x1, y1, x2, y2, r, g, b, a]`, 8 floats) and circles (`[x, y, radius, r, g, b, a]`, 7 floats) in screen pixel coordinates. Cost scales with the number of emitted primitives (bodies such as the 3-body `three_body` system, trail points, springs, boids, particles, rays, percolation cells/edges). `outputBufferBytes` equals `(segments_len() + circles_len()) * 4`.
- **Metadata stubs**: `phonon_lattice`, `phyllotaxis`, `precession`, and `spiral_galaxy` have no simulation stepping or drawing work, so their `msPerStep` and `renderMs` are near-zero placeholders and should not be treated as active simulation benchmarks.

`renderMs` excludes JS typed-array views, `ImageData` copy/upload, `putImageData`, `drawImage`, `Path2D` construction, and Canvas2D stroke/fill calls. In the browser, drawlist rendering can be much slower than Rust stepping because every primitive is formatted into an `rgba(...)` string and bucketed into `Path2D` objects before Canvas2D stroke/fill.

### Measuring browser frame time and WASM/UI render cost

Native `renderMs` is only the Rust-side render call. To measure real interactive frame cost (methodology, not a fixed constant):

1. **Build and load WASM**: build the WASM module in release mode (`cargo build --release --target wasm32-unknown-unknown -p aether-wasm`) and copy the artifact to `web/aether_core.wasm` (or serve the built file from the path `web/app.js` fetches). Time `aether_step(dt)` and `aether_render(colormapId)` separately via `performance.now()` around the WASM calls. Note `web/app.js` calls `aether_step(dt)` every animation frame with `dt = Math.min(0.05, (ts - lastTs) / 1000)` and clamps the simulation timestep; for benchmark comparability, also test a fixed `1/60` dt. Compare WASM step/render times against native `msPerStep` and `renderMs` to isolate WASM overhead (linear-memory bounds checks, single `Mutex<AetherEngine>` lock, allocator behavior, missing SIMD/threads).
2. **WASM field upload cost (`aether_render` returns `0`)**: time the JS path in `renderFrame()`: `aether_pixel_width/height/ptr/len`, creating a fresh `Uint8Array` view over `wasm.memory.buffer` (`memoryU8(ptr, len)` — must be recreated each frame because the buffer detaches when Rust grows memory), `imageData.data.set(...)`, `offCtx.putImageData(imageData, 0, 0)`, and `ctx.drawImage(offscreen, 0, 0, pw, ph, 0, 0, stageW, stageH)` with `ctx.imageSmoothingEnabled = true`. The offscreen canvas and `ImageData` are recreated only when `pw/ph` change.
3. **WASM drawlist cost (`aether_render` returns `1`)**: time `aether_background(scratchPtr)` plus `memoryF32(scratchPtr, 3)`, creating fresh `Float32Array` views over `aether_segments_ptr/len` and `aether_circles_ptr/len`, the per-segment loop that formats `rgba(...)` strings and buckets `Path2D` paths by style (`path.moveTo/lineTo`), the per-circle loop (`Math.max(0.5, radius)`, `path.moveTo/arc`), `ctx.stroke(path)` per segment bucket, and `ctx.fill(path)` per circle bucket under `ctx.globalCompositeOperation = "lighter"`. Style bucketing reduces Canvas2D draw calls compared with per-primitive paths, but string formatting, Map/Path2D allocation each frame, and per-bucket stroke/fill still scale with primitive count and color/alpha diversity.
4. **Total frame time**: measure the full `requestAnimationFrame` callback (or use Chrome DevTools Performance tracing) to attribute time across `aether_step`, `aether_render`, buffer view/upload or Path2D build+stroke/fill, metrics JSON polling (`updateMetrics(false)` is throttled to 160 ms and decodes `aether_metrics_ptr/len` with `TextDecoder` + `JSON.parse`, updating DOM metrics and the plot canvas), and browser compositing. Report median and 95th-percentile frame times over a steady-state window, along with stage CSS size (`stageW x stageH`, clamped to at least `200x200`), device pixel ratio (`web/app.js` caps it at `Math.min(window.devicePixelRatio || 1, 2)`), canvas backing size (`stageW * dpr x stageH * dpr`), simulation preset/parameters, colormap, and whether metrics/plot UI is active.

### Energy conservation drift

For Hamiltonian systems, conservation is tracked as relative drift from the initial total energy:

```text
drift_pct = (E(t) - E(0)) / |E(0)| * 100
```

- **N-body (`nbody`)**: total energy = kinetic + softened gravitational potential. `step()` recomputes energy every 6 steps and stores `drift_pct`. Kick-drift-kick symplectic leapfrog bounds long-term energy error, with drift scaling roughly as `dt^2` and depending on softening `epsilon`, Barnes-Hut opening angle `theta`, and close encounters. Unit tests require `< 2%` drift on `figure_eight` over 600 steps and `< 5%` on `solar_system` over 100 steps.
- **Double pendulum (`pendulum`)**: total mechanical energy under RK4 integration; unit tests require `< 1e-3` drift over 1000 steps. Increasing damping intentionally removes energy, so drift checks should use zero damping.
- **Plasma (`plasma`) and `plasma_pic`**: kinetic/field energy conservation in static magnetic field / plasma oscillation modes (`plasma_pic` also tracks momentum and field peak across `dt` sweeps in `convergence`).
- **Molecular dynamics (`molecular_dynamics`)**: total energy drift under NVE (`thermostat = "none"`) across `dt` values, plus temperature and pressure metrics.
- **Rigid body (`rigid_body`)**: energy drift and quaternion norm error across `time_scale` values on the `dzhanibekov` preset.
- **Other energy studies in `convergence`**: `soliton` amplitude/L2 norm drift, `em_wave` energy drift over CFL values, `elastic_beam` deflection/energy/curvature and buckling response, `spin_wave` total energy and `|s|` norm error, `shock_tube`, `heat_flow`, `grav_wave`, `sine_gordon`, `bloch`, `ocean_wave`, `porous_flow`, `heat_engine`, `relativity` conservation/invariant studies.

When recording drift, always include the preset, step count, `dt`, and any softening/coupling parameters. Changing `dt` or preset changes the baseline.

### Norm and conservation invariants

- **Quantum wave packet (`quantum`) and Bose-Einstein condensate (`gpe`)**: split-step Fourier evolution is unitary (up to configured dissipation), so total probability norm `N = sum(|psi|^2) * dx^2` should remain near 1.0. Unit and integration tests require norm drift `< 1e-4` over long runs for `quantum`, and `convergence` checks `gpe` norm drift across `dt` values on `vortex_lattice`; nonzero drift indicates boundary leakage, FFT scaling issues, or floating-point accumulation. Energy expectation drift under the harmonic trap is checked separately (`< 1e-2` relative in unit tests).
- **MHD (`mhd`)**: divergence-free magnetic field (`div B residual` near zero, unit test `< 1e-8`), finite and bounded magnetic/kinetic energies, and current/energy evolution across Orszag-Tang, current-sheet, Kelvin-Helmholtz, magnetosonic, and Taylor-Green presets.
- **Cahn-Hilliard (`cahn_hilliard`)**: mean composition is conserved (`|mean(t) - mean(0)|` within tolerance) while free energy decays and interface length grows on `spinodal`; `convergence` runs a conservation study over 60 steps.
- **Percolation (`percolation`)**: empty lattice has zero clusters and no spanning; full lattice has one cluster and spanning; occupancy above `p_c ~ 0.592746` produces a spanning cluster; `convergence` sweeps `occupancy` from `0` to `1`.
- **Abelian sandpile (`sandpile`)**: grains are conserved except when toppling at the boundary sink: `grains_added = sum(grid heights) + lost_grains`. After relaxation, every cell must be below `threshold` (default 4). The unit test checks `lost_grains == 0` and exact conservation for interior piles.
- **Lattice Boltzmann fluid (`fluid`)**: density mass conservation across non-solid cells and finite velocities over repeated steps.
- **Other checks**: wave field finiteness and bounded energy at `dt = 0.05` (CFL regression), seismic wave propagation speed and energy stability (`pFront >= sFront`), reaction-diffusion values bounded and changing from initial seed, `fitzhugh_nagumo` two-field excitability/boundedness, `three_body` bounded orbits/energy drift, `mandelbulb` finite field/boundedness, Ising low-temperature ordering and high-temperature disorder, cloth positions finite/bounded, boids bounded positions and order response, `hydrogen` energy/mean-radius errors across orbital presets, `brownian` MSD relative error, `crystal_growth` monotonic crystal fraction, `quasicrystal` rotational order and resolution convergence, `airfoil` symmetric zero-lift and resolution convergence, and `validate`/`check-all`/`fuzz` verify finite metrics and buffer invariants across all registered simulations.

### Determinism with seeds

`AetherEngine::create(id, width, height, seed)` passes the `seed` to the simulation constructor. On the same build, target, resolution, preset, parameter updates, and pointer event sequence, a fixed seed must reproduce identical metrics and output buffers:

- **Seed-dependent simulations**: for example `nbody` (galaxy/disk layouts), `wave` (initial phase shift), `pendulum` (sensitivity swarm initialization), `lorenz` (initial orbit sampling), `reaction` (initial spot placement), `plasma` (particle initialization and injection), `quantum` (global phase), `ising` (Monte Carlo sequence), `sandpile` (grain source choices), `boids` (initial positions and velocities), `seismic` (source offset), `mhd` (preset phase offset), `gpe` (quantum turbulence/vortex initialization), `cahn_hilliard` (initial noise/droplet placement), `percolation` (site/bond realization), `molecular_dynamics`, `plasma_pic`, `brownian`, `stochastic_resonance`, `heat_engine`, `relativity`, `slime_mold` (agent spawn angles, maze wall braiding, streaming phases/omegas), and `airfoil` (flow/preset initialization where seed is used).
- **Seed-independent or fixed-grid simulations**: for example `fluid`, `fractal`, `cloth`, and fixed-grid Fourier/spectral simulations (`quantum`/`gpe`/`mhd`/`cahn_hilliard` initial modes where the seed affects only phase/initialization). They are still deterministic for identical initial conditions, parameters, and pointer inputs.
- **Cross-target caveat**: native `x86_64` and `wasm32-unknown-unknown` builds can differ in last-bit floating-point results due to FMA contraction and transcendental implementations. Determinism guarantees apply per target and build profile; qualitative behavior and conservation invariants should hold on both.

## 2. Running Benchmarks and Checks

On Windows, add Cargo to `PATH` in the session first:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build --release -p aether-cli
```

Always benchmark the release binary (`.\target\release\aether-cli.exe`); debug builds are not representative.

### `aether-cli bench [steps]`

Benchmarks all registered simulations at `640x480`, seed `1337`, `dt = 1/60`, default 60 steps. Prints a JSON array with `sim`, `steps`, `simMs`, `msPerStep`, `renderMs`, and `renderMode`, plus a readable table.

```powershell
.\target\release\aether-cli.exe bench 60
```

JSON fields per entry:

```json
{"sim":"<id>","steps":60,"simMs":0.0,"msPerStep":0.0,"renderMs":0.0,"renderMode":0}
```

### `aether-cli bench-suite [steps]`

Runs each registered simulation for `repeats = 3` fresh-engine trials at `640x480`, seed `1337`, default `60` steps, and prints a JSON array with `sim`, `category`, `steps`, `repeats`, `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs` (median), `renderMode`, and `outputBufferBytes`.

```powershell
.\target\release\aether-cli.exe bench-suite 60
```

Use this for published timing tables: the median of three repeats reduces cold-cache and allocator noise compared with a single `bench` pass.

### `aether-cli convergence`

Runs numerical convergence and scaling diagnostics and prints both JSON and human-readable tables:

- **RK4 harmonic oscillator**: `omega = 1.0`, `t_end = 10.0`, `dt = [0.2, 0.1, 0.05, 0.025]`; reports error and observed order at each `dt` and mean observed order.
- **Velocity Verlet harmonic oscillator**: same `dt` sweep; reports `maxEnergyDrift`, `finalEnergyDrift`, observed order, mean order, and boundedness.
- **FFT round-trip**: sizes `256, 1024, 4096, 16384`, forward+inverse `fft1d`, best of 5 repeats (`65536 / n` iterations per repeat); reports `roundTripMaxError`, `ms`, `nsPerNLogN`, and `scalingRatio` relative to the previous size.
- **N-body figure-8 drift**: 600 steps at `800x600`, seed `1337`, preset `figure_eight`; samples `Energy Drift` and reports `maxDriftPct` and `finalDriftPct`.
- **Additional simulation studies**: `soliton` (`single_soliton` dt sweep), `em_wave` (`vacuum_pulse` CFL sweep), `hydrogen` (orbital presets: energy and mean-radius errors), `brownian` (`free_diffusion` MSD error), `crystal_growth` (`snowflake` monotonic fraction), `seismic` (5 presets, 20 steps at `160x120`, P/S front check), `rigid_body` (`dzhanibekov` time-scale sweep), `percolation` (occupancy sweep around `p_c`), `gpe` (`vortex_lattice` dt sweep norm drift), `elastic_beam` (presets and buckling), `spin_wave` (presets and `|s|` norm error), `molecular_dynamics` (`liquid`, 120 particles, `thermostat = none`, dt sweep), `plasma_pic` (`plasma_osc`, 256 particles, dt sweep), `quasicrystal` (presets and resolution convergence), `airfoil` (presets, symmetric zero-lift, resolution convergence), and 60-step `conservation_study` runs for `shock_tube`, `heat_flow`, `stochastic_resonance`, `grav_wave`, `cahn_hilliard`, `sine_gordon`, `bloch`, `ocean_wave`, `porous_flow`, `heat_engine`, and `relativity`.

```powershell
.\target\release\aether-cli.exe convergence
```

### `aether-cli validate` and `aether-cli check-all`

Smoke validation across all registered simulations:

- `validate` creates each engine at `320x240` (seed `1337`), calls `reset()`, steps 20 frames at `dt = 1/60`, renders with the simulation's default colormap, and checks buffer dimensions/alignment/finiteness and non-empty finite metrics. Prints `PASS`/`FAIL` per simulation plus a JSON summary and exits non-zero if any fails.
- `check-all` performs the same checks at `480x360` over 15 steps.

```powershell
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe check-all
```

### `aether-cli metrics <sim_id> [...]`

Runs a single simulation with explicit step count, time step, resolution, seed (`1337`), and optional preset, then prints its metrics as CSV (`key,value` per line, default) or JSON (`--format json`):

```powershell
.\target\release\aether-cli.exe metrics nbody --steps 600 --preset figure_eight
.\target\release\aether-cli.exe metrics quantum --steps 120 --dt 0.0166667 --format json
.\target\release\aether-cli.exe metrics seismic --steps 60 --width 640 --height 480 --format json
.\target\release\aether-cli.exe metrics mhd --steps 60 --format json
.\target\release\aether-cli.exe metrics gpe --steps 120 --preset vortex_lattice --format json
.\target\release\aether-cli.exe metrics percolation --steps 60 --format json
.\target\release\aether-cli.exe metrics cahn_hilliard --steps 120 --preset spinodal --format json
.\target\release\aether-cli.exe metrics slime_mold --steps 60 --preset foraging_network --format json
```

Flags and defaults:

- `--steps N` (default `120`)
- `--dt D` (default `1/60`)
- `--format csv|json` (default `csv`)
- `--width W`, `--height H` (default `800x600`)
- `--preset ID` (optional; applies preset before stepping)

JSON output shape:

```json
{"sim":"nbody","steps":120,"metrics":[["key","value"]],"plotValue":0.0}
```

Use `metrics` for reproducible conservation/norm checks (energy drift, norm, grain/composition conservation, `div B residual`) at a specific resolution and `dt` without relying on UI output.

### `aether-cli report [out.json]`

Runs all registered simulations across presets (default plus first preset if it is not `default`), collects metrics, energy/norm values, and timings (30 steps at `640x480`, seed `1337`, default colormap), writes a JSON report if an output path is given, and prints a summary.

```powershell
.\target\release\aether-cli.exe report report.json
```

### `aether-cli fuzz [seeds]`

Deterministic stress test across all registered simulations using an internal LCG to choose random valid parameter values (ranges, toggles, selects) and pointer events (`Down`, `Move`, `Up`, `Wheel`) at `160x120`, steps each configuration, renders, and verifies that emitted float buffers and metrics are finite. Prints a PASS/FAIL JSON summary and exits non-zero on failure (default `4` seeds).

```powershell
.\target\release\aether-cli.exe fuzz 8
```

### Targeted runs, renders, and tests

```powershell
# Single simulation timing + metrics JSON at 800x600, seed 1337
.\target\release\aether-cli.exe run nbody 120 figure_eight

# Export a field frame for visual inspection (P6 PPM; field simulations only)
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
.\target\release\aether-cli.exe render quantum 60 quantum.ppm double_slit 320 240 cyanotype

# Render gallery for all simulations (480x360, 45 steps)
.\target\release\aether-cli.exe gallery gallery

# List all registered simulations and categories, or dump metadata JSON
.\target\release\aether-cli.exe list
.\target\release\aether-cli.exe meta

# Full Rust test suite (unit tests, physics validation, property/fuzz tests)
cargo test --workspace
```

## 3. Result Recording Templates

Record the environment before running benchmarks: CPU model, RAM, OS version, `rustc --version`, build profile (`release`), resolution (`640x480` for `bench`/`bench-suite`), seed (`1337`), and step count.

### Timing table (`aether-cli bench` / `bench-suite`)

All values below are placeholders (`TBD`). Replace them with median values from actual runs; do not copy guessed numbers. `Render Mode` is reported by the CLI (`0` = field, `1` = drawlist); metadata stubs (`phonon_lattice`, `phyllotaxis`, `precession`, `spiral_galaxy`) have no active step/render workload. If `aether-cli list` reports a newer simulation, add its row using the mode and notes from `bench-suite`.

| Sim ID | Render Mode | Step ms (`medianMsPerStep`) | Render ms (`renderMs`) | Headroom in 16.67 ms | Notes |
| --- | --- | --- | --- | --- | --- |
| `nbody` | 1 (drawlist) | TBD | TBD | TBD | Barnes-Hut quadtree for `N > 32` (`theta` default 0.55); trails -> segments/circles |
| `fluid` | 0 (field) | TBD | TBD | TBD | D2Q9 lattice `nx=clamp(w/scale,32,200)`, `ny=clamp(h/scale,32,160)`; curl/speed/dye extraction |
| `wave` | 0 (field) | TBD | TBD | TBD | Solves at `width x height`; CFL substepping (`n_sub` clamp 1..64, `max_courant=0.45`) |
| `pendulum` | 1 (drawlist) | TBD | TBD | TBD | Small RK4 state; sensitivity swarm/trails drive drawlist |
| `lorenz` | 1 (drawlist) | TBD | TBD | TBD | RK4 + trail ring buffer; up to 600 trail points |
| `reaction` | 0 (field) | TBD | TBD | TBD | Aspect grid max dim 180; `steps_per_frame` clamp 1..12 |
| `plasma` | 1 (drawlist) | TBD | TBD | TBD | Particles + trails + field markers |
| `fractal` | 0 (field) | TBD | TBD | TBD | `max_iter * raster pixels`; zoom/iteration dependent |
| `quantum` | 0 (field) | TBD | TBD | TBD | Fixed `128x128` complex grid; two 2D FFTs + phase passes per step |
| `ising` | 0 (field) | TBD | TBD | TBD | Metropolis sweeps per step |
| `sandpile` | 0 (field) | TBD | TBD | TBD | Avalanche relaxation work (step-time spikes) |
| `cloth` | 1 (drawlist) | TBD | TBD | TBD | Verlet + structural/shear/bend spring constraints; mesh segments |
| `boids` | 1 (drawlist) | TBD | TBD | TBD | `O(N^2)` vision-radius neighbor checks (`40..600`) + trail segments |
| `kuramoto` | 1 (drawlist) | TBD | TBD | TBD | Phase oscillators + coupling checks; drawlist |
| `rayoptics` | 1 (drawlist) | TBD | TBD | TBD | Ray tracing + segment emission |
| `dla` | 0 (field) | TBD | TBD | TBD | DLA grid + random walkers; grid derived from canvas |
| `orbital3d` | 1 (drawlist) | TBD | TBD | TBD | Orbit integration + projected trails |
| `electrostatic` | 0 (field) | TBD | TBD | TBD | Fixed `128x96` grid; SOR relaxation |
| `sph` | 1 (drawlist) | TBD | TBD | TBD | Spatial hash 3x3 neighborhood + Poly6/Spiky/viscosity kernels; circles |
| `physarum` | 0 (field) | TBD | TBD | TBD | Fixed `160x120` trail grid; agents `200..12000` |
| `slime_mold` | 0 (field) | TBD | TBD | TBD | Fixed `160x120` trail grid + `3,500` agents (`500..8000`) foraging; `48x32` maze (`30` SOR iter); `16x12` streaming (`20` SOR iter); upscaled field render |
| `lenia` | 0 (field) | TBD | TBD | TBD | Aspect grid max dim 150; kernel radius `4..20`; substeps `0..8` |
| `blackhole` | 0 (field) | TBD | TBD | TBD | Per-pixel geodesic integration; internal render grid `<= 220x400` |
| `traffic` | 0 (field) | TBD | TBD | TBD | Multi-lane Nagel-Schreckenberg CA on fixed `ROAD_LEN` cells/lane |
| `epidemic` | 0 (field) | TBD | TBD | TBD | Grid CA + resampling |
| `galton` | 1 (drawlist) | TBD | TBD | TBD | Peg board + falling balls drawlist |
| `hard_disks` | 1 (drawlist) | TBD | TBD | TBD | Pairwise `O(N^2)` collisions + circles |
| `erosion` | 0 (field) | TBD | TBD | TBD | Droplets `1..256`/frame at `width x height` |
| `billiards` | 1 (drawlist) | TBD | TBD | TBD | Ball-ball/wall collisions + trails; up to 360 sections, 16 substeps |
| `chladni` | 0 (field) | TBD | TBD | TBD | Eigenmode evaluation at `width x height`; mode `m` capped at 14 |
| `raymarch3d` | 0 (field) | TBD | TBD | TBD | Capped `<= 180` per axis; `detail_steps` `16..96` |
| `falling_sand` | 0 (field) | TBD | TBD | TBD | Cellular sand grid + resampling |
| `wildfire` | 0 (field) | TBD | TBD | TBD | Fire-spread cellular field |
| `celauto` | 0 (field) | TBD | TBD | TBD | Fixed `140x100` grid; up to 32 steps/frame |
| `chaos_map` | 1 (drawlist) | TBD | TBD | TBD | Iterated map points/trails |
| `vortex` | 1 (drawlist) | TBD | TBD | TBD | Vortex particles + trails |
| `soliton` | 0 (field) | TBD | TBD | TBD | Nonlinear wave field (`N=256` + history strip) |
| `em_wave` | 0 (field) | TBD | TBD | TBD | Electromagnetic field update (`NX=400` + history) |
| `hydrogen` | 0 (field) | TBD | TBD | TBD | Atomic orbital field evaluation |
| `brownian` | 1 (drawlist) | TBD | TBD | TBD | Stochastic particles + trails |
| `crystal_growth` | 0 (field) | TBD | TBD | TBD | Growth front field (`GRID_N=140`) |
| `seismic` | 0 (field) | TBD | TBD | TBD | Staggered-grid FDTD at `width x height`; 9 grids; up to 8 CFL substeps/frame (**heavy**) |
| `rigid_body` | 1 (drawlist) | TBD | TBD | TBD | Rigid-body solver + polygon/segment drawlist |
| `percolation` | 1 (drawlist) | TBD | TBD | TBD | Fixed `96x96` lattice; up to ~27.6k drawlist primitives; invasion/sweep step spikes (**heavy UI**) |
| `gpe` | 0 (field) | TBD | TBD | TBD | Fixed `64x64`; 4 2D FFTs/step + `sin_cos`/`atan2` diagnostics (**heavy**) |
| `elastic_beam` | 1 (drawlist) | TBD | TBD | TBD | Beam mass-spring solver + segments |
| `magnetic_pendulum` | 1 (drawlist) | TBD | TBD | TBD | 3-magnet basin grid (432 circles) + trail; now active |
| `spin_wave` | 1 (drawlist) | TBD | TBD | TBD | Spin dynamics + drawlist |
| `mhd` | 0 (field) | TBD | TBD | TBD | Fixed `64x64` spectral MHD; RK2 up to 8 substeps -> up to ~68 2D FFTs/step + allocations (**heavy**) |
| `fourier_optics` | 0 (field) | TBD | TBD | TBD | Fixed `64x64` FFT recompute when dirty; upscaled field render |
| `molecular_dynamics` | 1 (drawlist) | TBD | TBD | TBD | `16..400` particles; thermostat; pair forces + circles/trails |
| `plasma_pic` | 1 (drawlist) | TBD | TBD | TBD | `200..400` particles, `64`-cell field grid; drawlist |
| `quasicrystal` | 0 (field) | TBD | TBD | TBD | Fold `3..14`, wave number `1..24`; resolution select (`64`/`128`) |
| `airfoil` | 0 (field) | TBD | TBD | TBD | Resolution `64..256`; flow solver + field render |
| `shock_tube` | 0 (field) | TBD | TBD | TBD | Fixed `N=256` spatial cells + `192` history; Riemann solver |
| `heat_flow` | 0 (field) | TBD | TBD | TBD | Diffusive solver; resolution `32..128`; up to 12 substeps |
| `stochastic_resonance` | 1 (drawlist) | TBD | TBD | TBD | `120..300` particles + trails; double-well dynamics |
| `grav_wave` | 0 (field) | TBD | TBD | TBD | Binary inspiral + wave field; internal grid derived from height |
| `cahn_hilliard` | 0 (field) | TBD | TBD | TBD | Fixed `64x64`; 3 2D FFTs/step + domain-count metrics (**heavy**) |
| `sine_gordon` | 0 (field) | TBD | TBD | TBD | Fixed `N=256` cells + `192` history; nonlinear wave solver |
| `bloch` | 0 (field) | TBD | TBD | TBD | Fixed `N=256` cells + `96` history; Bloch oscillation solver |
| `ocean_wave` | 0 (field) | TBD | TBD | TBD | `WAVES=12` spectrum; field render resolution `32..320` |
| `porous_flow` | 0 (field) | TBD | TBD | TBD | Fixed `64x64` grid; Darcy flow + dye advection |
| `heat_engine` | 1 (drawlist) | TBD | TBD | TBD | Carnot-cycle piston/heat-engine drawlist |
| `relativity` | 1 (drawlist) | TBD | TBD | TBD | Relativistic Doppler/aberration drawlist (`C=0.85`, `LIM=0.82`) |
| `double_pendulum` | 1 (drawlist) | TBD | TBD | TBD | RK4 with up to 8 substeps/frame; trails drive drawlist |
| `bz_reaction` | 0 (field) | TBD | TBD | TBD | Fixed `128x128` Oregonator grid; up to 4 substeps/frame |
| `kelvin_helmholtz` | 1 (drawlist) | TBD | TBD | TBD | `O(N^2)` point-vortex velocity summation up to `600` vortices + trails |
| `turing` | 0 (field) | TBD | TBD | TBD | Fixed `128x128` Gierer-Meinhardt grid (`16,384` cells); 4 substeps/step; upscaled field render |
| `hopfield` | 1 (drawlist) | TBD | TBD | TBD | `N <= 100` neurons (`25..100`, `MAXN = 100`); one random neuron update + `O(N^2)` energy/overlap recompute per step; `N` circles emitted |
| `rayleigh_benard` | 0 (field) | TBD | TBD | TBD | Fixed `96x64` grid (`6,144` cells); SOR Poisson solve for streamfunction; upscaled field render |
| `ising_3d` | 1 (drawlist) | TBD | TBD | TBD | `L = 10` cubic lattice (`10^3 = 1,000` spins); `sweeps` `1..10` (default `4`) Metropolis sweeps x `1,000` proposals per step + full energy/magnetization recompute; `1,000` circles emitted |
| `lotka_volterra` | 1 (drawlist) | TBD | TBD | TBD | RK4 ODE (`8` substeps/step, `h <= 0.02`); trail up to `2,000` phase-space segments + marker |
| `chua_circuit` | 1 (drawlist) | TBD | TBD | TBD | 3D RK4 ODE with `12` substeps/step (`h <= 0.01`, piecewise-linear `abs()`); `trail_length` `50..2000` (default `800`) segments |
| `coupled_pendulums` | 1 (drawlist) | TBD | TBD | TBD | `N <= 48` pendulum chain (`count` `8..48`, default `24`); `4` substeps/step with per-substep `acc` `Vec<f64>` allocation; chain drawlist |
| `izhikevich_network` | 1 (drawlist) | TBD | TBD | TBD | Fixed `100` neurons (`N = 100`) + spike raster/trace drawlist; spike routing `O(fired * N)` (up to `10,000` updates/step) + per-step `spiked` Vec allocation |
| `three_body` | 1 (drawlist) | TBD | TBD | TBD | 3-body gravitational solver; `8` substeps/step; trails/markers drive drawlist emission |
| `fitzhugh_nagumo` | 0 (field) | TBD | TBD | TBD | Fixed `96x96` two-field FitzHugh-Nagumo reaction-diffusion grid (`9,216` cells x 2 fields); upscaled field render |
| `mandelbulb` | 0 (field) | TBD | TBD | TBD | Per-pixel raymarch at internal `160x120` resolution (`19,200` rays); upscaled to output; CPU-bound estimate |
| `rossler_attractor` | 1 (drawlist) | TBD | TBD | TBD | 3D RK4 ODE with `12` substeps/step; trail/marker segments drive drawlist emission (estimate only) |
| `rayleigh_taylor` | 0 (field) | TBD | TBD | TBD | Fixed `96x64` grid (`6,144` cells); SOR Poisson solve; upscaled field render (estimate only) |
| `spiral_galaxy` | 1 (stub) | TBD | TBD | TBD | Metadata stub (`Pending implementation`) |
| `phyllotaxis` | 1 (stub) | TBD | TBD | TBD | Metadata stub (`Pending implementation`) |
| `phonon_lattice` | 1 (stub) | TBD | TBD | TBD | Metadata stub (`Pending implementation`) |
| `precession` | 1 (stub) | TBD | TBD | TBD | Metadata stub (`Pending implementation`) |

Environment record for the table above:

```text
Date:
CPU / RAM:
OS:
rustc --version:
Profile: release
Command: .\target\release\aether-cli.exe bench-suite <steps>
Trials (median of N): 3 (bench-suite default)
```

### Invariant and determinism table (`aether-cli report`, `validate`, `metrics`, `convergence`, `fuzz`)

`report`, `validate`, and `fuzz` run across all registered simulations; record representative conservation/determinism rows below and attach full JSON output if needed.

| Sim ID | Preset | Steps | Energy drift (%) | Norm / mass conservation | Determinism (same seed repeated) | Fuzz result |
| --- | --- | --- | --- | --- | --- | --- |
| `nbody` | TBD | TBD | TBD | TBD | TBD | TBD |
| `fluid` | TBD | TBD | n/a | TBD (mass) | TBD | TBD |
| `wave` | TBD | TBD | n/a | TBD (finite/bounded) | TBD | TBD |
| `pendulum` | TBD | TBD | TBD | n/a | TBD | TBD |
| `lorenz` | TBD | TBD | n/a | TBD (bounded orbit) | TBD | TBD |
| `reaction` | TBD | TBD | n/a | TBD (bounded `[0, 1.2]`) | TBD | TBD |
| `plasma` | TBD | TBD | TBD (static B) | n/a | TBD | TBD |
| `fractal` | TBD | TBD | n/a | n/a | TBD | TBD |
| `quantum` | TBD | TBD | TBD | TBD (norm drift `< 1e-4`) | TBD | TBD |
| `gpe` | TBD | TBD | TBD | TBD (norm drift) | TBD | TBD |
| `mhd` | TBD | TBD | TBD | TBD (`div B` residual, bounded energies) | TBD | TBD |
| `cahn_hilliard` | TBD | TBD | TBD (free energy decay) | TBD (mean composition conserved) | TBD | TBD |
| `percolation` | TBD | TBD | n/a | TBD (spanning above `p_c`, cluster counts) | TBD | TBD |
| `ising` | TBD | TBD | n/a | TBD (`|m|` vs `T`) | TBD | TBD |
| `ising_3d` | TBD | TBD | n/a | TBD (magnetization vs temperature, energy per spin) | TBD | TBD |
| `turing` | TBD | TBD | n/a | TBD (pattern contrast, activator mass) | TBD | TBD |
| `hopfield` | TBD | TBD | n/a | TBD (overlap, energy descent) | TBD | TBD |
| `rayleigh_benard` | TBD | TBD | n/a | TBD (Nusselt number, kinetic energy) | TBD | TBD |
| `rayleigh_taylor` | TBD | TBD | n/a | TBD (kinetic energy, mixing/interface) | TBD | TBD |
| `rossler_attractor` | TBD | TBD | n/a | TBD (bounded attractor orbit) | TBD | TBD |
| `sandpile` | TBD | TBD | n/a | TBD (`added = sum + lost`) | TBD | TBD |
| `seismic` | TBD | TBD | TBD (energy stability) | TBD (finite velocity/stress, P faster than S) | TBD | TBD |
| `molecular_dynamics` | TBD | TBD | TBD (NVE) | TBD (temperature/pressure finite) | TBD | TBD |
| `plasma_pic` | TBD | TBD | TBD | TBD (momentum, field peak) | TBD | TBD |
| `rigid_body` | TBD | TBD | TBD | TBD (quat norm error) | TBD | TBD |
| `cloth` | TBD | TBD | n/a | TBD (finite positions) | TBD | TBD |
| `boids` | TBD | TBD | n/a | TBD (finite, order) | TBD | TBD |
| `slime_mold` | TBD | TBD | n/a | TBD (trail mass, maze active veins/path length, sync order) | TBD | TBD |

## 4. What Limits Performance

### Field renders vs drawlist batching

- **Field mode (`renderMode = 0`)**: active simulations include `airfoil`, `blackhole`, `bloch`, `bz_reaction`, `cahn_hilliard`, `celauto`, `chladni`, `crystal_growth`, `dla`, `electrostatic`, `em_wave`, `epidemic`, `erosion`, `falling_sand`, `fitzhugh_nagumo`, `fluid`, `fourier_optics`, `fractal`, `gpe`, `grav_wave`, `heat_flow`, `hydrogen`, `ising`, `lenia`, `mandelbulb`, `mhd`, `ocean_wave`, `physarum`, `porous_flow`, `quantum`, `quasicrystal`, `rayleigh_benard`, `rayleigh_taylor`, `raymarch3d`, `reaction`, `sandpile`, `seismic`, `shock_tube`, `sine_gordon`, `slime_mold`, `soliton`, `traffic`, `turing`, `wave`, and `wildfire`.
  - Rust fills a single `width * height * 4` RGBA buffer (`pixel_buf`) through `write_field` and colormap lookup. Cost is `O(output pixels)` plus field extraction (for example, `seismic` scans `vx/vy` twice for peak and normalized mapping; `mhd` bilinearly samples a `64x64` grid to the full output; `gpe`/`cahn_hilliard` resample fixed `64x64` grids to output; `blackhole`/`raymarch3d` trace per pixel and are CPU-bound with internal resolution caps).
  - In the browser, field mode avoids per-primitive Canvas2D calls: JS creates a `Uint8Array` view, copies into `ImageData` via `imageData.data.set(...)`, `putImageData` to an offscreen canvas, and scales via `drawImage`. The remaining overhead is typed-array view creation, `ImageData` copy/upload, `drawImage` scaling, and metrics/plot UI work.
- **DrawList mode (`renderMode = 1`)**: active simulations include `billiards`, `boids`, `brownian`, `chaos_map`, `chua_circuit`, `cloth`, `coupled_pendulums`, `double_pendulum`, `elastic_beam`, `galton`, `hard_disks`, `heat_engine`, `hopfield`, `ising_3d`, `izhikevich_network`, `kelvin_helmholtz`, `kuramoto`, `lorenz`, `lotka_volterra`, `magnetic_pendulum`, `molecular_dynamics`, `nbody`, `orbital3d`, `pendulum`, `percolation`, `plasma`, `plasma_pic`, `rayoptics`, `relativity`, `rigid_body`, `rossler_attractor`, `sph`, `spin_wave`, `stochastic_resonance`, `three_body`, and `vortex`.
  - Rust clears and emits flat `f32` arrays: `segments` (8 floats each: `x1, y1, x2, y2, r, g, b, a`) and `circles` (7 floats each: `x, y, radius, r, g, b, a`).
  - `web/app.js` loops over every primitive, formats an `rgba(...)` style string, and buckets primitives by style into `Map<string, Path2D>` objects: segments use `moveTo`/`lineTo` and are stroked once per style bucket (`lineCap = "round"`, `lineWidth = 1`); circles use `Math.max(0.5, radius)`, `moveTo`/`arc`, and are filled once per style bucket under `globalCompositeOperation = "lighter"`. This bucketing reduces Canvas2D draw calls compared with per-primitive paths, but per-primitive JS loops, string formatting, per-frame `Map`/`Path2D` allocation, and per-bucket stroke/fill still scale with primitive count and color/alpha diversity. With hundreds of bodies/boids/particles or long trails, JS and Canvas2D can dominate frame time even when native `msPerStep` is well under 1 ms.
  - Practical mitigations when profiling in the browser: cap trail length, reduce body/boid/particle counts, quantize colors/alpha to reduce `Path2D` bucket count, or batch geometry into fewer paths.
- **Metadata stubs (`4` currently registered)**: `phonon_lattice`, `phyllotaxis`, `precession`, and `spiral_galaxy` are registered with `Pending implementation` metadata and perform no stepping or rendering work yet.

### Heavy simulation bottlenecks (expected / analytical estimates)

These are complexity and code-path estimates to guide profiling; no measured numbers are claimed here. Fill actual values from `bench-suite` and browser traces.

#### `seismic`: staggered-grid FDTD and CFL substeps

`SeismicSim` solves 2D P-SV velocity-stress elastic waves on a staggered grid at the simulation resolution (`width x height`, e.g., `640x480` in `bench`), allocating nine `Vec<f32>` grids (`vx`, `vy`, `sxx`, `syy`, `sxy`, `lam`, `mu`, `sponge`, `render_buf`):

- Per frame, `step()` computes `total_dt_req = dt_arg.clamp(0.0, 0.05) * time_scale`, a CFL limit `cfl = 0.55 / (vp_max * sqrt(2))` where `vp_max = max(vp * layer_contrast, vp_eff)`, and `sub_dt = self.dt.clamp(0.0001, 0.01).min(cfl)`.
- Substeps are `n_sub = ceil(total_dt_req / sub_dt).clamp(1, 8)`. With default `earthquake` parameters (`dt = 0.002`, `vp = 140`, `layer_contrast = 1.7`) and `1/60` frame `dt`, `cfl ≈ 0.00163` and `n_sub` hits the clamp of `8` substeps per frame.
- Each substep performs five full-grid passes (velocity update, normal-stress update, shear-stress update, free-surface boundary row, and sponge damping) over `width * height` cells, followed by one full-grid `update_diagnostics()` pass per `step()`. At `640x480` with `8` substeps, that is roughly `41 * 307,200 ≈ 12.6M` cell visits per frame (analytical estimate from the loop structure), making `seismic` one of the heaviest native step workloads and a likely bottleneck in WASM.
- `render_field` scans the grid once for peak speed and again for normalized rendering (resampling when internal size differs from output size), then writes the full `width * height * 4` RGBA buffer and uploads it in the browser.
- Reducing `time_scale`, `layer_contrast`, or `vp` lowers the substep count; `seismic` has no internal resolution cap below the canvas size, so large display dimensions directly increase both step and render cost. `bench-suite`'s `outputBufferBytes` reflects the output pixel buffer while step cost scales with `width * height * n_sub`.

#### `mhd`: fixed-grid spectral MHD with RK2 substeps and allocations

`MhdSim` is a fixed `64x64` field simulation (`N = 64`, `NN = 4096`):

- `step()` computes a CFL/viscosity-limited `hmax = dt.min(cfl_dt()).max(1e-5)`, chooses `n = ceil(total / hmax).clamp(1, 8)`, and runs `rk2_step(h)` up to 8 times.
- Each `rk2_step` evaluates `rhs` twice. Each `rhs` calls `solve_poisson` twice (for streamfunction `psi` and current `j`), and each `solve_poisson` performs a forward and an inverse 2D `fft2d`. That is up to `8` 2D FFTs per RK2 substep, up to `64` 2D FFTs per `step()`, plus `4` more 2D FFTs in the final `refresh()` (`solve_poisson` for `w` and `a`) — up to ~68 2D FFTs of size `64x64` per step in the worst case.
- Hot paths allocate heap `Vec`s repeatedly: `solve_poisson` creates `f.to_vec()` and `vec![0.0; NN]`, `rhs` creates `rw`/`ra`, and `rk2_step` creates `wm`/`am`. `cfl_dt()` also scans all cells for velocity magnitude each `step()`.
- `render_field` allocates `vec![0.0f32; w * h]` every render, bilinearly samples the `64x64` view (`current`, `vorticity`, or `bmag`) to the output resolution, then calls `write_field`. Render cost therefore scales with output pixels (`w * h`), not the internal grid, while step cost scales with substep/FFT count and allocator churn.
- Expected bottleneck: native/WASM step time is dominated by FFT count plus allocator overhead; browser frame time adds full-output field upload. Lowering `time_scale`/`dt` (fewer substeps) reduces FFT work.

#### `gpe`: split-step Fourier plus transcendental diagnostics

`GpeSim` is a fixed `64x64` field simulation (`N = 64`):

- `step()` runs `kinetic_step(half)` (forward + inverse `fft2d`), `potential_step(dt_total)` (per-cell `trap_potential` with `sqrt`/`powi` and optional Gaussian barrier `exp`, plus `sin_cos` rotation and dissipation `exp`), and `kinetic_step(half)` (another forward + inverse `fft2d`): `4` 2D FFTs per step plus `2` kinetic phase passes with `sin_cos` per cell.
- `update_diagnostics()` runs every step over all `4096` cells: it computes finite-difference derivatives, `trap_potential` (`sqrt`/`powi`), norm/peak/energy, and calls `count_vortices()`, which scans the grid and evaluates up to four `atan2` calls per above-threshold cell (potentially ~16k `atan2` calls per step).
- `render_field` builds a `64x64` density or phase field (phase mode uses `atan2` masked by density) and resamples it to `width x height`, then calls `write_field` over the full output.
- Expected bottleneck: transcendental math (`sin_cos`, `atan2`, `sqrt`, `powi`, `exp`) and FFTs dominate native/WASM step time; full-output RGBA conversion/upload dominates render in the browser. WASM math implementations can amplify transcendental cost relative to native.

#### `percolation`: fixed lattice with heavy drawlist output

`PercolationSim` uses a fixed `96x96` lattice (`G = 96`, `N = 9,216` cells) and drawlist rendering:

- In default `site`/`bond` modes, `step()` does almost no work; `invasion` mode performs up to `256` `invade_one()` calls per step (each scanning the frontier for the minimum weight; `push_neighbors` uses `frontier.contains(&j)`, an `O(frontier)` scan) and calls `relabel()` (union-find over occupied cells) when anything changes; `sweep` mode periodically regenerates the lattice and relabels. High `growth_rate` in `invasion`/`sweep` modes can create step-time spikes.
- `render_drawlist` iterates all `9,216` cells and emits one circle per occupied cell, plus up to two connecting segments per occupied cell, plus three legend lines. At `p = 1` that is up to ~`27.6k` primitives (`9,216` circles + `18,432` segments + `3` lines). Each occupied cell computes an HSV color (with per-cluster hue/alpha variation), so style-bucket diversity in `web/app.js` can be high.
- Expected bottleneck: native `renderMs` scales with primitive emission; browser frame time is dominated by the JS loop that formats `rgba(...)` strings per primitive, builds `Map<string, Path2D>` buckets, and strokes/fills them. This is primarily a Canvas2D/UI bottleneck even though native `step()` is near-zero in `site`/`bond` modes.

#### `cahn_hilliard`: fixed-grid FFT solver with metrics flood fill

`CahnHilliardSim` uses a fixed `64x64` grid (`N = 64`, `NN = 4096`):

- `advance()` (called every `step()`) prepares `c` and `c^3 - 2c` arrays, runs two forward `fft2d` calls, applies the spectral mobility/kappa update, and runs one inverse `fft2d`: `3` 2D FFTs per step.
- `metrics()` computes free energy, interface length, and mean composition in `stats()` and runs `domain_count()` (a 4-neighbor flood fill over `4,096` cells); `primary_metric()` calls `stats()` again. These are not part of `bench`'s step loop but run during `report`/`validate` and whenever the browser polls metrics (throttled to `160 ms`).
- `render_field` upscales the `64x64` composition (or chemical potential) field to `width x height` using nearest-neighbor indexing; `mu` view additionally runs `compute_mu()` over `4,096` cells. It then calls `write_field` over the full output.
- Expected bottleneck: step time is dominated by 3 FFTs per step; render/browser cost scales with output pixels and field upload; metrics polling adds `domain_count`/`stats` work on UI frames.

#### `slime_mold`: fixed-grid multi-mode Physarum solver

`SlimeMoldSim` is a field-mode simulation (`copper` default colormap) with four `behavior_mode` options (`foraging`, `maze`, `streaming`, `memory`) and fixed internal grids:

- **Foraging / Memory (`foraging` default, `agents` `500..8000`, default `3,500`)**: fixed `160x120` trail/food/repellent grid (`GW = 160`, `GH = 120`, `N_CELLS = 19,200`). Per step, `step_pts` allocates a `Vec<f64>` of `rands` (length `n`, one LCG draw per agent), evaluates 3 sensor samples and a movement heading using up to 8 scalar `cos`/`sin` calls per agent (~28,000 scalar trig calls/step at default `3,500` agents) plus `rem_euclid` index wrapping, deposits trail, and runs a full `19,200`-cell toroidal diffusion/decay pass (`trail_next` 5-point blur + swap). In `foraging` and `memory` modes, `step()` also calls `update_foraging_metrics()` scanning all `19,200` cells twice per step (trail mass/coverage, then food hits); `memory` additionally averages `hab` across agents.
- **Maze (`maze` preset)**: fixed `48x32` grid (`MW = 48`, `MH = 32`, `MN = 1,536`), braided DFS maze with ~35% interior walls removed. Per step, `step_maze` runs `30` SOR iterations (`omega = 1.5`) over open nodes using adjacency lists, computes edge flows `q = d * (p_u - p_v)`, updates conductance per edge with `powf(gamma)` (`flow_gamma` clamped `1..3`), and runs `maze_bfs(true)` (allocating `vec![-1i32; MN]` and `VecDeque`).
- **Streaming (`shuttle` preset)**: fixed `16x12` grid (`SW = 16`, `SH = 12`, `SN = 192`, `356` edges). Per step, `step_stream` allocates `src` (`192`) and `c` (`356`, `r.powi(4)` per edge), runs `20` SOR iterations (`omega = 1.4`) over nodes `1..SN`, updates edge flow/radius, clones `phi` for Kuramoto `sin` phase coupling, and computes `sync_order` with `cos`/`sin` over `SN`. In `render_field`, each edge is splatted at `9` sample points (`k in 0..=8`) into `trail_next` before resampling.
- **Render**: `render_field` resizes `render_buf` to full output size (`w * h`), loops over every output pixel to nearest-neighbor resample the `160x120` trail/food/repellent fields (or `48x32` maze nodes, or `160x120` streaming edge splat) using `(py * GH / h).min(GH - 1) * GW + (px * GW / w).min(GW - 1)`, then calls `write_field` over `w * h` pixels.
- **Expected bottleneck (analytical estimate, not measured)**: `foraging`/`memory` step cost scales linearly with `agents` (trig, `rem_euclid`, `rands` allocation) plus fixed `19,200`-cell diffusion and double metrics scan per step; `maze` scales with `30` SOR iterations, per-edge `powf`, and BFS; `streaming` has small internal step work (`192` nodes, `356` edges) though render splats 9 points/edge; browser render cost scales with output pixels (`w * h`) RGBA conversion/upload, not internal grid size. Benchmark with:

```powershell
.\target\release\aether-cli.exe bench-suite 60
.\target\release\aether-cli.exe metrics slime_mold --steps 60 --preset foraging_network --format json
.\target\release\aether-cli.exe metrics slime_mold --steps 120 --preset maze --format json
.\target\release\aether-cli.exe metrics slime_mold --steps 120 --preset shuttle --format json
.\target\release\aether-cli.exe run slime_mold 120 foraging_network
```

#### `rayleigh_taylor`: fixed `96x64` grid with SOR Poisson solve

`RayleighTaylorSim` is a field-mode simulation on a fixed `96x64` grid (`6,144` cells) with an SOR Poisson solve and an upscaled field render:

- Expected step cost scales with `cells * SOR iterations` for the Poisson relaxation plus per-cell stencil passes (analytical estimate, not measured; same order of magnitude as `rayleigh_benard`).
- `render_field` resamples the `96x64` field to `width x height` and writes RGBA, so render and browser upload cost scale with output pixels (`w * h`), not the internal grid.
- Expected bottleneck: SOR Poisson iterations dominate native/WASM step time; full-output RGBA conversion and `ImageData` upload dominate browser render. Benchmark with `aether-cli bench-suite 60` and `aether-cli metrics rayleigh_taylor --steps 60 --format json`.

#### `rossler_attractor`: 3D RK4 with 12 substeps and drawlist trail

`RosslerAttractorSim` is a drawlist-mode 3D ODE simulation using RK4 with `12` fixed substeps per step (`4` RK4 stages per substep, i.e. `48` derivative evaluations/step, analytical estimate):

- Expected native step cost is tiny (fixed small ODE state, estimate only); the trail ring buffer and projected segments/marker drive `render_drawlist` emission.
- Expected bottleneck: browser drawlist cost scales with emitted trail segments and per-segment `rgba(...)`/`Path2D` style bucketing, not native stepping. Benchmark with `aether-cli bench-suite 60` and `aether-cli metrics rossler_attractor --steps 60 --format json`.

### FFT simulations (`quantum`, `gpe`, `mhd`, `cahn_hilliard`) and `convergence` FFT benchmark

- **`quantum`**: fixed `128x128` complex grid (`const GRID = 128`). Each step runs a half-step real-space potential phase, forward 2D radix-2 FFT (`fft2d`), kinetic phase multiplication (`sin_cos()` per cell), inverse 2D FFT, and half-step potential phase, plus a spectral kinetic-energy pass (`O(N^2 log N)` + `O(N^2)` transcendental work).
- **`gpe`**: fixed `64x64` complex grid (`const N = 64`), split-step Fourier with nonlinear/trap real-space phase passes and kinetic momentum-space phase multiplication around four `fft2d` calls per step (two half kinetic steps).
- **`mhd`**: fixed `64x64` grid, RK2 with spectral Poisson solves (`solve_poisson` uses forward+inverse `fft2d`), up to 8 substeps and ~68 2D FFTs per step in the worst case, plus repeated `Vec` allocations.
- **`cahn_hilliard`**: fixed `64x64` grid, two forward `fft2d` calls plus one inverse `fft2d` per step (`3` per step).
- **`aether-cli convergence`**: benchmarks `fft1d` round-trip (forward + inverse) for `N = 256, 1024, 4096, 16384`, reporting `roundTripMaxError`, `ms`, `nsPerNLogN`, and `scalingRatio`. Use it to verify that FFT cost scales near `N log N` and to compare native vs WASM builds.

### N-body: Barnes-Hut tree build vs direct sum

`NBodySim::compute_accelerations` switches algorithms by particle count:

- For `N <= 32`, it uses an exact pairwise direct sum (`O(N^2)`), which avoids quadtree allocation and traversal overhead.
- For `N > 32`, it builds a 2D quadtree covering the body bounding box in a flat `Vec` arena, inserts every body, aggregates subtree mass and center of mass, and traverses the tree per body. Force approximation uses the Barnes-Hut criterion `w^2 < theta^2 * r^2` (default `theta = 0.55`).

At a given `N`, per-step cost is split between tree construction/aggregation and force traversal. Small `theta` increases traversal depth toward `O(N^2)` accuracy; large `theta` accepts more multipole error for speed. Trail updates (`push` plus `remove(0)` when the trail ring is full) and drawlist emission of trail segments also add linear work per step/render.

### Lattice Boltzmann fluid: grid cells

`FluidSim` derives its internal lattice size from the simulation dimensions and resolution scale:

```text
nx = clamp(width / scale, 32, 200)
ny = clamp(height / scale, 32, 160)
```

Each cell stores 9 D2Q9 populations in `f` and `f_next`, plus a `solid` mask and a `dye` scalar. Stepping performs `O(nx * ny * 9)` collision and streaming passes with boundary bounce-back, followed by bilinear dye advection. Render extraction scans all non-solid cells to compute curl, speed, or dye fields before colormap mapping. Reducing resolution scale increases `nx * ny` quadratically, and the 9-direction arrays make memory bandwidth and cache locality significant at larger grids.

### Other per-simulation limits

- **Fractal**: render cost scales as `max_iter * raster pixels`; zooming into slow-converging regions increases iterations per pixel up to `max_iter`.
- **Blackhole / raymarch3d**: per-pixel ray/geodesic integration with `sin_cos`/`exp`/`sqrt` in hot loops; bound by internal resolution caps (`<= 220x400` and `<= 180` per axis).
- **Wave**: solves at simulation `width x height` with CFL-limited substepping (`n_sub = raw_steps.clamp(1, 64)`, `max_courant = 0.45`).
- **Reaction / Lenia / Physarum / Celauto**: fixed or capped grids multiplied by substep counts (`reaction` `1..12`, `lenia` `0..8`, `celauto` up to 32).
- **Slime mold (`slime_mold`)**: field mode with fixed internal grids (`160x120` trail grid, `48x32` maze, `16x12` streaming). Default `foraging` runs `3,500` agents (`500..8000`) with up to 8 `cos`/`sin` calls per agent per step (~28k scalar trig calls at default), a `rands` `Vec<f64>` allocation, a `160x120` diffusion/decay pass, and two full `19,200`-cell `update_foraging_metrics()` scans per step. `maze` runs `30` SOR iterations (`omega = 1.5`) per step over `1,536` cells plus per-edge `powf` conductance updates and `maze_bfs`; `streaming` runs `20` SOR iterations (`omega = 1.4`) over `192` cells and `356` edges plus per-edge `powi(4)`, Kuramoto `sin` coupling, and a 9-point-per-edge splat in `render_field`. Expected bottleneck: `foraging`/`memory` step time scales with `agents` and trig/`rem_euclid` math plus full-grid diffusion/metrics scans; `maze` scales with SOR iterations; `render_field` resamples to every output pixel (`w * h`) and writes RGBA via `write_field` (`copper` default), so browser upload scales with output resolution rather than internal grid size.
- **Sandpile**: each frame's relaxation loop scales with avalanche size and cascading topples; large avalanches create step-time spikes.
- **Boids / Hard disks**: pairwise `O(N^2)` neighbor or collision checks over configured counts (`boids` `40..600`).
- **SPH**: spatial hash over a 3x3 cell neighborhood plus Poly6/Spiky/viscosity kernels; particle speed capped at 900.
- **Cloth / Elastic beam**: Verlet/spring constraint iterations multiply spring count (`structural + shear + bend`); tearing reduces active springs over time.
- **Plasma / pendulum / Lorenz / Kuramoto / rayoptics**: particle/oscillator counts, trail length, and per-step `sin_cos()` / RK4 stages dominate.
- **Double pendulum (`double_pendulum`)**: RK4 integration with up to 8 substeps per frame; the state is small, so native step cost is modest while trails drive drawlist emission and browser `Path2D` bucketing.
- **BZ reaction (`bz_reaction`)**: fixed `128x128` Oregonator reaction-diffusion grid (`16,384` cells) with up to 4 substeps per frame; expected step cost scales with `cells * substeps` plus per-cell nonlinear reaction evaluations, and `render_field` upscales to output and writes RGBA.
- **Kelvin-Helmholtz (`kelvin_helmholtz`)**: `O(N^2)` point-vortex velocity summation up to `600` vortices (analytical estimate: ≈180k unordered pairs / ~360k directed interactions per step at max count) plus trail segments in drawlist mode; reducing vortex count or trail length lowers both step and browser drawlist cost.
- **Molecular dynamics**: `16..400` particles, pair force/neighbor loops, thermostat updates, and drawlist emission of particles/trails; high particle counts increase both step and drawlist cost.
- **Plasma PIC**: `200..400` particles on a fixed `64`-cell field grid; particle push/deposition plus drawlist emission.
- **Fourier optics**: fixed `64x64` FFT recompute when dirty; render upscales to output resolution and writes RGBA.
- **Shock tube / Sine-Gordon / Bloch**: fixed `N = 256` spatial grid plus history buffers (`192`/`192`/`96`), explicit substeps up to `16`/`32`; render maps field and history to output.
- **Quasicrystal / Airfoil / Ocean wave / Heat flow**: resolution-controlled solvers (`quasicrystal` `64`/`128`, `airfoil` `64..256`, `ocean_wave` `32..320`, `heat_flow` `32..128`); field render scales with output pixels.
- **Porous flow**: fixed `64x64` Darcy/dye grid with full-output upscaled field render.
- **Turing (`turing`)**: Field mode on a fixed `128x128` grid (`16,384` cells) running Gierer-Meinhardt activator/inhibitor reaction-diffusion with `4` substeps per step. Each substep evaluates toroidal 4-neighbor Laplacians and reaction terms for both fields over all `16,384` cells and swaps double buffers. `render_field` resizes `field` to `w * h`, nearest-neighbor resamples the fixed grid, and calls `write_field` (`viridis` default). Expected bottleneck: `cells * substeps` stencil/reaction work in step; full-output resampling and RGBA upload in browser render.
- **Hopfield (`hopfield`)**: Drawlist mode with `N <= 100` neurons (`MAXN = 100`, `neurons` `25..100`, `k x k` grid `k = 5..10`). Each step selects one random neuron and sums its `O(N)` weighted inputs, then calls `compute()`, which recomputes energy (`O(N^2)` double loop over `weights`) and overlap (`O(N)`) every step; `render_drawlist` emits `N` circles. Expected bottleneck: `O(N^2)` energy recomputation per step at `N = 100` (`10,000` weight accesses), plus per-circle `rgba(...)`/`Path2D` bucketing in the browser; small native workload.
- **Rayleigh-Benard (`rayleigh_benard`)**: Field mode on a fixed `96x64` grid (`6,144` cells) solving 2D Boussinesq convection (`temp`, `vort`, streamfunction `psi`). Each step updates interior vorticity/temperature cells with Laplacian/buoyancy stencils, applies hot-bottom/cold-top and side boundary conditions, and runs an SOR Poisson solve for the streamfunction (`O(cells * SOR iterations)`); `metrics()` scans the grid for max speed and kinetic energy. `render_field` nearest-neighbor resamples the `96x64` field to `w * h` and writes RGBA (`inferno` default). Expected bottleneck: SOR Poisson iterations dominate step cost; render scales with output pixels (`w * h`) and browser upload.
- **Rayleigh-Taylor (`rayleigh_taylor`)**: Field mode on a fixed `96x64` grid (`6,144` cells) with an SOR Poisson solve and upscaled field render (`render_field` resamples `96x64` to `w * h` and writes RGBA). Expected bottleneck (analytical estimate, not measured): SOR Poisson iterations plus per-cell stencil passes dominate step cost (`O(cells * SOR iterations)`); render/browser cost scales with output pixels (`w * h`) and `ImageData` upload.
- **3D Ising (`ising_3d`)**: Drawlist mode on a `L = 10` cubic lattice (`10^3 = 1,000` spins). Each step runs `sweeps` (`1..10`, default `4`) Metropolis sweeps of `1,000` spin proposals, each summing 6 neighbors and evaluating an `exp` acceptance test, followed by `compute()` scanning all `1,000` spins with 6 neighbors each for magnetization/energy. `render_drawlist` projects all `1,000` spins into rotated circles. Expected bottleneck: `1,000 * sweeps` proposals with `exp` plus `compute()` per step; browser drawlist cost scales with `1,000` emitted circles (`7` floats each) and style bucketing.
- **Lotka-Volterra (`lotka_volterra`)**: Drawlist mode with a 2D RK4 ODE state (`prey`, `pred`). Each step runs `8` fixed RK4 substeps (`h = (dt * time_scale * 2 / 8).min(0.02)`, 4 `deriv` evaluations each) and pushes to a trail capped at `2,000` points (`remove(0)` when full), plus `300`-sample history buffers. `render_drawlist` emits axes, trail segments, and a phase-space marker. Expected bottleneck (analytical estimate, not measured): native step is tiny and dominated by the fixed `32` `deriv` calls; browser drawlist cost scales with up to `~2,000` trail segments plus axes/marker.
- **Chua circuit (`chua_circuit`)**: Drawlist mode with a 3D RK4 ODE state (`x`, `y`, `z`) and piecewise-linear Chua diode (`abs()`). Each step runs `12` fixed RK4 substeps (`h = (dt * time_scale * 3 / 12).min(0.01)`, 4 `deriv` evaluations each = `48`/step) and pushes to a trail capped at `trail_length` (`50..2000`, default `800`; `remove(0)` when full). `render_drawlist` projects the 3D trail with `cos`/`sin` rotation to segments plus a moving marker. Expected bottleneck: tiny native step (`48` `deriv` calls); browser drawlist cost scales with `trail_length` segments (`~800` default) and per-segment `rgba(...)`/`Path2D` bucketing.
- **Rössler attractor (`rossler_attractor`)**: Drawlist mode with a 3D RK4 ODE integrated with `12` fixed substeps per step (`4` RK4 stages per substep, `48` derivative evaluations/step; analytical estimate, not measured). Trail/marker segments drive `render_drawlist` emission. Expected bottleneck: tiny native step (fixed small ODE state); browser drawlist cost scales with emitted trail segments and per-segment `rgba(...)`/`Path2D` style bucketing.
- **Coupled pendulums (`coupled_pendulums`)**: Drawlist mode with an `N <= 48` pendulum chain (`count` `8..48`, default `24`). Each step runs `4` semi-implicit Euler substeps (`h = (dt * time_scale / 4).min(0.01)`), computing `sin(theta)` and neighbor coupling across all `N` pendulums each substep and allocating `vec![0.0f64; n]` `acc` per substep. Expected bottleneck: linear in `N` (`<= 48`) with `4 * N` `sin` calls per step plus per-substep heap allocation; browser drawlist cost scales with the `N` chain links/pendulums and emitted primitives.
- **Izhikevich network (`izhikevich_network`)**: Drawlist mode with a fixed `100`-neuron network (`N = 100`). Each step updates all `100` neurons with RNG noise and a `0.5`-step quadratic membrane/synaptic update, allocates `vec![false; n]` `spiked`, and for each firing neuron loops over all `N` targets to apply synaptic coupling (`O(fired * N)`, up to `10,000` updates/step if all neurons fire), followed by `O(N)` firing-rate/mean-voltage/sync metrics. `render_drawlist` emits the neuron voltage view plus spike raster primitives. Expected bottleneck: `O(N)` base update plus `O(fired * N)` spike routing bursts at synchronous presets; browser drawlist cost scales with `100` neurons plus raster/trace primitives and `Path2D` style bucketing.
- **Three-body (`three_body`)**: Drawlist mode with `3` gravitating bodies integrated with `8` substeps per step (analytical estimate: tiny native step cost — `3` bodies with direct pairwise forces and `8` substep updates per frame). Trails/body markers dominate drawlist emission, so browser cost scales with trail length and `Path2D` style bucketing rather than native step time.
- **FitzHugh-Nagumo (`fitzhugh_nagumo`)**: Field mode on a fixed `96x96` two-field reaction-diffusion grid (`9,216` cells x 2 fields: membrane voltage and recovery variable). Expected step cost scales with `96 * 96` cell stencil/reaction evaluations for both fields (linear in `cells` and field count, estimate only), and `render_field` upscales the `96x96` field to `w * h` and writes RGBA via `write_field`, so browser cost scales with output pixels (`w * h`) and `ImageData` upload.
- **Mandelbulb (`mandelbulb`)**: Field mode with per-pixel 3D fractal raymarching bounded to an internal `160x120` render grid (`19,200` rays). Expected step/render cost is CPU-bound and scales with `internal rays * raymarch steps` plus per-step transcendental/fractal iteration math (analytical estimate, not measured), then upscales the `160x120` image to the output resolution; lowering internal steps/resolution or display size reduces cost.

## 5. Benchmarking Checklist

1. Build `--release` and verify the binary timestamp is current (`cargo build --release -p aether-cli`).
2. Close heavy background processes; on laptops, note power mode and thermal throttling.
3. Run `aether-cli bench-suite <steps>` (3 repeats per simulation) and record `medianMsPerStep`, `renderMs`, `renderMode`, and `outputBufferBytes` for all registered simulations; use `bench <steps>` if a single pass is sufficient.
4. Run `aether-cli convergence` to verify numerical orders, FFT scaling, and simulation-specific conservation studies on the target build.
5. Run `aether-cli validate`, `aether-cli fuzz <seeds>`, and `aether-cli report` to confirm invariants and stability across all simulations; use `aether-cli metrics <sim_id> ...` for targeted conservation checks at specific `dt`, resolution, and presets.
6. For heavy simulations (`seismic`, `mhd`, `gpe`, `percolation`, `cahn_hilliard`, `slime_mold`), also record focused runs at the intended browser stage size (`metrics`/`run` and `bench-suite`, including each `slime_mold` preset/mode: `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`) and profile the browser rAF callback as described above.
7. Keep native `bench` output separate from browser frame-time analysis: measure WASM `aether_step` / `aether_render` and JS `ImageData`/`Path2D`/Canvas2D cost separately when optimizing `web/app.js`.
8. Record exact hardware, OS, Rust version, resolution, seed, preset, step count, and browser/device pixel ratio with every published table.
