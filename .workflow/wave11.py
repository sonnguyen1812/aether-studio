phase("Wave 11 — Rigid Body, Percolation, GPE Condensate, Elastic Beam + Wave 10 Validation/Docs + UI Perf/CSS/E2E/SW")

TASKS = [
  {
    "id": "rigid_body",
    "file": "crates/aether-core/src/sims/rigid_body.rs",
    "role": "Rust sim: Rigid Body Dynamics",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/rigid_body.rs` (stub) with `RigidBodySim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: Torque-free 3D rigid body dynamics (Euler's equations I1 w1' = (I2-I3) w2 w3 etc.) with quaternion orientation integration, Dzhanibekov effect (tennis racket theorem), optional torque/gravity and energy diagnostics. Render 3D wireframe rectangular prism + principal axes + angular velocity vector via `render_drawlist` (project 3D->2D with perspective/orthographic rotation; copper/cyan/white lines & vertex circles). Pointer drag rotates view or applies angular impulse. Presets: Dzhanibekov Flip, Stable Spin, Tumbling Box, Asymmetric Top, Precessing Gyro. Controls: inertia1, inertia2, inertia3, spin1, spin2, spin3, damping, gravity_torque, time_scale, auto_rotate, seed. Metrics: |ω|, rotational energy, angular momentum L, quaternion norm error, steps. Tests: torque-free L and energy conserved, intermediate-axis spin flips (Dzhanibekov), quaternion stays normalized, render emits segments/circles, presets finite.
STRICT LIMIT: <=320 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "percolation",
    "file": "crates/aether-core/src/sims/percolation.rs",
    "role": "Rust sim: Percolation & Clusters",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/percolation.rs` (stub) with `PercolationSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D site percolation on a grid (~96x96) with union-find cluster labeling: occupied cells with probability p, clusters colored by size/ID, highlight spanning left-right or top-bottom cluster, show p vs p_c ~0.5927 threshold, optional bond percolation / invasion percolation growth / cluster sweep. Render via `render_drawlist` (squares/circles or segments grid) or `render_field` (either is fine; drawlist preferred for crisp cells). Pointer toggles/infects cells or triggers cluster growth. Presets: Random Site, Spanning Cluster, Near Threshold, Invasion Growth, Lattice Clusters. Controls: occupancy, seed, cell_size, show_spanning, mode (select site/bond/invasion), growth_rate, highlight_largest, time_scale, reset button. Metrics: occupied fraction, cluster count, largest cluster, spanning (0/1), order parameter, steps. Tests: p=0 -> no clusters, p=1 -> one spanning cluster, cluster count decreases near threshold, finite render non-uniform, presets work.
STRICT LIMIT: <=300 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "gpe",
    "file": "crates/aether-core/src/sims/gpe.rs",
    "role": "Rust sim: Bose-Einstein Condensate (GPE)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/gpe.rs` (stub) with `GpeSim`.
Read `crates/aether-core/src/engine/mod.rs`, `colormaps.rs` and `crates/aether-core/src/math/fft.rs` first.
Spec: 2D Gross-Pitaevskii equation i ∂ψ/∂t = [-1/2 ∇² + g|ψ|² + V(r)] ψ via split-step Fourier on a 64x64 (or 96x96 power-of-two) grid using crate::math::fft::fft2d (or fft1d rows/cols). Renders density |ψ|² (with optional phase/current overlay) via `render_field`; pointer drags a Gaussian potential barrier or injects vortex dipole. Presets: Vortex Lattice, Dark Soliton, Breathing Condensate, Dipole Oscillation, Quantum Turbulence. Controls: nonlinearity g, harmonic_trap, trap_radius, vortex_count, dissipation, dt, time_scale, view_mode (density/phase), seed. Metrics: norm (particles), energy, peak density, vortices/peaks, steps. Tests: norm conserved to <1%, density finite/non-uniform, vortex lattice rotates or persists, render non-uniform, presets finite.
STRICT LIMIT: <=340 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "elastic_beam",
    "file": "crates/aether-core/src/sims/elastic_beam.rs",
    "role": "Rust sim: Elastic Beam Buckling",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/elastic_beam.rs` (stub) with `ElasticBeamSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: Large-deflection 2D elastic beam / rod (discrete elastica with N~32-48 nodes, bending stiffness, axial stiffness, damping, gravity, end compression or driven base) using Verlet/velocity-Verlet integration; shows cantilever bending, Euler buckling past critical load, bridge sag, driven oscillation, snapping arch. Render via `render_drawlist`: thick polyline segments + node circles + fixed anchor + force arrows / undeformed ghost. Pointer drags a node or adds lateral perturbation. Presets: Cantilever Sag, Buckling Column, Bridge Span, Driven Oscillator, Snap Arch. Controls: stiffness, compression, damping, gravity, drive_amp, drive_freq, node_count, time_scale, seed. Metrics: tip deflection, end shortening, max curvature/strain, energy, mode/first mode, steps. Tests: cantilever under gravity deflects downward and stays finite, compression past Euler load buckles laterally, energy bounded, render emits segments/circles, presets work.
STRICT LIMIT: <=320 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave10",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for soliton, em_wave, hydrogen, brownian, crystal_growth, seismic",
    "prompt": """Append 6 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY.
Read existing file and `crates/aether-core/src/sims/{soliton,em_wave,hydrogen,brownian,crystal_growth,seismic}.rs` first.
Add one test per sim matching exact public APIs/metrics:
- soliton: single soliton translates at speed ~2*disp*nl*A and L2 norm conserved.
- em_wave: pulse propagates near c and dielectric slab reflects/transmits energy.
- hydrogen: energy matches -13.6/n^2 eV and 1s peak at origin / 2p angular node.
- brownian: MSD grows linearly ~4Dt for free diffusion and trap confines.
- crystal_growth: grows from seed, 6-fold symmetry / anisotropy increases tips.
- seismic: P-wave propagates outward at ~vp and energy stays finite.
Keep all existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_wave10",
    "file": "docs/simulations-extended.md + README.md + CHANGELOG.md",
    "role": "Document Wave 10 simulations (41 sims total)",
    "prompt": """Update ONLY `docs/simulations-extended.md`, `README.md`, and `CHANGELOG.md`.
Read them and `crates/aether-core/src/sims/{soliton,em_wave,hydrogen,brownian,crystal_growth,seismic}.rs` first.
Add concise, accurate documentation for the 6 Wave 10 simulations (KdV Solitons, 1D Maxwell EM Waves, Hydrogen Atom Orbitals, Brownian Motion & Langevin, Dendritic Crystal Growth, 2D Seismic Elastic Waves): equations, controls, presets, metrics, physics notes. Update sim counts to 41 in README/CHANGELOG and add a Wave 10 entry to CHANGELOG. Keep existing style/structure. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "ui_perf_batching",
    "file": "web/app.js",
    "role": "Optimize drawlist batching in app.js",
    "prompt": """Edit ONLY `web/app.js` (read `renderFrame` around lines 624-664 first).
Optimize drawlist rendering: currently every segment sets strokeStyle + beginPath + stroke individually, and every circle sets fillStyle + beginPath + arc + fill individually. Batch segments into buckets keyed by rounded `rgba(r,g,b,a)` string (build one Path2D or beginPath per bucket, moveTo/lineTo all segments in bucket, single stroke) and batch circles similarly (one path per style bucket, arc each circle, single fill, preserving globalCompositeOperation="lighter" and circle alpha). Preserve exact visual appearance, rounding, lineCap="round", lineWidth=1, min radius 0.5, and behavior for empty lists. Keep file <= 920 lines. Do NOT touch CSS/HTML/other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "ui_css_wave11",
    "file": "web/styles.css",
    "role": "CSS polish for Wave 10/11 UI",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Audit and polish: ensure `.fps-badge`, `.mobile-rail-toggles`, `.rail-toggle`, `.rail-collapsed` work in dark and `[data-theme="paper"]` themes and mobile (`max-width: 760px`) with min touch target 44px and no overflow of topbar-right on small screens; keep all functional font-size >= 11px; no side-tab accent borders, no violet/lavender, no gradient text, no glass blur decoration, no nested cards. Add subtle focus-visible and reduced-motion support. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_expand",
    "file": "tests/wasm_abi.mjs + tests/ui_e2e.mjs",
    "role": "Expand WASM ABI and UI E2E tests",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/ui_e2e.mjs` (read both first).
1. wasm_abi.mjs: update expected simulation count to >= 45 and keep all existing checks.
2. ui_e2e.mjs: keep all existing checks and add smoke checks for Wave 9/10 UI: favorites star button toggles favorite state, theme toggle switches `data-theme` and back, recording button exists/toggles, mobile panel toggle buttons exist and toggle `rail-collapsed` on `.rail-left`/`.rail-right`, and FPS badge `#fps-badge` exists with numeric text. Ensure min-font check still runs. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "sw_cache_update",
    "file": "web/sw.js",
    "role": "Update service worker cache and strategy",
    "prompt": """Edit ONLY `web/sw.js` (read it first).
Bump CACHE version (e.g. `aether-v11`) so new WASM/CSS/JS replace stale caches. Add robust offline strategy: network-first for navigations/HTML/JS/CSS/WASM with cache fallback, never cache `/credit.json`, keep precaching ASSETS, and clean old caches on activate. Keep it dependency-free and concise. Do NOT edit other files. Call finish immediately after edit."""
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
print(f"Completed {len(results)} Wave 11 tasks.")
