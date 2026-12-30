phase("Wave 9 — Wildfire, Chaos Maps, Vortex, Soliton, EM Wave, Validation, Docs, UI Favorites/Recording")
log("Launching 9 parallel tasks")

TASKS = [
  {
    "id": "wildfire",
    "file": "crates/aether-core/src/sims/wildfire.rs",
    "role": "Rust sim: Wildfire Spread CA (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/wildfire.rs` (stub) with `WildfireSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Wildfire cellular automaton on terrain grid (~140x100): unburned fuel, burning, embers, ash, water/firebreak; spread probability from wind_dir/wind_speed, fuel_density, moisture, slope (heightmap noise); pointer paints firebreak/ignition; presets: Forest Fire, Wind-Driven, Firebreak Containment, Crown Fire, Island Volcano. Controls: wind_dir, wind_speed, moisture, fuel_density, slope_effect, ignition_rate, time_scale, seed, reset. Field rendering via render_field (terrain/fuel/fire/ash palette). Metrics: burning cells, burned fraction, perimeter, peak intensity, steps. Tests: fire spreads to adjacent fuel and leaves ash, moisture affects spread, render non-uniform finite.
STRICT LIMIT: <=270 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "chaos_map",
    "file": "crates/aether-core/src/sims/chaos_map.rs",
    "role": "Rust sim: Chaos Maps & Bifurcation",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/chaos_map.rs` (stub) with `ChaosMapSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: Discrete chaos maps studio: Logistic map bifurcation diagram (parameter sweep x_{n+1}=r x_n (1-x_n)), Lyapunov exponent curve, cobweb plot, Henon map, Standard map, Tent map; pointer selects parameter/r or nudges orbit; render via drawlist (bifurcation points, Lyapunov curve, cobweb lines) or field (density). Presets: Logistic Bifurcation, Period Doubling, Chaos & Windows, Henon Attractor, Cobweb Plot. Controls: map select, r/parameter, x0, iterations, transient, view select (bifurcation/cobweb/lyapunov), resolution, seed. Metrics: r, Lyapunov exponent, orbit mean, period/chaos flag, points plotted. Tests: logistic r=3.2 converges to fixed point, r=4 is chaotic (positive Lyapunov), r=2.8 period-1, render emits geometry.
STRICT LIMIT: <=300 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "vortex",
    "file": "crates/aether-core/src/sims/vortex.rs",
    "role": "Rust sim: 2D Point Vortex Dynamics",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/vortex.rs` (stub) with `VortexSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D ideal point vortex dynamics (Hamiltonian system: dx_i/dt = Σ_j Γ_j (y_i-y_j)/r², dy_i/dt = -Σ_j Γ_j (x_i-x_j)/r² with softened core), vortices with positive/negative circulation colored copper/cyanotype, trails, vortex merger/dipole/vortex street/ring; pointer adds vortex or stirs. Presets: Vortex Dipole, Karman Street, Ring Collapse, Random Turbulence, Merger Pair. Controls: vortex_count, circulation, softening, dt, trail_length, time_scale, seed, reset. Metrics: total circulation, Hamiltonian energy, momentum, max speed, steps. Tests: dipole translates at expected speed, opposite-sign pair conserved momentum, energy bounded, render emits circles/segments.
STRICT LIMIT: <=300 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "soliton",
    "file": "crates/aether-core/src/sims/soliton.rs",
    "role": "Rust sim: KdV Soliton Collisions",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/soliton.rs` (stub) with `SolitonSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 1D shallow-water / KdV equation soliton simulation: u_t + 6 u u_x + u_xxx = 0 (or Lax-Wendroff / split-step Fourier spectral solver with damping/forcing), showing two solitons collide elastically and preserve shapes, plus 2D field rendering (space-time waterfall/heatmap or 1D profile ribbon + space-time history), pointer injects pulse/soliton. Presets: Two-Soliton Collision, Single Soliton, Soliton Train, KdV Turbulence, Wave Breaking. Controls: amplitude1, amplitude2, dispersion, nonlinearity, viscosity/damping, dt, time_scale, mode select, seed. Field rendering via render_field (space-time kymograph or 2D field). Metrics: max amplitude, L2 energy/norm, momentum, peaks count, steps. Tests: single soliton moves at speed c=4*amplitude (or ~amplitude), two-soliton collision preserves shape/norm, finite bounds, render non-uniform.
STRICT LIMIT: <=300 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "em_wave",
    "file": "crates/aether-core/src/sims/em_wave.rs",
    "role": "Rust sim: 1D Maxwell EM Waves (FDTD)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/em_wave.rs` (stub) with `EmWaveSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 1D FDTD Maxwell equations (E_y, B_z, Yee grid) with dielectric layers (refractive index n, slab reflection/transmission, Fabry-Perot cavity, standing waves, absorbing boundary / Mur or PML-ish), pointer injects pulse or changes material; render 2D field showing E (copper) and B (cyanotype) waveforms + space-time kymograph or dielectric strip. Presets: Vacuum Pulse, Dielectric Slab, Fabry-Perot Cavity, Standing Wave, Impedance Mismatch. Controls: pulse_freq/width, n_dielectric, slab_width, source_mode (pulse/continuous), dt/CFL, damping, time_scale, seed. Field rendering via render_field. Metrics: E energy, B energy, total energy, reflection/transmission, steps. Tests: CFL stability and energy finite/bounded, pulse propagates at c, dielectric interface reflects/transmits, render non-uniform.
STRICT LIMIT: <=320 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave78",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Add validation tests for Wave 7/8 sims",
    "prompt": """Append validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (read existing file and `crates/aether-core/src/sims/{hard_disks,erosion,billiards,chladni,raymarch3d,falling_sand,celauto}.rs` first).
Add 7 tests (~150-220 lines total):
- hard_disks: momentum & kinetic energy conservation / bounded speed.
- erosion: terrain changes over steps and bounds hold.
- billiards: speed conserved, stays inside, bounces increase.
- chladni: nodal lines have lower amplitude than antinodes; render non-uniform.
- raymarch3d: renders non-uniform finite pixels.
- falling_sand: sand falls/piles; fire/water interaction works.
- celauto: Life blinker oscillates period 2; block still life stable.
Match exact public APIs/metrics from those files so tests compile and pass. Keep existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_perf_changelog",
    "file": "docs/performance.md + CHANGELOG.md + README.md",
    "role": "Write performance docs, changelog, update README",
    "prompt": """Create `docs/performance.md` and `CHANGELOG.md`, and update `README.md` ONLY (read existing README, docs/benchmarks.md, crates/aether-cli/src/main.rs, crates/aether-core/src/sims/mod.rs first).
1. `docs/performance.md` (~140-200 lines): performance architecture (Rust WASM linear memory zero-copy, field vs drawlist modes, internal resolution caps for heavy fields, spatial grids, Barnes-Hut, FFT), profiling commands (`aether-cli bench`/`bench-suite`/`convergence`), known limits.
2. `CHANGELOG.md` (~100-140 lines): factual changelog of versions/phases (core engine, 33+ simulations, anti-slop UI, Archive Paper theme, PWA, CLI, tests, docs).
3. Update `README.md`: list all current simulations (33+ grouped by category), new CLI commands (`convergence`, `bench-suite`, `gallery`, `check-all`), theme toggle, Lab Notebook, tests (`cargo test`, `wasm_abi.mjs`, `ui_e2e.mjs`). Plain factual prose, no fluff/emoji.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_sims_wave8",
    "file": "docs/simulations-extended.md",
    "role": "Append Wave 8 sim docs",
    "prompt": """Append documentation for 6 newer simulations to `docs/simulations-extended.md` ONLY (do not edit other files). Read existing file and `crates/aether-core/src/sims/{hard_disks,chladni,raymarch3d,falling_sand,wildfire,celauto}.rs` META/controls/presets (wildfire may be updated concurrently; describe standard wildfire CA if needed).
Append sections (~200-280 lines) for: Hard-Disk Molecular Dynamics, Chladni Plate Modes, 3D Raymarched Fractals, Falling Sand Automaton, Wildfire Spread CA, Cellular Automata Zoo. For each: equations, numerical method, controls table, presets, metrics, interaction tips, experiments. Plain factual prose. Call finish immediately after editing. Do NOT run cargo."""
  },
  {
    "id": "ui_favorites_record",
    "file": "web/app.js + web/sw.js",
    "role": "Add favorites, recents & telemetry recording UI",
    "prompt": """Enhance `web/app.js` and `web/sw.js` ONLY (do not edit index.html/styles.css).
Read `web/app.js` and `web/sw.js` first; use targeted `edit_file` calls (keep app.js <=900 lines).
Tasks:
1. Favorites & Recents: persist `aether-favorites-v1` (array of sim ids) and `aether-recent-v1` (last 6 sim ids) in localStorage. Add a small star toggle button (authored SVG star, stroke 1.8, class `fav-toggle`) next to active sim in header or sim selector; clicking toggles favorite. Render favorites first in sidebar under a "Favorites" group (using existing `.sim-item` / `.sim-group-label` classes); track recently used sims and add a "Recent" group at top. Reuse existing classes to avoid needing new CSS (minimal inline styles allowed only for star button color).
2. Telemetry Recording: add "Record" / "Stop" button in `.export-actions` (class `preset-btn`); when recording, sample plotHistory/metrics every ~200ms with elapsed time; Stop downloads CSV `aether-recording-<sim>-<ts>.csv` with columns time_s,metric_key,value. Show recording indicator text in button.
3. Keep existing features intact (Lab Notebook, help overlay, theme toggle, presets, shortcuts, window.__aether). Bump `web/sw.js` cache version to `aether-v4`.
Call finish immediately after edits. Do NOT run cargo."""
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
print(f"Completed {len(results)} Wave 9 tasks.")
