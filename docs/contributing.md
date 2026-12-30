# Contributing to Aether

Practical guide for contributing to **Aether**, a Rust + WebAssembly computational physics studio in `d:\tools\random\aether`.

## 1. Repository layout

- `crates/aether-core/src/sims/` — simulation physics modules, each with `#[cfg(test)]` unit tests.
- `crates/aether-core/tests/` — integration checks: `physics_validation.rs`, `convergence.rs`, `property_fuzz.rs`, `slime_mold_behavior.rs`.
- `crates/aether-wasm/` — C-ABI exports compiled to `web/aether_core.wasm`.
- `crates/aether-server/`, `crates/aether-cli/` — static HTTP server and CLI validate/fuzz/bench tools.
- `web/` — zero-build static UI: `index.html`, `styles.css`, `app.js`, `i18n*.js`, `sw.js`.
- `tests/` — zero-dependency Node 22+ ESM checks (`wasm_abi.mjs`, `i18n_check.mjs`, `static_ui_check.mjs`, `ui_e2e.mjs`).
- `tools/` — PowerShell 7 scripts (`build-wasm.ps1`, `check-all.ps1`).
- `docs/` — technical docs (see section 8).

## 2. Code style

- **Rust**: write clear code; keep hot simulation loops efficient without breaking numerical stability; avoid `unwrap()`/`expect()` on hot paths; use `f32` for field/drawlist buffers and `f64` only where precision requires it.
- **JavaScript**: plain ESM with no build step and no `npm install`; keep `tests/*.mjs` on Node 22+ and `web/` browser-compatible.
- **Error handling**: return errors or safe defaults from public entry points; malformed parameters/pointers must never panic the engine.
- **Naming**: keep simulation ids, parameter keys, and preset ids consistent across metadata and translations.

## 3. Physics validation requirements

Every new simulation or physics change must include numerical validation:

1. **Pick the right test home** (from `docs/testing.md`):
   - Small pure/unit checks: `#[cfg(test)] mod tests` in the sim's `.rs` file.
   - Cross-simulation invariants (conservation, boundedness, qualitative response): `crates/aether-core/tests/physics_validation.rs`.
   - Numerical order / step-size studies: `convergence.rs`.
   - Engine-wide invariants: `property_fuzz.rs` (automatically covers every sim from `all_meta()`).
   - Specific behavior workflows: a dedicated integration file such as `slime_mold_behavior.rs`.
2. **Use the public API**: build the sim with `Sim::new(w, h, seed)` or `AetherEngine::new()` + `create(id, w, h, seed)`, call `apply_preset`, `set_param`, step a fixed count at `dt = 1.0 / 60.0`, and assert on `metrics()`, typed accessors, or `render` output.
3. **Check conservation, norm, and bounds**:
   - Energy, quantum norm, dye/mass, or grains: assert relative drift/bounds rather than exact float equality.
   - Boundedness and finiteness: all emitted values, metric JSON, and drawlists must be finite (`is_finite()`, no `NaN`/`inf`).
   - Physical invariants where applicable (`div B`, `p_c` span, Carnot efficiency, etc.).
   - Drawlist layout: 8 `f32` per segment, 7 `f32` per circle, color channels in `0.0..=1.0`.
4. **Keep tests lean**: use `240x180` or `160x120` for smoke/property checks; reserve `800x600` for physics studies that need spatial resolution. Prefer one focused test per invariant with a descriptive failure message.

## 4. Determinism requirement

- Every simulation must be deterministic for a given seed and parameter/pointer sequence.
- Do not use wall-clock time, unseeded randomness, or environment-dependent global state inside stepping.
- Fix seeds in tests (e.g. `1337`) and avoid wall-clock timing thresholds; assert conserved values and invariants, not execution time.
- `property_fuzz.rs` verifies registry uniqueness, every preset applying cleanly, and finite buffers/valid metrics JSON under random params and pointer fuzz.

## 5. i18n checklist

Aether defaults to Vietnamese (`vi`) and supports `vi`/`en` via `web/i18n.js` and `web/i18n_ui.js` (see `docs/localization.md`):

- Every simulation **must** have a `SIM_TRANSLATIONS` entry (in `web/i18n_sims_1.js` … `web/i18n_sims_6.js` or `SLIME_MOLD_I18N`):
  - `name_vi`, `category_vi`, `desc_vi` (non-empty).
  - `explain_vi` (minimum 100 characters) and `explain_en` (minimum 50 characters), paragraphs separated by `\n\n`.
  - `controls_vi` for every non-`button` control.
  - `options_vi` for every `select` control and every option.
  - `presets_vi` for every preset.
- New `web/i18n_sims_N.js` files must be imported in `web/i18n.js`, merged into `SIM_TRANSLATIONS`, and added to `ASSETS` (with bumped `CACHE`) in `web/sw.js`.
- Shared UI strings: `UI_STRINGS.en` and `UI_STRINGS.vi` key sets must match; every `data-i18n*` key in `web/index.html` must exist in both tables.
- Run `node tests/i18n_check.mjs` (requires `>= 89` sims, required ids, `explain_*` lengths, key parity) and `node tests/static_ui_check.mjs`.

## 6. UI anti-slop constraints

Enforced by `docs/visual-design.md` and checked by `tests/static_ui_check.mjs` / `ui_e2e.mjs`:

- **No font below 11px** (computed font sizes must stay `>= 11px`).
- **No thick colored left borders** on cards/items; selected state uses full border + `--copper-wash`.
- **No violet/lavender**; stay within copper, cyanotype, sage, terracotta, and neutral grays.
- **No gradient text**, **no `backdrop-filter`/glass blur**; only `.help-dialog` and `.toast` carry shadows.
- **No nested cards**; use flat `.panel-block` sections with `.block-title`.
- **No emoji**; use inline SVG icons with `stroke="currentColor"`, `stroke-width="1.8"`, 13–16px (`aria-hidden="true"` next to visible text).
- **Semantic tokens only** from `:root` (no hardcoded hex in base rules); provide `html[data-theme="paper"]` overrides for new components.
- Use `border-radius: var(--radius)` (2px) and reuse existing button/panel classes (`.preset-btn`, `.action-btn`, `.icon-btn`, …).
- **Accessibility**: every interactive control needs `:focus-visible` (2px solid `--copper`, 2px offset); 44px touch targets under `max-width: 760px`; transitions respect `prefers-reduced-motion: reduce`.

## 7. WASM rebuild and ABI tests

- After **any Rust change**, run `pwsh tools/build-wasm.ps1` to build `wasm32-unknown-unknown` and overwrite `web/aether_core.wasm`.
- Keep the C-ABI and memory layout in `docs/wasm-abi.md`: 26 exports, 16-byte-aligned 4096-byte scratch buffer, RGBA8 pixel buffer, 8/7-`f32` drawlists, meta/metrics JSON.
- In JS, always call `*_ptr()`/`*_len()` before creating typed array views (memory growth detaches old views).
- Run `node tests/wasm_abi.mjs` (all sims at `640x480`, seed `1337`, 20 steps at `dt = 1/60`, including presets/params/pointer/render/metrics).
- For UI changes, start `cargo run --release -p aether-server` and run `node tests/ui_e2e.mjs` (requires `dev-browser`).

## 8. Docs structure

- `docs/testing.md` — suite map, validation conventions, runtime budgets.
- `docs/visual-design.md` — color tokens, typography, layout, anti-slop craft floor.
- `docs/wasm-abi.md` — C-ABI specification and memory layout.
- `docs/localization.md` — i18n architecture and translation workflow.
- `docs/benchmarks.md` — CLI flags and benchmark methodology.
- `docs/contributing.md` (this file) and `docs/dong-gop-vi.md` (Vietnamese version).
- Update the relevant doc in the same change whenever ABI, UI behavior, i18n keys, or test workflows change.

## 9. Local verification

```powershell
pwsh tools/check-all.ps1          # cargo test -> build-wasm -> wasm_abi -> i18n_check
node tests/static_ui_check.mjs    # static DOM/hooks/i18n/sw.js/manifest check
```

- `tools/check-all.ps1` runs `cargo test --workspace`, `tools/build-wasm.ps1`, `node tests/wasm_abi.mjs`, and `node tests/i18n_check.mjs` in order, printing PASS/FAIL per step and exiting non-zero on failure.
- For fast iteration, target one suite: `cargo test -p aether-core --test physics_validation`.

## 10. Review checklist

- [ ] Physics changes include unit + `physics_validation` tests (conservation, norm/bounds, finiteness) and convergence tests if integration changed.
- [ ] Output is deterministic for a given seed; no wall-clock dependence; metrics JSON is valid.
- [ ] Every simulation has complete VI + EN translations (`explain_vi`/`explain_en`, `controls_vi`, `options_vi`, `presets_vi`).
- [ ] `UI_STRINGS` keys match across `en`/`vi`; `index.html` `data-i18n*` keys and `sw.js` `ASSETS`/`CACHE` are updated.
- [ ] UI respects `docs/visual-design.md`: font `>= 11px`, semantic tokens, paper theme override, no side-tab borders, no blur/emoji, `:focus-visible`, reduced motion.
- [ ] `web/aether_core.wasm` rebuilt after Rust edits; ABI matches `docs/wasm-abi.md`.
- [ ] `pwsh tools/check-all.ps1`, `node tests/static_ui_check.mjs` (and `node tests/ui_e2e.mjs` for UI changes) pass.
- [ ] Relevant docs in `docs/` updated; no leftover temporary files.
