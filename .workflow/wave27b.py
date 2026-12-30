phase("Wave 27b — English deep-dive docs batch 2 (31 sims + index, 6 tasks)")

GROUPS = [
    ["airfoil", "shock_tube", "heat_flow", "stochastic_resonance", "grav_wave", "cahn_hilliard"],
    ["sine_gordon", "bloch", "ocean_wave", "porous_flow", "heat_engine", "relativity"],
    ["spiral_galaxy", "phyllotaxis", "phonon_lattice", "precession", "slime_mold", "double_pendulum"],
    ["bz_reaction", "kelvin_helmholtz", "turing", "hopfield", "rayleigh_benard", "ising_3d"],
    ["lotka_volterra", "chua_circuit", "coupled_pendulums", "izhikevich_network", "three_body", "fitzhugh_nagumo"],
    ["mandelbulb"],
]

TASKS = []
for gi, grp in enumerate(GROUPS):
    files = ", ".join(f"docs/sims-en/{sid}.md" for sid in grp)
    lines = []
    for sid in grp:
        lines.append(f"""### {sid}
Read `crates/aether-core/src/sims/{sid}.rs` (META, CONTROLS, PRESETS, algorithm, metrics). Write `docs/sims-en/{sid}.md` (~55-80 lines English, textbook quality) with: (1) What you see on screen; (2) Physical/mathematical mechanism matching the code (equation from META, algorithm, key parameters); (3) Controls table (every control key, meaning, range, default) and presets (every preset id + description); (4) Metrics and how to read; (5) 2-3 guided experiments (specific preset/params, what to observe, question); (6) Short model limitations. Accurate to code; no fabrication. Process ONE sim at a time: read file -> immediately write_file -> next.""")
    if gi == 5:
        lines.append("""### index
After mandelbulb, write `docs/sims-en/README.md` (~40-60 lines English) indexing ALL English simulation docs in `docs/sims-en/` grouped by category (read `crates/aether-core/src/sims/mod.rs` or list `docs/sims-en/` files) with one-line description per sim.""")
        files += ", docs/sims-en/README.md"
    TASKS.append({
        "id": f"en_docs_batch2_{gi+1}",
        "file": files,
        "role": f"EN sim docs batch2 {gi+1}",
        "prompt": "Create ONLY these files (do NOT touch others):\n" + "\n".join(lines) + "\nAfter writing all files, call finish immediately. Do NOT run cargo/node/git.",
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
print(f"Completed {len(results)} Wave 27b tasks.")
