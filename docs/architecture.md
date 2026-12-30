# Aether Architecture

Aether is a Rust + WebAssembly computational physics studio: a shared Rust engine (`aether-core`) compiled both natively (CLI, HTTP server) and to `wasm32-unknown-unknown` for a zero-dependency browser frontend.

## Crate Graph

Workspace members (`Cargo.toml`, edition 2021, resolver 2, MIT, release profile with LTO, `panic = "abort"`, `strip = true`):

```text
aether-core (lib)
 ├── aether-wasm   → cdylib targeting wasm32-unknown-unknown → web/aether_core.wasm
 ├── aether-cli    → native CLI (validation, fuzzing, benchmarks, reports, PPM renders)
 └── aether-server → std-only HTTP/1.1 static + JSON server for web/ and .audit/credit_latest.json
```

- **`aether-core`** exposes `math`, `engine`, and `sims`. `engine` contains `colormaps`, `drawlist`, `ParamSpec`/`ParamValue`, `SimMeta`, the `Simulation` trait, `AetherEngine`, and `list_meta_json()`. `sims` contains 76 simulation modules and the `create_sim(id, width, height, seed)` / `all_meta()` registries.
- **`aether-wasm`** wraps a global `OnceLock<Mutex<AetherEngine>>`, a cached metadata JSON buffer, and a 16-byte-aligned 4096-byte scratch buffer for passing strings across the WASM boundary.
- **`aether-cli`** drives `AetherEngine` directly for `list`, `meta`, `run`, `bench`, `bench-suite`, `convergence`, `report`, `fuzz`, `gallery`, `render`, `check-all`, `validate`, `metrics`, and `pointer`.
- **`aether-server`** is a thread-per-connection `TcpListener` server with no external dependencies.

## `Simulation` Trait Contract

Every simulation implements `pub trait Simulation: Send` (`crates/aether-core/src/engine/mod.rs`):

| Method | Responsibility |
|---|---|
| `meta(&self) -> &'static SimMeta` | Static identity, category, equation, `controls: &[ParamSpec]`, `presets: &[PresetSpec]`, `default_colormap`. |
| `resize(&mut self, w, h)` | Reallocate grids/particles for new logical dimensions (engine clamps `w, h >= 64`). |
| `reset(&mut self)` | Restore initial deterministic state. |
| `step(&mut self, dt: f32)` | Advance simulation by `dt` seconds. |
| `set_param(&mut self, key, value)` / `param(&self, key)` | Apply or read typed parameter (`Float`, `Int`, `Bool`, `Str`). |
| `apply_preset(&mut self, preset_id)` | Apply a named preset defined in `SimMeta::presets`. |
| `pointer(&mut self, kind, x, y, buttons)` | Handle `Down` (0), `Move` (1), `Up` (2), `Wheel` (3) in logical stage coordinates. |
| `metrics(&self) -> Vec<(String, String)>` | Key/value telemetry pairs rendered in the UI and validated by CLI. |
| `primary_metric(&self) -> Option<(String, f64)>` | Optional numeric series plotted over time; default `None`. |
| `render_field(&mut self, out, w, h, colormap) -> bool` | Optional RGBA8 field renderer; default returns `false`. |
| `render_drawlist(&mut self, dl, w, h) -> bool` | Optional vector renderer; default returns `false`. |

`ParamSpec` constructors cover `range`, `range_unit`, `select`, `toggle`, and `button`. `AetherEngine::render(colormap)` returns `0` when `render_field` succeeds (field RGBA mode) and otherwise clears the drawlist background to `[0.043, 0.055, 0.067]`, calls `render_drawlist`, and returns `1`. `metrics_json()` serializes `{"metrics":[["k","v"],...],"plotKey":...,"plotValue":...}`.

## Render Paths

- **Mode 0 — Field RGBA**: Simulation fills `out` (`width * height * 4` bytes) using `colormaps::write_field_rgba`. The browser copies the WASM memory slice into an offscreen `ImageData`, then scales it to the stage canvas with `imageSmoothingEnabled = true`.
- **Mode 1 — DrawList**: `DrawList` holds `segments: Vec<f32>` (stride 8: `x1, y1, x2, y2, r, g, b, a`), `circles: Vec<f32>` (stride 7: `x, y, radius, r, g, b, a`), and `background: [f32; 3]`. The browser fills the background, batches segments by RGBA color into `Path2D` strokes (`lineCap = "round"`), and draws circles batched by color with `globalCompositeOperation = "lighter"`.

## WASM ABI Exports

`crates/aether-wasm/src/lib.rs` exports `extern "C"` functions under `#[no_mangle]`:

- **Lifecycle**: `aether_ping() -> i32` (returns `1`), `aether_create(id_ptr, id_len, w, h, seed) -> u32` (`1`/`0`), `aether_resize(w, h)`, `aether_reset()`, `aether_apply_preset(id_ptr, id_len)`, `aether_step(dt: f32)`.
- **Parameters**: `aether_set_param_f64(key_ptr, key_len, value: f64)`, `aether_set_param_bool(key_ptr, key_len, value: u32)`, `aether_set_param_str(key_ptr, key_len, val_ptr, val_len)`.
- **Input**: `aether_pointer(kind: u32, x: f32, y: f32, buttons: u32)`.
- **Rendering**: `aether_render(colormap_id: i32) -> u32` (resolves name via `colormap_name`, returns mode `0`/`1`); `aether_pixel_ptr/len/width/height`; `aether_segments_ptr/len`; `aether_circles_ptr/len`; `aether_background(out_ptr: *mut f32)` writes 3 floats.
- **Metadata & telemetry**: `aether_list_meta_ptr/len` (cached JSON), `aether_metrics_ptr/len` (rebuilt JSON), `aether_scratch_ptr/len` (4096-byte string staging buffer).

`web/app.js` instantiates the module without imports, stages UTF-8 strings through the scratch buffer (`writeScratch`), syncs URL hash state (`sim`, `colormap`, `preset`, `p.<key>`) with 120 ms debounce, and runs a `requestAnimationFrame` loop with `dt <= 0.05`. UI state persists in `localStorage` (`aether-theme`, `aether-favorites-v1`, `aether-recent-v1`, `aether-notebook-v1`, `aether-lang`). `window.__aether` exposes a debug API for scripted testing.

## HTTP Server + Service Worker

- **`aether-server`** binds `127.0.0.1:<port>` (default `4173`, optional `[web_root]` defaulting to `web`), accepts `GET`/`HEAD` only (`405` otherwise), and serves:
  - `/api/sims` → `list_meta_json()` (`Cache-Control: no-cache`)
  - `/health` → `{"status":"ok","sims":<N>}` (`Cache-Control: no-store`)
  - `/credit.json` → `.audit/credit_latest.json` (fetched by the UI every 15 s)
  - Static files from `web_root`, guarded by `fs::canonicalize` prefix check against directory traversal; `.html/.css/.js/.mjs/.wasm` use `no-cache`, other files `no-store`.
- **`web/sw.js`** (registered on window `load`) precaches the app shell, i18n chunks, WASM, icons, and fonts under cache `aether-v19` (bump on asset changes). Navigations, documents, scripts, styles, and `.html/.js/.css/.wasm` use network-first with cache fallback (and `./index.html` shell fallback for navigations); other same-origin or Google Fonts requests use cache-first. `/credit.json` and non-GET requests bypass the worker.

## i18n Subsystem

`web/i18n.js` supports `vi` (default) and `en`. Initial language comes from `?lang=`, then `localStorage["aether-lang"]`, then `"vi"`, and updates `document.documentElement.lang`. It merges `UI_STRINGS` (`i18n_ui.js`) with `SIM_TRANSLATIONS_1..6` (`i18n_sims_1.js`–`i18n_sims_6.js`) plus `SLIME_MOLD_I18N` into `SIM_TRANSLATIONS`.

- `t(key, vars)` interpolates `{var}` placeholders with English fallback; `tShortcut` and `translateMetric` localize shortcuts and metric labels.
- `getSimText(meta)` resolves localized `name`, `category`, `description`, `explanation`, `controls`, `options`, and `presets` (Vietnamese keys `*_vi`; English uses Rust metadata + `explain_en`).
- `app.js` localizes static DOM via `data-i18n`, `data-i18n-title`, and `data-i18n-aria` attributes, and re-renders dynamic panels on language toggle.

## Build & Test Pipeline

- **WASM build** (`tools/build-wasm.ps1`): `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`, then copies `target\wasm32-unknown-unknown\release\aether_wasm.wasm` to `web\aether_core.wasm`.
- **Credit telemetry** (`tools/credit_watch.ps1`): authenticates to Delify (`DELIFY_EMAIL`/`DELIFY_PASSWORD` or `~/.delify_monitor.json`), reads the ledger, computes balance/burn/projection, writes `.audit/credit_latest.json` and appends `.audit/credit_history.tsv` (supports `-Json`, `-NoLog`, `-ExpiryIso`).
- **Native verification** (`aether-cli`):
  - `validate` (320×240, 20 steps) and `check-all` (480×360, 15 steps): create, reset, step, render, verify buffer alignment/finiteness and non-empty finite metrics.
  - `fuzz [seeds]`: randomized params, pointer events, and steps across seeds; exits non-zero on any failure.
  - `bench [steps]`, `bench-suite`, `convergence`, `report [out.json]`, `gallery [out_dir]`, `render`, `metrics`, `run`: performance, convergence, telemetry, and PPM/gallery artifact generation.

## Adding a New Simulation Checklist

1. Create `crates/aether-core/src/sims/<id>.rs` with a `Send` struct implementing `Simulation` and a `pub static META: SimMeta`.
2. Provide `pub fn new(width: u32, height: u32, seed: u64) -> Self` and handle every `ParamSpec` in `set_param`/`param` and every preset in `apply_preset`.
3. Implement either `render_field` (fill RGBA `w * h * 4`, return `true`) or `render_drawlist` (emit `dl.line`/`dl.circle`, return `true`).
4. Return at least one finite metric from `metrics()` (no `NaN`/`Inf`) and optionally a `primary_metric()`.
5. Register the module in `crates/aether-core/src/sims/mod.rs`: add `pub mod <id>;`, a `create_sim` match arm, and an `all_meta()` entry.
6. Add Vietnamese translations (`name_vi`, `category_vi`, `desc_vi`, `explain_vi`, `controls_vi`, `options_vi`, `presets_vi`) to an `web/i18n_sims_*.js` file.
7. Rebuild WASM with `tools/build-wasm.ps1`; bump `CACHE` in `web/sw.js` if cached assets change.
8. Run `cargo run -p aether-cli -- validate`, `check-all`, and `fuzz` until all pass.
