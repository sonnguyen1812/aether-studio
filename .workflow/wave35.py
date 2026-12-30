phase("Wave 35 — Full rayleigh_taylor & izhikevich_network, new fpu_chain & quantum_walk (89 sims) + validation, i18n, docs, bench, tests")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "sim_rayleigh_taylor",
    "file": "crates/aether-core/src/sims/rayleigh_taylor.rs",
    "role": "Rust sim: Rayleigh-Taylor full",
    "prompt": """Replace the stub in `crates/aether-core/src/sims/rayleigh_taylor.rs` with a genuine 2D incompressible Boussinesq Rayleigh-Taylor solver on the 96x64 grid (streamfunction-vorticity with buoyancy, advection, viscosity, scalar diffusion, SOR Poisson solve, no-slip/slip walls, heavy fluid on top with a perturbed interface). MUST keep exact META, CONTROLS (keys/labels/ranges/defaults: atwood, gravity, viscosity, diffusion, perturbation, time_scale, view_mode, seed), PRESETS ids/names (single_mode, multi_mode, bubble_spike, weak_gravity, turbulent) and option values (`density`, `vorticity`, `speed`). Give each preset distinct initial conditions (single-mode cosine perturbation, multi-mode fingers, localized bubble+spike, low gravity/Atwood, multi-wavelength turbulent seeding). Keep metrics names "Mixing Fraction" and "Steps" and primary metric "Mixing Fraction"; you may add "Kinetic Energy" and "Interface Thickness" metrics. Preserve behavior expected by existing validation test `rayleigh_taylor_mixing_grows_and_presets_stay_finite` in `crates/aether-core/tests/physics_validation.rs` (single_mode at dt=1.0 for 300 steps must have Mixing Fraction grow > 0.02, finite bounded metrics, reset clears steps; dt=1/60 for 20 steps finite for all presets). Implement `view_mode` rendering (density/vorticity/speed) via render_field and pointer disturbance. Add unit tests for growth, bounds, presets render. Keep the file under ~380 lines, compile-clean Rust (no external crates).""",
  },
  {
    "id": "sim_izhikevich_network",
    "file": "crates/aether-core/src/sims/izhikevich_network.rs",
    "role": "Rust sim: Izhikevich full",
    "prompt": """Replace the stub in `crates/aether-core/src/sims/izhikevich_network.rs` with a full 100-neuron Izhikevich spiking network: per-neuron (v,u,a,b,c,d) dynamics integrated with 2 substeps of dt=0.5 ms (or equivalent stable scheme), excitatory/inhibitory population per `excitatory_ratio`, a sparse/dense synaptic weight matrix generated from `seed` with coupling strength `coupling`, synaptic current decay, external `input_current`, Gaussian/uniform noise scaled by `noise`, and proper spike reset at v>=30 (v=c, u+=d). Give each PRESET (tonic_spiking, synchronized_burst, asynchronous, chattering, fast_spiking) genuinely distinct neuron parameters (RS, IB, CH, FS, LTS) and network/input regimes so Firing Rate and Sync Index differ. MUST keep exact META, CONTROLS keys/labels/ranges/defaults, PRESETS ids/names, and metrics names "Firing Rate", "Sync Index", "Mean Voltage", "Steps"; primary metric "Firing Rate". Render via render_drawlist: neuron grid colored by membrane potential with spike flashes, plus a spike raster strip showing recent spiking history (use dl.line/dl.circle). Pointer stimulates a neuron. Existing validation `izhikevich_tonic_spiking_fires_and_all_presets_stay_finite` must pass (tonic_spiking fires with mean rate >0.01 over 200 steps at dt=1/60; all metrics finite; Steps exact). Add unit tests. Keep under ~330 lines, compile-clean Rust (std only).""",
  },
  {
    "id": "sim_fpu_chain",
    "file": "crates/aether-core/src/sims/fpu_chain.rs",
    "role": "Rust sim: FPU chain full",
    "prompt": """Upgrade `crates/aether-core/src/sims/fpu_chain.rs` to a polished, accurate Fermi-Pasta-Ulam-Tsingou chain: 128 masses with fixed ends, alpha (quadratic) + beta (quartic) springs, symplectic velocity Verlet with substepping (h<=0.015, max 16 substeps), damping, live alpha/beta updates. Keep exact META, CONTROLS keys/labels/ranges/defaults (alpha, beta, damping, time_scale, view_mode, seed), PRESETS (alpha_chain, beta_chain, localized_packet, thermal, recurrence) and view_mode options (displacement, velocity, energy). Make presets distinct: alpha_chain (alpha=0.25,beta=0, single fundamental mode), beta_chain (alpha=0,beta=0.3, mode), localized_packet (Gaussian wavepacket), thermal (random bath), recurrence (alpha=0.25,beta=0.15, low-amplitude mode for near-recurrence). Add accurate modal energy spectrum computation (projection onto sine modes; include "Mode Energy Spread" or "Recurrence" metrics), keep existing metrics names ("Total Energy", "Kinetic Energy", "Potential Energy", "Energy Drift", "Recurrence", "Max Displacement", "Steps"), primary "Recurrence". Improve render_drawlist: spring chain colored by displacement/velocity/energy plus a compact energy/mode spectrum bar strip. Pointer injects localized kick. Unit tests: energy conservation, recurrence/energy transfer, presets render. Keep under ~350 lines, compile-clean Rust (std only).""",
  },
  {
    "id": "sim_quantum_walk",
    "file": "crates/aether-core/src/sims/quantum_walk.rs",
    "role": "Rust sim: Quantum walk full",
    "prompt": """Upgrade `crates/aether-core/src/sims/quantum_walk.rs` to a polished, physically accurate 1D discrete-time quantum walk on 256 sites: complex two-component coin state, generalized coin C(theta)=[[cos,sin],[sin,-cos]], shift operator (L moves left, R moves right), normalized initial state (delta or Gaussian of width `initial_width`), dephasing noise `decoherence` (per-site random phase kick) that tunes ballistic -> diffusive crossover, absorbing/zero boundaries. Keep exact META, CONTROLS keys/labels/ranges/defaults (coin_angle, decoherence, initial_width, time_scale, view_mode, seed), PRESETS ids/names (hadamard_ballistic, grover_coin, localized, decoherent, wide_packet) and view_mode options (probability, phase). Presets must set distinct coin_angle/decoherence/initial_width (Hadamard theta=pi/4 ballistic; Grover-like; localized theta~0; decoherent noise; wide Gaussian). Keep metrics names "Spread (σ)", "Mean Position", "Norm", "Peak Probability", "Inverse IPR", "Entropy", "Steps"; primary "Spread (σ)". Ensure norm is conserved to <5% over 80 steps, hadamard_ballistic spreads >5 after 80 steps, decoherent has smaller spread than ballistic after same steps. Improve render_drawlist: probability bars with peak dots, phase coloring, mean-position marker, and a faint classical Gaussian sqrt(t) envelope for comparison (use dl.line). Pointer resets packet at click x. Unit tests for norm, ballistic spread, decoherence suppression, presets render. Keep under ~360 lines, compile-clean Rust (std only).""",
  },
  {
    "id": "validation_wave35",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: Wave 35",
    "prompt": """Append two new `#[test]` functions to `crates/aether-core/tests/physics_validation.rs` for the two new sims:
1) `fpu_chain_conserves_energy_and_recurs`: import `aether_core::sims::fpu_chain::FpuChainSim`, apply preset "recurrence", run 200 steps at dt=1/60, assert Total Energy finite positive and Energy Drift finite (< 10% drift), Recurrence finite in [-1.1,1.1], Max Displacement finite, Steps == 200, and all presets render_drawlist finite.
2) `quantum_walk_norm_and_ballistic_spread`: import `aether_core::sims::quantum_walk::QuantumWalkSim`, apply "hadamard_ballistic", run 80 steps at dt=1/60, assert Norm within 0.05 of 1.0, Spread (σ) > 5 and finite, Steps == 80; then apply "localized" and verify Spread (σ) stays smaller than ballistic after 40 steps; all presets render_drawlist finite.
Use existing helpers/style in the file (metric_f64, DrawList). Do NOT modify existing tests. Do not run cargo. Finish immediately after the single edit.""",
  },
  {
    "id": "i18n_wave35",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: fpu_chain + quantum_walk",
    "prompt": """Add complete Vietnamese and English translations for `fpu_chain` and `quantum_walk` to `SIM_TRANSLATIONS_6` in `web/i18n_sims_6.js` (read the file first and follow its exact structure). Read `crates/aether-core/src/sims/fpu_chain.rs` and `crates/aether-core/src/sims/quantum_walk.rs` for META/CONTROLS/PRESETS/options. Each entry MUST include: name_vi, category_vi, desc_vi, explain_vi (>=100 chars Vietnamese with diacritics explaining the phenomenon), explain_en (>=50 chars), controls_vi for every control key (alpha, beta, damping, time_scale, view_mode, seed for fpu_chain; coin_angle, decoherence, initial_width, time_scale, view_mode, seed for quantum_walk), presets_vi for every preset id, options_vi for every select option value (displacement/velocity/energy; probability/phase). Also verify rayleigh_taylor and izhikevich_network entries still match the current source controls/presets/options and fix if any mismatch. Do not touch other files. Single edit then finish.""",
  },
  {
    "id": "docs_counts_wave35",
    "file": "README.md, README.vi.md, CHANGELOG.md, docs/simulations.md, docs/simulations-extended.md, docs/experiments.md, docs/experiments-vi.md, docs/physics-catalog.md, docs/danh-muc-vat-ly-vi.md",
    "role": "Docs: 89 sims counts",
    "prompt": """Update all simulation counts from 87 to 89 across `README.md`, `README.vi.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`, `docs/experiments-vi.md`, `docs/physics-catalog.md`, `docs/danh-muc-vat-ly-vi.md`. Search each file for 87/85/etc. counts and update only count phrases/catalog entries. Add `fpu_chain` (Mechanics) and `quantum_walk` (Quantum) to the catalog tables/lists in docs/simulations.md, docs/simulations-extended.md, docs/physics-catalog.md, docs/danh-muc-vat-ly-vi.md, docs/experiments.md, docs/experiments-vi.md if those files enumerate sims, and note the Wave 35 full implementations of `rayleigh_taylor` and `izhikevich_network`. Also add a CHANGELOG entry for Wave 35. Do not modify Rust or JS. Use precise string replacements/edits and finish.""",
  },
  {
    "id": "docs_sims_fpu",
    "file": "docs/sims-vi/fpu_chain.md, docs/sims-en/fpu_chain.md, docs/fpu-chain-vi.md",
    "role": "Docs: FPU chain VI/EN",
    "prompt": """Create three accurate documentation files for the new `fpu_chain` simulation by reading `crates/aether-core/src/sims/fpu_chain.rs`:
- `docs/sims-vi/fpu_chain.md` (~90-130 lines Vietnamese with full diacritics): overview, physics (Fermi-Pasta-Ulam-Tsingou 1955, alpha/beta springs, recurrence vs thermalization), exact controls/ranges/defaults, all 5 presets, metrics and how to read them, pointer interaction, 4-5 experiments.
- `docs/sims-en/fpu_chain.md` (~90-130 lines English): same content.
- `docs/fpu-chain-vi.md` (~100-150 lines Vietnamese): deeper mathematical/physical notes (Hamiltonian, normal modes, FPU recurrence, thermodynamic limit, connection to KdV/solitons and thermalization), with equations.
Accurate to actual code; do not invent controls or metrics. Write files and finish.""",
  },
  {
    "id": "docs_sims_qwalk",
    "file": "docs/sims-vi/quantum_walk.md, docs/sims-en/quantum_walk.md, docs/quantum-walk-vi.md",
    "role": "Docs: Quantum walk VI/EN",
    "prompt": """Create three accurate documentation files for the new `quantum_walk` simulation by reading `crates/aether-core/src/sims/quantum_walk.rs`:
- `docs/sims-vi/quantum_walk.md` (~90-130 lines Vietnamese with full diacritics): overview, discrete-time quantum walk physics (coin, shift, interference, ballistic σ∝t vs classical σ∝√t, dephasing), exact controls/ranges/defaults, all 5 presets, metrics and how to read them, pointer interaction, 4-5 experiments.
- `docs/sims-en/quantum_walk.md` (~90-130 lines English): same content.
- `docs/quantum-walk-vi.md` (~100-150 lines Vietnamese): deeper mathematical notes (unitary evolution, Hadamard/Grover coins, dispersion, decoherence/dephasing, algorithmic applications), with equations.
Accurate to actual code; do not invent controls or metrics. Write files and finish.""",
  },
  {
    "id": "bench_wave35",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add Wave 35 sims",
    "prompt": """Inspect `crates/aether-cli/src/bench.rs` and add benchmark + convergence study entries for `fpu_chain` and `quantum_walk` (and ensure `rayleigh_taylor` and `izhikevich_network` exist; add if missing), following the exact patterns of existing `maxwell_2d_json` / `orbital_resonance_json` and `conservation_study` entries. Keep code compile-clean (no new dependencies). Do not run cargo. Finish immediately after the edit.""",
  },
  {
    "id": "tests_wave35",
    "file": "tests/wasm_abi.mjs, tests/i18n_check.mjs",
    "role": "Tests: 89 sims coverage",
    "prompt": """Update `tests/wasm_abi.mjs` and `tests/i18n_check.mjs` from 87 to 89 simulations and add `fpu_chain` and `quantum_walk` to REQUIRED_SIM_IDS (check existing formatting/ordering). Do not modify any other files; do not run node/cargo. Single edit per file then finish.""",
  },
  {
    "id": "docs_index_wave35",
    "file": "docs/sims-vi/README.md, docs/sims-en/README.md, docs/tutorials-vi/README.md, docs/tutorials-en/README.md, docs/bai-tap-vi/README.md, docs/exercises-en/README.md",
    "role": "Docs: indexes 89 sims",
    "prompt": """Update index READMEs to include the new simulations `fpu_chain` and `quantum_walk` (and links to docs/fpu-chain-vi.md and docs/quantum-walk-vi.md where appropriate):
- `docs/sims-vi/README.md`, `docs/sims-en/README.md`: add fpu_chain and quantum_walk rows/links, update counts to 89.
- `docs/tutorials-vi/README.md`, `docs/tutorials-en/README.md`: mention the new sims in relevant mechanics/quantum sections if lists exist; update counts.
- `docs/bai-tap-vi/README.md`, `docs/exercises-en/README.md`: ensure links to all exercise files exist (check actual files on disk) and mention new sims in relevant topic descriptions if suitable.
Do not delete existing content. Accurate only. Finish after edits.""",
  },
]

async def run_task(t):
    prompt = COMMON.format(file=t["file"]) + "\n" + t["prompt"] + "\n\nWhen finished, call `finish` with an object: `{\"files\": [\"...\"], \"summary\": \"...\", \"notes\": \"...\"}`."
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
print(f"Completed {len(results)} Wave 35 tasks.")
