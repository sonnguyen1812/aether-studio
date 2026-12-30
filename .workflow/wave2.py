phase("Wave 2 — Complete Remaining Simulations")
log("Launching 8 parallel Rust simulation implementations (4 remaining + 4 new)")

SIMS = [
  {
    "id": "fluid",
    "struct": "FluidSim",
    "name": "Lattice Boltzmann Fluid",
    "category": "Fluid",
    "kind": "field",
    "spec": "2D D2Q9 Lattice Boltzmann Method (LBM) fluid simulation with streaming + BGK collision, density/velocity/curl fields, mouse drag force injection, obstacle walls toggle, buoyancy/plume option, 4-5 presets (Karman Vortex Street, Thermal Plume, Dam Break, Jet, Swirl), 6-8 controls (omega/viscosity, buoyancy, force, barrier, dye, time_scale). Field rendering via render_field (compute curl or dye or speed field). Tests: density mass conservation, velocity finite, curl field non-zero, render non-empty."
  },
  {
    "id": "fractal",
    "struct": "FractalSim",
    "name": "Fractal Explorer",
    "category": "Fractals",
    "kind": "field",
    "spec": "Interactive fractal renderer: Mandelbrot, Julia, Burning Ship, Newton with smooth escape-time coloring. Pointer drag pans center, wheel zooms (use zoom factor). 4-5 presets (Mandelbrot Seashore, Seahorse Valley, Julia Spiral, Burning Ship, Newton). 6-8 controls (fractal select, max_iter, zoom, center_x, center_y, julia_cx, julia_cy). Render at internal resolution (e.g. 320x240 or scaled from width/height capped ~400px wide) into render_field. Tests: known interior point takes max_iter, outside point escapes fast, zoom/pan changes render, render outputs non-uniform pixels."
  },
  {
    "id": "plasma",
    "struct": "PlasmaSim",
    "name": "Charged Particle Plasma",
    "category": "Electromagnetism",
    "kind": "drawlist",
    "spec": "Charged particle dynamics under EM fields using Boris pusher or RK4: modes (uniform B+E ExB drift, magnetic mirror bottle, Penning trap, current-wire dipole, two-body Coulomb). Trails, pointer injects pulse/field, 4-5 presets, 6-8 controls (field_mode select, b_strength, e_strength, charge, dt, trail_length, particle_count, time_scale). Drawlist rendering with trails, particles, subtle field/coil markers. Tests: cyclotron radius/period accuracy, energy conserved in static B, render emits segments+circles."
  },
  {
    "id": "reaction",
    "struct": "ReactionSim",
    "name": "Reaction-Diffusion",
    "category": "Patterns",
    "kind": "field",
    "spec": "Gray-Scott reaction-diffusion on 2D grid (~180x135) with Laplacian, feed/kill F,k, mouse painting B chemical, 5-6 presets (Coral, Mitosis, Maze, Spots, Worms, Solitons), 6-8 controls (feed, kill, diffusion_u, diffusion_v, steps_per_frame/time_scale, seed). Field rendering of B concentration via render_field. Tests: values bounded [0,1.2], B mass grows from seed, render non-uniform."
  },
  {
    "id": "ising",
    "struct": "IsingSim",
    "name": "Ising Model",
    "category": "Statistical",
    "kind": "field",
    "spec": "2D Ising model Metropolis Monte Carlo on 128x128 (or 96x96) spin grid with periodic boundaries, temperature T (coupling J/kB), external field H, checkerboard or random sweep, magnetization and energy per spin metrics, domain/heatmap visualization, mouse flips spins. 4-5 presets (Ferromagnetic, Critical Tc~2.269, Paramagnetic, Domain Wall, Nucleation). 6-8 controls (temperature, field, coupling, sweep_speed, seed, show_domain_walls). Field rendering via render_field. Tests: low T orders with |m| near 1, high T gives |m| near 0, energy decreases under quench, render works."
  },
  {
    "id": "sandpile",
    "struct": "SandpileSim",
    "name": "Abelian Sandpile",
    "category": "Statistical",
    "kind": "field",
    "spec": "2D Abelian sandpile model with toppling threshold 4, grain additions (center or random), avalanche tracking, self-organized criticality (power-law avalanche size history), fractal pattern coloring by final height/topple count. 4-5 presets (Central Point, Random Rain, Two Sources, Inverted Hole, Avalanche). 6-8 controls (add_rate/grains_per_frame, threshold, pattern_mode height/topples, seed, reset_mode). Field rendering via render_field. Tests: total grains conserved (grains added = sum heights + 4*topplings), all cells < 4 after relaxation, render produces multiple colors."
  },
  {
    "id": "cloth",
    "struct": "ClothSim",
    "name": "Mass-Spring Cloth",
    "category": "Mechanics",
    "kind": "drawlist",
    "spec": "2D mass-spring cloth / soft body Verlet integration with structural, shear, and bend springs, gravity, wind force, damping, pinned top corners (toggle), pointer drag cuts/grabs or pushes cloth, tear threshold. 4-5 presets (Hanging Curtain, Flag in Wind, Pinned Grid, Low Gravity, Stiff Sheet). 6-8 controls (cols, rows, stiffness, gravity, wind, damping, tear_strength, iterations). Drawlist rendering of cloth mesh lines + pinned node markers + pointer cursor. Tests: free-fall/hanging stays stable and bounded, energy/position finite, render emits segments, pin constraint holds."
  },
  {
    "id": "boids",
    "struct": "BoidsSim",
    "name": "Boids Flocking",
    "category": "Emergence",
    "kind": "drawlist",
    "spec": "Reynolds boids flocking simulation (separation, alignment, cohesion, vision radius, speed limits, boundary wrap/steer), mouse attractor/repeller, trails or velocity-aligned triangles drawn with drawlist segments, 4-5 presets (Murmuration, Vortex, Predator/Attractor, Split Flock, Swarm). 6-8 controls (count, separation, alignment, cohesion, vision_radius, max_speed, trail_length, wrap). Metrics: polarization/order parameter, mean speed, neighbor count. Tests: all positions/speeds bounded, alignment increases order from random, render emits segments."
  },
]

async def run_sim(spec):
    sid = spec["id"]
    struct = spec["struct"]
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

Implement the Rust simulation module `crates/aether-core/src/sims/{sid}.rs` for Aether (Rust + WASM computational physics studio).

Read these files first to match the exact API:
- `crates/aether-core/src/engine/mod.rs` (Simulation trait, SimMeta, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, write_field)
- `crates/aether-core/src/engine/drawlist.rs` (DrawList)
- `crates/aether-core/src/sims/{sid}.rs` (stub to replace; keep `pub struct {struct}`, `pub const META`, `pub fn new(width: u32, height: u32, seed: u64) -> Self`, `impl Simulation for {struct}`)

CRITICAL OUTPUT LIMIT RULE:
- Keep your code CONCISE (~220-350 lines, under 380 lines). Write the complete file in ONE `write_file` call. Do NOT generate huge files (>450 lines) or long reasoning/output; output must fit comfortably within token limits.
- After writing the file, review briefly in your head and IMMEDIATELY call `finish` with a short summary (do not repeat file content in chat).

Specification:
{spec["spec"]}

Requirements:
- Rendering mode: {"render_field returning true (use crate::engine::write_field or write pixels directly into out[width*height*4])" if spec["kind"] == "field" else "render_drawlist returning true (DrawList::line and DrawList::circle in screen pixels)"}.
- Scientific palette: copper/cyanotype/sage/terracotta/parchment on dark ink; no violet/neon pink.
- 6-8 controls in CONTROLS, 4-5 presets in PRESETS, `apply_preset` sets fields and calls `self.reset()`.
- `pointer` handles Down/Move/Up/Wheel for interactive behavior.
- `metrics` returns 4-6 key/value strings; `primary_metric` returns a meaningful numeric series.
- Include `#[cfg(test)] mod tests` with 3 concise unit tests verifying physics invariants and rendering.
- Edit ONLY `crates/aether-core/src/sims/{sid}.rs`. Do NOT edit any other file. Do NOT run cargo (other agents edit sibling modules concurrently).

Call `finish` with `{{"file": "crates/aether-core/src/sims/{sid}.rs", "summary": "...", "test_names": ["..."]}}`."""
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
    log(f"{spec['id']}: {res['summary'][:160]}")
print(f"Completed {len(results)} simulation modules.")
