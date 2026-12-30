phase("Wave 29 — Rössler Attractor, Rayleigh–Taylor Instability (85 sims) + validation, i18n, docs, bench, tests")

TASKS = [
  {
    "id": "rossler",
    "file": "crates/aether-core/src/sims/rossler_attractor.rs",
    "role": "Rust sim: Rössler Attractor",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/rossler_attractor.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=230 lines: RK4 with 12 substeps h<=0.008; presets classic (a=0.2,b=0.2,c=5.7), period_doubling (a=0.2,b=0.2,c=4.0), funnel (a=0.1,b=0.1,c=14.0), möbius (a=0.1,b=0.1,c=4.0), sparse (a=0.2,b=0.2,c=6.5) — pick initial conditions that converge quickly; 3D rotating projection of trail (fading segments) + x-y projection inset (segments only, no circles except current point); auto-scale camera by max |coord|; pointer perturbs state; metrics: x, y, z, Speed, Steps; primary z.
Tests (3): classic stays bounded finite & chaotic (|z| max > 1, bounded < 60 over 400 steps); energy-like growth bounded for all presets; render finite segments/circles & pointer works.
Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "rayleigh_taylor",
    "file": "crates/aether-core/src/sims/rayleigh_taylor.rs",
    "role": "Rust sim: Rayleigh–Taylor Instability",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/rayleigh_taylor.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=260 lines: 96x64 vorticity–streamfunction Boussinesq solver: solve ∇²ψ = −ω via SOR (12 iterations, warm start, ψ=0 at top/bottom and sides), u=∂ψ/∂y, v=−∂ψ/∂x, advect ω and density ρ with upwind differences, ∂ω/∂t + u·∇ω = ν∇²ω − g A ∂ρ/∂x, ∂ρ/∂t + u·∇ρ = κ∇²ρ; heavy fluid (ρ=1) on top (y<iface) and light (ρ=0) below (y>iface) with sinusoidal interface perturbation; presets single_mode, multi_mode (k=3), bubble_spike, weak_gravity (g=0.3), turbulent (random noise interface); pointer flips density blob + vorticity; view_mode density/vorticity/speed; render write_field (colormap coolwarm); metrics: "Mixing Fraction" (fraction cells with 0.2<ρ<0.8), "Max Speed", "Kinetic Energy", "Steps"; primary Mixing Fraction.
Tests (3): single_mode mixing fraction grows from ~0 to >0.05 after 80 steps (instability develops); fields stay finite bounded for all presets; render finite RGBA & presets/pointer work.
Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "validation_wave29",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: Wave 29 sims",
    "prompt": """Append 2 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep existing). Read stubs `crates/aether-core/src/sims/{rossler_attractor,rayleigh_taylor}.rs` first.
- rossler_attractor: classic preset bounded finite (|x|,|y|,|z| < 80) and non-trivial (max |z| > 1) over 300 steps; metrics finite.
- rayleigh_taylor: single_mode mixing fraction increases (> 0.02 after 100 steps) and stays finite; presets finite.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "i18n_wave29",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: add rossler + rayleigh_taylor",
    "prompt": """Edit ONLY `web/i18n_sims_6.js` (read it and stubs `crates/aether-core/src/sims/{rossler_attractor,rayleigh_taylor}.rs` first). Append entries to SIM_TRANSLATIONS_6 for ids: rossler_attractor, rayleigh_taylor. Same schema: name_vi, category_vi, desc_vi, explain_vi (3-5 Vietnamese sentences), explain_en, controls_vi (EVERY non-button key), options_vi (select controls: rayleigh_taylor view_mode), presets_vi (every preset id). Exact keys from stubs. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "docs_wave29",
    "file": "README.md + CHANGELOG.md + docs/simulations.md + docs/simulations-extended.md + docs/experiments.md + README.vi.md",
    "role": "Document Wave 29 (85 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`, `README.vi.md`. Read them and stubs `crates/aether-core/src/sims/{rossler_attractor,rayleigh_taylor}.rs` first. Update counts 83 -> 85; add rows/sections for rossler_attractor (Chaos), rayleigh_taylor (Fluid); 3 experiments each in experiments.md; Wave 29 CHANGELOG entry; README.vi counts 83->85 and names. Keep existing. Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave29",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add Wave 29 sims",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read first). Add convergence/conservation entries for rossler_attractor, rayleigh_taylor in `run_convergence()` JSON matching style. Keep valid JSON. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "e2e_wave29",
    "file": "tests/wasm_abi.mjs + tests/i18n_check.mjs",
    "role": "Tests: 85 sims coverage",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/i18n_check.mjs` (read first). Update counts 83 -> 85 (>= 85); require ids rossler_attractor, rayleigh_taylor if explicit lists exist. Keep existing. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "docs_sims_vi_extra",
    "file": "docs/sims-vi/rossler_attractor.md + docs/sims-vi/rayleigh_taylor.md + docs/sims-en/rossler_attractor.md + docs/sims-en/rayleigh_taylor.md",
    "role": "Docs: rossler + rayleigh_taylor VI/EN",
    "prompt": """Create ONLY these 4 files: `docs/sims-vi/rossler_attractor.md`, `docs/sims-vi/rayleigh_taylor.md` (Vietnamese ~70-100 lines each, 6 sections: hiện tượng, cơ chế đúng code, bảng controls/presets, metrics, thí nghiệm, hạn chế) and `docs/sims-en/rossler_attractor.md`, `docs/sims-en/rayleigh_taylor.md` (English ~55-80 lines each same 6 sections). Read `crates/aether-core/src/sims/rossler_attractor.rs` and `rayleigh_taylor.rs` first. Accurate to code. Write all 4 files then finish. Do NOT run cargo."""
  },
  {
    "id": "docs_bench_wave29",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for 85 sims",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read first). Update counts 83 -> 85 and add perf notes for rossler_attractor (RK4 12 substeps) and rayleigh_taylor (96x64 SOR Poisson). Estimates only. Call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 29 tasks.")
