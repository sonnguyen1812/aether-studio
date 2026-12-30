phase("Wave 6 — SPH, Quantum Upgrade, 4 New Sims, PWA/UI Polish, CLI Gallery")
log("Launching 9 parallel tasks: sph, quantum, blackhole, traffic, epidemic, galton, app.js+sw.js, styles.css, cli gallery")

TASKS = [
  {
    "id": "sph",
    "file": "crates/aether-core/src/sims/sph.rs",
    "role": "Rust sim: SPH Fluid Particles",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/sph.rs` (stub) with `SphSim`.
Read `crates/aether-core/src/engine/mod.rs`, `drawlist.rs`, `sims/nbody.rs` first.
Spec: 2D Smoothed Particle Hydrodynamics (SPH) with spatial grid neighbor search, Poly6 density kernel, Spiky pressure gradient, viscosity, gravity, boundary walls, pointer stirring force. Presets: Dam Break, Droplet Impact, Fountain, Wave Pool, Two Cluster Collision. Controls: particle_count, smoothing_radius, stiffness, viscosity, gravity, dt, time_scale, damping. DrawList: particles colored by speed/pressure, boundary frame. Metrics: particles, kinetic energy, mean speed, density range, steps. Tests: particles finite/bounded, dam break spreads, render emits circles.
STRICT LIMIT: <=290 lines, concise! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "quantum",
    "file": "crates/aether-core/src/sims/quantum.rs",
    "role": "Upgrade Quantum Wave Packet",
    "prompt": """Upgrade ONLY `crates/aether-core/src/sims/quantum.rs` (read existing first).
STRICT LIMIT: keep file <=340 lines total; use targeted `edit_file` calls (do NOT rewrite the whole file).
Enhancements:
- Add 2 new potential modes/presets: "resonant_double_barrier" and "triple_slit" (or "ring_trap").
- Add 1-2 extra controls (e.g. barrier_width, phase_kick) and 2 new presets in PRESETS.
- Add one observable metric: probability flux / transmitted fraction through barrier region (computed in metrics()).
- Keep all existing controls, presets, tests passing; add 1 concise test for the new preset/mode.
After edits, IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "blackhole",
    "file": "crates/aether-core/src/sims/blackhole.rs",
    "role": "Rust sim: Gravitational Lensing",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/blackhole.rs` (stub) with `BlackHoleSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: 2D gravitational lensing & photon ring visualizer: per-pixel ray bending around a Schwarzschild black hole using approximate geodesic deflection (or integrated photon orbit equations) over a background starfield / accretion disk; shadow disk, photon ring, Einstein ring, accretion disk with Doppler beaming (copper/cyanotype palette). Presets: Starfield Lens, Einstein Ring, Accretion Disk, Binary Black Hole, Extreme Spin/Shadow. Controls: mass, disk_intensity, disk_tilt, starfield_density, camera_zoom, color_shift, photon_ring, seed. Pointer pans/zooms. Render field at capped internal resolution (e.g. <=220px wide scaled to width/height) via render_field. Metrics: lensing deflection, shadow radius, disk flux, render ms? (no timing in wasm), steps. Tests: shadow center dark, Einstein ring/deflection increases with mass, render non-uniform and finite.
STRICT LIMIT: <=330 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "traffic",
    "file": "crates/aether-core/src/sims/traffic.rs",
    "role": "Rust sim: Traffic Flow CA",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/traffic.rs` (stub) with `TrafficSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Nagel-Schreckenberg traffic cellular automaton on multi-lane ring/road (e.g. 4 lanes x 160 cells or 2 lanes) with autonomous vehicle fraction, speed limits, random braking probability, lane-change/accident option, density control. Render lanes as colored cars (by speed, autonomous cyanotype vs human copper) on dark road via render_field (pixel scaling). Presets: Free Flow, Critical Density, Traffic Jam, Autonomous Mix, Phantom Jam (accident). Controls: density, v_max, brake_prob, lanes, autonomous_fraction, lane_change, time_scale, seed. Metrics: average speed, flow (cars/cell*step), jam fraction, density, steps. Tests: free flow speed near v_max, jam at high density, finite render non-uniform.
STRICT LIMIT: <=320 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "epidemic",
    "file": "crates/aether-core/src/sims/epidemic.rs",
    "role": "Rust sim: Spatial Epidemic SIR",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/epidemic.rs` (stub) with `EpidemicSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Spatial SIR/SEIR epidemic cellular/agent simulation on grid (~120x90): susceptible/infected/recovered/ vaccinated states, infection probability, recovery time, mobility/random movement, vaccination fraction, reinfection toggle, R0 estimate, active cases, peak, herd immunity. Pointer infects/isolates region. Presets: COVID-like Wave, Fast Flu, High Vaccination, Superspreader Hub, Second Wave / Reinfection. Controls: transmission, recovery_steps, mobility, vaccination, initial_infected, reinfection, time_scale, seed. Field rendering via render_field with distinct colors for S/I/R/V (using custom palette, not colormap? render_field can write direct RGBA or map scalar state). Metrics: S, I, R, Reff, peak, steps. Tests: epidemic spreads then declines with recovery, vaccination reduces peak, render works.
STRICT LIMIT: <=340 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "galton",
    "file": "crates/aether-core/src/sims/galton.rs",
    "role": "Rust sim: Galton Board & Monte Carlo",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/galton.rs` (stub) with `GaltonSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: Interactive Galton board / bean machine + Monte Carlo demonstration: balls fall through triangular peg grid with random left/right deflection (probability bias control), collect into bins forming binomial/Gaussian histogram, overlay theoretical normal curve, optional Monte Carlo Pi / 2D random walk mode preset. Presets: Fair Galton, Biased Board, Wide Board, Gaussian Fit, Monte Carlo Pi. Controls: rows, balls_per_frame, bias, gravity/speed, show_curve, mode/preset, seed, reset. DrawList rendering: pegs, falling balls, histogram bars (copper bars, cyanotype theoretical curve), labels? no text needed. Metrics: balls landed, mean bin, std dev, max bin, chi-square error vs normal. Tests: fair board symmetric mean ~ center, bias shifts mean, render emits circles/segments, deterministic with seed.
STRICT LIMIT: <=350 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "ui_app_pwa",
    "file": "web/app.js + web/sw.js",
    "role": "Upgrade UI logic + PWA offline",
    "prompt": """Enhance `web/app.js` and create `web/sw.js` ONLY (do not edit index.html/styles.css).
Read `web/app.js` and `web/index.html` first. Use targeted `edit_file` calls on app.js (do NOT rewrite whole file; keep <=650 lines).
Tasks:
1. Create `web/sw.js`: simple offline-first service worker caching `./`, `./index.html`, `./styles.css`, `./app.js`, `./aether_core.wasm`, fonts; cache-first with network fallback, version cache name `aether-v1`, cleanup old caches on activate.
2. In `web/app.js`:
   - Register service worker (`navigator.serviceWorker?.register('./sw.js')`) on load.
   - Add keyboard `?` toggling a help overlay div created dynamically in JS (shows keyboard shortcuts, controls, physics note from current sim description; close on Escape or button).
   - Add "Copy URL" and "Randomize Seed" buttons dynamically in `.export-actions` (Copy URL uses navigator.clipboard.writeText(location.href) with fallback; Randomize Seed sets `seed` param to random 1..9999, updates slider/value, calls setParamF64, resets).
   - Improve preset active state tracking and URL hash param persistence (ensure all controls sync back to DOM on hash load).
   - Keep `window.__aether` API intact and add `getParams()`.
After edits, IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "ui_css_round2",
    "file": "web/styles.css",
    "role": "Polish CSS for help overlay & new controls",
    "prompt": """Refine ONLY `web/styles.css` (do not edit other files). Read `web/index.html`, `web/styles.css`, `web/app.js` first.
Tasks:
- Add clean anti-slop styles for dynamically created help overlay (`.help-overlay`, `.help-dialog`, `.help-close`), copy URL / randomize seed buttons, toast notification if any.
- STRICT: all functional font-size >= 11px.
- Keep Oxidized Copper & Cyanotype palette, no violet/lavender, no glass blur decoration, no gradient text, no emoji, no nested cards.
- Ensure focus-visible, reduced-motion, responsive (<=760px, 44px touch targets) hold.
After edits, IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "cli_gallery",
    "file": "crates/aether-cli/src/main.rs",
    "role": "Expand CLI with gallery export",
    "prompt": """Expand ONLY `crates/aether-cli/src/main.rs` (read existing file first; keep all existing commands working).
Add:
- `gallery [out_dir]`: for every sim in all_meta, create engine 480x360, apply first preset if any, step 45 frames, render with sim's default_colormap; if render_mode==0 write PPM frame to `<out_dir>/<id>.ppm`; if render_mode==1 write a JSON summary `<out_dir>/<id>.json` with metrics and buffer lengths (or rasterize simple white dots? JSON summary is fine). Also write `<out_dir>/index.html` listing all sims with embedded metadata and links to frames.
- `check-all`: run create + 15 steps + render + metrics JSON validity for all sims, print PASS/FAIL per sim, exit non-zero on failure.
Use only std + aether-core. STRICT LIMIT: <=380 lines. Write in ONE write_file call or targeted edits, then IMMEDIATELY call finish. Do NOT run cargo."""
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
print(f"Completed {len(results)} Wave 6 tasks.")
