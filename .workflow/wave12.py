phase("Wave 12 — Magnetic Pendulum, Spin Waves, MHD, Fourier Optics + Wave 11 Validation/Docs + UI DOM Perf/CSS/E2E + CLI Metrics + Deslop")

TASKS = [
  {
    "id": "magnetic_pendulum",
    "file": "crates/aether-core/src/sims/magnetic_pendulum.rs",
    "role": "Rust sim: Magnetic Pendulum Chaos",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/magnetic_pendulum.rs` (stub) with `MagneticPendulumSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D chaotic magnetic pendulum: bob position/velocity integrated with RK4 under gravity restoring force (or pendulum linear pull to center), damping, and inverse-cube attraction from 3 magnets in equilateral triangle (2 magnets and driven/swirl variants in presets). Draw magnet circles with glow, bob, long fading trails, and optional fractal basin background precomputed on reset as a coarse grid of colored points/segments (which magnet captures each starting point). Pointer drags/sets bob position. Presets: Three Magnets, Fractal Basins, Two Magnets, Driven Swirl, Chaotic Swarm. Controls: magnet_strength, magnet_radius, damping, gravity_pull, initial_x, initial_y, trail_length, time_scale, show_basins, seed. Metrics: speed, energy, nearest magnet (1/2/3), distance to nearest magnet, trail length, steps. Tests: damping causes bob to settle near one magnet, sensitive dependence on initial conditions (different initial positions can settle on different magnets or diverge), basins computed, render emits finite segments/circles, presets finite.
STRICT LIMIT: <=340 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "spin_wave",
    "file": "crates/aether-core/src/sims/spin_wave.rs",
    "role": "Rust sim: Spin Waves & Magnons",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/spin_wave.rs` (stub) with `SpinWaveSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 1D classical Heisenberg spin chain (N=48-64 unit vectors s_i) evolved with Landau-Lifshitz-Gilbert equation ds_i/dt = -s_i x H_eff - alpha s_i x (s_i x H_eff), H_eff = J*(s_{i-1}+s_{i+1}) + B z_hat + K*(s_i·e_axis)e_axis + drive. Normalize spins each step. Render via `render_drawlist` as projected 3D arrows/lines along the chain colored by Sz/phase, plus a base line and magnetization bar; pointer twists/flips a local spin. Presets: Spin Wave Packet, Domain Wall, Ferromagnetic Resonance, Antiferromagnetic Chain, Spin Glass. Controls: exchange_j, field_b, anisotropy, damping, twist_angle, drive_freq, drive_amp, time_scale, seed. Metrics: Mz magnetization, total energy, precession amplitude, domain wall width, |s| norm error, steps. Tests: uniform field precession at Larmor frequency ~B, damping aligns spins to field, spin wave propagates along chain, |s|=1 preserved, render emits finite segments/circles, presets work.
STRICT LIMIT: <=320 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "mhd",
    "file": "crates/aether-core/src/sims/mhd.rs",
    "role": "Rust sim: 2D Magnetohydrodynamics",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/mhd.rs` (stub) with `MhdSim`.
Read `crates/aether-core/src/engine/mod.rs`, `colormaps.rs`, and `crates/aether-core/src/math/fft.rs` first.
Spec: 2D incompressible resistive MHD on a 64x64 periodic grid using vorticity-streamfunction and magnetic vector potential: ∂ω/∂t + {ψ,ω} = {A,j} + ν∇²ω, ∂A/∂t + {ψ,A} = η∇²A with B=(∂A/∂y,-∂A/∂x), v=(∂ψ/∂y,-∂ψ/∂x), ω=-∇²ψ, j=-∇²A; use crate::math::fft::fft2d for Poisson solves and derivatives (spectral Poisson bracket) or stable finite differences. Render via `render_field` current density/vorticity/|B| with colormap (option view select). Pointer injects vortex/current pulse. Presets: Orszag-Tang Vortex, Current Sheet Reconnection, Kelvin-Helmholtz, Magnetosonic Wave, Taylor-Green. Controls: resistivity, viscosity, alfven_speed, dt, time_scale, view_mode (select current/vorticity/magnetic), seed. Metrics: magnetic energy, kinetic energy, max current, div B residual, steps. Tests: div B near zero (curl formulation), energies finite/bounded and decay with resistivity, Orszag-Tang evolves, render non-uniform finite, presets work.
STRICT LIMIT: <=360 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "fourier_optics",
    "file": "crates/aether-core/src/sims/fourier_optics.rs",
    "role": "Rust sim: Fourier Optics & Diffraction",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/fourier_optics.rs` (stub) with `FourierOpticsSim`.
Read `crates/aether-core/src/engine/mod.rs`, `colormaps.rs`, and `crates/aether-core/src/math/fft.rs` first.
Spec: 2D scalar diffraction via FFT on a 64x64 or 128x128 grid: aperture masks (single slit, double slit, circular aperture/Airy, hexagonal aperture, grating, obstacle) illuminated by plane wave; propagate with Fraunhofer (FFT of aperture) or Fresnel transfer function H=exp(-i π λ z (fx²+fy²)); compute intensity |E|², log-scaled, render via `render_field` with colormap. Pointer drags aperture position/width. Presets: Single Slit, Double Slit, Airy Disk, Hexagonal Aperture, Diffraction Grating. Controls: wavelength, slit_width, slit_separation, propagate_z, mode (fraunhofer/fresnel), aperture (select), log_gain, time_scale, seed. Metrics: peak intensity, central fringe width, first minimum angle, fringe count, total energy, steps. Tests: single slit gives central max with symmetric side minima, double-slit fringe spacing scales with λ z / d, circular aperture Airy disk, finite/non-uniform render, presets work.
STRICT LIMIT: <=320 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave11",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for rigid_body, percolation, gpe, elastic_beam",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY.
Read existing file and `crates/aether-core/src/sims/{rigid_body,percolation,gpe,elastic_beam}.rs` first.
Add one test per sim matching exact public APIs/metrics:
- rigid_body: torque-free angular momentum/energy conserved and quaternion norm ~1.
- percolation: occupancy 0 -> no clusters, occupancy 1 -> one spanning cluster, cluster count drops at threshold.
- gpe: norm conserved <2%, density finite and non-uniform, vortex/dipole preset evolves.
- elastic_beam: cantilever sags under gravity, compressed column buckles laterally, render emits segments/circles.
Keep all existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_wave12",
    "file": "README.md + CHANGELOG.md + docs/simulations-extended.md + docs/simulations.md",
    "role": "Document Wave 11/12 simulations (49 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations-extended.md`, and `docs/simulations.md`.
Read them and the new sim files `crates/aether-core/src/sims/{rigid_body,percolation,gpe,elastic_beam,magnetic_pendulum,spin_wave,mhd,fourier_optics}.rs` first.
Tasks: update registered sim counts to 49 (all implemented) and remove stale "pending metadata stub" labels for vortex, chaos_map, wildfire, soliton, em_wave, etc.; add accurate rows/sections for rigid_body, percolation, gpe, elastic_beam, magnetic_pendulum, spin_wave, mhd, fourier_optics (equations, controls, presets, metrics); add Wave 11 and Wave 12 entries to CHANGELOG. Keep existing style/structure. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "ui_perf_dom",
    "file": "web/app.js",
    "role": "Optimize metrics DOM updates in app.js",
    "prompt": """Edit ONLY `web/app.js` (read `updateMetrics` and surrounding code first).
Optimize `updateMetrics`: avoid rebuilding `els.metricStrip.innerHTML` and `els.metricsTable.innerHTML` from scratch every 160ms when the set of metric labels has not changed; cache DOM nodes per label or skip DOM writes when formatted text is unchanged. Preserve exact rendered markup/classes (`metric-pill`, `metric-row`, etc.), accessibility, telemetry recording, plot history updates, and `window.__aether` API. Keep file <= 960 lines. Do NOT edit other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "ui_polish_css",
    "file": "web/styles.css",
    "role": "CSS polish for Wave 12 UI",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Polish styling for 49 simulations and new categories (Chaos/Statistical/Quantum/Mechanics/Magnetism/Plasma/Optics): ensure sim list scrolls cleanly with many items, long category labels truncate gracefully, topbar-right does not overflow at 1020px/760px, `.fps-badge`/`.mobile-rail-toggles`/`.rail-toggle`/`.rail-collapsed` behave in both dark and `[data-theme="paper"]` themes. STRICT: all functional font-size >= 11px; no side-tab accent borders; no violet/lavender; no gradient text; no glass blur decoration; no nested cards; no emoji. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_wave12",
    "file": "tests/wasm_abi.mjs + tests/ui_e2e.mjs",
    "role": "Expand WASM ABI and UI E2E tests for 49 sims",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (read both first).
1. wasm_abi.mjs: update expected simulation count to >= 49.
2. ui_e2e.mjs: update to be robust and fast with 49 sims. IMPORTANT: headless software rendering of heavy drawlist sims in the continuous requestAnimationFrame loop makes the test appear to hang. At the start of the evaluate loop (after booting `window.__aether`), pause the animation loop (`if (A.running) document.getElementById("btn-play").click()` or `A.togglePlay()`), and only resume/check play/pause toggle inside the existing testedControls block, then pause again. Keep all existing checks (sims loop, controls, play/pause/step/reset, help overlay, favorites, theme, recording, mobile rail toggles, FPS badge, min font >= 11px, 0 errors). Add smoke check that Export PNG/CSV and Copy URL buttons exist and are enabled. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "cli_metrics_export",
    "file": "crates/aether-cli/src/main.rs",
    "role": "Add metrics export subcommand to aether-cli",
    "prompt": """Edit ONLY `crates/aether-cli/src/main.rs` (read it first).
Add a `metrics` subcommand: `aether-cli metrics <sim_id> [--steps N] [--dt D] [--format csv|json] [--width W] [--height H] [--preset ID]` that creates the sim in AetherEngine, applies optional preset, steps N times, and prints metrics as CSV (`key,value`) or JSON (`{"sim":..., "steps":..., "metrics":[["key","value"],...], "plotValue":...}`). Update usage/help text. Do NOT break existing commands (`list`, `meta`, `run`, `bench`, `report`, `fuzz`, `validate`, `render`, `gallery`, `check-all`, `convergence`, `bench-suite`). Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "deslop_cleanup",
    "file": "crates/aether-core/src/sims/{falling_sand,physarum,percolation,rigid_body,gpe}.rs",
    "role": "Remove dead code warnings in sims",
    "prompt": """Edit ONLY `crates/aether-core/src/sims/falling_sand.rs`, `physarum.rs`, `percolation.rs`, `rigid_body.rs`, and `gpe.rs` (read them first).
Remove or annotate dead-code warnings so `cargo check` is warning-free for these files: unused `idx` in falling_sand.rs, unused `sample_trail` in physarum.rs, and any unused helpers/fields in percolation/rigid_body/gpe (e.g. unused `hsv` if present). Do NOT change simulation behavior or public APIs/metrics; keep tests intact. Do NOT run cargo; call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 12 tasks.")
