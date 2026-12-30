phase("Wave 39 (rest) — PNG export + a11y polish UI, i18n logic test, sim invariants test, comparison index, synthesis essay, project showcase, slime mold experiment protocols, physics intuition, glossary quiz, guided tour")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "ui_png_export",
    "file": "web/app.js, web/index.html, web/styles.css, web/i18n_ui.js, web/sw.js",
    "role": "UI: PNG export + a11y polish",
    "prompt": """Add a PNG screenshot export button and small accessibility polish to the Aether web UI. Edit ONLY `web/app.js`, `web/index.html`, `web/styles.css`, `web/i18n_ui.js`, `web/sw.js`.
Requirements:
- Read current `web/app.js`, `web/index.html`, `web/styles.css`, `web/i18n_ui.js`, `tests/static_ui_check.mjs` first (the app has sim browser, metrics history chart + CSV, share link/URL params, command palette Ctrl+K).
- Add an "Export PNG" button in the toolbar/header with data-i18n label: captures the main simulation canvas via `canvas.toBlob` (or `toDataURL` fallback) and downloads `aether-<sim>.png`; show brief non-pulsing status text if download starts/fails. Also add a keyboard shortcut for it if straightforward (e.g., "P") and document it in `HELP_SHORTCUTS`/shortcuts UI_STRINGS (keep keys identical en/vi, >=12 shortcuts total).
- Accessibility polish: ensure all icon-only/action buttons have aria-label or title, modal/palette has proper aria attributes, focus-visible outlines exist for buttons/inputs/canvas, canvas has role="img" and aria-label, and color contrast stays readable. Do not change existing visual style tokens drastically. Impeccable rules: font-size >= 11px, padding >= 8px in bordered/colored boxes, no side-tab accent borders, no accent border on rounded cards, no nested cards, no pulsing status dot, no violet/lavender, no gradient text, no glass blur, no emoji.
- Add new UI strings in `web/i18n_ui.js` in BOTH en and vi with identical keys.
- In `web/sw.js`: bump CACHE version string by one and keep ASSETS accurate.
Do not run node; write carefully. Finish after edits.""",
  },
  {
    "id": "tests_i18n_logic",
    "file": "tests/i18n_logic.mjs",
    "role": "Test: i18n logic in Node",
    "prompt": """Create a new Node ESM test `tests/i18n_logic.mjs` (zero external deps, uses `node:assert/strict`) that exercises `web/i18n.js` and `web/i18n_ui.js` logic directly. Read those files first; note `i18n.js` may reference `window`/`localStorage`/`document` at import time — if so, provide minimal global stubs (globalThis.localStorage = {getItem:()=>null,setItem:()=>{}}, globalThis.window = {location:{search:""}}, globalThis.document = {documentElement:{lang:""}}) BEFORE dynamic `await import('../web/i18n.js')`. Test: default language is 'vi'; t() returns Vietnamese and English strings for several known UI keys; translateMetric translates metric names for both languages; getSimText/getSimSearchHaystack returns entries for all sims exported from i18n (at least slime_mold, lorenz, fpu_chain, quantum_walk); toggleLang switches vi<->en and updates documentElement.lang; SIM_TRANSLATIONS entries have required keys (name_vi, explain_vi, explain_en) for a sample and count >= 89. Use only files that exist. After writing, you MAY run `node tests/i18n_logic.mjs` once and fix issues until it exits 0; then finish with the final file content. No cargo/git commands.""",
  },
  {
    "id": "docs_comparison_index",
    "file": "docs/so-sanh/README.md",
    "role": "Docs: comparison index",
    "prompt": """Create ONLY `docs/so-sanh/README.md` (~50-80 lines Vietnamese with full diacritics). Inspect files in `docs/so-sanh/` on disk and link them (co-hoc-hon-loan-vi.md, song-luong-tu-vi.md, chat-long-dien-tu-vi.md, thong-ke-sinh-hoc-thien-van-vi.md) with a short summary of what each covers and which simulations each compares; include a compact overview table (nhóm mô phỏng, số lượng, file). Link docs/huong-dan-vi.md, docs/simulations.md, docs/chuyen-sau/README.md. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "docs_synthesis_essay",
    "file": "docs/chuyen-sau/tong-ket-phuong-phap-luan-vi.md",
    "role": "Deep dive VI: modeling synthesis",
    "prompt": """Create ONLY `docs/chuyen-sau/tong-ket-phuong-phap-luan-vi.md` (~140-180 lines Vietnamese with full diacritics). Read `docs/chuyen-sau/README.md`, `docs/phuong-phap-so-vi.md`, `docs/slime-mold-vi.md`, `crates/aether-core/tests/physics_validation.rs` (skim) and `crates/aether-core/src/engine/mod.rs` (skim). Write a synthesis essay on computational modeling methodology using Aether's 89 simulations as case studies: choosing discrete vs continuum vs agent-based models, conservation laws & invariants as validation tools, stability/CFL/substepping, determinism & RNG, emergent phenomena (Physarum, Ising, BZ, Turing), model limitations and how validation tests encode physical claims, plus a checklist for designing a new simulation. Accurate, thoughtful, grounded in actual repo methods. Write ONE file then finish.""",
  },
  {
    "id": "docs_showcase_vi",
    "file": "docs/gioi-thieu-du-an-vi.md",
    "role": "Docs: Vietnamese project showcase",
    "prompt": """Create ONLY `docs/gioi-thieu-du-an-vi.md` (~120-160 lines Vietnamese with full diacritics). Read `README.vi.md`, `docs/simulations.md` (skim), `docs/slime-mold-vi.md` (skim), `docs/huong-dan-vi.md` (skim), `docs/phuong-phap-so-vi.md` (skim). Write a polished showcase/portfolio introduction to Aether: what it is (zero-dependency Rust core + WebAssembly + Canvas2D studio), 89 simulations across categories, bilingual VI/EN UI with phenomenon explanations, the accurate 4-mode Physarum polycephalum model, UI features (metrics history chart + CSV, share links, command palette, PNG export), architecture, validation/testing rigor, docs ecosystem, and quick-start links. Accurate to actual repo state; no exaggerated claims (no fake benchmark numbers). Write ONE file then finish.""",
  },
  {
    "id": "docs_showcase_en",
    "file": "docs/project-showcase.md",
    "role": "Docs: English project showcase",
    "prompt": """Create ONLY `docs/project-showcase.md` (~90-125 lines English). Read `README.md`, `docs/simulations.md` (skim), `docs/slime-mold.md` (skim), `docs/user-guide.md` (skim), `docs/numerical-methods.md` (skim). Write a polished English showcase/portfolio introduction to Aether: zero-dependency Rust core + WebAssembly + Canvas2D studio, 89 simulations, bilingual VI/EN UI with phenomenon explanations, accurate 4-mode Physarum polycephalum model, UI features (metrics history chart + CSV, share links, command palette, PNG export), architecture, validation/testing rigor, docs ecosystem, quick-start links. Accurate; no fabricated benchmark numbers. Write ONE file then finish.""",
  },
  {
    "id": "slime_mold_protocols_vi",
    "file": "docs/slime-mold-experiments-vi.md",
    "role": "Docs: slime mold protocols VI",
    "prompt": """Create ONLY `docs/slime-mold-experiments-vi.md` (~120-170 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/slime_mold.rs` and `docs/slime-mold-vi.md` and `docs/slime-mold-lab-vi.md`. Write 8-10 structured experimental protocols for the `slime_mold` simulation covering all 4 modes (foraging/Jones PTS, maze/Tero-Nakagaki conductance, streaming/Kuramoto phase sync, memory/habituation/anticipation): each protocol has objective, exact preset, control settings, steps, metrics to record (Active Veins, Path Length, Mean Flow, Sync Order, Habituation, Anticipation, Flow Reversal, etc. — use real names), expected observations, analysis questions, and biological interpretation. Accurate to code; no invented presets/metrics. Write ONE file then finish.""",
  },
  {
    "id": "slime_mold_protocols_en",
    "file": "docs/slime-mold-experiments.md",
    "role": "Docs: slime mold protocols EN",
    "prompt": """Create ONLY `docs/slime-mold-experiments.md` (~95-135 lines English). Read `crates/aether-core/src/sims/slime_mold.rs`, `docs/slime-mold.md`, `docs/slime-mold-lab.md`. Write 8-10 structured experimental protocols for the `slime_mold` simulation covering all 4 modes (foraging/Jones PTS, maze/Tero-Nakagaki conductance, streaming/Kuramoto phase sync, memory/habituation/anticipation): objective, exact preset, control settings, steps, metrics to record (real metric names from code), expected observations, analysis questions, biological interpretation. Accurate; no invented presets/metrics. Write ONE file then finish.""",
  },
  {
    "id": "physics_intuition_vi",
    "file": "docs/truc-giac-vat-ly-vi.md",
    "role": "Docs: physics intuition VI",
    "prompt": """Create ONLY `docs/truc-giac-vat-ly-vi.md` (~140-180 lines Vietnamese with full diacritics). Read `docs/simulations.md` and skim a few sims (lorenz, double_pendulum, wave, fluid, ising, slime_mold, quantum, quantum_walk, fpu_chain, rayleigh_benard, orbital_resonance, maxwell_2d). Write ~25-30 short "aha" intuition pieces connecting everyday phenomena/analogies to exact Aether simulations with a concrete preset/metric to observe (e.g., why chaos is predictable short-term, why interference isn't particles colliding, why entropy increases, why slime mold finds shortest paths without a brain, why quantum walk spreads ballistically, why FPU energy returns, why convection cells appear, why heavy fluid forms mushrooms). Accurate and engaging; no invented presets. Write ONE file then finish.""",
  },
  {
    "id": "glossary_quiz_vi",
    "file": "docs/trac-nghiem-thuat-ngu-vi.md",
    "role": "Docs: concept quiz VI",
    "prompt": """Create ONLY `docs/trac-nghiem-thuat-ngu-vi.md` (~110-150 lines Vietnamese with full diacritics). Read `docs/thuat-ngu-vi.md` and `docs/simulations.md`. Write 40 multiple-choice conceptual questions across domains (mechanics/chaos, waves/optics, quantum, fluids/thermo, EM/plasma, statistical/materials, biology/complex systems including Physarum, astronomy, numerical methods & new sims), each with 4 options (A-D) and an answer key section at the end with 1-line explanations. Accurate physics. Write ONE file then finish.""",
  },
  {
    "id": "test_sim_invariants",
    "file": "crates/aether-core/tests/sim_invariants.rs",
    "role": "Test: sim invariants across all sims",
    "prompt": """Create a new integration test `crates/aether-core/tests/sim_invariants.rs` using only public `aether_core` APIs. Read `crates/aether-core/src/engine/mod.rs`, `crates/aether-core/src/sims/mod.rs`, and `crates/aether-core/tests/property_fuzz.rs` for API usage. Test for EVERY sim from `all_meta()` / `create_sim`:
1) create at 320x240 with seed 42, apply every preset from meta.presets (if none, skip), step 3 times at dt=1/60, call metrics() and primary_metric(); assert all metric strings are finite (no "NaN"/"inf") and primary metric (if Some) finite.
2) call render_field into a 64x48 RGBA buffer OR render_drawlist into DrawList (call whichever the sim supports / both and check returned bool is true when supported — inspect trait defaults in engine/mod.rs; handle false gracefully if unsupported by that sim, but assert if true buffers are finite/non-empty).
3) iterate meta.controls: for Range set min, max, and midpoint via set_param; for Select set each option value; for Toggle set true/false; for Button skip; assert no panic and subsequent step + metrics remain finite.
4) pointer events Down/Move/Up/Wheel at (160,120) do not panic and metrics stay finite.
Write compile-clean Rust following existing test style; keep runtime reasonable (<20s). Do not run cargo; finish after writing.""",
  },
  {
    "id": "guided_tour_vi_en",
    "file": "docs/hanh-trinh-kham-pha-vi.md, docs/guided-tour.md",
    "role": "Docs: guided tour VI/EN",
    "prompt": """Create two files:
- `docs/hanh-trinh-kham-pha-vi.md` (~130-170 lines Vietnamese with full diacritics)
- `docs/guided-tour.md` (~95-135 lines English)
A curated 12-stop guided tour for a first-time user: for each stop (e.g., 1. double_pendulum chaos, 2. lorenz attractor, 3. slime_mold foraging/maze/streaming, 4. ising phase transition, 5. rayleigh_benard convection, 6. maxwell_2d double slit, 7. quantum_walk ballistic spreading, 8. fpu_chain recurrence, 9. orbital_resonance Kirkwood gaps, 10. gpe soliton/vortex, 11. turing patterns, 12. rayleigh_taylor mushroom) give: what to open (sim + preset), 3-4 UI steps (controls/metrics/view), what to notice, why it matters, and link to deeper doc. Verify preset names/metrics against sim files (read quickly). Accurate; no fabricated presets. Write both files then finish.""",
  },
]

TASKS = TASKS[4:]

TASKS = TASKS[4:]

TASKS = TASKS[2:]

TASKS = TASKS[:1]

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
print(f"Completed {len(results)} Wave 39 tasks.")
