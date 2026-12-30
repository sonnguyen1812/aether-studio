phase("Wave 17 — Bloch retry, Porous Flow, Heat Engine, Relativity + Validation Wave16 + Docs + Favorites Filter UI + E2E + Bench")

TASKS = [
  {
    "id": "bloch",
    "file": "crates/aether-core/src/sims/bloch.rs",
    "role": "Rust sim: Bloch Oscillations (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/bloch.rs` (stub) with `BlochSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs`, `colormaps.rs`, and `crates/aether-core/src/math/fft.rs` first. Keep it VERY COMPACT (<=190 lines incl tests). Write ONE `write_file` call IMMEDIATELY, then call `finish` — do NOT overthink.
Spec: 1D quantum wave packet on N=256 ring (L=64) under periodic potential V0*cos(2*pi*x/a) and constant force F: split-step Fourier using fft1d (half potential phase, full kinetic phase, half potential phase) per substep. Presets: bloch_oscillation, wannier_stark, band_transport, breathing_packet, landau_zener (two-level view optional). Render via `render_field` kymograph of |psi|^2 plus bottom waveform. Pointer shifts packet momentum. Controls: force, lattice_depth, lattice_period, dt, time_scale, seed. Metrics: Position, Group Velocity, Norm, Energy, Steps. Tests (3): norm conserved, Bloch period ~2*pi/F (or COM oscillates), render non-uniform finite & presets work.
STRICT LIMIT: <=190 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "porous_flow",
    "file": "crates/aether-core/src/sims/porous_flow.rs",
    "role": "Rust sim: Darcy Flow in Porous Media",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/porous_flow.rs` (currently stub) with `PorousFlowSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=230 lines incl tests): 2D Darcy flow ∇·(K(x,y)∇p)=0 on 64x64 grid with heterogeneous permeability field (layers, obstacles, channels), pressure solved by iterative Gauss-Seidel/SOR or FFT Poisson, velocity v=-K∇p, passive dye advection, pointer injects dye or toggles barrier. Render via `render_field` modes: pressure, permeability, dye/velocity. Presets: layered, channel, obstacle, random_field, injection. Controls: permeability, viscosity, flow_rate, dye_rate, dt, time_scale, view_mode (select), seed. Metrics: Flow Rate, Pressure Drop, Mean Speed, Dye Mass, Steps. Tests (3): mass conserved/flow finite, higher permeability increases flow rate, render non-uniform finite & presets work.
STRICT LIMIT: <=230 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "heat_engine",
    "file": "crates/aether-core/src/sims/heat_engine.rs",
    "role": "Rust sim: Thermodynamic Heat Engine",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/heat_engine.rs` (currently stub) with `HeatEngineSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=230 lines incl tests): ideal gas piston engine cycling Carnot / Stirling / Otto / Diesel / Rankine (PV states, piston motion, heat exchange with hot/cold reservoirs, work output). Render via `render_drawlist`: cylinder + piston + gas molecules colored by temperature, plus PV diagram inset tracing cycle and work area, heat flow arrows. Pointer drags piston / changes compression. Presets: carnot, stirling, otto, diesel, rankine. Controls: t_hot, t_cold, compression_ratio, load, speed, molecule_count, time_scale, seed. Metrics: Efficiency, Work Output, Heat In, Heat Out, Temperature, Steps. Tests (3): Carnot efficiency approaches 1-Tc/Th, work output positive, render emits finite segments/circles & presets work.
STRICT LIMIT: <=230 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "relativity",
    "file": "crates/aether-core/src/sims/relativity.rs",
    "role": "Rust sim: Special Relativity Doppler & Aberration",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/relativity.rs` (currently stub) with `RelativitySim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=230 lines incl tests): special relativity light propagation from a moving emitter: wavefronts emitted periodically in lab frame (Lorentz-contracted/bunched in direction of motion), Doppler-shifted colors (blue ahead, red behind) via relativistic Doppler factor D = 1/(gamma*(1 - beta*cos theta)), time dilation clock, aberration of ray directions; pointer changes emitter velocity/angle. Render via `render_drawlist` (emitter, wavefront circles, rays, velocity vector, color legend) or `render_field` — drawlist preferred. Presets: doppler_shift, relativistic_jet, twin_clock, aberration_cone, light_cone. Controls: beta, emit_rate, frequency, damping, time_scale, view_mode (select), seed. Metrics: Doppler Factor, Gamma, Time Dilation, Wavefront Count, Steps. Tests (3): Doppler factor matches 1/(gamma*(1-beta*cos theta)), wavefronts bunch ahead at high beta, render emits finite segments/circles & presets work.
STRICT LIMIT: <=230 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave16",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for cahn_hilliard, sine_gordon, ocean_wave",
    "prompt": """Append 3 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY.
Read existing file and `crates/aether-core/src/sims/{cahn_hilliard,sine_gordon,ocean_wave}.rs` first.
Add one test per sim matching exact public APIs/metrics:
- cahn_hilliard: mean composition conserved and interface/free energy evolves; render non-uniform.
- sine_gordon: kink-antikink collision stays finite with bounded energy; render non-uniform.
- ocean_wave: wave phase speed matches dispersion relation or amplitude increases energy; render non-uniform.
Keep all existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_wave17",
    "file": "README.md + CHANGELOG.md + docs/simulations-extended.md + docs/simulations.md",
    "role": "Document Wave 17 simulations (65 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations-extended.md`, and `docs/simulations.md`.
Read them and sim files `crates/aether-core/src/sims/{bloch,porous_flow,heat_engine,relativity}.rs` first.
Update counts to 65 registered simulations (all implemented); add accurate rows/sections for bloch, porous_flow, heat_engine, relativity (equations, controls, presets, metrics); add Wave 17 entry to CHANGELOG. Keep style consistent. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_experiments_wave17",
    "file": "docs/experiments.md",
    "role": "Add experiments for Wave 15-17 sims",
    "prompt": """Update ONLY `docs/experiments.md` (read it and new sim files first).
Add 3-4 guided experiment bullets each for shock_tube, heat_flow, stochastic_resonance, grav_wave, cahn_hilliard, sine_gordon, bloch, ocean_wave, porous_flow, heat_engine, relativity. Keep existing content intact and style consistent. Call finish immediately after edits."""
  },
  {
    "id": "ui_fav_filter",
    "file": "web/app.js",
    "role": "Add favorites-only filter toggle",
    "prompt": """Edit ONLY `web/app.js` (read sim list rendering, search, favorites code first).
Add a "Favorites only" filter toggle button in the left rail (near search or rail heading) that filters the simulation list to favorites when active, shows empty-state text when no favorites, persists state in memory (and localStorage optional), and exposes `setFavFilter(bool)` on `window.__aether`. Keep existing features and <= 1160 lines. Do NOT edit other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "ui_css_wave17",
    "file": "web/styles.css",
    "role": "Style favorites filter toggle and new UI",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Style the favorites-only filter button created by app.js (check exact class/ID), empty-state text, and new categories; ensure dark and paper theme contrast, mobile touch targets, min font-size 11px, no side-tab accent borders, no violet/lavender, no gradient text, no glass blur, no nested cards, no emoji. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_wave17",
    "file": "tests/wasm_abi.mjs + tests/ui_e2e.mjs",
    "role": "Expand E2E tests for 65 sims",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (read both first).
1. wasm_abi.mjs: update expected simulation count to >= 65.
2. ui_e2e.mjs: keep pause-before-loop fix and all checks; add smoke check for favorites-only filter button existing and toggling without throwing (restore state). Keep fast/reliable. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave17",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Add Wave 16/17 sims to convergence bench",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read it first).
Add convergence/conservation study entries for cahn_hilliard, sine_gordon, bloch, ocean_wave, porous_flow, heat_engine, relativity to `run_convergence()` JSON output matching existing style. Keep JSON valid and existing entries intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_physics_wave17",
    "file": "docs/physics.md",
    "role": "Update physics notes for Wave 15-17 sims",
    "prompt": """Update ONLY `docs/physics.md` (read it and new sim files first).
Add equation and numerical-method summaries for shock_tube, heat_flow, stochastic_resonance, grav_wave, cahn_hilliard, sine_gordon, bloch, ocean_wave, porous_flow, heat_engine, relativity. Keep existing content intact. Call finish immediately after edits."""
  },
]

async def run_task(t):
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{t["file"]}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`.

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
print(f"Completed {len(results)} Wave 17 tasks.")
