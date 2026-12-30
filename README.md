# Aether — Computational Physics & Chaos Studio

A zero-dependency Rust workspace and browser studio for exploring computational physics in real time. The simulation engine is pure safe Rust with no external crates, compiled both natively (CLI and HTTP server) and to `wasm32-unknown-unknown` for the browser via a small C ABI. The browser studio is vanilla ES modules with Canvas2D rendering and self-hosted fonts.

## Architecture

- **`crates/aether-core`** — Pure safe Rust simulation engine (zero external crates):
  - `math/`: `Vec2`, `Vec3`, seeded `Rng`, RK4 / Velocity Verlet / symplectic leapfrog integrators, radix-2 1D/2D FFT, value noise and fBm.
  - `engine/`: `Simulation` trait, `SimMeta` / `ParamSpec` / `PresetSpec` metadata, `DrawList` flat `f32` geometry buffer, 12 scientific colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`), `AetherEngine` facade, and JSON metadata/metrics serializers.
  - `sims/`: 13 simulations (listed below).
- **`crates/aether-wasm`** — `cdylib` built for `wasm32-unknown-unknown`. Exposes a C ABI over a single global `Mutex<AetherEngine>` that writes RGBA pixels or `DrawList` float buffers directly into WASM linear memory; strings pass through a 4096-byte scratch buffer. No `wasm-bindgen`.
- **`crates/aether-cli`** — Native CLI for metadata inspection, headless runs, benchmarks, preset reports, validation, fuzzing, and PPM frame export.
- **`crates/aether-server`** — Zero-dependency HTTP/1.1 server serving `web/` and `.audit/credit_latest.json` at `/credit.json`.
- **`web/`** — Vanilla ES module browser studio (`index.html`, `app.js`, `styles.css`, self-hosted Newsreader and IBM Plex fonts, `aether_core.wasm`). Renders field simulations via RGBA `ImageData` and particle/vector simulations via Canvas2D from `DrawList` buffers. Includes controls, presets, live metrics, telemetry plot, URL hash state, and PNG/CSV export.
- **`tools/`** — PowerShell scripts for WASM builds and credit ledger monitoring.
- **`docs/`** — Architecture, physics, user guide, benchmark methodology, and simulation reference.

## Simulations (13)

| ID | Name | Category | Render Mode | Method / Notes |
| --- | --- | --- | --- | --- |
| `nbody` | N-Body Gravity | Gravity | DrawList | Barnes-Hut quadtree (direct sum for `N <= 32`), symplectic leapfrog, trails, camera pan/zoom |
| `fluid` | Lattice Boltzmann Fluid | Fluid | Field (RGBA) | D2Q9 LBM, BGK collision, streaming, bounce-back obstacles, dye advection |
| `wave` | Wave Interference | Waves | Field (RGBA) | 2D damped wave equation finite differences, harmonic sources, double-slit barrier, reflections |
| `pendulum` | Double Pendulum Chaos | Chaos | DrawList | RK4 coupled Lagrangian double pendulum, trails, sensitivity ghost ensemble |
| `lorenz` | Strange Attractors | Chaos | DrawList | RK4 on Lorenz, Rössler, Aizawa, and Thomas systems; 3D perspective projection, yaw/pitch/zoom |
| `reaction` | Reaction-Diffusion | Patterns | Field (RGBA) | Gray-Scott two-species Laplacian solver, feed/kill presets, pointer painting |
| `plasma` | Charged Particle Plasma | Electromagnetism | DrawList | Charged particles in E/B fields (ExB drift, mirror, Penning, dipole, Coulomb), trails |
| `fractal` | Fractal Explorer | Fractals | Field (RGBA) | Mandelbrot, Julia, Burning Ship, Newton; smooth escape-time coloring; pan and zoom |
| `quantum` | Quantum Wave Packet | Quantum | Field (RGBA) | 2D split-step Fourier Schrödinger solver using radix-2 `fft2d` on an N×N grid |
| `ising` | Ising Model | Statistical | Field (RGBA) | 2D Metropolis Monte Carlo with periodic boundaries, coupling `J`, field `H`, temperature `T` |
| `sandpile` | Abelian Sandpile | Statistical | Field (RGBA) | Toppling at threshold 4, avalanche tracking, self-organized criticality, grain conservation |
| `cloth` | Mass-Spring Cloth | Mechanics | DrawList | Verlet integration with structural, shear, and bend constraints; gravity, wind, tearing |
| `boids` | Boids Flocking | Emergence | DrawList | Reynolds separation, alignment, cohesion, vision radius, attractor/repeller, wrap or steer |

Field simulations (`render_field`) write RGBA pixels into `AetherEngine::pixel_buf` using scientific colormaps. DrawList simulations (`render_drawlist`) emit flat `f32` arrays in screen pixels: segments `[x1, y1, x2, y2, r, g, b, a]` and circles `[x, y, radius, r, g, b, a]`.

## Build, Test & Run

On Windows, add Cargo to `PATH` in the current PowerShell session if it is not already available:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
```

Ensure the WASM target is installed once:

```powershell
rustup target add wasm32-unknown-unknown
```

Common commands:

```powershell
# Run all Rust tests (unit + integration)
cargo test --workspace

# Build the WASM engine and copy it to web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# Build release native CLI and server
cargo build --release -p aether-cli -p aether-server

# Start the local studio server (defaults: port 4173, web root web/)
.\target\release\aether-server.exe 4173 web

# Open http://127.0.0.1:4173/
```

## CLI

Build the CLI with `cargo build --release -p aether-cli` and invoke `.\target\release\aether-cli.exe`:

```powershell
# List registered simulation IDs
.\target\release\aether-cli.exe list

# Print JSON metadata for all simulations (controls, presets, equations, colormaps)
.\target\release\aether-cli.exe meta

# Run one simulation headless at 800x600, seed 1337, dt = 1/60
.\target\release\aether-cli.exe run nbody 120 figure_eight

# Benchmark all 13 simulations at 640x480, seed 1337 (default 60 steps)
.\target\release\aether-cli.exe bench 60

# Run all simulations across presets and collect metrics/timings (optional JSON file)
.\target\release\aether-cli.exe report bench_report.json

# Smoke-check create/reset/step/render/finite metrics for every simulation
.\target\release\aether-cli.exe validate

# Deterministic random parameter and pointer stress test across all simulations
.\target\release\aether-cli.exe fuzz 8

# Export a field simulation frame to binary PPM (P6)
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
.\target\release\aether-cli.exe render quantum 60 quantum.ppm double_slit 320 240 cyanotype
```

`render` rejects DrawList simulations because they do not produce RGBA pixel buffers. `validate` and `fuzz` exit non-zero on failure. See [docs/benchmarks.md](docs/benchmarks.md) for methodology and result templates.

## WASM Build Script

`tools/build-wasm.ps1` adds Cargo to `PATH`, builds `aether-wasm` in release mode for `wasm32-unknown-unknown`, and copies `target\wasm32-unknown-unknown\release\aether_wasm.wasm` to `web\aether_core.wasm`:

```powershell
powershell -NoProfile -File tools/build-wasm.ps1
```

The web client fetches `./aether_core.wasm` and instantiates it directly with `WebAssembly.instantiate(bytes, {})`. JavaScript reads output buffers via pointer/length getters and recreates typed-array views on each call because `wasm.memory.buffer` may detach when Rust grows memory.

## Credit Monitoring Tool

`tools/credit_watch.ps1` logs into the Delify API (`https://ai.delify.vn/api/public/login`), reads `/api/account/ledger?page=1`, computes balance, 15-minute and 60-minute spend, burn rates, and projected exhaustion hours, then writes `.audit/credit_latest.json` and appends to `.audit/credit_history.tsv`.

Credentials are read from environment variables `DELIFY_EMAIL` / `DELIFY_PASSWORD` or from `~/.delify_monitor.json` outside the repository.

```powershell
# Print current summary as JSON (also updates .audit/ unless -NoLog is passed)
pwsh -NoProfile -File tools/credit_watch.ps1 -Json

# Read-only check without writing audit files
pwsh -NoProfile -File tools/credit_watch.ps1 -NoLog -Json
```

The server maps `/credit.json` to `.audit/credit_latest.json`, and the studio header refreshes it every 15 seconds.

## Project Structure

```text
.
├── Cargo.toml
├── crates/
│   ├── aether-core/        # Pure Rust engine: math, engine contracts, 13 sims, tests
│   ├── aether-wasm/        # wasm32-unknown-unknown C ABI wrapper
│   ├── aether-cli/         # Native CLI: list, meta, run, bench, report, validate, fuzz, render
│   └── aether-server/      # Zero-dependency HTTP server for web/ and /credit.json
├── web/                    # Browser studio: index.html, app.js, styles.css, fonts, aether_core.wasm
├── tools/
│   ├── build-wasm.ps1      # Build WASM release and copy to web/aether_core.wasm
│   └── credit_watch.ps1    # Delify credit ledger monitor
├── docs/
│   ├── architecture.md     # Simulation trait, render modes, WASM ABI
│   ├── physics.md          # Governing equations and invariants per simulation
│   ├── user-guide.md       # Studio controls, shortcuts, and headless usage
│   ├── benchmarks.md       # Benchmark methodology, CLI workflow, and result template
│   └── simulations.md      # Per-simulation controls, presets, metrics, and experiments
└── .audit/                 # Generated credit_latest.json and credit_history.tsv
```

## Documentation

- [docs/architecture.md](docs/architecture.md) — engine contracts, render modes, WASM ABI.
- [docs/physics.md](docs/physics.md) — algorithms, equations, and invariants for all 13 simulations.
- [docs/user-guide.md](docs/user-guide.md) — studio layout, keyboard shortcuts, and CLI examples.
- [docs/benchmarks.md](docs/benchmarks.md) — timing and conservation methodology, CLI commands, result tables.
- [docs/simulations.md](docs/simulations.md) — detailed controls, presets, metrics, and experiment notes.
