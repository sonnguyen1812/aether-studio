# Aether Quick Reference Cheatsheet

Aether is a browser-based computational physics studio (Rust + WebAssembly, 80 simulations) served from `web/` with bilingual Vietnamese/English UI.

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `Space` | Play / pause simulation |
| `R` | Reset simulation |
| `.` | Single step (`1/60 s`) |
| `F` | Toggle fullscreen on the stage |
| `T` | Toggle dark / Archive Paper theme (`localStorage`: `aether-theme`) |
| `S` | Toggle favorite for the current simulation |
| `L` | Toggle language (VI / EN) |
| `1`–`9` | Select simulation by list index |
| `[` / `]` | Previous / next preset |
| `/` | Focus the simulation search box |
| `P` | Cycle the field colormap (12 options) |
| `?` | Open / close the help overlay |
| `Escape` | Close the help overlay |

Shortcuts are ignored while focus is in an `<input>`, `<select>`, or `<textarea>`, or when `Ctrl`, `Cmd`, or `Alt` is held.

## Mouse & Canvas Interaction

- **Left drag**: primary tool (slime mold: stamp food/chemoattractant; epidemic: infect; wildfire: ignite).
- **Right drag**: secondary tool (slime mold: stamp repellent/salt/light; epidemic: isolate; wildfire: firebreak).
- **Mouse wheel**: zoom where supported (unused in slime mold); pointer coordinates are forwarded as canvas-local `(x, y)` with button bitmask.
- **Mobile rails**: top bar "Simulations" and "Controls" buttons toggle `#rail-left` and `#rail-right`.

## Export, Import, and Lab Notebook

| Button | Output / Behavior |
| --- | --- |
| **Export PNG** | Downloads `aether-<sim>.png` of the current canvas frame. |
| **Export CSV** | Downloads `aether-<sim>-telemetry.csv` (`timestamp_ms,iso_timestamp,<plotKey>`, last 90 samples). |
| **Record** | Samples every 200 ms to `aether-recording-<sim>-<ts>.csv` (`time_s,metric_key,value`); click again to stop. |
| **Copy URL** | Copies live shareable URL hash (`#sim=...&colormap=...&preset=...&p.<key>=...`). |
| **Copy metrics** | Copies current metrics table as `key,value` CSV rows to clipboard. |
| **Export State** | Downloads `aether-state-<sim>-<ts>.json` (`sim`, `preset`, `colormap`, `seed`, `params`, `notebook`). |
| **Import State** | Restores state JSON; validates sim/select options, clamps ranges, reports invalid values via toast, merges notebook. |
| **Lab Notebook** | `localStorage` key `aether-notebook-v1` (max 40). Save snapshot stores sim, preset, colormap, params, metrics, and last 12 plot samples; Export/Import (`aether-notebook.json`, merges by ID); Restore/Delete/Clear. |
| **Helpers** | Randomize seed (1–9999, resets), Randomize params (non-seed sliders, resets), Next preset. |

## Language (VI/EN), Theme, and Phenomenon Panel

- **VI/EN toggle**: top bar button shows the target language (`EN` when in Vietnamese, `VI` when in English); shortcut `L`; saved in `localStorage` (`aether-lang`); `?lang=en` or `?lang=vi` overrides on load.
- **Phenomenon & Explanation** (`#explanation-panel`, "Hiện tượng & Giải thích"): per-simulation physics explanation (`#sim-explanation`), split into paragraphs, updated on simulation switch and language change. Sits below `#sim-description` and the stage equation/metric strip.

## Physarum Slime Mold (`slime_mold`) Quick Table

Category **Biology**, 160×120 toroidal field grid, default colormap `copper`. Changing `behavior_mode`, `agents`, or `seed` resets the simulation.

| Mode (`behavior_mode`) | Model | What to watch |
| --- | --- | --- |
| `foraging` (Foraging Network) | Jones (2010) 3-sensor PTS + trail diffusion/decay + vein reinforcement | Reticular network linking three food blobs at (0.22W, 0.28H), (0.78W, 0.30H), (0.50W, 0.78H). |
| `maze` (Maze Solver, Tero) | Tero–Nakagaki adaptive conductance on 48×32 braided maze: `Q = (D/L)Δp`, `dD/dt = \|Q\|^γ − μD` | Bright path grows top-left source to bottom-right sink as loops prune. |
| `streaming` (Shuttle Streaming) | 16×12 edge network, Kirchhoff pressure, Kuramoto phase coupling, shear-stress radius adaptation | Pulsing network with periodic flow reversals; phases lock toward `Sync Order ≈ 1`. |
| `memory` (Memory & Habituation) | Agents cross central bitter strip toward right food; habituation + periodic stimulus with withheld window | Agents cross more as `Habituation` rises; strip turns off 2 of every 8 cycles; `Anticipation` pulses to 1.0 in withheld window. |

| Preset | Mode / Setup |
| --- | --- |
| `foraging_network` | Foraging Network (three food blobs) |
| `chemotaxis` | Chemotaxis & Aversion (foraging + vertical repellent strip at `x ≈ W/2`) |
| `maze` | Maze Shortest Path (maze mode) |
| `shuttle` | Shuttle Streaming (streaming mode) |
| `habituation` | Habituation & Memory (memory mode) |

- **Metrics**: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`.
- **Primary plot series**: `Trail Mass` (`foraging`), `Active Veins` (`maze`), `Mean Flow` (`streaming`), `Habituation` (`memory`).
- **Pointer tips**: Left-click/drag stamps food (radius 8 cells, amount 1.0, clamp 2.0); right-click/drag stamps repellent. Ignored in `maze` and `streaming` modes.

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
