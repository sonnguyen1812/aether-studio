phase("Wave 32 — English thematic tutorials (docs/tutorials-en/*.md) + quick-reference cheatsheets EN/VI")

TOPICS = [
    ("slime_mold", "Physarum polycephalum slime mold", "slime_mold & physarum: step-by-step guide through the 4 behavior modes (foraging, maze, streaming, memory), 5 difficulty levels, observation exercises, pointer food/repellent tips, link docs/slime-mold.md & docs/slime-mold-lab.md"),
    ("chaos", "Chaos & strange attractors", "chaos simulations (lorenz, double_pendulum, chua_circuit, rossler_attractor, chaos_map): reading strange attractors, sensitive dependence, Lyapunov exponents, experiments"),
    ("quantum_waves", "Waves & quantum mechanics", "waves and quantum (wave, soliton, em_wave, maxwell_2d, quantum, hydrogen, bloch, sine_gordon, chladni, ocean_wave, fourier_optics): interference, diffraction, solitons, wave packets, atomic orbitals, experiments"),
    ("fluids", "Fluids & aerodynamics", "fluids (fluid, sph, rayleigh_benard, kelvin_helmholtz, rayleigh_taylor, airfoil, porous_flow, shock_tube, heat_flow, heat_engine): flow, instabilities, convection, lift, experiments"),
    ("biology_emergence", "Biology & self-organization", "biology/self-organization (slime_mold, physarum, boids, reaction, bz_reaction, turing, epidemic, crystal_growth, wildfire, celauto, falling_sand): emergent patterns, chemotaxis, flocking, Turing patterns, experiments"),
    ("astronomy", "Astronomy & relativity", "astronomy/cosmology (nbody, orbital3d, three_body, orbital_resonance, spiral_galaxy, blackhole, precession, grav_wave, relativity): orbits, resonances, spiral galaxies, black holes, precession, gravitational waves, experiments"),
    ("materials_stats", "Materials & statistical physics", "materials/statistical (ising, ising_3d, sandpile, percolation, hard_disks, brownian, molecular_dynamics, cahn_hilliard, quasicrystal, galton, elastic_beam, rigid_body): phase transitions, phase separation, crystals, diffusion, experiments"),
    ("fields_optics", "Fields & optics", "fields/electromagnetism/optics (electrostatic, plasma, plasma_pic, mhd, rayoptics, fourier_optics, spin_wave, seismic, magnetic_pendulum): electric fields, plasma, MHD, ray optics, Fourier diffraction, seismic waves, experiments"),
    ("mechanics", "Mechanics & structures", "mechanics/structures (pendulum, double_pendulum, coupled_pendulums, cloth, elastic_beam, rigid_body, magnetic_pendulum, billiards, galton, traffic, vortex, lenia, hopfield, lotka_volterra, izhikevich_network, three_body, fitzhugh_nagumo): oscillations, collisions, networks, experiments"),
]

TASKS = [
  {
    "id": f"tutorial_en_{slug}",
    "file": f"docs/tutorials-en/{slug}.md",
    "role": f"Tutorial EN: {slug}",
    "prompt": f"""Create ONLY `docs/tutorials-en/{slug}.md` (~100-150 lines English, engaging practical tutorial, accurate). Topic: {title}. Cover: {desc}. Read the relevant `crates/aether-core/src/sims/<id>.rs` files (META, CONTROLS, PRESETS) and `docs/sims-en/<id>.md` if helpful to cite exact presets/controls. Structure: (1) Introduction & learning goals; (2) Setup & English/Vietnamese UI (Phenomenon & Explanation panel); (3) Step-by-step guided tutorials (3-5 exercises: choose sim/preset, specific parameter values, what to observe, mechanism explanation, question); (4) Tips & common pitfalls; (5) Related docs links. No fabricated presets/controls. Write ONE write_file then finish."""
  }
  for slug, title, desc in TOPICS
] + [
  {
    "id": "tutorials_en_index",
    "file": "docs/tutorials-en/README.md",
    "role": "Tutorials index (EN)",
    "prompt": """Create ONLY `docs/tutorials-en/README.md` (~60-90 lines English). List all tutorial files in `docs/tutorials-en/` (check actual files: slime_mold.md, chaos.md, quantum_waves.md, fluids.md, biology_emergence.md, astronomy.md, materials_stats.md, fields_optics.md, mechanics.md) with link, topic, related sims, and a suggested learning order for newcomers. Also link docs/user-guide.md and docs/sims-en/README.md. Accurate. Write ONE write_file then finish."""
  },
  {
    "id": "cheatsheet_vi",
    "file": "docs/cheatsheet-vi.md",
    "role": "Bảng tra nhanh tiếng Việt",
    "prompt": """Create ONLY `docs/cheatsheet-vi.md` (~80-120 dòng, tiếng Việt có dấu). Read `web/index.html`, `web/app.js` (HELP_SHORTCUTS, keys), `crates/aether-core/src/sims/slime_mold.rs` (4 modes, 12 controls, 5 presets) and `docs/huong-dan-vi.md` briefly. Create a 1-page quick reference: phím tắt đầy đủ (gồm L đổi ngôn ngữ), thao tác chuột, các nút xuất/nhập (PNG/CSV/State JSON/Sổ thí nghiệm), nút VI/EN, panel Hiện tượng & Giải thích, bảng nhanh mô phỏng nấm nhầy Physarum (4 chế độ, 5 preset, chỉ số cần xem, mẹo kéo chuột), endpoint server /health & /api/sims, lệnh build/test nhanh (cargo test --workspace, node tests/wasm_abi.mjs, node tests/i18n_check.mjs, node tests/static_ui_check.mjs, pwsh tools/check-all.ps1). Chính xác, súc tích. Write ONE write_file then finish."""
  },
  {
    "id": "cheatsheet_en",
    "file": "docs/cheatsheet.md",
    "role": "Quick-reference cheatsheet (EN)",
    "prompt": """Create ONLY `docs/cheatsheet.md` (~75-110 lines English). Read `web/index.html`, `web/app.js` (HELP_SHORTCUTS), `crates/aether-core/src/sims/slime_mold.rs`, `docs/user-guide.md` briefly. One-page quick reference: full keyboard shortcuts (including L language toggle), mouse interactions, export/import buttons (PNG/CSV/State JSON/Lab Notebook), VI/EN toggle, Phenomenon & Explanation panel, Physarum slime mold quick table (4 modes, 5 presets, metrics, pointer tips), server endpoints /health & /api/sims, quick build/test commands (cargo test --workspace, node tests/wasm_abi.mjs, node tests/i18n_check.mjs, node tests/static_ui_check.mjs, pwsh tools/check-all.ps1). Accurate, concise. Write ONE write_file then finish."""
  },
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
print(f"Completed {len(results)} Wave 32 tasks.")
