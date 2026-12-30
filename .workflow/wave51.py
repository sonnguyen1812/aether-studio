phase("Wave 51 — One-page summaries VI/EN, quick checks, code reading guide, demo/presentation scripts, UI vs CLI, __aether API reference")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "one_page_vi",
    "file": "docs/tom-tat-mot-trang-vi.md",
    "role": "Docs: one-page summary VI",
    "prompt": """Create ONLY `docs/tom-tat-mot-trang-vi.md` (~55-80 lines Vietnamese with full diacritics). Read `README.vi.md`, `docs/tong-ket-du-an-vi.md` (skim). Write a tight one-page executive summary of Aether: what it is, 89 sims across domains, bilingual UI + explanations, accurate Physarum model, UI features, verification, how to run, key links. Accurate; concise. Write ONE file then finish.""",
  },
  {
    "id": "one_page_en",
    "file": "docs/one-page-summary.md",
    "role": "Docs: one-page summary EN",
    "prompt": """Create ONLY `docs/one-page-summary.md` (~45-70 lines English). Read `README.md`, `docs/project-showcase.md` (skim). Write a tight one-page executive summary of Aether: what it is, 89 sims, bilingual UI + explanations, Physarum model, UI features, verification, how to run, key links. Accurate; concise. Write ONE file then finish.""",
  },
  {
    "id": "quick_checks_vi",
    "file": "docs/kiem-tra-nhanh-vi.md",
    "role": "Docs: quick self-checks VI",
    "prompt": """Create ONLY `docs/kiem-tra-nhanh-vi.md` (~65-90 lines Vietnamese with full diacritics). Read `docs/simulations.md` and skim 8 sims. Write 12 rapid "predict then verify" self-check prompts (e.g., increase temperature in ising -> domains melt; raise Ra in rayleigh_benard -> rolls; increase decoherence in quantum_walk -> spread shrinks; adjust alpha/beta in fpu_chain -> mode transfer; perturb slime_mold maze -> veins prune) each with expected observation, metric to read, and sim/preset. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "read_code_guide_vi",
    "file": "docs/huong-dan-doc-ma-nguon-vi.md",
    "role": "Docs: code reading guide VI",
    "prompt": """Create ONLY `docs/huong-dan-doc-ma-nguon-vi.md` (~75-105 lines Vietnamese with full diacritics). Read `crates/aether-core/src/engine/mod.rs` (skim), `crates/aether-core/src/sims/mod.rs`, `crates/aether-core/src/sims/slime_mold.rs` (skim), `crates/aether-core/src/sims/fpu_chain.rs` (skim), `crates/aether-wasm/src/lib.rs` (skim). Write a guided tour for reading the Rust source: start at lib.rs -> engine trait -> mod.rs registration -> one sim (simple: lorenz; complex: slime_mold) -> wasm bindings -> JS glue; highlight patterns (META, CONTROLS, PRESETS, step, metrics, render_field vs render_drawlist, tests). Accurate to files. Write ONE file then finish.""",
  },
  {
    "id": "presentation_outline_vi",
    "file": "docs/thuyet-trinh-demo-vi.md",
    "role": "Docs: presentation outline VI",
    "prompt": """Create ONLY `docs/thuyet-trinh-demo-vi.md` (~70-95 lines Vietnamese with full diacritics). Read `docs/project-showcase.md` (skim), `docs/guided-tour.md`, `web/index.html` (skim). Write a 10-minute presentation/demo script for Aether: slide-by-slide outline (problem, architecture, 3 live demos: slime_mold maze/streaming, double_pendulum/lorenz chaos, quantum_walk/fpu_chain, UI features, validation, docs ecosystem), exact clicks/presets for each demo, talking points, and Q&A prep. Accurate to UI/presets. Write ONE file then finish.""",
  },
  {
    "id": "demo_script_en",
    "file": "docs/demo-script.md",
    "role": "Docs: demo script EN",
    "prompt": """Create ONLY `docs/demo-script.md` (~55-80 lines English). Read `docs/project-showcase.md` (skim), `docs/guided-tour.md`, `docs/quickstart.md`. Write a 5-minute live demo script for Aether: setup command, 3 demos with exact sim/preset clicks (slime_mold maze, double_pendulum chaos, quantum_walk ballistic), UI feature highlights (metrics chart, share link, command palette, PNG export), validation talking point, Q&A prep. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "ui_vs_cli_vi",
    "file": "docs/giao-dien-va-cli-vi.md",
    "role": "Docs: UI vs CLI guide VI",
    "prompt": """Create ONLY `docs/giao-dien-va-cli-vi.md` (~65-90 lines Vietnamese with full diacritics). Read `crates/aether-cli/src/main.rs`, `docs/cli-server-guide.md`, `docs/user-guide.md` (skim). Write a practical comparison of when to use the browser UI vs `aether-cli` vs `aether-server`: UI for exploration/visuals/metrics chart, CLI for listing/info/bench/convergence JSON, server for hosting/PWA/API (`/health`, `/api/sims`), with example workflows for each. Accurate to actual commands/flags. Write ONE file then finish.""",
  },
  {
    "id": "aether_js_api_vi",
    "file": "docs/api-javascript-aether-vi.md",
    "role": "Docs: __aether JS API reference VI",
    "prompt": """Create ONLY `docs/api-javascript-aether-vi.md` (~75-105 lines Vietnamese with full diacritics). Read `web/app.js` (search for `window.__aether` and exported API object) and `web/i18n.js` (exports). Document the JS debug/automation API `window.__aether`: every method/property actually exposed (lang, setLang, toggleLang, getExplanation, etc. — verify exact names), their signatures, return values, and examples (e.g., from browser console: switch sim, set language, read metrics). Accurate to code; do not invent methods. Write ONE file then finish.""",
  },
]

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
print(f"Completed {len(results)} Wave 51 tasks.")
