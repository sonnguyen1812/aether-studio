# Aether — Computational Physics & Chaos Studio

**Aether** is a zero-dependency computational physics studio that runs both natively and in the browser. A pure safe Rust simulation core compiles to `wasm32-unknown-unknown` through a hand-written C ABI (no `wasm-bindgen`) and drives a vanilla ES-module Canvas2D front end—no external crates, no frontend build step, and no runtime frameworks.

The project brings **89 registered and implemented simulations** across 23 scientific disciplines—from Barnes–Hut N-body gravity and D2Q9 lattice Boltzmann fluid dynamics to split-step Fourier quantum mechanics, relativistic optics, chaotic attractors, morphogenesis, and *Physarum polycephalum* adaptive networks—inside an interactive, inspectable studio built for exploration, teaching, and scientific prototyping.

## At a Glance

| Dimension | Summary |
| --- | --- |
| Simulation catalog | 89 implemented simulations across 23 categories |
| Engine stack | Pure safe Rust (`aether-core`) + `wasm32-unknown-unknown` C ABI |
| Browser client | Vanilla ES modules + Canvas2D + Service Worker PWA |
| Rendering modes | RGBA field buffers (12 scientific colormaps) + `DrawList` primitives |
| Interface | Bilingual Vietnamese / English, dark copper & Archive Paper themes |
| Native tooling | Headless CLI (`aether-cli`) + zero-dependency HTTP server (`aether-server`) |

## Project Highlights

- **Zero-dependency architecture**: pure safe Rust core, custom WASM C ABI, zero-dep CLI and HTTP server, and framework-free browser studio—self-contained and auditable from top to bottom.
- **23 scientific disciplines**: Gravity, Fluid, Waves, Chaos, Patterns, Chemistry, Electromagnetism, Magnetism, Plasma, Fractals, Quantum, Statistical, Mechanics, Emergence, Biology, Optics, Growth, Complex Systems, Neuroscience, Geophysics, Acoustics, Thermodynamics, and Relativity.
- **Dual rendering pipeline**: field simulations write RGBA pixels mapped through 12 scientific colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`); particle and vector simulations emit flat `f32` `DrawList` segment/circle buffers rendered directly on Canvas2D.
- **Bilingual VI/EN studio**: full Vietnamese/English localization (`?lang=vi|en`, `L` shortcut) covering UI labels, controls, presets, metric names, descriptions, and physics explanations.
- **Guided understanding**: every simulation exposes its governing equation, curated presets, live metrics, pointer interaction, and a "Phenomenon & Explanation" (`Hiện tượng & Giải thích`) panel explaining the observed physics.

## Deep Dive: *Physarum polycephalum* (`slime_mold`)

Alongside the catalog, Aether includes a dedicated four-mode research model of *Physarum polycephalum* on a `160 × 120` toroidal grid (`copper` colormap default), distinct from the single-mode `physarum` emergence demo. All four modes share one parameter panel, five presets, live metrics, and notebook/export tools:

1. **Foraging (`foraging`)**: Jones (2010) three-sensor Physarum Transport System (PTS). Up to 8,000 agents sample trail at front, left, and right sensors (`sensor_angle_deg`, `sensor_offset`), steer by `turn_angle_deg`, deposit trail, and evolve a diffusing, decaying chemoattractant field to build reticular vein networks between three food blobs. Left-drag stamps food; right-drag stamps repellent. The `chemotaxis` preset adds a vertical repellent strip to contrast positive attraction with aversion.
2. **Maze Solver (`maze`)**: Tero–Kobayashi–Nakagaki (2007) adaptive flow network on a braided `48 × 32` maze (`23 × 15` logical cells). A 30-sweep SOR pressure solve enforces Kirchhoff conservation and Poiseuille flux `Q = (D/L)Δp`; shear-driven conductance adaptation `dD/dt = |Q|^γ − μD` prunes dead ends and converges `path_length` toward the shortest route.
3. **Shuttle Streaming (`streaming`)**: peristaltic pressure-source graph (`16 × 12`, 356 edges) with `r⁴` Poiseuille conductance, wall-shear proxy `|Q|/r³` radius adaptation, and Kuramoto phase-coupled oscillators (`K = 0.8`) producing periodic reversals while tracking `mean_flow`, `flow_reversal`, and `sync_order`.
4. **Memory & Habituation (`memory`)**: periodic bitter-barrier protocol with a 6-on/2-off strip schedule, withheld-window anticipation pulse, spontaneous recovery during off cycles, and live `habituation` / `anticipation` telemetry.

Five presets—`foraging_network`, `chemotaxis`, `maze`, `shuttle`, and `habituation`—pair with five guided experiments and full literature references in [docs/slime-mold.md](slime-mold.md).

## Interactive Studio Features

- **Telemetry & data capture**: live metric pills, primary telemetry plot, and a dedicated metrics history chart (last 90 samples) with one-click CSV export (`aether-<sim>-telemetry.csv`), clipboard CSV copy, and a 200 ms background CSV recorder.
- **Shareable state links**: simulation ID, colormap, preset, and non-default parameters serialize live into the URL hash (`#sim=...&colormap=...&preset=...&p.<key>=...`) with a Share / Copy Link button.
- **Command palette (`Ctrl+K`)**: keyboard-driven search across all 89 simulations and studio actions, paired with `/` sidebar search, favorites (`S`), recents, `?` shortcut overlay, and fullscreen (`F`).
- **Export & Lab Notebook**: PNG frame export (`aether-<sim>.png`), full state JSON export/import with validation and clamping, and a persistent `localStorage` Lab Notebook (up to 40 snapshots with restore, delete, and export/merge).
- **Craft & offline support**: dark oxidized-copper and Archive Paper light themes (`T`), self-hosted Newsreader and IBM Plex typography, accessible keyboard/ARIA controls, and service-worker offline caching (`aether-v3`).

## Architecture

Aether is organized as a compact four-crate Rust workspace plus a static browser client:

```text
crates/
├── aether-core/      # Pure safe Rust engine: math, contracts, 89 sims, tests
├── aether-wasm/      # wasm32-unknown-unknown C ABI wrapper (no wasm-bindgen)
├── aether-cli/       # Headless runs, benchmarks, convergence, validate, fuzz, gallery
└── aether-server/    # Zero-dependency HTTP/1.1 static + /api/sims + /health server
web/                  # Vanilla ES modules, Canvas2D studio, i18n, SW, WASM binary
tests/                # Node 22+ ESM checks: wasm_abi.mjs, ui_e2e.mjs
tools/                # PowerShell scripts: build-wasm, check-all, credit_watch
docs/                 # Architecture, physics, simulations, guides, benchmarks
```

- **`crates/aether-core`**: provides `Vec2`/`Vec3`, seeded RNG, RK4, Velocity Verlet, symplectic kick-drift-kick leapfrog, radix-2 1D/2D FFT, value noise/fBm, the `Simulation` trait, `DrawList` buffers, colormaps, and JSON metadata/metrics serializers.
- **`crates/aether-wasm`**: wraps a single global `Mutex<AetherEngine>` with pointer/length getters into WASM linear memory and a 4096-byte scratch buffer; JS recreates typed-array views after memory growth.
- **Numerical breadth**: D2Q9 LBM, Barnes–Hut quadtree, Yee FDTD with CFL and absorbing boundaries (Mur/sponge), SOR vorticity–streamfunction, SPH spatial hashing, Lennard-Jones MD, Metropolis/checkerboard/Kawasaki/Wolff Monte Carlo, Strang split-step Fourier, Cahn–Hilliard spectral solver, and PTS/Tero–Nakagaki networks.

## Validation & Testing Rigor

- **Rust test suite (`cargo test --workspace`)**: unit and integration tests across physics invariants, conservation laws, determinism, presets, and rendering—including RK4 convergence against refined references, symplectic energy drift bounds, unitary quantum norm conservation, detailed balance, MHD divergence control, and diffraction scaling.
- **Headless CLI checks**: `aether-cli check-all`, `validate`, and deterministic `fuzz` stress every registered simulation across parameters and pointer inputs for finite metrics and valid buffers; `convergence` verifies integrator order, FFT scaling, and figure-8 energy drift; `bench-suite` and `report` measure timings without hard-coded claims.
- **WASM ABI test (`tests/wasm_abi.mjs`)**: zero-dep Node 22+ ESM check of exported functions, scratch-buffer bounds, metadata, parameter/preset/pointer calls, RGBA and DrawList buffers, metrics JSON, and post-growth memory views.
- **Browser E2E smoke test (`tests/ui_e2e.mjs`)**: zero-dep Node 22+ check against a live `aether-server` verifying app boot, simulation list, transport, export/random controls, and zero console/page errors.
- **Unified pipeline**: `tools/check-all.ps1` runs tests, WASM build, ABI verification, and release builds; add `-Ui` for the browser smoke test.

## Documentation Ecosystem

- [README.md](../README.md) & [README.vi.md](../README.vi.md) — project overview, full 89-simulation catalog, CLI, and quick start.
- [docs/architecture.md](architecture.md) — engine contracts, render modes, and WASM ABI.
- [docs/physics.md](physics.md) & [docs/numerical-methods.md](numerical-methods.md) — governing equations, invariants, and implemented solvers.
- [docs/simulations.md](simulations.md) & [docs/simulations-extended.md](simulations-extended.md) — per-simulation controls, presets, metrics, and experiments.
- [docs/slime-mold.md](slime-mold.md) & [docs/slime-mold-vi.md](slime-mold-vi.md) — four-mode *Physarum* model reference and citations (EN/VI).
- [docs/user-guide.md](user-guide.md), [docs/experiments.md](experiments.md), & [docs/design.md](design.md) — studio controls, guided challenges, and visual system.
- [docs/benchmarks.md](benchmarks.md), [docs/performance.md](performance.md), & [CHANGELOG.md](../CHANGELOG.md) — benchmark methodology, runtime architecture, and version history.

## Quick Start

```powershell
# Build the WASM engine into web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# Run Rust tests and verify the WASM C ABI (Node 22+)
cargo test --workspace
node tests/wasm_abi.mjs

# Build and start the local studio server (defaults: port 4173, web root web/)
cargo build --release -p aether-cli -p aether-server
.\target\release\aether-server.exe 4173 web

# Open http://127.0.0.1:4173/ in a browser, or run the full check pipeline:
powershell -NoProfile -File tools/check-all.ps1 -Ui
```
