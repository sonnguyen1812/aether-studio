# Aether Roadmap (Proposals)

Status: exploratory proposals only. Nothing in this document is scheduled, committed, or
promised; each item is a candidate direction that should be scoped and benchmarked before
implementation. Aether currently ships a zero-dependency Rust engine (`aether-core`), a
`wasm32-unknown-unknown` wrapper (`aether-wasm`), a native CLI (`aether-cli`), a std-only
HTTP server (`aether-server`), and a vanilla ES-module browser studio (`web/`) with 80
registered simulations (see `README.md`).

## 1. Physics Simulation Expansion

- **3D fluid (proposal).** Add a coarse 3D grid fluid (e.g. stable-fluids or 3D LBM at
  32³–64³) rendered via slice planes or volumetric projection. Constraint: keep field RGBA
  output compatible with the existing `render_field` contract, or introduce an explicit
  multi-slice render mode.
- **2D MHD deepening (proposal).** An incompressible resistive 2D MHD sim already exists
  (`mhd`, 64×64 periodic). Candidate follow-ups: Hall/compressible MHD variants, higher
  resolution, divergence-cleaning diagnostics, and extra presets rather than a duplicate
  module.
- **Relativistic hydro (proposal).** A 1D or 2D special-relativistic Euler solver (HLLC
  flux, Lorentz factor, relativistic shock-tube presets) fits the existing finite-volume
  style used by `shock_tube`. Grid-GPU/3D extensions would be out of scope for a first cut.
- **Other candidates (proposal).** Compressible Navier–Stokes, multiphase/lattice
  Boltzmann with phase separation, and N-body with radiation pressure — only if they reuse
  existing `math` and `engine` primitives without adding external crates.

## 2. WebGPU Compute (Proposal)

- Keep the current WASM CPU path as the baseline and add an optional WebGPU backend for
  heavy field sims (LBM, reaction–diffusion, MHD, Schrödinger/GPE) behind capability
  detection with automatic fallback to the existing `aether-wasm` path.
- Requires WGSL compute shaders, shared-buffer readback, and a clear performance gate
  against `aether-cli bench-suite`. No promise that every simulation will be ported; start
  with one representative field sim and measure before expanding.

## 3. Internationalization Depth (Proposal)

- Add more UI/simulation languages beyond the current `vi`/`en` pair, likely starting with
  one language to validate the `i18n*.js` chunking and `SIM_TRANSLATIONS_1..6` layout.
- Expand metric and control explanations: localized tooltips/help text for every `ParamSpec`
  and metric key, not just simulation descriptions and presets.
- Expose a translation coverage check in tests so missing keys surface early.

## 4. Slime Mold Enhancements (Proposal)

The limitations listed in `docs/slime-mold-math-notes.md` map directly to candidates:

- **Nutrient depletion / metabolism.** Let `food` be consumed by agents/trail and add a
  maintenance cost, closing the energy loop for foraging.
- **Adaptive time step.** Replace fixed `scale` clamping with semi-implicit or sub-stepped
  updates for `D_e` and `φ_i`, plus an SOR residual check for the maze/streaming solvers.
- **3D vein network (proposal).** A coarse 3D graph or voxel network for `maze`/`streaming`
  with slice or projected rendering — exploratory, since it stresses the 2D field path.
- **Interactive maze editor.** Allow users to draw walls, move source/sink, and reset
  conductance in `maze` mode; pair with deterministic seeding for reproducible runs.
- **Model refinements.** Sensory-driven habituation, controllable strip off-cycles, and
  Sakaguchi phase lag to decouple peristaltic wave speed from synchronization.

## 5. Accessibility & Performance (Proposal)

- Accessibility: audit keyboard navigation, focus order, ARIA live regions for telemetry,
  reduced-motion handling, contrast checks for both themes, and screen-reader labels for
  canvas controls.
- Performance: per-simulation internal resolution caps (already documented in
  `docs/performance.md`), worker-offloaded stepping where safe, typed-array reuse, and
  regression tracking via `bench-suite` baselines. Keep WASM binary size and memory growth
  bounded and measured.

## 6. Media Export (Proposal)

- **Video/GIF export.** Add browser-side frame capture (canvas/WebM via MediaRecorder where
  supported) and/or a CLI frame-sequence export that pipes into a local encoder. Avoid
  bundling a heavy encoder into `web/`; document external conversion steps instead.
- Keep existing PNG and CSV export unchanged and deterministic.

## 7. Server-Side Batch Simulation API (Proposal)

- Extend `aether-server` (or add a companion binary) with a JSON API to queue headless
  simulation runs, parameter sweeps, and preset reports using `aether-core` directly.
- Must remain dependency-free or explicitly opt into a crate if justified; needs job
  limits, timeouts, and clear localhost-only defaults to avoid turning the studio server
  into an open compute endpoint.

## 8. Test Coverage & Documentation Hygiene (Proposal)

- Expand Rust invariant tests (energy/mass conservation tolerances, determinism across
  seeds, preset smoke tests) and add targeted regression tests for recently added sims.
- Broaden `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` coverage (export paths, i18n toggle,
  notebook persistence, reduced viewport).
- Reconcile minor doc drift (e.g. README lists 80 registered simulations while
  `docs/architecture.md` mentions 76 simulation modules) and keep roadmap items marked as
  proposals until implemented.
