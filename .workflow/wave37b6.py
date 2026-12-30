phase("Wave 37b (6/12) — URL deep-link sharing UI, numerical methods guide, comparison tables, code tour, curriculum, contributing, state roundtrip test, lab workbook, troubleshooting, CLI/server guide")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "ui_url_share",
    "file": "web/app.js, web/index.html, web/i18n_ui.js, web/sw.js",
    "role": "UI: URL deep-link sharing",
    "prompt": """Add shareable URL deep-links to the Aether web UI. Edit ONLY `web/app.js`, `web/index.html`, `web/i18n_ui.js`, `web/sw.js`.
Requirements:
- Read the current `web/app.js` carefully first (it already supports `?lang=en|vi` via i18n.js and state export/import). Add support for URL query parameters: `sim=<sim_id>`, `preset=<preset_id>`, `lang=<vi|en>`. On initial load, if `?sim=` is present and valid, select that simulation; if `?preset=` is present, apply that preset after selecting the sim; if `?lang=` is present, set language. Keep existing behavior when params absent.
- Add a small "Share / Copy link" button in the header/toolbar (with data-i18n label in `web/i18n_ui.js` for both en and vi) that builds a URL with current origin+pathname + `?sim=<current>&preset=<current preset if tracked>&lang=<current lang>`, updates `history.replaceState` (so refresh preserves state) and copies to clipboard (with fallback + brief non-pulsing status text). Also update URL via `history.replaceState` when user changes sim/preset/language if the URL already has params or always (keep it lightweight, avoid reloading).
- Keep `window.__aether` API intact. Follow impeccable rules: no emoji, no gradient text, no glass blur, no violet/lavender, font-size >= 11px, padding >= 8px in bordered/colored boxes, no nested cards, no pulsing status dot. Read `tests/static_ui_check.mjs` first and avoid violations.
- In `web/sw.js`: bump CACHE version string by one and keep ASSETS accurate.
Do not run node; write carefully. Finish after edits.""",
  },
  {
    "id": "docs_numerical_methods",
    "file": "docs/phuong-phap-so-vi.md, docs/numerical-methods.md",
    "role": "Docs: numerical methods VI/EN",
    "prompt": """Create two files:
- `docs/phuong-phap-so-vi.md` (~140-180 lines Vietnamese with full diacritics)
- `docs/numerical-methods.md` (~100-140 lines English)
Read representative sims in `crates/aether-core/src/sims/` (lorenz, double_pendulum, wave, fluid, sph, maxwell_2d, rayleigh_benard, ising, ising_3d, quantum, gpe, slime_mold, fpu_chain, quantum_walk, nbody, three_body, molecular_dynamics, cahn_hilliard, kelvin_helmholtz, rayleigh_taylor, orbital_resonance) and `crates/aether-core/src/engine/mod.rs`. Write a rigorous survey of the numerical methods actually used in Aether: RK4, velocity Verlet, symplectic leapfrog, FDTD with CFL & sponge boundaries, vorticity-streamfunction SOR, stable-fluids projection, SPH kernels, Metropolis Monte Carlo, split-step/spectral methods, PTS and Tero-Nakagaki solvers, Kuramoto coupling, discrete quantum walk unitary evolution; include stability, conservation properties, timestep constraints, and strengths/limitations. Only describe methods present in code. Finish after writing both files.""",
  },
  {
    "id": "compare_mechanics_chaos",
    "file": "docs/so-sanh/co-hoc-hon-loan-vi.md",
    "role": "Compare: mechanics/chaos VI",
    "prompt": """Create ONLY `docs/so-sanh/co-hoc-hon-loan-vi.md` (~110-150 lines Vietnamese with full diacritics). Read META/CONTROLS/PRESETS and skim solver/metrics in these sims: pendulum, double_pendulum, coupled_pendulums, magnetic_pendulum, cloth, elastic_beam, rigid_body, billiards, galton, three_body, fpu_chain, lorenz, rossler_attractor, chua_circuit, chaos_map. Produce a comparison matrix table (columns: mô phỏng, danh mục, phương pháp số, tham số chính, preset tiêu biểu, chỉ số đo) plus 4-5 short notes explaining key differences and suggested learning order. Accurate to code; no invented metrics. Write ONE file then finish.""",
  },
  {
    "id": "compare_waves_quantum",
    "file": "docs/so-sanh/song-luong-tu-vi.md",
    "role": "Compare: waves/quantum VI",
    "prompt": """Create ONLY `docs/so-sanh/song-luong-tu-vi.md` (~110-150 lines Vietnamese with full diacritics). Read META/CONTROLS/PRESETS and skim solver/metrics in: wave, soliton, em_wave, maxwell_2d, ocean_wave, chladni, fourier_optics, rayoptics, sine_gordon, seismic, quantum, quantum_walk, hydrogen, bloch, gpe, spin_wave, quasicrystal. Produce a comparison matrix table (mô phỏng, danh mục, phương pháp số, tham số chính, preset tiêu biểu, chỉ số đo) plus 4-5 short notes on relationships (classical vs quantum waves, linear vs nonlinear, spectral vs FDTD). Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "compare_fluids_em",
    "file": "docs/so-sanh/chat-long-dien-tu-vi.md",
    "role": "Compare: fluids/EM VI",
    "prompt": """Create ONLY `docs/so-sanh/chat-long-dien-tu-vi.md` (~110-150 lines Vietnamese with full diacritics). Read META/CONTROLS/PRESETS and skim solver/metrics in: fluid, sph, rayleigh_benard, kelvin_helmholtz, rayleigh_taylor, airfoil, porous_flow, shock_tube, heat_flow, heat_engine, electrostatic, plasma, plasma_pic, mhd. Produce a comparison matrix table (mô phỏng, danh mục, phương pháp số, tham số chính, preset tiêu biểu, chỉ số đo) plus 4-5 short notes on incompressible vs compressible, particle vs grid, Eulerian vs Lagrangian, plasma regimes. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "compare_stat_bio_astro",
    "file": "docs/so-sanh/thong-ke-sinh-hoc-thien-van-vi.md",
    "role": "Compare: stat/bio/astro VI",
    "prompt": """Create ONLY `docs/so-sanh/thong-ke-sinh-hoc-thien-van-vi.md` (~130-170 lines Vietnamese with full diacritics). Read META/CONTROLS/PRESETS and skim solver/metrics in: ising, ising_3d, sandpile, percolation, hard_disks, brownian, molecular_dynamics, cahn_hilliard, crystal_growth, slime_mold, physarum, boids, reaction, bz_reaction, turing, epidemic, wildfire, celauto, lenia, hopfield, lotka_volterra, izhikevich_network, fitzhugh_nagumo, traffic, kuramoto, nbody, orbital3d, orbital_resonance, spiral_galaxy, blackhole, precession, grav_wave, relativity, fractal, mandelbulb, phyllotaxis. Produce comparison matrix tables grouped by field (mô phỏng, phương pháp số, tham số chính, preset tiêu biểu, chỉ số đo) plus 5-6 short notes. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "docs_code_tour",
    "file": "docs/code-tour-vi.md, docs/code-tour.md",
    "role": "Docs: code tour VI/EN",
    "prompt": """Create two developer docs:
- `docs/code-tour-vi.md` (~140-180 lines Vietnamese with full diacritics)
- `docs/code-tour.md` (~100-140 lines English)
Read `Cargo.toml`, `crates/aether-core/src/engine/mod.rs`, `crates/aether-core/src/sims/mod.rs`, `crates/aether-core/src/sims/slime_mold.rs` (skim), `crates/aether-wasm/src/lib.rs`, `crates/aether-cli/src/main.rs`, `crates/aether-server/src/main.rs`, `web/app.js` (structure), `tools/build-wasm.ps1`, `tools/check-all.ps1`. Explain repo layout, Simulation trait lifecycle, how to add a new sim step-by-step (module, mod.rs registration, i18n entry, validation test, docs, bench, wasm rebuild), state JSON & DrawList/RGBA rendering, testing layers, and build pipeline. Accurate to actual files. Finish after writing both.""",
  },
  {
    "id": "docs_curriculum",
    "file": "docs/lo-trinh-hoc-tap-vi.md, docs/curriculum.md",
    "role": "Docs: 8-week curriculum VI/EN",
    "prompt": """Create two files:
- `docs/lo-trinh-hoc-tap-vi.md` (~140-180 lines Vietnamese with full diacritics)
- `docs/curriculum.md` (~100-140 lines English)
Design an 8-week self-study curriculum using Aether: each week lists goals, 2-4 simulations/presets, a tutorial from docs/tutorials-vi (or tutorials-en), 2-3 exercises from docs/bai-tap-vi (or exercises-en), a mini-project/deliverable, and checkpoint questions. Cover mechanics/chaos, waves/optics, fluids/thermo, EM/plasma, quantum, statistical/materials, biology/complex systems (with slime mold highlight), astronomy & applied math. Link real docs/sims-vi and docs/bai-tap-vi files (verify names). Accurate. Finish after writing both.""",
  },
  {
    "id": "docs_contributing",
    "file": "docs/dong-gop-vi.md, docs/contributing.md",
    "role": "Docs: contributing VI/EN",
    "prompt": """Create two files:
- `docs/dong-gop-vi.md` (~100-140 lines Vietnamese with full diacritics)
- `docs/contributing.md` (~80-110 lines English)
Read `docs/testing.md`, `docs/visual-design.md`, `docs/wasm-abi.md`, `docs/localization.md`, `tools/check-all.ps1`, `tests/i18n_check.mjs`, `tests/static_ui_check.mjs`. Write practical contribution guidelines: code style, physics validation requirements (unit + physics_validation tests, energy/norm/bounds checks), determinism requirement, i18n checklist (every sim needs VI+EN translations, explain_vi/explain_en), UI anti-slop constraints enforced by static check, WASM rebuild & ABI tests, docs structure, and review checklist. Accurate to repo. Finish after writing both.""",
  },
  {
    "id": "test_state_roundtrip",
    "file": "crates/aether-core/tests/state_roundtrip.rs",
    "role": "Test: state JSON roundtrip",
    "prompt": """Inspect `crates/aether-core/src/engine/mod.rs` and `crates/aether-core/src/sims/mod.rs` to learn the state serialization API (e.g., `state_json` / `load_state` or similar; check `crates/aether-wasm/src/lib.rs` and existing tests like `tests/property_fuzz.rs`). Create a new integration test file `crates/aether-core/tests/state_roundtrip.rs` that: iterates over `aether_core::sims::all_meta()` (all sim ids), creates each sim with `create_sim(id, 800, 600, 1337)`, runs 5 steps at dt=1/60, serializes state to JSON (if API exists), creates a fresh sim, loads the JSON, runs 3 more steps on both original and restored sim, and asserts both produce finite metrics and (where state covers full state) matching primary metric / step counts; if an API doesn't exist for some sim, skip gracefully with a count. Use only public crate APIs and std. Do not run cargo; write compile-clean Rust following existing test style. Finish after writing the file.""",
  },
  {
    "id": "lab_workbook",
    "file": "docs/so-tay-thi-nghiem-vi.md, docs/lab-workbook.md",
    "role": "Docs: lab workbook VI/EN",
    "prompt": """Create two files:
- `docs/so-tay-thi-nghiem-vi.md` (~150-190 lines Vietnamese with full diacritics)
- `docs/lab-workbook.md` (~110-150 lines English)
Write 10-12 structured lab experiments across Aether sims (e.g., double pendulum chaos, slime mold maze & streaming, Ising phase transition, Rayleigh-Benard onset, quantum walk ballistic spreading, FPU recurrence, Lorenz Lyapunov divergence, wave interference, Maxwell double slit, orbital resonance Kirkwood gaps, FPU energy equipartition, BZ spiral waves). Each lab: objective, sim + preset + exact controls to set, procedure steps, data to record (specific metrics), analysis questions, expected qualitative result, and link to relevant sim doc. Read actual sims/tutorials as needed; accurate, no fabricated presets. Finish after writing both.""",
  },
  {
    "id": "troubleshooting_cli_guide",
    "file": "docs/khac-phuc-su-co-vi.md, docs/cli-server-guide.md",
    "role": "Docs: troubleshooting + CLI/server",
    "prompt": """Create two files:
- `docs/khac-phuc-su-co-vi.md` (~100-140 lines Vietnamese with full diacritics): troubleshooting guide (WASM fails to load / MIME types, browser caching & service worker update, blank canvas, slow frame rate and which sims are heavy, `cargo` PATH/toolchain issues on Windows, `aether-server` port conflict & binary locked while running, WASM rebuild steps with tools/build-wasm.ps1, i18n check failures, UI static check failures, deterministic tests, server /health check).
- `docs/cli-server-guide.md` (~80-110 lines English): practical guide to `aether-cli` commands (list/info/bench/etc. — read `crates/aether-cli/src/main.rs` for exact subcommands/flags) and `aether-server` (read `crates/aether-server/src/main.rs`: port argument, static dir, `/health`, `/api/sims`, MIME/cache headers) with copy-paste examples.
Accurate to actual code; no invented commands. Finish after writing both.""",
  },
]

TASKS = TASKS[5:11]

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
print(f"Completed {len(results)} Wave 37 tasks.")
