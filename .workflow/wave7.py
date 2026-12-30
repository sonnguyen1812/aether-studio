phase("Wave 7 — 4 New Sims (Hard Disks, Erosion, Billiards, Chladni) + Convergence + Lab Notebook + Docs")
log("Launching 9 parallel tasks")

TASKS = [
  {
    "id": "hard_disks",
    "file": "crates/aether-core/src/sims/hard_disks.rs",
    "role": "Rust sim: Hard-Disk Molecular Dynamics",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/hard_disks.rs` (stub) with `HardDisksSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D hard-disk molecular dynamics (elastic disk-disk and wall collisions, cell-list/grid or O(N^2) for N<=250, temperature scaling via velocity rescaling, speed histogram vs Maxwell-Boltzmann 2D distribution overlay, pressure/temperature/kinetic energy metrics). Presets: Gas Equilibrium, Heating, Cooling, Piston Compression, Lorentz Gas (fixed scatterers). Controls: particle_count, radius, temperature, piston/wall_speed, show_mb_curve, time_scale, seed, reset. Pointer adds impulse/heat. DrawList rendering: disks colored by speed (copper/cyanotype/sage), MB curve histogram overlay, container walls. Metrics: T, KE, pressure, collisions/step, mean speed. Tests: elastic collisions conserve total momentum & kinetic energy, speed distribution bounded, render emits circles/segments.
STRICT LIMIT: <=350 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "erosion",
    "file": "crates/aether-core/src/sims/erosion.rs",
    "role": "Rust sim: Hydraulic Terrain Erosion",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/erosion.rs` (stub) with `ErosionSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: Procedural terrain heightmap (fractal noise/diamond-square) + hydraulic droplet erosion: droplets fall, flow downhill, erode sediment based on speed/slope, deposit when slowing, evaporation; water map overlay; hillshading + colormap rendering via render_field. Presets: Alpine Peaks, Canyon River, Volcanic Island, Sand Dunes, Badlands. Controls: droplets_per_frame, erosion_rate, deposition_rate, evaporation, inertia, terrain_roughness, seed, reset. Pointer adds rain/erodes at cursor. Metrics: total eroded, sediment in transit, mean height, max height, river/droplet count, steps. Tests: erosion changes heightmap and lowers peaks / increases roughness variance, heights finite/bounded, render non-uniform.
STRICT LIMIT: <=350 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "billiards",
    "file": "crates/aether-core/src/sims/billiards.rs",
    "role": "Rust sim: Chaotic Billiards",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/billiards.rs` (stub) with `BilliardsSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D chaotic billiards: Sinai square with circular obstacle, Bunimovich stadium, circular, mushroom, and Sinai triangular; ball trajectories with elastic reflection off walls/obstacles, trail history, Lyapunov divergence between two nearby initial conditions, optional Poincaré section points on boundary. Pointer launches/perturbs ball. Presets: Sinai Billiard, Stadium (Bunimovich), Circular (integrable), Mushroom, Lyapunov Pair. Controls: table select, ball_speed, obstacle_radius, trail_length, show_pair, show_section, time_scale, seed. DrawList rendering: table walls, obstacle, trajectory trails, balls, Poincaré scatter. Metrics: speed, bounces, Lyapunov/divergence, wall hits. Tests: speed conserved, stays inside table, nearby trajectories diverge in chaotic table, render emits segments.
STRICT LIMIT: <=350 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "chladni",
    "file": "crates/aether-core/src/sims/chladni.rs",
    "role": "Rust sim: Chladni Plate Modes",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/chladni.rs` (stub) with `ChladniSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 2D vibrating plate eigenmodes / Chladni figures: rectangular plate modes sin(m*pi*x/Lx)*sin(n*pi*y/Ly) plus circular plate Bessel-like modes, modal superposition with excitation frequency/damping and sand particles settling toward nodal lines (gradient descent of |amplitude|). Render mode amplitude via render_field (copper/cyanotype) or sand density; pointer excites/drives plate. Presets: Rectangular (m,n) modes, Square Symmetry, Circular Plate, Superposition, High-Frequency Sand. Controls: mode_m, mode_n, shape select (rect/circle), frequency, damping, superposition, sand_particles, time_scale, seed. Field rendering of amplitude or sand density via render_field. Metrics: mode (m,n), frequency, nodal fraction, sand concentration, energy. Tests: nodal lines have near-zero amplitude for pure mode, sand moves toward nodes, render non-uniform and finite.
STRICT LIMIT: <=350 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "cli_bench",
    "file": "crates/aether-cli/src/bench.rs + crates/aether-cli/src/main.rs",
    "role": "CLI benchmark & convergence suite",
    "prompt": """Create `crates/aether-cli/src/bench.rs` and wire it into `crates/aether-cli/src/main.rs` ONLY (do not edit other files). Read existing `main.rs` and `aether-core` exports first.
Add subcommands:
- `convergence`: run numerical convergence studies and print JSON/table:
  * RK4 harmonic oscillator error vs dt (dt = 0.2, 0.1, 0.05, 0.025) -> observed order should be ~4.
  * Velocity Verlet energy drift vs dt on harmonic oscillator -> bounded/2nd order.
  * FFT round-trip error and timing scaling.
  * NBody figure-8 energy drift over steps.
- `bench-suite [steps]`: extended benchmark across all sims with min/median/mean ms per step (run 3 repeats), render ms, and peak memory proxy (output buffer bytes); print JSON array.
Keep existing commands (`list`, `meta`, `run`, `bench`, `report`, `fuzz`, `validate`, `render`, `gallery`, `check-all`) working.
Use only std + aether-core. STRICT LIMIT: keep changes concise (<=300 new lines in bench.rs, main.rs <=450 lines total). After edits, IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "convergence_tests",
    "file": "crates/aether-core/tests/convergence.rs",
    "role": "Numerical convergence integration tests",
    "prompt": """Create `crates/aether-core/tests/convergence.rs` ONLY (new file; do not edit existing files).
Read `crates/aether-core/src/math/{ode,fft}.rs` and `sims/nbody.rs` first.
Write ~150-220 lines of rigorous numerical tests:
- RK4 convergence order: integrate harmonic oscillator with dt halving (0.2, 0.1, 0.05, 0.025), compute log2(error_ratio) average order ~4 (assert > 3.5).
- Velocity Verlet energy conservation: harmonic oscillator energy drift decreases ~4x when dt halves, and bounded over long run.
- FFT accuracy & inverse round-trip for sizes 16, 64, 256; verify Parseval energy conservation; verify 2D FFT round-trip.
- NBody figure-8 energy drift stays small (<2%) and decreases when dt halved (or stays bounded).
- Quantum norm conservation over 100 steps.
- Barnes-Hut: compare NBody force accuracy? (private methods not accessible; instead verify solar system energy drift with theta 0.3 vs 0.9 both bounded and theta=0.3 more accurate or comparable).
Ensure tests compile and pass conceptually; read exact public APIs before writing. STRICT LIMIT <=230 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "lab_notebook",
    "file": "web/app.js + web/sw.js",
    "role": "Add Lab Notebook & preset cycling to UI",
    "prompt": """Enhance `web/app.js` and `web/sw.js` ONLY (do not edit index.html/styles.css).
Read `web/app.js` and `web/sw.js` first; use targeted `edit_file` calls (keep app.js <=760 lines).
Tasks:
1. Lab Notebook (localStorage key `aether-notebook-v1`): dynamically add a "Lab Notebook" section in `.rail-right` (after Export or at bottom) with buttons "Save Snapshot", "Export Notebook JSON", "Clear". Save current {timestamp, sim, params, plotHistory summary, metrics summary} to localStorage; render saved snapshots as compact list with Restore and Delete buttons. Restoring switches sim, applies params, resets, updates UI controls/URL.
2. Add "Randomize Params" button in `.export-actions` that sets random valid values for all range controls of current sim (skip seed), updates DOM inputs and sim params, resets, updates URL.
3. Add preset cycling with `[` and `]` keys and a "Next Preset" button; keep Space/R/./F/? shortcuts.
4. Bump `web/sw.js` cache version to `aether-v2` and include `./favicon.svg` and font files in precache list.
5. Keep `window.__aether` API and add `getNotebook()`.
After edits, IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "ui_css_notebook",
    "file": "web/styles.css",
    "role": "Style Lab Notebook & new controls",
    "prompt": """Refine ONLY `web/styles.css` (do not edit other files). Read `web/styles.css` and `web/app.js` first.
Tasks:
- Add clean anti-slop styles for dynamically created Lab Notebook section (`.notebook-section`, `.notebook-list`, `.notebook-item`, `.notebook-meta`, `.notebook-actions`), snapshot buttons, and any status text.
- STRICT: every functional font-size >= 11px.
- Keep Oxidized Copper & Cyanotype palette; no violet/lavender, no gradient text, no glass blur decoration, no side-tab borders, no nested cards, no emoji.
- Maintain focus-visible, reduced-motion, responsive rules.
After edits, IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "docs_extended",
    "file": "docs/simulations-extended.md + docs/design.md",
    "role": "Write extended simulation docs & design system",
    "prompt": """Create `docs/simulations-extended.md` and `docs/design.md` ONLY (new files; do not edit other files).
Read `docs/simulations.md`, `web/styles.css`, and skim `crates/aether-core/src/sims/*.rs` META/controls for the newer sims.
1. `docs/simulations-extended.md` (~300-450 lines): document the newer simulations not covered in docs/simulations.md: rayoptics, kuramoto, dla, orbital3d, electrostatic, sph, physarum, lenia, blackhole, traffic, epidemic, galton, hard_disks, erosion, billiards, chladni. For each: equations, numerical method, key controls, presets, metrics, interaction tips.
2. `docs/design.md` (~120-200 lines): Aether Studio design system: Oxidized Copper & Cyanotype palette tokens, typography (Newsreader + IBM Plex Sans + IBM Plex Mono self-hosted), spacing/hairline/radius scale, component rules, motion/reduced-motion, accessibility (11px floor, focus-visible, contrast), and explicit anti-AI-slop rules (no violet/lavender, no gradient text, no glass decoration, no side-tab borders, no nested cards, no emoji icons, real SVG icons).
Plain factual prose, no fluff. Call finish when written."""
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
print(f"Completed {len(results)} Wave 7 tasks.")
