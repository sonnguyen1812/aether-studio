phase("Wave 16 — Cahn-Hilliard, Sine-Gordon, Bloch Oscillations, Ocean Waves + Validation Wave15 + Docs + UI + E2E")

TASKS = [
  {
    "id": "cahn_hilliard",
    "file": "crates/aether-core/src/sims/cahn_hilliard.rs",
    "role": "Rust sim: Cahn-Hilliard Phase Separation",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/cahn_hilliard.rs` (currently stub) with `CahnHilliardSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 2D Cahn-Hilliard equation dc/dt = M * lap(mu), mu = c^3 - c - kappa * lap(c) on 64x64 periodic grid, semi-implicit/spectral (use crate::math::fft::fft2d for linear stabilization or explicit with small stable substeps), initial random mixture with mean c0, pointer adds/removes phase. Render via `render_field` composition c colormap (plus optional chemical potential view). Presets: spinodal, droplets, bicontinuous, coarsening, wetting. Controls: mobility, kappa, mean_c, noise, dt, time_scale, view_mode (select), seed. Metrics: Free Energy, Interface Length, Mean Composition, Domain Count, Steps. Tests (3): spinodal decomposition increases interface/free energy decays, mean composition conserved, render non-uniform finite & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "sine_gordon",
    "file": "crates/aether-core/src/sims/sine_gordon.rs",
    "role": "Rust sim: Sine-Gordon Solitons",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/sine_gordon.rs` (currently stub) with `SineGordonSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 1D sine-Gordon equation u_tt = c^2 u_xx - sin(u) - damping*u_t on 256 cells periodic, leapfrog/Verlet with CFL substeps; kink/antikink/breather solutions; render via `render_field` kymograph + bottom waveform (like soliton). Pointer injects a kink pulse. Presets: kink_antikink, breather, kink_collision, phonon_packet, sine_gordon_chain. Controls: wave_speed, mass_term, damping, initial_velocity, dt, time_scale, seed. Metrics: Max Amplitude, Soliton Energy, Kink Count, Speed, Steps. Tests (3): kink propagates and kink-antikink collide/annihilate or pass with finite energy, energy finite/bounded, render non-uniform finite & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "bloch",
    "file": "crates/aether-core/src/sims/bloch.rs",
    "role": "Rust sim: Bloch Oscillations & Landau-Zener",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/bloch.rs` (currently stub) with `BlochSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs`, `colormaps.rs`, and `crates/aether-core/src/math/fft.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 1D quantum wave packet in a periodic lattice V(x)=V0*cos(2*pi*x/a) under constant force F (Bloch oscillations, Wannier-Stark localization) or driven two-level Landau-Zener transition; use split-step Fourier via crate::math::fft::fft1d on 256 cells (or 2-level ODE for Landau-Zener view). Render via `render_field` kymograph of |psi|^2 or Bloch-oscillation center-of-mass vs time; pointer shifts lattice phase/kicks packet. Presets: bloch_oscillation, landau_zener, wannier_stark, band_transport, breathing_packet. Controls: force, lattice_depth, lattice_period, sweep_rate, detuning, dt, time_scale, view_mode (select), seed. Metrics: Position, Group Velocity, Band Index, Transition Probability, Norm, Steps. Tests (3): norm conserved, Bloch oscillation period ~2*pi/F, Landau-Zener transition probability matches 1-exp(-pi*Delta^2/(2*v)), render non-uniform finite & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "ocean_wave",
    "file": "crates/aether-core/src/sims/ocean_wave.rs",
    "role": "Rust sim: Nonlinear Ocean Surface Waves",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/ocean_wave.rs` (currently stub) with `OceanWaveSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=240 lines incl tests): 2D ocean surface wave field rendered via `render_field` (top-down or side cross-section with depth): superpose directional Stokes/Gerstner waves with dispersion omega^2 = g*k + sigma*k^3 (gravity + capillary), wave spectra presets (swell, storm sea, rogue wave, capillary ripples, ship wake), floating particles/buoys advected by orbital motion drawn as bright spots in field or optional drawlist? Use `render_field` with height field + foam/caustic shading; pointer drops a disturbance/impulse wave. Presets: swell, storm_sea, rogue_wave, capillary_ripples, ship_wake. Controls: wave_height, wavelength, wind_speed, spectrum_width, gravity, capillary, time_scale, resolution, seed. Metrics: Wave Height, Steepness, Wave Energy, Period, Steps. Tests (3): wave phase speed matches dispersion relation, higher amplitude increases energy, render non-uniform finite & presets work.
STRICT LIMIT: <=240 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave15",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for shock_tube, heat_flow, stochastic_resonance, grav_wave",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY.
Read existing file and `crates/aether-core/src/sims/{shock_tube,heat_flow,stochastic_resonance,grav_wave}.rs` first.
Add one test per sim matching exact public APIs/metrics:
- shock_tube: Sod preserves positivity, forms shock/rarefaction, strong shock has higher pressure/speed.
- heat_flow: gradient energy decays and steady sink bounds max temp.
- stochastic_resonance: higher noise increases switching/escapes and ensemble mean responds to drive.
- grav_wave: GW frequency increases during inspiral (chirp) and strain decreases with distance.
Keep all existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_wave16",
    "file": "README.md + CHANGELOG.md + docs/simulations-extended.md + docs/simulations.md",
    "role": "Document Wave 16 simulations (61 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations-extended.md`, and `docs/simulations.md`.
Read them and sim files `crates/aether-core/src/sims/{cahn_hilliard,sine_gordon,bloch,ocean_wave}.rs` first.
Update counts to 61 registered simulations (all implemented); add accurate rows/sections for cahn_hilliard, sine_gordon, bloch, ocean_wave (equations, controls, presets, metrics); add Wave 16 entry to CHANGELOG. Keep style consistent. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_architecture",
    "file": "docs/architecture.md",
    "role": "Update architecture documentation",
    "prompt": """Update ONLY `docs/architecture.md` (read it and `crates/aether-core/src/engine/mod.rs`, `crates/aether-wasm/src/lib.rs`, `crates/aether-server/src/main.rs` first).
Update for 61 simulations: module map, Simulation trait contract, metadata/presets/controls, WASM C ABI and scratch buffer, server routes (/credit.json), CLI commands, UI data flow, test layers. Keep accurate and concise; remove stale counts. Call finish immediately after edits."""
  },
  {
    "id": "ui_shortcuts_wave16",
    "file": "web/app.js",
    "role": "Add search focus shortcut and palette cycle",
    "prompt": """Edit ONLY `web/app.js` (read keyboard handler, search input, and colormap select first).
Add shortcuts: `/` focuses the simulation search input (selecting its text, preventing default), `P` cycles to the next colormap in COLORMAPS and updates the select + scheduleUrlUpdate. Ignore when typing in inputs/selects/textareas or with modifier keys. Preserve all existing shortcuts and behavior; keep <= 1120 lines. Do NOT edit other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "ui_css_wave16",
    "file": "web/styles.css",
    "role": "CSS polish for Wave 16",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Polish focus-visible styles for search input, colormap select, help dialog, notebook buttons; ensure all functional font-size >= 11px; no side-tab accent borders; no violet/lavender; no gradient text; no glass blur; no nested cards; no emoji; keep dark and paper theme contrast. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_wave16",
    "file": "tests/wasm_abi.mjs + tests/ui_e2e.mjs",
    "role": "Expand E2E tests for 61 sims",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (read both first).
1. wasm_abi.mjs: update expected simulation count to >= 61.
2. ui_e2e.mjs: keep pause-before-loop fix and all checks; add smoke checks that `/` focuses search input and `P` cycles colormap without throwing (restore state after). Keep fast/reliable. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "docs_design",
    "file": "docs/design.md",
    "role": "Refresh design system documentation",
    "prompt": """Update ONLY `docs/design.md` (read it and `web/styles.css`/`web/index.html` first).
Document the current anti-AI-slop design system: Oxidized Copper & Cyanotype dark palette, Archive Paper light theme tokens, self-hosted typography (Newsreader, IBM Plex Sans/Mono), craft floor (min 11px text, no side-tab accent borders, no violet/lavender, no gradient text, no glass blur, no nested cards, no emoji), component patterns, focus states, reduced motion, and mobile behavior. Call finish immediately after edits."""
  },
  {
    "id": "deslop_wave16",
    "file": "crates/aether-core/src/sims/{shock_tube,heat_flow,stochastic_resonance,grav_wave}.rs",
    "role": "Clean warnings in Wave 15 sims",
    "prompt": """Edit ONLY `crates/aether-core/src/sims/shock_tube.rs`, `heat_flow.rs`, `stochastic_resonance.rs`, and `grav_wave.rs` (read them first).
Remove any dead-code/unused-variable warnings (unused fields/methods/imports) without changing behavior or public APIs/metrics; keep tests intact. Do NOT run cargo; call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 16 tasks.")
