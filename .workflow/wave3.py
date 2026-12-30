phase("Wave 3 — Validation, CLI, UI Polish, Docs & NBody Upgrade")
log("Launching 8 parallel tasks: property tests, physics validation, NBody upgrade, CLI suite, UI app.js, UI CSS, simulation docs, README/benchmarks docs")

TASKS = [
  {
    "id": "property_fuzz",
    "file": "crates/aether-core/tests/property_fuzz.rs",
    "role": "Property & fuzz integration tests",
    "prompt": """Create a new Rust integration test file `crates/aether-core/tests/property_fuzz.rs` (do NOT edit any existing file).
Use `aether_core::engine::{AetherEngine, ParamValue, PointerKind}` and `aether_core::sims::all_meta`.
Tests:
1. `all_sims_listed`: assert all_meta().len() >= 13 and unique ids.
2. `every_sim_runs_and_renders`: for every sim id, create engine (640x480, seed 42), step 30 frames at 1/60s, render with colormap "copper", assert metrics_json valid UTF-8 JSON containing `"metrics"`, assert render mode is 0 or 1; if 0 assert pixel buffer len == w*h*4 and at least one non-zero byte; if 1 assert segments/circles finite.
3. `random_params_and_pointer_fuzz`: for every sim, run 3 seeded random configurations using a simple xorshift RNG in the test: iterate meta controls (skip select/button; for range pick random values within min..max; for toggle random bool; for select pick random option), apply via engine.set_param, send pointer Down/Move/Up/Wheel events at random coords, step 25 frames, render, assert no panic and all emitted float buffers/metrics are finite (no NaN/Inf in segments/circles; metrics_json valid).
4. `presets_all_apply`: for every sim meta preset, create engine, apply_preset, step 15 frames, render, assert ok and finite buffers.
Keep the file ~150-220 lines, zero external crates, concise. Do NOT run cargo (other agents may be editing sibling files concurrently). Call finish when written."""
  },
  {
    "id": "physics_validation",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Physics validation integration tests",
    "prompt": """Create a new Rust integration test file `crates/aether-core/tests/physics_validation.rs` (do NOT edit any existing file).
Read `crates/aether-core/src/sims/` files as needed to match exact control keys/presets, but only WRITE the new test file.
Write rigorous integration tests (~180-260 lines) validating physics across the 13 simulations via the public `AetherEngine` or `Simulation` API:
- NBody: figure_eight energy drift < 2% over 600 steps, bodies bounded.
- Fluid: mass/density conservation and finite velocities over 40 steps.
- Wave: finite values over 200 steps at dt=0.05 (regression for CFL stability) and energy stays finite.
- Pendulum: energy drift < 1e-3 over 1000 steps.
- Lorenz: orbit bounded, positive sensitivity / divergence for nearby initial states.
- Reaction-Diffusion: field stays in sane bounds and changes from initial state.
- Plasma: kinetic energy conservation in static magnetic field (uniform mode) within tolerance.
- Fractal: known Mandelbrot interior vs exterior behavior (or render non-uniform).
- Quantum: probability norm drift < 1e-4 over 60 steps.
- Ising: low temperature magnetizes, high temperature disordered.
- Sandpile: grain conservation (if available via metrics or stable state all cells < 4).
- Cloth: positions finite and bounded under gravity/wind.
- Boids: finite positions and alignment/order behavior.
Use tolerances that reflect actual implementations (read the sim files first so tests compile and pass). Do NOT run cargo (other agents editing concurrently). Call finish when written."""
  },
  {
    "id": "nbody_upgrade",
    "file": "crates/aether-core/src/sims/nbody.rs",
    "role": "Upgrade N-Body simulation",
    "prompt": """Upgrade `crates/aether-core/src/sims/nbody.rs` ONLY (do not edit other files). Read the existing file first.
Improvements (~300-420 lines total, keep concise):
1. Replace per-step `Box<[QuadNode;4]>` heap allocations with a flat Vec-based quadtree arena (`Vec<QuadNode>` with child indices) for much faster stepping.
2. Add camera pan/zoom interaction: fields `cam_x: f32, cam_y: f32, cam_zoom: f32`; pointer Down/Move drags camera when buttons include right button or dragging; Wheel zooms around center (0.85..3.0); add control `zoom` range 0.4..3.0 default 1.0; apply camera offset/zoom in render_drawlist. Reset camera on reset.
3. Add presets: "plummer_cluster" (Plummer-like sphere/disk), "galactic_merger" (two disks with orbital angular momentum), "three_body_chaos" (three unequal masses chaotic orbit) in addition to existing 5 presets (total 8). Update PRESETS and PRESET_OPTIONS.
4. Add metrics: Virial ratio (2*KE / |PE|), Center-of-Mass drift, Momentum magnitude, plus existing energy metrics.
5. Keep all existing tests passing and add 2 new tests for arena quadtree accuracy vs direct sum and camera pointer/zoom + new presets.
Do NOT run cargo (other agents edit sibling files concurrently). Call finish with short summary."""
  },
  {
    "id": "cli_expand",
    "file": "crates/aether-cli/src/main.rs",
    "role": "Expand Rust CLI",
    "prompt": """Expand `crates/aether-cli/src/main.rs` ONLY (do not edit other files). Read the existing file and `crates/aether-core/src/engine/mod.rs` first.
Add commands while keeping existing ones working (~220-320 lines):
- `list`: list all registered sims with id, category, name, preset count.
- `meta`: print list_meta_json.
- `run <sim> [steps] [preset]`: existing JSON output.
- `bench [steps]`: benchmark all 13 sims (step ms + render ms) printing JSON array and a readable table.
- `report [out.json]`: run all sims across presets (first preset + default), collect metrics, energy/norm values, timings, write JSON report file if path given, print summary.
- `fuzz [seeds]`: deterministic random param/pointer stress test across all sims (using simple LCG), verify finite buffers/metrics, print PASS/FAIL JSON summary and exit non-zero on failure.
- `render <sim> <steps> <out.ppm> [preset] [width] [height] [colormap]`: render field sim to PPM.
- `validate`: check every sim creates, resets, steps 20 frames, renders without error and outputs finite metrics; exit non-zero on failure.
Use only std + aether-core, no external crates. Do NOT run cargo (other agents editing concurrently). Call finish with summary."""
  },
  {
    "id": "ui_app_js",
    "file": "web/app.js",
    "role": "Upgrade studio app.js logic",
    "prompt": """Enhance `web/app.js` ONLY (do not edit index.html/styles.css; create any extra DOM controls dynamically via JS). Read `web/app.js` and `web/index.html` first.
Implement (~450-550 lines max, concise):
1. Full URL hash state persistence: serialize sim id + all current control values + colormap + preset id; restore on load and hashchange (applying params after selectSim, setting control inputs/selects/checkboxes accordingly). Update hash on every param/preset/colormap change (debounced replaceState).
2. Preset active state tracking: highlight clicked preset button; clear highlight when a param slider changes.
3. Add an "Export" group dynamically in the right panel (inside `.rail-right`): buttons "Export PNG" (download canvas PNG) and "Export CSV" (download telemetry plotHistory with timestamps/values). Use clean SVG icons or text labels, 11px+ font, no emoji.
4. Add sidebar search input dynamically at top of `.sim-list` container (or above it in `.rail-left`) to filter simulations by name/category.
5. Keyboard shortcuts: 1-9 switch to first 9 simulations, Space/R/./F existing.
6. Better error handling: if fetch wasm fails or create fails, show clear inline error in `#loading-overlay` with retry button; hide loading overlay on success.
7. Keep `window.__aether` debug API (sim, meta, selectSim, stepOnce, resetSim, togglePlay, running, fps, plus getPlotHistory, getParams).
Do NOT run cargo (Rust agents editing concurrently). Call finish with summary."""
  },
  {
    "id": "ui_css",
    "file": "web/styles.css",
    "role": "Polish anti-slop studio CSS",
    "prompt": """Refine `web/styles.css` ONLY (do not edit index.html or app.js). Read `web/index.html`, `web/styles.css`, `web/app.js` first.
Anti-AI-slop craft polish (~320-420 lines):
- STRICT: every functional font-size MUST be >= 11px (impeccable hook blocks <11px).
- Keep Oxidized Copper & Cyanotype palette (no violet/lavender, no gradient text, no glass blur decoration, no one-sided accent border bars, no nested cards, no emoji).
- Style native controls beautifully: custom range slider thumb/track (webkit + moz) in copper/cyanotype on dark track; custom checkbox (accent copper); custom select arrow (inline SVG data URI or clean border).
- Add focus-visible rings in copper, selection color, thin custom scrollbars for rails, smooth hover/press transitions, reduced-motion media query disabling transitions.
- Add styles for dynamically created UI: `.rail-search` input, `.export-actions` buttons (consistent with `.preset-btn`), `.error-retry` button, `.preset-btn` states, disabled button state.
- Responsive: at <=760px ensure 44px touch targets, no horizontal overflow, stage min-height 52vh; at <=1020px compact rails.
- Keep all existing class names used by index.html/app.js working.
Call finish with summary."""
  },
  {
    "id": "docs_sims",
    "file": "docs/simulations.md",
    "role": "Write detailed simulation reference docs",
    "prompt": """Create `docs/simulations.md` ONLY (new file; do not edit existing files). Read `docs/physics.md` and skim `crates/aether-core/src/sims/*.rs` META/controls/presets so details are accurate.
Write a thorough reference (~350-500 lines) covering all 13 simulations: for each sim include:
- Name, category, governing equations (in plain text/ASCII math), numerical method, stability/accuracy notes
- Complete controls table (key, label, range/default/unit from CONTACTS in Rust)
- Presets list with what each demonstrates
- Metrics explained
- Interaction tips (mouse/pointer, wheel)
- Suggested experiments/classroom questions
Keep prose plain, factual, no marketing fluff or AI slop. Call finish when written."""
  },
  {
    "id": "docs_readme_bench",
    "file": "README.md + docs/benchmarks.md",
    "role": "Write README and benchmark methodology docs",
    "prompt": """Update `README.md` and create `docs/benchmarks.md` (only edit these two files). Read existing `README.md`, `docs/architecture.md`, `crates/aether-cli/src/main.rs` first.
- `README.md`: concise, factual project overview, architecture, full 13-sim list, build/test/run commands (including PATH note for cargo on Windows), CLI commands, WASM build script, credit monitor tool, and project structure. Plain voice, no fluff, no emoji, no marketing slop.
- `docs/benchmarks.md`: explain benchmark methodology (step ms, render ms, energy conservation drift, norm conservation, determinism with seeds), how to run `aether-cli bench`/`report`/`validate`/`fuzz`, and a template table to record results. Explain what limits performance (Barnes-Hut tree build vs direct, LBM grid cells, FFT O(N log N), JS drawlist batching) without inventing fake measured numbers — clearly mark any sample rows as illustrative or leave placeholders to be filled by CLI output.
Call finish when written."""
  },
]

async def run_task(t):
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{t["file"]}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git` (to avoid lock contention and partial-state errors).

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
print(f"Completed {len(results)} Wave 3 tasks.")
