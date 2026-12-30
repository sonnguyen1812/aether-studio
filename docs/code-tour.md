# Aether Code Tour

Aether is a Rust + WebAssembly computational physics studio: one pure-Rust simulation core, thin WASM/CLI/server wrappers, and a static browser UI.

## 1. Repository Layout

- `Cargo.toml` — workspace root with four crates (`aether-core`, `aether-wasm`, `aether-cli`, `aether-server`). Release profile uses `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- `crates/aether-core/` — shared engine and simulation library:
  - `src/math/` — reusable math primitives (`fft`, `noise`, `ode`, `rng`, `vec2`, `vec3`).
  - `src/engine/` — `Simulation` trait, `AetherEngine`, `ParamSpec`/`ParamValue`, JSON metadata serialization (`list_meta_json`), `colormaps.rs` (12 colormaps + `write_field_rgba`), `drawlist.rs` (`DrawList`).
  - `src/sims/` — 89 physics simulations plus `mod.rs` factory (`create_sim`) and registry (`all_meta`).
- `crates/aether-wasm/` — `cdylib` exposing C-ABI `aether_*` functions over a global `OnceLock<Mutex<AetherEngine>>`, `OnceLock<Vec<u8>>` metadata cache, and a 16-byte-aligned 4096-byte scratch buffer.
- `crates/aether-cli/` — CLI for running, validating, fuzzing, rendering, reporting, and benchmarking sims (`main.rs` + `bench.rs`).
- `crates/aether-server/` — std-only `TcpListener` HTTP server serving `web/` plus `/api/sims`, `/health`, and `/credit.json`.
- `web/` — static frontend (`index.html`, `app.js`, `i18n.js`, `i18n_ui.js`, `i18n_sims_1..6.js`, CSS, `sw.js`). `web/aether_core.wasm` is built from `aether-wasm`.
- `tools/` — PowerShell build and verification scripts (`build-wasm.ps1`, `check-all.ps1`).
- `tests/` — Node checks (`wasm_abi.mjs`, `i18n_check.mjs`).
- `docs/` — developer documentation.

## 2. `Simulation` Trait & Lifecycle

Defined in `crates/aether-core/src/engine/mod.rs`:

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

`SimMeta` describes static UI metadata: `id`, `name`, `category`, `description`, `equation`, `controls: &[ParamSpec]`, `presets: &[PresetSpec]`, and `default_colormap`.

Controls are declared with `const fn` builders on `ParamSpec`: `range`, `range_unit`, `select` (with `SelectOption` values/labels), `toggle`, and `button`. Runtime values use `ParamValue::{Float, Int, Bool, Str}` with conversion helpers (`as_f64`, `as_i64`, `as_bool`, `as_str`) and `to_json`.

Lifecycle through `AetherEngine`:
1. `create(id, width, height, seed)` clamps dimensions to `>= 64` (default engine `800x600`, seed `1337`) and calls `sims::create_sim`, constructing `Box::new(<Sim>::new(width, height, seed))`.
2. `resize` forwards to `Simulation::resize`; `reset` re-initializes state from the seed.
3. Each frame, the host calls `step(dt)` (typically `dt = 1/60`).
4. User input maps to `set_param`, `apply_preset`, and `pointer` (`Down`, `Move`, `Up`, `Wheel`; `buttons & 1` primary, `buttons & 2` secondary).
5. The host calls `render(colormap)` and periodically reads `metrics_json()`.

See `crates/aether-core/src/sims/slime_mold.rs` for a multi-mode reference (`SlimeMoldSim`):
- Static `CONTROLS`, `PRESETS`, and `MODE_OPTS` tables feed `SimMeta::META`.
- A deterministic LCG (`rand`, multiplier `6364136223846793005`) uses `seed` (default `1337`).
- Four modes (`foraging`, `maze`, `streaming`, `memory`) dispatch in `step`, `reset`/`init_layout`, and `render_field`; grids are `GW=160 x GH=120`, `MW=48 x MH=32`, and `SW=16 x SH=12`.
- `set_param` clamps values and calls `reset()` on structural changes (`behavior_mode`, `agents`, `seed`); `param` mirrors every key.
- `apply_preset` switches mode and resets; `pointer` stamps food (`buttons & 1`) or repellent (`buttons & 2`).

## 3. State JSON, Field RGBA & DrawList Rendering

- **Metadata JSON**: `list_meta_json()` serializes `all_meta()` into the array consumed by `web/app.js` and `/api/sims`. Control types serialize as `range`, `select`, `toggle`, `button`.
- **Metrics JSON**: `AetherEngine::metrics_json()` emits `{"metrics":[["Key","Value"],...],"plotKey":"...","plotValue":123.4}` into an internal `json_buf` (exposed via `json_ptr`/`json_len`). Non-finite `plotValue` becomes `null`; `primary_metric()` drives the live plot and metric history.
- **Field RGBA mode (`render_mode == 0`)**: `render(colormap)` allocates `width * height * 4` bytes and calls `sim.render_field(...)`. Returning `true` sets mode 0. Sims typically build a `f32` field and call `write_field(&field, w, h, out, colormap, min, max)` -> `colormaps::write_field_rgba`, mapping normalized values through one of 12 colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`) into opaque RGBA (`alpha = 255`).
- **DrawList mode (`render_mode == 1`)**: if `render_field` returns `false`, `AetherEngine` clears `DrawList` to background `[0.043, 0.055, 0.067]` and calls `render_drawlist`. `DrawList::line` appends 8 `f32`s per segment `(x1, y1, x2, y2, r, g, b, a)`; `DrawList::circle` appends 7 `f32`s `(x, y, radius, r, g, b, a)`.
- **WASM ABI (`crates/aether-wasm/src/lib.rs`)**: `aether_ping`, `aether_scratch_ptr/len`, `aether_list_meta_ptr/len`, `aether_create`, `aether_resize`, `aether_reset`, `aether_apply_preset`, `aether_step`, `aether_set_param_f64/bool/str`, `aether_pointer`, `aether_render(colormap_id)`, `aether_pixel_ptr/len/width/height`, `aether_segments_ptr/len`, `aether_circles_ptr/len`, `aether_background`, `aether_metrics_ptr/len`. Strings pass as `(ptr, len)` or via the scratch buffer.
- **Browser rendering (`web/app.js`)**: `initWasm()` fetches `./aether_core.wasm`, reads `aether_list_meta_*`, and stores `metaList`. `renderFrame()` copies mode-0 pixels into an offscreen `ImageData` and scales onto `#sim-canvas`, or draws mode 1 from `aether_background`, `aether_segments_*` (batched into `Path2D` per RGBA style), and `aether_circles_*` with `globalCompositeOperation = "lighter"`.
- **Web app loop & features**: `requestAnimationFrame` loop clamps `dt <= 0.05` and steps when running; `updateMetrics()` throttles at 160 ms, updates pills/table, keeps 90-point live plot and 300-point history (CSV export), and supports favorites/recents, search, dark/paper theme, vi/en i18n, URL hash/query state, notebook snapshots, PNG/CSV/state export, telemetry recording, keyboard shortcuts, and `window.__aether`.

## 4. Testing Layers

1. **Rust unit tests** (`cargo test --workspace`): per-sim `#[cfg(test)] mod tests` (see `slime_mold.rs`) verify presets, controls, pointer events, non-empty render, finite metrics, and domain invariants (trail reinforcement, maze conductance concentration, shuttle flow reversal/sync). `aether-server` tests cover MIME mapping, `/health`, `/api/sims` (>= 76 entries), and route lookup.
2. **CLI validation** (`aether-cli`):
   - `validate` (320x240, 20 steps) and `check-all` (480x360, 15 steps): create/reset/step/render every sim, assert buffer alignment/size (`w*h*4` or segments `% 8 == 0`, circles `% 7 == 0`), finite buffers/background, and non-empty finite metrics.
   - `fuzz [seeds]`: randomly mutates params, pointers, and steps across seeds, checking buffers and finite metrics.
   - `info`, `run`, `render`, `gallery`, `report`, `metrics`, `list`, `meta`: inspection, PPM frame export, and telemetry JSON reports.
3. **WASM ABI & i18n checks** (`tests/wasm_abi.mjs`, `tests/i18n_check.mjs`): verify the built `.wasm` exports/behavior and that every registered sim has complete translations (`name_vi`, `explain_vi`, `controls_vi`, `presets_vi` checked by `getTranslationCoverage`).
4. **Performance & convergence**: `aether-cli bench`, `bench-suite [steps]` (median/min/mean over 3 repeats at 640x480), and `convergence` (`bench.rs`) measure step/render timings and physics invariants (RK4/Verlet order, FFT round-trip, N-body figure-8 drift, per-sim convergence JSON including `slimeMold`).

## 5. Build & Verification Pipeline

- `tools/build-wasm.ps1` prepends `C:\Users\AvadaGroup\.cargo\bin` to `PATH`, runs:
  `cargo build --release --target wasm32-unknown-unknown -p aether-wasm`
  then copies `target\wasm32-unknown-unknown\release\aether_wasm.wasm` to `web\aether_core.wasm`.
- `tools/check-all.ps1` runs four steps in order and exits non-zero if any fails:
  1. `cargo test --workspace`
  2. `pwsh -NoProfile -File tools/build-wasm.ps1`
  3. `node tests/wasm_abi.mjs`
  4. `node tests/i18n_check.mjs`
- Local UI server: `cargo run -p aether-server -- [port] [web_root]` (default `127.0.0.1:4173`, root `web`). It serves `/api/sims` (`no-cache`), `/health` (`{"status":"ok","sims":N}`, `no-store`), `/credit.json` from `.audit/credit_latest.json`, and static files with canonical path-traversal checks, MIME mapping (`.wasm` -> `application/wasm`), and `no-cache` for HTML/CSS/JS/WASM.

## 6. Adding a New Simulation (Step-by-Step)

1. **Create module**: `crates/aether-core/src/sims/<id>.rs`. Define `pub struct <Name>Sim`, `pub const META: SimMeta` (`id`, `name`, `category`, `description`, `equation`, `controls`, `presets`, `default_colormap`), and `pub fn new(width: u32, height: u32, seed: u64) -> Self` (clamp dimensions `>= 64`, default seed `0 -> 1337`, call `reset()`). Implement `Simulation`, overriding `primary_metric` and either `render_field` (returning `true`) or `render_drawlist` (returning `true`). Clamp parameters in `set_param` and mirror them in `param`.
2. **Register in `crates/aether-core/src/sims/mod.rs`**:
   - Add `pub mod <id>;`.
   - Add `"<id>" => Some(Box::new(<id>::<Name>Sim::new(width, height, seed)))` to `create_sim`.
   - Append `&<id>::<Name>Sim::META` to `all_meta()`.
3. **Add i18n entry**: Add translations in `web/i18n.js` or the matching `web/i18n_sims_*.js` bundle with `name_vi`, `category_vi`, `desc_vi`, `explain_vi`, `explain_en`, `controls_vi`, `options_vi`, and `presets_vi` so `getTranslationCoverage` and `tests/i18n_check.mjs` pass.
4. **Add validation tests**: Add `#[cfg(test)] mod tests` in the new sim file covering presets, controls, pointer events, render output, finite metrics, and at least one physical invariant. Run `cargo test --workspace` and `cargo run -p aether-cli -- validate` (plus `fuzz`).
5. **Update docs**: Document the model/equation in `META.description`/`equation`, the `web/i18n.js` explanation, and any relevant `docs/` index.
6. **Add bench / convergence coverage**: `bench`, `bench-suite`, `validate`, `check-all`, `fuzz`, `report`, and `gallery` automatically iterate `all_meta()`. If the sim has a convergence or invariant study, add it to `run_convergence()` in `crates/aether-cli/src/bench.rs`.
7. **Rebuild WASM & verify**: Run `pwsh -NoProfile -File tools/check-all.ps1` (or `tools/build-wasm.ps1` then the Node checks) to refresh `web/aether_core.wasm` and verify everything end-to-end.
