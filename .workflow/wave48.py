phase("Wave 48 — 30-day self-study plan (VI) + English physics puzzles")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "plan_30_days_vi",
    "file": "docs/lo-trinh-30-ngay-vi.md",
    "role": "Docs: 30-day study plan VI",
    "prompt": """Create ONLY `docs/lo-trinh-30-ngay-vi.md` (~100-140 lines Vietnamese with full diacritics). Read `docs/lo-trinh-hoc-tap-vi.md`, `docs/guided-tour.md`, `docs/simulations.md` (skim). Write a day-by-day 30-day self-study plan (grouped by week/day): each day lists 1-2 sims/presets to explore, a tutorial or exercise to do, a metric to record, and a 1-line reflection goal. Cover all major domains + slime mold + newest sims (fpu_chain, quantum_walk, maxwell_2d, orbital_resonance, rayleigh_taylor, izhikevich_network). Accurate to sims/presets. Write ONE file then finish.""",
  },
  {
    "id": "puzzles_en",
    "file": "docs/physics-puzzles.md",
    "role": "Docs: physics puzzles EN",
    "prompt": """Create ONLY `docs/physics-puzzles.md` (~70-95 lines English). Read `docs/simulations.md` and skim a few sims. Write 15 physics puzzles/paradoxes with answers and the Aether sim/preset to test each (FPU recurrence, quantum walk, slime mold shortest path, Maxwell interference, soliton collision, double pendulum chaos, convection cells, etc.). Accurate physics; real presets. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 48 tasks.")
