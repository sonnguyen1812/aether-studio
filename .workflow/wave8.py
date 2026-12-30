phase("Wave 8 — 3D Raymarching, Falling Sand, Wildfire, Cellular Automata Zoo, Paper Theme, E2E Suite, Docs")
log("Launching 9 parallel tasks")

TASKS = [
  {
    "id": "raymarch3d",
    "file": "crates/aether-core/src/sims/raymarch3d.rs",
    "role": "Rust sim: 3D Raymarched Fractals",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/raymarch3d.rs` (stub) with `Raymarch3dSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 3D raymarched SDF / fractal studio: Mandelbulb (power 8), Mandelbox, Menger sponge, Torus Knot / gyroid, sphere-tracing with lighting/shadow/ambient occlusion approximations, orbit camera (pointer drag yaw/pitch, wheel zoom), palette/copper-cyanotype lighting. Render field at capped internal resolution (e.g. <=200px wide) scaled to output via render_field. Presets: Mandelbulb, Mandelbox, Menger Sponge, Gyroid, Torus Knot. Controls: shape select, power/scale, detail_steps, camera_yaw, camera_pitch, zoom, light_intensity, time_scale/auto_rotate, seed. Metrics: shape, raymarch steps avg, distance, camera yaw/pitch, steps. Tests: sphere/mandelbulb renders non-uniform finite pixels, pointer rotates/zooms, presets apply.
STRICT LIMIT: <=340 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "falling_sand",
    "file": "crates/aether-core/src/sims/falling_sand.rs",
    "role": "Rust sim: Falling Sand Cellular Automaton",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/falling_sand.rs` (stub) with `FallingSandSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Falling-sand cellular automaton on grid (~140x100): elements empty, sand, water, wall/stone, oil, fire, steam, plant; rules for gravity, sand pile slope, water flow/spread, fire burns oil/plant and evaporates water, steam rises and condenses; pointer paints selected material (brush radius), right/alternate clears. Presets: Hourglass, Waterfall, Terrarium, Volcano, Oil & Fire, Sandbox. Controls: material select, brush_radius, gravity/steps_per_frame, wind, temperature/life, time_scale, seed, clear. Field rendering with distinct palette colors via render_field (direct RGBA). Metrics: sand/water/fire counts, active cells, steps, mean fill. Tests: sand falls and piles, water flows, fire extinguishes or spreads appropriately, render non-uniform and finite.
STRICT LIMIT: <=380 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "wildfire",
    "file": "crates/aether-core/src/sims/wildfire.rs",
    "role": "Rust sim: Wildfire Spread CA",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/wildfire.rs` (stub) with `WildfireSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Wildfire cellular automaton on terrain grid (~140x100): states unburned fuel, burning, embers, ash, water/firebreak; spread probability based on wind direction/strength, fuel density, moisture, terrain slope (use noise heightmap); ember spotting, firebreak painting with pointer, rain/extinguish. Presets: Forest Fire, Wind-Driven, Firebreak Containment, Crown Fire, Island Volcano. Controls: wind_dir, wind_speed, moisture, fuel_density, slope_effect, ignition_rate, time_scale, seed, reset. Field rendering via render_field (terrain/fuel/active fire/ash palette). Metrics: burning cells, burned fraction, perimeter, peak intensity, steps. Tests: fire spreads to adjacent fuel and leaves ash, moisture/high wind affects spread, render non-uniform.
STRICT LIMIT: <=340 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "celauto",
    "file": "crates/aether-core/src/sims/celauto.rs",
    "role": "Rust sim: Cellular Automata Zoo",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/celauto.rs` (stub) with `CelautoSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Cellular automata zoo on toroidal grid (~140x100): Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld, Langton's Ant; pointer paints live cells/wires; patterns presets (glider gun, pulsar, random soup, Wireworld diode, Rule 110 ether). Controls: rule select, cell_size/resolution, speed/time_scale, density, seed, wrap, clear/step. Field rendering via render_field with crisp colors. Metrics: live cells, generation, rule name, activity, entropy. Tests: Life blinker oscillates period 2, block still life stable, Rule 110 renders non-uniform, render works.
STRICT LIMIT: <=350 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "ui_css_theme",
    "file": "web/styles.css",
    "role": "Add Archive Paper light theme CSS",
    "prompt": """Add a light "Archive Paper" theme to `web/styles.css` ONLY (do not edit other files). Read `web/styles.css` and `web/index.html` first.
Tasks:
- Add `[data-theme="paper"]` variable overrides on `:root` / `html[data-theme="paper"]`: warm paper background (#f2ede2), surface (#e8e1d3), surface-2 (#dfd6c6), ink/stage (#f7f3ea), text (#1d2226), muted (#5d6668), line (#cfc6b6), line-strong (#a89d89), copper (#9a561c), copper-dim (#7a4314), cyanotype (#226c82), sage (#3f7a4c), terracotta (#a84533). Ensure contrast >= 4.5:1 for body text, controls, labels, metrics.
- Override any hardcoded dark colors in canvas overlays, inputs, selects, buttons, scrollbars, help dialog, toast, plot canvas background for `[data-theme="paper"]` so the light theme looks like a clean scientific journal / archival instrument (no dark remnants, no glass blur, no gradient text, no violet).
- STRICT: all functional font-size >= 11px; keep reduced-motion and responsive rules.
After edits, IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "ui_app_theme",
    "file": "web/app.js + web/sw.js",
    "role": "Add theme toggle & bump SW cache",
    "prompt": """Add theme toggle to `web/app.js` and bump `web/sw.js` cache version ONLY (do not edit index.html/styles.css).
Read `web/app.js` and `web/sw.js` first; use targeted edits (app.js <=820 lines).
Tasks:
1. Theme toggle: on load read `localStorage.getItem('aether-theme')` (default dark/observatory); if 'paper', set `document.documentElement.dataset.theme = 'paper'`. Dynamically create a theme toggle button in `.topbar-right` (before `.transport` or inside topbar) with authored SVG sun/moon icon (stroke 1.8) and aria-label/title "Toggle light/dark theme". Clicking toggles between dark and paper, updates `document.documentElement.dataset.theme` (remove attribute for dark or set 'paper'), saves to localStorage, updates button label/icon.
2. Ensure plot canvas colors adapt: in drawPlot(), read CSS variables via getComputedStyle for background/grid/line or use theme-aware colors when `data-theme="paper"`.
3. Bump sw.js cache name to `aether-v3`.
After edits, IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "hard_disks",
    "file": "crates/aether-core/src/sims/hard_disks.rs",
    "role": "Rust sim: Hard-Disk Molecular Dynamics (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/hard_disks.rs` (stub) with `HardDisksSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D hard-disk molecular dynamics (elastic disk-disk and wall collisions, temperature/velocity rescaling, speed histogram vs 2D Maxwell-Boltzmann curve, pressure/temperature/kinetic energy metrics). Presets: Gas Equilibrium, Heating, Cooling, Piston Compression, Lorentz Gas. Controls: particle_count, radius, temperature, show_mb_curve, time_scale, seed, reset. Pointer adds impulse. DrawList: disks colored by speed (copper/cyanotype/sage), MB curve overlay, walls. Metrics: T, KE, pressure, collisions, mean speed. Tests: elastic collisions conserve momentum & KE, speed bounded, render emits circles/segments.
STRICT LIMIT: <=290 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "chladni",
    "file": "crates/aether-core/src/sims/chladni.rs",
    "role": "Rust sim: Chladni Plate Modes (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/chladni.rs` (stub) with `ChladniSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 2D vibrating plate eigenmodes / Chladni figures: rectangular modes sin(m*pi*x)*sin(n*pi*y) + circular Bessel-like modes, modal superposition, sand particles settling toward nodal lines (gradient descent of |amplitude|), field rendering via render_field. Presets: Rectangular Modes, Square Symmetry, Circular Plate, Superposition, High-Frequency Sand. Controls: mode_m, mode_n, shape select, frequency, damping, superposition, sand_particles, time_scale, seed. Pointer drives/excites plate. Metrics: mode, frequency, nodal fraction, sand concentration, energy. Tests: nodal lines near-zero amplitude, sand moves toward nodes, render non-uniform finite.
STRICT LIMIT: <=290 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "e2e_suite",
    "file": "tests/ui_e2e.mjs + tools/check-all.ps1",
    "role": "Automated UI E2E & check-all pipeline",
    "prompt": """Create `tests/ui_e2e.mjs` and `tools/check-all.ps1` ONLY (new files; do not edit other files).
Read `web/app.js` (for window.__aether API), `tools/build-wasm.ps1`, `tools/credit_watch.ps1`, and `tests/wasm_abi.mjs`.
1. `tests/ui_e2e.mjs` (Node 22+ ESM, zero deps): spawns `dev-browser --timeout 120 run <temp_script>` where temp script is written to os.tmpdir() and opens `http://127.0.0.1:4173/` (expects aether-server running; optionally spawns `target/release/aether-server.exe` if port closed? Better: check if server responds via fetch; if not, print clear instruction to start server and exit 1). The dev-browser script: loads page, collects pageerror/console errors, iterates through all sims via window.__aether.selectSim, verifies each sim loads and has presets/controls and metrics, tests clicking play/pause/step/reset, tests help overlay (`?`), verifies min computed font-size >= 11px, checks export/copy/randomize buttons exist, returns JSON summary. Node script parses output and exits non-zero on any failure. Print concise PASS summary.
2. `tools/check-all.ps1`: runs (with $env:PATH including cargo bin): `cargo test --workspace`; `tools/build-wasm.ps1`; `node tests/wasm_abi.mjs`; optionally `cargo build --release -p aether-cli -p aether-server`; prints summary and stops on error.
STRICT LIMIT: concise (~140 lines each). Write files then IMMEDIATELY call finish. Do NOT run cargo."""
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
print(f"Completed {len(results)} Wave 8 tasks.")
