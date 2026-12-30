phase("Wave 46 — Research project ideas, QA/release checklist, critical thinking prompts")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "research_ideas_vi",
    "file": "docs/y-tuong-nghien-cuu-vi.md",
    "role": "Docs: research ideas VI",
    "prompt": """Create ONLY `docs/y-tuong-nghien-cuu-vi.md` (~90-125 lines Vietnamese with full diacritics). Read `docs/simulations.md`, `docs/slime-mold-vi.md`, `docs/chuyen-sau/README.md`. Write 10 mini research project ideas using Aether: question, simulations/presets to use, experiment design, metrics/data to collect (CSV export), analysis approach, expected outcome/difficulty. Include slime mold maze/streaming, FPU recurrence, quantum walk decoherence, Ising scaling, Rayleigh-Benard onset, orbital resonances, Turing patterns, Izhikevich sync, Maxwell interference. Accurate to sims; no fabricated presets. Write ONE file then finish.""",
  },
  {
    "id": "qa_checklist_vi",
    "file": "docs/danh-sach-kiem-tra-phat-hanh-vi.md",
    "role": "Docs: QA checklist VI",
    "prompt": """Create ONLY `docs/danh-sach-kiem-tra-phat-hanh-vi.md` (~75-105 lines Vietnamese with full diacritics). Read `tools/check-all.ps1`, `docs/testing.md`, `docs/testing`/`docs/kiem-thu-vi.md`, `tests/wasm_abi.mjs`, `tests/i18n_check.mjs`, `tests/i18n_logic.mjs`, `tests/static_ui_check.mjs`. Write a release QA checklist for Aether: build WASM, cargo tests, node checks, server /health + /api/sims, UI smoke checks (Vietnamese/English toggle, metrics chart, share links, palette, PNG export), docs link sanity, cache version bump, commit hygiene. Accurate to repo scripts/checks. Write ONE file then finish.""",
  },
  {
    "id": "critical_thinking_en",
    "file": "docs/critical-thinking-prompts.md",
    "role": "Docs: critical thinking prompts EN",
    "prompt": """Create ONLY `docs/critical-thinking-prompts.md` (~75-100 lines English). Read `docs/simulations.md`, `docs/slime-mold-model-review.md` (skim). Write 15 discussion/critical-thinking prompts about computational modeling: What assumptions does a model hide? When does a visualization mislead? How do numerical choices change conclusions? How would you validate against experiment? How do deterministic chaos, randomness and emergence differ? Ground each prompt in a specific Aether sim/preset. Accurate. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 46 tasks.")
