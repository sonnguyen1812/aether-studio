phase("Wave 38d (new sims exercises) — Command palette UI (Ctrl+K), sample exams, visual reading guide, more deep-dives, glossary/cheatsheet/roadmap updates, extra validation tests, new-sim exercises, README nav, UI docs")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "ui_command_palette",
    "file": "web/app.js, web/index.html, web/styles.css, web/i18n_ui.js, web/sw.js",
    "role": "UI: command palette",
    "prompt": """Add an accessible command palette to the Aether web UI. Edit ONLY `web/app.js`, `web/index.html`, `web/styles.css`, `web/i18n_ui.js`, `web/sw.js`.
Requirements:
- Read current `web/app.js`, `web/index.html`, `web/i18n_ui.js`, `web/styles.css` carefully first (the app already has sim selector/search, language toggle, metrics history chart, URL share params `?sim=&preset=&lang=`).
- Add a modal command palette opened with Ctrl+K (or Cmd+K) and also a small header button to open it (with data-i18n title). It has a search input and a list of commands: every simulation (name, category; selecting switches sim), plus quick actions (toggle language, export state, copy share link, reset simulation, toggle metrics chart/help if exposed). Filter live by typing (case-insensitive, match sim id/name/category/description; use existing i18n sim text if available); arrow Up/Down moves selection, Enter executes, Escape closes, click executes; focus trap/restore and aria attributes (role=dialog, aria-modal=true, aria-label).
- Style cleanly consistent with existing palette: dark surface, subtle 1px border, no glass blur, no gradient text, no violet/lavender, no emoji, font-size >= 11px, padding >= 8px, no nested cards, no pulsing dot. Read `tests/static_ui_check.mjs` first and avoid violations.
- Add needed UI strings in `web/i18n_ui.js` for BOTH en and vi dictionaries with identical keys (palette title, placeholder, empty state, quick action labels, button label). Do not remove existing keys or change `shortcuts` structure.
- In `web/sw.js`: bump CACHE version string by one and keep ASSETS accurate.
Do not run node; write carefully. Finish after edits.""",
  },
  {
    "id": "docs_sample_exams",
    "file": "docs/de-thi-mau-vi.md, docs/sample-exams.md",
    "role": "Docs: sample exams VI/EN",
    "prompt": """Create two files:
- `docs/de-thi-mau-vi.md` (~150-190 lines Vietnamese with full diacritics): two complete sample exams (Đề A & Đề B) for a computational physics course using Aether, each with 4 conceptual questions, 4 applied Aether tasks (exact sim/preset/controls/metrics to inspect), and 2 advanced/open questions, plus full answer key/explanation. Cover chaos, fluids, quantum, statistical physics, biology/Physarum, astronomy, FPU/quantum walk. Ground in actual sims/presets (read sim files or docs/simulations.md as needed).
- `docs/sample-exams.md` (~110-150 lines English): equivalent two exams + answer keys.
Accurate, no fabricated presets. Write both files then finish.""",
  },
  {
    "id": "docs_visual_guide",
    "file": "docs/doc-do-thi-giac-vi.md, docs/reading-visuals.md",
    "role": "Docs: visual reading guide VI/EN",
    "prompt": """Create two files:
- `docs/doc-do-thi-giac-vi.md` (~130-170 lines Vietnamese with full diacritics)
- `docs/reading-visuals.md` (~95-135 lines English)
Read `crates/aether-core/src/engine/colormaps.rs` (available colormaps), `crates/aether-core/src/engine/drawlist.rs`, and skim representative sims (fluid, maxwell_2d, slime_mold, lorenz, double_pendulum, ising_3d, quantum_walk, fpu_chain, orbital_resonance, nbody, lenia) for how fields/drawlists are rendered and what each view_mode means. Write a guide to interpreting Aether's visual encodings: colormap conventions (coolwarm diverging for signed fields, viridis/inferno sequential for density/probability), RGBA field vs DrawList modes, reading vorticity/density/speed/phase, markers/trails/rings, and pitfalls (saturation, fixed internal grid vs canvas scaling, transient vs steady state). Accurate to code. Finish after writing both.""",
  },
  {
    "id": "docs_deep_mechanics",
    "file": "docs/chuyen-sau/co-hoc-va-dao-dong-vi.md",
    "role": "Deep dive VI: mechanics",
    "prompt": """Create ONLY `docs/chuyen-sau/co-hoc-va-dao-dong-vi.md` (~130-170 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/pendulum.rs`, `double_pendulum.rs`, `coupled_pendulums.rs`, `magnetic_pendulum.rs`, `cloth.rs`, `elastic_beam.rs`, `rigid_body.rs`, `billiards.rs`, `galton.rs`, `three_body.rs`, `fpu_chain.rs` quickly for equations, controls, presets, metrics. Deep-dive on Lagrangian mechanics & small oscillations, nonlinear pendulum, chaos in double pendulum, coupled normal modes/beats, magnetic pendulum fractal basins, Verlet/symplectic integrators, elasticity/cloth constraints, rigid body rotation, and FPU lattice recurrence; include exact Aether experiments. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "docs_deep_em",
    "file": "docs/chuyen-sau/dien-tu-va-plasma-vi.md",
    "role": "Deep dive VI: EM & plasma",
    "prompt": """Create ONLY `docs/chuyen-sau/dien-tu-va-plasma-vi.md` (~130-170 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/electrostatic.rs`, `plasma.rs`, `plasma_pic.rs`, `mhd.rs`, `maxwell_2d.rs`, `em_wave.rs`, `spin_wave.rs`, `magnetic_pendulum.rs` quickly for equations, controls, presets, metrics. Deep-dive on electrostatics & field lines, plasma oscillations & Debye shielding, PIC particle-in-cell, ideal/resistive MHD & Orszag-Tang, FDTD Maxwell & CFL/stability, EM waves, spin waves, and magnetic pendulum; include exact Aether presets/metrics and numerical notes. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "docs_glossary_expand",
    "file": "docs/glossary.md, docs/thuat-ngu-vi.md",
    "role": "Docs: expand glossary VI/EN",
    "prompt": """Read `docs/glossary.md` and `docs/thuat-ngu-vi.md` first, preserve existing entries, and add ~25-35 new entries covering recent additions and numerical concepts: Fermi-Pasta-Ulam-Tsingou chain, recurrence, normal mode, alpha/beta nonlinearity, discrete-time quantum walk, coin operator, Hadamard coin, ballistic vs diffusive spreading, decoherence/dephasing, inverse participation ratio, 2D Maxwell FDTD, TMz, CFL condition, perfectly matched/sponge layer, double-slit interference, restricted three-body problem, orbital resonance, Kirkwood gaps, L4/L5 Trojans, Rayleigh-Taylor instability, Atwood number, Boussinesq approximation, streamfunction-vorticity, SOR Poisson solver, Izhikevich neuron, tonic spiking, bursting, synchronization index, synaptic coupling, Physarum polycephalum terms (already present—don't duplicate), Kuramoto order parameter, etc. Keep alphabetical or existing grouping, bilingual VI/EN consistent. Accurate. Finish after edits.""",
  },
  {
    "id": "docs_cheatsheet_update",
    "file": "docs/cheatsheet.md, docs/cheatsheet-vi.md",
    "role": "Docs: update cheatsheets",
    "prompt": """Read `docs/cheatsheet.md`, `docs/cheatsheet-vi.md`, `web/index.html`, `web/app.js` (keyboard shortcuts + new UI features: metrics history chart, CSV export, share link, command palette Ctrl+K if present). Update both cheatsheets to cover: all current keyboard shortcuts (verify from app.js), mouse interactions, metrics history chart & CSV export, share/deep-link URL parameters (`?sim=&preset=&lang=`), command palette (Ctrl+K), export/import state, language toggle (L), and note 89 simulations with key presets. Keep each concise (~90-130 lines) and accurate. Vietnamese with full diacritics in cheatsheet-vi.md. Finish after edits.""",
  },
  {
    "id": "docs_roadmap_release",
    "file": "docs/roadmap.md, docs/lo-trinh-vi.md, docs/lich-su-phien-ban-vi.md",
    "role": "Docs: roadmap & release notes",
    "prompt": """Read `docs/roadmap.md`, `docs/lo-trinh-vi.md`, `docs/lich-su-phien-ban-vi.md` first. Update them to reflect the current state (89 simulations including maxwell_2d, orbital_resonance, fpu_chain, quantum_walk; full rayleigh_taylor & izhikevich_network; bilingual VI/EN UI with phenomenon explanations; Physarum polycephalum 4-mode sim; metrics history chart + CSV; URL deep-link sharing; command palette; comprehensive docs/tutorials/exercises). Mark completed roadmap items clearly and add realistic next steps (e.g., more physics sims, mobile touch polish, GPU/WASM SIMD experiments). Add release history entries for recent waves (Wave 30, 32-38). Accurate to actual repo state; Vietnamese with full diacritics in Vietnamese files. Finish after edits.""",
  },
  {
    "id": "tests_more_validation",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: extra Wave 38",
    "prompt": """Read `crates/aether-core/tests/physics_validation.rs`, `crates/aether-core/src/sims/fpu_chain.rs`, `quantum_walk.rs`, `rayleigh_taylor.rs`, `izhikevich_network.rs`. Append 2 new `#[test]` functions:
1) `fpu_chain_modal_energy_and_recurrence_behavior`: create FpuChainSim, apply "alpha_chain", assert initial Mode Energy Spread < 0.01, run 240 steps at dt=1/60, assert Mode Energy Spread > 0.02 and finite, Recurrence in [-1.1,1.1], Total Energy drift < 5%; then apply "localized_packet" and assert Mode Energy Spread > 0.2.
2) `quantum_walk_decoherence_reduces_spread`: create QuantumWalkSim, apply "hadamard_ballistic", run 60 steps at dt=1/60, record spread_ballistic; apply "decoherent", run 60 steps, record spread_decoherent; assert spread_decoherent < spread_ballistic and both finite > 0; assert Norm within 0.05 of 1.0 for both; also check render_drawlist works for all presets and emits finite segments/circles.
Use existing helpers/style; do not modify existing tests; do not run cargo. Finish immediately after edit.""",
  },
  {
    "id": "new_sims_exercises",
    "file": "docs/bai-tap-vi/mo-phong-moi.md, docs/exercises-en/new-simulations.md",
    "role": "Docs: exercises for new sims",
    "prompt": """Create two files:
- `docs/bai-tap-vi/mo-phong-moi.md` (~120-160 lines Vietnamese with full diacritics): 10-12 exercises on the newest simulations (fpu_chain, quantum_walk, maxwell_2d, orbital_resonance, rayleigh_taylor, izhikevich_network), 3 tiers with answers/hints, grounded in actual presets/controls/metrics from `crates/aether-core/src/sims/*.rs`.
- `docs/exercises-en/new-simulations.md` (~95-135 lines English): equivalent.
Accurate, no fabricated presets. Write both files then finish.""",
  },
  {
    "id": "readme_nav_update",
    "file": "README.md, README.vi.md",
    "role": "Docs: README navigation",
    "prompt": """Read `README.md` and `README.vi.md` first. Add/update a concise documentation navigation section listing the key docs that exist on disk (verify actual files in `docs/` and subfolders): user guide VI/EN, tutorials VI/EN, exercises/bai-tap VI/EN, sims-vi/sims-en, deep-dives chuyen-sau, comparison tables so-sanh, annotated references tai-lieu-tham-khao/references, teaching guide/giao-an, lab workbook/so-tay-thi-nghiem, sample exams/de-thi-mau, numerical methods/phuong-phap-so, code tour, curriculum, contributing, WASM internals, benchmark report, troubleshooting/khac-phuc-su-co, CLI/server guide, cheatsheets, FAQ, glossary, slime mold docs. Mention current 89 simulations and new UI features (metrics history chart + CSV, share link, command palette). Do not break existing README structure or badges; keep concise. Finish after edits.""",
  },
  {
    "id": "ui_docs_update",
    "file": "docs/user-guide.md, docs/huong-dan-vi.md",
    "role": "Docs: UI features guide",
    "prompt": """Read `docs/user-guide.md`, `docs/huong-dan-vi.md`, `web/index.html`, `web/app.js` (skim UI features), `tests/static_ui_check.mjs`. Update both guides with a clear section documenting the current UI features: simulation browser/search, presets, parameter controls, phenomenon explanation panel, Vietnamese/English toggle (L key), metrics panel, live metrics history chart with CSV export, share/deep-link URL (`?sim=&preset=&lang=`) and copy-link button, export/import state JSON, notebook, and command palette (Ctrl+K) if present. Verify shortcuts from app.js. Vietnamese with full diacritics in huong-dan-vi.md. Accurate. Finish after edits.""",
  },
]

TASKS = TASKS[9:10]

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
print(f"Completed {len(results)} Wave 38 tasks.")
