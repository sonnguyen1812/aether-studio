phase("Wave 20 — Slime mold behavior tests/validation/bench/render polish + i18n test & polish + E2E + VI/EN guides & docs")

TASKS = [
  {
    "id": "slime_mold_behavior",
    "file": "crates/aether-core/tests/slime_mold_behavior.rs",
    "role": "Behavior tests: Physarum slime mold",
    "prompt": """Create ONLY `crates/aether-core/tests/slime_mold_behavior.rs` (integration test crate) testing `aether_core::sims::slime_mold::SlimeMoldSim` via the `Simulation` trait. Read `crates/aether-core/src/sims/slime_mold.rs` first.
Write 5 fast (<3s total in debug) tests using public API (new/set_param/param/apply_preset/step/metrics):
1. maze_shortest_path_emerges: apply_preset("maze"), set flow_gamma=2.0, mortality=0.35, step 250 times; assert metric "Path Length" finite >0 and active veins connect (use public metrics only; parse numeric metric helper).
2. foraging_builds_network: apply_preset("foraging_network"), 80 steps; assert "Trail Mass" > 0.02, "Food Reached" > 0.15, "Active Veins" > 100.
3. chemotaxis_avoids_salt_strip: preset "chemotaxis", 60 steps, assert Trail Mass > 0 and metrics finite; then compare with pointer? keep simple: assert "Food Reached" finite in [0,1].
4. streaming_synchronizes_and_flows: preset "shuttle", 90 steps; assert "Sync Order" in [0.5,1.0], "Mean Flow" > 0, "Mode"=="streaming".
5. habituation_grows_then_recovers: preset "habituation", set stimulus_period=10; step 70 -> habituation H1 > 0.05; step until strip-off phase (step/period % 8 in 6..7, i.e., up to ~160 steps) -> habituation H2 < H1. Assert finite, monotonic behavior as described.
Do NOT run cargo. Write ONE write_file then finish."""
  },
  {
    "id": "slime_mold_validation",
    "file": "crates/aether-core/tests/physics_validation.rs",
    "role": "Validation tests: slime_mold",
    "prompt": """Append 2 tests to `crates/aether-core/tests/physics_validation.rs` ONLY (keep all existing tests intact). Read existing helpers (metric_f64 etc.) and `crates/aether-core/src/sims/slime_mold.rs`.
- slime_mold_conductance_prunes_to_shortest_path: preset "maze", set flow_gamma=2.0, mortality=0.35; record metric "Active Veins" after 10 steps vs after 260 steps; assert active veins decrease or stabilize, Path Length finite >= 1 and Mean Flow finite > 0.
- slime_mold_streaming_phase_sync: preset "shuttle", 80 steps; Sync Order finite in [0.5,1.0], Mean Flow > 0, Trail Mass (mean radius) finite > 0.15.
Do NOT run cargo; call finish immediately after edits."""
  },
  {
    "id": "slime_mold_bench",
    "file": "crates/aether-cli/src/bench.rs",
    "role": "Bench: add slime_mold convergence entries",
    "prompt": """Edit ONLY `crates/aether-cli/src/bench.rs` (read it first). Add convergence/conservation entries for `slime_mold` in `run_convergence()` matching existing JSON style (e.g., maze active veins / path length convergence with steps, and streaming sync/mean flow finite) without touching existing entries. Keep JSON valid. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "slime_mold_render_polish",
    "file": "crates/aether-core/src/sims/slime_mold.rs",
    "role": "Polish slime_mold rendering + flow reversal metric",
    "prompt": """Edit ONLY `crates/aether-core/src/sims/slime_mold.rs` (read it first). Improvements (keep all existing tests passing, <=520 lines):
1) Streaming mode: track a `flow_reversal: f64` (normalized horizontal net flux: sum over horizontal edges of sign(Q_e)*|Q_e| / sum |Q_e|, 0 if none) and expose metric "Flow Reversal" formatted {:.3}. Ensure shuttle flow actually reverses: verify q_src = -V0*omega*cos(phi) with a phase gradient along x yields a net horizontal flow that oscillates and flips sign over a period; if not, adjust oscillator initialization (e.g., phi = 0.5*x + noise, V0=0.6) so mean horizontal flow oscillates with cos(phi_mid) (shuttle streaming). Add unit test `streaming_flow_reverses` that records sign of horizontal flux over 120 steps and asserts both positive and negative occur (or flow_reversal changes sign).
2) Render: in streaming mode brighten active tubes and show flow direction via brightness modulation; in maze mode ensure source/sink nodes visible. Keep write_field bounds finite.
3) Foraging: slightly increase deposit inside food so veins to food thicken (already 1+0.5*food); keep.
Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "i18n_test",
    "file": "tests/i18n_check.mjs",
    "role": "Test: i18n coverage & explanations",
    "prompt": """Create ONLY `tests/i18n_check.mjs` (Node 22+ ESM, zero dependencies). Read `tests/wasm_abi.mjs` for wasm loading pattern, `web/i18n.js`, `web/i18n_ui.js`.
Test must:
1) Load `web/aether_core.wasm`, read meta JSON (call ptr/len BEFORE creating Uint8Array view), expect >= 69 sims including slime_mold.
2) Import `web/i18n.js`: for EVERY sim assert SIM_TRANSLATIONS[id] exists with name_vi, category_vi, desc_vi, explain_vi (length >= 100 chars), explain_en (length >= 50 chars), controls_vi covering all non-button control keys, presets_vi covering all preset ids, options_vi covering all select option values.
3) slime_mold: explain_vi includes "Physarum" and mentions at least 3 of ["Tero","Jones","shuttle","con ch","quen","dự đoán","mạch"].
4) UI_STRINGS en/vi: identical key sets, required keys present (brandSub, simulation, presets, parameters, telemetry, explanationTitle, helpTitle, langToggleLabel, searchPlaceholder, export, labNotebook, creditRemaining, shortcuts, metrics), shortcuts has 12 actions in both, t("creditRemaining",{usd:"1.00",hours:"2.0"}) interpolates without leftover braces.
5) getSimText(meta, "vi").explanation non-empty for all sims.
Print "PASS i18n check: N simulations" and exit 0 on success, exit 1 with clear message on failure. Do NOT run node. Write ONE write_file then finish."""
  },
  {
    "id": "e2e_i18n_update",
    "file": "tests/ui_e2e.mjs",
    "role": "E2E: language toggle + explanation checks",
    "prompt": """Edit ONLY `tests/ui_e2e.mjs` (read it first; preserve pause-before-loop fix and existing checks). Add checks (in the same browser evaluation style used there):
- `#lang-toggle-btn` exists; document.documentElement.lang is "vi" by default; `#sim-explanation` has non-empty text; selecting slime_mold via window.__aether.selectSim("slime_mold") gives explanation containing "Physarum" and sim-category Vietnamese "Sinh học"; calling window.__aether.setLang("en") changes explanation to English and button label to "VI"; calling setLang("vi") restores Vietnamese.
- Keep all existing checks (69 sims, export state etc.). Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "docs_localization",
    "file": "docs/localization.md",
    "role": "Docs: i18n architecture & explanations",
    "prompt": """Create ONLY `docs/localization.md` (~120-180 lines, bilingual English + Vietnamese sections). Read `web/i18n.js`, `web/i18n_ui.js`, `web/app.js`, `web/index.html` first. Document: default language vi, localStorage `aether-lang`, URL `?lang=en|vi`, toggle button `#lang-toggle-btn`, `t()`, `getSimText()`, `translateMetric()`, UI_STRINGS schema, SIM_TRANSLATIONS schema (name_vi/category_vi/desc_vi/explain_vi/explain_en/controls_vi/options_vi/presets_vi), how the "Hiện tượng & Giải thích" panel renders explanations, how to add a new sim translation or language, how to run tests/i18n_check.mjs, file list. Accurate to code, no fabrication. Write ONE write_file then finish."""
  },
  {
    "id": "docs_slime_en_expand",
    "file": "docs/slime-mold.md",
    "role": "Expand docs/slime-mold.md",
    "prompt": """Append to ONLY `docs/slime-mold.md` (read it and `crates/aether-core/src/sims/slime_mold.rs` first; keep existing content). Add sections (~100-140 lines):
- Parameter reference table (all 12 controls: key, range, default, physical meaning).
- Numerical implementation notes matching the code exactly: 160x120 grid, Jones 3-sensor steering, 48x32 braided DFS maze with 35% braid, 30 SOR iterations omega=1.5, dD update with q_ref normalization and clamp [1e-4,200], 16x12 streaming graph, Kirchhoff source q_i=-V0*omega*cos(phi), 20 SOR iterations omega=1.4, Kuramoto coupling 0.25, radius adaptation, memory strip/period logic, metric definitions.
- Validation experiments using the actual metrics (Active Veins, Path Length, Mean Flow, Sync Order, Habituation, Anticipation) and expected qualitative trends.
- Limitations & model simplifications (phenomenological PTS vs continuous plasmodium, no 3D geometry, no nutrient depletion, time scaling).
Accurate to code only. Write ONE edit then finish."""
  },
  {
    "id": "docs_slime_vi_expand",
    "file": "docs/slime-mold-vi.md",
    "role": "Mở rộng docs/slime-mold-vi.md",
    "prompt": """Append to ONLY `docs/slime-mold-vi.md` (read it and `crates/aether-core/src/sims/slime_mold.rs` first; giữ nguyên nội dung cũ). Viết thêm (~100-150 dòng, tiếng Việt có dấu):
- Bảng tham chiếu 12 tham số (khóa, miền giá trị, mặc định, ý nghĩa vật lý/sinh học).
- Chi tiết cài đặt số đúng với code: lưới 160x120, Jones 3 cảm biến, mê cung 48x32 DFS braid 35%, 30 vòng SOR omega=1.5, cập nhật D chuẩn hóa theo q_ref, kẹp [1e-4,200], mạng streaming 16x12, nguồn Kirchhoff q_i=-V0*omega*cos(phi), 20 vòng SOR omega=1.4, liên kết Kuramoto 0.25, thích nghi bán kính, logic dải đắng/chu kỳ khô hạn, định nghĩa các chỉ số.
- Thí nghiệm kiểm chứng với các chỉ số thực tế (Active Veins, Path Length, Mean Flow, Sync Order, Habituation, Anticipation) và xu hướng kỳ vọng.
- Hạn chế & đơn giản hóa mô hình.
Chính xác theo code, không bịa. Write ONE edit then finish."""
  },
  {
    "id": "docs_guide_vi",
    "file": "docs/huong-dan-vi.md",
    "role": "Hướng dẫn sử dụng tiếng Việt",
    "prompt": """Create ONLY `docs/huong-dan-vi.md` (~120-170 dòng, tiếng Việt có dấu). Read `web/index.html`, `web/app.js`, `README.md` and `docs/slime-mold-vi.md` briefly. Write a friendly accurate user guide: giới thiệu Aether, bố cục giao diện (thanh trên, cột trái lĩnh vực/tìm kiếm/yêu thích, khung mô phỏng, cột phải cấu hình mẫu/tham số/bảng màu/đo lường/mô tả/Hiện tượng & Giải thích), nút đổi ngôn ngữ VI/EN (mặc định tiếng Việt, lưu localStorage, ?lang=en), phím tắt đầy đủ, xuất PNG/CSV/JSON, sổ thí nghiệm, nút tương tác chuột, hướng dẫn chơi mô phỏng nấm nhầy Physarum polycephalum (4 chế độ, 5 cấu hình mẫu, cách kéo chuột thả thức ăn/muối, quan sát gì ở từng chế độ, 5 thí nghiệm gợi ý). Accurate, no fabrication. Write ONE write_file then finish."""
  },
  {
    "id": "docs_guide_en",
    "file": "docs/user-guide.md",
    "role": "User guide (EN)",
    "prompt": """Create ONLY `docs/user-guide.md` (~100-140 lines English). Read `web/index.html`, `web/app.js`, `README.md` briefly. Cover: interface layout (topbar, left rail disciplines/search/favorites, stage, right rail presets/parameters/palette/telemetry/description/phenomenon explanation), language toggle VI/EN (default Vietnamese, localStorage, ?lang=en), full keyboard shortcuts, export PNG/CSV/state JSON, lab notebook, canvas interaction, and a guide to the Physarum polycephalum slime mold sim (4 behavior modes, 5 presets, pointer food/repellent, what to observe, 5 guided experiments). Accurate to code. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_polish_1",
    "file": "web/i18n_sims_1.js + web/i18n_sims_2.js + web/i18n_sims_3.js",
    "role": "Polish Vietnamese translations 1-36",
    "prompt": """Edit ONLY `web/i18n_sims_1.js`, `web/i18n_sims_2.js`, `web/i18n_sims_3.js`. Read them (and optionally the Rust sim files) first. Improve quality WITHOUT changing export names or object keys: ensure every `explain_vi` is 3-5 natural Vietnamese sentences (>=150 chars) explaining what phenomenon is visible on screen, why it happens (mechanism matching code), and what to try (drag/params/presets); fix awkward machine-like phrasing, mixed English sentences, or missing diacritics; ensure `controls_vi` and `presets_vi` are idiomatic Vietnamese. Keep valid ES modules, same keys, same ids. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "i18n_polish_2",
    "file": "web/i18n_sims_4.js + web/i18n_sims_5.js + web/i18n_sims_6.js",
    "role": "Polish Vietnamese translations 37-68",
    "prompt": """Edit ONLY `web/i18n_sims_4.js`, `web/i18n_sims_5.js`, `web/i18n_sims_6.js`. Read them (and optionally the Rust sim files) first. Improve quality WITHOUT changing export names or object keys: ensure every `explain_vi` is 3-5 natural Vietnamese sentences (>=150 chars) explaining what phenomenon is visible on screen, why it happens (mechanism matching code), and what to try; fix awkward phrasing or mixed English sentences; ensure `controls_vi`/`presets_vi` idiomatic. Keep valid ES modules, same keys and ids. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "ui_i18n_review",
    "file": "web/app.js",
    "role": "Audit & fix app.js i18n gaps",
    "prompt": """Edit ONLY `web/app.js` (read it first). Audit every remaining hardcoded English user-visible string in app.js (toasts, labels, error messages, buttons, plot header, aria/title) and route it through `t()` / `simText()` / `metricLabel()` / `tShortcut()` with keys that exist in `web/i18n_ui.js` (read it). Check that `applyLanguage()` updates: selectors, sim list, presets, controls, explanation, metrics, plot header, export/notebook buttons, search placeholder, language button text/aria. Ensure no syntax errors, keep window.__aether API + new lang/setLang/toggleLang/getExplanation, keep all existing behavior. Do NOT edit other files, do NOT run node/cargo. Call finish immediately after edit."""
  },
  {
    "id": "styles_i18n_polish",
    "file": "web/styles.css",
    "role": "Polish CSS for VI text & explanation panel",
    "prompt": """Edit ONLY `web/styles.css` (read end of file + `.sim-description` rules first). Polish styles for `.lang-toggle-btn`, `.explanation-block`, `.sim-explanation`: long Vietnamese wrapping (overflow-wrap:anywhere where needed, line-height 1.6), dark + paper theme contrast, focus-visible, mobile <=720px and <=420px (button touch target >= 36px), `.sim-explanation p:first-child` readable. STRICT: all font-size >= 11px, no side-tab accent borders, no accent border on rounded cards, padding >= 8px, no violet/lavender, no gradient text, no glass blur, no nested cards, no emoji. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "docs_bench_wave20",
    "file": "docs/benchmarks.md + docs/performance.md",
    "role": "Refresh benchmark docs for slime_mold",
    "prompt": """Update ONLY `docs/benchmarks.md` and `docs/performance.md` (read them + `crates/aether-core/src/sims/slime_mold.rs` first). Add slime_mold (69 sims total) performance notes: 160x120 field, 3500 agents foraging, 48x32 maze 30 SOR iterations, 16x12 streaming 20 SOR iterations; expected bottlenecks and CLI bench commands; keep existing content intact, do not fabricate measured timings (label estimates). Call finish immediately after edits."""
  },
  {
    "id": "docs_slime_lab_en",
    "file": "docs/slime-mold-lab.md",
    "role": "Lab worksheet: slime mold (EN)",
    "prompt": """Create ONLY `docs/slime-mold-lab.md` (~100-140 lines, English lab worksheet). Read `crates/aether-core/src/sims/slime_mold.rs` and `docs/slime-mold.md` first. Provide 5 structured student experiments with: objective, hypothesis (real Physarum biology / Jones 2010 / Tero 2010), exact UI steps (preset, parameter values, number of steps), which metrics to record (Mode, Trail Mass, Food Reached, Active Veins, Path Length, Mean Flow, Sync Order, Habituation, Anticipation, Steps), expected qualitative outcome, discussion questions, and a data table template. Accurate to actual controls/presets. Write ONE write_file then finish."""
  },
  {
    "id": "docs_slime_lab_vi",
    "file": "docs/slime-mold-lab-vi.md",
    "role": "Phiếu thực hành nấm nhầy (VI)",
    "prompt": """Create ONLY `docs/slime-mold-lab-vi.md` (~100-150 dòng, tiếng Việt có dấu). Đọc `crates/aether-core/src/sims/slime_mold.rs` và `docs/slime-mold-vi.md` trước. Soạn 5 bài thực hành có cấu trúc: mục tiêu, giả thuyết (sinh học Physarum / Jones 2010 / Tero 2010), các bước thao tác trên giao diện (cấu hình mẫu, giá trị tham số, số bước), chỉ số cần ghi (Mode, Trail Mass, Food Reached, Active Veins, Path Length, Mean Flow, Sync Order, Habituation, Anticipation, Steps), kết quả kỳ vọng, câu hỏi thảo luận và mẫu bảng dữ liệu. Chính xác với điều khiển/preset thực tế. Write ONE write_file then finish."""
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
print(f"Completed {len(results)} Wave 20 tasks.")
