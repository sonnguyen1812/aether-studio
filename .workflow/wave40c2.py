phase("Wave 40c (2/3) — Validation catalog, Physarum model review, install/PWA guide, preset catalog (3 parts + index), advanced exercises, case studies, dev log, project summary, i18n logic test")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "tests_i18n_logic",
    "file": "tests/i18n_logic.mjs",
    "role": "Test: i18n logic in Node",
    "prompt": """Create a new Node ESM test `tests/i18n_logic.mjs` (zero external deps, uses `node:assert/strict`) that exercises `web/i18n.js` and `web/i18n_ui.js` logic directly. Read those files first; note `i18n.js` may reference `window`/`localStorage`/`document` at import time — if so, provide minimal global stubs (globalThis.localStorage = {getItem:()=>null,setItem:()=>{}}, globalThis.window = {location:{search:""}}, globalThis.document = {documentElement:{lang:""}}) BEFORE dynamic `await import('../web/i18n.js')`. Test: default language is 'vi'; t() returns Vietnamese and English strings for several known UI keys; translateMetric translates metric names for both languages; getSimText/getSimSearchHaystack returns entries for all sims exported from i18n (at least slime_mold, lorenz, fpu_chain, quantum_walk); toggleLang switches vi<->en and updates documentElement.lang; SIM_TRANSLATIONS entries have required keys (name_vi, explain_vi, explain_en) for a sample and count >= 89. Use only files that exist. After writing, you MAY run `node tests/i18n_logic.mjs` once and fix issues until it exits 0; then finish with the final file content. No cargo/git commands.""",
  },
  {
    "id": "docs_validation_catalog",
    "file": "docs/kiem-chung-vat-ly-vi.md, docs/validation-catalog.md",
    "role": "Docs: validation catalog VI/EN",
    "prompt": """Create two files:
- `docs/kiem-chung-vat-ly-vi.md` (~130-170 lines Vietnamese with full diacritics)
- `docs/validation-catalog.md` (~95-135 lines English)
Read `crates/aether-core/tests/physics_validation.rs`, `crates/aether-core/tests/property_fuzz.rs`, `crates/aether-core/tests/state_roundtrip.rs`, `crates/aether-core/tests/convergence.rs`, `crates/aether-core/tests/legacy_validation.rs`, and `docs/testing.md`. Write a catalog explaining what the test suite verifies: list the main physical validation tests grouped by domain (mechanics/chaos, waves/optics, quantum, fluids/thermo, EM/plasma, statistical/materials, biology/Physarum, astronomy), what invariant/behavior each checks (energy/norm conservation, expected growth/decay, convergence, boundedness, determinism), plus property fuzz, state roundtrip and sim invariants. Accurate to actual test function names; do not invent tests. Finish after writing both.""",
  },
  {
    "id": "docs_slime_review",
    "file": "docs/danh-gia-mo-hinh-nam-nhay-vi.md, docs/slime-mold-model-review.md",
    "role": "Docs: Physarum model review VI/EN",
    "prompt": """Create two files:
- `docs/danh-gia-mo-hinh-nam-nhay-vi.md` (~130-170 lines Vietnamese with full diacritics)
- `docs/slime-mold-model-review.md` (~95-135 lines English)
Read `crates/aether-core/src/sims/slime_mold.rs`, `docs/slime-mold-vi.md`, `docs/slime-mold-math-notes.md`, `docs/slime-mold-faq-vi.md`. Write a critical scientific review of Aether's Physarum polycephalum model: the four modes (foraging Jones 2010 PTS, maze Tero-Nakagaki adaptive conductance with Poiseuille/Kirchhoff/dD/dt, streaming peristaltic oscillators + Kirchhoff SOR + Kuramoto + shear-stress adaptation, memory habituation/anticipation), how faithful each is to published experiments (Nakagaki 2000 maze, Tero 2010 Tokyo rail, Saigusa 2008, Reid 2012, Boisseau 2016, Boussard 2019), parameter scaling choices, known limitations/simplifications vs real syncytium biology, and how the metrics map to experimental observables. Be honest about model idealizations; accurate to code. Finish after writing both.""",
  },
  {
    "id": "docs_install_pwa",
    "file": "docs/huong-dan-cai-dat-vi.md, docs/installation.md",
    "role": "Docs: install/PWA guide VI/EN",
    "prompt": """Create two files:
- `docs/huong-dan-cai-dat-vi.md` (~100-140 lines Vietnamese with full diacritics)
- `docs/installation.md` (~75-105 lines English)
Read `README.md`, `tools/build-wasm.ps1`, `tools/check-all.ps1`, `web/manifest.webmanifest`, `web/sw.js`, `crates/aether-server/src/main.rs`, `docs/cli-server-guide.md`. Write practical install/run/offline instructions: prerequisites (Rust toolchain + wasm32 target, Node for tests, PowerShell on Windows), build WASM (`tools/build-wasm.ps1`), run static server (`aether-server 4173 web`) or any static server, open browser, install as PWA (manifest/service worker), offline behavior & cache version bump, run CLI (`aether-cli`), and verify with `tools/check-all.ps1`. Accurate to actual scripts/files; no fabricated commands. Finish after writing both.""",
  },
  {
    "id": "preset_catalog_1",
    "file": "docs/danh-muc-preset/co-hoc-song-luong-tu-vi.md",
    "role": "Docs: preset catalog 1",
    "prompt": """Create ONLY `docs/danh-muc-preset/co-hoc-song-luong-tu-vi.md` (~140-190 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/mod.rs` to see sim ids, then read META/PRESETS/CONTROLS/metrics of these sims: pendulum, double_pendulum, coupled_pendulums, magnetic_pendulum, cloth, elastic_beam, rigid_body, billiards, galton, three_body, fpu_chain, lorenz, rossler_attractor, chua_circuit, chaos_map, wave, soliton, em_wave, maxwell_2d, ocean_wave, chladni, fourier_optics, rayoptics, sine_gordon, seismic, quantum, quantum_walk, hydrogen, bloch, gpe, spin_wave, quasicrystal. For each sim, list all preset IDs + names and a 1-line note on what each preset demonstrates, plus key metrics. Use compact tables grouped by category. Accurate to code; do not invent presets. Write ONE file then finish.""",
  },
  {
    "id": "preset_catalog_2",
    "file": "docs/danh-muc-preset/chat-long-dien-tu-thong-ke-vi.md",
    "role": "Docs: preset catalog 2",
    "prompt": """Create ONLY `docs/danh-muc-preset/chat-long-dien-tu-thong-ke-vi.md` (~140-190 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/mod.rs`, then read META/PRESETS/CONTROLS/metrics of these sims: fluid, sph, rayleigh_benard, kelvin_helmholtz, rayleigh_taylor, airfoil, porous_flow, shock_tube, heat_flow, heat_engine, electrostatic, plasma, plasma_pic, mhd, ising, ising_3d, sandpile, percolation, hard_disks, brownian, molecular_dynamics, cahn_hilliard, crystal_growth, hopfield, stochastic_resonance, phonon_lattice. For each sim, list all preset IDs + names and a 1-line note on what each preset demonstrates, plus key metrics. Use compact tables grouped by category. Accurate to code; do not invent presets. Write ONE file then finish.""",
  },
  {
    "id": "preset_catalog_3",
    "file": "docs/danh-muc-preset/sinh-hoc-thien-van-toan-vi.md",
    "role": "Docs: preset catalog 3",
    "prompt": """Create ONLY `docs/danh-muc-preset/sinh-hoc-thien-van-toan-vi.md` (~140-190 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/mod.rs`, then read META/PRESETS/CONTROLS/metrics of these sims: slime_mold, physarum, boids, reaction, bz_reaction, turing, epidemic, wildfire, celauto, lenia, lotka_volterra, izhikevich_network, fitzhugh_nagumo, traffic, kuramoto, nbody, orbital3d, orbital_resonance, spiral_galaxy, blackhole, precession, grav_wave, relativity, fractal, mandelbulb, phyllotaxis, vortex, dla, falling_sand, erosion, raymarch3d. For each sim, list all preset IDs + names and a 1-line note on what each preset demonstrates, plus key metrics. Use compact tables grouped by category. Accurate to code; do not invent presets. Write ONE file then finish.""",
  },
  {
    "id": "preset_catalog_index",
    "file": "docs/danh-muc-preset/README.md",
    "role": "Docs: preset catalog index",
    "prompt": """Create ONLY `docs/danh-muc-preset/README.md` (~40-70 lines Vietnamese with full diacritics). Inspect `docs/danh-muc-preset/` on disk (expected files: co-hoc-song-luong-tu-vi.md, chat-long-dien-tu-thong-ke-vi.md, sinh-hoc-thien-van-toan-vi.md — include those that exist or are expected in the series). Explain what the preset catalog is, how to use preset IDs (UI preset buttons, URL `?sim=<id>&preset=<id>`, CLI), and link to docs/huong-dan-vi.md, docs/simulations.md, docs/cheatsheet-vi.md. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "docs_advanced_exercises",
    "file": "docs/bai-tap-nang-cao-vi.md",
    "role": "Docs: advanced exercises VI",
    "prompt": """Create ONLY `docs/bai-tap-nang-cao-vi.md` (~120-160 lines Vietnamese with full diacritics). Read `docs/simulations.md` and skim sims (double_pendulum, lorenz, slime_mold, fpu_chain, quantum_walk, rayleigh_benard, maxwell_2d, orbital_resonance, gpe, ising, sph). Write 12-15 advanced/olympiad-style problems with full solutions/hints: order-of-magnitude estimates, dimensionless numbers, analytical derivations checked against Aether simulations, numerical stability/CFL reasoning, and model-design questions. Ground presets/metrics in actual code; accurate. Write ONE file then finish.""",
  },
  {
    "id": "docs_case_studies",
    "file": "docs/case-studies-vi.md",
    "role": "Docs: case studies VI",
    "prompt": """Create ONLY `docs/case-studies-vi.md` (~130-170 lines Vietnamese with full diacritics). Read `docs/slime-mold-vi.md`, `docs/chuyen-sau/hon-loan-va-hap-dan-vi.md`, `docs/chuyen-sau/chat-long-va-bat-on-dinh-vi.md`, `docs/chuyen-sau/luong-tu-va-song-vi.md`, `docs/simulations.md`. Write 6 detailed case studies of using Aether in teaching/research: (1) Physarum maze & shortest-path computation, (2) chaos & Lyapunov divergence in double pendulum/Lorenz, (3) Ising phase transition Monte Carlo, (4) Rayleigh-Bénard onset & convection rolls, (5) quantum walk ballistic vs diffusive spreading, (6) Maxwell double-slit FDTD. Each: question, simulation/preset/controls, procedure, expected data/metrics, interpretation, extensions. Accurate; no fabricated presets. Write ONE file then finish.""",
  },
  {
    "id": "docs_dev_log",
    "file": "docs/nhat-ky-phat-trien-vi.md",
    "role": "Docs: development log VI",
    "prompt": """Create ONLY `docs/nhat-ky-phat-trien-vi.md` (~120-160 lines Vietnamese with full diacritics). Read `CHANGELOG.md`, `README.vi.md`, `docs/lich-su-phien-ban-vi.md`, `docs/roadmap.md`, `docs/simulations.md`. Write a narrative development log of Aether in Vietnamese: from the initial zero-dependency Rust core + WASM + Canvas2D studio, growth to 89 simulations across domains, bilingual VI/EN localization and phenomenon explanations, accurate 4-mode Physarum polycephalum model, UI features (metrics history chart, CSV, share links, command palette, PNG export), validation/test rigor, and documentation ecosystem. Do not invent dates/commits; summarize waves/features accurately from files. Write ONE file then finish.""",
  },
  {
    "id": "docs_project_summary",
    "file": "docs/tong-ket-du-an-vi.md",
    "role": "Docs: project summary VI",
    "prompt": """Create ONLY `docs/tong-ket-du-an-vi.md` (~100-140 lines Vietnamese with full diacritics). Count actual files and inspect `crates/aether-core/src/sims/mod.rs`, `crates/aether-core/tests/physics_validation.rs` (count #[test]), `docs/` folders. Write a final project summary: 89 simulations, key technical features (Rust core, WASM, bilingual UI, phenomenon explanations, Physarum polycephalum 4-mode accuracy, CLI/server, PWA), verification/testing status (summarize test categories without inventing exact pass counts unless counted from files), documentation map, and quick-start. Accurate to repo state. Write ONE file then finish.""",
  },
]

TASKS = TASKS[9:11]

async def run_task(t):
    prompt = COMMON.format(file=t["file"]) + "\n" + t["prompt"] + "\n\nWhen finished, call `finish` with an object: `{\"files\": [\"...\"], \"summary\": \"...\", \"notes\": \"...\"}`."
    return await agent(
        prompt,
        schema={
            "type": "object",
            "properties": {
                "files": {"type": "array", "items": {"type": "string"}},
                "summary": {"type": "string"},
                "notes": {"type": "string"},
            },
            "required": ["files", "summary", "notes"],
        },
        role=t["role"],
        type_name="poteto-agent",
        workspace="inherit",
        model="inherit",
    )

results = await parallel(TASKS, run_task)
for t, res in zip(TASKS, results):
    log(f"{t['id']}: {res['summary'][:160]}")
print(f"Completed {len(results)} Wave 40 tasks.")
