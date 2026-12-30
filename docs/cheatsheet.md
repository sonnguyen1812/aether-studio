# Aether Quick Reference Cheatsheet

Aether is a browser-based computational physics studio (Rust + WebAssembly, **89 simulations** across multiple disciplines) served from `web/` with bilingual Vietnamese/English UI.

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Play / pause simulation |
| `R` | Reset simulation |
| `.` | Single step (`1/60 s`) |
| `F` | Toggle fullscreen on `#stage` |
| `T` | Toggle dark / Archive Paper theme (`localStorage`: `aether-theme`) |
| `S` | Toggle favorite for current simulation (`aether-favorites-v1`) |
| `L` | Toggle language VI / EN (`localStorage`: `aether-lang`) |
| `1`–`9` | Select simulation by list index |
| `[` / `]` | Previous / next preset |
| `/` | Focus and select the simulation search box (`#sim-search`) |
| `P` | Cycle field colormap (12: `viridis`…`grayscale`) |
| `?` | Open / close the help overlay |
| `Escape` | Close the help overlay (works even while typing) |

Shortcuts are ignored while focus is in an `<input>`, `<select>`, or `<textarea>`, or when `Ctrl`, `Meta`, or `Alt` is held (no `Ctrl+K` command palette is bound).

## Mouse & Canvas Interaction

- **Left drag** (button bitmask `1`): primary tool (slime mold: stamp food; epidemic: infect; wildfire: ignite).
- **Right drag** (button bitmask `2`): secondary tool (slime mold: stamp repellent; epidemic: isolate; wildfire: firebreak).
- **Mouse wheel**: forwards zoom signal `(offsetX, offsetY, deltaY > 0 ? 1 : 0)` where supported (unused in slime mold).
- **Mobile rails**: top bar **Simulations** (`#btn-toggle-sims`) and **Controls** (`#btn-toggle-controls`) toggle `#rail-left` and `#rail-right`.
- **Discovery**: sidebar search (`#sim-search`), **Favorites only** filter (`#fav-filter-btn`), pinned Favorites (`aether-favorites-v1`) and Recents (`aether-recent-v1`, max 6).

## Telemetry Charts, CSV Export & State

| Control | Output / Behavior |
| --- | --- |
| **Telemetry plot** (`#plot-canvas`) | Live primary metric (`plotKey`) line chart, last 90 samples; `#copy-metrics-btn` copies current metrics as `key,value` CSV. |
| **Metric History** (`#metric-history-panel`) | Canvas `#metric-history-canvas` plots up to 300 primary-metric samples (reset on sim/preset/reset); shows empty state when no samples. |
| **Export History CSV** (`#metric-history-csv-btn`) | Downloads `metric-history-<sim>.csv` (`step,metric,value`); toast error if empty. |
| **Export PNG** (`#export-png-btn`) | Downloads `aether-<sim>.png` of the current canvas frame. |
| **Export CSV** (`#export-csv-btn`) | Downloads `aether-<sim>-telemetry.csv` (`timestamp_ms,iso_timestamp,<plotKey>`, last 90 samples). |
| **Record** (`#record-telemetry-btn`) | Samples every 200 ms; click again to stop and download `aether-recording-<sim>-<ts>.csv` (`time_s,metric_key,value`). |
| **Share link / Copy URL** (`#share-link-btn`, `#copy-url-btn`) | Syncs URL and copies `<origin><pathname>?sim=<id>&preset=<preset>&lang=<vi\|en>`. |
| **Export State** (`#export-state-btn`) | Downloads `aether-state-<sim>-<ts>.json` (`sim`, `preset`, `colormap`, `seed`, `params`, `notebook`). |
| **Import State** (`#import-state-btn`) | Restores state JSON; validates sim/select options, clamps ranges, toasts invalid counts, merges notebook by ID. |
| **Lab Notebook** (`#notebook-panel`) | `aether-notebook-v1` (max 40). Save stores sim, preset, colormap, params, metrics, last 12 plot samples; Export/Import `aether-notebook.json` (merges by ID); Restore/Delete/Clear. |
| **Helpers** | `#random-seed-btn` (seed 1–9999, resets), `#random-params-btn` (non-seed sliders, resets), `#next-preset-btn`. |

## Share / Deep-Link URLs, Language & Panels

- **Query params** (`applyQueryState`): `?sim=<id>`, `?preset=<id>`, `?lang=en|vi` (language override on load).
- **Hash params** (`applyHashState`, `hashchange`): `#sim=<id>&colormap=<name>&preset=<id>&p.<key>=<value>` (accepts `cm=` and bare keys; clamps ranges, validates selects). Live URL auto-syncs via `history.replaceState`.
- **Boot order**: query state applies first; hash state applies when `location.hash.length > 1` or query did not select a simulation.
- **Language & Theme**: `#lang-toggle-btn` shows target language (`EN` in VI, `VI` in EN); `?lang=` overrides saved `aether-lang`. Theme button `#theme-toggle-btn` toggles dark/paper.
- **Panels**: `#explanation-panel` ("Phenomenon & Explanation") below `#sim-description`; stage strip shows `#equation` and live `#metric-strip`.

## 89 Simulations & Key Presets (Physarum Slime Mold `slime_mold`)

Category **Biology**, 160×120 toroidal grid, default colormap `copper`. Changing `behavior_mode`, `agents`, or `seed` resets the simulation.

| Mode (`behavior_mode`) | Model | What to watch |
| --- | --- | --- |
| `foraging` | Jones (2010) 3-sensor PTS + trail diffusion/decay + vein reinforcement | Reticular network linking 3 food blobs. |
| `maze` | Tero–Nakagaki adaptive conductance on braided maze: `dD/dt = \|Q\|^γ − μD` | Bright path grows top-left source to bottom-right sink as loops prune. |
| `streaming` | 16×12 edge network, Kirchhoff pressure, Kuramoto phase coupling | Pulsing network with flow reversals; `Sync Order → 1`. |
| `memory` | Habituation + periodic bitter strip with withheld window | Agents cross more as `Habituation` rises; `Anticipation` pulses in withheld window. |

| Preset | Mode / Setup |
| --- | --- |
| `foraging_network` | Foraging Network (three food blobs) |
| `chemotaxis` | Chemotaxis & Aversion (foraging + vertical repellent strip at `x ≈ W/2`) |
| `maze` | Maze Shortest Path (`maze` mode) |
| `shuttle` | Shuttle Streaming (`streaming` mode) |
| `habituation` | Habituation & Memory (`memory` mode) |

- **Metrics**: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`.
- **Primary plot series**: `Trail Mass` (`foraging`), `Active Veins` (`maze`), `Mean Flow` (`streaming`), `Habituation` (`memory`).
- **Pointer tips**: Left-click/drag stamps food (radius 8 cells, amount 1.0, clamp 2.0); right-click/drag stamps repellent; ignored in `maze` and `streaming`.

## Server Endpoints and Build/Test Commands

`aether-server [port] [web_root]` binds `127.0.0.1:<port>` (default `4173`), serves `web/` statically (`GET`/`HEAD` only; others `405`), and exposes `.audit/credit_latest.json` as `/credit.json`.

| Endpoint | Response |
| --- | --- |
| `GET /health` | `{"status":"ok","sims":<count>}` (`Cache-Control: no-store`) |
| `GET /api/sims` | JSON array of all registered simulation metadata (`Cache-Control: no-cache`) |

```bash
cargo test --workspace
node tests/wasm_abi.mjs
node tests/i18n_check.mjs
node tests/static_ui_check.mjs
pwsh tools/check-all.ps1
```
