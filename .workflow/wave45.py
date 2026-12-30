phase("Wave 45 — Simulation stories, physics cheatsheet EN, dataset/export guide VI")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "sim_stories_vi",
    "file": "docs/cau-chuyen-mo-phong-vi.md",
    "role": "Docs: simulation stories VI",
    "prompt": """Create ONLY `docs/cau-chuyen-mo-phong-vi.md` (~90-125 lines Vietnamese with full diacritics). Read `docs/simulations.md` and skim sims (slime_mold, lorenz, fpu_chain, quantum_walk, ising, orbital_resonance, rayleigh_taylor). Write 6 short engaging narratives (150-200 words each in Vietnamese) explaining what is happening inside a simulation as if telling a story, each ending with a concrete preset to open in Aether and what to look for. Accurate physics; real preset names. Write ONE file then finish.""",
  },
  {
    "id": "physics_cheatsheet_en",
    "file": "docs/physics-cheatsheet.md",
    "role": "Docs: physics cheatsheet EN",
    "prompt": """Create ONLY `docs/physics-cheatsheet.md` (~85-115 lines English). Read `docs/simulations.md` and skim sims across domains. Write a concise one-page reference of the core equations/parameters/metrics used across Aether's domains (mechanics/chaos, waves/optics, quantum, fluids/thermo, EM/plasma, statistical/materials, biology/complex, astronomy) plus how to interpret common metrics. Accurate to code; compact tables/bullets. Write ONE file then finish.""",
  },
  {
    "id": "export_data_guide_vi",
    "file": "docs/xuat-du-lieu-va-bao-cao-vi.md",
    "role": "Docs: data export guide VI",
    "prompt": """Create ONLY `docs/xuat-du-lieu-va-bao-cao-vi.md` (~80-110 lines Vietnamese with full diacritics). Read `web/app.js` (export/import state, metrics CSV, PNG export, share URL), `docs/data-formats.md`, `docs/user-guide.md` (skim). Write a practical guide for students/researchers on exporting data from Aether: metrics history CSV, screenshot PNG, state JSON export/import, shareable URLs, notebook feature, and how to analyze CSV in a spreadsheet/Python. Accurate to actual UI/features; no invented buttons. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 45 tasks.")
