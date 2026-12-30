# Aether User Guide

Aether is a browser-based computational physics studio with 80 registered simulations across disciplines. This guide covers the studio interface, language settings, keyboard shortcuts, canvas interaction, export and Lab Notebook tools, server endpoints, and a guide to the Physarum polycephalum slime mold simulation (`slime_mold`).

## Interface layout

- **Top bar**: Aether brand; simulation dropdown (`#sim-select`) with the active category label and a star button to favorite the current simulation; on narrow screens "Simulations" and "Controls" buttons toggle the left and right rails; FPS badge; credit monitor badge (`/credit.json`, refreshed every 15 s); language toggle button (`L`); command palette button ("Lệnh" / "Command", `Ctrl+K`); share link button ("Chia sẻ liên kết" / "Share link"); theme toggle button (dark oxidized-copper / Archive Paper light, persisted in `localStorage` as `aether-theme`); and transport buttons: Step (`.`), Play/Pause (`Space`), Reset (`R`), Fullscreen (`F`).
- **Left rail**: search box (`/` focuses it; matches name, category, ID, and Vietnamese text), a "Favorites only" filter button, and the simulation list grouped into Recent (up to 6), Favorites (up to 64), and discipline/category groups. A footer lists the Space, R, `.` and F hints.
- **Stage (center)**: the simulation canvas (`#sim-canvas`) with a loading overlay; beneath it a strip showing the governing equation and live metric pills.
- **Right rail** (top to bottom):
  - **Presets**: saved starting configurations; the active preset is highlighted, clicking one resets the plot history, and editing any parameter clears the highlight.
  - **Parameters**: sliders, toggles, and dropdowns that update the simulation live.
  - **Palette**: field colormap selector with 12 choices (viridis, inferno, plasma, magma, turbo, coolwarm, ocean, fire, neon, copper, cyanotype, grayscale); `P` cycles them.
  - **Telemetry**: primary metric header with current value, a history plot of the last 90 samples, a "Copy metrics" CSV button, and the current metrics table.
  - **Metric history**: dedicated live chart of the primary metric (up to 300 samples) with an "Export CSV" ("Xuất CSV") button that downloads `metric-history-<sim>.csv` with columns `step,metric,value`.
  - **Export**: Export PNG, Export CSV, Export State, Import State (JSON), Record, Copy URL, Randomize seed, Randomize params, Next preset.
  - **Lab Notebook**: Save snapshot, Export Notebook, Import Notebook, Clear, and the saved snapshot list (each entry has Restore and Delete).
  - **Description** and **Phenomenon & Explanation** ("Hiện tượng & Giải thích"): per-simulation description and physics explanation, split into paragraphs and updated when switching simulations or language.

## Command palette (`Ctrl+K` / `Cmd+K`)

Press `Ctrl+K` (or `Cmd+K` on macOS) — also available via the top bar "Lệnh" / "Command" button — to open the command palette. It works even while focus is inside an input. Type to search across all simulations (name, category, ID, description, and localized text) and quick actions: toggle language, export state JSON, copy share link, reset simulation, toggle theme, open help, toggle the metrics chart plot visibility, and play/pause. Use `ArrowUp` / `ArrowDown` to move, `Enter` to run, `Tab` to cycle focus, or `Esc` to close.

## Language toggle (VI/EN)

The interface defaults to Vietnamese (`vi`). Toggle with the top bar button or the `L` shortcut; the button shows the target language (`EN` when in Vietnamese, `VI` when in English) and saves the choice in `localStorage` under `aether-lang`. On load, `?lang=en` or `?lang=vi` in the URL overrides the saved preference. The setting updates `<html lang>` and translates UI labels, simulation names, categories, descriptions, explanations, controls, options, presets, and metric names.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Space` | Play / pause |
| `R` | Reset simulation |
| `.` | Single step (1/60 s) |
| `F` | Toggle fullscreen on the stage |
| `T` | Toggle dark / paper theme |
| `S` | Toggle favorite for the current simulation |
| `L` | Toggle language (VI / EN) |
| `1`–`9` | Select simulation by list index |
| `[` / `]` | Previous / next preset |
| `/` | Focus the simulation search box |
| `P` | Cycle the field colormap |
| `?` | Open / close the help overlay |
| `Ctrl+K` / `Cmd+K` | Open / close the command palette (works while typing) |
| `↑` / `↓`, `Enter` | Navigate and run the selected command palette item (when open) |
| `Escape` | Close the command palette or help overlay |

Shortcuts are ignored while focus is inside an input, select, or textarea, and when Ctrl, Cmd, or Alt is held. Changing a simulation's `behavior_mode`, `agents`, or `seed` resets that simulation.

## Canvas interaction

Pointer down, move, and up events, plus mouse wheel, are forwarded to the WASM engine with canvas-local coordinates and the button bitmask. Drag to paint, place, or manipulate; scroll to zoom where the simulation supports it. Left and right drags differ per simulation (for example, slime mold: left = food, right = repellent; epidemic: left = infect, right = isolate; wildfire: left = ignite, right = firebreak). On mobile, use the top bar rail toggles to show or hide the left and right rails.

## Sharing state, export, and Lab Notebook

- **Share / deep-link URL**: Aether supports both query-string deep links (`?sim=<id>&preset=<preset>&lang=<vi|en>`) and a live hash state (`#sim=...&colormap=...&preset=...&p.<key>=...`) that updates as you change simulations, presets, colormap, or parameters. On load, `?sim=`, `?preset=`, and `?lang=` are applied first, then any hash state overrides them. The top bar **Share link** button ("Chia sẻ liên kết") and **Copy URL** in the Export panel both copy the shareable `?sim=&preset=&lang=` link to the clipboard with a toast confirmation.
- **Metric history CSV**: The **Metric history** panel displays a live chart of the primary metric (up to 300 samples); **Export CSV** downloads `metric-history-<sim>.csv` with columns `step,metric,value` (shows a toast error if no samples yet).
- **Export PNG**: downloads `aether-<sim>.png` of the current rendered canvas frame.
- **Export CSV**: downloads `aether-<sim>-telemetry.csv` with columns `timestamp_ms,iso_timestamp,<plotKey>` for the telemetry plot history (up to 90 points).
- **Record**: samples every 200 ms into `aether-recording-<sim>-<timestamp>.csv` with columns `time_s,metric_key,value` (the plot series plus all current metrics); click again to stop and download.
- **Copy metrics**: copies the current metrics table as `key,value` CSV rows to the clipboard.
- **Export State**: downloads `aether-state-<sim>-<timestamp>.json` containing `{ sim, preset, colormap, seed, params, notebook }`.
- **Import State**: restores a state JSON file, validates the simulation ID and select options, clamps range parameters, reports invalid values via toast, and merges its notebook (up to 40 entries).
- **Lab Notebook** (`localStorage` key `aether-notebook-v1`, max 40 entries): Save snapshot stores simulation, preset, colormap, params, current metrics, and the last 12 plot samples (plus tail min/max/latest); Restore reapplies the snapshot and resets the simulation; Delete removes one entry; Clear empties the notebook. Export Notebook downloads `aether-notebook.json`; Import Notebook accepts an array or `{ snapshots }` / `{ items }`, merges by ID, sorts newest first, and keeps up to 40 entries.
- **Helpers**: Randomize seed picks a new seed (1–9999, clamped to the control range) and resets; Randomize params randomizes all non-seed range sliders and resets; Next preset cycles presets forward.

## Server endpoints

`aether-server [port] [web_root]` binds `127.0.0.1:<port>` (default `4173`) and serves `web/` statically (`GET`/`HEAD` only; other methods return `405`), exposing `.audit/credit_latest.json` as `/credit.json`. In addition to static files:

- `GET /api/sims` — JSON array of all registered simulation metadata (`Cache-Control: no-cache`).
- `GET /health` — JSON health check `{"status":"ok","sims":<count>}` (`Cache-Control: no-store`).

## Physarum polycephalum slime mold (`slime_mold`)

Found under **Biology** (a separate single-mode `physarum` PTS demo lives under Emergence). It simulates a 160×120 toroidal grid in field mode with the `copper` colormap by default. The **Description** and **Phenomenon & Explanation** panel summarize the active mode and physics; all four behavior modes share the same parameter panel, presets, metrics, and notebook/export tools.

### Four behavior modes

| Mode | Model | What you see |
| --- | --- | --- |
| `foraging` (Foraging Network) | Jones (2010) 3-sensor PTS: agents sample trail at front/left/right, steer by `turn_angle_deg`, and deposit trail; trail diffuses and decays | Reticular vein network connecting three food blobs at (0.22W, 0.28H), (0.78W, 0.30H), (0.50W, 0.78H) |
| `maze` (Maze Solver, Tero) | Tero–Nakagaki adaptive conductance network on a 48×32 braided maze: Poiseuille flow `Q = (D/L)Δp`, Kirchhoff conservation, `dD/dt = |Q|^γ − μD` | Bright path grows from the top-left source to the bottom-right sink as dead ends and loops prune |
| `streaming` (Shuttle Streaming) | 16×12 edge network with peristaltic pressure sources, Kirchhoff pressure solve, Kuramoto phase coupling, and shear-stress radius adaptation | Pulsing network; brightness follows `tanh(3Q)` scaled by tube radius |
| `memory` (Memory & Habituation) | Agents spawn on the left and face a central bitter strip before food on the right; habituation reduces aversion; periodic stimulus with withheld windows | Agents start left of the strip and increasingly cross it as `Habituation` rises; the strip turns off for 2 of every 8 stimulus cycles |

### Five presets

- `foraging_network` — Foraging Network (foraging mode, three food blobs)
- `chemotaxis` — Chemotaxis & Aversion (foraging mode plus a vertical repellent strip at x ≈ W/2)
- `maze` — Maze Shortest Path (maze mode)
- `shuttle` — Shuttle Streaming (streaming mode)
- `habituation` — Habituation & Memory (memory mode)

### Pointer interaction

- **Left-click / drag**: stamps food (chemoattractant) with a radius-8-cell falloff, amount 1.0, clamped to 2.0.
- **Right-click / drag**: stamps repellent (salt/light) with the same radius-8-cell falloff and amount 1.0.
- In `maze` and `streaming` modes pointer stamps are ignored; the mouse wheel is unused.

### Controls, metrics, and what to observe

- **Controls**: `agents` (500–8000, default 3500), `sensor_angle_deg` (5–90°, default 22.5), `sensor_offset` (2–30 cells, default 9), `turn_angle_deg` (5–90°, default 45), `decay` (0.005–0.15, default 0.04), `diffusion` (0–1, default 0.35), `flow_gamma` (1.0–2.5, default 1.8), `mortality` (0.05–1.0, default 0.35), `stimulus_period` (10–120, default 30), `time_scale` (0.1–4.0, default 1.0), `seed` (1–9999, default 1337). Changing `behavior_mode`, `agents`, or `seed` resets the simulation.
- **Metrics**: `Mode`, `Trail Mass` (mean trail in foraging/memory, mean conductance in maze, mean radius in streaming), `Food Reached` (fraction of food cells with trail > 0.2), `Active Veins`, `Path Length`, `Mean Flow`, `Sync Order` (Kuramoto order parameter r), `Habituation`, `Anticipation`, `Steps`. The primary plot series is `Trail Mass` (foraging), `Active Veins` (maze), `Mean Flow` (streaming), or `Habituation` (memory).
- **What to observe**: bright copper veins trace reinforced trails or high-conductance tubes while unused branches fade; `Trail Mass` rises and then plateaus as the network settles; `Food Reached` climbs as agents locate food; in `maze`, `Path Length` drops toward the shortest route; in `shuttle`, `Sync Order` rises toward 1 as phases lock; in `memory`, `Habituation` climbs while agents cross the strip and decays during the 2 strip-off cycles in each 8-cycle block, while `Anticipation` pulses to 1.0 during the withheld window (third cycle, last 4 steps of the period) and then decays. Check the **Phenomenon & Explanation** panel for the active mode's interpretation.

### Five guided experiments

1. **Network formation** — Run `foraging_network` and sweep `agents` (500–8000), `sensor_angle_deg`, and `turn_angle_deg`. Confirm that `Trail Mass` rises and plateaus while `Active Veins` settles into a stable reticular network joining the three food blobs; try high sensor angle with low turn angle for an oscillatory/wave regime.
2. **Chemotaxis vs aversion** — Compare `foraging_network` with `chemotaxis`. Track `Food Reached` and path geometry; agents bend around the central repellent strip. Right-drag a repellent blob mid-field to locally divert the trail.
3. **Maze shortest-path convergence** — Run `maze` and sweep `flow_gamma` (1.0, 1.8, 2.5) and `mortality`. With γ > 1, redundant tubes prune (`Active Veins` falls) and `Path Length` converges to the shortest connecting route; at γ = 1 the network stays diffuse.
4. **Flow reversal and synchronization** — Run `shuttle`, vary `stimulus_period` and `time_scale`, and watch `Mean Flow` oscillate for periodic reversals while `Sync Order` approaches 1 as phases lock; detuning periods should lower r.
5. **Habituation and anticipation** — Run `habituation` with a fixed `stimulus_period`; follow `Habituation` across repeated presentations, observe spontaneous recovery during the strip-off cycles, and check the `Anticipation` pulse in the withheld window. Change `stimulus_period` to test whether anticipation still forms.
