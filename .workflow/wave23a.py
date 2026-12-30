phase("Wave 23a — Lotka–Volterra, Chua's Circuit, Coupled Pendulums, Izhikevich Network (80 sims) + validation, i18n, docs, bench, tests")

TASKS = [
  {
    "id": "lotka_volterra",
    "file": "crates/aether-core/src/sims/lotka_volterra.rs",
    "role": "Rust sim: Lotka–Volterra",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/lotka_volterra.rs` (stub compiles). Read ONLY this file first (do NOT read other sims). Keep exact META/CONTROLS/PRESETS ids. Improve within <=230 lines: RK4 ODE with optional weak Allee/harvesting terms per preset; presets: classic (closed orbits), stable (at equilibrium x=gamma/delta, y=alpha/beta with tiny perturbation), damped (add small damping term -eps*x to prey or + logistic carrying capacity), outbreak (high prey0, low pred0), harvest (constant harvest rate on prey creating cycles/collapse); phase portrait (prey x-axis, predator y-axis, trail colored by time) + time-series inset (prey copper, predator cyan lines); pointer sets state at click. Metrics: Prey, Predators, Mean Prey (window), Mean Predators, Steps. primary Prey.
Tests (3): equilibrium fixed point stays constant (stable preset or init at gamma/delta, alpha/beta drift < 1e-6 over 100 steps); conserved quantity H = delta*x - gamma*ln(x) + beta*y - alpha*ln(y) stays constant for classic preset (drift < 1e-2); render finite segments/circles & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "chua_circuit",
    "file": "crates/aether-core/src/sims/chua_circuit.rs",
    "role": "Rust sim: Chua's Circuit",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/chua_circuit.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=240 lines: RK4 with substeps h<=0.005; presets double_scroll (alpha 15.6, beta 28, m0 -1.143, m1 -0.714), single_scroll (alpha 10.5, beta 14.87, m0 -1.27, m1 -0.68), periodic (alpha 12, beta 20, m0 -1.0, m1 -0.5 with suitable state), funnel (alpha 15.6, beta 28, m0 -1.143, m1 -0.714 + extra? use different initial or beta), chaos_2 (alpha 14, beta 24, m0 -1.2, m1 -0.6); set initial state (0.1,0,0) per preset; 3D rotating projection of attractor trail (fading segments colored by speed) + small x-y projection inset using segments (no extra circles except current point); pointer perturbs state. Metrics: x, y, z, Speed, Steps. primary x.
Tests (3): double_scroll stays bounded finite and visits both scrolls (x takes both signs < -1 and > 1 over 600 steps); periodic preset returns near start (bounded orbit with small spread or finite); render finite segments/circles & presets work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "coupled_pendulums",
    "file": "crates/aether-core/src/sims/coupled_pendulums.rs",
    "role": "Rust sim: Coupled Pendulum Chain",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/coupled_pendulums.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=240 lines: velocity Verlet or RK4 (4 substeps h<=0.01) with exact nonlinear sin(theta) + spring coupling κ(θ_{i+1}-2θ_i+θ_{i-1}) and damping; periodic boundary? open chain is fine; presets fundamental (sin(πf)), second (sin(2πf)), beat (left half displaced -> beating energy transfer), localized (gaussian wavepacket), random; energy formula consistent E = Σ 0.5ω² + g(1-cosθ) + 0.5κ(θ_{i+1}-θ_i)²; render: pivots + rods + bobs (size by energy/speed), faint coupling lines between bobs, plus energy/angle envelope ribbon at bottom (segments); pointer kicks nearest pendulum. Metrics: Total Energy, Mean Angle, Max Angle, Wave Speed? keep "Total Energy", "Max Angle", "Mean Angle", "Steps". primary Total Energy.
Tests (3): small-amplitude fundamental mode oscillates at expected frequency ~sqrt(g + κ*4 sin²(π/(2N))) within 10% (measure zero crossings or FFT-free peak counting); undamped energy conserved (drift < 1e-3 over 100 steps); render finite segments/circles & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "izhikevich_network",
    "file": "crates/aether-core/src/sims/izhikevich_network.rs",
    "role": "Rust sim: Izhikevich Spiking Network",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/izhikevich_network.rs` (stub compiles). Read ONLY this file first. Keep exact META/CONTROLS/PRESETS ids. Improve within <=260 lines: N=100 neurons with Izhikevich parameters per preset: tonic_spiking (RS a=0.02,b=0.2,c=-65,d=8, I=5), synchronized_burst (IB/RS with strong coupling + input), asynchronous (random inputs), chattering (CH a=0.02,b=0.2,c=-50,d=2), fast_spiking (FS a=0.1,b=0.2,c=-65,d=2); Euler substeps dt<=0.5 ms (e.g., 2 ms per frame split into 4 substeps of 0.5); synaptic coupling: fired neuron adds coupling*2*sign to others (excitatory +, inhibitory -), decay spikes; raster plot: last 80 steps spike history per neuron as bright marks (keep Vec<Vec<f32>> or ring buffer 100x80), plus 2D grid view of neurons colored by membrane potential (two panels via drawlist: raster left/top, grid right/bottom); pointer stimulates nearest neuron. Metrics: Firing Rate (per frame fraction), Sync Index, Mean Voltage, Steps. primary Firing Rate.
Tests (3): tonic_spiking fires (some spikes within 40 steps with input_current 5); fast_spiking/chattering presets differ in firing rate; render finite segments/circles & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "validation_wave23",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: Wave 23 sims",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep existing tests intact). Read the current stubs `crates/aether-core/src/sims/{lotka_volterra,chua_circuit,coupled_pendulums,izhikevich_network}.rs` first for public APIs/metrics.
- lotka_volterra: classic preset conserves H = δx − γln x + βy − αln y within 1e-2 over 200 steps and populations stay positive finite.
- chua_circuit: double_scroll stays bounded (|x|,|y|,|z| < 50) and visits both scrolls (min x < -1, max x > 1 over 600 steps).
- coupled_pendulums: fundamental preset small amplitude stays near fundamental frequency and undamped energy drift < 1e-2 over 150 steps.
- izhikevich_network: tonic_spiking produces nonzero firing rate (>0.01) and mean voltage finite; all presets finite.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "i18n_wave23",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: add 4 new sims",
    "prompt": """Edit ONLY `web/i18n_sims_6.js` (read it and the stubs `crates/aether-core/src/sims/{lotka_volterra,chua_circuit,coupled_pendulums,izhikevich_network}.rs` first). Append entries to SIM_TRANSLATIONS_6 (keep existing) for ids: lotka_volterra, chua_circuit, coupled_pendulums, izhikevich_network. Same schema: name_vi, category_vi, desc_vi, explain_vi (3-5 Vietnamese sentences: visible phenomenon, mechanism, what to try), explain_en (2-3 sentences), controls_vi (EVERY non-button control key), options_vi (select controls: coupled_pendulums initial_mode), presets_vi (every preset id). Exact keys from stub CONTROLS/PRESETS. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "docs_wave23",
    "file": "README.md + CHANGELOG.md + docs/simulations.md + docs/simulations-extended.md + docs/experiments.md",
    "role": "Document Wave 23 sims (80 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`. Read them and stubs `crates/aether-core/src/sims/{lotka_volterra,chua_circuit,coupled_pendulums,izhikevich_network}.rs` first. Update counts 76 -> 80; add rows/sections for lotka_volterra (Complex Systems), chua_circuit (Chaos), coupled_pendulums (Mechanics), izhikevich_network (Neuroscience) with equations, controls, presets, metrics; add 3 guided experiments each in experiments.md; Wave 23 CHANGELOG entry. Keep existing content. Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave23",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add Wave 23 sims",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read first). Add convergence/conservation entries for lotka_volterra, chua_circuit, coupled_pendulums, izhikevich_network in `run_convergence()` matching existing JSON style. Keep valid JSON. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "e2e_wave23",
    "file": "tests/wasm_abi.mjs + tests/i18n_check.mjs",
    "role": "Tests: 80 sims coverage",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs` and `tests/i18n_check.mjs` (read first). Update counts 76 -> 80 (>= 80); require the 4 new ids (lotka_volterra, chua_circuit, coupled_pendulums, izhikevich_network) in i18n_check if explicit list is used. Keep existing checks. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "docs_bench_wave23",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for 80 sims",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read first). Update counts 76 -> 80 and add perf notes for lotka_volterra (RK4 ODE), chua_circuit (RK4 12 substeps), coupled_pendulums (N<=48 chain), izhikevich_network (100 neurons + raster). Estimates only. Call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 23a tasks.")
