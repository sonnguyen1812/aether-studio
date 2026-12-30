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
