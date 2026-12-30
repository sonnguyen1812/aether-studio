phase("Wave 4 — New Simulations, Upgrades, WASM ABI Tests & Experiments Docs")
log("Launching 8 parallel tasks: kuramoto, rayoptics, dla, orbital3d, wasm_abi test, experiments docs, fractal upgrade, fluid upgrade")

TASKS = [
  {
    "id": "kuramoto",
    "file": "crates/aether-core/src/sims/kuramoto.rs",
    "role": "Rust sim: Kuramoto Synchronization",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/kuramoto.rs` (stub) with a complete Rust implementation of `KuramotoSim` (keep `pub struct KuramotoSim`, `pub const META`, `pub fn new(width: u32, height: u32, seed: u64) -> Self`, `impl Simulation for KuramotoSim`).
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: Kuramoto phase oscillators (N up to 200): dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j - θ_i) on selected topology (all-to-all, ring, random graph). Controls: count, coupling K, freq_spread, topology select, dt, trail/show_phase, seed. Presets: Desynchronized, Critical Transition, Synchronized, Traveling Wave (ring), Chimera-like. Pointer nudges nearby oscillators' phases / injects phase kick. DrawList: oscillators on circle (unit circle mapped to screen) with dots + phase pointers, plus trail/phase ribbon or frequency histogram, order parameter vector R*e^{iψ}. Metrics: order parameter r, mean phase ψ, phase spread, steps. primary_metric: order parameter r. Tests: high K synchronizes (r>0.8), K=0 low r, render emits circles/segments, finite values.
Keep file <=380 lines. Write in ONE write_file call then call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "rayoptics",
    "file": "crates/aether-core/src/sims/rayoptics.rs",
    "role": "Rust sim: Ray Optics Lab",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/rayoptics.rs` (stub) with `RayOpticsSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D geometric ray optics lab: trace rays with reflection (mirrors: flat/concave/convex) and refraction (Snell's law, thin lens, prism dispersion with wavelength-dependent n). Modes/presets: Convex Lens Focus, Concave Mirror, Prism Rainbow Dispersion, Total Internal Reflection, Lens Bench (two lenses). Controls: scene select/preset, source_spread, ray_count, wavelength_dispersion, lens_focal, mirror_curvature, iterations/bounces, show_normals. Pointer drags lens/mirror or emits ray fan from click. DrawList: ray segments colored by wavelength (copper/cyanotype/sage/terracotta/amber spectral palette, no violet slop), lens/mirror outlines, focal points. Metrics: rays traced, max bounces, focal estimate, dispersion angle. Tests: Snell/refraction direction, convex lens focuses parallel rays near focal point, TIR occurs beyond critical angle, render emits segments.
Keep file <=380 lines. Write in ONE write_file call then call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "dla",
    "file": "crates/aether-core/src/sims/dla.rs",
    "role": "Rust sim: Diffusion-Limited Aggregation",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/dla.rs` (stub) with `DlaSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Diffusion-Limited Aggregation + growth modes on grid (e.g. 160x120): random-walk walkers sticking on contact with cluster (DLA radial, DLA tree, Eden growth, Site Percolation cluster, Directed DLA). Controls: walkers_per_frame, stick_probability, mode/preset select, seed, reset/clear, view/colormap mode. Presets: DLA Radial, DLA Tree, Eden Growth, Percolation, Directed DLA. Pointer seeds cluster at click location. Field rendering via render_field (color by growth time / density / cluster id). Metrics: particles stuck, cluster radius, fractal dimension estimate, active walkers. Tests: cluster grows from seed, stuck count increases, all finite, render non-uniform.
Keep file <=380 lines. Write in ONE write_file call then call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "orbital3d",
    "file": "crates/aether-core/src/sims/orbital3d.rs",
    "role": "Rust sim: 3D Orbital Mechanics",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/orbital3d.rs` (stub) with `Orbital3dSim`.
Read `crates/aether-core/src/engine/mod.rs`, `drawlist.rs`, `math/vec3.rs`, and `sims/nbody.rs` first.
Spec: 3D orbital mechanics sandbox with 3D perspective camera (Vec3::project, pointer drag rotates yaw/pitch, wheel zooms), symplectic leapfrog gravity, 3D trails. Presets: Solar System 3D (inclined planets), Binary Stars, Figure-8 3D, L4/L5 Trojan Asteroids, Inclined Planets. Controls: preset, count/planets, gravity, dt, trail_length, yaw/pitch/zoom or auto_rotate, softening, time_scale. DrawList: 3D-projected orbit trails and bodies with depth-scaled radii, central star glow, reference axes/rings. Metrics: bodies, total energy, energy drift %, camera yaw/pitch. Tests: circular orbit stays bounded & energy conserved, pointer rotates camera, render emits segments/circles, presets apply.
Keep file <=380 lines. Write in ONE write_file call then call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "wasm_abi",
    "file": "tests/wasm_abi.mjs",
    "role": "WASM ABI headless test",
    "prompt": """Create a new Node.js ESM test script `tests/wasm_abi.mjs` (zero dependencies, Node 22+). Do NOT edit other files.
Read `crates/aether-wasm/src/lib.rs` and `web/app.js` to match the exact C ABI exports and calling conventions (scratch buffer alignment, pointer/len, u32 seed, render modes).
The script should:
1. Load `web/aether_core.wasm` via `WebAssembly.instantiate(await fs.readFile(...))`.
2. Verify required exports exist (aether_ping, aether_list_meta_ptr/len, aether_scratch_ptr/len, aether_create, aether_resize, aether_reset, aether_apply_preset, aether_step, aether_set_param_f64/bool/str, aether_pointer, aether_render, pixel/segments/circles/background/metrics getters).
3. Parse meta JSON, assert >= 17 sims with unique ids and controls/presets.
4. For EVERY sim: create (640x480, seed 1337), apply first preset, set 2 params (f64 + toggle/str if available), send pointer events, step 20 frames, render with colormap id 9, assert pixel mode produces non-zero buffer of w*h*4 OR drawlist mode produces finite segments/circles, assert metrics JSON parses with non-empty metrics array and finite plotValue if present.
5. Print concise PASS summary per sim and exit non-zero on any failure.
Keep file ~140-220 lines. Write in ONE write_file call then call finish. Do NOT run cargo."""
  },
  {
    "id": "docs_experiments",
    "file": "docs/experiments.md",
    "role": "Write guided experiments doc",
    "prompt": """Create `docs/experiments.md` ONLY (new file; do not edit existing files). Read `docs/physics.md` and skim `crates/aether-core/src/sims/*.rs` controls/presets as needed.
Write 20+ concrete guided experiments & challenges across the 17 simulations (nbody, fluid, wave, pendulum, lorenz, reaction, plasma, fractal, quantum, ising, sandpile, cloth, boids, kuramoto, rayoptics, dla, orbital3d). For each: title, simulation + preset, parameters to change, step-by-step procedure, what to measure/observe, the underlying physics/math, and a follow-up question. Plain factual prose, no marketing fluff/emoji. ~350-500 lines. Write in ONE write_file call then call finish."""
  },
  {
    "id": "fractal_upgrade",
    "file": "crates/aether-core/src/sims/fractal.rs",
    "role": "Upgrade Fractal Explorer",
    "prompt": """Upgrade ONLY `crates/aether-core/src/sims/fractal.rs` (do not edit other files). Read the existing file first.
Enhancements (keep file <=420 lines):
- Add fractals: Tricorn, Celtic, Phoenix, Multibrot (exponent 3-6 selectable).
- Add controls: palette_shift (0..1 smooth color offset), exponent (2..6 for Multibrot), detail/supersampling toggle maybe, plus existing controls.
- Improve smooth coloring and update PRESETS with 6-7 presets covering new fractals.
- Keep existing pointer drag pan and wheel zoom; ensure reset restores default view.
- Update/add tests for new fractals and palette_shift; keep existing tests passing.
Write in ONE write_file call then call finish. Do NOT run cargo."""
  },
  {
    "id": "fluid_upgrade",
    "file": "crates/aether-core/src/sims/fluid.rs",
    "role": "Upgrade Lattice Boltzmann Fluid",
    "prompt": """Upgrade ONLY `crates/aether-core/src/sims/fluid.rs` (do not edit other files). Read the existing file first.
Enhancements (keep file <=450 lines):
- Add visualization mode select: Curl/Vorticity, Speed, Density, Dye (existing default curl), Pressure.
- Add 2 more presets: Lid-Driven Cavity and Double Obstacle / Channel (or Rayleigh-Taylor), keeping existing presets (total 6-7).
- Add pointer obstacle toggle or brush? Keep existing drag force; add right-click or button? Keep simple: pointer drag applies force; add control `obstacle_mode` or existing barrier toggle.
- Optimize hot collision/streaming loop where straightforward; add 1-2 tests for new visualization modes/presets.
Write in ONE write_file call then call finish. Do NOT run cargo."""
  },
]

async def run_task(t):
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{t["file"]}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`.

IMPORTANT TURN LIMIT: Read only the files you need, write the target file in ONE `write_file` call, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.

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
print(f"Completed {len(results)} Wave 4 tasks.")
