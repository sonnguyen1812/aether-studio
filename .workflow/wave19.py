phase("Wave 19 — Slime Mold (Physarum polycephalum) 4-mode sim + research docs (EN/VI) + Vietnamese i18n + phenomenon explanations + validation + docs")

I18N_SPEC = """JS file format (ES module, no imports needed):
export const SIM_TRANSLATIONS_N = {
  sim_id: {
    name_vi: "...", category_vi: "...", desc_vi: "...",
    explain_vi: "3-5 cau tieng Viet co dau day du, giai thich HIEN TUONG (quan sat thay gi), CO CHE vat ly/toan hoc dung voi code that, va GOI Y thu gi (keo chuot, doi tham so/preset). Cac doan cach nhau bang \\n\\n neu can.",
    explain_en: "2-3 accurate English sentences explaining the phenomenon, mechanism, and what to try.",
    controls_vi: { key: "nhan tieng Viet", ... },   // ALL non-button control keys of that sim, exact keys
    options_vi: { key: { value: "nhan tieng Viet" } }, // for every select control option (include only select controls; may be {})
    presets_vi: { preset_id: "ten tieng Viet", ... }   // ALL preset ids
  },
  ...
};"""

TASKS = [
  {
    "id": "slime_mold_sim",
    "file": "crates/aether-core/src/sims/slime_mold.rs",
    "role": "Rust sim: Physarum polycephalum 4-mode slime mold",
    "prompt": """REPLACE `crates/aether-core/src/sims/slime_mold.rs` (a stub exists) with the FULL `SlimeMoldSim` accurate model of Physarum polycephalum. Read the existing stub first for exact META/CONTROLS/PRESETS ids (keep them identical!). Read `crates/aether-core/src/sims/porous_flow.rs` for render_field/write_field style. One write_file call then finish. <=420 lines incl tests.
GRID: GW=160, GH=120, N=19200; fields trail/food/repel/render_buf; struct Agent{x,y,angle}. Keep existing struct fields + add what you need (e.g. maze graph arrays, streaming node/edge arrays). All code must be panic-free, finite (clamp outputs) and fast in debug: property_fuzz runs every preset x15 steps + 3 random-param configs x15 steps with random pointer, and cargo test must stay quick (<1s per sim).
behavior_mode select ("foraging"|"maze"|"streaming"|"memory"), set via preset: foraging_network & chemotaxis -> foraging; maze -> maze; shuttle -> streaming; habituation -> memory.
1) FORAGING (Jones 2010 PTS + chemotaxis): agents sense 3 points (F at angle, L/R at angle +- sensor_angle_deg, distance sensor_offset cells, toroidal wrap). sense(x,y) = trail*(1+2*food) - 3*repel. Steering: if F>L&&F>R keep; else if F<L&&F<R random turn +-turn_angle_deg; else if L>R turn -ta; else if R>L turn +ta. Move 1 cell*scale, wrap, deposit (1+0.5*food)*scale into trail (cap 40). Then diffuse (5-point blur weight `diffusion`) and multiply by (1 - decay*scale). Layout: food blobs radius 7 at (0.22W,0.28H),(0.78W,0.30H),(0.50W,0.78H); chemotaxis adds vertical repellent strip at x=GW/2 (salt/light). Agents spawn in ring radius 12 around center.
2) MAZE (Tero-Nakagaki adaptive conductance): MW=48, MH=32 node grid; build a braided DFS maze on odd cells (cells at (2i+1,2j+1), 23x15 cells) seeded by `seed`, remove ~35% of interior walls to create loops; source node (1,1), sink (MW-2,MH-2). Adjacency Vec<Vec<(usize,usize)>> (edge_idx, neighbor). Edges: len L=1.0 (or 1.0/1.414 diagonal not needed), initial conductance D=1.0, flow Q=0. Each step: solve Kirchhoff A p = b with b[src]=+1, b[sink]=-1, p[sink]=0 fixed, A_ii=sum D/L, A_ij=-D/L using 30 Gauss-Seidel/SOR (omega=1.5) iterations warm-started from previous p (only open nodes). Q_e = (D_e/L)(p_u-p_v). q_ref = mean(|Q_e| over edges).max(1e-9). Update D_e += rate*( (|Q_e|/q_ref)^flow_gamma - mortality*D_e ) with rate = 0.08*scale, clamp D in [1e-4, 200]. Recompute metrics: Active Veins = count(D_e > 0.1*max_D and > 1e-3), Path Length = BFS shortest edge count from src to sink (precomputed once at layout build), Mean Flow = q_ref.
3) STREAMING (peristaltic shuttle streaming): graph of 16x12=192 nodes with horizontal+vertical edges (all open, L=1); each edge radius r=0.8, D=r^4; each node oscillator phase phi_i (init random or spatial gradient), intrinsic frequency omega_i = TAU/period with period ~ 60 steps (scaled: omega = 6.283/(60.0/time_scale) with small +-5% dispersion from seed), volume amplitude V0=0.3. Each step: current source q_i = -V0*omega_i*cos(phi_i) (contraction expels fluid); solve Kirchhoff A p = q via 20 SOR iterations (warm start, gauge p[sink?] use p[0]=0 fixed); edge flow Q_e = (D_e/L)(p_u-p_v); shear stress tau_e = |Q_e| / (r_e^3 + 0.05); radius adaptation r_e += 0.02*scale*(tau_e - 0.4*r_e), clamp r in [0.15, 2.2], D=r^4. Phase coupling (Kuramoto): phi_i += scale*(omega_i + 0.25*sum_neighbors( sin(phi_j - phi_i) )/deg). Metrics: Mean Flow = mean |Q|, Flow Reversal = sum sign(Q_horizontal) normalized / count, Sync Order = |mean exp(i*phi)|, Mean Radius. NOTE: peristaltic contraction with phase gradient produces net directional shuttle flow that reverses as cos(phi) oscillates.
4) MEMORY (habituation + anticipation): use agent PTS on grid (reuse foraging loop, smaller default agent_count ok). Layout "habituation" (preset habituation): colony at left (agents spawn in disk radius 10 at (0.15W,0.5H)), food blob radius 8 at (0.85W,0.5H), vertical bitter repellent strip x in [0.46W,0.54W] (repel=1). Per-agent habituation H in [0,1]: each step H += 0.004*scale*(1-H) when agent is inside repel strip (exposure without harm), effective repellent = repel*(1-0.9*H); when repel==0 (withdrawn) H -= 0.002*scale*H (spontaneous recovery). Global habituation metric = mean H; agents crossing strip (x > 0.55W) count -> "Crossed %". Layout "anticipation" (if preset/behavior memory and food layout different — distinguish by preset name: habituation preset -> bitter strip; any other memory preset e.g. from chemotaxis? For property_fuzz memory mode without preset, default to habituation layout). Also add periodic dry-shock anticipation in memory mode: every stimulus_period steps a dry pulse lasts 4 steps (dryness=1) that raises global aversive light (repel_light=1) and lowers trail deposit; agents have expectation E (per-agent f32): E grows linearly each cycle (E += 1/(stimulus_period) * scale), after 3 cycles (step > 3*period) if the pulse is withheld (only apply dry pulse during first 3 cycles), then when E reaches ~1 (expected pulse time) agents trigger defensive contraction: speed*0.4 and no deposit during the expected window -> "Anticipation Response" metric = mean defensive response in withheld cycle minus baseline. Keep this deterministic & simple; all values finite. Metric "Anticipation" in [0,1] (0 before training; >0 when response fires at expected time in withheld cycle), "Habituation" = mean H (or 0 if anticipation layout).
RENDERING: render_field(w,h): sample 160x120 grid -> output; foraging/chemotaxis/memory: v = trail*0.45 + 1.6*food - 0.7*repel (clamp >=0); maze: wall cells 0.04, open node brightness = max incident D normalized (log1p(D)/log1p(maxD)), source/sink 1.0; streaming: for each edge rasterize midpoint/quarter points brightness = (r*0.8)*(0.5+0.5*tanh(Q_e*3)) plus node glow; write_field(buf,w,h,out,colormap,0.0,max(1e-3,max_v)).clamp upper <=4.0. Pointer: left adds food blob, right (buttons&2) adds repellent blob; in maze mode left click does nothing harmful (optional: add food).
METRICS (exact keys, all formatted finite): "Mode" (string), "Trail Mass" (f64), "Food Reached" (0..1), "Active Veins" (f64), "Path Length" (f64), "Mean Flow" (f64), "Sync Order" (0..1), "Habituation" (0..1), "Anticipation" (0..1), "Steps". primary_metric: match mode -> foraging "Trail Mass", maze "Active Veins", streaming "Mean Flow", memory "Habituation".
PRESETS in apply_preset set mode + layout + reset: foraging_network (foraging, agents 3500), chemotaxis (foraging + salt strip, agents 3000), maze (maze), shuttle (streaming), habituation (memory, habituation layout). set_param "behavior_mode" switches mode & resets; seed/agents reset.
TESTS (3, fast): (a) foraging: after 25 steps trail mass > 0 and finite; (b) maze: after 120 steps with default preset active_veins>0, path_length finite >0, flows finite, and network is denser than initial (total D increased or conductance concentrated: max_D > 1.1*min_D); (c) streaming: sync order finite in [0,1] and after 60 steps mean_flow > 0 and flow reversal metric finite; plus presets/controls/render/pointer smoke.
STRICT: keep META/CONTROLS/PRESETS identical to stub. Write ONE write_file, then IMMEDIATELY finish. Do NOT run cargo or edit other files."""
  },
  {
    "id": "docs_slime_mold",
    "file": "docs/slime-mold.md",
    "role": "Research doc: Physarum polycephalum (EN)",
    "prompt": """Create ONLY `docs/slime-mold.md` (research-grade English, ~200-280 lines). Read `crates/aether-core/src/sims/slime_mold.rs` and `docs/simulations-extended.md` style first (if slime_mold.rs is still being written, base on: 4 modes foraging/maze/streaming/memory with controls behavior_mode, agents, sensor_angle_deg, sensor_offset, turn_angle_deg, decay, diffusion, flow_gamma, mortality, stimulus_period, time_scale, seed; presets foraging_network, chemotaxis, maze, shuttle, habituation).
Cover accurately with citations: (1) Biology of Physarum polycephalum (plasmodial acellular slime mold, syncytium, foraging, chemotaxis to glucose/oats/amino acids, negative chemotaxis to salt/blue light/bitter quinine, vein network, shuttle streaming ~1 mm/s, ~90 s oscillation period, shear-stress remodeling); (2) Jones 2010 multi-agent PTS model (3 sensors F/L/R, sensor angle SA, rotation angle RA, deposit, decay, diffusion; stigmergy; SA~22.5-60, RA~30-45); (3) Tero-Kobayashi-Nakagaki 2007/2010 Physarum solver (Poiseuille Q=(D/L)(p_i-p_j), Kirchhoff sum Q=0, dD/dt=|Q|^gamma - mu D, gamma>1 bifurcation to shortest path; Nakagaki 2000 maze; Tero 2010 Tokyo rail); (4) shuttle streaming physics (actomyosin peristaltic contraction, pressure sources, phase synchronization/Kuramoto coupling, shear stress tau ~ |Q|/r^3, radius adaptation); (5) memory & habituation (Boisseau 2016 / Boussard 2019 bitter bridge habituation + spontaneous recovery + disruption; Saigusa 2008 / Reid 2012 periodic drying anticipation every 60 min; network-encoded memory); (6) How Aether maps each mechanism to the 4 modes, parameters, metrics, presets, and 5 guided validation experiments (network formation, chemotaxis vs aversion, maze shortest path convergence, flow reversal/synchronization, habituation/anticipation curves); (7) References list (Jones 2010 Artificial Life; Tero et al. 2007 J Theor Biol, 2010 Science; Nakagaki et al. 2000 Nature; Boisseau et al. 2016 Proc R Soc B; Boussard et al. 2019; Saigusa et al. 2008 PNAS; Reid et al. 2012 PNAS; Alim et al. 2017 PNAS). Be accurate, no fabricated numbers. Write ONE write_file then finish."""
  },
  {
    "id": "docs_slime_mold_vi",
    "file": "docs/slime-mold-vi.md",
    "role": "Tai lieu nghien cuu: Nam nhay Physarum (VI)",
    "prompt": """Create ONLY `docs/slime-mold-vi.md` (tieng Viet co dau day du, ~180-260 dong, chat luong nghien cuu). Doc `crates/aether-core/src/sims/slime_mold.rs` va `docs/simulations-extended.md` de nam chinh xac mode/tham so/preset (behavior_mode: foraging, maze, streaming, memory; presets: foraging_network, chemotaxis, maze, shuttle, habituation).
Noi dung: (1) Sinh hoc nam nhay Physarum polycephalum (nguyen sinh chat da nhan khong vach ngan, the plasmodium, kiem an bang hoa huong duong voi duong/yeu mach, hoa huong am voi muoi/anh sang xanh/vi dang; mang mach noi anastomosing; dong chay con thoi shuttle streaming ~1 mm/s, chu ky ~90 giay; tu dieu chinh duong kinh mach theo ung suat cat); (2) Mo hinh da tac nhan Jones 2010 (3 cam bien truoc/trai/phai, goc cam bien, goc quay, chat dong dau stigmergy, khuech tan/phan ra); (3) Bo giai maze Tero-Nakagaki (dinh luat Poiseuille, dinh luat Kirchhoff, phuong trinh dD/dt = |Q|^gamma - mu D, bifurcation khi gamma>1, thi nghiem maze Nakagaki 2000, mang tàu Tokyo Tero 2010); (4) Vat ly shuttle streaming (co actomyosin co bop dang song, nguon ap luc, dong bo pha Kuramoto, ung suat cat, thay doi ban kinh); (5) Tri nho & quen (habituation: Boisseeau 2016 / Boussard 2019, phuc hoi tu phat, mat tri nho khi pha mang; du doan dinh ky Saigusa 2008 / Reid 2012); (6) Anh xa tung co che vao 4 che do trong Aether, y nghia tham so, chi so do luong, 5 preset, 5 thi nghiem goi y de kiem chung; (7) Tai lieu tham khao. Viet chinh xac, khong bia so lieu. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_ui",
    "file": "web/i18n_ui.js",
    "role": "i18n: UI strings EN/VI",
    "prompt": """Create ONLY `web/i18n_ui.js`. Read `web/index.html` and `web/app.js` fully to capture ALL user-visible UI strings. Export:
export const UI_STRINGS = { en: { ... }, vi: { ... } };
BOTH `en` and `vi` must have the SAME keys (en = original English text, vi = natural Vietnamese with full diacritics, concise technical style; keep "Aether", "FPS", "CSV", "PNG", "JSON", "WASM" unchanged; "credit" -> "credit").
Required keys (at minimum):
brandSub, skipLink, simulation, panelToggles, simulations, controls, toggleSimsPanel, toggleControlsPanel, fpsLabel, creditMonitor, creditPrefix ("Credit —"), creditRemaining ("${usd} · ${hours}h left" -> vi "$${usd} · còn ${hours}h"), transport, stepTitle, playTitle, resetTitle, fullscreenTitle, disciplines, simListAria, railPlay, railReset, railStep, railFull, canvasAria, loading, equationAria, metricsAria, presets, presetsAria, parameters, parametersAria, palette, fieldColormap, telemetry, plotAria, metricsTableAria, explanationTitle, explanationEmpty, helpTitle, helpClose, helpAria, helpControlsHeading, helpControlsText, helpPhysicsNote, helpSelectSim, langToggleLabel, langToggleToEn, langToggleToVi, searchPlaceholder, searchAria, favoritesOnly, favoritesOnlyTitle, noFavoritesStar, noMatchingFavorites, noFavoritesYet, recent, favorites, export, exportPng, exportCsv, exportState, importState, record, stopRecording, copyUrl, copied, copyFailed, randomizeSeed, randomizeParams, nextPreset, copyMetrics, copyMetricsTitle, noMetrics, metricsCopied, labNotebook, saveSnapshot, exportNotebook, importNotebook, clear, noSnapshots, restore, delete, notebookCleared, snapshot, recordingDone, initFailedTitle, initFailedDetail, retry, loadFailedTitle, loadFailedDetail, importStateAria, importNotebookAria, themeToggleLabel, favToggleLabel, favFilterLabel, shortcuts: { "Play / pause": "...", "Reset": "...", "Step once": "...", "Fullscreen": "...", "Toggle theme": "...", "Toggle favorite": "...", "Select simulation": "...", "Cycle presets": "...", "Focus search": "...", "Cycle colormap": "...", "Toggle help": "...", "Close overlay": "..." }, metrics: { "Steps": "Bước", "Energy": "Năng lượng", ... } (map ~40 common metric labels found in sims: Steps, Energy, Temperature, Pressure, Density, Mass, Momentum, Speed, Velocity, Time, Radius, Flow Rate, Mean Flow, Trail Mass, Active Veins, Path Length, Sync Order, Habituation, Anticipation, Mode, Food Reached, Entropy, Order Parameter, Kinetic Energy, Potential Energy, Total Energy, Max Displacement, Voltage, Current, Magnetic Field, Electric Field, Wavelength, Frequency, Amplitude, Phase, Norm, Charge, Flux, Intensity, Population, Infected, Recovered, Active Veins, etc.; en values identical to key, vi accurate translation). Also templates: toastExportedState ("Exported state for {name}"), toastImportedState ("Imported {name} state"), toastImportedStateInvalid ("Imported {name} state ({n} invalid params skipped)"), toastStateImportFailed ("State import failed: {msg}"), toastExportedNotebook ("Exported {n} snapshots"), toastExportedEmpty ("Exported empty notebook"), toastImportedNotebook ("Imported {n} snapshots ({skipped} skipped)"), toastExportFailed ("Export failed: {msg}"), toastImportFailed ("Import failed: {msg}"), toastNoActiveSim ("No active simulation to export"), toastEngineNotReady ("Engine not ready"), toastRecordStop ("● Stop Recording").
Valid ES module JS, escape quotes properly. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_sims_1",
    "file": "web/i18n_sims_1.js",
    "role": "i18n sims 1: nbody..cloth",
    "prompt": f"""Create ONLY `web/i18n_sims_1.js` covering EXACTLY these 12 sim ids: nbody, fluid, wave, pendulum, lorenz, reaction, plasma, fractal, quantum, ising, sandpile, cloth.
Read each sim's Rust file in `crates/aether-core/src/sims/<id>.rs` (focus on META, CONTROLS, PRESETS, key mechanism — first ~150 lines + grep) so translations and explanations are ACCURATE to the real implementation.
{I18N_SPEC.replace('SIM_TRANSLATIONS_N', 'SIM_TRANSLATIONS_1')}
Replace N in export name with 1. explain_vi MUST explain the real phenomenon (what the user sees on screen, why it happens physically/mathematically, what to try) in 3-5 Vietnamese sentences; explain_en 2-3 sentences. controls_vi must include EVERY non-button control key (including select and toggle); options_vi must include every select option value for select controls. presets_vi every preset id. Valid ES module. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_sims_2",
    "file": "web/i18n_sims_2.js",
    "role": "i18n sims 2: boids..epidemic",
    "prompt": f"""Create ONLY `web/i18n_sims_2.js` covering EXACTLY these 12 sim ids: boids, kuramoto, rayoptics, dla, orbital3d, electrostatic, sph, physarum, lenia, blackhole, traffic, epidemic.
Read each sim's Rust file in `crates/aether-core/src/sims/<id>.rs` (META, CONTROLS, PRESETS, key mechanism) so translations and explanations are ACCURATE.
{I18N_SPEC.replace('SIM_TRANSLATIONS_N', 'SIM_TRANSLATIONS_2')}
Replace N in export name with 2. explain_vi 3-5 Vietnamese sentences on real phenomenon/mechanism/what to try; explain_en 2-3 sentences. controls_vi every non-button control key; options_vi every select option; presets_vi every preset id. Valid ES module. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_sims_3",
    "file": "web/i18n_sims_3.js",
    "role": "i18n sims 3: galton..soliton",
    "prompt": f"""Create ONLY `web/i18n_sims_3.js` covering EXACTLY these 12 sim ids: galton, hard_disks, erosion, billiards, chladni, raymarch3d, falling_sand, wildfire, celauto, chaos_map, vortex, soliton.
Read each sim's Rust file in `crates/aether-core/src/sims/<id>.rs` (META, CONTROLS, PRESETS, key mechanism) so translations and explanations are ACCURATE.
{I18N_SPEC.replace('SIM_TRANSLATIONS_N', 'SIM_TRANSLATIONS_3')}
Replace N in export name with 3. explain_vi 3-5 Vietnamese sentences on real phenomenon/mechanism/what to try; explain_en 2-3 sentences. controls_vi every non-button control key; options_vi every select option; presets_vi every preset id. Valid ES module. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_sims_4",
    "file": "web/i18n_sims_4.js",
    "role": "i18n sims 4: em_wave..mhd",
    "prompt": f"""Create ONLY `web/i18n_sims_4.js` covering EXACTLY these 12 sim ids: em_wave, hydrogen, brownian, crystal_growth, seismic, rigid_body, percolation, gpe, elastic_beam, magnetic_pendulum, spin_wave, mhd.
Read each sim's Rust file in `crates/aether-core/src/sims/<id>.rs` (META, CONTROLS, PRESETS, key mechanism) so translations and explanations are ACCURATE.
{I18N_SPEC.replace('SIM_TRANSLATIONS_N', 'SIM_TRANSLATIONS_4')}
Replace N in export name with 4. explain_vi 3-5 Vietnamese sentences on real phenomenon/mechanism/what to try; explain_en 2-3 sentences. controls_vi every non-button control key; options_vi every select option; presets_vi every preset id. Valid ES module. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_sims_5",
    "file": "web/i18n_sims_5.js",
    "role": "i18n sims 5: fourier_optics..bloch",
    "prompt": f"""Create ONLY `web/i18n_sims_5.js` covering EXACTLY these 12 sim ids: fourier_optics, molecular_dynamics, plasma_pic, quasicrystal, airfoil, shock_tube, heat_flow, stochastic_resonance, grav_wave, cahn_hilliard, sine_gordon, bloch.
Read each sim's Rust file in `crates/aether-core/src/sims/<id>.rs` (META, CONTROLS, PRESETS, key mechanism) so translations and explanations are ACCURATE.
{I18N_SPEC.replace('SIM_TRANSLATIONS_N', 'SIM_TRANSLATIONS_5')}
Replace N in export name with 5. explain_vi 3-5 Vietnamese sentences on real phenomenon/mechanism/what to try; explain_en 2-3 sentences. controls_vi every non-button control key; options_vi every select option; presets_vi every preset id. Valid ES module. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_sims_6",
    "file": "web/i18n_sims_6.js",
    "role": "i18n sims 6: ocean_wave..precession",
    "prompt": f"""Create ONLY `web/i18n_sims_6.js` covering EXACTLY these 8 sim ids: ocean_wave, porous_flow, heat_engine, relativity, spiral_galaxy, phyllotaxis, phonon_lattice, precession. (Do NOT include slime_mold; main agent handles it.)
Read each sim's Rust file in `crates/aether-core/src/sims/<id>.rs` (META, CONTROLS, PRESETS, key mechanism) so translations and explanations are ACCURATE.
{I18N_SPEC.replace('SIM_TRANSLATIONS_N', 'SIM_TRANSLATIONS_6')}
Replace N in export name with 6. explain_vi 3-5 Vietnamese sentences on real phenomenon/mechanism/what to try; explain_en 2-3 sentences. controls_vi every non-button control key; options_vi every select option; presets_vi every preset id. Valid ES module. Write ONE write_file then finish."""
  },
  {
    "id": "validation_wave18",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests for Wave 18 sims",
    "prompt": """Append 4 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep all existing tests intact). Read existing file (helpers metric_f64, metric_str etc.) and `crates/aether-core/src/sims/{spiral_galaxy,phyllotaxis,phonon_lattice,precession}.rs` first. Use exact public APIs/metrics:
- spiral_galaxy: flat rotation curve (circular speed ~1.0 from Phi=ln r) and spiral arm contrast/density finite, presets finite.
- phyllotaxis: golden-angle divergence yields low radial/angular discrepancy or packing quality better than a bad angle, and render/presets work.
- phonon_lattice: a normal mode oscillates at dispersion frequency 2*sqrt(k/m)*|sin(k*a/2)| (check via metric or state oscillation) and energy finite/conserved without damping.
- precession: gr_strength=0 gives closed orbit (no advance), gr_strength>0 gives positive perihelion advance.
Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "docs_update_wave19",
    "file": "README.md + CHANGELOG.md + docs/simulations.md + docs/simulations-extended.md + docs/experiments.md",
    "role": "Document slime_mold + VI i18n + explanations",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`. Read them and `crates/aether-core/src/sims/slime_mold.rs` first.
1) Registry now has 69 registered simulations (68 + slime_mold); update counts to 69.
2) Add slime_mold section/row (category Biology, 4 behavior modes foraging/maze/streaming/memory, controls, presets foraging_network/chemotaxis/maze/shuttle/habituation, metrics, equations).
3) Add 5 guided experiments for slime_mold in docs/experiments.md (network formation, chemotaxis vs salt aversion, maze shortest path, shuttle streaming reversal & sync, habituation & anticipation).
4) CHANGELOG Wave 19 entry: slime_mold simulation (Physarum polycephalum), Vietnamese localization (web/i18n*.js), phenomenon explanations panel (Hiện tượng & Giải thích), docs/slime-mold.md + docs/slime-mold-vi.md.
Keep existing content intact. Do NOT run cargo; call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 19 tasks.")
