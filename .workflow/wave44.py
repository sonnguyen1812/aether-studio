phase("Wave 44 — Study tips, viva questions, method comparison, short lab tasks, conceptual physics FAQ (EN)")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "study_tips_vi",
    "file": "docs/meo-hoc-tap-vi.md",
    "role": "Docs: study tips VI",
    "prompt": """Create ONLY `docs/meo-hoc-tap-vi.md` (~80-110 lines Vietnamese with full diacritics). Read `docs/huong-dan-vi.md`, `docs/lo-trinh-hoc-tap-vi.md`, `docs/guided-tour.md` (skim), `docs/tutorials-vi/README.md`. Write practical study tips for mastering computational physics with Aether: active prediction before running, varying one parameter at a time, reading metrics not just visuals, keeping a lab notebook, using presets as controlled experiments, linking simulations to equations, spacing repetition, and a suggested 20-minute daily routine. Accurate to actual UI/docs. Write ONE file then finish.""",
  },
  {
    "id": "viva_questions_vi",
    "file": "docs/cau-hoi-phong-van-vi.md",
    "role": "Docs: viva questions VI",
    "prompt": """Create ONLY `docs/cau-hoi-phong-van-vi.md` (~110-150 lines Vietnamese with full diacritics). Read `docs/simulations.md` and skim sims (slime_mold, lorenz, double_pendulum, quantum_walk, fpu_chain, maxwell_2d, ising, rayleigh_benard, orbital_resonance, gpe). Write 20 oral-exam/viva questions with model answers for computational physics: conceptual (why chaos/why symplectic/why CFL), modeling (how would you simulate X), interpretation of metrics, and critical thinking (model limitations, validation). Ground in actual Aether sims/presets. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "method_comparison_vi",
    "file": "docs/so-sanh-phuong-phap-vi.md",
    "role": "Docs: numerical method comparison VI",
    "prompt": """Create ONLY `docs/so-sanh-phuong-phap-vi.md` (~110-150 lines Vietnamese with full diacritics). Read `docs/phuong-phap-so-vi.md`, `docs/numerical-methods.md`, and skim a few sims. Write a comparison guide of numerical method families as used in Aether: explicit Euler vs RK4 vs symplectic Verlet/leapfrog (accuracy, energy conservation, stability); finite-difference FDTD vs pseudo-spectral/split-step; grid Eulerian vs particle Lagrangian (SPH, PIC, boids); relaxation/SOR Poisson solvers; Monte Carlo Metropolis vs molecular dynamics; agent-based/PTS vs continuum RD. Include which Aether sims use each and practical trade-offs. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "short_lab_tasks_vi",
    "file": "docs/bai-tap-thuc-hanh-ngan-vi.md",
    "role": "Docs: short lab tasks VI",
    "prompt": """Create ONLY `docs/bai-tap-thuc-hanh-ngan-vi.md` (~110-150 lines Vietnamese with full diacritics). Read `docs/simulations.md` and skim presets of 10 sims (double_pendulum, lorenz, slime_mold, fpu_chain, quantum_walk, maxwell_2d, ising, rayleigh_benard, orbital_resonance, quantum_walk). Write 10 short 20-30 minute hands-on lab tasks: each has goal, sim+preset, exact steps/controls, metric to record, expected qualitative result, and 2 reflection questions. Ground in actual presets/metrics. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "conceptual_faq_en",
    "file": "docs/physics-faq.md",
    "role": "Docs: conceptual physics FAQ EN",
    "prompt": """Create ONLY `docs/physics-faq.md` (~90-125 lines English). Read `docs/simulations.md`, `docs/faq.md` (skim), `docs/truc-giac-vat-ly-vi.md` (skim for ideas). Write a conceptual physics FAQ: 15-20 common "why does this happen?" questions with clear answers and the Aether sim/preset to see it (e.g., why chaos is deterministic yet unpredictable, why waves interfere, why slime mold finds shortest paths, why quantum walk spreads ballistically, why FPU energy returns, why Ising has a phase transition, why convection cells form, why solitons survive collisions). Accurate to sims; no fabricated presets. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 44 tasks.")
