# Changelog

All notable changes to Aether are recorded here by version and development phase. The workspace version is `0.1.0`.

## [0.1.0] — Initial workspace

### Phase 1: Core engine and math

- Created `crates/aether-core` as a zero-dependency, pure safe Rust simulation engine.
- Added math primitives: `Vec2`, `Vec3`, seeded `Rng`, `rk4_step`, `velocity_verlet_step`, symplectic leapfrog integrator, radix-2 1D/2D FFT (`fft1d`, `fft2d`), value noise, and fBm.
- Defined the `Simulation` trait, `SimMeta`, `ParamSpec`, `PresetSpec`, and pointer input contracts (`Down`, `Move`, `Up`, `Wheel`).
- Added `DrawList` flat `f32` geometry buffers (segments and circles), `AetherEngine` facade, and JSON metadata/metrics serializers.
- Added 12 scientific colormaps (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`) and RGBA field mapping.
- Implemented dual render modes: RGBA field output (`render_field`) and DrawList primitive output (`render_drawlist`).

### Phase 2: Simulation catalog

- Initial 13 simulations: `nbody`, `fluid`, `wave`, `pendulum`, `lorenz`, `reaction`, `plasma`, `fractal`, `quantum`, `ising`, `sandpile`, `cloth`, `boids`.
- Extended implemented set: `kuramoto`, `rayoptics`, `dla`, `orbital3d`, `electrostatic`, `sph`, `physarum`, `lenia`, `blackhole`, `traffic`, `epidemic`, `galton`, `hard_disks`, `erosion`, `billiards`, `chladni`, `raymarch3d`, `falling_sand`, `celauto` (32 implemented simulations total).
- Registered 5 additional placeholder simulations (`chaos_map`, `em_wave`, `soliton`, `vortex`, `wildfire`) with metadata stubs for 37 registered simulation IDs (all later implemented in Waves 10–11).
- Wave 10 extended physics set: implemented `soliton` (KdV Solitons), `em_wave` (1D Maxwell EM Waves), and added `hydrogen` (Hydrogen Atom Orbitals), `brownian` (Brownian Motion & Langevin), `crystal_growth` (Dendritic Crystal Growth), and `seismic` (2D Seismic Elastic Waves), bringing the catalog to 41 registered simulations.
- Wave 11: implemented the remaining registered placeholders `chaos_map` (Chaos Maps & Bifurcation), `vortex` (Point Vortex Dynamics), and `wildfire` (Wildfire Spread CA); added `rigid_body` (Rigid Body Dynamics), `percolation` (Percolation & Clusters), `gpe` (Bose-Einstein Condensate), and `elastic_beam` (Elastic Beam Buckling), bringing the catalog to 45 registered simulations (all implemented).
- Wave 12: added `magnetic_pendulum` (Magnetic Pendulum Chaos), `spin_wave` (Spin Waves & Magnons), `mhd` (Magnetohydrodynamics), and `fourier_optics` (Fourier Optics & Diffraction), bringing the catalog to 49 registered simulations (all implemented).
- Wave 13: completed and validated the remaining Wave 12 targets — `magnetic_pendulum` (Magnetic Pendulum Chaos), `spin_wave` (Spin Waves & Magnons), `mhd` (Magnetohydrodynamics), and `fourier_optics` (Fourier Optics & Diffraction) — with unit and physics-validation tests confirming magnet capture/sensitivity, Larmor precession/norm conservation, divergence-free MHD evolution, and diffraction fringe scaling (49 registered simulations, all implemented).
- Wave 14: added `molecular_dynamics` (Lennard-Jones Molecular Dynamics), `plasma_pic` (1D Electrostatic Plasma PIC), `quasicrystal` (Quasicrystal & Diffraction), and `airfoil` (Joukowski Airfoil Flow), bringing the catalog to 53 registered simulations (all implemented).
- Wave 15: added `shock_tube` (1D Euler Shock Tube), `heat_flow` (2D Heat Conduction), `stochastic_resonance` (Stochastic Resonance), and `grav_wave` (Gravitational Waves Chirp), bringing the catalog to 57 registered simulations (all implemented).
- Wave 16: added `cahn_hilliard` (Cahn-Hilliard Phase Separation), `sine_gordon` (Sine-Gordon Solitons), `bloch` (Bloch Oscillations), and `ocean_wave` (Nonlinear Ocean Waves), bringing the catalog to 61 registered simulations (all implemented).
- Wave 17: implemented `bloch` (Bloch Oscillations) and added `porous_flow` (Darcy Flow in Porous Media), `heat_engine` (Thermodynamic Heat Engine), and `relativity` (Special Relativity Doppler), bringing the catalog to 65 registered simulations (all implemented).
- Wave 18: added `spiral_galaxy` (Spiral Galaxy Density Waves), `phyllotaxis` (Phyllotaxis Golden Angle), `phonon_lattice` (2D Phonon Lattice), and `precession` (Relativistic Orbit Precession), bringing the catalog to 69 registered simulations (all implemented).
- Wave 19: added `slime_mold` (Slime Mold — *Physarum polycephalum*) in category Biology with four behavior modes (`foraging`, `maze`, `streaming`, `memory`), five presets (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`), and multi-agent foraging / Tero–Nakagaki adaptive flow network / shuttle streaming / habituation memory dynamics, bringing the catalog to 69 registered simulations (all implemented).
- Wave 19: added Vietnamese localization (`web/i18n*.js`), the phenomenon explanations panel (`Hiện tượng & Giải thích`), and bilingual slime mold documentation (`docs/slime-mold.md` + `docs/slime-mold-vi.md`).
- Wave 21: added `double_pendulum` (Double Pendulum Chaos, Mechanics), `bz_reaction` (Belousov–Zhabotinsky Reaction, Chemistry), and `kelvin_helmholtz` (Kelvin–Helmholtz Instability, Fluid), bringing the catalog to 72 registered simulations (all implemented); added the Vietnamese `README.vi.md`, updated simulation counts and tables in `README.md`, and documented the new simulations and guided experiments in `docs/simulations.md`, `docs/simulations-extended.md`, and `docs/experiments.md`.
- Wave 22: added `turing` (Turing Patterns — Morphogenesis, Biology), `hopfield` (Hopfield Network Memory, Complex Systems), `rayleigh_benard` (Rayleigh–Bénard Convection, Fluid), and `ising_3d` (3D Ising Model, Statistical), bringing the catalog to 76 registered simulations (all implemented); updated simulation counts and tables in `README.md`, and documented the new simulations and guided experiments in `docs/simulations.md`, `docs/simulations-extended.md`, and `docs/experiments.md`.
- Wave 23: added `lotka_volterra` (Lotka–Volterra Predator–Prey, Complex Systems), `chua_circuit` (Chua's Circuit, Chaos), `coupled_pendulums` (Coupled Pendulum Chain, Mechanics), and `izhikevich_network` (Izhikevich Spiking Network, Neuroscience), bringing the catalog to 80 registered simulations (all implemented); updated simulation counts and tables in `README.md`, and documented the new simulations and guided experiments in `docs/simulations.md`, `docs/simulations-extended.md`, and `docs/experiments.md`.
- Wave 24: added `three_body` (Three-Body Problem, Gravity), `fitzhugh_nagumo` (FitzHugh–Nagumo Excitable Medium, Neuroscience), and `mandelbulb` (Mandelbulb Fractal, Fractals), bringing the catalog to 83 registered simulations (all implemented); updated simulation counts and tables in `README.md`, and documented the new simulations and guided experiments in `docs/simulations.md`, `docs/simulations-extended.md`, and `docs/experiments.md`.
- Wave 29: added `rossler_attractor` (Rössler Attractor, Chaos) and `rayleigh_taylor` (Rayleigh–Taylor Instability, Fluid), bringing the catalog to 85 registered simulations (all implemented); updated simulation counts and tables in `README.md` and `README.vi.md`, and documented the new simulations and guided experiments in `docs/simulations.md`, `docs/simulations-extended.md`, and `docs/experiments.md`.
- Wave 30: added `maxwell_2d` (2D Maxwell FDTD, Electromagnetism) and `orbital_resonance` (Orbital Resonances (Restricted 3-Body), Gravity), bringing the catalog to 87 registered simulations (all implemented); updated simulation counts and tables in `README.md` and `README.vi.md`, and documented the new simulations and guided experiments in `docs/simulations.md`, `docs/simulations-extended.md`, and `docs/experiments.md`.
- Wave 35: completed full implementations of `rayleigh_taylor` (Rayleigh–Taylor Instability, Fluid) and `izhikevich_network` (Izhikevich Spiking Network, Neuroscience), and added `fpu_chain` (FPU Nonlinear Chain, Mechanics) and `quantum_walk` (Discrete Quantum Walk, Quantum), bringing the catalog to 89 registered simulations (all implemented); updated simulation counts and catalog tables in `README.md`, `README.vi.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/physics-catalog.md`, `docs/danh-muc-vat-ly-vi.md`, `docs/experiments.md`, and `docs/experiments-vi.md`.
- Added physics-specific methods and optimizations: Barnes-Hut quadtree and leapfrog for `nbody`, D2Q9 LBM for `fluid`, split-step Fourier `quantum` on a fixed 128x128 grid, spatial hash grid for `sph`, fixed/capped internal grids for `physarum`, `lenia`, `reaction`, `electrostatic`, `celauto`, `blackhole`, and `raymarch3d`, and CFL substepping for `wave`.

### Phase 3: WebAssembly and native CLI

- Added `crates/aether-wasm` (`cdylib`) built for `wasm32-unknown-unknown` with a hand-written C ABI and no `wasm-bindgen`.
- Exposed zero-copy WASM linear memory views for RGBA pixels, DrawList segments/circles, background color, metadata JSON, metrics JSON, and a 4096-byte aligned scratch buffer for strings.
- Added `crates/aether-cli` with `list`, `meta`, `run`, `bench`, `report`, `validate`, `fuzz`, and `render` (binary P6 PPM export for field simulations).
- Added `crates/aether-server`, a zero-dependency HTTP/1.1 server for `web/` and `/credit.json`.
- Added CLI tooling: `convergence` (RK4/Verlet order, FFT scaling, figure-8 energy drift), `bench-suite` (min/median/mean timings and buffer sizes), `gallery` (PPM/JSON gallery export with `index.html`), and `check-all` (buffer and finite-metric checks at 480x360).
- Added PowerShell tools: `tools/build-wasm.ps1`, `tools/check-all.ps1`, and `tools/credit_watch.ps1`.

### Phase 4: Browser studio and interface

- Built the vanilla ES module studio in `web/` (`index.html`, `app.js`, `styles.css`) with Canvas2D field and DrawList rendering.
- Adopted the dark "Oxidized Copper & Cyanotype" instrument theme with self-hosted Newsreader and IBM Plex fonts.
- Added the Archive Paper light theme (`data-theme="paper"`), a topbar theme toggle persisted in `localStorage` (`aether-theme`), and paper-aware telemetry plotting.
- Added controls, presets, live metrics, telemetry plot, URL hash state, keyboard shortcuts, fullscreen, random seed/parameter actions, and PNG/CSV export.
- Added the Lab Notebook panel for saving, restoring, deleting, and exporting simulation snapshots in `localStorage` (`aether-notebook-v1`).
- Added PWA offline caching via `web/sw.js` (cache `aether-v3`) covering the app shell, WASM binary, fonts, and icons while bypassing `/credit.json`.
- Applied accessibility and anti-slop design rules: semantic roles/labels, focus states, reduced-motion handling, hairline borders, and restrained layout.

### Phase 5: Tests and documentation

- Added Rust unit and integration tests covering physics invariants, conservation checks, determinism, presets, and rendering across the implemented simulations.
- Added `tests/wasm_abi.mjs` (Node 22+ ESM) to verify WASM exports, scratch-buffer limits, metadata, parameter/preset calls, field and DrawList buffers, metrics JSON, and memory-growth view recreation.
- Added `tests/ui_e2e.mjs` (Node 22+ ESM) as a browser UI smoke test against `aether-server` at `http://127.0.0.1:4173/`.
- Documented the engine in `docs/architecture.md`, `docs/physics.md`, `docs/user-guide.md`, `docs/benchmarks.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/design.md`, and `docs/experiments.md`.
- Added `docs/performance.md` for runtime architecture, resolution caps, spatial acceleration, profiling commands, and known limits.
- Updated `README.md` with the full 80-simulation catalog grouped by category, current CLI commands, browser features, and test instructions.
- Documented the Wave 11–18 simulations in `docs/simulations-extended.md`.

## Waves 35–41 — 89-simulation catalog, studio upgrades, tests, and documentation

### Simulations (89 registered, all implemented)

- Completed full implementations of `rayleigh_taylor` (Rayleigh–Taylor Instability, Fluid — 96x64 variable-density Boussinesq vorticity–density solver) and `izhikevich_network` (Izhikevich Spiking Network, Neuroscience — 100-neuron excitatory/inhibitory network).
- Completed full implementations of `maxwell_2d` (2D Maxwell FDTD, Electromagnetism — 128x96 TMz Yee-grid solver) and `orbital_resonance` (Orbital Resonances / Restricted 3-Body, Gravity — asteroid belt, Kirkwood gaps, Trojans at L4/L5).
- Added `fpu_chain` (FPU Nonlinear Chain, Mechanics — 128 masses with quadratic `α` and quartic `β` springs) and `quantum_walk` (Discrete Quantum Walk, Quantum — 256 sites with tunable coin `C(θ)` and shift `S`), bringing the catalog to **89 registered simulations** (all implemented).

### Browser studio (web/)

- Added the **metrics history chart** (`#metric-history-panel`, `#metric-history-canvas`) tracking up to 300 samples of the primary metric with step-by-step CSV export (`#metric-history-csv-btn`) and telemetry recording/clipboard metrics CSV.
- Added **URL deep-link sharing** (`#share-link-btn`, `copyURL`/`shareLink`) and `?sim=…&preset=…&lang=…#…` query/hash state restoration, plus state JSON export/import and Lab Notebook import/export.
- Added the **command palette** (`Ctrl+K` or `Lệnh` button) with keyboard navigation, focus trapping, simulation search, and quick actions (export PNG, toggle language/theme, share link, reset, metrics toggle).
- Added toolbar **PNG export** (`#toolbar-export-png-btn`, `P` shortcut) with status toast/readout, plus **accessibility polish** (ARIA labels/roles, skip link, `aria-expanded`/`aria-selected`/`aria-activedescendant`, dialog focus management, mobile rail toggles, favorites/recents, search filter, and `?` help overlay).

### Tests and validation

- Added Rust test suites: `sim_invariants` (physics invariants and conservation checks across simulations), `state_roundtrip` (state serialization/deserialization round-trip), and `i18n_logic` (localization lookup and fallback behavior), alongside expanded physics validation tests for the new and completed simulations.

### Documentation

- Added bilingual learning and reference materials across `docs/`: deep dives (`docs/chuyen-sau/`), family comparison tables (`docs/so-sanh/`), per-simulation guides (`docs/sims-en/`, `docs/sims-vi/`), tutorials (`docs/tutorials-en/`, `docs/tutorials-vi/`), and exercises (`docs/exercises-en/`, `docs/bai-tap-vi/`).
- Added teaching and assessment materials: teaching guides (`docs/teaching-guide.md`, `docs/giao-an-giang-day-vi.md`), lab workbook (`docs/lab-workbook.md`, `docs/so-tay-thi-nghiem-vi.md`), sample exams (`docs/sample-exams.md`, `docs/de-thi-mau-vi.md`), and the 8-week curriculum (`docs/curriculum.md`, `docs/lo-trinh-hoc-tap-vi.md`).
- Added preset and physics catalogs (`docs/physics-catalog.md`, `docs/danh-muc-vat-ly-vi.md`), annotated references (`docs/references.md`, `docs/tai-lieu-tham-khao.md`), WASM internals and ABI guides (`docs/wasm-internals.md`, `docs/wasm-internals-vi.md`, `docs/wasm-abi.md`), troubleshooting (`docs/khac-phuc-su-co-vi.md`), cheatsheets, FAQ, glossary, numerical methods survey, code tour, CLI/server guide, benchmark report, data formats, testing, and contribution guides.
