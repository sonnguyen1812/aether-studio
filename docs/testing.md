# Aether Testing Guide

This document describes the test suites, commands, local CI workflow, validation-test
conventions, and runtime budgets for Aether. All Node scripts are zero-dependency ESM
targeting **Node 22+**; Rust tests run through the workspace toolchain
(`cargo test --workspace`).

## Prerequisites

- Rust toolchain with the `wasm32-unknown-unknown` target
  (`rustup target add wasm32-unknown-unknown`).
- Node.js 22+ (no `npm install` required for the checks).
- PowerShell 7 (`pwsh`) for `tools/*.ps1` scripts; they prepend
  `C:\Users\AvadaGroup\.cargo\bin` to `PATH`.
- `dev-browser` CLI for the UI end-to-end check:
  `npm install -g dev-browser && dev-browser install`.
- Rebuild `web/aether_core.wasm` with `tools/build-wasm.ps1` after any Rust change
  before running the Node WASM checks.

## Suite Map

### Rust workspace tests (`cargo test --workspace`)

| Suite | Location | Coverage |
| --- | --- | --- |
| Sim unit tests | `crates/aether-core/src/sims/*.rs` (`#[cfg(test)]`) | Per-simulation numerical and behavioural unit checks (277 `#[test]` functions across active sims). |
| Server unit tests | `crates/aether-server/src/main.rs` | 4 HTTP/static-serving unit tests. |
| Physics validation | `crates/aether-core/tests/physics_validation.rs` | 65 cross-simulation tests through the public `Simulation`/`AetherEngine` API: conservation (energy, norm, dye/mass, grains), stability and boundedness, invariants (`div B`, `p_c` spanning, Carnot efficiency), and drawlist finiteness/bounds. |
| Convergence | `crates/aether-core/tests/convergence.rs` | 6 numerical-order tests: RK4 ~4th order, Velocity Verlet ~4x drift reduction, 1D/2D FFT round-trip + Parseval, N-body figure-8 `dt` scaling, quantum norm conservation over 100 steps, Barnes-Hut `theta` drift. |
| Property / fuzz | `crates/aether-core/tests/property_fuzz.rs` | 5 engine-wide tests at `240x180`: registry uniqueness (`all_meta`), every sim runs/renders finitely, random valid params + pointer fuzz (3 configs/sim), every preset applies, same-seed determinism and valid JSON metrics. |
| Slime mold behavior | `crates/aether-core/tests/slime_mold_behavior.rs` | 8 Physarum integration tests: maze shortest-path, foraging network, chemotaxis salt avoidance, streaming sync/reversal, habituation/recovery, pointer food/repellent, all-control param roundtrip, same-seed determinism. |

Run everything natively:

```powershell
cargo test --workspace
```

Target a single suite while iterating:

```powershell
cargo test -p aether-core --test physics_validation
cargo test -p aether-core --test convergence
cargo test -p aether-core --test property_fuzz
cargo test -p aether-core --test slime_mold_behavior
cargo test -p aether-core slime_mold
```

### Node / WASM checks (`tests/*.mjs`)

- **`node tests/wasm_abi.mjs`** — Loads `web/aether_core.wasm` with
  `WebAssembly.instantiate`. Verifies `memory`, all required C ABI exports
  (`aether_ping`, scratch/list-meta/param/pointer/render/pixel/segment/circle/metrics
  getters), `aether_ping() === 1`, 16-byte-aligned 4096-byte scratch buffer, and
  metadata JSON with `>= 80` unique simulations (each with controls and presets).
  Then exercises every simulation at `640x480`, seed `1337`, 20 steps at `dt = 1/60`:
  preset, f64/bool/str params, pointer down/move/wheel/up, render (`0` = non-zero RGBA
  pixel buffer; `1` = finite drawlist with stride 8/7 and finite background), and
  parses metrics JSON (`metrics` array of string pairs, finite `plotValue`).
- **`node tests/i18n_check.mjs`** — Loads `web/aether_core.wasm` (meta JSON) and
  imports `web/i18n.js`. Checks `>= 80` sims and required IDs (`slime_mold`,
  `double_pendulum`, `bz_reaction`, `kelvin_helmholtz`, `turing`, `hopfield`,
  `rayleigh_benard`, `ising_3d`, `lotka_volterra`, `chua_circuit`,
  `coupled_pendulums`, `izhikevich_network`), completeness of `SIM_TRANSLATIONS`
  (`name_vi`, `category_vi`, `desc_vi`, `explain_vi >= 100` chars, `explain_en >= 50`
  chars, every non-button control in `controls_vi`, every preset in `presets_vi`,
  every select option in `options_vi`), slime-mold `Physarum` + keyword coverage,
  EN/VI `UI_STRINGS` key parity and required UI keys, `>= 12` shortcuts including
  `Toggle language`, `t("creditRemaining", ...)` interpolation in both languages, and
  non-empty `getSimText(meta, "vi").explanation` for all sims.
- **`node tests/ui_e2e.mjs`** — Browser smoke test via the `dev-browser` CLI against
  `http://127.0.0.1:4173/`. Start the server first:
  `cargo run --release -p aether-server`. The script waits up to 15 s for
  `window.__aether`, pauses the rAF loop, then checks: every sim in `#sim-select`
  selects and renders presets/controls/metrics/table rows;
  play/pause/step/reset/export/URL/seed/random/next-preset buttons exist and work;
  help overlay opens on `?` and closes on `Escape`; keyboard shortcuts `T`/`S`/`/`/`P`
  toggle and restore theme/favorite/search/colormap; plot canvas, notebook
  save/export/import, Copy Metrics, Export State, favorites + favorites-only filter,
  theme toggle, telemetry recording toggle, mobile rail toggles, numeric FPS badge;
  default `lang="vi"`, slime-mold explanation (`Physarum`, `Sinh học`),
  `setLang("en")`/`setLang("vi")` round-trip; no computed font-size `< 11px`; zero page
  errors or `console.error` output.

### Build and orchestration tools

- **`tools/build-wasm.ps1`** — Runs
  `cargo build --release --target wasm32-unknown-unknown -p aether-wasm` and copies
  `target\wasm32-unknown-unknown\release\aether_wasm.wasm` to `web\aether_core.wasm`
  (overwriting the served artifact).
- **`tools/check-all.ps1 [-SkipRelease] [-Ui]`** — Local CI-style sequential runner.
  Steps: `cargo test --workspace` -> `tools/build-wasm.ps1` ->
  `node tests/wasm_abi.mjs` -> (unless `-SkipRelease`)
  `cargo build --release -p aether-cli -p aether-server` -> (with `-Ui`)
  `node tests/ui_e2e.mjs`. Prints per-step PASS and elapsed seconds and stops on the
  first non-zero exit. Note: `tests/i18n_check.mjs` is not part of `check-all.ps1`;
  run it explicitly, and there is currently no `.github/workflows` file in the repo.

```powershell
pwsh tools/check-all.ps1 -Ui
node tests/i18n_check.mjs
```

Complementary CLI smoke checks (release binary; see `docs/benchmarks.md` for flags
and methodology): `aether-cli validate` (all sims, `320x240`, 20 steps),
`aether-cli check-all` (`480x360`, 15 steps), `aether-cli fuzz [seeds]`,
`aether-cli convergence`, `aether-cli bench` / `bench-suite`.

## Adding Validation Tests

1. **Pick the right home.** Cross-simulation physics invariants (conservation,
   boundedness, qualitative response) belong in
   `crates/aether-core/tests/physics_validation.rs`; numerical order/step-size
   studies in `convergence.rs`; engine-wide invariants in `property_fuzz.rs`
   (automatically covers every sim returned by `all_meta()`); sim-specific behavioral
   workflows in a dedicated integration file such as `slime_mold_behavior.rs`; small
   pure/unit checks in a `#[cfg(test)] mod tests` block at the bottom of the sim's
   `.rs` file.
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
   `tests/i18n_check.mjs`), valid metadata/controls/presets (checked by `wasm_abi.mjs`
   and `property_fuzz.rs`), and a rebuilt `web/aether_core.wasm`.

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
- **Test-suite expectations**: `cargo test --workspace` runs unit tests plus 84
  integration tests (65 physics, 6 convergence, 5 property/fuzz, 8 slime-mold) in
  debug profile; `wasm_abi.mjs` steps all `>= 80` sims at `640x480` for 20 steps;
  `ui_e2e.mjs` sleeps 30 ms per sim and spawns `dev-browser --timeout 120 run` with a
  180 s process timeout; `check-all.ps1` prints actual elapsed seconds per step so
  regressions are visible.
