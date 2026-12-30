# Aether Architecture

Aether is a zero-dependency Rust workspace (pure safe Rust, no external crates) compiled natively and to `wasm32-unknown-unknown` via a small C ABI, plus a vanilla ES-module browser studio.

## Module map

- **`crates/aether-core`** — Engine and all physics, no external dependencies:
  - `math/` — `Vec2`, `Vec3`, seeded `Rng`, RK4 / Velocity Verlet / symplectic leapfrog integrators, radix-2 1D/2D FFT, value noise and fBm.
  - `engine/` — `Simulation` trait, `SimMeta` / `ParamSpec` / `PresetSpec` / `ParamValue` metadata types, `DrawList` flat `f32` geometry buffer, 12 scientific colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`), `AetherEngine` facade, and JSON metadata/metrics serializers.
  - `sims/` — 61 registered simulations, one file per simulation (`<id>.rs`), wired through `sims/mod.rs` (`create_sim` factory + `all_meta`).
- **`crates/aether-wasm`** — `cdylib` for `wasm32-unknown-unknown`; exposes the C ABI over a single global engine.
- **`crates/aether-cli`** — Native CLI for metadata inspection, headless runs, benchmarks, convergence studies, preset reports, validation, fuzzing, gallery generation, metrics export, and PPM frame rendering.
- **`crates/aether-server`** — Zero-dependency HTTP/1.1 static server for `web/` plus the `/credit.json` route.
- **`web/`** — Vanilla ES module browser studio (`index.html`, `app.js`, `styles.css`, `sw.js`, self-hosted Newsreader and IBM Plex fonts, `aether_core.wasm`).
- **`tests/`** — Node 22+ ESM checks: `wasm_abi.mjs` and `ui_e2e.mjs`.
- **`tools/`** — PowerShell scripts for WASM builds, full check runs, and credit ledger monitoring.
- **`docs/`** — Architecture, physics, user guide, benchmarks, performance, design system, experiments, and simulation references.

## Core contracts

Every simulation implements `aether_core::engine::Simulation` (`Send`):

```rust
pub trait Simulation: Send {
    fn meta(&self) -> &'static SimMeta;
    fn resize(&mut self, width: u32, height: u32);
    fn reset(&mut self);
    fn step(&mut self, dt: f32);
    fn set_param(&mut self, key: &str, value: ParamValue);
    fn param(&self, key: &str) -> Option<ParamValue>;
    fn apply_preset(&mut self, preset_id: &str);
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32);
    fn metrics(&self) -> Vec<(String, String)>;
    fn primary_metric(&self) -> Option<(String, f64)> { None }
    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, colormap: &str) -> bool { false }
    fn render_drawlist(&mut self, dl: &mut DrawList, width: u32, height: u32) -> bool { false }
}
```

### Metadata, controls, and presets

Each simulation declares a `&'static SimMeta`:

- `id`, `name`, `category`, `description`, `equation`, `default_colormap`.
- `controls: &'static [ParamSpec]` — declarative UI controls built with `ParamSpec::range`, `range_unit`, `select`, `toggle`, or `button`. `ParamKind` is `Range | Select | Toggle | Button`; `ParamValue` is `Float(f64) | Int(i64) | Bool(bool) | Str(String)`. `SelectOption { value, label }` populates select options; `unit` annotates range controls.
- `presets: &'static [PresetSpec]` — `{ id, name }` entries applied via `apply_preset`.

`aether_core::engine::list_meta_json()` serializes all 61 simulations to JSON for both the WASM metadata export and the CLI `meta` command. `AetherEngine` owns the active `Box<dyn Simulation>`, dimensions (minimum 64), seed, `pixel_buf`, `DrawList`, render mode, and JSON buffer.

### Render modes

1. **Field mode (`render_field` returns `true`)**: grid/continuum simulations write RGBA pixels (`width * height * 4`) directly into `AetherEngine::pixel_buf` using scientific colormaps. JavaScript reads the WASM memory view, copies into an `ImageData`, and scales it onto the canvas.
2. **DrawList mode (`render_field` returns `false`)**: particle/vector simulations emit flat `f32` arrays in screen pixel coordinates via `render_drawlist`:
   - `segments`: `[x1, y1, x2, y2, r, g, b, a]`
   - `circles`: `[x, y, radius, r, g, b, a]`
   - `background`: `[r, g, b]` (default `[0.043, 0.055, 0.067]`)
   JavaScript renders them with Canvas2D (`lighter` blend for emissive bodies).

`AetherEngine::render(colormap)` tries field mode first; if `render_field` returns `false`, it clears the drawlist and calls `render_drawlist`, returning mode `0` (pixels) or `1` (drawlist). `metrics_json()` returns `{ "metrics": [[k,v],...], "plotKey": ..., "plotValue": ... }`, with non-finite primary values serialized as `null`.

## WASM ABI (`crates/aether-wasm`)

All calls go through a single global `OnceLock<Mutex<AetherEngine>>`. Metadata is cached in a `OnceLock<Vec<u8>>` (`META_BUF`). Short strings are passed by writing into a 16-byte aligned, 4096-byte scratch buffer (`AlignedScratch`) guarded by a `Mutex`; JS obtains `aether_scratch_ptr` / `aether_scratch_len` and passes `(ptr, len)` pairs to Rust. Output buffers are read via pointer/length getters; JS recreates typed-array views on each call because `wasm.memory.buffer` can detach when Rust grows memory.

Key exports:
- `aether_ping() -> i32` (returns 1)
- `aether_scratch_ptr() -> *mut u8`, `aether_scratch_len() -> usize` (4096)
- `aether_list_meta_ptr/len` — JSON metadata for all 61 simulations (controls, presets, equations, default colormap)
- `aether_create(id_ptr, id_len, width, height, seed: u32) -> u32` (1 on success, 0 on unknown id)
- `aether_resize(width, height)`, `aether_reset()`, `aether_apply_preset(id_ptr, id_len)`, `aether_step(dt: f32)`
- `aether_set_param_f64(key_ptr, key_len, value)`, `aether_set_param_bool(key_ptr, key_len, value: u32)`, `aether_set_param_str(key_ptr, key_len, val_ptr, val_len)`
- `aether_pointer(kind: u32, x: f32, y: f32, buttons: u32)` — kind `0 = Down`, `1 = Move`, `2 = Up`, other = `Wheel`
- `aether_render(colormap_id: i32) -> u32` (0 = pixels, 1 = drawlist; colormap id selects one of the 12 colormaps)
- `aether_pixel_ptr/len/width/height`, `aether_segments_ptr/len`, `aether_circles_ptr/len`, `aether_background(out_ptr: *mut f32)` (writes 3 floats)
- `aether_metrics_ptr/len` — JSON `{ "metrics": [[k,v],...], "plotKey": ..., "plotValue": ... }`

## Server (`crates/aether-server`)

Zero-dependency HTTP/1.1 server (`aether-server [port] [web_root]`, defaults `4173` and `web/`). It accepts `GET` and `HEAD` only (other methods return `405`), strips query strings, maps `/` to `/index.html`, and resolves paths inside `web_root` with canonical-path containment (returning `404` for missing files or traversal attempts).

Special route:
- `GET /credit.json` serves `.audit/credit_latest.json` as `application/json; charset=utf-8` (exempt from the `web_root` containment check; returns `404` if the audit file does not exist).

Responses include `Content-Type` (by extension: html, css, js/mjs, json, wasm, woff2, svg, png, ppm, md), `Content-Length`, `Cache-Control: no-store`, and `Connection: close`. Each connection is handled on its own thread. The studio header refreshes `/credit.json` every 15 seconds.

## CLI (`crates/aether-cli`)

`aether-cli <command> [args]`:

- `list` — table of all registered simulation IDs, categories, names, and preset counts.
- `meta` — JSON metadata for all simulations (`list_meta_json()`).
- `run <sim_id> [steps] [preset]` — headless run at 800x600, seed 1337, `dt = 1/60`; prints timing, render mode, and metrics JSON.
- `bench [steps]` — per-simulation step and render timings at 640x480 (default 60 steps).
- `bench-suite [steps]` — multi-repeat timing suite (min/median/mean ms per step, render ms, buffer bytes).
- `convergence` — numerical convergence study (RK4 order, Velocity Verlet drift, FFT scaling, figure-8 drift).
- `report [out.json]` — run every simulation across default + first preset, collect metrics, energy/norm values, and timings.
- `check-all` — create/reset/step (15 frames at 480x360)/render every simulation and verify buffers and finite metrics; non-zero exit on failure.
- `validate` — same smoke check for 20 frames at 320x240; non-zero exit on failure.
- `fuzz [seeds]` — deterministic random parameter and pointer stress test across all simulations; checks buffers and finite metrics; non-zero exit on failure.
- `gallery [out_dir]` — export a 480x360, 45-step gallery (PPM for field sims, JSON summaries for drawlist sims, `index.html`).
- `render <sim> <steps> <out.ppm> [preset] [width] [height] [colormap]` — export a field simulation frame as binary PPM (P6); rejects drawlist simulations.
- `metrics <sim_id> [--steps N] [--dt D] [--format csv|json] [--width W] [--height H] [--preset ID]` — print simulation metrics as CSV or JSON.

## Browser studio data flow (`web/`)

1. `app.js` fetches `./aether_core.wasm`, instantiates it with `WebAssembly.instantiate(bytes, {})`, caches `scratchPtr = aether_scratch_ptr()`, and parses `aether_list_meta_*` into `metaList`.
2. `selectSim(id)` finds the metadata, calls `aether_create(id, width, height, seed)` via the scratch buffer, builds controls/presets/metrics UI, and updates URL hash state.
3. The `requestAnimationFrame` loop steps with `aether_step(dt)` (when running), calls `aether_render(colormapId)`, and reads the result:
   - mode 0: copies RGBA pixels from `aether_pixel_ptr/len` into an `ImageData` and draws it to the canvas.
   - mode 1: reads `aether_segments_*` and `aether_circles_*` float views plus `aether_background`, and draws them with Canvas2D.
4. Metrics are polled from `aether_metrics_ptr/len` to update the metric strip/table and primary telemetry plot.
5. Controls call `aether_set_param_f64/bool/str`; presets call `aether_apply_preset`; pointer events call `aether_pointer`. Resizing calls `aether_resize`.
6. Client features: dark oxidized-copper / Archive Paper theme (`data-theme="paper"`, `localStorage` `aether-theme`), favorites/recent lists, Lab Notebook snapshots (`aether-notebook-v1`), PNG/CSV export, keyboard shortcuts, fullscreen, and service-worker offline caching (`web/sw.js`, bypassing `/credit.json`).

## Tests and verification layers

- **`cargo test --workspace`** — Rust unit and integration tests for physics invariants, conservation, determinism, presets, and rendering across simulations.
- **`node tests/wasm_abi.mjs`** — zero-dependency Node 22+ ESM check of `web/aether_core.wasm`: exported ABI functions, scratch-buffer bounds, metadata JSON, parameter/preset/pointer calls, field and DrawList buffers, metrics JSON, and fresh memory views after growth.
- **`node tests/ui_e2e.mjs`** — zero-dependency Node 22+ ESM browser smoke test (via dev-browser) against `http://127.0.0.1:4173/`: app boot, simulation list, transport/export/random controls, and console/page errors. Requires `aether-server` serving `web/`.
- **CLI checks** — `aether-cli check-all`, `validate`, and `fuzz` smoke-test every registered simulation's buffers and finite metrics and exit non-zero on failure.
- **`tools/check-all.ps1`** — runs `cargo test --workspace`, WASM build (`tools/build-wasm.ps1`), ABI test, release build, and optional `-Ui` end-to-end test.

## Concurrency & parallel waves

Each simulation lives in its own file `crates/aether-core/src/sims/<id>.rs`. Parallel agents edit disjoint files only; `sims/mod.rs` is pre-wired with all module declarations and factory entries so no shared-file edits occur during a wave. The coordinator compiles, fixes integration errors, runs `cargo test --workspace`, rebuilds WASM, verifies the UI in a real browser, and commits each wave.
