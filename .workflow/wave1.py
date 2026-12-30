phase("Wave 1 — Core Physics Simulations")
log("Launching 8 parallel Rust simulation implementations in crates/aether-core/src/sims/")

SIMS = [
  {
    "id": "fluid",
    "struct": "FluidSim",
    "name": "Lattice Boltzmann Fluid",
    "category": "Fluid",
    "kind": "field",
    "spec": "Implement a 2D D2Q9 Lattice Boltzmann Method (LBM) fluid simulation with streaming, BGK collision, density/velocity fields, dye/curl visualization, mouse drag force injection, obstacle walls (or toggle), buoyancy/plume option, 4-5 presets (e.g. Vortex Street / Karman, Plume / Rayleigh-Benard, Dam Break, Jet, Swirl), 6-8 controls (viscosity/omega, inlet/force, buoyancy, dye, resolution scale, time_scale), and field rendering via render_field using colormap names. Tests: density mass conservation, velocity stays finite, curl/field renders non-zero pixels."
  },
  {
    "id": "wave",
    "struct": "WaveSim",
    "name": "Wave Interference",
    "category": "Waves",
    "kind": "field",
    "spec": "Implement 2D damped wave equation finite-difference solver with reflective/absorbing boundaries, click/drag wave pulse injection, continuous harmonic sources (1 or 2 sources for double-slit / Young interference), slit barrier obstacle toggle, 4-5 presets (Double Slit, Ripple Tank, Standing Modes, Corner Reflection, Sonic Boom), 6-8 controls (wave speed, damping, frequency, source amplitude, barrier, time_scale), field rendering via render_field. Tests: wave speed matches c on grid, energy bounded, pulse reflects/decays, render works."
  },
  {
    "id": "pendulum",
    "struct": "PendulumSim",
    "name": "Double Pendulum Chaos",
    "category": "Chaos",
    "kind": "drawlist",
    "spec": "Implement double pendulum (and optional multi-pendulum ghost ensemble) using RK4 integration, trails, phase-space plot toggle or ghost sensitivity demo, drag-to-perturb or click-to-reset, 4-5 presets (Classic Chaotic, Near-Periodic, High Energy, Coupled Pair / Sensitivity, Swarm of 5), 6-8 controls (m1, m2, l1, l2, gravity, damping, trail_length, sensitivity_ghosts), drawlist rendering with rods, bobs, glowing trails. Track total energy and energy drift / Lyapunov divergence metric. Tests: energy conservation over 1000 steps, sensitivity divergence between two nearby initial conditions, render emits segments+circles."
  },
  {
    "id": "lorenz",
    "struct": "LorenzSim",
    "name": "Strange Attractors",
    "category": "Chaos",
    "kind": "drawlist",
    "spec": "Implement 3D ODE strange attractors: Lorenz, Rossler, Aizawa, Thomas with RK4, 3D perspective projection via Vec3::project, pointer drag rotates yaw/pitch, wheel zooms, trail ring buffer, 4-5 presets, 6-8 controls (attractor select, sigma/rho/beta or speed, dt, trail_length, zoom, auto_rotate), drawlist rendering with perspective-scaled trail segments and bright head dot. Metrics: position, speed, divergence/lyapunov estimate. Tests: bounded orbit, RK4 accuracy on Lorenz step, render emits segments."
  },
  {
    "id": "reaction",
    "struct": "ReactionSim",
    "name": "Reaction-Diffusion",
    "category": "Patterns",
    "kind": "field",
    "spec": "Implement Gray-Scott reaction-diffusion on a 2D grid (around 200x150-256x192) with 9-point or 5-point Laplacian, feed/kill F and k parameters, mouse painting of B chemical, 5-6 presets (Coral, Mitosis, Maze, Spots, Worms, Solitons), 6-8 controls (feed, kill, diffusion_u, diffusion_v, dt/steps, seed pattern, time_scale), field rendering of B concentration (or U-V) via render_field. Metrics: B mass, U/V range. Tests: stable values within [0,1.2], B mass grows from seed, preset patterns change field, render works."
  },
  {
    "id": "plasma",
    "struct": "PlasmaSim",
    "name": "Charged Particle Plasma",
    "category": "Electromagnetism",
    "kind": "drawlist",
    "spec": "Implement charged particle dynamics under electromagnetic fields: uniform B + E (ExB drift), magnetic mirror bottle (two coils), Penning/dipole trap, current-wire B field, or two-body Coulomb interaction. Use Boris pusher or RK4, trails, pointer injects field/pulse, 4-5 presets, 6-8 controls (field_mode select, b_strength, e_strength, charge, dt, trail_length, particle_count, time_scale), drawlist rendering with trails, particles, and subtle field lines/coil markers. Metrics: mean speed, kinetic energy, gyro radius. Tests: cyclotron frequency/radius accuracy, kinetic energy conserved in static B field, render emits segments+circles."
  },
  {
    "id": "fractal",
    "struct": "FractalSim",
    "name": "Fractal Explorer",
    "category": "Fractals",
    "kind": "field",
    "spec": "Implement interactive fractal renderer: Mandelbrot, Julia, Burning Ship, Newton fractal with smooth escape-time coloring, pointer drag pan, wheel zoom, 4-5 presets (Mandelbrot Seashore, Seahorse Valley, Julia Spiral, Burning Ship, Newton), 6-8 controls (fractal select, max_iter, zoom, center_x, center_y, julia_cx, julia_cy, exponent/power), field rendering at internal grid resolution (e.g. 320x240 or match width/height scaled) into render_field. Metrics: zoom, max_iter, center coords, iteration density. Tests: known point inside Mandelbrot set takes max_iter, outside escapes quickly, zoom/pan changes image, render produces non-uniform pixels."
  },
  {
    "id": "quantum",
    "struct": "QuantumSim",
    "name": "Quantum Wave Packet",
    "category": "Quantum",
    "kind": "field",
    "spec": "Implement 2D Schrodinger wave packet evolution using split-step Fourier method (use crate::math::fft::fft2d) on a power-of-two grid (e.g. 128x128), with harmonic trap or double-slit/barrier potential, free dispersion, mouse click adds localized wave packet phase/amplitude, 4-5 presets (Free Packet, Harmonic Oscillator, Double Slit, Barrier Tunneling, Vortex Pair), 6-8 controls (hbar/mass, potential_strength, barrier_height, dt, color_mode magnitude/phase, time_scale), field rendering via render_field. Metrics: total probability norm, energy expectation, packet width/centroid. Tests: norm conservation over many steps (<1e-4 drift), free packet disperses, potential confines in harmonic trap, render works."
  },
]

async def run_sim(spec):
    sid = spec["id"]
    struct = spec["struct"]
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are implementing the Rust simulation module `crates/aether-core/src/sims/{sid}.rs` for Aether, a Rust + WebAssembly computational physics studio.

First read these reference files to match the exact API and style:
- `crates/aether-core/src/engine/mod.rs` (Simulation trait, SimMeta, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption)
- `crates/aether-core/src/engine/drawlist.rs` (DrawList API for vector/particle sims)
- `crates/aether-core/src/engine/colormaps.rs`
- `crates/aether-core/src/sims/nbody.rs` (reference implementation with tests)
- `crates/aether-core/src/sims/{sid}.rs` (current stub to replace)

Task: Replace ONLY `crates/aether-core/src/sims/{sid}.rs` with a complete, idiomatic, zero-dependency, safe Rust implementation of `{spec["name"]}` with struct `{struct}` (must keep `pub struct {struct}`, `pub const META: SimMeta`, `pub fn new(width: u32, height: u32, seed: u64) -> Self`, and `impl Simulation for {struct}`).

Specification:
{spec["spec"]}

Requirements:
- Rendering mode: {"render_field returning true (write RGBA pixels into out using crate::engine::write_field / colormaps; match width*height*4)" if spec["kind"] == "field" else "render_drawlist returning true (use DrawList::line and DrawList::circle with coordinates in screen pixels for given width/height)"}.
- Use a tasteful scientific palette consistent with warm ink / copper / cyanotype / sage / parchment (avoid purple/violet/neon pink).
- Include 6-9 interactive controls in CONTROLS and 4-5 presets in PRESETS. `apply_preset` must set the relevant parameter fields and call `self.reset()`.
- `pointer` should provide real interactive behavior (e.g. inject wave/force/dye/pulse, drag-rotate for Lorenz, pan/zoom for fractal).
- `metrics` returns 4-6 useful live key/value strings; `primary_metric` returns a meaningful numeric series for the telemetry chart.
- Include `#[cfg(test)] mod tests` with at least 3 thorough unit tests verifying real physics invariants, numerical accuracy, bounds, and rendering output.
- Do NOT edit any other file (other agents are editing sibling modules concurrently in the same workspace). Do NOT run `cargo build` or `cargo test` (concurrent edits in sibling files would cause spurious errors); instead carefully review your Rust types, imports, borrows, and mutability to ensure it compiles cleanly with zero warnings.
- Keep comments minimal and useful; no boilerplate slop.

When finished, call `finish` with an object containing `file`, `summary`, and `test_names` (array of strings)."""
    return await agent(
        prompt,
        schema={
            "type": "object",
            "properties": {
                "file": {"type": "string"},
                "summary": {"type": "string"},
                "test_names": {"type": "array", "items": {"type": "string"}},
            },
            "required": ["file", "summary", "test_names"],
        },
        role=f"Rust sim: {spec['name']}",
        type_name="poteto-agent",
        workspace="inherit",
        model="inherit",
    )

results = await parallel(SIMS, run_sim)
for spec, res in zip(SIMS, results):
    log(f"{spec['id']}: {res['summary'][:180]}")
print(f"Completed {len(results)} simulation modules.")
