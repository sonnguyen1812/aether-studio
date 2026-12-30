phase("Wave 10 — Soliton, EM Wave, Hydrogen Orbitals, Brownian, Crystal Growth, Seismic + UI FPS/Mobile + CSS + Validation")
log("Launching 9 parallel tasks")

TASKS = [
  {
    "id": "soliton",
    "file": "crates/aether-core/src/sims/soliton.rs",
    "role": "Rust sim: KdV Solitons (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/soliton.rs` (stub) with `SolitonSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 1D KdV / shallow-water soliton simulation: u_t + 6 u u_x + u_xxx = 0 (use stable explicit scheme or spectral split-step Fourier with crate::math::fft::fft1d, or Lax-Wendroff/hyperviscosity), two solitons collide and retain shape; render via render_field as space-time kymograph (scroll rows of u over time, copper/cyanotype colormap). Presets: Two-Soliton Collision, Single Soliton, Soliton Train, KdV Turbulence, Wave Breaking. Controls: amplitude1, amplitude2, dispersion, nonlinearity, damping, dt, time_scale, seed. Metrics: max amplitude, L2 norm, peaks count, steps. Tests: single soliton translates, norm/amplitude preserved during collision, finite bounds, render non-uniform.
STRICT LIMIT: <=250 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "em_wave",
    "file": "crates/aether-core/src/sims/em_wave.rs",
    "role": "Rust sim: 1D Maxwell FDTD (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/em_wave.rs` (stub) with `EmWaveSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 1D FDTD Maxwell equations (E_y, B_z on Yee grid) with dielectric slab (n, width) causing reflection/transmission, Fabry-Perot cavity, standing waves, absorbing boundary (simple Mur 1st order), pointer injects pulse. Render via render_field: 2D kymograph or 1D E/B waveforms + dielectric strip. Presets: Vacuum Pulse, Dielectric Slab, Fabry-Perot Cavity, Standing Wave, Impedance Mismatch. Controls: source_mode (pulse/continuous), pulse_freq, pulse_width, n_dielectric, slab_width, damping, dt, time_scale, seed. Metrics: E energy, B energy, total energy, reflection/transmission, steps. Tests: CFL stability/finite energy, pulse propagates at c, dielectric reflection/transmission, render non-uniform.
STRICT LIMIT: <=260 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "hydrogen",
    "file": "crates/aether-core/src/sims/hydrogen.rs",
    "role": "Rust sim: Hydrogen Atom Orbitals",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/hydrogen.rs` (stub) with `HydrogenSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: Hydrogen atom wavefunctions |ψ_nlm|² and phase for n=1..4, l=0..n-1, m=0..l: radial Laguerre polynomials L_{n-l-1}^{2l+1}(2r/n) and associated Legendre / real spherical harmonics in 2D cross-section (xz or xy plane) with probability density colormap + optional phase hue/contour, pointer pans/zooms or switches slice, presets: 1s, 2s, 2p, 3d, 4f, Hybrid Superposition. Controls: n, l, m, slice select (xz/xy/yz), superposition toggle, phase_mix, scale/zoom, resolution, seed. Field rendering via render_field. Metrics: n, l, m, energy (E_n = -13.6/n² eV), mean radius, max density, nodes count. Tests: 1s spherically symmetric peak at center, 2p has angular node, energy matches -13.6/n², render non-uniform finite.
STRICT LIMIT: <=320 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "brownian",
    "file": "crates/aether-core/src/sims/brownian.rs",
    "role": "Rust sim: Brownian Motion & Langevin",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/brownian.rs` (stub) with `BrownianSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: Brownian motion / Langevin dynamics: particles in 2D with drag γ, temperature T (noise sqrt(2γkT)), optional drift/force, harmonic optical trap, active self-propelled particles, particle collisions optional; draw particle trails (copper/cyanotype) and an MSD(t) vs theoretical 4Dt inset/overlay via drawlist; pointer stirs/pulls particles. Presets: Free Diffusion, Optical Trap, Drift Flow, Active Matter, Colloid Mix. Controls: particle_count, temperature, drag, drift_x, drift_y, trap_strength, active_speed, trail_length, dt, seed. Metrics: MSD, diffusion D=kT/γ, mean speed, trap energy, steps. Tests: MSD grows ~linearly with t for free diffusion, higher T increases MSD, trap confines particles, render emits circles/segments.
STRICT LIMIT: <=320 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "crystal_growth",
    "file": "crates/aether-core/src/sims/crystal_growth.rs",
    "role": "Rust sim: Dendritic Crystal Growth",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/crystal_growth.rs` (stub) with `CrystalGrowthSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Anisotropic dendritic crystal growth / snowflake formation on grid (~140x140): either anisotropic hexagonal DLA / ballistic aggregation with 6-fold symmetry or phase-field / cellular growth with supercooling, surface tension anisotropy, diffusion; seed at center (pointer seeds new crystals). Presets: Snowflake, Dendrite, Hoarfrost, Sea Ice, Coral Crystal. Controls: anisotropy, supercooling/attachment_prob, diffusion, symmetry (6/4/none), growth_rate, seed, time_scale, reset. Field rendering via render_field (crystal mass / age / temperature palette). Metrics: crystal fraction, radius, branches/tips, mean symmetry, steps. Tests: crystal grows from seed, finite bounds, 6-fold symmetry or anisotropy increases branchiness, render non-uniform.
STRICT LIMIT: <=320 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "seismic",
    "file": "crates/aether-core/src/sims/seismic.rs",
    "role": "Rust sim: 2D Seismic Elastic Waves",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/seismic.rs` (stub) with `SeismicSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 2D elastic/seismic wave propagation on staggered grid or coupled P/S velocity-stress FDTD: layered crust with velocity contrast, free surface, fault/point source (pointer triggers earthquake pulse), shows P-wave and S-wave fronts, reflections/refractions at layers, basin amplification. Presets: Earthquake Point Source, Layered Crust, Basin Amplification, Fault Rupture, Lamb's Problem. Controls: source_strength, vp, vs, layer_depth, layer_contrast, damping, dt, time_scale, seed, reset. Field rendering via render_field (wavefield divergence/vorticity or speed). Metrics: max amplitude, energy, P/S front radius, layer count, steps. Tests: wave propagates outward at expected speed, energy finite/bounded, layered interface reflects, render non-uniform.
STRICT LIMIT: <=340 lines! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "validation_wave9",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Add validation tests for wildfire, chaos_map, vortex",
    "prompt": """Append 3 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (read existing file and `crates/aether-core/src/sims/{wildfire,chaos_map,vortex}.rs` first).
- wildfire: fire spreads to adjacent fuel and leaves ash; higher moisture reduces burned fraction.
- chaos_map: logistic r=2.8 fixed point, r=4 positive Lyapunov, render emits geometry.
- vortex: opposite-sign dipole translates / momentum conserved and energy finite.
Match exact public APIs/metrics from those files. Keep existing tests intact. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "ui_css_wave9",
    "file": "web/styles.css",
    "role": "Style favorites, recents, recording UI & polish",
    "prompt": """Refine `web/styles.css` ONLY (do not edit index.html/app.js). Read `web/app.js`, `web/index.html`, `web/styles.css` first.
Tasks:
- Add clean anti-slop styles for new Wave 9 dynamic elements (read app.js for exact class names: favorites star toggle button, recent/favorites groups, recording button active state, recording indicator, etc.) and ensure they work in both dark and `[data-theme="paper"]` light theme.
- STRICT: every functional font-size >= 11px.
- Keep Oxidized Copper & Cyanotype palette; no violet/lavender, no gradient text, no glass blur decoration, no side-tab borders, no nested cards, no emoji.
- Maintain focus-visible, reduced-motion, responsive rules.
Call finish immediately after edits. Do NOT run cargo."""
  },
  {
    "id": "ui_fps_mobile",
    "file": "web/index.html + web/app.js",
    "role": "Add FPS badge & mobile panel toggles",
    "prompt": """Update `web/index.html` and `web/app.js` ONLY (do not edit styles.css). Read both first; use targeted edits (keep app.js <=920 lines).
Tasks:
1. Add FPS readout element in topbar-right (e.g. `<div class="fps-badge" id="fps-badge" title="Frames per second"><span id="fps-val">60</span> FPS</div>`) and update `#fps-val` in the animation loop from existing fps variable (throttle DOM updates to ~2x/sec). Add minimal inline CSS? No — add class `fps-badge`; styles will be handled separately, use existing `credit-readout` style class if needed or simple inline style? Prefer class `credit-readout fps-badge` so existing style works.
2. Add mobile panel toggle buttons in header (visible always or small screens): "Simulations" button toggling `.rail-left` collapsed class and "Controls" button toggling `.rail-right` collapsed class; add class `rail-collapsed` toggling via JS. Keep desktop behavior unchanged (buttons can hide on desktop via CSS later; no CSS edits here, just JS toggles and data attributes).
3. Keep all existing features working (theme toggle, favorites, recording, notebook, help overlay, shortcuts, window.__aether). Bump sw.js? Do not edit sw.js.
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
print(f"Completed {len(results)} Wave 10 tasks.")
