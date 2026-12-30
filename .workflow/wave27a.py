phase("Wave 27a — English deep-dive docs batch 1 (36 sims, 6 docs per agent)")

GROUPS = [
    ["orbital3d", "electrostatic", "sph", "physarum", "lenia", "blackhole"],
    ["traffic", "epidemic", "galton", "hard_disks", "erosion", "billiards"],
    ["chladni", "raymarch3d", "falling_sand", "wildfire", "celauto", "chaos_map"],
    ["vortex", "soliton", "em_wave", "hydrogen", "brownian", "crystal_growth"],
    ["seismic", "rigid_body", "percolation", "gpe", "elastic_beam", "magnetic_pendulum"],
    ["spin_wave", "mhd", "fourier_optics", "molecular_dynamics", "plasma_pic", "quasicrystal"],
]

TASKS = []
for gi, grp in enumerate(GROUPS):
    files = ", ".join(f"docs/sims-en/{sid}.md" for sid in grp)
    lines = []
    for sid in grp:
        lines.append(f"""### {sid}
Read `crates/aether-core/src/sims/{sid}.rs` (META, CONTROLS, PRESETS, algorithm, metrics). Write `docs/sims-en/{sid}.md` (~55-80 lines English, textbook quality) with: (1) What you see on screen; (2) Physical/mathematical mechanism matching the code (equation from META, algorithm, key parameters); (3) Controls table (every control key, meaning, range, default) and presets (every preset id + description); (4) Metrics and how to read; (5) 2-3 guided experiments (specific preset/params, what to observe, question); (6) Short model limitations. Accurate to code; no fabrication. Process ONE sim at a time: read file -> immediately write_file -> next.""")
    TASKS.append({
        "id": f"en_docs_batch_{gi+1}",
        "file": files,
        "role": f"EN sim docs batch {gi+1}",
        "prompt": "Create ONLY these files (do NOT touch others):\n" + "\n".join(lines) + "\nAfter writing all 6 files, call finish immediately. Do NOT run cargo/node/git.",
    })

async def run_task(t):
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{t["file"]}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Work efficiently, write the files, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.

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
print(f"Completed {len(results)} Wave 27a tasks.")
