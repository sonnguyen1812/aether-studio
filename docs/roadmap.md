# Aether Roadmap

Status: **shipped snapshot + forward proposals**. Aether currently ships a zero-dependency
Rust engine (`aether-core`), a `wasm32-unknown-unknown` wrapper (`aether-wasm`), a native
CLI (`aether-cli`), a std-only HTTP server (`aether-server`), and a vanilla ES-module
browser studio (`web/`) with **89 registered simulations** (all implemented, across 22
categories). The studio is bilingual Vietnamese/English, includes per-simulation
phenomenon explanations, a 4-mode *Physarum polycephalum* simulation, a metrics history
chart with CSV export, URL deep-link sharing, a command palette, and comprehensive
bilingual documentation, tutorials, and exercises.

Items in section 2 are candidate directions only; nothing there is scheduled, committed,
or promised. Each candidate should be scoped and benchmarked before implementation.

## 1. Completed milestones

- [x] **89 registered simulations** — catalog grew from 13 → 80 → 87 → 89, including
  `maxwell_2d` (2D TMz Maxwell FDTD), `orbital_resonance` (restricted 3-body),
  `rayleigh_taylor` and `izhikevich_network` (full Wave 35 implementations), `fpu_chain`
  (FPU nonlinear chain), and `quantum_walk` (discrete-time quantum walk).
- [x] **Bilingual VI/EN UI** — complete Vietnamese/English interface (`web/i18n*.js`),
  language toggle (topbar button, `L` shortcut, `?lang=vi|en`, `localStorage` key
  `aether-lang`), plus the **Hiện tượng & Giải thích / Phenomenon explanations** panel for
  every simulation.
- [x] **Physarum polycephalum 4-mode simulation** — `slime_mold` (160×120 toroidal
  plasmodium) with `foraging`, `maze` (Tero–Nakagaki adaptive flow), `streaming`, and
  `memory` (habituation/anticipation) modes, 5 presets, and dedicated bilingual docs.
- [x] **Studio analytics & sharing** — live metrics, telemetry plot, **metrics history
  chart** (`metric-history-canvas`) with CSV export, telemetry/recording CSV export,
  **URL deep-link sharing** (`buildShareUrl` + hash state), and a **command palette** for
  quick navigation/actions.
- [x] **Comprehensive documentation, tutorials, and exercises** — bilingual
  `docs/tutorials-vi` and `docs/tutorials-en` (9 subject tracks + index), `docs/bai-tap-vi`
  and `docs/exercises-en` (12 sets), `docs/sims-vi` and `docs/sims-en` (per-simulation
  references), `docs/chuyen-sau` (deep dives), `docs/so-sanh` (comparisons), plus
  `curriculum.md`, `giao-an-giang-day-vi.md`, `teaching-guide.md`, `faq.md` /
  `faq-vi.md`, `glossary.md`, `cheatsheet.md` / `cheatsheet-vi.md`, `code-tour.md` /
  `code-tour-vi.md`, `wasm-internals.md` / `wasm-internals-vi.md`, `cli.md`,
  `data-formats.md`, `testing.md`, `numerical-methods.md`, `physics-catalog.md` /
  `danh-muc-vat-ly-vi.md`, and `references.md` / `tai-lieu-tham-khao.md`.
- [x] **Doc drift reconciliation** — README, Vietnamese README, CHANGELOG, physics catalog,
  and architecture docs all agree on 89 implemented simulations.
- [x] **Server basics** — `aether-server` serves static `web/`, `/credit.json`,
  `GET /api/sims`, and `GET /health`.
- [x] **2D MHD & existing 2D field coverage** — `mhd` (64×64 incompressible resistive
  MHD), `maxwell_2d` (128×96 FDTD), `rayleigh_benard`, and `rayleigh_taylor` cover the
  original 2D MHD/fluid proposals.
- [x] **PNG and CSV export** — deterministic PNG frame export, telemetry/recording CSV, and
  metrics history CSV in the browser studio.

## 2. Next Steps (Proposals)

### 2.1 More physics simulations

- **3D fluid (proposal).** Add a coarse 3D grid fluid (e.g. stable-fluids or 3D LBM at
  32³–64³) rendered via slice planes or volumetric projection. Constraint: keep field RGBA
  output compatible with the existing `render_field` contract, or introduce an explicit
  multi-slice render mode.
- **Relativistic hydro (proposal).** A 1D or 2D special-relativistic Euler solver (HLLC
  flux, Lorentz factor, relativistic shock-tube presets) fits the existing finite-volume
  style used by `shock_tube`. Grid-GPU/3D extensions would be out of scope for a first cut.
- **MHD / plasma deepening (proposal).** Compressible or Hall MHD variants, higher
  resolution, divergence-cleaning diagnostics, and extra presets on top of `mhd` and
  `maxwell_2d` rather than duplicate modules.
- **Other candidates (proposal).** Compressible Navier–Stokes, multiphase/lattice
  Boltzmann with phase separation, N-body with radiation pressure, and further
  biology/quantum/neuroscience simulations — only if they reuse existing `math` and
  `engine` primitives without adding external crates.

### 2.2 Mobile touch polish

- Responsive canvas sizing and device-pixel-ratio handling for phones/tablets in portrait
  and landscape, with a collapsible control sheet that keeps the canvas visible.
- Touch gestures mapped to existing pointer contracts: single-finger drag to paint/inject,
  pinch-to-zoom for `nbody`, `fractal`, `raymarch3d`, `blackhole`, two-finger pan where
  supported, and larger hit targets for sliders, presets, and the simulation list.
- Respect safe-area insets, avoid double-tap zoom on controls, ensure command palette and
  overlays are usable on narrow viewports, and verify `prefers-reduced-motion` on touch
  devices.

### 2.3 GPU / WASM SIMD experiments

- **WASM SIMD128 (proposal).** Prototype `-C target-feature=+simd128` kernels for the
  heaviest grid loops (LBM `fluid`, reaction–diffusion, `mhd`, `maxwell_2d`,
  Schrödinger/GPE) behind runtime feature detection with scalar fallback; measure against
  `aether-cli bench-suite` baselines and keep WASM binary size/memory growth bounded.
- **WebGPU compute (proposal).** Keep the WASM CPU path as the baseline and add an optional
  WebGPU backend for heavy field sims behind capability detection with automatic fallback.
  Requires WGSL compute shaders, shared-buffer readback, and a clear performance gate; start
  with one representative field sim and measure before expanding.
- **Web Workers (proposal).** Offload stepping of heavy field simulations where safe, with
  structured-clone or SharedArrayBuffer transfer and deterministic seeds.

### 2.4 Studio, localization, and accessibility follow-ups

- Expand metric and control explanations into localized tooltips/help text for every
  `ParamSpec` and metric key, not just simulation descriptions, presets, and phenomenon
  panels; add a translation coverage check in tests so missing keys surface early.
- Add more UI/simulation languages beyond the current `vi`/`en` pair, likely starting with
  one language to validate the `i18n*.js` chunking and `SIM_TRANSLATIONS_1..6` layout.
- Accessibility audit: keyboard navigation and focus order, ARIA live regions for
  telemetry, reduced-motion handling, contrast checks for both themes, and screen-reader
  labels for canvas controls.
- Performance: per-simulation internal resolution caps (documented in
  `docs/performance.md`), typed-array reuse, and DOM update throttling for metrics/telemetry.

### 2.5 Slime mold enhancements and media export

The limitations listed in `docs/slime-mold-math-notes.md` remain candidates:

- **Nutrient depletion / metabolism.** Let `food` be consumed by agents/trail and add a
  maintenance cost, closing the energy loop for foraging.
- **Adaptive time step.** Replace fixed `scale` clamping with semi-implicit or sub-stepped
  updates for `D_e` and `φ_i`, plus an SOR residual check for the maze/streaming solvers.
- **Interactive maze editor.** Allow users to draw walls, move source/sink, and reset
  conductance in `maze` mode; pair with deterministic seeding for reproducible runs.
- **3D vein network (proposal).** A coarse 3D graph or voxel network for `maze`/`streaming`
  with slice or projected rendering — exploratory, since it stresses the 2D field path.
- **Video/GIF export (proposal).** Browser-side frame capture (canvas/WebM via
  MediaRecorder where supported) and/or CLI frame-sequence export piped into a local
  encoder. Keep existing PNG and CSV export unchanged and deterministic.

### 2.6 Server API and test coverage

- **Batch simulation API (proposal).** Extend `aether-server` (or add a companion binary)
  with a JSON API to queue headless simulation runs, parameter sweeps, and preset reports
  using `aether-core` directly. Must remain dependency-free or explicitly opt into a crate
  if justified; needs job limits, timeouts, and clear localhost-only defaults.
- **Test expansion (proposal).** Add targeted Rust invariant tests (energy/mass
  conservation tolerances, determinism across seeds, preset smoke tests) for recently added
  sims, broaden `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (export paths, i18n toggle,
  command palette, deep-link URLs, metrics history CSV, reduced viewport), and keep
  roadmap items marked as proposals until implemented.

## 3. Priority Order (Proposal)

| Priority | Item | Rationale |
| --- | --- | --- |
| 1 | Mobile touch polish + accessibility audit | Broadest immediate UX gain on phones/tablets |
| 2 | WASM SIMD128 prototype + benchmarks | High upside with low architectural risk |
| 3 | More physics sims (SRHD, 3D fluid, MHD depth) | Extends scientific breadth on existing engine |
| 4 | Slime mold metabolism/adaptive dt + interactive maze editor | Builds on the existing 4-mode foundation |
| 5 | WebGPU backend, Web Workers, video export, batch API | Higher engineering cost; measure before committing |
