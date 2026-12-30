phase("Wave 42a (9/12) — Release notes, quickstarts VI/EN, Physarum summary poster, formula reference, numerical stability guide, maintainer FAQ, advanced slime mold tutorial, mixed review exercises")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "release_notes_vi",
    "file": "docs/phat-hanh-ban-1-vi.md",
    "role": "Docs: release notes VI",
    "prompt": """Create ONLY `docs/phat-hanh-ban-1-vi.md` (~100-140 lines Vietnamese with full diacritics). Read `README.vi.md`, `CHANGELOG.md`, `docs/tong-ket-du-an-vi.md`, `docs/nhat-ky-phat-trien-vi.md`. Write polished release notes for Aether v1.0: highlights (89 simulations across 22 domains, zero-dependency Rust/WASM/Canvas2D, bilingual VI/EN with phenomenon explanations, accurate 4-mode Physarum polycephalum model, UI features: metrics history chart + CSV, share links, command palette Ctrl+K, PNG export; CLI/server; PWA), verification summary (test categories), documentation ecosystem, and upgrade/quick-start links. Accurate to repo; no fabricated numbers beyond verified. Write ONE file then finish.""",
  },
  {
    "id": "quickstart_vi",
    "file": "docs/bat-dau-nhanh-vi.md",
    "role": "Docs: quickstart VI",
    "prompt": """Create ONLY `docs/bat-dau-nhanh-vi.md` (~70-100 lines Vietnamese with full diacritics). Read `README.vi.md`, `docs/huong-dan-cai-dat-vi.md`, `docs/huong-dan-vi.md`, `docs/guided-tour.md` (skim). Write a 5-minute quickstart: run the server (`aether-server 4173 web`) or open via static server, pick a first simulation (double_pendulum), switch Vietnamese/English (L), read phenomenon explanation, change preset/controls, view metrics history chart, export CSV/PNG, share link, open command palette (Ctrl+K), and where to go next (guided tour, tutorials, exercises, slime mold). Accurate to actual UI/scripts. Write ONE file then finish.""",
  },
  {
    "id": "quickstart_en",
    "file": "docs/quickstart.md",
    "role": "Docs: quickstart EN",
    "prompt": """Create ONLY `docs/quickstart.md` (~55-80 lines English). Read `README.md`, `docs/installation.md`, `docs/user-guide.md`, `docs/guided-tour.md` (skim). Write a 5-minute quickstart: run the server (`aether-server 4173 web`) or static server, pick double_pendulum, switch VI/EN (L), read phenomenon explanation, change presets/controls, view metrics history chart, export CSV/PNG, share link, command palette Ctrl+K, and next steps (guided tour, tutorials, exercises, slime mold). Accurate to actual UI/scripts. Write ONE file then finish.""",
  },
  {
    "id": "slime_poster_vi",
    "file": "docs/poster-nam-nhay-vi.md",
    "role": "Docs: Physarum summary poster VI",
    "prompt": """Create ONLY `docs/poster-nam-nhay-vi.md` (~90-130 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/slime_mold.rs`, `docs/slime-mold-vi.md`, `docs/danh-gia-mo-hinh-nam-nhay-vi.md`. Write a structured one-page-poster style summary of the Physarum polycephalum simulation: biological background (syncytium, chemotaxis, shuttle streaming, memory), the four modes (foraging Jones PTS, maze Tero-Nakagaki conductance, streaming Kuramoto/Kirchhoff, memory habituation/anticipation), key presets and metrics, what each demonstrates, model fidelity & limitations, and suggested experiments. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "formula_reference_vi",
    "file": "docs/cong-thuc-vat-ly-vi.md",
    "role": "Docs: formula reference VI",
    "prompt": """Create ONLY `docs/cong-thuc-vat-ly-vi.md` (~130-180 lines Vietnamese with full diacritics). Read the `equation` field and key solver code in representative sims across domains (lorenz, double_pendulum, wave, soliton, quantum, gpe, fluid, sph, rayleigh_benard, kelvin_helmholtz, rayleigh_taylor, maxwell_2d, mhd, plasma_pic, ising, cahn_hilliard, slime_mold, fpu_chain, quantum_walk, orbital_resonance, nbody, three_body, izhikevich_network, kuramoto, fitzhugh_nagumo, turing, bz_reaction). Write a compact formula reference grouped by domain with the governing equations/discretizations and parameter symbols, noting where Aether uses scaled/normalized units. Accurate to code; do not invent equations. Write ONE file then finish.""",
  },
  {
    "id": "numerical_stability_vi",
    "file": "docs/on-dinh-so-vi.md",
    "role": "Docs: numerical stability VI",
    "prompt": """Create ONLY `docs/on-dinh-so-vi.md` (~110-150 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/wave.rs`, `maxwell_2d.rs`, `fluid.rs`, `kelvin_helmholtz.rs`, `rayleigh_benard.rs`, `cahn_hilliard.rs`, `gpe.rs`, `fpu_chain.rs`, `sph.rs`, `molecular_dynamics.rs` (skim step functions/constants) and `docs/phuong-phap-so-vi.md`. Write a practical guide to numerical stability in Aether: CFL condition, timestep caps and substeps, SOR iterations/relaxation, clamping/guards (e.g., FPU/quantum/rayleigh), diffusion stability, deterministic RNG, and how to diagnose instability (NaN/blow-up). Grounded in actual constants/code. Write ONE file then finish.""",
  },
  {
    "id": "maintainer_faq_vi",
    "file": "docs/cau-hoi-bao-tri-vi.md",
    "role": "Docs: maintainer FAQ VI",
    "prompt": """Create ONLY `docs/cau-hoi-bao-tri-vi.md` (~90-130 lines Vietnamese with full diacritics). Read `docs/dong-gop-vi.md`, `docs/testing.md`, `docs/localization.md`, `docs/code-tour-vi.md`, `docs/khac-phuc-su-co-vi.md`, `web/i18n.js`, `tests/i18n_check.mjs`, `tests/static_ui_check.mjs`. Write a maintainer-focused FAQ: adding a simulation (registration order, i18n, validation, bench, docs, wasm rebuild), keeping i18n_check/static_ui_check green, cache busting in sw.js, updating sim counts across docs, handling flaky/slow tests, deterministic RNG, common build errors. Accurate to repo. Write ONE file then finish.""",
  },
  {
    "id": "slime_advanced_tutorial_vi",
    "file": "docs/tutorials-vi/nam-nhay-nang-cao.md",
    "role": "Tutorial VI: slime mold advanced",
    "prompt": """Create ONLY `docs/tutorials-vi/nam-nhay-nang-cao.md` (~110-150 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/slime_mold.rs`, `docs/slime-mold-vi.md`, `docs/slime-mold-experiments-vi.md` (skim). Write an advanced hands-on tutorial for `slime_mold`: exploring all four modes (foraging, maze, streaming, memory) with exact preset names and control values, reading all metrics (Active Veins, Path Length, Mean Flow, Sync Order, Habituation, Anticipation, Flow Reversal, etc. — verify real names), designing controlled experiments (vary conductance exponent/adaptation, salt/light avoidance, periodic stimuli), and analyzing results. Accurate; no invented presets/metrics. Write ONE file then finish.""",
  },
  {
    "id": "slime_advanced_tutorial_en",
    "file": "docs/tutorials-en/slime_mold_advanced.md",
    "role": "Tutorial EN: slime mold advanced",
    "prompt": """Create ONLY `docs/tutorials-en/slime_mold_advanced.md` (~85-120 lines English). Read `crates/aether-core/src/sims/slime_mold.rs`, `docs/slime-mold.md`, `docs/slime-mold-experiments.md` (skim). Write an advanced hands-on tutorial for `slime_mold`: all four modes (foraging, maze, streaming, memory) with exact presets/control values, reading real metrics, designing controlled experiments and analyzing results. Accurate; no invented presets/metrics. Write ONE file then finish.""",
  },
  {
    "id": "mixed_review_vi",
    "file": "docs/bai-tap-vi/tong-hop-89.md",
    "role": "Docs: mixed review exercises VI",
    "prompt": """Create ONLY `docs/bai-tap-vi/tong-hop-89.md` (~120-160 lines Vietnamese with full diacritics). Read `docs/simulations.md` and `docs/bai-tap-vi/README.md` (skim). Write 20 mixed review questions/exercises spanning all domains and newest sims (fpu_chain, quantum_walk, maxwell_2d, orbital_resonance, rayleigh_taylor, izhikevich_network, slime_mold), with answers/hints; include conceptual, applied-on-Aether (exact presets/metrics), and synthesis questions. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "mixed_review_en",
    "file": "docs/exercises-en/comprehensive-review.md",
    "role": "Docs: mixed review exercises EN",
    "prompt": """Create ONLY `docs/exercises-en/comprehensive-review.md` (~90-125 lines English). Read `docs/simulations.md` and `docs/exercises-en/README.md` (skim). Write 20 mixed review questions/exercises across domains and newest sims (fpu_chain, quantum_walk, maxwell_2d, orbital_resonance, rayleigh_taylor, izhikevich_network, slime_mold) with answers/hints; include conceptual, applied-on-Aether (real presets/metrics), and synthesis questions. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "docs_ui_shortcuts_guide_vi",
    "file": "docs/phim-tat-va-thao-tac-vi.md",
    "role": "Docs: UI interactions guide VI",
    "prompt": """Create ONLY `docs/phim-tat-va-thao-tac-vi.md` (~80-115 lines Vietnamese with full diacritics). Read `web/app.js` (HELP_SHORTCUTS and keydown handlers), `web/index.html`, `web/i18n_ui.js`, `docs/cheatsheet-vi.md`. Write a detailed reference of all keyboard shortcuts, mouse/canvas interactions (click/drag/right-click/wheel per simulation where relevant), toolbar buttons, metrics history chart/CSV, share links/URL params, command palette, PNG export, export/import state, and notebook. Verify shortcuts against code; no invented keys. Write ONE file then finish.""",
  },
]

TASKS = TASKS[:9]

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
print(f"Completed {len(results)} Wave 42 tasks.")
