phase("Wave 22a — Turing Patterns, Hopfield Network, Rayleigh–Bénard, 3D Ising (76 sims) + validation, i18n, docs, bench, tests")

TASKS = [
  {
    "id": "turing",
    "file": "crates/aether-core/src/sims/turing.rs",
    "role": "Rust sim: Turing Patterns Morphogenesis",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/turing.rs` (stub exists) with a full accurate `TuringSim`. Read the stub for exact META/CONTROLS/PRESETS (keep identical!) and `crates/aether-core/src/sims/porous_flow.rs` for render style.
Spec (<=300 lines incl tests): 128x128 toroidal Gierer–Meinhardt activator a / inhibitor h: da/dt = D_a ∇²a + ρ(a²/h − μ_a a), dh/dt = D_h ∇²h + ρ(a² − μ_h h) (unsaturated form with saturation denominator optional); choose parameters per preset so distinct patterns actually emerge: spots (isolated peaks), stripes (parallel bands), labyrinth (worm-like maze), holes (inverted spots), self_rep (branching/self-replication); anisotropic/initial noise from seed; clamp a in [0,20], h in [0.05,40]; ds/dt stable. Pointer left adds activator blob, right adds inhibitor blob. View select both/a/h. Render via write_field (colormap viridis, normalize 0..max a or h). Metrics: "Pattern Contrast", "Activator Mass", "Dominant Wavelength" (finite >=0), "Steps". primary: Pattern Contrast.
Tests (3): initial near-uniform state breaks symmetry (contrast grows after 60 steps); a/h stay bounded finite for all presets; render finite RGBA & pointer works.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "hopfield",
    "file": "crates/aether-core/src/sims/hopfield.rs",
    "role": "Rust sim: Hopfield Network Memory",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/hopfield.rs` (stub exists) with a full accurate `HopfieldSim`. Read the stub for exact META/CONTROLS/PRESETS (keep identical!) and `drawlist.rs`.
Spec (<=290 lines incl tests): N=k*k neurons (k in 5..10), P stored binary patterns (letters A,X + others defined on k grid via simple strokes), Hebbian weights w_ij=(1/N)Σ ξ_i ξ_j (diagonal 0), async stochastic update s_i ← sign(h_i) with Glauber probability 1/(1+exp(-2h/T)); energy E = -0.5 Σ w_ij s_i s_j, overlap m = (1/N)Σ s_i ξ_i. Controls from stub (neurons, patterns, noise, temperature, time_scale, seed). Presets: letter_A, letter_X, noisy_recall, crosstalk, energy_descent. Pointer flips clicked neuron. Render drawlist: pixel grid circles colored by spin (copper vs slate) with subtle target pattern outline? at least k*k circles; use `.circles.len() % 7 == 0`. Metrics: "Overlap", "Recall Accuracy" (fraction matching target), "Energy", "Steps". primary Overlap.
Tests (3): recall converges (noisy_recall preset: overlap increases toward >0.8 after 400 updates at T=0.1); energy decreases on average during deterministic update (T=0.001); render emits k*k circles & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "rayleigh_benard",
    "file": "crates/aether-core/src/sims/rayleigh_benard.rs",
    "role": "Rust sim: Rayleigh–Bénard Convection",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/rayleigh_benard.rs` (stub exists) with a full accurate `RayleighBenardSim`. Read the stub for exact META/CONTROLS/PRESETS (keep identical!) and `porous_flow.rs` for render style.
Spec (<=300 lines incl tests): 2D Boussinesq convection on 96x64 grid: temperature T (fixed hot bottom T=1, cold top T=0, insulating/periodic sides), vorticity ω (or streamfunction ψ via Poisson solve), advection + diffusion: ∂ω/∂t + u·∇ω = ν∇²ω + Ra_eff ∂T/∂x, ∂T/∂t + u·∇T = κ∇²T; velocity from streamfunction solver (SOR Poisson ∇²ψ = -ω, 15 iterations warm-start) or direct vorticity-to-velocity. Use semi-Lagrangian or upwind advection stable for dt. Presets: conduction (below threshold, Ra low), onset, rolls, plumes, turbulent — parameterized so heat transport Nusselt ~1 for conduction and >1 for rolls/plumes. Metrics: "Nusselt Number" (heat flux at bottom / conductive flux), "Max Speed", "Kinetic Energy", "Mean Temp", "Steps". primary Nusselt Number. Pointer left heats blob, right cools blob. Render via write_field: temp (inferno), vorticity, speed select view_mode.
Tests (3): conduction preset stays near Nusselt ≈ 1 and finite; rolls/turbulent produce nonzero kinetic energy and Nusselt > 1 after 80 steps; render finite RGBA & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "ising_3d",
    "file": "crates/aether-core/src/sims/ising_3d.rs",
    "role": "Rust sim: 3D Ising Model",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/ising_3d.rs` (stub exists) with a full accurate `Ising3dSim`. Read the stub for exact META/CONTROLS/PRESETS (keep identical!).
Spec (<=290 lines incl tests): L=10 cubic lattice (1000 spins), periodic boundaries, Metropolis Monte Carlo with precomputed exp table per step for ΔE in {2J*sum + 2h*...} (delta energies values -12..12 with J,h) or direct exp; multiple sweeps per frame (controls sweeps 1..10); presets ferromagnetic, critical, paramagnetic, domain_wall, quench with sensible T values (Tc≈4.51 for J=1: ferro T=2.0, critical T=4.5, paramagnetic T=7.0, domain_wall T=2.5, quench starts T=7 then ramps to T=1.5 over steps). Periodic quench reversible/gradual. Render drawlist: 3D perspective/oblique projection of L^3 spheres (depth-sorted back-to-front or simple back-to-front by layer with size/alpha by depth), color copper (+1) vs cyan/blue (-1); rotate slowly with time; exactly L^3 circles (1000). Metrics: "Magnetization", "Energy per Spin", "Susceptibility" (finite), "Heat Capacity" (finite), "Steps". primary Magnetization. Pointer flips spins in a clicked column/neighborhood.
Tests (3): low T (T=1.0, J=1, h=0) starts ordered and stays |m|>0.8 after sweeps; high T (T=8) magnetizes near 0 (|m|<0.25); render emits 1000 finite circles & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "double_pendulum_retry",
    "file": "crates/aether-core/src/sims/double_pendulum.rs",
    "role": "Rust sim retry: Double Pendulum",
    "prompt": """Rewrite ONLY `crates/aether-core/src/sims/double_pendulum.rs` (current stub compiles). Do NOT read any other file. Keep exact META/CONTROLS/PRESETS ids. Improve within <=220 lines total: RK4 (4 substeps, h<=0.004) exact equations already present; drawlist: pivot, rods, bobs, fading trail of tip (segments), small phase-space inset at right (axes + moving point theta1 vs w1); pointer click adds velocity kick; metrics Energy, Max Angle, Tip Speed, Lyapunov Estimate (run a shadow copy of (theta1+1e-6) alongside inside step, accumulate log separation growth, finite), Steps. Presets chaotic/periodic_small/flip/high_energy/near_separatrix with sensible initial conditions. Keep existing 1 test + add 2 tests: energy conserved (drift < 1e-3 over 100 steps, damping=0), tiny perturbation grows (shadow separation > 1e-3 after 150 steps for chaotic). Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "kelvin_retry",
    "file": "crates/aether-core/src/sims/kelvin_helmholtz.rs",
    "role": "Rust sim retry: Kelvin–Helmholtz",
    "prompt": """Rewrite ONLY `crates/aether-core/src/sims/kelvin_helmholtz.rs` (current stub compiles). Do NOT read any other file. Keep exact META/CONTROLS/PRESETS ids. Improve within <=230 lines total: point vortices with Biot–Savart velocity (symmetric pair loop, core eps), RK2 advection, vortex_count up to 600; roll-up sheet: alternating-sign vortices along x with y = A sin(k x), plus preset double_shear two layers, strong_shear, low_noise, turbulent; optional tracer particles (120) advected for view_mode "particles" (drawlist segments colored by local vorticity) else "vorticity" circles red/blue by sign; pointer injects vortex pair. Metrics: Enstrophy, Circulation (sum |Gamma|), Max Vorticity, Vortex Count, Steps. Keep 1 render test + add 2 tests: two counter-rotating vortices translate at speed ~Gamma/(2*pi*d) within 15%; enstrophy finite and positions bounded. Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "validation_wave22",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: Wave 22 sims",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep existing intact). Read the stubs `crates/aether-core/src/sims/{turing,hopfield,rayleigh_benard,ising_3d}.rs` first (being replaced concurrently; rely on standard APIs + META ids/presets).
- turing: near-uniform initial state develops pattern contrast (contrast grows after 80 steps), fields bounded finite.
- hopfield: energy decreases during deterministic recall (T=0.001, noise 0.2) and overlap improves after updates.
- rayleigh_benard: rolls preset produces Nusselt Number > 1 and nonzero kinetic energy after 80 steps; conduction preset remains finite.
- ising_3d: T=1 ferromagnetic preserves |magnetization| > 0.8, T=8 paramagnetic gives |m| < 0.3.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "i18n_wave22",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: add 4 new sims translations",
    "prompt": """Edit ONLY `web/i18n_sims_6.js` (read it and the stubs `crates/aether-core/src/sims/{turing,hopfield,rayleigh_benard,ising_3d}.rs` first). Append entries to SIM_TRANSLATIONS_6 (keep existing entries and export name) for ids: turing, hopfield, rayleigh_benard, ising_3d. Same schema as existing: name_vi, category_vi, desc_vi, explain_vi (3-5 Vietnamese sentences: visible phenomenon, mechanism accurate to code, what to try), explain_en (2-3 sentences), controls_vi (EVERY non-button control key), options_vi (for select controls: turing view_mode, rayleigh_benard view_mode), presets_vi (every preset id). Exact keys from stub CONTROLS/PRESETS. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "docs_wave22",
    "file": "README.md + CHANGELOG.md + docs/simulations.md + docs/simulations-extended.md + docs/experiments.md",
    "role": "Document Wave 22 sims (76 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`. Read them and stubs `crates/aether-core/src/sims/{turing,hopfield,rayleigh_benard,ising_3d}.rs` first. Update counts 72 -> 76; add rows/sections (equations, controls, presets, metrics) for turing (Biology), hopfield (Complex Systems), rayleigh_benard (Fluid), ising_3d (Statistical); add 3 guided experiments each in experiments.md; add Wave 22 CHANGELOG entry. Keep existing content intact. Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave22",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add Wave 22 sims",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read it first). Add convergence/conservation entries for turing, hopfield, rayleigh_benard, ising_3d in `run_convergence()` JSON matching existing style; keep JSON valid and existing entries intact. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "e2e_wave22",
    "file": "tests/wasm_abi.mjs + tests/i18n_check.mjs",
    "role": "Tests: 76 sims coverage",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/i18n_check.mjs` (read first). Update expected counts 72 -> 76 (>= 76). In i18n_check.mjs ensure the 4 new ids (turing, hopfield, rayleigh_benard, ising_3d) are required like the others (check how 69/72 was handled). Keep existing checks. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "docs_bench_wave22",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for 76 sims",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read first). Update counts 72 -> 76 and add perf notes for turing (128x128 4 substeps), hopfield (N<=100 updates), rayleigh_benard (96x64 SOR Poisson), ising_3d (10^3 spins x sweeps). Keep existing content; estimates only, no fabricated timings. Call finish immediately after edits."""
  },
]

async def run_task(t):
    prompt = f"""Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{t["file"]}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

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
print(f"Completed {len(results)} Wave 22a tasks.")
