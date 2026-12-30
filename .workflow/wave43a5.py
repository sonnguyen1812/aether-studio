phase("Wave 43a (5/8) — EN preset catalog, UI walkthrough, history of physics, EN Physarum poster, VI testing/localization guides, WASM ABI cheat sheet, syllabus")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "preset_catalog_en",
    "file": "docs/preset-catalog.md",
    "role": "Docs: EN preset catalog",
    "prompt": """Create ONLY `docs/preset-catalog.md` (~130-180 lines English). Read `crates/aether-core/src/sims/mod.rs` and skim PRESETS of representative sims across all 89 (you may rely on existing `docs/danh-muc-preset/*.md` Vietnamese catalog files as an index, then verify names against Rust source). Produce compact tables grouped by domain listing sim id, all preset IDs, and a 1-line demo note. Accurate to code; no invented presets. Write ONE file then finish.""",
  },
  {
    "id": "ui_walkthrough_vi",
    "file": "docs/thao-tac-giao-dien-vi.md",
    "role": "Docs: UI walkthrough VI",
    "prompt": """Create ONLY `docs/thao-tac-giao-dien-vi.md` (~90-125 lines Vietnamese with full diacritics). Read `web/index.html`, `web/app.js` (skim handlers), `docs/huong-dan-vi.md`, `docs/phim-tat-va-thao-tac-vi.md` (if exists, else read app.js). Write a screen-by-screen UI walkthrough: top bar (sim selector/search, language toggle, palette button, share, export PNG), left/right panels, canvas interactions, presets/controls, explanation panel, metrics + history chart + CSV, export/import state, notebook, status/help. Accurate to actual UI; no invented buttons. Write ONE file then finish.""",
  },
  {
    "id": "physics_history_vi",
    "file": "docs/lich-su-vat-ly-vi.md",
    "role": "Docs: history of physics VI",
    "prompt": """Create ONLY `docs/lich-su-vat-ly-vi.md` (~130-180 lines Vietnamese with full diacritics). Read `docs/simulations.md` and `docs/tai-lieu-tham-khao.md` (skim). Write an engaging history-of-physics essay connecting key ideas/milestones (Kepler/Newton, Euler/Lagrange, Fourier, Maxwell, Boltzmann/Gibbs, Fermi-Pasta-Ulam, Lorenz, Turing, Kuramoto, Nakagaki/Tero Physarum, Feynman path integrals/quantum walks, etc.) to the corresponding Aether simulations, with links to sim ids/presets to explore each. Accurate history and physics; no fabricated presets. Write ONE file then finish.""",
  },
  {
    "id": "slime_poster_en",
    "file": "docs/slime-mold-poster.md",
    "role": "Docs: Physarum poster EN",
    "prompt": """Create ONLY `docs/slime-mold-poster.md` (~80-115 lines English). Read `crates/aether-core/src/sims/slime_mold.rs`, `docs/slime-mold.md`, `docs/slime-mold-model-review.md`. Write a structured poster-style summary of the Physarum polycephalum simulation: biology, four modes (foraging Jones PTS, maze Tero-Nakagaki, streaming Kuramoto/Kirchhoff, memory habituation/anticipation), key presets/metrics, fidelity & limitations, suggested experiments. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "testing_vi",
    "file": "docs/kiem-thu-vi.md",
    "role": "Docs: testing guide VI",
    "prompt": """Create ONLY `docs/kiem-thu-vi.md` (~110-150 lines Vietnamese with full diacritics). Read `docs/testing.md`, `tools/check-all.ps1`, `crates/aether-core/tests/sim_invariants.rs`, `crates/aether-core/tests/state_roundtrip.rs`, `tests/i18n_logic.mjs`. Write a Vietnamese testing guide covering all test layers (Rust unit, convergence, legacy, physics validation 80 tests, property fuzz, slime mold behavior/extra, sim_invariants, state_roundtrip, server, WASM ABI, i18n_check, i18n_logic, static UI), how to run them, and how to add new tests. Accurate to repo; no invented counts. Write ONE file then finish.""",
  },
  {
    "id": "localization_vi",
    "file": "docs/ban-dia-hoa-vi.md",
    "role": "Docs: localization guide VI",
    "prompt": """Create ONLY `docs/ban-dia-hoa-vi.md` (~90-125 lines Vietnamese with full diacritics). Read `docs/localization.md`, `web/i18n.js`, `web/i18n_ui.js`, `web/i18n_sims_6.js` (skim), `tests/i18n_check.mjs`, `tests/i18n_logic.mjs`. Write a practical Vietnamese localization guide: how VI/EN switching works (default vi, localStorage aether-lang, ?lang=), required fields for each sim translation (name_vi, category_vi, desc_vi, explain_vi >=100 chars, explain_en >=50, controls_vi, presets_vi, options_vi), UI_STRINGS key parity, shortcuts, adding a new language, and running i18n checks. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "wasm_abi_cheatsheet_vi",
    "file": "docs/wasm-abi-cheatsheet-vi.md",
    "role": "Docs: WASM ABI cheat sheet VI",
    "prompt": """Create ONLY `docs/wasm-abi-cheatsheet-vi.md` (~80-115 lines Vietnamese with full diacritics). Read `docs/wasm-abi.md`, `docs/wasm-internals-vi.md`, `crates/aether-wasm/src/lib.rs`, `web/app.js` (WASM glue). Write a compact cheat sheet of the exported WASM functions, memory buffers/pointers/lengths, DrawList float strides (7 per circle, 8 per segment), RGBA field buffer layout, metrics JSON, and step/render call sequence from JS. Accurate to code; no invented exports. Write ONE file then finish.""",
  },
  {
    "id": "syllabus_en",
    "file": "docs/syllabus.md",
    "role": "Docs: course syllabus EN",
    "prompt": """Create ONLY `docs/syllabus.md` (~90-130 lines English). Read `docs/curriculum.md`, `docs/teaching-guide.md`, `docs/sample-exams.md` (skim), `docs/simulations.md`. Write a formal 12-week university course syllabus using Aether: course description, learning outcomes, weekly schedule (topics, sims/presets, readings/tutorials, assignments), assessment breakdown, lab/computer requirements, academic integrity/usage notes, and links to exercises/exams. Accurate to actual docs/sims. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 43 tasks.")
