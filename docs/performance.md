# Aether Performance Architecture

This document describes how Aether keeps simulations interactive across native Rust and WebAssembly, how individual simulations bound their internal work, and how to profile and validate performance with `aether-cli`. Benchmark methodology and result-table templates live in [benchmarks.md](benchmarks.md).

## 1. Runtime Architecture

### Shared pure-Rust core

`crates/aether-core` is the single simulation implementation compiled for both native targets (`aether-cli`, `aether-server`) and `wasm32-unknown-unknown` (`aether-wasm`). It has no external crate dependencies. The release profile uses `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`.

### WASM linear memory and zero-copy buffers

`crates/aether-wasm` exposes a C ABI without `wasm-bindgen` over a single global `Mutex<AetherEngine>` (`OnceLock<Mutex<AetherEngine>>`). Output data is written directly into WASM linear memory and read by JavaScript through pointer/length getters:

- **Field output**: `aether_pixel_ptr`, `aether_pixel_len`, `aether_pixel_width`, `aether_pixel_height`. Rust fills `AetherEngine::pixel_buf` with `width * height * 4` RGBA bytes. JavaScript creates a fresh `Uint8Array` view on every call because `wasm.memory.buffer` detaches when Rust grows memory, copies into an `ImageData`, and draws it through an offscreen canvas scaled to the display canvas.
- **DrawList output**: `aether_segments_ptr`, `aether_segments_len`, `aether_circles_ptr`, `aether_circles_len`, and `aether_background`. Segments are flat `f32` quads `[x1, y1, x2, y2, r, g, b, a]` (8 floats each); circles are `[x, y, radius, r, g, b, a]` (7 floats each). JavaScript recreates `Float32Array` views per frame and emits Canvas2D paths.
- **Strings**: inputs pass through a 16-byte aligned 4096-byte scratch buffer (`aether_scratch_ptr`, `aether_scratch_len`) as `(ptr, len)` pairs; metadata JSON is serialized once into a `OnceLock<Vec<u8>>` (`aether_list_meta_ptr/len`).
- **Metrics**: `aether_metrics_ptr/len` returns a UTF-8 JSON array of key/value strings; `aether_render(colormap_id)` returns `0` for field pixels or `1` for drawlist.

No pixel or primitive data is serialized through JSON. The per-frame cost is limited to the Rust field/drawlist generation, one typed-array view creation, and the browser upload/rasterization step.

### Canvas sizing

`web/app.js` caps device pixel ratio at `Math.min(window.devicePixelRatio || 1, 2)` and clamps the stage to at least 200x200 CSS pixels. Field simulations render into their internal grid and scale to the display canvas; drawlist simulations emit primitives in CSS pixel coordinates.

## 2. Render Modes

`AetherEngine::render` calls `render_field` first. If it returns `true`, `render_mode = 0` (field) and `pixel_buf` is the output. Otherwise `render_mode = 1` (drawlist): the engine clears `drawlist` to `[0.043, 0.055, 0.067]`, calls `render_drawlist`, and exposes the flat float buffers. Simulations that implement both methods (for example `reaction`, `lenia`, `epidemic`, `falling_sand`) render as field mode when `render_field` succeeds.

- **Field mode** (`fluid`, `wave`, `reaction`, `fractal`, `quantum`, `ising`, `sandpile`, `dla`, `electrostatic`, `physarum`, `lenia`, `blackhole`, `traffic`, `epidemic`, `erosion`, `chladni`, `raymarch3d`, `falling_sand`, `celauto`): Rust maps a scalar field or RGBA image to `width * height * 4` bytes using one of 12 scientific colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`). Cost scales with output pixel count plus field extraction.
- **DrawList mode** (`nbody`, `pendulum`, `lorenz`, `plasma`, `cloth`, `boids`, `kuramoto`, `rayoptics`, `orbital3d`, `sph`, `galton`, `hard_disks`, `billiards`, `chaos_map`, `em_wave`, `soliton`, `vortex`, `wildfire`): Rust emits segments and circles. Cost scales with primitive count (bodies, trails, springs, rays, particles). In the browser, each primitive becomes separate Canvas2D calls (`beginPath`/`moveTo`/`lineTo`/`stroke` for segments; `arc`/`fill` with `globalCompositeOperation = "lighter"` for circles), so JS path overhead can dominate even when native step time is small.

## 3. Internal Resolution Caps for Heavy Fields

Per-pixel or per-cell simulations bound their internal work independently of the display canvas size:

| Simulation | Internal resolution / bound | Notes |
| --- | --- | --- |
| `fluid` | `nx = clamp(w / scale, 32, 200)`, `ny = clamp(h / scale, 32, 160)` | D2Q9 populations (`f`, `f_next`), `solid` mask, `dye` scalar |
| `quantum` | Fixed `128x128` complex grid | Two 2D radix-2 FFTs per step |
| `reaction` | Aspect-preserving grid, max dimension 180 (`clamp(32, 180)`) | `steps_per_frame` clamped to `1..12` |
| `lenia` | Aspect-preserving grid, max dimension 150 (`clamp(32, 150)`) | Kernel radius `4..20`; substeps clamped to `0..8` |
| `physarum` | Fixed `160x120` trail grid (`GW = 160`, `GH = 120`) | Agent count `200..12000` |
| `electrostatic` | Fixed `128x96` grid (`GW = 128`, `GH = 96`) | SOR relaxation |
| `celauto` | Fixed `140x100` grid (`GW = 140`, `GH = 100`) | Up to 32 steps per frame |
| `blackhole` | Render grid width capped at 220, height capped at 400 | Scaled to output resolution |
| `raymarch3d` | Render grid capped at 180 on each axis | `detail_steps` clamped to `16..96` |
| `wave` | Solves at simulation `width x height` | CFL substepping, `max_courant = 0.45`, substeps clamped to 64 |
| `erosion` | Solves at simulation `width x height` | `droplets_per_frame` clamped to `1..256` |
| `chladni` | Solves at simulation `width x height` | Eigenmode index `m` capped at 14 |
| `traffic` | Fixed ring `ROAD_LEN` cells per lane | Multi-lane Nagel-Schreckenberg CA |
| `epidemic`, `falling_sand`, `dla` | Grid dimensions derived from canvas size via `grid_dims` | Resampled to output on render |

## 4. Spatial Acceleration and Numerics

- **N-body (`nbody`)**: `N <= 32` uses exact pairwise direct sum `O(N^2)`. For `N > 32`, a 2D quadtree over the body bounding box is built in a flat `Vec` arena, subtree mass and center of mass are aggregated, and each body traverses the tree using `w^2 < theta^2 * r^2` (default `theta = 0.55`). Integration uses kick-drift-kick symplectic leapfrog; total energy is recomputed every 6 steps.
- **SPH (`sph`)**: Spatial hash grid with cell size `h_rad.max(4.0)`; neighbor pairs are collected by scanning the 3x3 surrounding cells before Poly6 density, Spiky pressure, and viscosity kernels. Particle speed is capped at 900.
- **Boids (`boids`)**: Vision-radius neighbor checks scale quadratically with the configured boid count (`40..600`) unless counts and trail lengths are reduced.
- **Hard disks (`hard_disks`)**: Elastic disk-disk collision checks are pairwise `O(N^2)` per step.
- **Cloth (`cloth`)**: Verlet integration runs constraint passes over structural, shear, and bend springs; cost multiplies with constraint iterations and spring count.
- **FFT (`math::fft`)**: Radix-2 Cooley-Tukey `fft1d` and `fft2d`. `quantum` performs a half-step potential phase, forward 2D FFT, kinetic phase multiplication (`sin_cos()` per cell), inverse 2D FFT, and half-step potential phase each step (`O(N^2 log N)`), plus a spectral kinetic-energy pass.
- **Wave (`wave`)**: Explicit finite-difference stencil with CFL-limited substepping (`n_sub = raw_steps.clamp(1, 64)`).
- **Reaction / Lenia / Physarum**: Fixed or capped 2D grids with toroidal or bounded stencils; `reaction` and `lenia` multiply cost by their per-frame substep count.

## 5. Profiling and Validation Commands

Always build `aether-cli` in release mode (`cargo build --release -p aether-cli`) before measuring:

```powershell
# Single pass across all registered simulations at 640x480, seed 1337
.\target\release\aether-cli.exe bench 60

# Multi-repeat timing suite: min / median / mean msPerStep, renderMs, buffer bytes
.\target\release\aether-cli.exe bench-suite 60

# Numerical convergence study: RK4 order, Velocity Verlet drift, FFT scaling, figure-8 drift
.\target\release\aether-cli.exe convergence

# Preset sweep with metrics and energy/norm extraction
.\target\release\aether-cli.exe report bench_report.json

# Smoke checks across all simulations
.\target\release\aether-cli.exe check-all
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe fuzz 8

# Render gallery and single frame export
.\target\release\aether-cli.exe gallery gallery
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
```

- `bench` times `steps` calls to `engine.step(1.0 / 60.0)` and one `engine.render(...)` with `std::time::Instant` and prints JSON plus a table.
- `bench-suite` repeats runs per simulation and reports `minMsPerStep`, `medianMsPerStep`, `meanMsPerStep`, `renderMs`, `renderMode`, and `outputBufferBytes`.
- `convergence` measures observed RK4 order on a harmonic oscillator, Velocity Verlet max/final energy drift and order, FFT round-trip error and `ns/(N log N)` scaling for sizes 256..16384, and N-body figure-8 energy drift samples.
- Native timings cover Rust step and render work only. Browser frame time additionally includes JS typed-array views, `ImageData` upload, `putImageData`, `drawImage`, Canvas2D stroke/fill calls, metrics JSON polling, and compositing.

## 6. Known Limits

- A single global `Mutex<AetherEngine>` means one active simulation per WASM instance; there is no multi-threaded stepping, SIMD, or WebGL/GPU backend.
- DrawList rendering degrades with long trails and high body/particle counts because every primitive becomes an individual Canvas2D call and `rgba(...)` string; additive circles also pay per-circle composite state changes.
- Field rendering pays `O(width * height)` RGBA conversion plus an `ImageData` upload each frame; per-pixel simulations (`blackhole`, `raymarch3d`) are CPU-bound and rely on their internal resolution caps to stay interactive.
- Scalar transcendental calls (`sin_cos`, `exp`, `sqrt`) in `quantum`, `raymarch3d`, `blackhole`, and particle integrators dominate hot loops.
- Step-time spikes can occur in `sandpile` during large cascading avalanches, in `wave` at high wave speeds (CFL substeps), and in `reaction`/`lenia` at high substep settings.
- Quadratic `O(N^2)` scaling remains in `boids` and `hard_disks`; Barnes-Hut `nbody` cost shifts from tree build to traversal as `theta` decreases.
- Determinism is guaranteed per target and build profile; native `x86_64` and `wasm32-unknown-unknown` can differ in last-bit floating-point results due to FMA contraction and transcendental implementations.
- Five registered simulations (`chaos_map`, `em_wave`, `soliton`, `vortex`, `wildfire`) are currently metadata stubs with no stepping or rendering work.
- Do not publish fabricated timings; record hardware, OS, Rust version, resolution, seed, preset, and step count alongside any measured table.
