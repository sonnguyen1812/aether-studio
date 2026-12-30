phase("Wave 54 — Quick revision sheet, screenshot/export tips, quick glossaries, teacher tips EN, data presentation tips")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "quick_revision_vi",
    "file": "docs/on-tap-nhanh-vi.md",
    "role": "Docs: quick revision VI",
    "prompt": """Create ONLY `docs/on-tap-nhanh-vi.md` (~45-65 lines Vietnamese with full diacritics). Read `docs/cong-thuc-vat-ly-vi.md` (skim) and `docs/simulations.md` (skim). Write a one-page quick revision sheet: 20 bullet must-know facts/formulas/metrics across domains with the sim to open for each. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "export_tips_vi",
    "file": "docs/meo-xuat-hinh-va-csv-vi.md",
    "role": "Docs: export tips VI",
    "prompt": """Create ONLY `docs/meo-xuat-hinh-va-csv-vi.md` (~40-60 lines Vietnamese with full diacritics). Read `web/app.js` (export PNG/CSV/share functions) and `docs/xuat-du-lieu-va-bao-cao-vi.md` (skim). Write short practical tips for taking clean PNG screenshots, exporting metrics CSV, sharing links, and citing results in reports. Accurate to UI. Write ONE file then finish.""",
  },
  {
    "id": "quick_terms_vi",
    "file": "docs/tu-dien-nhanh-vi.md",
    "role": "Docs: quick glossary VI",
    "prompt": """Create ONLY `docs/tu-dien-nhanh-vi.md` (~50-75 lines Vietnamese with full diacritics). Read `docs/thuat-ngu-vi.md` (skim). Write 30 essential one-line Vietnamese definitions of the most important terms (chaos, Lyapunov, attractor, CFL, Verlet, RK4, FDTD, SOR, Metropolis, Ising, Turing pattern, Kuramoto, PTS, conductance, habituation, anticipation, quantum walk, ballistic, decoherence, FPU recurrence, Rayleigh-Benard, Rayleigh-Taylor, Kirkwood gap, soliton, etc.). Accurate. Write ONE file then finish.""",
  },
  {
    "id": "quick_glossary_en",
    "file": "docs/quick-glossary.md",
    "role": "Docs: quick glossary EN",
    "prompt": """Create ONLY `docs/quick-glossary.md` (~35-55 lines English). Read `docs/glossary.md` (skim). Write 30 essential one-line English definitions of the most important Aether concepts (chaos, Lyapunov, attractor, CFL, Verlet, RK4, FDTD, SOR, Metropolis, Ising, Turing pattern, Kuramoto, PTS, conductance, habituation, anticipation, quantum walk, ballistic, decoherence, FPU recurrence, Rayleigh-Benard, Rayleigh-Taylor, Kirkwood gap, soliton, etc.). Accurate. Write ONE file then finish.""",
  },
  {
    "id": "teacher_tips_en",
    "file": "docs/teacher-tips.md",
    "role": "Docs: teacher tips EN",
    "prompt": """Create ONLY `docs/teacher-tips.md` (~45-65 lines English). Read `docs/teaching-guide.md`, `docs/syllabus.md` (skim). Write concise practical tips for instructors using Aether in class: 5-minute pre-class setup, pair/group activities, prediction-first teaching, using presets for controlled comparisons, assessment ideas, accessibility/language toggle, and common student misconceptions to address. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "data_presentation_vi",
    "file": "docs/meo-trinh-bay-du-lieu-vi.md",
    "role": "Docs: data presentation tips VI",
    "prompt": """Create ONLY `docs/meo-trinh-bay-du-lieu-vi.md` (~45-65 lines Vietnamese with full diacritics). Read `docs/xuat-du-lieu-va-bao-cao-vi.md`, `docs/reading-visuals.md` (skim). Write tips for presenting simulation results in reports/slides: choosing informative metrics, plotting metric history CSV, comparing presets fairly, describing parameter settings, avoiding misleading screenshots, and citing the model/validation. Accurate. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 54 tasks.")
