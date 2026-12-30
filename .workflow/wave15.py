phase("Wave 15 — Shock Tube, Heat Flow, Stochastic Resonance, Gravitational Waves + Validation Wave14 + Docs + Notebook UI + E2E")

TASKS = [
  {
    "id": "shock_tube",
    "file": "crates/aether-core/src/sims/shock_tube.rs",
    "role": "Rust sim: 1D Euler Shock Tube",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/shock_tube.rs` (currently stub) with `ShockTubeSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 1D compressible Euler equations (rho, rho*u, E) on 256 cells with HLL or Rusanov finite-volume flux, gamma=1.4, CFL substeps; kymograph history (density over time) + bottom density waveform rendered via `render_field` (like soliton/em_wave). Pointer injects pressure pulse. Presets: sod, blast_wave, shu_osher, strong_shock, contact_discontinuity. Controls: left_rho, left_p, right_rho, right_p, gamma, dt, time_scale, seed. Metrics: Max Density, Max Pressure, Shock Speed, CFL, Steps. Tests (3): Sod shock tube preserves positivity and forms shock/contact/rarefaction, strong shock moves faster, render non-uniform finite & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "heat_flow",
    "file": "crates/aether-core/src/sims/heat_flow.rs",
    "role": "Rust sim: 2D Heat Conduction",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/heat_flow.rs` (currently stub) with `HeatFlowSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 2D heat equation ∂T/∂t = ∇·(k(x,y) ∇T) + source on 64x64 or 96x96 grid, explicit finite differences with stable substeps, heterogeneous conductivity map (composite wall, circular inclusion, heat sink), pointer adds heat/cold brush. Render via `render_field` temperature colormap (mode temperature/conductivity/flux). Presets: uniform_rod, composite_wall, heat_sink, moving_source, cold_spot. Controls: conductivity, diffusivity, source_strength, sink_temp, view_mode (select), time_scale, resolution, seed. Metrics: Mean Temp, Max Temp, Min Temp, Gradient Energy, Steps. Tests (3): heat spreads and gradient decays, steady sink limits max temp, finite/non-uniform render & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "stochastic_resonance",
    "file": "crates/aether-core/src/sims/stochastic_resonance.rs",
    "role": "Rust sim: Stochastic Resonance",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/stochastic_resonance.rs` (currently stub) with `StochasticResonanceSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): ensemble of 120-300 particles in double-well potential V(x)=barrier*(x^2 - x0^2)^2/x0^4 - drive_amp*x*cos(2*pi*drive_freq*t) with damping and Gaussian noise sqrt(2*noise*dt); Euler-Maruyama/Verlet; render via `render_drawlist`: particles colored by well (copper/cyan), trails, time-series inset of ensemble mean x(t) and drive signal. Pointer kicks particles left/right. Presets: stochastic_resonance, bistable_switch, periodic_escapes, kramers_escape, synchronization. Controls: drive_amp, drive_freq, noise, barrier, damping, particle_count, trail_length, time_scale, seed. Metrics: Switching Rate, Mean Position, Synchronization, Energy, Steps. Tests (3): higher noise increases escape/switching, resonant drive increases synchronization vs no drive, render emits finite segments/circles & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "grav_wave",
    "file": "crates/aether-core/src/sims/grav_wave.rs",
    "role": "Rust sim: Gravitational Waves Chirp",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/grav_wave.rs` (currently stub) with `GravWaveSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): compact binary inspiral gravitational-wave chirp: analytic Newtonian/Peters orbit with separation a(t), orbital frequency f_orb ~ a^(-3/2), strain amplitude h ~ (M/a) and quadrupole polarization; render via `render_field` as 2D quadrupole strain pattern (sum of cos(2*phi) cross and plus polarization rings centered on binary) with chirp waveform strip at bottom; pointer adjusts binary phase/separation. Presets: binary_inspiral, chirp, ringdown, circular_orbit, extreme_mass_ratio. Controls: mass1, mass2, eccentricity, distance, frequency_scale, time_scale, view_mode (select), seed. Metrics: GW Frequency, Strain Amplitude, Chirp Rate, Separation, Steps. Tests (3): frequency increases during inspiral (chirp), strain finite and decays with distance, render non-uniform finite & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave14",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for molecular_dynamics, plasma_pic, quasicrystal, airfoil",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY.
Read existing file and `crates/aether-core/src/sims/{molecular_dynamics,plasma_pic,quasicrystal,airfoil}.rs` first.
Add one test per sim matching exact public APIs/metrics:
- molecular_dynamics: crystal stays ordered / temperature regulated near target.
- plasma_pic: plasma oscillation frequency near omega_p and Landau damping decays coherent mode.
- quasicrystal: 5-fold pattern symmetry/peaks and diffraction mode non-uniform.
- airfoil: positive lift coefficient for positive AoA and zero lift at zero AoA for symmetric foil.
Keep all existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_wave15",
    "file": "README.md + CHANGELOG.md + docs/simulations-extended.md + docs/simulations.md",
    "role": "Document Wave 15 simulations (57 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations-extended.md`, and `docs/simulations.md`.
Read them and sim files `crates/aether-core/src/sims/{shock_tube,heat_flow,stochastic_resonance,grav_wave}.rs` first.
Update counts to 57 registered simulations (all implemented); add accurate rows/sections for shock_tube, heat_flow, stochastic_resonance, grav_wave (equations, controls, presets, metrics); add Wave 15 entry to CHANGELOG. Keep style consistent. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_user_guide",
    "file": "docs/user-guide.md",
    "role": "Update user guide for new UI features",
    "prompt": """Update ONLY `docs/user-guide.md` (read it and `web/index.html`/`web/app.js` first).
Document the current studio features: 53+ simulations, search, favorites (S shortcut), recents, presets, Copy Metrics CSV button, Export PNG/CSV, Copy URL, Randomize Seed/Params, Lab Notebook snapshots, telemetry recording CSV, theme toggle (T shortcut), mobile panel toggles, FPS badge, help overlay (?), keyboard shortcuts, and offline service worker. Keep existing structure; remove stale claims. Call finish immediately after edits."""
  },
  {
    "id": "ui_notebook_export",
    "file": "web/app.js",
    "role": "Add notebook export/import JSON",
    "prompt": """Edit ONLY `web/app.js` (read notebook functions and DOM creation first).
Add Export Notebook (download JSON of saved notebook snapshots) and Import Notebook (file input parsing JSON, validating shape, merging snapshots, saving to localStorage, re-rendering list) buttons in the notebook section, with toast feedback and error handling. Preserve existing features and `window.__aether` API; keep file <= 1080 lines. Do NOT edit other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "ui_css_wave15",
    "file": "web/styles.css",
    "role": "Style notebook export/import and new UI",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Add clean dark and `[data-theme="paper"]` styles for notebook export/import buttons (check class names in app.js), ensure layout wraps cleanly on mobile and font-size >= 11px everywhere. STRICT craft floor: no side-tab accent borders, no violet/lavender, no gradient text, no glass blur, no nested cards, no emoji; keep focus-visible and reduced-motion. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_wave15",
    "file": "tests/wasm_abi.mjs + tests/ui_e2e.mjs",
    "role": "Expand E2E tests for 57 sims",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (read both first).
1. wasm_abi.mjs: update expected simulation count to >= 57.
2. ui_e2e.mjs: keep pause-before-loop fix and all existing checks; add smoke checks for notebook export/import buttons existing and T/S shortcuts not throwing. Keep fast/reliable. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave15",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Add Wave 14/15 sims to convergence bench",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read it first).
Add convergence/conservation study entries for molecular_dynamics, plasma_pic, quasicrystal, airfoil, shock_tube, heat_flow, stochastic_resonance, grav_wave to `run_convergence()` JSON output, matching the existing style. Keep JSON valid and existing entries intact. Do NOT run cargo; call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 15 tasks.")
