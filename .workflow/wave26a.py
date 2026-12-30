phase("Wave 26a — English deep-dive docs for 16 classic simulations (docs/sims-en/*.md)")

SIMS = ["nbody", "fluid", "wave", "pendulum", "lorenz", "reaction", "plasma", "fractal", "quantum", "ising", "sandpile", "cloth", "boids", "kuramoto", "rayoptics", "dla"]

TASKS = [
  {
    "id": f"en_doc_{sid}",
    "file": f"docs/sims-en/{sid}.md",
    "role": f"Simulation doc (EN): {sid}",
    "prompt": f"""Create ONLY `docs/sims-en/{sid}.md` (~60-95 lines English, textbook quality). Read `crates/aether-core/src/sims/{sid}.rs` (META, CONTROLS, PRESETS, core algorithm, metrics). Write: (1) What you see on screen; (2) Physical/mathematical mechanism matching the code (equation from META, algorithm, key parameters); (3) Controls table (every control key, meaning, range, default) and presets (every preset id + description); (4) Metrics and how to read them; (5) 2-3 guided experiments (specific preset/params, what to observe, question); (6) Short model limitations. Accurate to code; no fabrication. Write ONE write_file then finish."""
  }
  for sid in SIMS
]

async def run_task(t):
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{t["file"]}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.

{t["prompt"]}

When finished, call `finish` with an object: `{{"files": ["..."], "summary": "...", "notes": "..."}}`."""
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
print(f"Completed {len(results)} Wave 26a tasks.")
