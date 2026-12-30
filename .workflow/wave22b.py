phase("Wave 22b — Quality: server feature, CLI feature, UI language shortcut, fuzz determinism, architecture/math notes, Vietnamese experiments & guide sync")

TASKS = [
  {
    "id": "ui_lang_shortcut",
    "file": "web/app.js",
    "role": "UI: L shortcut + i18n polish",
    "prompt": """Edit ONLY `web/app.js` (read it first). Add keyboard shortcut "l"/"L" that toggles language via toggleLang()+applyLanguage() (not when typing in input/select/textarea, keep ctrl/meta/alt guard); add "L" entry to HELP_SHORTCUTS and ensure tShortcut key exists in i18n_ui.js (if missing, use literal fallback translation via getLang check, do NOT edit i18n_ui.js? you MAY also edit web/i18n_ui.js ONLY to add shortcuts["Toggle language"] in en/vi and any required key). Also ensure `window.__aether` exposes lang/setLang/toggleLang/getExplanation (already added; verify). Keep syntax valid and existing features. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "server_feature",
    "file": "crates/aether-server/src/main.rs",
    "role": "Server: /api/sims + cache headers",
    "prompt": """Edit ONLY `crates/aether-server/src/main.rs` (read it first). Add (zero external deps): (1) GET /api/sims returns application/json listing all registered simulation metadata via aether_core::sims::all_meta() serialized with engine::json helpers (id, name, category, presets, controls keys) — read how server currently serializes /credit.json or static files; (2) proper Content-Type for .js (text/javascript), .mjs, .wasm (application/wasm), .json, .svg, .woff2, .webmanifest; (3) Cache-Control: no-cache for html/js/css/wasm; (4) optional /health -> {"status":"ok","sims":N}. Keep existing routes and behavior. Write ONE edit then finish. Do NOT run cargo."""
  },
  {
    "id": "cli_feature",
    "file": "crates/aether-cli/src/main.rs",
    "role": "CLI: list --json + info command",
    "prompt": """Edit ONLY `crates/aether-cli/src/main.rs` (read it first). Add `info <sim_id>` subcommand printing detailed metadata (id, name, category, description, equation, controls with key/type/default/min/max, presets, metrics) and support `list --category <cat>` filter; keep all existing commands working. No external deps. Write ONE edit then finish. Do NOT run cargo."""
  },
  {
    "id": "fuzz_determinism",
    "file": "crates/aether-core/tests/property_fuzz.rs",
    "role": "Fuzz: determinism across all sims",
    "prompt": """Edit ONLY `crates/aether-core/tests/property_fuzz.rs` (read it first; keep existing tests intact). Append test `same_seed_deterministic_across_sims`: for every meta in all_meta() (76 sims), create two engines with same id/size/seed, apply first preset (if any), step 10 frames each, compare metrics JSON strings equal; and create a third engine with seed+1 and assert it does not panic and renders. Keep total extra runtime < 5s in debug. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "docs_architecture",
    "file": "docs/architecture.md",
    "role": "Docs: architecture overview",
    "prompt": """Create ONLY `docs/architecture.md` (~140-200 lines English). Read `Cargo.toml`, `crates/aether-core/src/{lib.rs,engine/mod.rs,sims/mod.rs}`, `crates/aether-wasm/src/lib.rs` (or similar), `crates/aether-server/src/main.rs`, `crates/aether-cli/src/main.rs`, `web/app.js`, `tools/build-wasm.ps1`, `tools/credit_watch.ps1`. Document: crate graph (aether-core, aether-wasm, aether-server, aether-cli), Simulation trait contract, render paths (field RGBA vs DrawList), WASM ABI exports, HTTP server + service worker, i18n subsystem, build & test pipeline, adding a new simulation checklist. Accurate to code. Write ONE write_file then finish."""
  },
  {
    "id": "docs_slime_math",
    "file": "docs/slime-mold-math-notes.md",
    "role": "Docs: slime mold math & critique",
    "prompt": """Create ONLY `docs/slime-mold-math-notes.md` (~120-180 lines English). Read `crates/aether-core/src/sims/slime_mold.rs` fully, plus `docs/slime-mold.md`. Write a rigorous technical note: (1) derivation of the Tero–Nakagaki network equations (Poiseuille, Kirchhoff Laplacian, SOR iteration), stability of dD/dt = |Q|^γ − μD with flux normalization q_ref, why γ>1 gives symmetry breaking; (2) Jones PTS sensory update rules and how chemotaxis bias enters the sense function; (3) streaming model equations: peristaltic source q_i = −V0 ω_i cos(φ_i)(0.4+0.6x), Kirchhoff solve via SOR gauge, Kuramoto-Sakaguchi? (here plain Kuramoto K=0.8), shear-stress radius adaptation; (4) memory mode: habituation variable h, strip schedule, dry shock window; (5) honest critique & limitations (phase coherence vs flow trade-off, equal-length path symmetry breaking via randomized edge lengths, phenomenological PTS, no adaptive time step, no nutrient depletion), with suggested future improvements. Accurate to the code as written; do NOT edit Rust. Write ONE write_file then finish."""
  },
  {
    "id": "docs_vi_experiments",
    "file": "docs/experiments-vi.md",
    "role": "Tài liệu thí nghiệm tiếng Việt",
    "prompt": """Create ONLY `docs/experiments-vi.md` (tiếng Việt có dấu, ~180-250 dòng). Read `docs/experiments.md` and `docs/slime-mold-lab-vi.md` briefly. Write a Vietnamese guide of guided experiments: Part A 5 thí nghiệm nấm nhầy Physarum polycephalum (liên kết chi tiết tới docs/slime-mold-lab-vi.md, tóm tắt mục tiêu/thao tác/chỉ số), Part B ~20 thí nghiệm tiêu biểu cho các mô phỏng khác theo nhóm (cơ học/chaos: nbody, lorenz, double_pendulum; sóng/vật lý: wave, soliton, em_wave, hydrogen, bloch; chất lỏng: fluid, sph, rayleigh_benard, kelvin_helmholtz, airfoil; mẫu hình/sinh học: reaction, bz_reaction, turing, boids, physarum; vật liệu/thống kê: ising, ising_3d, percolation, hopfield; thiên văn/tương đối: blackhole, precession, spiral_galaxy, grav_wave). Each experiment: mục tiêu, preset/tham số cần thử, quan sát kỳ vọng, câu hỏi. Accurate to real presets/controls; no fabrication. Write ONE write_file then finish."""
  },
  {
    "id": "docs_guide_vi_sync",
    "file": "docs/huong-dan-vi.md",
    "role": "Đồng bộ hướng dẫn tiếng Việt (76 sims)",
    "prompt": """Edit ONLY `docs/huong-dan-vi.md` (read it and `README.md`/`web/app.js` briefly). Update for the current app: 76 mô phỏng (bổ sung double_pendulum, bz_reaction, kelvin_helmholtz, turing, hopfield, rayleigh_benard, ising_3d), phím tắt L đổi ngôn ngữ nếu có trong app.js, panel Hiện tượng & Giải thích, nút xuất/nhập trạng thái JSON, sổ thí nghiệm; giữ cấu trúc và giọng văn cũ; sửa mọi số liệu cũ nếu sai. Không sửa file khác. Call finish immediately after edit."""
  },
  {
    "id": "readme_vi_sync",
    "file": "README.vi.md",
    "role": "Đồng bộ README tiếng Việt (76 sims)",
    "prompt": """Edit ONLY `README.vi.md` (read it first, plus `crates/aether-core/src/sims/mod.rs` or README.md for the current 76 sim ids). Update counts 72 -> 76 and add the 4 new sims (turing, hopfield, rayleigh_benard, ising_3d) to the catalog list, plus mention Wave 21/22 docs (docs/architecture.md, docs/slime-mold-math-notes.md, docs/experiments-vi.md). Keep Vietnamese style; no fabrication. Call finish immediately after edit."""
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
print(f"Completed {len(results)} Wave 22b tasks.")
