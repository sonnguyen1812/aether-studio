phase("Wave 34b (12/12) — English question & exercise banks per topic (docs/exercises-en/*.md)")

TOPICS = [
    ("mechanics", "Mechanics & oscillations", "pendulum, double_pendulum, coupled_pendulums, magnetic_pendulum, cloth, elastic_beam, rigid_body, billiards, galton, three_body"),
    ("chaos", "Chaos & nonlinear dynamics", "lorenz, double_pendulum, chua_circuit, rossler_attractor, chaos_map, magnetic_pendulum"),
    ("waves_optics", "Waves & optics", "wave, soliton, em_wave, maxwell_2d, ocean_wave, chladni, fourier_optics, rayoptics, sine_gordon, seismic"),
    ("quantum", "Quantum physics", "quantum, hydrogen, bloch, gpe, spin_wave, quasicrystal"),
    ("fluids_thermo", "Fluids & thermodynamics", "fluid, sph, rayleigh_benard, kelvin_helmholtz, rayleigh_taylor, airfoil, porous_flow, shock_tube, heat_flow, heat_engine"),
    ("electromagnetism", "Electromagnetism & plasma", "electrostatic, plasma, plasma_pic, mhd, maxwell_2d, em_wave, spin_wave, magnetic_pendulum"),
    ("statistical", "Statistical physics & materials", "ising, ising_3d, sandpile, percolation, hard_disks, brownian, molecular_dynamics, cahn_hilliard, crystal_growth, quasicrystal"),
    ("biology", "Biology & complex systems", "slime_mold, physarum, boids, reaction, bz_reaction, turing, epidemic, wildfire, celauto, lenia, hopfield, lotka_volterra, izhikevich_network, fitzhugh_nagumo, traffic, kuramoto"),
    ("astronomy", "Astronomy & gravity", "nbody, orbital3d, three_body, orbital_resonance, spiral_galaxy, blackhole, precession, grav_wave, relativity"),
    ("applied_math", "Applied mathematics in simulation", "fractal, mandelbulb, phyllotaxis, galton, chaos_map, vortex, soliton, bloch, quantum, lenia"),
]

TASKS = [
  {
    "id": f"exercise_en_{slug}",
    "file": f"docs/exercises-en/{slug}.md",
    "role": f"Exercises EN: {slug}",
    "prompt": f"""Create ONLY `docs/exercises-en/{slug}.md` (~95-140 lines English). Topic: {title}. Related simulations: {sims}. Quickly read META/CONTROLS/PRESETS of the main sims in `crates/aether-core/src/sims/<id>.rs` so questions use real presets/parameters. Write 10-12 questions & exercises with worked answers/hints in 3 tiers (Conceptual, Applied on Aether with specific preset/parameters and expected observation, Advanced/extension). Each item: question, UI steps (preset name, metric to read), concise answer explaining the physical mechanism. Accurate, no fabricated presets. Write ONE write_file then finish."""
  }
  for slug, title, sims in TOPICS
] + [
  {
    "id": "exercises_en_index",
    "file": "docs/exercises-en/README.md",
    "role": "Exercises index (EN)",
    "prompt": """Create ONLY `docs/exercises-en/README.md` (~45-70 lines English). List files in `docs/exercises-en/` (mechanics.md, chaos.md, waves_optics.md, quantum.md, fluids_thermo.md, electromagnetism.md, statistical.md, biology.md, astronomy.md, applied_math.md — check actual files) with links, topics, related sims, and how students/teachers can use them. Link docs/user-guide.md, docs/tutorials-en/README.md, docs/sims-en/README.md. Accurate. Write ONE write_file then finish."""
  },
  {
    "id": "exercises_en_slime_mold",
    "file": "docs/exercises-en/slime_mold.md",
    "role": "Slime mold exercises (EN)",
    "prompt": """Create ONLY `docs/exercises-en/slime_mold.md` (~95-140 lines English). Read `crates/aether-core/src/sims/slime_mold.rs` and `docs/slime-mold.md`. Write 10-12 in-depth exercises on Physarum polycephalum: biology (chemotaxis, shuttle streaming, memory/habituation), Jones 2010 PTS, Tero–Nakagaki solver (Poiseuille, Kirchhoff, dD/dt), hands-on UI tasks reading Active Veins/Path Length/Mean Flow/Sync Order/Habituation/Anticipation/Flow Reversal, open questions & experiment design. Include answers/hints. Accurate. Write ONE write_file then finish."""
  },
]

TASKS = TASKS[11:]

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
print(f"Completed {len(results)} Wave 34 tasks.")
