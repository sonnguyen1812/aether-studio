# Aether — 5-Minute Live Demo Script

A timed walkthrough for presenting Aether live: launch, three physics demos, UI highlights, validation proof, and Q&A prep.

## 0. Setup (0:00–0:40)

From the repository root (a prebuilt `web/aether_core.wasm` is checked in):

```powershell
cargo build --release -p aether-server
.\target\release\aether-server.exe 4173 web
```

- Open `http://127.0.0.1:4173/` in a modern browser. Do **not** use `file://` — ES modules and WASM need HTTP.
- The studio defaults to Vietnamese; press `L` (or click **EN** in the top bar) to switch to English.
- Have the terminal and browser side by side before you start.

## Demo 1 — Slime Mold Maze Solver (0:40–2:00)

1. Press `Ctrl+K`, type `slime mold`, hit `Enter` — or pick `slime_mold` (*Slime Mold (Physarum polycephalum)*) under **Biology** in the left rail.
2. In the right rail, click preset **Maze Shortest Path** (`maze`).
3. Press `Space` to play (if not already running) and let the braided `48 × 32` maze (23 × 15 logical cells) evolve for ~30 seconds.
4. Narrate what is on screen: a Tero–Kobayashi–Nakagaki (2007) adaptive flow network with a 30-sweep SOR pressure solve enforcing Kirchhoff conservation and Poiseuille flux `Q = (D/L)Δp`, plus shear-driven conductance adaptation `dD/dt = |Q|^γ − μD`.
5. Point at **Path Length**: dead ends prune away and the metric converges toward the shortest route while **Active Veins** settle.
6. Bonus if time allows: switch to **Shuttle Streaming** and call out periodic flow reversals (`Flow Reversal`, `Sync Order`).

## Demo 2 — Double Pendulum Chaos (2:00–3:15)

1. Press `Ctrl+K`, type `double pendulum`, hit `Enter` (`double_pendulum`, *Double Pendulum Chaos*).
2. Click preset **Chaotic** in the right rail, then press `R` to restart cleanly and `Space` to play.
3. Watch the fading trail of the lower bob; set **Damping** to 0 and **Trail Length** to ~400 to keep energy clean.
4. Click the canvas to inject an angular impulse (right-click injects the opposite impulse) — the trajectory diverges visibly.
5. Call out the live pills: **Energy** stays near 1.000 (RK4 conservation), **Lyapunov Estimate** fluctuates positive, **Max Angle** spikes during full flips.
6. Quick contrast: click **Small Oscillation**, then back to **Chaotic** — same equations, tiny initial difference, radically different future.

## Demo 3 — Discrete Quantum Walk: Ballistic Spreading (3:15–4:15)

1. Press `Ctrl+K`, type `quantum walk`, hit `Enter` (`quantum_walk`, *Discrete Quantum Walk*).
2. Click preset **Hadamard Ballistic**, then `R` to reset and `Space` to play.
3. Watch the two probability peaks separate: **Spread (σ)** grows roughly linearly in time — ballistic, not diffusive.
4. Point out **Norm** staying ≈ 1.0000 (unitary evolution), with **Inverse IPR** and **Entropy** tracking delocalization.
5. Switch to **Dephased / Classical-like** (or raise **Decoherence**) and note spreading slows toward classical `√t` diffusion.

## UI Feature Highlights (4:15–4:50)

- **Metric history chart**: right rail plots the primary metric over up to 300 samples in real time; **Export CSV** downloads `metric-history-<sim>.csv`.
- **Share link**: click **Share link** in the top bar (or **Copy URL** in the Export panel) — the URL hash tracks sim, preset, colormap, and non-default parameters live.
- **Command palette (`Ctrl+K`)**: search all 89 simulations and studio actions; `↑`/`↓` to move, `Enter` to run, `Esc` to close. Also mention `/` sidebar search, `S` favorites, `?` shortcuts, `F` fullscreen, `T` theme.
- **PNG export**: right rail → **Export → Export PNG** downloads `aether-<sim>.png` of the current frame. Same panel has full state JSON export/import and the persistent Lab Notebook.

## Validation Talking Point (4:50–5:00)

> "Everything you just saw is pure safe Rust compiled to `wasm32-unknown-unknown` through a hand-written C ABI — no external crates, no `wasm-bindgen`, no frontend framework. `cargo test --workspace` checks physics invariants (RK4 convergence, energy drift bounds, unitary norm conservation, detailed balance); `aether-cli check-all`, `validate`, and deterministic `fuzz` run every registered simulation for finite metrics and valid buffers; `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` verify the WASM ABI and browser boot in zero-dependency Node. One command runs it all: `powershell -NoProfile -File tools/check-all.ps1 -Ui`."

## Q&A Prep

- **How many simulations?** 89 registered, implemented simulations across 23 scientific disciplines (gravity, fluids, chaos, quantum, patterns, biology, and more).
- **Why no wasm-bindgen / frameworks?** Zero dependencies makes the whole stack self-contained, auditable, and fast to build; the browser client is vanilla ES modules + Canvas2D.
- **How do I add a simulation?** Implement the `Simulation` trait in `crates/aether-core` (parameters, presets, metrics, step/render); see `docs/code-tour.md` and `docs/physics.md`.
- **Can it run offline / natively?** Yes — service-worker PWA caching (`aether-v3`) in the browser, plus a headless native CLI (`aether-cli`) for runs, benchmarks, convergence, and gallery export.
- **How are claims backed?** Benchmarks and convergence checks are measured by `aether-cli bench-suite` / `convergence` and `cargo test --workspace`, not hard-coded; see `docs/benchmarks.md`.
- **Where do I learn more?** `docs/guided-tour.md` (12-stop tour), `docs/quickstart.md`, `docs/slime-mold.md`, and `docs/user-guide.md`.
