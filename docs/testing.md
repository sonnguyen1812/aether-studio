# Aether Testing Guide

This document describes the test suites, commands, local CI workflow, validation-test
conventions, and runtime budgets for Aether. All Node scripts are zero-dependency ESM
targeting **Node 22+**; Rust tests run through the workspace toolchain
(`cargo test --workspace`).

## Prerequisites

- Rust toolchain with the `wasm32-unknown-unknown` target
  (`rustup target add wasm32-unknown-unknown`).
- Node.js 22+ (no `npm install` required for the checks).
- PowerShell 7 (`pwsh`) for `tools/*.ps1` scripts; `tools/build-wasm.ps1` prepends
  `C:\Users\AvadaGroup\.cargo\bin` to `PATH`, while `tools/check-all.ps1` prepends
  `$env:CARGO_HOME\bin` (or `$HOME\.cargo\bin` when `CARGO_HOME` is unset).
- `dev-browser` CLI for the UI end-to-end check:
  `npm install -g dev-browser && dev-browser install`.
- Rebuild `web/aether_core.wasm` with `tools/build-wasm.ps1` after any Rust change
  before running the Node WASM checks.

## Suite Map

### Rust workspace tests (`cargo test --workspace`)

| Suite | Location | Coverage |
| --- | --- | --- |
| Sim unit tests | `crates/aether-core/src/sims/*.rs` (`#[cfg(test)]`) | Per-simulation numerical and behavioural unit checks. |
| Server unit tests | `crates/aether-server/src/main.rs` (`#[cfg(test)]`) | 4 HTTP/static-serving unit tests: MIME type mapping, `/health` JSON, `/api/sims` JSON (`>= 76` entries), and `json_route_body` known/missing routes. |
| Physics validation | `crates/aether-core/tests/physics_validation.rs` | 80 cross-simulation tests through the public `Simulation` API: conservation (energy, norm, dye/mass, grains, momentum), stability and boundedness, invariants (`div B`, `p_c` spanning, Carnot efficiency, dispersion relations, Doppler factor, Larmor precession), qualitative responses, and drawlist/render finiteness/bounds. |
| Legacy validation | `crates/aether-core/tests/legacy_validation.rs` | 6 standalone public-API tests for core simulations: wave pulse propagation/reflection, pendulum small-amplitude energy conservation, Lorenz bounded attractor/divergence, reaction-diffusion pattern/mass bounds, Ising low/high-temperature ordering, and sandpile avalanche grain conservation. |
| Convergence | `crates/aether-core/tests/convergence.rs` | 6 numerical-order tests: RK4 ~4th order, Velocity Verlet ~4x drift reduction, 1D/2D FFT round-trip + Parseval, N-body figure-8 `dt` scaling, quantum norm conservation over 100 steps, Barnes-Hut `theta` drift. |
| Property / fuzz | `crates/aether-core/tests/property_fuzz.rs` | 5 engine-wide tests at `240x180`: registry uniqueness (`all_meta`), every sim runs/renders finitely, random valid params + pointer fuzz (3 configs/sim), every preset applies, same-seed determinism and valid JSON metrics. |
| Sim invariants | `crates/aether-core/tests/sim_invariants.rs` | 1 all-sim invariant sweep at `320x240` (seed 42): create + 3-step finite metrics and primary metric, render field or drawlist non-zero/finite with strides 8/7, every preset applies with finite metrics, every non-button control exercised across its values, and pointer down/move/wheel/up at center keep metrics finite. |
| State roundtrip | `crates/aether-core/tests/state_roundtrip.rs` | 1 all-sim sweep at `800x600` (seed 1337): steps 5 frames, asserts non-empty keys and finite metrics/primary metric, then steps original and restored sims; currently records each sim as skipped because `Simulation` exposes no `state_json`/`load_state` serialization API. |
| Slime mold behavior | `crates/aether-core/tests/slime_mold_behavior.rs` | 8 Physarum integration tests: maze shortest-path, foraging network, chemotaxis salt avoidance, streaming sync/reversal, habituation/recovery, pointer food/repellent, all-control param roundtrip, same-seed determinism. |
| Slime mold extra | `crates/aether-core/tests/slime_mold_extra.rs` | 4 additional `SlimeMoldSim` public-API tests: pointer food/repellent modify rendered fields with finite metrics, param roundtrip for all 12 controls, behavior-mode switching (`foraging`/`maze`/`streaming`/`memory` + unknown fallback) resets steps cleanly with finite metrics, and same-seed determinism vs different-seed divergence. |

Run everything natively:

```powershell
cargo test --workspace
```

Target a single suite while iterating:

```powershell
cargo test -p aether-core --test physics_validation
cargo test -p aether-core --test legacy_validation
cargo test -p aether-core --test convergence
cargo test -p aether-core --test property_fuzz
cargo test -p aether-core --test sim_invariants
cargo test -p aether-core --test state_roundtrip
cargo test -p aether-core --test slime_mold_behavior
cargo test -p aether-core --test slime_mold_extra
cargo test -p aether-core slime_mold
cargo test -p aether-server
```

### Node / WASM checks (`tests/*.mjs`)

- **`node tests/wasm_abi.mjs`** — Loads `web/aether_core.wasm` with
  `WebAssembly.instantiate`. Verifies `memory`, all required C ABI exports
  (`aether_ping`, `aether_list_meta_ptr/len`, `aether_scratch_ptr/len`,
  `aether_create`, `aether_resize`, `aether_reset`, `aether_apply_preset`,
  `aether_step`, `aether_set_param_f64/bool/str`, `aether_pointer`, `aether_render`,
  `aether_pixel_ptr/len/width/height`, `aether_segments_ptr/len`,
  `aether_circles_ptr/len`, `aether_background`, `aether_metrics_ptr/len`),
  `aether_ping() === 1`, a 16-byte-aligned scratch buffer (`scratchCap >= 64`), and
  metadata JSON with `>= 89` unique simulations (each with non-empty controls and
  presets). Then exercises every simulation at `640x480`, seed `1337`, 20 steps at
  `dt = 1/60`, colormap `9` (`copper`): first preset, range control (plus toggle or a
  second range), select control if present (`>= 2` params set), pointer
  down/move/wheel/up, render (`0` = non-zero RGBA pixel buffer with matching
  dimensions; `1` = non-empty finite drawlist with stride 8/7 and finite background),
  and parses metrics JSON (`metrics` array of string pairs, finite `plotValue` when
  present).
- **`node tests/i18n_check.mjs`** — Loads `web/aether_core.wasm` (meta JSON) and
  imports `web/i18n.js`. Checks `>= 89` sims and 21 required IDs (`slime_mold`,
  `double_pendulum`, `bz_reaction`, `kelvin_helmholtz`, `turing`, `hopfield`,
  `rayleigh_benard`, `ising_3d`, `lotka_volterra`, `chua_circuit`,
  `coupled_pendulums`, `izhikevich_network`, `three_body`, `fitzhugh_nagumo`,
  `mandelbulb`, `rossler_attractor`, `rayleigh_taylor`, `maxwell_2d`,
  `orbital_resonance`, `fpu_chain`, `quantum_walk`), completeness of
  `SIM_TRANSLATIONS` (`name_vi`, `category_vi`, `desc_vi`, `explain_vi >= 100` chars,
  `explain_en >= 50` chars, every non-button control in `controls_vi`, every preset in
  `presets_vi`, every select option in `options_vi`), slime-mold `Physarum` + `>= 3`
  of keywords (`Tero`, `Jones`, `shuttle`, `con ch`, `quen`, `dự đoán`, `mạch`),
  EN/VI `UI_STRINGS` key parity, 14 required UI keys (`brandSub`, `simulation`,
  `presets`, `parameters`, `telemetry`, `explanationTitle`, `helpTitle`,
  `langToggleLabel`, `searchPlaceholder`, `export`, `labNotebook`,
  `creditRemaining`, `shortcuts`, `metrics`), `>= 12` shortcuts including
  `Toggle language` with matching action keys, `t("creditRemaining", ...)`
  interpolation in both languages, and non-empty `getSimText(meta, "vi").explanation`
  for all sims.
- **`node tests/i18n_logic.mjs`** — Zero-dependency Node ESM logic test for
  `web/i18n.js` (installs minimal `localStorage`, `window.location`, `location`, and
  `document` stubs before import). Verifies default `vi` language and
  `document.documentElement.lang`, `LANGS = ["vi", "en"]`, `UI_STRINGS` metric and
  shortcut tables, `t()` lookup/interpolation/missing-key fallback, `tShortcut`,
  `translateMetric` in both languages, `>= 89` `SIM_TRANSLATIONS` entries with sample
  entries (`slime_mold`, `lorenz`, `fpu_chain`, `quantum_walk`), `getSimText` and
  `getSimSearchHaystack` across all translated sims, and `toggleLang`
  switching/persistence (`aether-lang`) plus invalid-language fallback to `vi`.
- **`node tests/static_ui_check.mjs`** — Zero-dependency static check over
  `web/index.html`, `web/app.js`, `web/sw.js`, `web/i18n.js`, and
  `web/manifest.webmanifest` (importing `web/i18n_ui.js` and `web/i18n.js`). Verifies
  DOM hooks (`#lang-toggle-btn`, `#sim-explanation`, `#explanation-panel`),
  `<html lang="vi">`, manifest link, every `data-i18n*` key in `index.html` exists in
  both `UI_STRINGS.en` and `UI_STRINGS.vi`, `app.js` imports `./i18n.js` and
  references `t(`, `simText`, `renderExplanation`, `applyLanguage`, `lang-toggle-btn`,
  `sw.js` `CACHE` prefix `"aether-"` and required precached `ASSETS` (`./i18n.js`,
  `./i18n_ui.js`, `./i18n_sims_1.js`..`./i18n_sims_6.js`, `./manifest.webmanifest`,
  `./aether_core.wasm`), valid `manifest.webmanifest` fields (`name`, `short_name`,
  `start_url`, `display`, `icons`), and `i18n.js` exports (`t`, `getLang`, `setLang`,
  `getSimText`, `SIM_TRANSLATIONS`).
- **`node tests/ui_e2e.mjs`** — Browser smoke test via the `dev-browser` CLI against
  `http://127.0.0.1:4173/`. Start the server first:
  `cargo run --release -p aether-server`. The script first checks reachability with a
  3 s fetch timeout, then runs `dev-browser --timeout 120 run` (180 s process timeout),
  waits up to 15 s for `window.__aether`, pauses the rAF loop, then checks: every sim
  in `#sim-select` selects and renders presets/controls/metrics/table rows; required
  buttons (`btn-play`, `btn-step`, `btn-reset`, `btn-fullscreen`, `export-png-btn`,
  `export-csv-btn`, `copy-url-btn`, `random-seed-btn`, `random-params-btn`,
  `next-preset-btn`) exist and work, with export/copy buttons enabled; play/pause
  state is restored; help overlay opens on `?` and closes on `Escape`; keyboard
  shortcuts `T`/`S`/`/`/`P` toggle and restore theme/favorite/search/colormap; plot
  canvas, notebook save/delete/export/import, Copy Metrics, Export State, favorites +
  favorites-only filter, theme toggle, telemetry recording toggle, mobile rail toggles
  (`#btn-toggle-sims`/`#btn-toggle-controls`), numeric FPS badge; default `lang="vi"`,
  slime-mold explanation (`Physarum`, `Sinh học`), `setLang("en")`/`setLang("vi")`
  round-trip (language button label `VI`); no computed font-size `< 11px`; zero page
  errors or `console.error` output.

### Build and orchestration tools

- **`tools/build-wasm.ps1`** — Runs
  `cargo build --release --target wasm32-unknown-unknown -p aether-wasm` and copies
  `target\wasm32-unknown-unknown\release\aether_wasm.wasm` to `web\aether_core.wasm`
  (overwriting the served artifact).
- **`tools/check-all.ps1`** — Local CI-style sequential runner. Steps:
  `cargo test --workspace` -> `pwsh -NoProfile -File tools/build-wasm.ps1` ->
  `node tests/wasm_abi.mjs` -> `node tests/i18n_check.mjs`. Runs every step in order,
  printing `==> <step>` and `PASS:`/`FAIL:` per step, then exits non-zero if any step
  failed. Note: `tests/i18n_logic.mjs`, `tests/static_ui_check.mjs`, and
  `tests/ui_e2e.mjs` are not part of `check-all.ps1`; run them explicitly, and there
  is currently no `.github/workflows` file in the repo.

```powershell
pwsh tools/check-all.ps1
node tests/i18n_logic.mjs
node tests/static_ui_check.mjs
node tests/i18n_check.mjs
```

Complementary CLI smoke checks (release binary; see `docs/benchmarks.md` for flags
and methodology): `aether-cli validate` (all sims, `320x240`, 20 steps),
`aether-cli check-all` (`480x360`, 15 steps), `aether-cli fuzz [seeds]`,
`aether-cli convergence`, `aether-cli bench` / `bench-suite`.

## Adding Validation Tests

1. **Pick the right home.** Cross-simulation physics invariants (conservation,
   boundedness, qualitative response) belong in
   `crates/aether-core/tests/physics_validation.rs` (with legacy standalone checks in
   `legacy_validation.rs`); numerical order/step-size studies in `convergence.rs`;
   engine-wide invariants in `property_fuzz.rs` (automatically covers every sim
   returned by `all_meta()`); all-sim metadata/control/preset/pointer/render/metrics
   sweeps in `sim_invariants.rs`; state roundtrip checks in `state_roundtrip.rs`;
   sim-specific behavioral workflows in a dedicated integration file such as
   `slime_mold_behavior.rs` or `slime_mold_extra.rs`; server/HTTP route tests in
   `crates/aether-server/src/main.rs`; small pure/unit checks in a
   `#[cfg(test)] mod tests` block at the bottom of the sim's `.rs` file.
2. **Use the public API.** Construct the sim (`Sim::new(w, h, seed)` or
   `AetherEngine::new()` + `create(id, w, h, seed)`), `apply_preset(...)`,
   `set_param(...)`, step a deterministic count at `1.0 / 60.0`, then assert on
   `metrics()` / typed accessors / `render` output. Helpers in `physics_validation.rs`
   (`metric_f64` tolerating units, `assert_drawlist_finite`) and `property_fuzz.rs`
   (`assert_finite_buffers`, `assert_metrics_json`) show the expected rigor.
3. **Keep assertions deterministic and bounded.** Use fixed seeds, avoid wall-clock
   thresholds, assert relative drift/norm/bounds rather than exact floats, check
   `is_finite()` on all emitted values and metric JSON (no `NaN`/`inf`), and remember
   drawlist layout: segments are 8 `f32` per primitive, circles 7 `f32`.
4. **Keep runtime reasonable.** Use smaller resolutions (e.g. `240x180` or `160x120`)
   and short step counts for smoke/property tests; reserve `800x600` for physics
   studies that need spatial resolution. Prefer one focused test per invariant with a
   descriptive failure message.
5. **Register new sims/UI strings.** Adding a simulation, control, preset, or select
   option requires matching `SIM_TRANSLATIONS` entries in `web/i18n.js` (checked by
   `tests/i18n_check.mjs` and `tests/i18n_logic.mjs`), valid metadata/controls/presets
   (checked by `wasm_abi.mjs`, `property_fuzz.rs`, and `sim_invariants.rs`), matching
   static UI/manifest/service-worker hooks (checked by `tests/static_ui_check.mjs`),
   and a rebuilt `web/aether_core.wasm`.

## Known Runtime Budgets

- **Interactive frame budget**: 60 Hz = **16.67 ms** per frame total (native step +
  Rust render + WASM glue + JS/Canvas2D + metrics/UI). Native `msPerStep` is only a
  lower bound. Always benchmark `--release` (workspace profile: `opt-level = 3`,
  `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) using the
  median of 3 fresh-engine repeats (`aether-cli bench-suite`) at `640x480`, seed
  `1337`, `dt = 1/60`.
- **Heaviest native steps (analytical estimates)**: `seismic` (~41 full-grid passes
  per frame at `640x480` with the 8-substep clamp), `mhd` (up to ~68 2D FFTs/step plus
  allocations), `gpe` (4 FFTs/step plus transcendentals/`atan2` diagnostics),
  `cahn_hilliard` (3 FFTs/step plus domain flood fill in metrics), `slime_mold`
  (19,200-cell trail grid, 3,500 default agents, 30/20 SOR iterations in
  maze/streaming), `percolation` (up to ~27.6k drawlist primitives; browser JS
  `rgba(...)`/`Path2D` bucketing often dominates native stepping), plus `fluid`,
  `wave`, `turing`, `ising_3d`, `hopfield`, `izhikevich_network`, and
  `rayleigh_benard`.
- **WASM limits**: strings pass through a 4096-byte scratch buffer; `web/app.js` caps
  device pixel ratio at 2 and clamps the stage to at least `200x200`; metrics polling
  is throttled to 160 ms.
- **Test-suite expectations**: `cargo test --workspace` runs unit tests (sims + 4
  server tests) plus 111 integration tests (80 physics validation, 6 legacy
  validation, 6 convergence, 5 property/fuzz, 1 sim invariants, 1 state roundtrip, 8
  slime mold behavior, 4 slime mold extra) in debug profile; `wasm_abi.mjs` steps all
  `>= 89` sims at `640x480` for 20 steps and `i18n_check.mjs` verifies i18n coverage
  across all `>= 89` sims; `i18n_logic.mjs` and `static_ui_check.mjs` are fast
  Node-only checks; `ui_e2e.mjs` sleeps 30 ms per sim and spawns
  `dev-browser --timeout 120 run` with a 180 s process timeout; `check-all.ps1` runs
  the four core steps sequentially and reports per-step PASS/FAIL.
