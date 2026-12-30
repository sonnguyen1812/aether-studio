phase("Wave 47 — Physics puzzles, visual patterns showcase, manual sanity checks, EN intuition guide, high-school & graduate notes")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "physics_puzzles_vi",
    "file": "docs/cau-do-vat-ly-vi.md",
    "role": "Docs: physics puzzles VI",
    "prompt": """Create ONLY `docs/cau-do-vat-ly-vi.md` (~90-120 lines Vietnamese with full diacritics). Read `docs/simulations.md` and skim a few sims. Write 15 fun physics puzzles/paradoxes with solutions and the Aether sim/preset to test each (e.g., Fermi recurrence, quantum walk beating classical random walk, slime mold computing shortest paths, Maxwell's demon/heat engine, Mpemba-like cooling, tornado vortex, double pendulum chaos, resonance, soliton collision, heavy fluid bubble). Accurate physics; real presets. Write ONE file then finish.""",
  },
  {
    "id": "visual_patterns_vi",
    "file": "docs/vu-dieu-hinh-anh-vi.md",
    "role": "Docs: visual patterns showcase VI",
    "prompt": """Create ONLY `docs/vu-dieu-hinh-anh-vi.md` (~85-115 lines Vietnamese with full diacritics). Read `docs/simulations.md`, `crates/aether-core/src/engine/colormaps.rs`, `docs/reading-visuals.md` (skim). Write a showcase guide to the most visually striking simulations in Aether (reaction-diffusion/Turing, BZ spirals, slime mold vein networks, chladni, mandelbulb, lenia, ising domains, cahn-hilliard, kelvin-helmholtz, rayleigh-taylor, maxwell interference, gpe vortices, phyllotaxis, fractal, magnetic pendulum basins, quantum walk interference). For each: sim id, preset, best view_mode/colormap, what pattern emerges, and physics behind it. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "manual_sanity_checks_vi",
    "file": "docs/kiem-tra-truc-quan-vat-ly-vi.md",
    "role": "Docs: manual sanity checks VI",
    "prompt": """Create ONLY `docs/kiem-tra-truc-quan-vat-ly-vi.md` (~85-115 lines Vietnamese with full diacritics). Read `crates/aether-core/tests/physics_validation.rs` (skim), `docs/validation-catalog.md`, and skim 10 sims. Write a checklist of manual visual/metric sanity checks a user can do in the browser to confirm each major sim behaves physically (e.g., Lorenz bounded in lobe, double pendulum energy drift small, slime mold maze prunes veins, FPU energy conserved and modes transfer, quantum walk norm≈1 and ballistic spread, Maxwell pulse propagates and reflects, Ising orders below Tc, Rayleigh-Benard rolls at high Ra, orbital resonance gaps, Izhikevich firing rate). Ground in real metrics/presets. Write ONE file then finish.""",
  },
  {
    "id": "en_intuition_guide",
    "file": "docs/tutorials-en/physics-intuition.md",
    "role": "Docs: EN physics intuition",
    "prompt": """Create ONLY `docs/tutorials-en/physics-intuition.md` (~85-115 lines English). Read `docs/simulations.md` and `docs/truc-giac-vat-ly-vi.md` (skim for ideas, write fresh English). Write ~18-22 short "aha" intuition pieces connecting everyday phenomena to exact Aether sims/presets/metrics (chaos, interference, entropy, slime mold computation, quantum walk, FPU recurrence, convection, Rayleigh-Taylor, solitons, Ising, resonance, neural sync). Accurate; no fabricated presets. Write ONE file then finish.""",
  },
  {
    "id": "highschool_notes_vi",
    "file": "docs/goi-y-trung-hoc-vi.md",
    "role": "Docs: high-school notes VI",
    "prompt": """Create ONLY `docs/goi-y-trung-hoc-vi.md` (~85-115 lines Vietnamese with full diacritics). Read `docs/simulations.md`, `docs/tutorials-vi/README.md`, `docs/bai-tap-vi/README.md`. Write a guide for high-school teachers/students: which sims are suitable for grade 10-12 topics (oscillations, waves, optics, electricity/magnetism, thermodynamics, modern physics), suggested simple experiments with exact sim/preset/metrics, classroom discussion questions, and safety/ethics of model interpretation. Accurate to sims. Write ONE file then finish.""",
  },
  {
    "id": "grad_notes_vi",
    "file": "docs/goi-y-nghien-cuu-sinh-vi.md",
    "role": "Docs: graduate notes VI",
    "prompt": """Create ONLY `docs/goi-y-nghien-cuu-sinh-vi.md` (~85-115 lines Vietnamese with full diacritics). Read `docs/phuong-phap-so-vi.md`, `docs/slime-mold-model-review.md` (skim), `docs/numerical-methods.md` (skim), `docs/simulations.md`. Write a guide for graduate students/researchers: which Aether sims demonstrate advanced concepts (stochastic resonance, MHD Orszag-Tang, GPE vortices, Cahn-Hilliard phase separation, Turing instability, Tero-Nakagaki adaptive networks, Kuramoto synchronization, FPU thermalization, quantum walk decoherence, Kelvin-Helmholtz/Rayleigh-Taylor instabilities), suggested numerical experiments and extensions (e.g., modifying source/parameters, exporting CSV, reproducing with aether-cli), and how to use validation tests as reproducibility checks. Accurate to code. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 47 tasks.")
