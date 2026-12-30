phase("Wave 24a — Three-Body Problem, FitzHugh–Nagumo, Mandelbulb (83 sims) + validation, i18n, docs, bench, tests")

TASKS = [
  {
    "id": "three_body",
    "file": "crates/aether-core/src/sims/three_body.rs",
    "role": "Rust sim: Three-Body Problem",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/three_body.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=240 lines: velocity Verlet or RK4 (4 substeps h<=0.002) with exact Newtonian gravity + softening; presets figure_eight (exact Chenciner–Montgomery initial conditions already in stub), lagrange (equilateral rotating), chaotic, hierarchical (binary + distant third), burrau (Pythagorean masses 3,4,5); note burrau preset sets masses then reset overrides? keep mass override in reset only for burrau; adaptive zoom/camera auto-fit to max |pos| (clamped) so trails stay visible; trails fading colored per body; pointer kicks body 0. Metrics: "Energy" (E/E0), "Momentum" (|Σ m v|), "Min Distance" (min pair distance), "Steps". primary Energy.
Tests (3): figure_eight returns near initial configuration after one period (~6.3259 time units) and energy conserved (drift < 1e-3 over 150 steps); momentum conserved (< 1e-6); render finite segments/circles & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "fitzhugh_nagumo",
    "file": "crates/aether-core/src/sims/fitzhugh_nagumo.rs",
    "role": "Rust sim: FitzHugh–Nagumo Medium",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/fitzhugh_nagumo.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=280 lines: 96x96 toroidal FHN medium, stable Euler/RK2 substeps (h<=0.25), proper spiral_wave initial broken front (half-line v=+1.2 for y<cy, refractory w=0.5 on one half) so it curls into a rotating spiral; traveling_pulse front at left edge; periodic oscillatory; quiescent; depressed; view_mode select v/w/both; pointer excites (left) or hyperpolarizes/refractory (right); render write_field (colormap fire, bounds v in [-2,2] → offset +2). Metrics: "Excited Fraction", "Mean Recovery", "Wave Speed" (optional finite), "Steps". primary Excited Fraction.
Tests (3): traveling_pulse excitation propagates (excited fraction > 0.01 after 30 steps and front moves right); spiral_wave stays bounded finite and non-uniform after 60 steps; render finite RGBA & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "mandelbulb",
    "file": "crates/aether-core/src/sims/mandelbulb.rs",
    "role": "Rust sim: Mandelbulb Fractal",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/mandelbulb.rs` (stub compiles). Read ONLY this file and `crates/aether-core/src/sims/raymarch3d.rs` (for raymarch loop style) first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=280 lines: true 3D Mandelbulb raymarcher into `render_field` RGBA: for each pixel compute ray dir from camera rotating with yaw (rotation_speed), zoom scales camera distance, sphere-trace distance estimator of z←z^p+c (spherical coords: r^p, theta*p, phi*p), up to `iterations` steps, max 40 raymarch steps; normal via DE gradient; shaded lighting from light_angle; orbit trap / iteration depth view modes; palette via write_field on brightness field (colormap default copper, range 0..1). Keep render fast enough: cap render resolution internal e.g. 240x180 upscaled to output (or direct w*h with max 32 steps); property_fuzz renders 640x480 once per config — must finish < 0.3s in debug! So render at fixed internal grid 160x120 then nearest-upsample to output. Pointer changes yaw/pitch or zoom. Metrics: "Mean Iterations", "Surface Fraction", "Steps". primary Mean Iterations.
Tests (3): render produces non-uniform finite RGBA pixels (some bright some dark); changing power changes output; presets/pointer work & metrics finite.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "validation_wave24",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: Wave 24 sims",
    "prompt": """Append 3 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep existing intact). Read stubs `crates/aether-core/src/sims/{three_body,fitzhugh_nagumo,mandelbulb}.rs` first.
- three_body: figure_eight preset conserves energy (drift < 1e-2 over 150 steps) and momentum, positions stay bounded finite.
- fitzhugh_nagumo: traveling_pulse spreads excitation (excited fraction > 0.005 after 40 steps), fields finite bounded.
- mandelbulb: render_field yields non-uniform finite RGBA and metrics finite; presets work.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "i18n_wave24",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: add 3 new sims",
    "prompt": """Edit ONLY `web/i18n_sims_6.js` (read it and stubs `crates/aether-core/src/sims/{three_body,fitzhugh_nagumo,mandelbulb}.rs` first). Append entries to SIM_TRANSLATIONS_6 for ids: three_body, fitzhugh_nagumo, mandelbulb. Same schema: name_vi, category_vi, desc_vi, explain_vi (3-5 Vietnamese sentences: phenomenon, mechanism, what to try), explain_en (2-3 sentences), controls_vi (EVERY non-button key), options_vi (select controls: fitzhugh_nagumo view_mode, mandelbulb view_mode), presets_vi (every preset id). Exact keys from stubs. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "docs_wave24",
    "file": "README.md + CHANGELOG.md + docs/simulations.md + docs/simulations-extended.md + docs/experiments.md",
    "role": "Document Wave 24 sims (83 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`. Read them and stubs `crates/aether-core/src/sims/{three_body,fitzhugh_nagumo,mandelbulb}.rs` first. Update counts 80 -> 83; add rows/sections for three_body (Gravity), fitzhugh_nagumo (Neuroscience), mandelbulb (Fractals); 3 experiments each in experiments.md; Wave 24 CHANGELOG entry. Keep existing. Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave24",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add Wave 24 sims",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read first). Add convergence/conservation entries for three_body, fitzhugh_nagumo, mandelbulb in `run_convergence()` JSON matching style. Keep valid JSON. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "e2e_wave24",
    "file": "tests/wasm_abi.mjs + tests/i18n_check.mjs",
    "role": "Tests: 83 sims coverage",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/i18n_check.mjs` (read first). Update counts 80 -> 83 (>= 83); require new ids three_body, fitzhugh_nagumo, mandelbulb if explicit lists exist. Keep existing. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "docs_bench_wave24",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for 83 sims",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read first). Update counts 80 -> 83 and add perf notes for three_body (3 bodies, 8 substeps), fitzhugh_nagumo (96x96 2-field), mandelbulb (raymarch internal 160x120). Estimates only. Call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 24a tasks.")
