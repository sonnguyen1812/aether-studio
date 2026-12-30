# Aether Benchmarks & Validation

This document describes how Aether measures simulation step cost, render cost, conservation invariants, and determinism, and how to record results without conflating native engine timings with browser frame time.

No measured numbers are fabricated here. Fill the tables at the end from actual CLI output on your machine.

## 1. Methodology

### Step time (`simMs`, `msPerStep`)

`aether-cli bench` creates each simulation at `640x480` with seed `1337`, applies default parameters, and times `steps` calls to `engine.step(1.0 / 60.0)` using `std::time::Instant`. `run` does the same at `800x600` (seed `1337`, optional preset) and reports both total `ms` and `msPerStep`.

- This measures native Rust simulation work only: force/grid updates, integrators, constraint passes, and internal bookkeeping.
- The first steps include one-time allocations and cold caches; for stable numbers build with `--release` and take the median of at least three runs.
- A 60 Hz frame budget is `16.67 ms`. Native step time is a lower bound on frame time; browser JS, metrics polling, and Canvas2D rasterization add overhead on top.

### Render time (`renderMs`)

After the step loop, `bench` calls `engine.render(colormap_name(0))` once and times it:

- **Field mode (`renderMode = 0`)**: Rust maps the simulation grid to `width * height * 4` RGBA bytes in `pixel_buf` using the selected colormap (`viridis` in `bench`, `copper` in `run`/`render`). Cost scales with output pixel count and per-simulation field extraction (for example, curl or dye computation in fluid, iteration coloring in fractal).
- **DrawList mode (`renderMode = 1`)**: Rust clears and fills flat `f32` arrays for segments (`[x1, y1, x2, y2, r, g, b, a]`) and circles (`[x, y, radius, r, g, b, a]`) in screen pixel coordinates. Cost scales with the number of emitted primitives (bodies, trail points, springs, boids, particles).

`renderMs` excludes JS typed-array views, `ImageData` upload, `putImageData`, `drawImage`, and Canvas2D stroke/fill calls. In the browser, drawlist rendering can be slower than Rust stepping because each primitive becomes a separate Canvas2D path call.

### Energy conservation drift

For Hamiltonian systems, conservation is tracked as relative drift from the initial total energy:

```text
drift_pct = (E(t) - E(0)) / |E(0)| * 100
```

- **N-body (`nbody`)**: total energy = kinetic + softened gravitational potential. `step()` recomputes energy every 6 steps and stores `drift_pct`. The kick-drift-kick symplectic leapfrog bounds long-term energy error, with drift scaling roughly as `dt^2` and depending on softening `epsilon`, Barnes-Hut opening angle `theta`, and close encounters. Unit tests require `< 2%` drift on `figure_eight` over 600 steps and `< 5%` on `solar_system` over 100 steps.
- **Double pendulum (`pendulum`)**: total mechanical energy under RK4 integration; unit tests require `< 1e-3` drift over 1000 steps. Increasing damping intentionally removes energy, so drift checks should use zero damping.
- **Plasma (`plasma`)**: kinetic energy conservation in a static magnetic field (uniform mode).

When recording drift, always include the preset, step count, `dt`, and any softening/coupling parameters. Changing `dt` or preset changes the baseline.

### Norm and conservation invariants

- **Quantum wave packet (`quantum`)**: split-step Fourier evolution is unitary, so total probability norm `N = sum(|psi|^2) * dx^2` should remain near 1.0. Unit and integration tests require norm drift `< 1e-4` over long runs. Nonzero drift indicates boundary leakage, FFT scaling issues, or floating-point accumulation. Energy expectation drift under the harmonic trap is checked separately (`< 1e-2` relative in unit tests).
- **Abelian sandpile (`sandpile`)**: grains are conserved except when toppling at the boundary sink: `grains_added = sum(grid heights) + lost_grains`. After relaxation, every cell must be below `threshold` (default 4). The unit test checks `lost_grains == 0` and exact conservation for interior piles.
- **Lattice Boltzmann fluid (`fluid`)**: density mass conservation across non-solid cells and finite velocities over repeated steps.
- **Other checks**: wave field finiteness and bounded energy at `dt = 0.05` (CFL regression), reaction-diffusion values bounded and changing from initial seed, Ising low-temperature ordering and high-temperature disorder, cloth positions finite/bounded, boids bounded positions and order response.

### Determinism with seeds

`AetherEngine::create(id, width, height, seed)` passes the `seed` to the simulation constructor. On the same build, target, resolution, preset, parameter updates, and pointer event sequence, a fixed seed must reproduce identical metrics and output buffers:

- **Seed-dependent simulations**: `nbody` (galaxy/disk layouts), `wave` (initial phase shift), `pendulum` (sensitivity swarm initialization), `lorenz` (initial orbit sampling), `reaction` (initial spot placement), `plasma` (particle initialization and injection), `quantum` (global phase), `ising` (Monte Carlo sequence), `sandpile` (grain source choices), `boids` (initial positions and velocities).
- **Seed-independent simulations**: `fluid`, `fractal`, and `cloth` ignore the seed argument (`let _ = seed` / `_seed`). They are still deterministic for identical initial conditions, parameters, and pointer inputs.
- **Cross-target caveat**: native `x86_64` and `wasm32-unknown-unknown` builds can differ in last-bit floating-point results due to FMA contraction and transcendental implementations. Determinism guarantees apply per target and build profile; qualitative behavior and conservation invariants should hold on both.

## 2. Running Benchmarks and Checks

On Windows, add Cargo to `PATH` in the session first:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build --release -p aether-cli
```

Always benchmark the release binary (`.\target\release\aether-cli.exe`); debug builds are not representative.

### `aether-cli bench [steps]`

Benchmarks all 13 simulations at `640x480`, seed `1337`, `dt = 1/60`, default 60 steps. Prints a JSON array with `sim`, `steps`, `simMs`, `msPerStep`, `renderMs`, and `renderMode`, plus a readable table.

```powershell
.\target\release\aether-cli.exe bench 60
```

JSON fields per entry:

```json
{"sim":"<id>","steps":60,"simMs":0.0,"msPerStep":0.0,"renderMs":0.0,"renderMode":0}
```

### `aether-cli report [out.json]`

Runs all simulations across presets (default plus first preset), collects metrics, energy/norm values, and timings, writes a JSON report if an output path is given, and prints a summary. Use this to track conservation metrics alongside timings.

```powershell
.\target\release\aether-cli.exe report report.json
```

### `aether-cli validate`

Smoke validation across all 13 simulations: creates each engine, calls `reset()`, steps 20 frames, renders, and checks that metrics are finite and render output exists. Prints a summary and exits non-zero if any simulation fails.

```powershell
.\target\release\aether-cli.exe validate
```

### `aether-cli fuzz [seeds]`

Deterministic stress test across all simulations using an internal LCG to choose random valid parameter values (ranges, toggles, selects) and pointer events (`Down`, `Move`, `Up`, `Wheel`), steps each configuration, renders, and verifies that emitted float buffers and metrics are finite. Prints a PASS/FAIL JSON summary and exits non-zero on failure.

```powershell
.\target\release\aether-cli.exe fuzz 8
```

### Targeted runs and tests

```powershell
# Single simulation timing + metrics JSON at 800x600, seed 1337
.\target\release\aether-cli.exe run nbody 120 figure_eight

# Export a field frame for visual inspection (P6 PPM)
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
.\target\release\aether-cli.exe render quantum 60 quantum.ppm double_slit 320 240 cyanotype

# Full Rust test suite (unit tests, physics validation, property/fuzz tests)
cargo test --workspace
```

## 3. Result Recording Templates

Record the environment before running benchmarks: CPU model, RAM, OS version, `rustc --version`, build profile (`release`), resolution (`640x480` for `bench`), seed (`1337`), and step count.

### Timing table (`aether-cli bench`)

All values below are placeholders (`TBD`). Replace them with median values from actual runs; do not copy guessed numbers.

| Sim ID | Render Mode | Step ms (`msPerStep`) | Render ms (`renderMs`) | Headroom in 16.67 ms | Notes |
| --- | --- | --- | --- | --- | --- |
| `nbody` | DrawList | TBD | TBD | TBD | Default preset/count; tree build vs traversal |
| `fluid` | Field | TBD | TBD | TBD | Grid `nx x ny`, D2Q9 cells |
| `wave` | Field | TBD | TBD | TBD | Grid cells, finite-difference stencil |
| `pendulum` | DrawList | TBD | TBD | TBD | Small RK4 state; trails dominate render |
| `lorenz` | DrawList | TBD | TBD | TBD | RK4 + trail ring buffer |
| `reaction` | Field | TBD | TBD | TBD | `steps_per_frame x` grid cells |
| `plasma` | DrawList | TBD | TBD | TBD | Particles + trails + field markers |
| `fractal` | Field | TBD | TBD | TBD | `max_iter x` raster pixels |
| `quantum` | Field | TBD | TBD | TBD | Two 2D FFTs per step |
| `ising` | Field | TBD | TBD | TBD | Metropolis sweeps per step |
| `sandpile` | Field | TBD | TBD | TBD | Toppling relaxation work |
| `cloth` | DrawList | TBD | TBD | TBD | Spring constraints + mesh segments |
| `boids` | DrawList | TBD | TBD | TBD | Neighbor checks + trail segments |

Environment record for the table above:

```text
Date:
CPU / RAM:
OS:
rustc --version:
Profile: release
Command: .\target\release\aether-cli.exe bench <steps>
Trials (median of N): 
```

### Invariant and determinism table (`aether-cli report`, `validate`, `fuzz`)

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
| `ising` | TBD | TBD | n/a | TBD (`|m|` vs `T`) | TBD | TBD |
| `sandpile` | TBD | TBD | n/a | TBD (`added = sum + lost`) | TBD | TBD |
| `cloth` | TBD | TBD | n/a | TBD (finite positions) | TBD | TBD |
| `boids` | TBD | TBD | n/a | TBD (finite, order) | TBD | TBD |

## 4. What Limits Performance

### N-body: Barnes-Hut tree build vs direct sum

`NBodySim::compute_accelerations` switches algorithms by particle count:

- For `N <= 32`, it uses an exact pairwise direct sum (`O(N^2)`), which avoids quadtree allocation and traversal overhead.
- For `N > 32`, it builds a 2D quadtree covering the body bounding box, inserts every body, aggregates subtree mass and center of mass, and traverses the tree per body. Force approximation uses the Barnes-Hut criterion `w^2 < theta^2 * r^2` (default `theta = 0.55`).

At a given `N`, per-step cost is split between tree construction/aggregation and force traversal. Small `theta` increases traversal depth toward `O(N^2)` accuracy; large `theta` accepts more multipole error for speed. Trail updates (`push` plus `remove(0)` when the trail ring is full) and drawlist emission of trail segments also add linear work per step/render. Using a flat `Vec` arena for quadtree nodes reduces per-step heap allocations compared with boxed child arrays.

### Lattice Boltzmann fluid: grid cells

`FluidSim` derives its internal lattice size from the simulation dimensions and resolution scale:

```text
nx = clamp(width / scale, 32, 200)
ny = clamp(height / scale, 32, 160)
```

Each cell stores 9 D2Q9 populations in `f` and `f_next`, plus a `solid` mask and a `dye` scalar. Stepping performs `O(nx * ny * 9)` collision and streaming passes with boundary bounce-back, followed by bilinear dye advection. Render extraction scans all non-solid cells to compute curl, speed, or dye fields before colormap mapping. Reducing resolution scale increases `nx * ny` quadratically, and the 9-direction arrays make memory bandwidth and cache locality significant at larger grids.

### Quantum wave packet: FFT `O(N log N)`

`QuantumSim` evolves on a power-of-two `N x N` complex grid using a split-step Fourier method:

1. Half-step phase multiplication in real space (potential).
2. Forward 2D radix-2 FFT (`fft2d` on rows then columns).
3. Kinetic phase multiplication in momentum space, calling `sin_cos()` per grid cell.
4. Inverse 2D FFT.
5. Half-step real-space phase multiplication.

Each step runs two 2D FFTs (`O(N^2 log N)`) plus `O(N^2)` transcendental calls. Doubling `N` roughly doubles the log factor (~2.1x total step cost) and quadruples memory for `re`, `im`, and `potential`. Spectral kinetic-energy accumulation adds another full grid pass per step.

### Browser drawlist batching and Canvas2D overhead

DrawList simulations (`nbody`, `pendulum`, `lorenz`, `plasma`, `cloth`, `boids`) return flat `f32` arrays to JavaScript:

- `segments`: 8 floats per segment (`x1, y1, x2, y2, r, g, b, a`).
- `circles`: 7 floats per circle (`x, y, radius, r, g, b, a`).

`web/app.js` loops over each primitive and issues individual Canvas2D calls: `beginPath` / `moveTo` / `lineTo` / `stroke` for segments and `arc` / `fill` for circles, building `rgba(...)` strings per element. Circles are drawn with `globalCompositeOperation = "lighter"`. With hundreds of bodies/boids and long trails (for example, 260 bodies with 45 trail segments each), per-primitive JS loop and Canvas2D state changes can dominate frame time even when native `msPerStep` is well under 1 ms.

Practical mitigations when profiling in the browser: cap trail length, reduce body/boid/particle counts, batch strokes by color/alpha, or offload trail geometry into fewer paths. Field simulations avoid per-primitive Canvas2D overhead by uploading a single RGBA buffer via `ImageData`, though they pay `O(width * height)` pixel mapping and `putImageData`/`drawImage` scaling costs.

### Other per-simulation limits

- **Fractal**: render cost scales as `max_iter * raster pixels`; zooming into slow-converging regions increases iterations per pixel up to `max_iter`.
- **Reaction-diffusion / wave / Ising**: step cost scales with `grid cells * work per cell` (for example, `steps_per_frame` in reaction-diffusion, full grid sweep per step in wave, Monte Carlo spin flips in Ising).
- **Sandpile**: each frame's relaxation loop scales with avalanche size and cascading topples; large avalanches create step-time spikes.
- **Boids**: naive neighbor comparison is `O(N^2)` per step over the configured boid count (`40..600`), limited by vision radius checks.
- **Cloth**: Verlet constraint iterations multiply spring count (`structural + shear + bend`); tearing reduces active springs over time.
- **Plasma / pendulum / Lorenz**: particle count, trail length, and per-step `sin_cos()` / RK4 stages dominate.

## 5. Benchmarking Checklist

1. Build `--release` and verify the binary timestamp is current.
2. Close heavy background processes; on laptops, note power mode and thermal throttling.
3. Run `aether-cli bench <steps>` at least three times and record the median `msPerStep` and `renderMs`.
4. Run `aether-cli validate`, `aether-cli fuzz <seeds>`, and `aether-cli report` to confirm invariants and stability.
5. Keep the browser frame-time analysis separate from native `bench` output; measure browser FPS and Canvas2D cost separately when optimizing `web/app.js`.
6. Record exact hardware, OS, Rust version, resolution, seed, preset, and step count with every published table.
