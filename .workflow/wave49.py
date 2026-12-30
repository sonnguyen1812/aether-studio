phase("Wave 49 — Lessons learned, lab report template, concept maps VI/EN")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "lessons_learned_vi",
    "file": "docs/bai-hoc-rut-ra-vi.md",
    "role": "Docs: lessons learned VI",
    "prompt": """Create ONLY `docs/bai-hoc-rut-ra-vi.md` (~75-105 lines Vietnamese with full diacritics). Read `docs/chuyen-sau/tong-ket-phuong-phap-luan-vi.md`, `docs/slime-mold-model-review.md` (skim), `docs/nhat-ky-phat-trien-vi.md`. Write concise lessons learned from building Aether: physics first, validation tests encode claims, numerical stability/guards, bilingual UX and explanations, model fidelity vs performance, documentation as part of product. Grounded in actual repo experience. Write ONE file then finish.""",
  },
  {
    "id": "lab_report_template_vi",
    "file": "docs/mau-bao-cao-thi-nghiem-vi.md",
    "role": "Docs: lab report template VI",
    "prompt": """Create ONLY `docs/mau-bao-cao-thi-nghiem-vi.md` (~65-95 lines Vietnamese with full diacritics). Read `docs/so-tay-thi-nghiem-vi.md`, `docs/xuat-du-lieu-va-bao-cao-vi.md`. Write a reusable lab report template for Aether experiments (objective, simulation/preset/parameters, procedure, recorded metrics/CSV/PNG, observations, error/numerical considerations, physics explanation, conclusion, references) with a short filled example. Accurate to UI/export features. Write ONE file then finish.""",
  },
  {
    "id": "concept_map_vi",
    "file": "docs/ban-do-khai-niem-vi.md",
    "role": "Docs: concept map VI",
    "prompt": """Create ONLY `docs/ban-do-khai-niem-vi.md` (~85-120 lines Vietnamese with full diacritics). Read `docs/simulations.md` and `docs/so-sanh/README.md`. Write a concept map (text/markdown tree + cross-links) connecting all 89 Aether simulations by shared physics/math ideas: waves & PDEs, nonlinear dynamics & chaos, conservation laws, fields & potentials, statistical ensembles & phase transitions, reaction-diffusion & emergence, networks & agents, numerical integrators. Include links to sim ids and comparison docs. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "concept_map_en",
    "file": "docs/concept-map.md",
    "role": "Docs: concept map EN",
    "prompt": """Create ONLY `docs/concept-map.md` (~65-95 lines English). Read `docs/simulations.md` and `docs/documentation-index.md` (skim). Write a concept map (markdown tree + cross-links) connecting Aether's 89 simulations by shared physics/math ideas: waves & PDEs, nonlinear dynamics, conservation laws, fields, statistical mechanics, reaction-diffusion/emergence, networks/agents, numerical methods. Include sim ids and doc links. Accurate. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 49 tasks.")
