phase("Wave 5 — 4 New Physics Simulations + Upgrades")
log("Launching 8 parallel tasks: electrostatic, sph, physarum, lenia + upgrades to quantum, ising, reaction, cloth")

TASKS = [
  {
    "id": "rayoptics",
    "file": "crates/aether-core/src/sims/rayoptics.rs",
    "role": "Rust sim: Ray Optics Lab",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/rayoptics.rs` (stub) with `RayOpticsSim`.
Read `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first.
Spec: 2D geometric ray optics lab: trace rays with reflection (flat/concave/convex mirrors) and refraction (Snell's law, thin lens, prism dispersion). Presets: Convex Lens Focus, Concave Mirror, Prism Rainbow Dispersion, Total Internal Reflection, Lens Bench. Controls: scene/preset, ray_count, dispersion, lens_focal, mirror_curvature, bounces, show_normals. Pointer emits ray fan from click or drags lens. DrawList: ray segments colored by wavelength (copper/cyanotype/sage/terracotta/amber, no violet), lens/mirror outlines, focal markers. Metrics: rays traced, max bounces, focal estimate, dispersion angle. Tests: Snell refraction, convex lens focus, TIR, render emits segments.
STRICT LIMIT: Keep file <=280 lines (concise!). Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "electrostatic",
    "file": "crates/aether-core/src/sims/electrostatic.rs",
    "role": "Rust sim: 2D Electrostatics",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/electrostatic.rs` (stub) with `ElectrostaticSim`.
Read `crates/aether-core/src/engine/mod.rs` and `colormaps.rs` first.
Spec: 2D electrostatics Poisson/Laplace solver on grid (~128x96): point charges (+/-), grounded conductor boundaries/plates, dipole/quadrupole/capacitor presets, Jacobi/SOR relaxation solver, field magnitude/equipotential colormap, field vector overlay optional. Pointer places/drags charges or toggles conductor. Presets: Dipole, Capacitor, Quadrupole, Faraday Cage (conductor box), Point Charge Pair. Controls: charge_count/preset, charge_strength, potential_mode/field, solver_iterations, show_vectors, seed, symmetry. Metrics: total field energy, max potential, charge count, solver residual, steps. Tests: potential satisfies Laplace equation in charge-free region, dipole symmetry, energy decreases/converges, render works.
Keep file <=380 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "sph",
    "file": "crates/aether-core/src/sims/sph.rs",
    "role": "Rust sim: SPH Fluid Particles",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/sph.rs` (stub) with `SphSim`.
Read `crates/aether-core/src/engine/mod.rs`, `drawlist.rs`, `sims/nbody.rs` first.
Spec: 2D Smoothed Particle Hydrodynamics (SPH) with spatial hash/grid neighbor search, Poly6 density kernel, Spiky pressure gradient, viscosity Laplacian, gravity, boundary walls, mouse stirring force. Presets: Dam Break, Droplet Impact, Fountain, Two-Phase Mix, Wave Pool. Controls: particle_count, smoothing_radius, pressure_stiffness, viscosity, gravity, dt, time_scale, damping. DrawList: particles colored by speed/pressure with small radius, subtle trails or density glow, boundary frame. Metrics: particles, total momentum, kinetic energy, density range, mean speed. Tests: particles stay finite/bounded in box, momentum/energy sane, dam break spreads, render emits circles.
Keep file <=400 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "physarum",
    "file": "crates/aether-core/src/sims/physarum.rs",
    "role": "Rust sim: Physarum Slime Mold",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/physarum.rs` (stub) with `PhysarumSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: Physarum polycephalum slime mold simulation: thousands of agents sensing chemoattractant trail at 3 angles (sensor_angle, sensor_offset), steering toward max, depositing pheromone, diffusion + decay on toroidal grid (~160x120), pointer attracts/repels or deposits food. Presets: Network, Aggregation, Maze Solver, Swirl, Two Blobs. Controls: agent_count, sensor_angle_deg, sensor_offset, turn_angle_deg, move_speed, deposit_amount, decay_rate, diffusion_rate. Field rendering via render_field using trail density. Metrics: agents, total trail mass, mean speed/heading entropy, steps. Tests: trail mass changes, agents stay bounded (toroidal), render non-uniform, presets apply.
Keep file <=380 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "lenia",
    "file": "crates/aether-core/src/sims/lenia.rs",
    "role": "Rust sim: Lenia Continuous Cellular Automata",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/lenia.rs` (stub) with `LeniaSim`.
Read `crates/aether-core/src/engine/mod.rs` first.
Spec: 2D Lenia continuous cellular automata: convolution with radial ring kernel (radius R, mu, sigma growth), update A += dt * (growth(K*A) - ...), toroidal boundaries, seeded random blobs, pointer paints life. Presets: Orbium, Glider, Multi-Orbium, Rings, Bubbles, Maze. Controls: mu, sigma, kernel_radius, dt, time_scale, seed, init_mode, brush_radius. Field rendering via render_field. Metrics: total biomass, max value, active fraction, entropy/center of mass, steps. Tests: biomass stays bounded [0, ~2], pattern persists/moves from seed, render non-uniform, presets apply.
Keep file <=380 lines. Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "quantum_upgrade",
    "file": "crates/aether-core/src/sims/quantum.rs",
    "role": "Upgrade Quantum Wave Packet",
    "prompt": """Upgrade ONLY `crates/aether-core/src/sims/quantum.rs` (do not edit other files). Read the existing file first.
Enhancements (keep file <=480 lines):
- Add potentials/presets: Resonant Double Barrier, Magnetic-like phase ramp / gauge, Ring/Circular harmonic trap, 3-slit diffraction, Expanding Box (infinite well).
- Add observable metrics: probability current / flux through barrier, momentum expectation, angular momentum expectation or participation ratio; keep norm conservation test.
- Add pointer interaction mode: click injects Gaussian packet with phase (wavepacket kick) or paints potential.
- Update PRESETS/CONTROLS and keep all existing tests passing plus add 2 new tests.
Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "ising_upgrade",
    "file": "crates/aether-core/src/sims/ising.rs",
    "role": "Upgrade Ising Model",
    "prompt": """Upgrade ONLY `crates/aether-core/src/sims/ising.rs` (do not edit other files). Read the existing file first.
Enhancements (keep file <=460 lines):
- Add dynamics mode select: Metropolis single-spin, Checkerboard vectorized sweep, Kawasaki conserved exchange, and Wolff cluster algorithm (single-cluster flip).
- Add thermodynamic observables with running averages: specific heat estimate Cv, magnetic susceptibility χ, Binder cumulant U4 (for finite-size scaling), acceptance rate.
- Add presets: Critical Point (Tc=2.269), First-Order Quench, Domain Wall, Wolff Critical, Spin Glass (random J), Paramagnet.
- Add controls for dynamics mode, J disorder/field, sweep speed; keep pointer flip + wheel temperature.
- Keep existing tests passing and add tests for Kawasaki conservation & Wolff flipping.
Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "reaction_upgrade",
    "file": "crates/aether-core/src/sims/reaction.rs",
    "role": "Upgrade Reaction-Diffusion",
    "prompt": """Upgrade ONLY `crates/aether-core/src/sims/reaction.rs` (do not edit other files). Read the existing file first.
Enhancements (keep file <=460 lines):
- Add model select: Gray-Scott (existing), FitzHugh-Nagumo excitable media (spiral waves!), Brusselator, and Barkley excitable model.
- Add presets: Spiral Wave (FitzHugh-Nagumo/Barkley), Scroll Pair, Coral, Mitosis, Maze, Solitons.
- Add visualization select (B concentration, U concentration, difference U-V, activity/rate).
- Add pointer interaction for both painting and pacing wave breaks (e.g. drag barrier or excite cells).
- Keep existing tests passing and add 2 tests for spiral/FitzHugh-Nagumo excitability and visualization modes.
Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT run cargo."""
  },
  {
    "id": "cloth_upgrade",
    "file": "crates/aether-core/src/sims/cloth.rs",
    "role": "Upgrade Mass-Spring Cloth",
    "prompt": """Upgrade ONLY `crates/aether-core/src/sims/cloth.rs` (do not edit other files). Read the existing file first.
Enhancements (keep file <=460 lines):
- Add interaction modes: grab/pull, tear/cut, wind gust impulse, inflate/pressure (balloon/bubble) mode.
- Add self-collision/floor bounce option or sphere collision obstacle; add presets (Flag in Storm, Balloon Inflate, Curtain Drop, Net Catch, Torn Strip).
- Add control for pressure/inflate, floor collision, wind turbulence; add metrics (strain ratio, broken springs, center of mass, max speed).
- Optimize spring constraint loops if straightforward; keep existing tests passing and add tests for inflate/pressure & floor collision.
Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT run cargo."""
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
print(f"Completed {len(results)} Wave 5 tasks.")
