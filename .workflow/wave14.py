phase("Wave 14 — Molecular Dynamics, Plasma PIC, Quasicrystal, Airfoil Flow + Validation Wave13 + Docs + Copy Metrics UI + E2E")

TASKS = [
  {
    "id": "molecular_dynamics",
    "file": "crates/aether-core/src/sims/molecular_dynamics.rs",
    "role": "Rust sim: Lennard-Jones Molecular Dynamics",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/molecular_dynamics.rs` (currently stub) with `MolecularDynamicsSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=260 lines incl tests): 2D Lennard-Jones molecular dynamics in periodic box mapped to canvas: N particles (default 140), velocity Verlet, LJ force F = 24*eps*(2*(sigma/r)^12 - (sigma/r)^6)/r^2 * dr with force clamp/softening to avoid blowup, cutoff 2.5 sigma, Berendsen/Langevin thermostat toward target temperature, optional radial distribution function g(r) inset via drawlist. Render via `render_drawlist`: particles colored by speed (copper/cyan), neighbor lines optional, g(r) curve inset, box border. Pointer drags nearest particle / adds velocity kick. Presets: gas, liquid, crystal, coexistence, cluster_collapse. Controls: particle_count, temperature, density, thermostat, cutoff, dt, time_scale, show_gr, seed. Metrics: Temperature, Potential Energy, Kinetic Energy, Total Energy, Pressure, Steps. Tests (3): crystal lattice stays ordered / gas stays finite, temperature regulated near target, render emits finite segments/circles & presets work.
STRICT LIMIT: <=260 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "plasma_pic",
    "file": "crates/aether-core/src/sims/plasma_pic.rs",
    "role": "Rust sim: 1D Electrostatic Plasma PIC",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/plasma_pic.rs` (currently stub) with `PlasmaPicSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=260 lines incl tests): 1D periodic electrostatic particle-in-cell: 200-400 particles on 64-cell grid, CIC charge deposition to rho, Poisson E via cumulative sum (periodic, zero mean), velocity Verlet/leapfrog push q/m=1, presets Landau damping, two-stream instability, plasma oscillation, bump-on-tail, ion sheath. Render via `render_drawlist`: phase-space scatter (x vs v) colored by velocity + E(x) field curve strip at bottom + axes. Pointer injects a velocity kick/pulse at x. Controls: particle_count, temperature, drift, beam_fraction, dt, time_scale, seed. Metrics: Field Energy, Kinetic Energy, Total Energy, Momentum, Field Peak, Steps. Tests (3): plasma oscillation frequency near omega_p, Landau damping reduces field energy, two-stream grows field energy, render emits finite segments/circles, presets work.
STRICT LIMIT: <=260 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "quasicrystal",
    "file": "crates/aether-core/src/sims/quasicrystal.rs",
    "role": "Rust sim: Quasicrystal & Diffraction",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/quasicrystal.rs` (currently stub) with `QuasicrystalSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs`, `colormaps.rs`, and `crates/aether-core/src/math/fft.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=230 lines incl tests): quasiperiodic pattern on 64x64 or 96x96 grid as sum of n-fold plane waves (n=5,7,8,10,12) with wavevectors at 2*pi*k/n and optional irrational amplitude modulation/phason shift; pointer shifts center/phase. View modes: real-space pattern (sum cos(k_i·r + phase)) or FFT diffraction intensity log-scaled via fft2d. Render via `render_field` with colormap. Presets: five_fold, seven_fold, eight_fold, ten_fold, diffraction. Controls: fold, wave_number, amplitude_mod, phason, mode (real/diffraction), resolution, time_scale, seed. Metrics: Rotational Order, Peak Count, Contrast, Entropy, Steps. Tests (3): 5-fold pattern has expected rotational symmetry/peaks, diffraction mode shows sharp peaks, render non-uniform finite & presets work.
STRICT LIMIT: <=230 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "airfoil",
    "file": "crates/aether-core/src/sims/airfoil.rs",
    "role": "Rust sim: Joukowski Airfoil Potential Flow",
    "prompt": """Create/replace ONLY `crates/aether-core/src/sims/airfoil.rs` (currently stub) with `AirfoilSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs`, `colormaps.rs` first. Write COMPACT code in ONE `write_file` call, then IMMEDIATELY call `finish`.
Spec (<=260 lines incl tests): 2D ideal potential flow around a Joukowski airfoil using conformal map z = zeta + a^2/zeta from circle center zeta0 (camber/thickness), uniform flow U at angle of attack alpha, Kutta circulation Gamma = 4*pi*a*U*sin(alpha+beta). Compute complex velocity on grid via inverse map to zeta plane: w'(z) = U*(1 - a^2/zeta^2) + i*Gamma/(2*pi*(zeta - zeta0)) (adjust sign so positive alpha gives positive lift); Cp = 1 - |V|^2/U^2. Render via `render_field` modes: pressure Cp, speed |V|/U, streamfunction psi; mask inside airfoil dark. Pointer drags vertically to change angle of attack or shifts stagnation. Presets: symmetric_airfoil, cambered_wing, high_aoa, high_circulation, flat_plate. Controls: angle_of_attack, camber, thickness, circulation_boost, flow_speed, view_mode (select), resolution, time_scale, seed. Metrics: Lift Coefficient Cl, Stagnation Angle, Max Speed, Min Cp, Steps. Tests (3): Kutta condition gives positive lift for positive AoA and Cl ~ 2*pi*alpha for thin symmetric foil, symmetric zero-AoA zero lift, render non-uniform finite & presets work.
STRICT LIMIT: <=260 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave13",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for spin_wave, magnetic_pendulum, mhd, fourier_optics",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY.
Read existing file and `crates/aether-core/src/sims/{spin_wave,magnetic_pendulum,mhd,fourier_optics}.rs` first.
Add one test per sim matching exact public APIs/metrics:
- spin_wave: uniform field precession frequency ~B and damping aligns spins to field, norm preserved.
- magnetic_pendulum: damping settles near a magnet and different initial positions can diverge/settle differently.
- mhd: div B near zero, energies finite and decay with resistivity, Orszag-Tang evolves.
- fourier_optics: single slit symmetric central max, double-slit fringe spacing scales with wavelength/separation, render non-uniform.
Keep all existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_wave14",
    "file": "README.md + CHANGELOG.md + docs/simulations-extended.md + docs/simulations.md",
    "role": "Document Wave 13/14 simulations (53 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations-extended.md`, and `docs/simulations.md`.
Read them and the sim files `crates/aether-core/src/sims/{magnetic_pendulum,spin_wave,mhd,fourier_optics,molecular_dynamics,plasma_pic,quasicrystal,airfoil}.rs` first.
Tasks: update counts to 53 registered simulations (all implemented); ensure rows/sections exist for magnetic_pendulum, spin_wave, mhd, fourier_optics, molecular_dynamics, plasma_pic, quasicrystal, airfoil with equations, controls, presets, metrics; remove any stale "pending" wording; add Wave 13 and Wave 14 entries to CHANGELOG. Keep style consistent. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_experiments",
    "file": "docs/experiments.md",
    "role": "Add guided experiments for Wave 10-14 sims",
    "prompt": """Update ONLY `docs/experiments.md` (read it first).
Add concise guided experiments (3-4 bullet steps each) for the newer simulations: soliton, em_wave, hydrogen, brownian, crystal_growth, seismic, rigid_body, percolation, gpe, elastic_beam, magnetic_pendulum, spin_wave, mhd, fourier_optics, molecular_dynamics, plasma_pic, quasicrystal, airfoil. Keep existing experiments intact; match document style. Call finish immediately after edits."""
  },
  {
    "id": "docs_physics",
    "file": "docs/physics.md",
    "role": "Update physics notes for Wave 10-14 sims",
    "prompt": """Update ONLY `docs/physics.md` (read it and new sim files first).
Add equation and numerical-method summaries for newer sims: soliton (KdV split-step), em_wave (Yee FDTD), hydrogen (Laguerre/Legendre), brownian (Langevin/MSD), crystal_growth (DLA/supercooling), seismic (P-SV staggered grid), rigid_body (Euler/quaternion), percolation (union-find p_c), gpe (Gross-Pitaevskii), elastic_beam (discrete elastica), magnetic_pendulum, spin_wave (LLG), mhd (vorticity-flux MHD), fourier_optics (FFT diffraction), molecular_dynamics (Lennard-Jones), plasma_pic (1D PIC), quasicrystal (n-fold plane waves/FFT), airfoil (Joukowski potential flow). Keep existing content intact. Call finish immediately after edits."""
  },
  {
    "id": "ui_copy_metrics",
    "file": "web/app.js",
    "role": "Add Copy Metrics CSV button",
    "prompt": """Edit ONLY `web/app.js` (read telemetry/metrics code, copy URL helper, toast helper, and window.__aether first).
Add a "Copy Metrics" button dynamically in the Telemetry section (next to plot-header or metrics-table) that copies current metrics as CSV lines `key,value` to clipboard (navigator.clipboard.writeText with textarea fallback), shows existing toast on success/failure, and exposes `copyMetricsCsv()` on `window.__aether`. Keep existing features intact and file <= 1020 lines. Do NOT edit other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "ui_css_wave14",
    "file": "web/styles.css",
    "role": "Style Copy Metrics button and new sim categories",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Add clean styles for the new Copy Metrics button (class `.copy-metrics-btn` or matching what app.js creates; check app.js) in dark and `[data-theme="paper"]` themes, and ensure the telemetry header wraps cleanly on mobile. STRICT: all functional font-size >= 11px; no side-tab accent borders; no violet/lavender; no gradient text; no glass blur; no nested cards; no emoji; keep focus-visible and reduced-motion. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_wave14",
    "file": "tests/wasm_abi.mjs + tests/ui_e2e.mjs",
    "role": "Expand E2E tests for 53 sims",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (read both first).
1. wasm_abi.mjs: update expected simulation count to >= 53.
2. ui_e2e.mjs: keep pause-before-loop fix and all existing checks; add smoke check that Copy Metrics button exists (and clicking it does not throw). Keep test fast and reliable. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "ui_help_wave14",
    "file": "web/index.html",
    "role": "Update help overlay for Copy Metrics and T/S shortcuts",
    "prompt": """Edit ONLY `web/index.html` (read it and `web/app.js` first).
Update the help dialog text: simulation count 53, document `T` theme toggle and `S` favorite toggle shortcuts, document Copy Metrics CSV button, and ensure all accessibility labels are present. Keep existing classes/markup structure; no inline styles, no emoji, no font-size below 11px. Do NOT edit app.js/styles.css. Call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 14 tasks.")
