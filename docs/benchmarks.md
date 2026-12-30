# Aether Benchmarks & Validation

This document describes how Aether measures simulation step cost, render cost, conservation invariants, and determinism across all **49 registered simulations** (46 active implementations plus 3 metadata stubs: `fourier_optics`, `magnetic_pendulum`, `mhd`), and how to record results without conflating native engine timings with browser frame time or WASM render cost.

No measured numbers are fabricated here. All timing tables use `TBD` placeholders; fill them from actual CLI output on your machine.

## 1. Methodology

### Step time (`simMs`, `msPerStep`)

- `aether-cli bench [steps]` creates each registered simulation at `640x480` with seed `1337`, applies default parameters, and times `steps` calls (default `60`) to `engine.step(1.0 / 60.0)` using `std::time::Instant`. It reports total `simMs` and `msPerStep`.
- `aether-cli bench-suite [steps]` runs the same workload for `3` independent fresh-engine repeats per simulation (default `60` steps, `640x480`, seed `1337`) and reports `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs` (median across repeats), `renderMode`, and `outputBufferBytes`. Use `bench-suite` for stable numbers because the first steps include one-time allocations and cold caches.
- `aether-cli run <sim_id> [steps] [preset]` does the same at `800x600` (seed `1337`, optional preset, default `120` steps) and reports `ms` and `msPerStep`.

This measures native Rust simulation work only: force/grid updates, integrators, constraint passes, and internal bookkeeping.

- A 60 Hz frame budget is `16.67 ms`. Native step time is a lower bound on frame time; browser JS, metrics polling, WASM glue, and Canvas2D rasterization add overhead on top.
- Always benchmark a `--release` build and take the median of at least three runs (`bench-suite` automates 3 repeats).

### Render time (`renderMs`)

After the step loop, `bench` and `bench-suite` call `engine.render(colormap_name(0))` (`viridis`) once and time it; `run` uses `copper`:

- **Field mode (`renderMode = 0`)**: Rust maps the simulation grid or scalar field to `width * height * 4` RGBA bytes in `pixel_buf` using the selected colormap. Cost scales with output pixel count plus per-simulation field extraction (for example, curl/speed/dye extraction in `fluid`, iteration coloring in `fractal`, peak scan plus velocity magnitude in `seismic`, probability density/phase in `quantum`/`gpe`). `outputBufferBytes` in `bench-suite` equals `pixel_len()`.
- **DrawList mode (`renderMode = 1`)**: Rust clears and fills flat `f32` arrays for segments (`[x1, y1, x2, y2, r, g, b, a]`, 8 floats) and circles (`[x, y, radius, r, g, b, a]`, 7 floats) in screen pixel coordinates. Cost scales with the number of emitted primitives (bodies, trail points, springs, boids, particles, rays). `outputBufferBytes` equals `(segments_len() + circles_len()) * 4`.
- **Metadata stubs**: `fourier_optics`, `magnetic_pendulum`, and `mhd` currently have no simulation stepping or drawing work, so their `msPerStep` and `renderMs` are near-zero placeholders and should not be treated as active simulation benchmarks.

`renderMs` excludes JS typed-array views, `ImageData` upload, `putImageData`, `drawImage`, and Canvas2D stroke/fill calls. In the browser, drawlist rendering can be much slower than Rust stepping because each primitive becomes a separate Canvas2D path call.

### Measuring browser frame time and WASM render cost

Native `renderMs` is only the Rust-side render call. To measure real interactive frame cost (methodology, not a fixed constant):

1. **WASM engine cost vs native**: build the WASM module in release mode and time `aether_step(dt)` and `aether_render(colormap_id)` separately via `performance.now()` around the WASM calls. Compare the difference against native `msPerStep` and `renderMs` to isolate WASM overhead (linear-memory bounds checks, single `Mutex<AetherEngine>` lock, etc.).
2. **WASM field upload cost**: after `aether_render` returns `0`, time the JS path: creating a `Uint8Array` view over `aether_pixel_ptr/len` (must be recreated each frame because `wasm.memory.buffer` detaches when Rust grows memory), copying into `ImageData`, `putImageData` to the offscreen canvas, and `drawImage` scaling to the display canvas.
3. **WASM drawlist cost**: after `aether_render` returns `1`, time creating `Float32Array` views over `aether_segments_ptr/len` and `aether_circles_ptr/len` plus the Canvas2D loop (`beginPath`/`moveTo`/`lineTo`/`stroke` per segment; `arc`/`fill` with `globalCompositeOperation = "lighter"` per circle; `rgba(...)` string formatting per primitive).
4. **Total frame time**: measure the full `requestAnimationFrame` callback or use Chrome DevTools Performance tracing to attribute time across WASM step, WASM render, buffer view/upload, Canvas2D drawing, metrics JSON polling (`aether_metrics_ptr/len` + parsing), and browser compositing. Report median and 95th-percentile frame times over a steady-state window, along with canvas size, device pixel ratio (`web/app.js` caps it at `min(window.devicePixelRatio || 1, 2)`), and simulation preset/parameters.

### Energy conservation drift

For Hamiltonian systems, conservation is tracked as relative drift from the initial total energy:

```text
drift_pct = (E(t) - E(0)) / |E(0)| * 100
```

- **N-body (`nbody`)**: total energy = kinetic + softened gravitational potential. `step()` recomputes energy every 6 steps and stores `drift_pct`. Kick-drift-kick symplectic leapfrog bounds long-term energy error, with drift scaling roughly as `dt^2` and depending on softening `epsilon`, Barnes-Hut opening angle `theta`, and close encounters. Unit tests require `< 2%` drift on `figure_eight` over 600 steps and `< 5%` on `solar_system` over 100 steps.
- **Double pendulum (`pendulum`)**: total mechanical energy under RK4 integration; unit tests require `< 1e-3` drift over 1000 steps. Increasing damping intentionally removes energy, so drift checks should use zero damping.
- **Plasma (`plasma`)**: kinetic energy conservation in a static magnetic field (uniform mode).
- **Convergence checks (`aether-cli convergence`)**: measures observed RK4 order on a harmonic oscillator, Velocity Verlet energy drift/order, FFT round-trip error and scaling, and `nbody` figure-8 energy drift over 600 steps.

When recording drift, always include the preset, step count, `dt`, and any softening/coupling parameters. Changing `dt` or preset changes the baseline.

### Norm and conservation invariants

- **Quantum wave packet (`quantum`) and Bose-Einstein condensate (`gpe`)**: split-step Fourier evolution is unitary (up to the configured dissipation), so total probability norm `N = sum(|psi|^2) * dx^2` should remain near 1.0. Unit and integration tests require norm drift `< 1e-4` over long runs for `quantum`. Nonzero drift indicates boundary leakage, FFT scaling issues, or floating-point accumulation. Energy expectation drift under the harmonic trap is checked separately (`< 1e-2` relative in unit tests).
- **Abelian sandpile (`sandpile`)**: grains are conserved except when toppling at the boundary sink: `grains_added = sum(grid heights) + lost_grains`. After relaxation, every cell must be below `threshold` (default 4). The unit test checks `lost_grains == 0` and exact conservation for interior piles.
- **Lattice Boltzmann fluid (`fluid`)**: density mass conservation across non-solid cells and finite velocities over repeated steps.
- **Other checks**: wave field finiteness and bounded energy at `dt = 0.05` (CFL regression), seismic wave propagation speed and energy stability, reaction-diffusion values bounded and changing from initial seed, Ising low-temperature ordering and high-temperature disorder, cloth positions finite/bounded, boids bounded positions and order response, and `validate`/`check-all`/`fuzz` verify finite metrics and buffer invariants across all 49 registered simulations.

### Determinism with seeds

`AetherEngine::create(id, width, height, seed)` passes the `seed` to the simulation constructor. On the same build, target, resolution, preset, parameter updates, and pointer event sequence, a fixed seed must reproduce identical metrics and output buffers:

- **Seed-dependent simulations**: for example `nbody` (galaxy/disk layouts), `wave` (initial phase shift), `pendulum` (sensitivity swarm initialization), `lorenz` (initial orbit sampling), `reaction` (initial spot placement), `plasma` (particle initialization and injection), `quantum` (global phase), `ising` (Monte Carlo sequence), `sandpile` (grain source choices), `boids` (initial positions and velocities), and `seismic` (source offset).
- **Seed-independent or fixed-grid simulations**: for example `fluid`, `fractal`, `cloth`, and `quantum`/`gpe` fixed-grid Fourier modes where the seed affects only phase/initialization. They are still deterministic for identical initial conditions, parameters, and pointer inputs.
- **Cross-target caveat**: native `x86_64` and `wasm32-unknown-unknown` builds can differ in last-bit floating-point results due to FMA contraction and transcendental implementations. Determinism guarantees apply per target and build profile; qualitative behavior and conservation invariants should hold on both.

## 2. Running Benchmarks and Checks

On Windows, add Cargo to `PATH` in the session first:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build --release -p aether-cli
```

Always benchmark the release binary (`.\target\release\aether-cli.exe`); debug builds are not representative.

### `aether-cli bench [steps]`

Benchmarks all 49 registered simulations at `640x480`, seed `1337`, `dt = 1/60`, default 60 steps. Prints a JSON array with `sim`, `steps`, `simMs`, `msPerStep`, `renderMs`, and `renderMode`, plus a readable table.

```powershell
.\target\release\aether-cli.exe bench 60
```

JSON fields per entry:

```json
{"sim":"<id>","steps":60,"simMs":0.0,"msPerStep":0.0,"renderMs":0.0,"renderMode":0}
```

### `aether-cli bench-suite [steps]`

Runs each of the 49 registered simulations for `repeats = 3` fresh-engine trials at `640x480`, seed `1337`, default `60` steps, and prints a JSON array with `sim`, `category`, `steps`, `repeats`, `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs` (median), `renderMode`, and `outputBufferBytes`.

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

```powershell
.\target\release\aether-cli.exe convergence
```

### `aether-cli validate` and `aether-cli check-all`

Smoke validation across all 49 registered simulations:

- `validate` creates each engine at `320x240` (seed `1337`), calls `reset()`, steps 20 frames at `dt = 1/60`, renders, and checks buffer dimensions/alignment/finiteness and non-empty finite metrics. Prints `PASS`/`FAIL` per simulation plus a JSON summary and exits non-zero if any fails.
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

Use `metrics` for reproducible conservation/norm checks (energy drift, norm, grain conservation) at a specific resolution and `dt` without relying on UI output.

### `aether-cli report [out.json]`

Runs all 49 registered simulations across presets (default plus first preset), collects metrics, energy/norm values, and timings (30 steps at `640x480`, seed `1337`), writes a JSON report if an output path is given, and prints a summary.

```powershell
.\target\release\aether-cli.exe report report.json
```

### `aether-cli fuzz [seeds]`

Deterministic stress test across all 49 registered simulations using an internal LCG to choose random valid parameter values (ranges, toggles, selects) and pointer events (`Down`, `Move`, `Up`, `Wheel`) at `160x120`, steps each configuration, renders, and verifies that emitted float buffers and metrics are finite. Prints a PASS/FAIL JSON summary and exits non-zero on failure (default `4` seeds).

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

# List all registered simulations and categories
.\target\release\aether-cli.exe list

# Full Rust test suite (unit tests, physics validation, property/fuzz tests)
cargo test --workspace
```

## 3. Result Recording Templates

Record the environment before running benchmarks: CPU model, RAM, OS version, `rustc --version`, build profile (`release`), resolution (`640x480` for `bench`/`bench-suite`), seed (`1337`), and step count.

### Timing table (`aether-cli bench` / `bench-suite`)

All values below are placeholders (`TBD`). Replace them with median values from actual runs; do not copy guessed numbers. `Render Mode` is reported by the CLI (`0` = field, `1` = drawlist); the 3 metadata stubs (`fourier_optics`, `magnetic_pendulum`, `mhd`) have no active step/render workload.

| Sim ID | Render Mode | Step ms (`medianMsPerStep`) | Render ms (`renderMs`) | Headroom in 16.67 ms | Notes |
| --- | --- | --- | --- | --- | --- |
| `nbody` | 1 (drawlist) | TBD | TBD | TBD | Default preset/count; quadtree build vs traversal; trails |
| `fluid` | 0 (field) | TBD | TBD | TBD | Grid `nx x ny`, D2Q9 cells; curl/dye extraction |
| `wave` | 0 (field) | TBD | TBD | TBD | Solves at `width x height`, CFL substepping |
| `pendulum` | 1 (drawlist) | TBD | TBD | TBD | Small RK4 state; trails dominate render |
| `lorenz` | 1 (drawlist) | TBD | TBD | TBD | RK4 + trail ring buffer |
| `reaction` | 0 (field) | TBD | TBD | TBD | `steps_per_frame x` capped grid (`<= 180`) |
| `plasma` | 1 (drawlist) | TBD | TBD | TBD | Particles + trails + field markers |
| `fractal` | 0 (field) | TBD | TBD | TBD | `max_iter x` raster pixels |
| `quantum` | 0 (field) | TBD | TBD | TBD | Fixed `128x128` grid; two 2D FFTs + phase passes per step |
| `ising` | 0 (field) | TBD | TBD | TBD | Metropolis sweeps per step |
| `sandpile` | 0 (field) | TBD | TBD | TBD | Avalanche relaxation work (step-time spikes) |
| `cloth` | 1 (drawlist) | TBD | TBD | TBD | Spring constraints + mesh segments |
| `boids` | 1 (drawlist) | TBD | TBD | TBD | `O(N^2)` neighbor checks + trail segments |
| `kuramoto` | 1 (drawlist) | TBD | TBD | TBD | Phase oscillators + coupling checks |
| `rayoptics` | 1 (drawlist) | TBD | TBD | TBD | Ray tracing + segment emission |
| `dla` | 0 (field) | TBD | TBD | TBD | Diffusion-limited aggregation grid + walkers |
| `orbital3d` | 1 (drawlist) | TBD | TBD | TBD | Orbit integration + projected trails |
| `electrostatic` | 0 (field) | TBD | TBD | TBD | Fixed `128x96` grid, SOR relaxation |
| `sph` | 1 (drawlist) | TBD | TBD | TBD | Spatial hash neighbors + particle circles |
| `physarum` | 0 (field) | TBD | TBD | TBD | Fixed `160x120` trail grid + agents (`200..12000`) |
| `lenia` | 0 (field) | TBD | TBD | TBD | Capped grid (`<= 150`), kernel radius, substeps `0..8` |
| `blackhole` | 0 (field) | TBD | TBD | TBD | Per-pixel geodesic render (`<= 220x400`), transcendental-heavy |
| `traffic` | 0 (field) | TBD | TBD | TBD | Multi-lane Nagel-Schreckenberg CA |
| `epidemic` | 0 (field) | TBD | TBD | TBD | Grid CA + resampling |
| `galton` | 1 (drawlist) | TBD | TBD | TBD | Peg board + falling balls drawlist |
| `hard_disks` | 1 (drawlist) | TBD | TBD | TBD | Pairwise `O(N^2)` collisions + circles |
| `erosion` | 0 (field) | TBD | TBD | TBD | Droplet simulation (`1..256` per frame) at `width x height` |
| `billiards` | 1 (drawlist) | TBD | TBD | TBD | Ball-ball / wall collisions + trails |
| `chladni` | 0 (field) | TBD | TBD | TBD | Eigenmode evaluation at `width x height` |
| `raymarch3d` | 0 (field) | TBD | TBD | TBD | Capped `<= 180` render grid, `detail_steps 16..96` |
| `falling_sand` | 0 (field) | TBD | TBD | TBD | Cellular sand grid + resampling |
| `wildfire` | 0 (field) | TBD | TBD | TBD | Fire-spread cellular field |
| `celauto` | 0 (field) | TBD | TBD | TBD | Fixed `140x100` grid, up to 32 steps/frame |
| `chaos_map` | 1 (drawlist) | TBD | TBD | TBD | Iterated map points/trails |
| `vortex` | 1 (drawlist) | TBD | TBD | TBD | Vortex particles + trails |
| `soliton` | 0 (field) | TBD | TBD | TBD | Nonlinear wave field |
| `em_wave` | 0 (field) | TBD | TBD | TBD | Electromagnetic field update |
| `hydrogen` | 0 (field) | TBD | TBD | TBD | Atomic orbital field evaluation |
| `brownian` | 1 (drawlist) | TBD | TBD | TBD | Stochastic particles + trails |
| `crystal_growth` | 0 (field) | TBD | TBD | TBD | Growth front field |
| `seismic` | 0 (field) | TBD | TBD | TBD | Staggered-grid FDTD at `width x height`, up to 8 CFL substeps/frame |
| `rigid_body` | 1 (drawlist) | TBD | TBD | TBD | Rigid-body solver + polygon/segment drawlist |
| `percolation` | 1 (drawlist) | TBD | TBD | TBD | Lattice percolation + cluster/segment drawlist |
| `gpe` | 0 (field) | TBD | TBD | TBD | Fixed `64x64` grid; two 2D FFTs + nonlinear/trap phase passes |
| `elastic_beam` | 1 (drawlist) | TBD | TBD | TBD | Beam mass-spring solver + segments |
| `magnetic_pendulum` | 1 (stub) | TBD | TBD | TBD | Metadata stub (`Pending implementation`) |
| `spin_wave` | 1 (drawlist) | TBD | TBD | TBD | Spin dynamics + drawlist |
| `mhd` | 1 (stub) | TBD | TBD | TBD | Metadata stub (`Pending implementation`) |
| `fourier_optics` | 1 (stub) | TBD | TBD | TBD | Metadata stub (`Pending implementation`) |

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

`report`, `validate`, and `fuzz` run across all 49 registered simulations; record representative conservation/determinism rows below and attach full JSON output if needed.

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
| `ising` | TBD | TBD | n/a | TBD (`|m|` vs `T`) | TBD | TBD |
| `sandpile` | TBD | TBD | n/a | TBD (`added = sum + lost`) | TBD | TBD |
| `seismic` | TBD | TBD | TBD (energy stability) | TBD (finite velocity/stress) | TBD | TBD |
| `cloth` | TBD | TBD | n/a | TBD (finite positions) | TBD | TBD |
| `boids` | TBD | TBD | n/a | TBD (finite, order) | TBD | TBD |

## 4. What Limits Performance

### Field renders vs drawlist batching

- **Field mode (`26` simulations)**: `blackhole`, `celauto`, `chladni`, `crystal_growth`, `dla`, `electrostatic`, `em_wave`, `epidemic`, `erosion`, `falling_sand`, `fluid`, `fractal`, `gpe`, `hydrogen`, `ising`, `lenia`, `physarum`, `quantum`, `raymarch3d`, `reaction`, `sandpile`, `seismic`, `soliton`, `traffic`, `wave`, `wildfire`.
  - Rust fills a single `width * height * 4` RGBA buffer (`pixel_buf`) through `write_field` and colormap lookup. Cost is `O(output pixels)` plus field extraction (for example, `seismic` scans `vx/vy` twice for peak and normalized mapping; `blackhole`/`raymarch3d` trace per pixel and are CPU-bound with internal resolution caps).
  - In the browser, field mode avoids per-primitive Canvas2D calls: JS uploads one RGBA buffer to `ImageData` and scales via an offscreen canvas. The remaining overhead is typed-array view creation, `ImageData` copy/upload, and `drawImage` scaling.
- **DrawList mode (`20` simulations)**: `billiards`, `boids`, `brownian`, `chaos_map`, `cloth`, `elastic_beam`, `galton`, `hard_disks`, `kuramoto`, `lorenz`, `nbody`, `orbital3d`, `pendulum`, `percolation`, `plasma`, `rayoptics`, `rigid_body`, `sph`, `spin_wave`, `vortex`.
  - Rust clears and emits flat `f32` arrays: `segments` (8 floats each: `x1, y1, x2, y2, r, g, b, a`) and `circles` (7 floats each: `x, y, radius, r, g, b, a`).
  - `web/app.js` loops over every primitive and issues individual Canvas2D calls (`beginPath` / `moveTo` / `lineTo` / `stroke` for segments; `arc` / `fill` for circles with `globalCompositeOperation = "lighter"`), formatting `rgba(...)` strings per element. With hundreds of bodies/boids/particles and long trails, per-primitive JS loop and Canvas2D state changes can dominate frame time even when native `msPerStep` is well under 1 ms.
  - Practical mitigations when profiling in the browser: cap trail length, reduce body/boid/particle counts, batch strokes by color/alpha, or offload trail geometry into fewer paths.
- **Metadata stubs (`3` simulations)**: `fourier_optics`, `magnetic_pendulum`, and `mhd` are registered with `Pending implementation` metadata and perform no stepping or rendering work yet.

### Seismic: staggered-grid FDTD and CFL substeps (`seismic`)

`SeismicSim` solves 2D P-SV velocity-stress elastic waves on a staggered grid at the simulation resolution (`width x height`, e.g. `640x480` in `bench`), allocating nine `Vec<f32>` grids (`vx`, `vy`, `sxx`, `syy`, `sxy`, `lam`, `mu`, `sponge`, `render_buf`):

- Per frame, `step()` computes `total_dt_req = dt_arg.clamp(0.0, 0.05) * time_scale`, a CFL limit `cfl = 0.55 / (vp_max * sqrt(2))` where `vp_max = max(vp * layer_contrast, vp_eff)`, and `sub_dt = self.dt.clamp(0.0001, 0.01).min(cfl)`.
- Substeps are `n_sub = ceil(total_dt_req / sub_dt).clamp(1, 8)`. With default `earthquake` parameters (`dt = 0.002`, `vp = 140`, `layer_contrast = 1.7`) and `1/60` frame `dt`, `cfl ≈ 0.00163` and `n_sub` hits the clamp of `8` substeps per frame.
- Each substep performs five full-grid passes (velocity update, normal-stress update, shear-stress update, free-surface boundary row, and sponge damping) over `width * height` cells, followed by one full-grid `update_diagnostics()` pass per `step()`.
- `render_field` scans the grid once for peak speed and again for normalized rendering (resampling when internal size differs from output size).
- Reducing `time_scale`, `layer_contrast`, or `vp` lowers the substep count; `bench-suite`'s `outputBufferBytes` reflects the output pixel buffer while step cost scales with `width * height * n_sub`.

### FFT simulations (`quantum`, `gpe`) and `convergence` FFT benchmark

- **`quantum`**: fixed `128x128` complex grid (`const GRID = 128`). Each step runs a half-step real-space potential phase, forward 2D radix-2 FFT (`fft2d`), kinetic phase multiplication (`sin_cos()` per cell), inverse 2D FFT, and half-step potential phase, plus a spectral kinetic-energy pass (`O(N^2 log N)` + `O(N^2)` transcendental work).
- **`gpe`**: fixed `64x64` complex grid (`const N = 64`), split-step Fourier with nonlinear/trap real-space phase passes and kinetic momentum-space phase multiplication around two `fft2d` calls per step.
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
- **Sandpile**: each frame's relaxation loop scales with avalanche size and cascading topples; large avalanches create step-time spikes.
- **Boids / Hard disks**: pairwise `O(N^2)` neighbor or collision checks over configured counts (`boids` `40..600`).
- **SPH**: spatial hash over a 3x3 cell neighborhood plus Poly6/Spiky/viscosity kernels; particle speed capped at 900.
- **Cloth / Elastic beam**: Verlet/spring constraint iterations multiply spring count (`structural + shear + bend`); tearing reduces active springs over time.
- **Plasma / pendulum / Lorenz / Kuramoto / rayoptics**: particle/oscillator counts, trail length, and per-step `sin_cos()` / RK4 stages dominate.

## 5. Benchmarking Checklist

1. Build `--release` and verify the binary timestamp is current.
2. Close heavy background processes; on laptops, note power mode and thermal throttling.
3. Run `aether-cli bench-suite <steps>` (3 repeats per simulation) and record `medianMsPerStep`, `renderMs`, `renderMode`, and `outputBufferBytes` for all 49 simulations; use `bench <steps>` if a single pass is sufficient.
4. Run `aether-cli convergence` to verify numerical orders and FFT scaling on the target build.
5. Run `aether-cli validate`, `aether-cli fuzz <seeds>`, and `aether-cli report` to confirm invariants and stability across all 49 simulations; use `aether-cli metrics <sim_id> ...` for targeted conservation checks at specific `dt`, resolution, and presets.
6. Keep native `bench` output separate from browser frame-time analysis: measure WASM `aether_step` / `aether_render` and JS Canvas2D/upload cost separately when optimizing `web/app.js`.
7. Record exact hardware, OS, Rust version, resolution, seed, preset, step count, and browser/device pixel ratio with every published table.
