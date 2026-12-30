phase("Wave 50 — EN concept quiz, group study guide VI, exam review outline VI")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "concept_quiz_en",
    "file": "docs/physics-quiz.md",
    "role": "Docs: EN concept quiz",
    "prompt": """Create ONLY `docs/physics-quiz.md` (~75-105 lines English). Read `docs/glossary.md` and `docs/simulations.md`. Write 40 multiple-choice conceptual questions across all domains (mechanics/chaos, waves/optics, quantum, fluids/thermo, EM/plasma, statistical/materials, biology/Physarum, astronomy, numerical methods & newest sims) with answer key and 1-line explanations. Accurate physics. Write ONE file then finish.""",
  },
  {
    "id": "group_study_vi",
    "file": "docs/huong-dan-hoc-nhom-vi.md",
    "role": "Docs: group study guide VI",
    "prompt": """Create ONLY `docs/huong-dan-hoc-nhom-vi.md` (~75-100 lines Vietnamese with full diacritics). Read `docs/teaching-guide.md` (skim), `docs/lo-trinh-hoc-tap-vi.md`, `docs/so-tay-thi-nghiem-vi.md` (skim). Write a guide for 2-4 person study groups using Aether: session format (predict -> run -> measure -> explain -> reflect), role rotation (facilitator/recorder/skeptic/presenter), 6 ready-to-run 45-minute group activities with sims/presets, and how to use share links/CSV/notebook for collaboration. Accurate to UI/features. Write ONE file then finish.""",
  },
  {
    "id": "exam_review_outline_vi",
    "file": "docs/de-cuong-on-tap-vi.md",
    "role": "Docs: exam review outline VI",
    "prompt": """Create ONLY `docs/de-cuong-on-tap-vi.md` (~80-110 lines Vietnamese with full diacritics). Read `docs/de-thi-mau-vi.md` (skim), `docs/bai-tap-vi/README.md`, `docs/simulations.md`. Write a concise exam review outline: key concepts/formulas per domain, must-know sims/presets/metrics, common pitfalls, 5 quick self-test questions with answers, and a 3-day revision plan linking to exercises and sample exams. Accurate. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 50 tasks.")
