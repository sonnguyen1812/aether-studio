# Aether FAQ

Practical answers about the Aether browser studio, localization, state sharing, offline behavior, local builds, and the credit monitor.

## How do I switch between Vietnamese and English?

The interface is bilingual (`vi` and `en`) and starts in Vietnamese.

- Click the language button `#lang-toggle-btn` in the top bar. It shows the target language (`EN` while in Vietnamese, `VI` while in English).
- Press `L` on the keyboard.
- Open a URL with `?lang=en` or `?lang=vi` to override the saved preference.

On load, Aether resolves the language in this order: URL query `?lang=...` (case-insensitive, valid codes only), `localStorage["aether-lang"]`, then `"vi"`. Switching updates `<html lang>`, persists the choice to `localStorage`, and re-renders static labels, simulation names, categories, descriptions, explanations, controls, options, presets, metric names, and the help overlay. You can also inspect or change it from `window.__aether` (`lang`, `setLang()`, `toggleLang()`).

## Why does the interface default to Vietnamese?

Aether is a Vietnamese-first bilingual studio, so `web/index.html` uses `lang="vi"`, `web/i18n.js` initializes `currentLang = "vi"`, and invalid or missing language values fall back to `"vi"`. Missing UI keys fall back to English (`en`), and a missing `explain_vi` falls back to `explain_en`, so partial translations degrade gracefully instead of breaking the UI.

## How does the "Phenomenon & Explanation" panel work?

The right rail contains `#explanation-panel` ("Hiện tượng & Giải thích" / "Phenomenon & Explanation") with `#sim-explanation[aria-live="polite"]`. `renderExplanation()` in `web/app.js` takes `simText(currentMeta).explanation`, falls back to `t("explanationEmpty")` when absent, splits the text on blank lines (`/\n\n+/`), and renders one `<p>` per paragraph. It runs when you select a simulation and when you switch language.

In Vietnamese, the panel uses `explain_vi` (falling back to `explain_en`); in English it uses `explain_en`. Translation strings live in `SIM_TRANSLATIONS` (`web/i18n_sims_1.js` … `web/i18n_sims_6.js` plus `slime_mold` in `web/i18n.js`).

## How do I share or restore a simulation state?

- **Share via URL**: Aether serializes the simulation ID, colormap, preset, and non-default parameters into the URL hash (`#sim=...&colormap=...&preset=...&p.<key>=...`) and updates it live. Click **Copy URL** (`#copy-url-btn`) to sync and copy the current link to the clipboard.
- **Export/Import State JSON**: **Export State** downloads `aether-state-<sim>-<timestamp>.json` containing `{ sim, preset, colormap, seed, params, notebook }`. **Import State** restores that file, validates the simulation ID and select options, clamps range parameters, reports invalid values via a toast, and merges its notebook (up to 40 entries).

## How does the Lab Notebook work?

The Lab Notebook (`localStorage` key `aether-notebook-v1`, max 40 entries) lives in the right rail.

- **Save snapshot** stores the simulation, preset, colormap, parameters, current metrics, and the last 12 plot samples (key, count, latest, min/max, and tail).
- **Restore** reapplies the snapshot and resets the simulation; **Delete** removes one entry; **Clear** empties the notebook.
- **Export Notebook** downloads `aether-notebook.json`.
- **Import Notebook** accepts an array, `{ snapshots }`, or `{ items }`, merges by ID, sorts newest first, and keeps up to 40 entries.

## What keyboard shortcuts are available?

| Key | Action |
| --- | --- |
| `Space` | Play / pause |
| `R` | Reset simulation |
| `.` | Single step (1/60 s) |
| `F` | Toggle fullscreen on the stage |
| `T` | Toggle dark / Archive Paper theme |
| `S` | Toggle favorite for the current simulation |
| `L` | Toggle language (VI / EN) |
| `1`–`9` | Select simulation by list index |
| `[` / `]` | Previous / next preset |
| `/` | Focus the simulation search box |
| `P` | Cycle the field colormap |
| `?` | Open / close the help overlay |
| `Escape` | Close the help overlay |

Shortcuts are ignored while focus is inside an input, select, or textarea, and when Ctrl, Cmd, or Alt is held.

## How do I add translations for a simulation?

1. Add an entry keyed by the simulation `id` to one of `web/i18n_sims_1.js` … `web/i18n_sims_6.js` (or `SLIME_MOLD_I18N` in `web/i18n.js`). Separate paragraphs with `\n\n` in `explain_vi` and `explain_en`.
2. Cover at minimum `name_vi`, `category_vi`, `desc_vi`, `explain_vi`, `explain_en`, `controls_vi`, `options_vi` (for every `select` control), and `presets_vi`.
3. If you add a new `i18n_sims_N.js` file, import it in `web/i18n.js`, merge it into `SIM_TRANSLATIONS`, and add it to `ASSETS` in `web/sw.js` while bumping `CACHE`.

Verify with `node tests/i18n_check.mjs` and `node tests/ui_e2e.mjs` (or `pwsh tools/check-all.ps1 -Ui`).

## How do I add a new UI language?

Add the code to `LANGS` in `web/i18n.js`, add a matching table to `UI_STRINGS` in `web/i18n_ui.js`, and extend `getSimText()`, `setLang()`, and `toggleLang()` (which currently branch on `vi` vs English and toggle `vi` ↔ `en`). Add fields to `SIM_TRANSLATIONS` entries and update the `#lang-toggle-btn` label/ARIA logic in `applyStaticI18n()`.

## How do I build and run Aether locally?

Aether is a zero-dependency Cargo workspace (`aether-core`, `aether-wasm`, `aether-cli`, `aether-server`) plus static ES modules in `web/`.

```powershell
# Windows: add Cargo to PATH if needed
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"

# Once: install the WASM target
rustup target add wasm32-unknown-unknown

# Run Rust tests
cargo test --workspace

# Build the WASM engine and copy it to web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1
node tests/wasm_abi.mjs

# Build and start the local server (defaults: port 4173, web root web/)
cargo build --release -p aether-cli -p aether-server
.\target\release\aether-server.exe 4173 web
```

Open `http://127.0.0.1:4173/`. `aether-server [port] [web_root]` binds `127.0.0.1:<port>`, serves `web/` for `GET`/`HEAD` only (others return `405`), exposes `/credit.json`, `GET /api/sims`, and `GET /health`. Run `node tests/ui_e2e.mjs` or `powershell -NoProfile -File tools/check-all.ps1 -Ui` for the UI smoke test.

## Why is the simulation engine compiled to WebAssembly?

`crates/aether-core` is a pure safe Rust engine with no external crates. Compiling it to `wasm32-unknown-unknown` via `crates/aether-wasm` (`cdylib`, C ABI over a single `Mutex<AetherEngine>`, no `wasm-bindgen`, 4096-byte scratch buffer for strings) lets the browser run the exact same physics code as the native CLI and server at near-native speed in real time, without duplicating physics in JavaScript or requiring a compute backend. Field simulations write RGBA pixels directly into WASM linear memory; DrawList simulations emit flat `f32` segment/circle buffers that Canvas2D draws. JavaScript recreates typed-array views on each call because `wasm.memory.buffer` can detach when Rust grows memory.

## How does offline mode and the service worker work?

`web/app.js` registers `./sw.js` on window `load`. The service worker (`web/sw.js`, cache `aether-v23`) precaches the app shell, JS modules (including `i18n*.js`), `aether_core.wasm`, manifest, favicon, and self-hosted fonts. Navigations, documents, scripts, styles, and `.html`/`.js`/`.css`/`.wasm` requests are network-first with cache fallback (falling back to `./index.html` for navigations); other same-origin and font assets are cache-first. Old caches are deleted on activate, and `skipWaiting()` plus `clients.claim()` take effect immediately.

`/credit.json` is explicitly bypassed by the service worker, so the credit badge always requires the network and stays at `Credit —` offline. When you add or change cached assets, update `ASSETS` and bump `CACHE` in `web/sw.js`.

## Where does the credit monitor come from?

The top bar badge `#credit-badge` (titled "Delify GOAT credit monitor") is populated by `fetchCredit()` in `web/app.js`, which fetches `/credit.json` with `cache: "no-store"` at boot and every 15 seconds (and on language switches). `aether-server` maps `/credit.json` to `.audit/credit_latest.json`.

That file is generated by `tools/credit_watch.ps1`, which logs into the Delify API (`https://ai.delify.vn/api/public/login`), reads `/api/account/ledger?page=1`, computes balance, 15-minute and 60-minute spend, burn rates, and projected exhaustion hours, then writes `.audit/credit_latest.json` and appends `.audit/credit_history.tsv`. Credentials come from `DELIFY_EMAIL`/`DELIFY_PASSWORD` or `~/.delify_monitor.json` outside the repo. Run `pwsh -NoProfile -File tools/credit_watch.ps1 -Json` to update it, or add `-NoLog` for a read-only check. If the fetch fails, the UI ignores the error and leaves `Credit —` visible.


## How are simulation accuracy and physics validation tested?

Aether validates physics across four layers:

- **Rust unit and integration tests (`cargo test --workspace`):** verify conservation laws and invariants per simulation. Examples include `nbody` energy drift `< 2%` on `figure_eight` (600 steps) and `< 5%` on `solar_system` (100 steps); `pendulum` energy drift `< 1e-3` over 1000 steps with zero damping; `quantum` probability norm drift `< 1e-4`; `mhd` `div B` residual `< 1e-8`; `sandpile` exact grain conservation (`grains_added = Σheight + lost_grains`); `cahn_hilliard` mean composition conservation; `percolation` spanning above `p_c ≈ 0.5927`; `fluid` mass conservation; and `seismic` P-wave speed exceeding S-wave speed (`pFront >= sFront`).
- **Numerical convergence studies (`aether-cli convergence`):** measure observed RK4 order on a harmonic oscillator, Velocity Verlet energy drift and order, 1D FFT round-trip error and `ns/(N log N)` scaling (`256..16384`), N-body figure-8 drift, and conservation/invariant studies for `soliton`, `em_wave`, `gpe`, `molecular_dynamics`, `plasma_pic`, `rigid_body`, `elastic_beam`, `spin_wave`, `heat_flow`, `shock_tube`, `cahn_hilliard`, `sine_gordon`, `bloch`, `ocean_wave`, `porous_flow`, `heat_engine`, and `relativity`.
- **Workspace smoke validation (`validate`, `check-all`, `fuzz`):** `validate` (320×240, 20 steps) and `check-all` (480×360, 15 steps) create, reset, step, render, and verify buffer dimensions/alignment/finiteness plus non-empty finite metrics for every registered simulation; `fuzz [seeds]` randomizes parameters and pointer events to catch `NaN`/`Inf`.
- **Reproducible metric probes (`aether-cli metrics <id> --steps N --preset ... --format json`):** print conservation metrics at a fixed resolution and `dt` without the UI.

Determinism holds for a fixed seed, parameters, resolution, and pointer sequence on the same target and build profile. Native `x86_64` and `wasm32-unknown-unknown` builds can differ in the last floating-point bits due to FMA contraction and transcendental implementations, so conservation invariants and qualitative behavior are validated on both targets rather than bitwise identity across them.

## Why do some simulations use fixed internal grids?

Heavy field solvers use fixed or capped internal grids so step cost stays bounded regardless of window size or display pixel ratio:

- **Fixed-grid spectral/FFT solvers:** `gpe` (`64×64`), `mhd` (`64×64`, up to ~68 2D FFTs/step at 8 substeps), `cahn_hilliard` (`64×64`, 3 FFTs/step), `fourier_optics` (`64×64`), and `quantum` (`128×128`).
- **Reaction-diffusion, biology, and statistical fields:** `turing` (`128×128`), `bz_reaction` (`128×128`), `fitzhugh_nagumo` (`96×96`), `rayleigh_benard` and `rayleigh_taylor` (`96×64`), `slime_mold` (`160×120` trail, `48×32` maze, `16×12` streaming), `physarum` (`160×120`), `electrostatic` (`128×96`), `celauto` (`140×100`), `porous_flow` (`64×64`), and `percolation` (`96×96`).
- **Raymarching and expensive kernels:** `blackhole` (render grid capped at `220×400`), `raymarch3d` (capped at `180` per axis), `mandelbulb` (`160×120`), while `reaction` and `lenia` cap their aspect-preserving grid at max dimension `180` and `150`.
- **Display-sized solvers instead:** `seismic`, `wave`, `erosion`, and `chladni` solve at simulation `width × height`, so enlarging the stage increases step cost directly.

Fixed internal grids are upscaled (nearest-neighbor or bilinear) into the output RGBA buffer, keeping simulations interactive at large canvas sizes without changing the physical grid.

## How do I run Aether offline or install it as a PWA?

- **Automatic offline cache:** on `window.load`, `web/app.js` registers `./sw.js`. The service worker (`web/sw.js`, currently cache `aether-v24`) precaches `index.html`, `manifest.webmanifest`, `styles.css`, `app.js`, all `i18n*.js` chunks, `aether_core.wasm`, `favicon.svg`, and the self-hosted font files.
- **Caching strategy:** **network-first** for navigations, HTML, JS, CSS, and WASM (fetch fresh online, fall back to cache and `./index.html` for navigations offline); **cache-first** for other same-origin and font assets.
- **Requirements:** service workers only register on `https://` or `http://127.0.0.1` / `localhost`. Run `aether-server` at `http://127.0.0.1:4173/` and load the page once online to populate the cache before going offline.
- **PWA install:** `web/manifest.webmanifest` declares `display: "standalone"`, `start_url: "./"`, and SVG icons (`favicon.svg`), so Chromium/Edge offer an **Install app** action in the address bar.
- **Offline behavior:** `/credit.json` is intentionally bypassed by the service worker, so the credit badge stays at `Credit —` offline while simulations, PNG/CSV/JSON exports, and Lab Notebook continue working. When adding or modifying cached files, update `ASSETS` and bump `CACHE` in `web/sw.js`.

## How do I switch between Vietnamese and English (L key)?

- Press **`L`** anywhere outside text inputs (`input`, `select`, `textarea`) with no modifier keys held, or click `#lang-toggle-btn` in the top bar (it shows the target language: `EN` while in `vi`, `VI` while in `en`).
- The default is Vietnamese (`vi`). On load, language resolves in order: `?lang=vi` or `?lang=en` in the URL query, then `localStorage["aether-lang"]`, then `"vi"`.
- Switching updates `<html lang>`, persists to `localStorage`, and re-renders static UI labels, simulation names/categories/descriptions/explanations, controls, presets, metrics, plots, and export buttons. You can also call `window.__aether.setLang("en")` or `window.__aether.toggleLang()` from DevTools.

## How do I export/import state JSON and metrics CSV?

- **Export State JSON (`Export State`):** downloads `aether-state-<sim>-<timestamp>.json` containing `{ sim, preset, colormap, seed, params, notebook }`.
- **Import State JSON (`Import State`):** validates `sim` and `select` options, clamps `range` parameters, reports invalid entries via a toast, merges `notebook` entries (max 40), resets the simulation, and syncs the URL hash.
- **Metrics CSV exports:**
  - **Export CSV:** downloads `aether-<sim>-telemetry.csv` with columns `timestamp_ms,iso_timestamp,<plotKey>` for the latest 90 samples of the primary metric plot.
  - **Copy metrics:** copies the current metrics table as `key,value` CSV rows to the clipboard.
  - **Record:** samples every 200 ms into `aether-recording-<sim>-<timestamp>.csv` with columns `time_s,metric_key,value` (primary plot series plus all current metrics); click again to stop and download.
  - **Metric History Export CSV (`#metric-history-csv-btn`):** downloads `metric-history-<sim>.csv` with columns `step,metric,value` (up to 300 samples).

## How do I read the new Metric History chart?

- It lives at the bottom of the right rail in `section#metric-history-panel` ("Metric History" / "Lịch sử chỉ số"), below the "Phenomenon & Explanation" panel.
- `#metric-history-canvas` (`260×96` logical size) plots the primary metric (`plotKey` / `plotValue`) on each metrics poll (throttled to 160 ms), keeping the latest `METRIC_HISTORY_MAX = 300` samples. The vertical scale auto-fits the current window's min/max, labeled on the left.
- When no finite sample is available (or after switching simulation, preset, or resetting), `#metric-history-empty` shows "No metric samples yet".
- Click **Export CSV** (`#metric-history-csv-btn`) to download `metric-history-<sim>.csv` (`step,metric,value`), or inspect the array via `window.__aether.getMetricHistory()`.

## How does the Physarum polycephalum model (`slime_mold`) differ from the older `physarum` sim?

Both use a `160×120` toroidal trail grid in field mode, but `slime_mold` (under Biology) is the full multi-mode research model while `physarum` (under Emergence) is a single-mode PTS demo:

| Aspect | `physarum` (older, Emergence) | `slime_mold` (newer, Biology) |
| --- | --- | --- |
| Modes | Single PTS multi-agent mode | Four `behavior_mode` options: `foraging`, `maze`, `streaming`, `memory` |
| Physics / solvers | 3-angle trail sensing, deposit, diffuse, decay | `foraging`: Jones (2010) 3-sensor PTS with food/repel; `maze`: Tero–Nakagaki adaptive conductance network (`48×32`, 30 SOR iterations, `dD/dt = \|Q\|^γ − μD`); `streaming`: `16×12` grid (356 edges), actomyosin pressure sources, 20 SOR iterations, Kuramoto `K=0.8`, shear-stress radius adaptation; `memory`: habituation and periodic anticipation |
| Presets | Default only | Five presets: `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation` |
| Pointer input | Basic interaction | Left-drag stamps food (radius 8), right-drag stamps repellent (ignored in `maze`/`streaming`) |
| Metrics | Basic trail field metrics | `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation` |

See `docs/slime-mold.md` and `docs/slime-mold-vi.md` for equations, parameters, and validation experiments.

## How do I use `aether-cli` and `aether-server`?

After building release binaries (`cargo build --release -p aether-cli -p aether-server`):

```powershell
# CLI examples
.\target\release\aether-cli.exe list
.\target\release\aether-cli.exe meta
.\target\release\aether-cli.exe run nbody 120 figure_eight
.\target\release\aether-cli.exe metrics slime_mold --steps 60 --preset foraging_network --format json
.\target\release\aether-cli.exe bench-suite 60
.\target\release\aether-cli.exe convergence
.\target\release\aether-cli.exe validate
.\target\release\aether-cli.exe fuzz 8
.\target\release\aether-cli.exe render fluid 120 fluid.ppm

# Server (defaults: port 4173, web root web/)
.\target\release\aether-server.exe 4173 web
```

- `aether-server [port] [web_root]` binds `127.0.0.1:<port>`, accepts `GET`/`HEAD` only (`405` otherwise), serves `web/` statically, and exposes `GET /api/sims` (all simulation metadata JSON), `GET /health` (`{"status":"ok","sims":<count>}`), and `GET /credit.json` (mapped to `.audit/credit_latest.json`).
- `aether-cli render` only accepts field-mode simulations (RGBA output written as binary PPM P6) and rejects DrawList simulations.

## What are some browser performance tips for heavy simulations?

- **Watch FPS and pause when tweaking:** `#fps-badge` shows live FPS; press `Space` to pause or `.` to single-step while changing parameters.
- **Lower heavy parameters first:** in `seismic`, reduce `time_scale`, `vp`, or `layer_contrast` (fewer CFL substeps); in `slime_mold`, lower `agents` (default 3500, up to 8000); in DrawList simulations (`percolation`, `boids`, `hard_disks`, `kelvin_helmholtz`, `molecular_dynamics`, `plasma_pic`, `lorenz`, `chua_circuit`, `rossler_attractor`, `lotka_volterra`), reduce particle/vortex counts or trail lengths (`trail_length`); in `raymarch3d`/`blackhole`/`mandelbulb`, reduce `detail_steps` or view size.
- **Shrink the stage or leave fullscreen:** `web/app.js` caps `devicePixelRatio` at `2` and passes CSS `stageW × stageH` to `aether_resize`; for display-sized solvers (`seismic`, `wave`, `erosion`, `chladni`), a smaller window or exiting fullscreen (`F`) cuts step and render cost directly.
- **Separate native vs browser cost:** compare `aether-cli bench-suite` (Rust step/render only) with Chrome DevTools Performance (WASM step, render, `ImageData`/Path2D draw, 160 ms metrics polling) to identify whether time is spent in Rust or Canvas2D/JS.

## How do I contribute and run tests with `tools/check-all.ps1`?

- **Full local check (`tools/check-all.ps1`):** prepends Cargo to `PATH` if present, then runs four steps in order and exits non-zero if any step fails:
  1. `cargo test --workspace`
  2. `pwsh -NoProfile -File tools/build-wasm.ps1`
  3. `node tests/wasm_abi.mjs`
  4. `node tests/i18n_check.mjs`
- **Browser E2E smoke test:** start `aether-server` on port `4173` serving `web/`, then run `node tests/ui_e2e.mjs`.
- **Adding a simulation:** create `crates/aether-core/src/sims/<id>.rs` implementing `Simulation` (field or DrawList rendering, finite metrics, `ParamSpec` and presets), register it in `crates/aether-core/src/sims/mod.rs` (`pub mod`, `create_sim`, `all_meta`), add translations in `web/i18n_sims_*.js`, rebuild with `tools/build-wasm.ps1`, bump `CACHE` in `web/sw.js` when cached assets change, then run `tools/check-all.ps1` plus `aether-cli validate`/`fuzz`.

## How do I troubleshoot WASM loading or initialization errors?

- `initWasm()` in `web/app.js` fetches `./aether_core.wasm`, checks HTTP status, non-empty bytes, runs `WebAssembly.instantiate(bytes, {})`, verifies the `aether_create` export, and decodes non-empty metadata JSON. On failure, the loading overlay displays the error message and a **Retry** button (re-running `boot()`).
- **Common causes and fixes:**
  1. **Opened via `file://`:** browsers block ES module imports and `fetch("./aether_core.wasm")`. Serve `web/` through `aether-server` (`http://127.0.0.1:4173/`) or another local HTTP server.
  2. **Missing, empty, or stale `web/aether_core.wasm`:** install the target once (`rustup target add wasm32-unknown-unknown`) and run `powershell -NoProfile -File tools/build-wasm.ps1`.
  3. **Stale service worker cache:** bump `CACHE` in `web/sw.js`, or unregister the service worker and clear site data in DevTools → Application, then reload.
  4. **Server returns HTML 404 instead of WASM:** verify the `web_root` argument passed to `aether-server` and that `web/aether_core.wasm` exists; run `node tests/wasm_abi.mjs` to verify the ABI directly.
  5. **Simulation-specific init failure (`aether_create` returns `0`):** the stage overlay shows an initialization error with Retry; check DevTools Console and try resetting or selecting another simulation.
