phase("Wave 13 — Magnetic Pendulum, MHD, Fourier Optics retries + Help/Shortcuts/Theme/Bench/Docs/E2E/SW/Deslop")

TASKS = [
  {
    "id": "magnetic_pendulum",
    "file": "crates/aether-core/src/sims/magnetic_pendulum.rs",
    "role": "Rust sim: Magnetic Pendulum Chaos (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/magnetic_pendulum.rs` (stub) with `MagneticPendulumSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs` and `drawlist.rs` first. Keep it COMPACT and write it in ONE `write_file` call IMMEDIATELY, then call `finish` — do not spend turns deliberating.
Spec (compact <=210 lines INCLUDING tests): 2D magnetic pendulum bob with RK4/Verlet: acceleration = -k*pull*pos - damping*v + sum over 3 magnets (equilateral triangle, radius R) of strength*(m - pos)/(|m - pos|^2 + eps^2)^1.5. Trails (VecDeque/ring buffer), optional coarse fractal basin grid precomputed on reset (24x18 points colored by winning magnet, drawn as small circles when show_basins). Pointer sets/drags bob position. Presets: three_magnets, fractal_basins, two_magnets, driven_swirl, chaotic_swarm. Controls: magnet_strength, magnet_radius, damping, gravity_pull, initial_x, initial_y, trail_length, time_scale, show_basins, seed. Metrics: Speed, Energy, Nearest Magnet, Distance, Trail, Steps. Tests (3): damping settles near a magnet, sensitive initial conditions diverge/settle differently, render emits finite segments/circles & presets work.
STRICT LIMIT: <=210 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "mhd",
    "file": "crates/aether-core/src/sims/mhd.rs",
    "role": "Rust sim: 2D Magnetohydrodynamics (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/mhd.rs` (stub) with `MhdSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs`, `colormaps.rs`, and `crates/aether-core/src/math/fft.rs` first. Keep it COMPACT and write in ONE `write_file` call IMMEDIATELY, then call `finish`.
Spec (compact <=230 lines INCLUDING tests): 64x64 periodic 2D incompressible MHD in vorticity ω and flux A: ω_t + {ψ,ω} = {A,j} + ν∇²ω, A_t + {ψ,A} = η∇²A, with ω = -∇²ψ and j = -∇²A solved via crate::math::fft::fft2d (k² division; zero mode 0). Use spectral derivatives for Poisson brackets {f,g} = f_x g_y - f_y g_x (or central differences on 64x64) and explicit RK2/Euler with CFL-safe small dt. Render `render_field` of current j / vorticity ω / |B| (select view) with colormap. Pointer adds a localized Gaussian ω/A pulse. Presets: orszag_tang, current_sheet, kelvin_helmholtz, magnetosonic, taylor_green. Controls: resistivity, viscosity, alfven_speed, dt, time_scale, view_mode, seed. Metrics: Magnetic Energy, Kinetic Energy, Max Current, div B residual, Steps. Tests (3): div B ~ 0, energies finite/bounded, Orszag-Tang evolves and render non-uniform finite.
STRICT LIMIT: <=230 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "fourier_optics",
    "file": "crates/aether-core/src/sims/fourier_optics.rs",
    "role": "Rust sim: Fourier Optics & Diffraction (retry)",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/fourier_optics.rs` (stub) with `FourierOpticsSim`.
Read ONLY `crates/aether-core/src/engine/mod.rs`, `colormaps.rs`, and `crates/aether-core/src/math/fft.rs` first. Keep it COMPACT and write in ONE `write_file` call IMMEDIATELY, then call `finish`.
Spec (compact <=210 lines INCLUDING tests): 64x64 2D scalar diffraction via crate::math::fft::fft2d. Build aperture mask (single slit, double slit, circular/Airy, hexagonal, grating) in real space; Fraunhofer = |FFT(aperture)|², Fresnel = |IFFT(FFT(aperture) * exp(-i π λ z (fx²+fy²)))|². Render `render_field` of log(1+g*I) normalized with colormap. Pointer shifts aperture center. Presets: single_slit, double_slit, airy_disk, hex_aperture, grating. Controls: wavelength, slit_width, slit_separation, propagate_z, mode (fraunhofer/fresnel), aperture, log_gain, time_scale, seed. Metrics: Peak Intensity, Central Width, First Minimum, Fringe Count, Energy, Steps. Tests (3): single slit symmetric central max, double-slit fringe spacing scales with λz/d, render non-uniform finite & presets work.
STRICT LIMIT: <=210 lines total! Write in ONE write_file call, then IMMEDIATELY call finish. Do NOT edit other files, do NOT run cargo."""
  },
  {
    "id": "ui_help_overlay",
    "file": "web/index.html",
    "role": "Update help overlay and accessibility labels",
    "prompt": """Edit ONLY `web/index.html` (read it and `web/app.js` first).
Update the help dialog (`#help-overlay` / `.help-dialog`) content to accurately document: 49 simulations across disciplines, search/favorites/recents, presets, sliders/selects/toggles, telemetry plot, Export PNG/CSV, Copy URL, Randomize Seed, Lab Notebook snapshots, telemetry recording CSV, dark/paper theme toggle, mobile Simulations/Controls panel toggles, FPS badge, and keyboard shortcuts (Space, R, ., F, ?, Escape). Add aria-label/role improvements where missing. Keep markup clean, no inline styles, no emoji, no font-size below 11px. Do NOT edit app.js/styles.css. Call finish immediately after edits."""
  },
  {
    "id": "ui_shortcuts_wave13",
    "file": "web/app.js",
    "role": "Add theme/favorite keyboard shortcuts",
    "prompt": """Edit ONLY `web/app.js` (read keyboard shortcut handler and favorites/theme functions first).
Add shortcuts: `T` toggles dark/paper theme, `S` toggles favorite for the active simulation; ignore when event target is an input/select/textarea or modifier keys (ctrl/meta/alt) are pressed. Preserve all existing shortcuts (Space, R, ., F, ?, Escape) and behavior. Keep file <= 980 lines. Do NOT edit other files, do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "bench_rs_expand",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Expand CLI bench-suite with new sims",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read it first).
Review existing bench-suite/convergence code and add new benchmark entries or convergence checks for recent sims where missing: soliton, em_wave, hydrogen, brownian, crystal_growth, seismic, rigid_body, percolation, gpe, elastic_beam, spin_wave. Keep existing output format/JSON valid and commands working. Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "docs_benchmarks_wave13",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Update benchmark and performance docs",
    "prompt": """Edit ONLY `docs/benchmarks.md` and `docs/performance.md` (read them and `crates/aether-cli/src/bench.rs` first).
Update for 49 simulations: describe CLI `bench`, `bench-suite`, `convergence`, `validate`, `metrics` commands, how to measure frame time and WASM render cost, expected bottlenecks (field renders vs drawlist batching, seismic substeps, FFT sims), and reproducible commands. Keep honest wording (no fabricated measured numbers; label estimates/methodology). Call finish immediately after edits."""
  },
  {
    "id": "ui_theme_contrast",
    "file": "web/styles.css",
    "role": "Audit theme contrast and polish styles",
    "prompt": """Edit ONLY `web/styles.css` (read `web/index.html`, `web/app.js`, `web/styles.css` first).
Audit dark and `html[data-theme="paper"]` styles for contrast and polish: help dialog, new categories in sim list, fps badge, mobile rail toggles, favorite star, recording indicator, notebook items, select/range controls. STRICT: every functional font-size >= 11px; no side-tab accent borders; no violet/lavender; no gradient text; no glass blur; no nested cards; no emoji; preserve focus-visible and reduced-motion. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "e2e_wave13",
    "file": "tests/ui_e2e.mjs",
    "role": "Strengthen UI E2E checks",
    "prompt": """Edit ONLY `tests/ui_e2e.mjs` (read it first).
Keep the pause-before-loop fix and all existing checks. Add smoke checks: help overlay content mentions shortcuts/features, notebook snapshot button exists and clicking creates an item in notebook list, telemetry plot canvas exists, export PNG/CSV and Copy URL buttons exist and are enabled, FPS badge numeric, and after all sims loop restore play state. Ensure test remains fast (<90s) and exits cleanly. Do NOT run node/cargo. Call finish immediately after edits."""
  },
  {
    "id": "sw_wave13",
    "file": "web/sw.js",
    "role": "Bump service worker cache for Wave 13",
    "prompt": """Edit ONLY `web/sw.js` (read it first). Bump CACHE version to `aether-v13` and keep network-first strategy for html/js/css/wasm, never cache `/credit.json`, precache ASSETS, clean old caches. Call finish immediately after edit."""
  },
  {
    "id": "deslop_wave13",
    "file": "crates/aether-core/src/sims/{spin_wave,percolation,elastic_beam,gpe}.rs",
    "role": "Clean remaining dead-code warnings",
    "prompt": """Edit ONLY `crates/aether-core/src/sims/spin_wave.rs`, `percolation.rs`, `elastic_beam.rs`, `gpe.rs` (read them first).
Inspect for unused helper functions/fields/methods that would trigger `dead_code` or `unused` warnings (e.g. unused hsv in percolation, unused helpers in gpe/spin_wave/elastic_beam). Remove them or add minimal `#[allow(dead_code)]` only when needed for test-only helpers. Do NOT change simulation behavior or public APIs/metrics; keep tests intact. Do NOT run cargo; call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 13 tasks.")
