phase("Wave 30 — 2D Maxwell FDTD, Orbital Resonances (87 sims) + validation, i18n, docs, bench, tests")

TASKS = [
  {
    "id": "maxwell_2d",
    "file": "crates/aether-core/src/sims/maxwell_2d.rs",
    "role": "Rust sim: 2D Maxwell FDTD",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/maxwell_2d.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=270 lines: 128x96 TMz FDTD with CFL-stable dt (c*h <= 0.7/sqrt(2)), Mur/absorbing sponge boundaries (damping layer 6 cells), soft source at (source_x, GY/2) with cw/pulse modes; dielectric structures per preset: double_slit (barrier at x=0.55W with two slits), lens (convex dielectric lens with ε_obs), waveguide (two high-ε walls with gap), scattering (several dielectric cylinders), cavity (resonant box with small opening); ε map built in reset using epsilon_bg and epsilon_obs. Pointer left sets Ez pulse, right paints dielectric ε_obs. view_mode ez/hy/energy. Render write_field (colormap coolwarm; ez range ±2, energy 0..4, hy ±1). Metrics: "Field Energy", "Max |Ez|", "Steps". primary Field Energy.
Tests (3): double_slit stays bounded finite & energy > 0 after 20 steps; pulse propagates (peak position moves / field non-uniform); render finite RGBA & presets/pointer work.
Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "orbital_resonance",
    "file": "crates/aether-core/src/sims/orbital_resonance.rs",
    "role": "Rust sim: Orbital Resonances",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/orbital_resonance.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=270 lines: restricted circular 3-body: Sun at origin (GM=1), planet on circular orbit radius R_p (exact rotation), N<=600 massless asteroids with symplectic leapfrog (4 substeps h<=0.015) incl. solar gravity + planet direct & indirect terms; asteroid initial conditions: circular velocities at radii r with spread eccentricity, presets kirkwood (uniform belt 1.6-3.6), trojan (clustered at L4 = planet_radius angle +60° with small spread), plutinos (3:2 resonance radius 3.9), inner_belt (1.4-2.0), scattered (2.0-5.5); remove/respawn asteroids that leave r>12 (reset to initial radius) to keep bounded; render drawlist: sun, planet, asteroid trails (short segments) + dots, plus resonance rings at 3:1, 5:2, 7:3, 2:1 radii (faint circles? test allows circles) — keep total circles multiple of 7; pointer moves planet radius (reset). Metrics: "Mean Radius", "Resonant Fraction" (fraction near 2:1, 3:1, 3:2), "Escaped Fraction", "Steps". primary Mean Radius.
Tests (3): kirkwood presets stay finite bounded (positions < 20) after 100 steps; trojan preset remains near L4 (mean angle within 0.6 rad of 60°); render finite segments/circles & presets/pointer work.
Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "validation_wave30",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: Wave 30 sims",
    "prompt": """Append 2 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep existing). Read stubs `crates/aether-core/src/sims/{maxwell_2d,orbital_resonance}.rs` first.
- maxwell_2d: double_slit stays finite bounded (|Ez| < 25) and field energy > 0 after 30 steps; metrics finite.
- orbital_resonance: kirkwood positions stay bounded (< 25) over 100 steps; metrics finite.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "i18n_wave30",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: add maxwell_2d + orbital_resonance",
    "prompt": """Edit ONLY `web/i18n_sims_6.js` (read it and stubs `crates/aether-core/src/sims/{maxwell_2d,orbital_resonance}.rs` first). Append entries to SIM_TRANSLATIONS_6 for ids: maxwell_2d, orbital_resonance. Same schema: name_vi, category_vi, desc_vi, explain_vi (3-5 Vietnamese sentences), explain_en, controls_vi (EVERY non-button key), options_vi (select controls: maxwell_2d source_mode & view_mode), presets_vi (every preset id). Exact keys from stubs. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "docs_wave30",
    "file": "README.md + CHANGELOG.md + docs/simulations.md + docs/simulations-extended.md + docs/experiments.md + README.vi.md",
    "role": "Document Wave 30 (87 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`, `README.vi.md`. Read them and stubs `crates/aether-core/src/sims/{maxwell_2d,orbital_resonance}.rs` first. Update counts 85 -> 87; add rows/sections for maxwell_2d (Electromagnetism), orbital_resonance (Gravity); 3 experiments each in experiments.md; Wave 30 CHANGELOG entry; README.vi counts 85->87. Keep existing. Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave30",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add Wave 30 sims",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read first). Add convergence/conservation entries for maxwell_2d, orbital_resonance in `run_convergence()` JSON matching style. Keep valid JSON. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "e2e_wave30",
    "file": "tests/wasm_abi.mjs + tests/i18n_check.mjs",
    "role": "Tests: 87 sims coverage",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/i18n_check.mjs` (read first). Update counts 85 -> 87 (>= 87); require ids maxwell_2d, orbital_resonance if explicit lists exist. Keep existing. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "docs_sims_extra30",
    "file": "docs/sims-vi/maxwell_2d.md + docs/sims-vi/orbital_resonance.md + docs/sims-en/maxwell_2d.md + docs/sims-en/orbital_resonance.md",
    "role": "Docs: maxwell_2d + orbital_resonance VI/EN",
    "prompt": """Create ONLY these 4 files: `docs/sims-vi/maxwell_2d.md`, `docs/sims-vi/orbital_resonance.md` (Vietnamese ~70-100 lines each, 6 sections) and `docs/sims-en/maxwell_2d.md`, `docs/sims-en/orbital_resonance.md` (English ~55-80 lines each). Read `crates/aether-core/src/sims/maxwell_2d.rs` and `orbital_resonance.rs` first. Accurate to code. Write all 4 files then finish. Do NOT run cargo."""
  },
  {
    "id": "docs_bench_wave30",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for 87 sims",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read first). Update counts 85 -> 87 and add perf notes for maxwell_2d (128x96 FDTD) and orbital_resonance (N<=600 leapfrog). Estimates only. Call finish immediately after edits."""
  },
]

async def run_task(t):
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random`.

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
print(f"Completed {len(results)} Wave 30 tasks.")
