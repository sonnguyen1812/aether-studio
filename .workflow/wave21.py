phase("Wave 21 — Double Pendulum, BZ Reaction, Kelvin–Helmholtz + validation, i18n, docs (72 sims), README VI, slime-mold doc sync")

TASKS = [
  {
    "id": "double_pendulum",
    "file": "crates/aether-core/src/sims/double_pendulum.rs",
    "role": "Rust sim: Double Pendulum Chaos",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/double_pendulum.rs` (stub exists) with a full accurate `DoublePendulumSim`. Read the stub for exact META/CONTROLS/PRESETS (keep identical!) and `crates/aether-core/src/engine/drawlist.rs`.
Spec (<=280 lines incl tests): exact Lagrangian double pendulum (standard equations in stub), RK4 (substeps 8, h<=0.005), energy conservation without damping, damping option; drawlist: pivot, two rods, bobs sized by mass, fading trail of second bob colored by age/speed (segments), optional phase-space inset (theta1 vs theta1' small axes + point), optional second ghost trajectory? keep <=2 extras. Pointer: click applies angular velocity kick; drag sets angles. Presets: chaotic, periodic_small, flip, high_energy, near_separatrix (set angles/velocities properly). Controls identical to stub (m1,m2,l1,l2,gravity,damping,theta1,theta2,trail_length,time_scale,seed). Metrics: "Energy" (E/E0), "Max Angle", "Tip Speed", "Lyapunov Estimate" (finite-difference sensitivity or 0), "Steps". primary: Energy.
Tests (3): small-angle periodic stays bounded & energy conserved (drift < 1e-3 over 100 steps without damping); chaotic preset sensitive to tiny theta1 perturbation (separation grows); render emits finite segments/circles & presets work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "bz_reaction",
    "file": "crates/aether-core/src/sims/bz_reaction.rs",
    "role": "Rust sim: Belousov–Zhabotinsky Oregonator",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/bz_reaction.rs` (stub exists) with a full accurate `BzReactionSim`. Read the stub for exact META/CONTROLS/PRESETS (keep identical!) and `crates/aether-core/src/sims/porous_flow.rs` for render_field style.
Spec (<=300 lines incl tests): 128x128 Oregonator excitable medium (two-field Euler with 5-point Laplacian, toroidal or no-flux boundaries, dt scaled so waves propagate visibly; verify spiral_wave preset generates a rotating spiral wave: broken wavefront tip; target_waves periodic pacemaker rings; turbulence random initial noise; pacemaker point source; broken_wave gradient). Stable clamps u,v in [0,4], no NaN for any random param combo (property_fuzz runs 15 steps with random params; keep fast: 128x128*4 substeps ≈ 65k ops/step). Pointer left sets u=1 (excites), right sets v=0.8 (refractory). view_mode select both/u/v. Render: field view to RGBA via write_field (colormap "fire", max ~1.6). Metrics: "Excited Fraction" (fraction u>0.5), "Mean Inhibitor", "Wave Speed" (optional finite), "Steps". primary Excited Fraction.
Tests (3): excitation propagates (excited fraction grows from local seed over 20 steps); spiral_wave stays finite/bounded (u,v in [0,4]) and non-uniform after 60 steps; render finite RGBA & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "kelvin_helmholtz",
    "file": "crates/aether-core/src/sims/kelvin_helmholtz.rs",
    "role": "Rust sim: Kelvin–Helmholtz Instability",
    "prompt": """Replace ONLY `crates/aether-core/src/sims/kelvin_helmholtz.rs` (stub exists) with a full accurate `KelvinHelmholtzSim`. Read the stub for exact META/CONTROLS/PRESETS (keep identical!).
Spec (<=290 lines incl tests): 2D vortex sheet / shear layer modeled with N point vortices (N up to 600, O(N^2) per step with symmetric pair loop; at N=600 ~180k pairs fine in debug for 15 steps) OR vortex-in-cell; Biot–Savart velocity with core smoothing eps, RK2 advection, optional vortex merging/passive dye particles for "particles" view. Roll-up: sinusoidal perturbation y = A sin(kx) on alternating-sign sheet vortices (classic preset), double_shear two layers, strong_shear, low_noise, turbulent. DrawList render: "vorticity" view shows each vortex as circle colored red/blue by sign with radius ~ |Gamma|^0.5 and alpha, plus optional dye segments; "particles" view shows advected tracer particles colored by local vorticity. Pointer injects a vortex pair. Metrics: "Enstrophy", "Circulation" (total |Gamma|), "Max Vorticity", "Vortex Count", "Steps". primary Enstrophy.
Tests (3): two counter-rotating vortices translate with expected Biot–Savart speed ~ Gamma/(2*pi*d) within 15%; roll-up produces finite bounded positions & enstrophy finite; render emits finite segments/circles & presets/pointer work.
Do NOT run cargo. Write ONE write_file then IMMEDIATELY finish."""
  },
  {
    "id": "validation_wave21",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: Wave 21 sims",
    "prompt": """Append 3 validation tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep existing tests intact). Read the new sim files `crates/aether-core/src/sims/{double_pendulum,bz_reaction,kelvin_helmholtz}.rs` first (they are being replaced concurrently; base tests on the public META/CONTROLS/PRESETS in the current files + standard APIs: new, apply_preset, set_param, step, metrics, render).
- double_pendulum: energy conserved without damping (drift < 1e-2 over 200 steps), chaotic sensitivity (two runs differing by 1e-6 rad diverge in tip position).
- bz_reaction: local excitation spreads (excited fraction rises after 25 steps), fields bounded [0,4].
- kelvin_helmholtz: enstrophy finite >0, circulation conserved (total |Gamma| finite), presets finite.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "i18n_new_sims",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: add translations for 3 new sims",
    "prompt": """Edit ONLY `web/i18n_sims_6.js` (read it and the stubs `crates/aether-core/src/sims/{double_pendulum,bz_reaction,kelvin_helmholtz}.rs` first). Append 3 entries to SIM_TRANSLATIONS_6 object (keep all 8 existing entries and export name):
- double_pendulum, bz_reaction, kelvin_helmholtz: exact same schema as existing entries (name_vi, category_vi, desc_vi, explain_vi 3-5 Vietnamese sentences on visible phenomenon + mechanism + what to try, explain_en 2-3 sentences, controls_vi covering EVERY non-button control key, options_vi for select controls (kelvin_helmholtz view_mode; bz_reaction view_mode), presets_vi covering every preset id). Read the exact control keys/options/preset ids from the stub files. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "docs_wave21",
    "file": "README.md + CHANGELOG.md + docs/simulations.md + docs/simulations-extended.md + docs/experiments.md",
    "role": "Document Wave 21 sims (72 sims)",
    "prompt": """Update ONLY `README.md`, `CHANGELOG.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`. Read them and the new stubs `crates/aether-core/src/sims/{double_pendulum,bz_reaction,kelvin_helmholtz}.rs` first.
1) Update simulation counts 69 -> 72 everywhere.
2) Add rows/sections for double_pendulum (Mechanics), bz_reaction (Chemistry), kelvin_helmholtz (Fluid) with equations, controls, presets, metrics.
3) Add 3 guided experiments each for the 3 new sims in docs/experiments.md.
4) CHANGELOG Wave 21 entry (also mention README.vi.md Vietnamese README).
Keep existing content intact. Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "bench_wave21",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add Wave 21 sims",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read it first). Add convergence/conservation entries for double_pendulum, bz_reaction, kelvin_helmholtz in `run_convergence()` JSON matching existing style; keep JSON valid and existing entries intact. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "e2e_wave21",
    "file": "tests/wasm_abi.mjs + tests/i18n_check.mjs + tests/ui_e2e.mjs",
    "role": "Update tests for 72 sims",
    "prompt": """Edit ONLY `tests/wasm_abi.mjs`, `tests/i18n_check.mjs`, `tests/ui_e2e.mjs` (read them first). Update expected simulation counts from 69 to 72 (wasm_abi >= 72, i18n_check >= 72, ui_e2e any 69 references -> 72). Ensure i18n_check requires the 3 new ids in SIM_TRANSLATIONS (double_pendulum, bz_reaction, kelvin_helmholtz) with same checks. Keep existing checks. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "readme_vi",
    "file": "README.vi.md",
    "role": "README tiếng Việt",
    "prompt": """Create ONLY `README.vi.md` (~200-260 lines, tiếng Việt có dấu đầy đủ, chất lượng cao). Read `README.md`, `web/index.html`, `docs/huong-dan-vi.md`, `docs/slime-mold-vi.md` briefly. Write a complete Vietnamese README for Aether: giới thiệu studio vật lý tính toán viết bằng Rust + WebAssembly, 72 mô phỏng theo lĩnh vực (liệt kê đủ 72 id/tên nhóm), tính năng giao diện tiếng Việt mặc định + chuyển VI/EN + panel Hiện tượng & Giải thích, mô phỏng nấm nhầy Physarum polycephalum (4 chế độ), cài đặt & build (cargo build --release, build-wasm.ps1, aether-server, aether-cli), CLI commands (list, run, bench, validate, metrics...), kiểm thử (cargo test --workspace, node tests/wasm_abi.mjs, node tests/i18n_check.mjs), cấu trúc thư mục, tài liệu (docs/slime-mold-vi.md, docs/huong-dan-vi.md, docs/slime-mold-lab-vi.md), phím tắt. Accurate to repo, no fabrication. Write ONE write_file then finish."""
  },
  {
    "id": "docs_slime_en_sync",
    "file": "docs/slime-mold.md",
    "role": "Sync docs/slime-mold.md with final code",
    "prompt": """Edit ONLY `docs/slime-mold.md` (read it and `crates/aether-core/src/sims/slime_mold.rs` first). Audit every numeric claim (grid sizes, maze 48x32 braid 35%, edge lengths 1.0–1.15 randomized, SOR iterations/omega, clamps, streaming 16x12, phase gradient 0.12*x, amplitude ramp 0.4+0.6*x, Kuramoto coupling 0.8, radius adaptation, memory spawn at 0.34W, strip |x-W/2|<=14 exposure, strip schedule (steps/period)%8<6, period 3-cycle dry shock, withheld window cycle==3 last 4 steps, metrics list including Flow Reversal) against the actual code and correct any mismatch. Add a short "Final implementation notes" subsection with exact parameter/state values. Keep style. Do NOT edit Rust. Call finish immediately after edits."""
  },
  {
    "id": "docs_slime_vi_sync",
    "file": "docs/slime-mold-vi.md",
    "role": "Đồng bộ docs/slime-mold-vi.md với code",
    "prompt": """Edit ONLY `docs/slime-mold-vi.md` (read it and `crates/aether-core/src/sims/slime_mold.rs` first). Rà soát mọi con số/mô tả (lưới 160x120, mê cung 48x32 braid 35%, độ dài cạnh 1.0–1.15, 30 vòng SOR omega 1.5, kẹp [1e-4,200], streaming 16x12, gradient pha 0.12*x, biên độ 0.4+0.6*x, liên kết Kuramoto 0.8, thích nghi bán kính, colony 0.34W, vùng tiếp xúc |x-W/2|<=14, lịch dải đắng (steps/period)%8<6, chu kỳ 3 lần khô hạn, cửa sổ withheld cycle==3 4 bước cuối, chỉ số Flow Reversal) đối chiếu code thực tế và sửa mọi sai lệch. Thêm mục ngắn "Ghi chú cài đặt cuối" với giá trị chính xác. Không sửa Rust. Call finish immediately after edits."""
  },
  {
    "id": "slime_extra_tests",
    "file": "crates/aether-core/tests/slime_mold_behavior.rs",
    "role": "More slime mold tests: pointer/params/determinism",
    "prompt": """Edit ONLY `crates/aether-core/tests/slime_mold_behavior.rs` (read it and `crates/aether-core/src/sims/slime_mold.rs` first; keep existing 5 tests intact). Append 3 tests:
1) pointer_adds_food_and_repellent: preset foraging_network, pointer Down with buttons=1 at center then step -> food blob raises trail deposition near point (or Food Reached/Trail Mass increases vs control without pointer); pointer Down buttons=2 paints repellent (repel cells >0) and agents steer away (assert finite metrics; compare trail density near point with/without? keep robust: assert trail mass with food pointer >= control).
2) params_roundtrip_all_controls: for every control key in META.controls (non-button), set_param then param returns equal within tolerance; setting behavior_mode to each of 4 values resets cleanly and metrics finite.
3) same_seed_same_metrics: two instances with same seed & preset produce identical metrics after 30 steps; different seed differs.
Do NOT run cargo. Call finish immediately after edits."""
  },
  {
    "id": "i18n_metrics",
    "file": "web/i18n_ui.js",
    "role": "Add VI metric translations for new/slime metrics",
    "prompt": """Edit ONLY `web/i18n_ui.js` (read it first; keep all existing keys intact). Add to `en.metrics` and `vi.metrics` accurate translations for: "Flow Reversal" (Đảo chiều dòng chảy), "Excited Fraction" (Tỉ lệ kích thích), "Mean Inhibitor" (Chất ức chế trung bình), "Enstrophy" (Enstrophy), "Circulation" (Hoàn lưu), "Max Vorticity" (Xoáy cực đại), "Vortex Count" (Số xoáy), "Vortices" (Số xoáy), "Tip Speed" (Tốc độ đầu con lắc), "Max Angle" (Góc cực đại), "Lyapunov Estimate" (Ước lượng Lyapunov), "Mean Radius" (Bán kính trung bình), "Active Veins" already exists, "Mean Flow" already exists. Also add vi translation for any metric labels used by the 3 new sims if they differ (read stubs `crates/aether-core/src/sims/{double_pendulum,bz_reaction,kelvin_helmholtz}.rs` metrics names). Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "docs_bench_wave21",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for 72 sims",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read them first). Update counts 69 -> 72 and add performance notes for double_pendulum (RK4 8 substeps), bz_reaction (128x128 Oregonator, 4 substeps), kelvin_helmholtz (O(N^2) point vortices up to 600). Keep existing content, label estimates, no fabricated timings. Call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 21 tasks.")
