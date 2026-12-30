phase("Wave 36a (5/12) — Live metrics history chart + CSV export, deep-dive physics articles, annotated references, teaching guide, benchmark report, FAQ, WASM internals")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "ui_metrics_chart",
    "file": "web/app.js, web/index.html, web/styles.css, web/i18n_ui.js, web/sw.js",
    "role": "UI: live metric chart + CSV",
    "prompt": """Add a clean, bilingual "Metrics History" panel to the Aether web UI with a live canvas chart of the primary metric over time and a CSV export button.
Requirements:
- Edit ONLY `web/app.js`, `web/index.html`, `web/styles.css`, `web/i18n_ui.js`, `web/sw.js`.
- In `web/index.html`: add a compact section/panel in the right sidebar (below existing metrics/explanation area, matching existing layout) containing a <canvas id="metric-history-canvas" width="260" height="96"></canvas> (or similar, CSS width 100%), a heading with data-i18n, and a small button to export CSV. No nested cards, no emoji, no glass blur, no gradient text, no violet/lavender colors.
- In `web/app.js`: keep a rolling history (e.g., last 300 samples) of `primary_metric` value and name, reset it when simulation changes/resets/preset applied, push one sample per rendered frame/step (throttle if needed). Draw the chart with Canvas 2D: dark background matching UI, subtle grid lines, axis min/max labels (small font >=11px), single accent line (e.g. amber/cyan matching existing palette), no gradients/glow. Export CSV button downloads `metric-history-<sim>.csv` with columns `step,metric,value` (using existing export/download helpers if present, else Blob URL). Keep existing functionality and `window.__aether` API intact.
- In `web/i18n_ui.js`: add keys for the new panel title, CSV button label, empty-state text in BOTH `en` and `vi` dictionaries (identical keys). Ensure `shortcuts` and existing keys remain unchanged.
- In `web/styles.css`: style the panel consistent with existing tokens/colors; respect impeccable rules: font-size >= 11px, padding >= 8px in bordered/colored boxes, no side-tab accent borders, no accent borders on rounded cards, no nested cards, no pulsing status dot.
- In `web/sw.js`: bump CACHE version string by one (e.g. aether-v23 -> aether-v24) and keep ASSETS list correct.
- Read `tests/static_ui_check.mjs` first to know what the static check forbids, and avoid violations. Do not run node; write carefully. Finish after edits.""",
  },
  {
    "id": "deep_dive_vi_chaos",
    "file": "docs/chuyen-sau/hon-loan-va-hap-dan-vi.md",
    "role": "Deep dive VI: chaos",
    "prompt": """Create ONLY `docs/chuyen-sau/hon-loan-va-hap-dan-vi.md` (~130-170 lines, Vietnamese with full diacritics). Read `crates/aether-core/src/sims/lorenz.rs`, `rossler_attractor.rs`, `chua_circuit.rs`, `chaos_map.rs`, `double_pendulum.rs`, `magnetic_pendulum.rs` quickly for real equations, parameters, presets, metrics. Write a rigorous yet accessible deep-dive article: fixed points and stability, sensitive dependence & Lyapunov exponents, strange attractors (Lorenz/rossler/Chua double scroll), Poincare sections/phase portraits, period doubling & Feigenbaum constant in chaos_map, physical mechanisms, hands-on Aether experiments with exact presets/controls/metrics, and common misconceptions. Accurate, no invented controls. Write ONE file then finish.""",
  },
  {
    "id": "deep_dive_vi_fluids",
    "file": "docs/chuyen-sau/chat-long-va-bat-on-dinh-vi.md",
    "role": "Deep dive VI: fluids",
    "prompt": """Create ONLY `docs/chuyen-sau/chat-long-va-bat-on-dinh-vi.md` (~130-170 lines, Vietnamese with full diacritics). Read `crates/aether-core/src/sims/fluid.rs`, `sph.rs`, `rayleigh_benard.rs`, `kelvin_helmholtz.rs`, `rayleigh_taylor.rs`, `shock_tube.rs`, `airfoil.rs` quickly for equations, controls, presets, metrics. Deep-dive article on incompressible flow, vorticity, Reynolds number, Rayleigh-Benard convection & Rayleigh number, Kelvin-Helmholtz shear instability, Rayleigh-Taylor buoyancy, shock waves & Rankine-Hugoniot, SPH method, with Aether experiments using exact presets/metrics and numerical-method notes. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "deep_dive_vi_quantum",
    "file": "docs/chuyen-sau/luong-tu-va-song-vi.md",
    "role": "Deep dive VI: quantum & waves",
    "prompt": """Create ONLY `docs/chuyen-sau/luong-tu-va-song-vi.md` (~130-170 lines, Vietnamese with full diacritics). Read `crates/aether-core/src/sims/quantum.rs`, `gpe.rs`, `hydrogen.rs`, `bloch.rs`, `spin_wave.rs`, `wave.rs`, `soliton.rs`, `sine_gordon.rs`, `em_wave.rs`, `maxwell_2d.rs` quickly for equations, controls, presets, metrics. Deep-dive on Schrodinger wavepackets & dispersion, Gross-Pitaevskii solitons/vortices, hydrogen orbitals, Bloch sphere & spin precession, solitons (KdV, sine-Gordon), Maxwell FDTD and interference. Include exact Aether presets/controls/metrics and clear physical explanations. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "deep_dive_vi_statphys",
    "file": "docs/chuyen-sau/vat-ly-thong-ke-va-vat-lieu-vi.md",
    "role": "Deep dive VI: stat phys",
    "prompt": """Create ONLY `docs/chuyen-sau/vat-ly-thong-ke-va-vat-lieu-vi.md` (~130-170 lines, Vietnamese with full diacritics). Read `crates/aether-core/src/sims/ising.rs`, `ising_3d.rs`, `hopfield.rs`, `sandpile.rs`, `percolation.rs`, `hard_disks.rs`, `molecular_dynamics.rs`, `cahn_hilliard.rs`, `crystal_growth.rs`, `quasicrystal.rs` quickly for real equations, controls, presets, metrics. Deep-dive on Ising model & phase transitions, Monte Carlo/Metropolis, Hopfield associative memory, self-organized criticality in sandpiles, percolation thresholds, phase separation (Cahn-Hilliard), quasicrystals, with exact Aether experiments. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "deep_dive_vi_astro",
    "file": "docs/chuyen-sau/thien-van-va-trong-luc-vi.md",
    "role": "Deep dive VI: astronomy",
    "prompt": """Create ONLY `docs/chuyen-sau/thien-van-va-trong-luc-vi.md` (~130-170 lines, Vietnamese with full diacritics). Read `crates/aether-core/src/sims/nbody.rs`, `orbital3d.rs`, `three_body.rs`, `orbital_resonance.rs`, `spiral_galaxy.rs`, `blackhole.rs`, `precession.rs`, `grav_wave.rs`, `relativity.rs` quickly for equations, controls, presets, metrics. Deep-dive on N-body integrators, figure-eight three-body choreography, orbital resonances & Kirkwood gaps, spiral galaxy rotation curves, black hole lensing, gravitational waves, perihelion precession, special relativity, with exact Aether presets/metrics. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "deep_dive_vi_bio",
    "file": "docs/chuyen-sau/sinh-hoc-va-he-phuc-hop-vi.md",
    "role": "Deep dive VI: bio & complex",
    "prompt": """Create ONLY `docs/chuyen-sau/sinh-hoc-va-he-phuc-hop-vi.md` (~130-170 lines, Vietnamese with full diacritics). Read `crates/aether-core/src/sims/slime_mold.rs`, `boids.rs`, `reaction.rs`, `bz_reaction.rs`, `turing.rs`, `epidemic.rs`, `wildfire.rs`, `celauto.rs`, `lenia.rs`, `lotka_volterra.rs`, `izhikevich_network.rs`, `fitzhugh_nagumo.rs`, `kuramoto.rs`, `traffic.rs` quickly for equations, controls, presets, metrics. Deep-dive on Physarum polycephalum 4-mode model (Jones PTS, Tero-Nakagaki maze, streaming/Kuramoto, habituation/anticipation), Turing patterns, Belousov-Zhabotinsky, boids, excitable media, Kuramoto synchronization, Lotka-Volterra, neural dynamics, with exact Aether experiments. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "references_bilingual",
    "file": "docs/tai-lieu-tham-khao.md, docs/references.md",
    "role": "Docs: annotated references",
    "prompt": """Create two files:
- `docs/tai-lieu-tham-khao.md` (~140-180 lines Vietnamese with full diacritics): annotated bibliography of classic primary sources/papers and textbooks for each domain covered by Aether (chaos, fluid dynamics, statistical physics, quantum mechanics, electromagnetism, astronomy, biology/Physarum polycephalum with real papers: Nakagaki 2000 maze, Tero et al. 2007/2010, Jones 2010, Saigusa 2008, Reid 2012, Boisseau 2016, Boussard 2019; Turing 1952; Lorenz 1963; Fermi-Pasta-Ulam 1955; Kuramoto 1975; etc.), with title, authors, year, journal, and 1-2 sentence Vietnamese note on relevance. Only cite well-known real works; do not fabricate DOIs.
- `docs/references.md` (~100-140 lines English): equivalent annotated bibliography.
Link related Aether docs. Write both files then finish.""",
  },
  {
    "id": "teaching_guide_bilingual",
    "file": "docs/giao-an-giang-day-vi.md, docs/teaching-guide.md",
    "role": "Docs: teaching guide VI/EN",
    "prompt": """Create two files:
- `docs/giao-an-giang-day-vi.md` (~140-180 lines Vietnamese with full diacritics): practical teacher's guide / lesson plans using Aether: 6-8 lesson modules (e.g., chaos & double pendulum, waves & interference, slime mold & emergent computation, statistical physics & Ising, fluid instabilities, orbital mechanics, quantum walk & FPU chain), each with objectives, prerequisite, Aether sim/preset to open, guided questions, expected observations/metrics, assessment ideas, and links to docs/tutorials-vi and docs/bai-tap-vi.
- `docs/teaching-guide.md` (~110-150 lines English): equivalent.
Accurate to actual sims/presets (read docs/simulations.md or sim files as needed). Write both files then finish.""",
  },
  {
    "id": "benchmark_report",
    "file": "docs/benchmark-report-vi.md, docs/benchmark-report.md",
    "role": "Docs: benchmark report",
    "prompt": """Create two files:
- `docs/benchmark-report-vi.md` (~110-150 lines Vietnamese with full diacritics)
- `docs/benchmark-report.md` (~90-130 lines English)
Read `crates/aether-cli/src/bench.rs`, `tools/build-wasm.ps1`, `docs/benchmarks.md`, `docs/performance.md` and inspect sim grid sizes/hot loops in `crates/aether-core/src/sims/` (e.g., fluid, sph, maxwell_2d, rayleigh_benard, ising_3d, lenia, boids, plasma_pic, slime_mold). Write a qualitative engineering report on the architecture's performance characteristics: WASM release build settings, fixed grid sizes vs canvas resolution, per-frame step budgets, typical hotspots, memory layout (flat Vec<f32>), deterministic RNG, optimization opportunities (SIMD/loop fusion/spatial hashing) and how to reproduce benchmarks with aether-cli. Do NOT fabricate measured numbers — present expected complexity and methodology only. Write both files then finish.""",
  },
  {
    "id": "faq_expand",
    "file": "docs/faq-vi.md, docs/faq.md",
    "role": "Docs: expand FAQ",
    "prompt": """Expand `docs/faq-vi.md` and `docs/faq.md` (read them first, preserve existing content, add ~8-12 new Q&A entries each). Cover: accuracy/validation of simulations (how tests validate physics), why some sims use fixed internal grids, how to run offline/PWA, how to switch Vietnamese/English (L key), how to export/import state JSON and metrics CSV, how to read the new metric history chart if present, how the Physarum polycephalum model differs from the older physarum sim, how to use aether-cli/server, browser performance tips, contributing/testing (`tools/check-all.ps1`), and troubleshooting WASM loading. Accurate, Vietnamese with full diacritics in faq-vi.md. Finish after edits.""",
  },
  {
    "id": "wasm_internals_bilingual",
    "file": "docs/wasm-internals-vi.md, docs/wasm-internals.md",
    "role": "Docs: WASM internals VI/EN",
    "prompt": """Create two files:
- `docs/wasm-internals-vi.md` (~120-160 lines Vietnamese with full diacritics)
- `docs/wasm-internals.md` (~90-130 lines English)
Read `crates/aether-wasm/src/lib.rs`, `crates/aether-core/src/engine/mod.rs`, `crates/aether-core/src/engine/drawlist.rs`, `web/app.js` (WASM bindings section), `docs/wasm-abi.md`, `tests/wasm_abi.mjs`. Explain the exact exported WASM ABI: memory layout, create_sim/step/render_field/render_drawlist/metrics/state JSON pointers and lengths, DrawList flat f32 layout (7 floats per circle, 8 per segment), RGBA field buffer, error handling, and how JS consumes it. Accurate to code; do not invent functions. Write both files then finish.""",
  },
  {
    "id": "docs_index_chuyen_sau",
    "file": "docs/chuyen-sau/README.md",
    "role": "Docs: deep-dive index",
    "prompt": """Create ONLY `docs/chuyen-sau/README.md` (~45-75 lines Vietnamese with full diacritics). List the deep-dive articles in `docs/chuyen-sau/` (check actual files on disk; expected: hon-loan-va-hap-dan-vi.md, chat-long-va-bat-on-dinh-vi.md, luong-tu-va-song-vi.md, vat-ly-thong-ke-va-vat-lieu-vi.md, thien-van-va-trong-luc-vi.md, sinh-hoc-va-he-phuc-hop-vi.md) with links, short descriptions, related sims, and link to docs/huong-dan-vi.md, docs/tutorials-vi/README.md, docs/bai-tap-vi/README.md, docs/tai-lieu-tham-khao.md. Note that some files may appear after you check; include all expected if present or mention they are part of the series. Accurate. Write ONE file then finish.""",
  },
]

TASKS = TASKS[:5]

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
print(f"Completed {len(results)} Wave 36 tasks.")
