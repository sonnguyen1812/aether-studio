phase("Wave 18 — Spiral Galaxy, Phyllotaxis, Phonon Lattice, Relativistic Precession + Validation Wave17 + Docs + State Export UI + E2E + Bench")

TASKS = [
  {
    "id": "spiral_galaxy",
    "file": "crates/aether-core/src/sims/spiral_galaxy.rs",
    "role": "Rust sim: Spiral Galaxy Density Waves",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/spiral_galaxy.rs` (currently stub) with `SpiralGalaxySim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 2D density-wave spiral galaxy: stars orbit a central logarithmic potential plus a rotating m-armed spiral perturbation (Lin-Shu), velocity Verlet, trails; render via `render_drawlist` stars colored by age/arm phase + trails + central bulge. Pointer injects a velocity kick / satellite perturbation. Presets: grand_design, flocculent, barred, m51_interaction, ring. Controls: arm_count, pitch_angle, pattern_speed, perturbation, star_count, trail_length, time_scale, seed. Metrics: Pattern Speed, Arm Contrast, Mean Radius, Energy, Steps. Tests (3): circular rotation curve flat/bounded, spiral arms create density contrast, render emits finite segments/circles & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "phyllotaxis",
    "file": "crates/aether-core/src/sims/phyllotaxis.rs",
    "role": "Rust sim: Phyllotaxis Golden Angle",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/phyllotaxis.rs` (currently stub) with `PhyllotaxisSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=200 lines incl tests): spiral phyllotaxis growth: new primordia emitted from meristem at divergence angle (default golden angle 137.5077 deg), radius grows ~ sqrt(index) or with spiral pull; render via `render_drawlist` primordia circles colored by age (copper/cyan) + connecting spiral segments + center meristem. Pointer changes divergence angle / adds primordia burst. Presets: sunflower, fibonacci, vortex_flower, cactus, alternate_spiral. Controls: divergence_angle, growth_rate, particle_count, spiral_pull, color_mode, time_scale, seed. Metrics: Divergence Angle, Golden Error, Particle Count, Radius, Steps. Tests (3): golden angle produces low discrepancy / parastichy packing, changing angle changes pattern, render emits finite circles/segments & presets work.
STRICT LIMIT: <=200 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "phonon_lattice",
    "file": "crates/aether-core/src/sims/phonon_lattice.rs",
    "role": "Rust sim: 2D Phonon Lattice",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/phonon_lattice.rs` (currently stub) with `PhononLatticeSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 2D square lattice (12x12 masses) connected by nearest-neighbor springs, velocity Verlet with spring stiffness k and mass m, initial displacement pattern (standing mode sin(kx x) sin(ky y), Gaussian wavepacket, defect, random thermal). Render via `render_drawlist`: lattice sites displaced from equilibrium, springs as segments colored by strain, masses colored by displacement, plus dispersion inset omega(k) = 2*sqrt(k/m)*|sin(k*a/2)|. Pointer plucks a lattice site. Presets: acoustic_mode, optical_mode, wavepacket, defect, thermal_vibrations. Controls: stiffness, coupling, mass, mode_kx, mode_ky, temperature, damping, time_scale, seed. Metrics: Mode Frequency, Max Displacement, Kinetic Energy, Potential Energy, Steps. Tests (3): single mode oscillates at dispersion frequency 2*sqrt(k/m)*sin(k*a/2), energy finite/conserved without damping, render emits finite segments/circles & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "precession",
    "file": "crates/aether-core/src/sims/precession.rs",
    "role": "Rust sim: Relativistic Orbit Precession",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/precession.rs` (currently stub) with `PrecessionSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=230 lines incl tests): 2D relativistic orbit precession (Mercury/S2): RK4 integrating acceleration = -GM r/r^3 - gr_strength * GM * h^2 * r / r^5 (1/r^4 GR correction), trace rosette orbit + trails, central star, perihelion markers and precession angle. Pointer adds small velocity kick / changes eccentricity. Presets: mercury, s2_star, binary_pulsar, eccentric_comet, newtonian_control. Controls: gr_strength, eccentricity, semi_major, mass, time_scale, trail_length, seed. Metrics: Perihelion Advance, Orbital Period, Eccentricity, Energy, Steps. Tests (3): gr_strength=0 gives closed ellipse, gr_strength>0 gives positive perihelion advance, render emits finite segments/circles & presets work.
STRICT LIMIT: <=230 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave17",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for bloch, porous_flow, heat_engine, relativity",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY.
Read existing file and `crates/aether-core/src/sims/{bloch,porous_flow,heat_engine,relativity}.rs` first.
Add one test per sim matching exact public APIs/metrics:
- bloch: norm conserved and Bloch oscillation period/COM motion behaves as expected.
- porous_flow: flow finite and higher permeability increases flow rate.
- heat_engine: Carnot efficiency approaches 1-Tc/Th and work output positive.
- relativity: Doppler factor matches formula and wavefronts bunch ahead at high beta.
Keep all existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_wave18",
    "file": "README.md + CHANGELOG.md + docs/simulations-extended.md + docs/simulations.md",
    "role": "Document Wave 18 simulations (69 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations-extended.md`, and `docs/simulations.md`.
Read them and sim files `crates/aether-core/src/sims/{spiral_galaxy,phyllotaxis,phonon_lattice,precession}.rs` first.
Update counts to 69 registered simulations (all implemented); add accurate rows/sections for spiral_galaxy, phyllotaxis, phonon_lattice, precession (equations, controls, presets, metrics); add Wave 18 entry to CHANGELOG. Keep style consistent. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_experiments_wave18",
    "file": "docs/experiments.md",
    "role": "Add experiments for Wave 16-18 sims",
    "prompt": """Update ONLY `docs/experiments.md` (read it and new sim files first).
Add 3-4 guided experiment bullets each for cahn_hilliard, sine_gordon, bloch, ocean_wave, porous_flow, heat_engine, relativity, spiral_galaxy, phyllotaxis, phonon_lattice, precession (skip any already present). Keep existing content intact. Call finish immediately after edits."""
  },
  {
    "id": "ui_export_state",
    "file": "web/app.js",
    "role": "Add Export/Import State JSON",
    "prompt": """Edit ONLY `web/app.js` (read notebook export/import helpers, param state, URL serialization first).
Add Export State JSON button (downloads JSON with sim id, preset, colormap, seed, params, and notebook optional) and Import State JSON (file input that applies sim, colormap, params with validation and toast feedback) in the telemetry/export area; expose `exportStateJson()` on `window.__aether`. Keep existing features and <= 1220 lines. Do NOT edit other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "ui_css_wave18",
    "file": "web/styles.css",
    "role": "Style state export/import buttons",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Style the Export State / Import State buttons created by app.js in dark and paper themes; ensure mobile wrapping and touch targets; STRICT: all font-size >= 11px, no side-tab accent borders, no violet/lavender, no gradient text, no glass blur, no nested cards, no emoji; preserve focus-visible/reduced-motion. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_wave18",
    "file": "tests/wasm_abi.mjs + tests/ui_e2e.mjs",
    "role": "Expand E2E tests for 69 sims",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (read both first).
1. wasm_abi.mjs: update expected simulation count to >= 69.
2. ui_e2e.mjs: keep pause-before-loop fix and all checks; add smoke check that Export State button exists and clicking does not throw. Keep fast/reliable. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave18",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Add Wave 18 sims to convergence bench",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read it first).
Add convergence/conservation entries for spiral_galaxy, phyllotaxis, phonon_lattice, precession to `run_convergence()` JSON output matching existing style. Keep JSON valid and existing entries intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_benchmarks_wave18",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for 69 sims",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read them and `crates/aether-cli/src/bench.rs` first).
Update for 69 simulations and current CLI commands (bench, bench-suite, convergence, validate, metrics); describe how to measure WASM/UI frame cost and expected bottlenecks for heavy sims (seismic, mhd, gpe, percolation, cahn_hilliard). Do not fabricate measured numbers; label methodology/estimates. Call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 18 tasks.")
