phase("Wave 41c (1/3) — Expand UI/WASM JS tests, testing docs, slime mold quiz, new-sim tutorials, comparison of newest sims, master doc index, changelog & index updates")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node` (unless your task explicitly allows running node).

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "tests_static_ui_expand",
    "file": "tests/static_ui_check.mjs",
    "role": "Test: expand static UI checks",
    "prompt": """Read `tests/static_ui_check.mjs`, `web/index.html`, `web/app.js`, `web/styles.css`, `web/i18n_ui.js`, `web/sw.js`. Extend the static UI check to also verify the new features exist and stay consistent:
- `web/index.html` contains the metrics history canvas, export CSV button, share/copy-link button, command palette elements, export PNG button, lang toggle, explanation panel.
- `web/app.js` references the corresponding handlers/IDs (`metric-history`, `csv`, `share`, `palette`, `png`) and has no obvious syntax breakage (the script already checks rules; keep existing rules intact).
- `web/i18n_ui.js` has matching keys between en and vi for new UI strings (if dictionaries are importable/parseable, check counts/keys; otherwise check for expected new keys by regex).
- `web/sw.js` CACHE version is >= aether-v24 and ASSETS include all i18n files.
Keep the script zero-dependency Node ESM. You MAY run `node tests/static_ui_check.mjs` to verify it passes, and fix until exit 0. No cargo/git.""",
  },
  {
    "id": "tests_wasm_abi_expand",
    "file": "tests/wasm_abi.mjs",
    "role": "Test: expand WASM ABI checks",
    "prompt": """Read `tests/wasm_abi.mjs`, `crates/aether-core/src/sims/fpu_chain.rs`, `quantum_walk.rs`, `rayleigh_taylor.rs`, `izhikevich_network.rs`. Extend `tests/wasm_abi.mjs` (keep existing checks for all 89 sims intact) to add deeper per-sim checks for the 4 newest/upgraded sims: for fpu_chain (preset alpha_chain, step 60, metrics include Mode Energy Spread and Recurrence finite, render drawlist finite), quantum_walk (hadamard_ballistic, step 40, Spread (σ) > 2 and Norm ~1, drawlist finite), rayleigh_taylor (single_mode, step 20, Mixing Fraction finite in [0,1], field render non-zero), izhikevich_network (tonic_spiking, step 60, Firing Rate finite in [0,1], drawlist non-empty). Also verify determinism: two fresh instances of fpu_chain and quantum_walk produce identical primary_metric after 30 steps. You MAY run `node tests/wasm_abi.mjs` to verify it passes, and fix until exit 0. No cargo/git.""",
  },
  {
    "id": "docs_testing_update",
    "file": "docs/testing.md",
    "role": "Docs: update testing guide",
    "prompt": """Read `docs/testing.md`, `crates/aether-core/tests/sim_invariants.rs`, `crates/aether-core/tests/state_roundtrip.rs`, `tests/i18n_logic.mjs`, `tests/static_ui_check.mjs`, `tests/wasm_abi.mjs`, `tests/i18n_check.mjs`, `tools/check-all.ps1`. Update `docs/testing.md` to document the full current test suite: unit tests, convergence, legacy_validation, physics_validation (80 tests), property_fuzz, slime_mold_behavior/extra, sim_invariants, state_roundtrip, server tests, WASM ABI tests, i18n_check, i18n_logic, static_ui_check, plus how to run them (`cargo test --workspace`, node tests, `tools/check-all.ps1`). Keep existing accurate content and structure; no fabricated counts (verify by reading files if needed). Finish after editing.""",
  },
  {
    "id": "slime_mold_quiz",
    "file": "docs/trac-nghiem-nam-nhay-vi.md, docs/slime-mold-quiz.md",
    "role": "Docs: slime mold quiz VI/EN",
    "prompt": """Create two files:
- `docs/trac-nghiem-nam-nhay-vi.md` (~100-140 lines Vietnamese with full diacritics): 20 questions (multiple choice + short essay) specifically on Physarum polycephalum biology and Aether's 4-mode slime_mold model (Jones PTS, Tero-Nakagaki maze solver, streaming/Kuramoto, habituation/anticipation), with answer key and explanations grounded in `crates/aether-core/src/sims/slime_mold.rs` and `docs/slime-mold-vi.md`.
- `docs/slime-mold-quiz.md` (~75-105 lines English): equivalent.
Accurate to code and real literature. Write both files then finish.""",
  },
  {
    "id": "tutorials_new_sims",
    "file": "docs/tutorials-vi/mo-phong-moi.md, docs/tutorials-en/new-simulations.md",
    "role": "Docs: tutorials new sims VI/EN",
    "prompt": """Create two files:
- `docs/tutorials-vi/mo-phong-moi.md` (~120-160 lines Vietnamese with full diacritics)
- `docs/tutorials-en/new-simulations.md` (~95-135 lines English)
Hands-on tutorials for the newest simulations: `fpu_chain` (recurrence & modal energy), `quantum_walk` (ballistic vs decoherent), `maxwell_2d` (double slit & waveguide), `orbital_resonance` (Kirkwood gaps & Trojans), `rayleigh_taylor` (mushroom instability), `izhikevich_network` (tonic vs burst vs sync). For each: what to select (sim, preset), 3-5 step-by-step UI actions with exact controls/ranges/metrics to observe, what to notice, and a short explanation. Read sim source files for exact names. Accurate; no invented presets/metrics. Write both files then finish.""",
  },
  {
    "id": "comparison_newest",
    "file": "docs/so-sanh/mo-phong-moi-vi.md",
    "role": "Compare: newest sims VI",
    "prompt": """Create ONLY `docs/so-sanh/mo-phong-moi-vi.md` (~80-120 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/fpu_chain.rs`, `quantum_walk.rs`, `maxwell_2d.rs`, `orbital_resonance.rs`, `rayleigh_taylor.rs`, `izhikevich_network.rs` and `slime_mold.rs`. Write a comparison table + notes for these 7 simulations: category, numerical method, key controls, presets, metrics, view/render mode, and suggested learning path. Also mention how they complement existing sims (maxwell_2d vs em_wave, rayleigh_taylor vs rayleigh_benard, quantum_walk vs quantum, fpu_chain vs wave/soliton). Accurate. Write ONE file then finish.""",
  },
  {
    "id": "changelog_update",
    "file": "CHANGELOG.md",
    "role": "Docs: update changelog",
    "prompt": """Read `CHANGELOG.md`, `README.md`, `docs/lich-su-phien-ban-vi.md`, `web/index.html`, `web/app.js` (skim new UI features). Update `CHANGELOG.md` with a concise new section covering Waves 35-41: 89 simulations (added fpu_chain, quantum_walk; full implementations of rayleigh_taylor, izhikevich_network; full maxwell_2d, orbital_resonance), UI features (metrics history chart + CSV export, URL deep-links/share button, Ctrl+K command palette, PNG export + accessibility polish), test additions (sim_invariants, state_roundtrip, i18n_logic, expanded physics validation), and documentation additions (deep dives, comparison tables, teaching guides, lab workbook, sample exams, preset catalog, references, WASM internals, troubleshooting, etc.). Accurate; do not delete existing entries. Finish after edit.""",
  },
  {
    "id": "docs_master_index_vi",
    "file": "docs/muc-luc-tai-lieu-vi.md",
    "role": "Docs: master Vietnamese doc index",
    "prompt": """Create ONLY `docs/muc-luc-tai-lieu-vi.md` (~150-220 lines Vietnamese with full diacritics). List ALL actual documentation files in `docs/` and subfolders (`docs/sims-vi`, `docs/tutorials-vi`, `docs/bai-tap-vi`, `docs/chuyen-sau`, `docs/so-sanh`, `docs/danh-muc-preset`, etc.) by enumerating files on disk, grouped by category (Bắt đầu, Hướng dẫn sử dụng, Mô phỏng, Hướng dẫn chuyên đề, Bài tập & đề thi, Chuyên sâu vật lý, So sánh, Giảng dạy, Kỹ thuật & phát triển, Tham khảo). For each file: relative markdown link + one-line description. Do not invent files that don't exist; include every top-level `docs/*.md` and subfolder index. Write ONE file then finish.""",
  },
  {
    "id": "docs_master_index_en",
    "file": "docs/documentation-index.md",
    "role": "Docs: master English doc index",
    "prompt": """Create ONLY `docs/documentation-index.md` (~120-180 lines English). Enumerate actual documentation files in `docs/` and subfolders (`docs/sims-en`, `docs/tutorials-en`, `docs/exercises-en`, etc.) on disk and group them by category (Getting started, User guides, Simulations, Tutorials, Exercises, Deep dives, Comparisons, Teaching, Engineering, Reference). For each file: relative markdown link + one-line description. Only list files that exist; include every top-level `docs/*.md` and subfolder index. Write ONE file then finish.""",
  },
  {
    "id": "update_bai_tap_index",
    "file": "docs/bai-tap-vi/README.md, docs/exercises-en/README.md",
    "role": "Docs: update exercise indexes",
    "prompt": """Read `docs/bai-tap-vi/README.md`, `docs/exercises-en/README.md`, and list actual files in both folders on disk. Update both indexes so every existing exercise file is linked and described (including `mo-phong-moi.md` in VI and `new-simulations.md` in EN, `slime_mold.md`, and all 10 topic files). Keep existing structure and accurate counts. Finish after edits.""",
  },
  {
    "id": "update_tutorials_index",
    "file": "docs/tutorials-vi/README.md, docs/tutorials-en/README.md",
    "role": "Docs: update tutorial indexes",
    "prompt": """Read `docs/tutorials-vi/README.md`, `docs/tutorials-en/README.md`, and list actual files in both folders on disk. Update both indexes so every existing tutorial file is linked and described (including `mo-phong-moi.md` in VI and `new-simulations.md` in EN, plus slime_mold and all topics). Keep existing structure accurate. Finish after edits.""",
  },
  {
    "id": "docs_so-sanh_readme_update",
    "file": "docs/so-sanh/README.md",
    "role": "Docs: update comparison index",
    "prompt": """Read `docs/so-sanh/README.md` and list actual files in `docs/so-sanh/` on disk. Update the index to include `mo-phong-moi-vi.md` and accurately reflect all comparison files and total simulation coverage across the series (verify counts by skimming the comparison docs' tables if needed). Keep Vietnamese diacritics and existing links. Finish after edit.""",
  },
]

TASKS = TASKS[9:10]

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
print(f"Completed {len(results)} Wave 41 tasks.")
