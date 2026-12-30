# Aether — One-Page Executive Summary

**Aether** is a zero-dependency computational physics and chaos studio that runs both natively and in the browser. A pure safe Rust simulation core compiles to `wasm32-unknown-unknown` through a hand-written C ABI (no `wasm-bindgen`) and drives a vanilla ES-module Canvas2D front end—no external crates, no frontend build step, no runtime frameworks.

## What It Is

- **Engine stack**: `aether-core` (pure safe Rust: `Vec2`/`Vec3`, seeded RNG, RK4, Velocity Verlet, symplectic leapfrog, radix-2 1D/2D FFT, value noise/fBm, 12 scientific colormaps), plus `aether-wasm`, `aether-cli`, and `aether-server`.
- **Dual rendering**: field simulations write RGBA pixels; particle/vector simulations emit flat `f32` `DrawList` segment/circle buffers rendered on Canvas2D.
- **89 registered, implemented simulations** across 23 disciplines—from Barnes–Hut N-body gravity and D2Q9 lattice Boltzmann fluids to split-step Fourier quantum mechanics, chaotic attractors, morphogenesis, and *Physarum polycephalum* adaptive networks.

## Bilingual UI & Explanations

- **Vietnamese / English localization** (`?lang=vi|en`, `L` shortcut) covering labels, controls, presets, metric names, descriptions, and physics explanations.
- **Guided understanding**: every simulation exposes its governing equation, curated presets, live metrics, pointer interaction, and a live "Phenomenon & Explanation" (`Hiện tượng & Giải thích`) panel.

## Deep Dive: *Physarum polycephalum* (`slime_mold`)

A dedicated four-mode research model on a `160 × 120` toroidal grid (`copper` colormap), distinct from the single-mode `physarum` emergence demo. All four modes share one parameter panel, five presets, live metrics, and notebook/export tools:

1. **Foraging** — Jones (2010) three-sensor Physarum Transport System; up to 8,000 agents build vein networks.
2. **Maze Solver** — Tero–Kobayashi–Nakagaki (2007) adaptive flow network converging on shortest paths.
3. **Shuttle Streaming** — peristaltic pressure-source graph with Kuramoto phase-coupled oscillators.
4. **Memory & Habituation** — periodic bitter-barrier protocol with anticipation and habituation telemetry.

Five presets (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`) pair with guided experiments and literature references in [docs/slime-mold.md](slime-mold.md).

## Interactive Studio Features

- **Telemetry & export**: live metric pills, telemetry plot, metrics history chart with CSV export, PNG frame export, and JSON state export/import.
- **Shareable state links**: simulation, colormap, preset, and parameters serialize live into the URL hash.
- **Command palette (`Ctrl+K`)**, `/` sidebar search, favorites (`S`), recents, `?` shortcut overlay, fullscreen (`F`).
- **Lab Notebook**: persistent `localStorage` snapshots with restore, delete, and export/merge.
- **Craft & offline**: dark oxidized-copper and Archive Paper themes (`T`), self-hosted fonts, accessible ARIA controls, service-worker offline caching (`aether-v3`).

## Verification

- **`cargo test --workspace`** — physics invariants, conservation laws, determinism, presets, rendering, RK4 convergence, symplectic drift bounds, unitary norm conservation.
- **Headless CLI** — `check-all`, `validate`, and deterministic `fuzz` stress every simulation; `convergence`, `bench-suite`, and `report` verify order, scaling, and timings.
- **`node tests/wasm_abi.mjs`** — Node 22+ ESM check of exported ABI, buffers, metadata, and post-growth memory views.
- **`node tests/ui_e2e.mjs`** — Node 22+ browser smoke test against a live server (boot, list, transport, export, zero console errors).
- **Unified pipeline**: `tools/check-all.ps1` (add `-Ui` for the browser test).

## How to Run

```powershell
powershell -NoProfile -File tools/build-wasm.ps1      # build WASM engine into web/aether_core.wasm
cargo test --workspace                                # Rust unit + integration tests
node tests/wasm_abi.mjs                               # verify WASM C ABI
cargo build --release -p aether-cli -p aether-server  # build native CLI and server
.\target\release\aether-server.exe 4173 web           # serve the studio
# Open http://127.0.0.1:4173/
```

## Key Links

- [README.md](../README.md) · [README.vi.md](../README.vi.md) — overview, 89-simulation catalog, CLI.
- [docs/project-showcase.md](project-showcase.md) — detailed project highlights.
- [docs/architecture.md](architecture.md) · [docs/physics.md](physics.md) — engine contracts, equations, invariants.
- [docs/slime-mold.md](slime-mold.md) — Physarum reference and citations.
- [docs/user-guide.md](user-guide.md) · [docs/simulations.md](simulations.md) — studio controls and per-simulation reference.
- [docs/benchmarks.md](benchmarks.md) · [docs/performance.md](performance.md) — methodology and runtime architecture.
