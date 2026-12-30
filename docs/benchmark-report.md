# Aether Architecture Performance Report

This document provides a qualitative engineering analysis of Aether's performance characteristics across its native Rust core and WebAssembly target. **No measured numbers are fabricated**; all complexity and bottleneck notes are analytical estimates meant to guide profiling and optimization.

## 1. WASM Release Build and Runtime Architecture

- The simulation core lives in `crates/aether-core` with zero external crate dependencies and compiles for both native (`aether-cli`, `aether-server`) and `wasm32-unknown-unknown` (`crates/aether-wasm`).
- Workspace release profile sets `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, and `strip = true`, maximizing inlining and shrinking the `.wasm` artifact at the cost of longer compile times.
- `tools/build-wasm.ps1` runs `cargo build --release --target wasm32-unknown-unknown -p aether-wasm` and copies `aether_wasm.wasm` to `web/aether_core.wasm`.
- `crates/aether-wasm` exposes a plain C ABI without `wasm-bindgen` over a single `OnceLock<Mutex<AetherEngine>>`. Field pixels and drawlist primitives are written directly into WASM linear memory and read via pointer/length getters, avoiding JSON serialization of per-frame geometry.
- Because `wasm.memory.buffer` detaches when Rust grows memory, JavaScript recreates `Uint8Array`/`Float32Array` views per frame. WASM execution is single-threaded behind the global mutex and does not enable SIMD or threads by default.

## 2. Fixed Grids vs Canvas Resolution

- `web/app.js` clamps device pixel ratio to `2` and minimum stage size to `200x200` CSS px; `aether_resize(stageW, stageH)` receives CSS pixel dimensions.
- Many field simulations bound step work with fixed or capped internal grids independent of display size:
  - `fluid`: D2Q9 `nx = clamp(w/scale, 32, 200)`, `ny = clamp(h/scale, 32, 160)`.
  - `maxwell_2d`: fixed `128x96` (`12,288` cells) with five `Vec<f32>` buffers (`ez`, `hx`, `hy`, `eps`, `damp`).
  - `rayleigh_benard`: fixed `64x40` (`2,560` cells) with `temp`, `vort`, `psi`, `nt`, `nv`.
  - `ising_3d`: fixed cubic lattice `L = 10` (`10^3 = 1,000` `i8` spins).
  - `lenia`: aspect-preserving grid capped at max dimension `150` (`32..150`).
  - `slime_mold`: fixed `160x120` trail grid (`19,200` cells), `48x32` maze (`1,536` nodes), and `16x12` streaming network (`192` nodes, `356` edges).
  - `plasma_pic`: `200..400` particles on a fixed `64`-cell (`NCELL = 64`) 1D field grid.
- In contrast, `seismic` (9 staggered-grid FDTD arrays), `wave`, `erosion`, and `chladni` solve directly at `width x height`, so larger canvases linearly increase both step and render cost.
- Field rendering (`renderMode = 0`) always resamples or extracts into an RGBA buffer of `width * height * 4` bytes and scans every output pixel in `write_field`, keeping render cost `O(width * height)` even for small internal grids.

## 3. Per-Frame Step Budgets (60 Hz = 16.67 ms)

- Substeps per `step(dt)` call are clamped per simulation:
  - `seismic`: `n_sub = ceil(total_dt_req / sub_dt).clamp(1, 8)`; each substep performs five full-grid passes (velocity, normal stress, shear stress, free surface, sponge damping) plus one diagnostic pass per step (~41 grid passes/frame at the clamp).
  - `maxwell_2d`: fixed `4` substeps per step, each updating `hx`, `hy`, and `ez` over `128x96` (12 grid passes/frame).
  - `rayleigh_benard`: `substeps = ceil(total / h_max).clamp(1, 64)`; each substep runs `10` SOR iterations for `∇²ψ = −ω` on `64x40` plus one vorticity/temperature update pass.
  - `lenia`: accumulator-driven substeps clamped to `0..8`; each substep convolves the grid with a radial ring kernel of radius `4..20`.
  - `ising_3d`: `sweeps` clamped to `1..10` (default `4`), each proposing `1,000` random spin flips with a 26-entry `exp` lookup table, followed by `compute()` scanning `6 * 1,000` neighbor links.
  - `plasma_pic`: `nsub = ceil(total / dt).max(1)`; each substep runs a leapfrog particle push, `O(n)` CIC deposition, and `O(64)` field integration.
  - `slime_mold`: `maze` mode runs `30` SOR iterations (ω = 1.5) with per-edge `powf` conductance updates and BFS; `streaming` runs `20` SOR iterations plus Kuramoto coupling; `foraging`/`memory` default to `3,500` agents.
- Frame cost combines WASM/native stepping with rendering; in the browser it adds JS loops, `ImageData` upload/`drawImage`, or `rgba(...)` formatting and `Path2D` stroke/fill buckets.

## 4. Typical Hotspots

- **`seismic`**: heaviest native/WASM step workload due to uncapped `width * height * n_sub`, plus a double scan for peak speed and normalization in `render_field`.
- **`fluid`**: two passes over `nx * ny * 9` `f32` populations (in-place BGK collision + pull streaming with bounce-back), bilinear dye advection, and field statistics scans.
- **`maxwell_2d`**: 12 full-grid passes per step over `12,288` cells with `eps` division and clamping; memory-bandwidth bound.
- **`rayleigh_benard`**: SOR loop (10 iterations/substep × up to 64 substeps) with per-cell modulo indexing `(x + GX - 1) % GX`.
- **`lenia`**: `O(gw * gh * |kernel|)` convolution (hundreds of kernel taps at radius 13) multiplied by up to 8 substeps.
- **`boids`**: `O(N^2)` vision-radius neighbor checks (`40..600` boids), per-step `Vec` allocation for forces, and trail drawlist emission.
- **`sph`**: spatial hash (`cell = h_rad.max(4.0)`) scanning 3x3 cells, but still allocating a `Vec` of neighbor pairs each step.
- **`plasma_pic`**: per-particle `rem_euclid` wrapping and field interpolation; `deposit_and_field` uses stack arrays `[f64; 64]`.
- **`slime_mold`**: `foraging`/`memory` invoke multiple `sin`/`cos` calls per agent, allocate a `rands` `Vec`, run a 19,200-cell toroidal diffusion pass, and scan the grid twice for metrics; `maze` pays per-edge `powf`.
- **`ising_3d`**: `1,000 * sweeps` proposals with 3D modulo indexing and table lookup, plus full `compute()` per step.
- **DrawList rendering**: `web/app.js` formats `rgba(...)` strings and builds `Map<string, Path2D>` buckets per frame; for high primitive counts (e.g. `percolation` up to ~27.6k), JS/Canvas2D can dominate over native stepping.

## 5. Memory Layout and Allocations

- Field simulations use flat `Vec<f32>` (struct-of-arrays) with double buffering (`f`/`f_next`, `temp`/`nt`, `trail`/`trail_next`) swapped via `std::mem::swap` without reallocation.
- `fluid` stores `f` of length `n * 9`, `solid: Vec<u8>`, and `dye: Vec<f32>`; `maxwell_2d` and `rayleigh_benard` keep fixed-length `Vec<f32>` state arrays.
- DrawList output uses flat `f32` arrays: segments (`8` floats: `x1,y1,x2,y2,r,g,b,a`) and circles (`7` floats: `x,y,radius,r,g,b,a`).
- Several hot paths still allocate heap `Vec`s per step: `forces` in `boids`, `pairs` in `sph`, `rands` in `slime_mold::step_pts`, temporaries in `mhd::solve_poisson`, `spiked` in `izhikevich_network`, and `acc` in `coupled_pendulums`. These drive allocator churn and step-time jitter.

## 6. Deterministic RNG

- `crates/aether-core/src/math/rng.rs` provides `Rng` using xorshift64* (`next_u64`), mapping the top 53 bits to `f64`/`f32`, plus `range`, Box-Muller `gaussian`, and `shuffle`.
- A few simulations use local LCGs (`rayleigh_benard`, `plasma_pic`, `slime_mold`). Benchmarks use seed `1337`; identical seed, resolution, preset, and pointer event sequences reproduce identical metrics and buffers per target.
- Cross-target caveat: native `x86_64` and `wasm32-unknown-unknown` may differ in last-bit floating-point results due to FMA contraction and transcendental implementations.

## 7. Optimization Opportunities

- **SIMD (`wasm128` / AVX2)**: vectorize regular stencil loops (`maxwell_2d`, `fluid` collision/streaming, `seismic`, `rayleigh_benard`, `turing`, `reaction`).
- **Loop fusion and tiling**: fold `field_stats`/diagnostic scans into update passes; cache-tile `lenia` and large grids to reduce memory traffic.
- **Scratch-buffer reuse**: hoist reusable `Vec` buffers (`forces`, `pairs`, `rands`, `spiked`) out of `step()`; eliminate temporary `Vec`s in `mhd`.
- **Spatial hashing**: extend spatial hashing to `boids`, `hard_disks`, and `kelvin_helmholtz` to cut `O(N^2)` toward `O(N)` (as already done in `sph`).
- **Math and indexing**: use lookup tables or fast approximations for `sin_cos`/`exp`/`atan2` in `slime_mold`, `gpe`, and `seismic`; replace inner-loop modulo with boundary handling or padding in `rayleigh_benard` and `ising_3d`.
- **Rendering and UI**: keep `metrics` polling throttled (160 ms), quantize drawlist colors/alpha to reduce `Path2D` bucket count, or move drawlist rasterization to `Float32Array`/WebGL. Consider FFT convolution for `lenia` and a WebGL/GPU path for large fields.

## 8. Reproducing Benchmarks with `aether-cli`

Always build the release binary and record CPU, RAM, OS, `rustc --version`, resolution, seed, and step count:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build --release -p aether-cli
.\target\release\aether-cli.exe bench-suite 60
.\target\release\aether-cli.exe bench 60
.\target\release\aether-cli.exe convergence
.\target\release\aether-cli.exe metrics seismic --steps 60 --width 640 --height 480 --format json
.\target\release\aether-cli.exe report report.json
```

- `bench [steps]` times `engine.step(1/60)` and `engine.render` at `640x480`, seed `1337`, default 60 steps.
- `bench-suite [steps]` runs 3 fresh-engine repeats and reports `min/median/meanMsPerStep`, `renderMs`, `renderMode`, and `outputBufferBytes` — use this for published tables.
- `convergence` checks RK4 order, Velocity Verlet drift, FFT round-trip scaling `256..16384`, and per-simulation conservation studies.
- `validate`, `check-all`, and `fuzz` verify buffer finiteness and invariants across all registered simulations.
- For browser frame cost, build WASM with `tools/build-wasm.ps1` and profile `aether_step`, `aether_render`, `ImageData`/`Path2D` work, and the full `requestAnimationFrame` callback in DevTools.
