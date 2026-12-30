phase("Wave 24b — Quality: physics catalog EN/VI, FAQ EN/VI, changelog VI, roadmap EN/VI, data formats, legacy validation tests, slime mold extra tests, tools/check-all.ps1, i18n polish 4-5")

TASKS = [
  {
    "id": "docs_physics_catalog",
    "file": "docs/physics-catalog.md",
    "role": "Docs: physics catalog (EN)",
    "prompt": """Create ONLY `docs/physics-catalog.md` (~220-300 lines English). Read `crates/aether-core/src/sims/mod.rs` and the META blocks of sims (grep `pub const META` across `crates/aether-core/src/sims/*.rs` for id/name/category/equation). Produce a structured catalog table grouped by category listing EVERY registered simulation id, name, category, governing equation (from META), and one-line phenomenon summary. Accurate; do not invent equations — use META.equation. Write ONE write_file then finish."""
  },
  {
    "id": "docs_physics_catalog_vi",
    "file": "docs/danh-muc-vat-ly-vi.md",
    "role": "Danh mục vật lý tiếng Việt",
    "prompt": """Create ONLY `docs/danh-muc-vat-ly-vi.md` (~220-300 dòng, tiếng Việt có dấu). Đọc `crates/aether-core/src/sims/mod.rs` và grep `pub const META` trong `crates/aether-core/src/sims/*.rs`. Tạo danh mục theo nhóm lĩnh vực: mỗi mô phỏng gồm id, tên tiếng Việt (dùng tên tự nhiên, nhất quán với web/i18n_sims_*.js nếu tiện — có thể đọc nhanh vài file i18n), phương trình chi phối từ META.equation, và một câu mô tả hiện tượng. Chính xác, không bịa. Write ONE write_file then finish."""
  },
  {
    "id": "docs_app_faq",
    "file": "docs/faq.md",
    "role": "Docs: Aether app FAQ (EN)",
    "prompt": """Create ONLY `docs/faq.md` (~90-130 lines English). Read `web/index.html`, `web/app.js`, `docs/localization.md`, `docs/user-guide.md`. Answer ~12 practical FAQs: how to switch Vietnamese/English (default VI, button, L key, ?lang=en), how explanations panel works, why UI defaults to Vietnamese, how to share state (Copy URL / Export State JSON), how lab notebook works, keyboard shortcuts, how to add a sim translation, how to build/run locally (cargo, aether-server, build-wasm.ps1), why WASM is used, offline/service worker behavior, where credit monitor comes from. Accurate to repo. Write ONE write_file then finish."""
  },
  {
    "id": "docs_app_faq_vi",
    "file": "docs/faq-vi.md",
    "role": "FAQ ứng dụng Aether tiếng Việt",
    "prompt": """Create ONLY `docs/faq-vi.md` (~90-140 dòng, tiếng Việt có dấu). Đọc `web/index.html`, `web/app.js`, `docs/localization.md`, `docs/huong-dan-vi.md`. Viết ~12 câu hỏi thường gặp: đổi ngôn ngữ Việt/Anh thế nào (mặc định tiếng Việt, nút VI/EN, phím L, ?lang=en), panel Hiện tượng & Giải thích hoạt động ra sao, chia sẻ trạng thái (Copy URL / Xuất JSON), sổ thí nghiệm, phím tắt, thêm bản dịch mô phỏng mới, build/chạy local (cargo, aether-server, build-wasm.ps1), vì sao dùng WASM, service worker, badge credit. Chính xác theo code. Write ONE write_file then finish."""
  },
  {
    "id": "docs_changelog_vi",
    "file": "docs/lich-su-phien-ban-vi.md",
    "role": "Lịch sử phiên bản tiếng Việt",
    "prompt": """Create ONLY `docs/lich-su-phien-ban-vi.md` (~100-160 dòng, tiếng Việt có dấu). Đọc `CHANGELOG.md`. Tóm tắt lịch sử phát triển Aether theo wave/phiên bản bằng tiếng Việt tự nhiên: khởi tạo engine Rust + WASM + UI, các wave bổ sung mô phỏng (liệt kê nhóm chính), Wave 19 (nấm nhầy Physarum polycephalum + tiếng Việt + giải thích hiện tượng), các wave sau (mô phỏng mới, server API, CLI info, phím L, kiểm thử, tài liệu). Không bịa mốc thời gian không có trong CHANGELOG. Write ONE write_file then finish."""
  },
  {
    "id": "docs_roadmap",
    "file": "docs/roadmap.md",
    "role": "Docs: Roadmap (EN)",
    "prompt": """Create ONLY `docs/roadmap.md` (~70-100 lines English). Read `README.md`, `docs/architecture.md`, `docs/slime-mold-math-notes.md` briefly. Propose realistic next steps for Aether: more physics sims (3D fluid, MHD 2D, relativistic hydro), WebGPU compute, richer i18n (more languages, metric/control explanations), slime mold enhancements (nutrient depletion, adaptive dt, 3D vein network, interactive maze editor), accessibility/performance, export video/GIF, server-side batch simulation API, test coverage. No fabricated promises; mark as proposals. Write ONE write_file then finish."""
  },
  {
    "id": "docs_roadmap_vi",
    "file": "docs/lo-trinh-vi.md",
    "role": "Lộ trình phát triển (VI)",
    "prompt": """Create ONLY `docs/lo-trinh-vi.md` (~70-110 dòng, tiếng Việt có dấu). Đọc `README.md`, `docs/architecture.md`, `docs/slime-mold-math-notes.md`. Đề xuất lộ trình thực tế cho Aether: thêm mô phỏng (3D fluid, MHD 2D, thủy động tương đối), WebGPU, mở rộng bản địa hóa (thêm ngôn ngữ, giải thích chỉ số), nâng cấp mô phỏng nấm nhầy (tiêu thụ dinh dưỡng, dt thích nghi, mạng mạch 3D, trình vẽ mê cung), hiệu năng/trợ năng, xuất video, API server, kiểm thử. Ghi rõ đây là đề xuất. Write ONE write_file then finish."""
  },
  {
    "id": "docs_data_formats",
    "file": "docs/data-formats.md",
    "role": "Docs: data formats",
    "prompt": """Create ONLY `docs/data-formats.md` (~100-140 lines English). Read `web/app.js` (exportCSV, recordSample, saveSnapshot, exportStateJson, importStateData, serializeState), `web/sw.js`, `crates/aether-wasm/src/lib.rs` (metrics JSON). Document exact formats: URL hash state format, State JSON schema (sim, preset, colormap, seed, params, notebook), Lab Notebook snapshot schema, telemetry CSV columns, recording CSV columns, metrics JSON from WASM, /api/sims and /credit.json responses. Accurate to code. Write ONE write_file then finish."""
  },
  {
    "id": "legacy_validation_tests",
    "file": "crates/aether-core/tests/legacy_validation.rs",
    "role": "Tests: legacy sims validation (new file)",
    "prompt": """Create ONLY `crates/aether-core/tests/legacy_validation.rs` (new integration test file). Read `crates/aether-core/tests/physics_validation.rs` for helper patterns and read the META/metrics of `crates/aether-core/src/sims/{wave,pendulum,lorenz,reaction,ising,sandpile}.rs`. Write 6 fast (<2s total debug) validation tests using public APIs: wave (pulse propagates & reflects/energy finite), pendulum (small-angle period ~ 2π√(L/g) via zero crossings or energy conservation), lorenz (bounded attractor & sensitivity to initial condition), reaction (pattern non-uniform & mass bounded), ising (low T orders, high T disorder), sandpile (avalanche conserves grains/bounded). Use exact metric names from each sim. Do NOT run cargo. Write ONE write_file then finish."""
  },
  {
    "id": "slime_extra_tests2",
    "file": "crates/aether-core/tests/slime_mold_extra.rs",
    "role": "Tests: slime mold extra (new file)",
    "prompt": """Create ONLY `crates/aether-core/tests/slime_mold_extra.rs` (new integration test file). Read `crates/aether-core/src/sims/slime_mold.rs` fully. Write 4 fast tests using public API: (1) pointer food/repellent modifies fields & metrics stay finite; (2) param roundtrip for all 12 controls (set then param equals within tolerance); (3) behavior_mode switching across all 4 values resets cleanly with finite metrics; (4) determinism: same seed & preset gives identical metrics after 25 steps, different seed gives different trail mass for foraging. Do NOT run cargo. Write ONE write_file then finish."""
  },
  {
    "id": "tools_check_all",
    "file": "tools/check-all.ps1",
    "role": "Tooling: check-all script",
    "prompt": """Create ONLY `tools/check-all.ps1` (PowerShell). Read `tools/build-wasm.ps1` and `tools/credit_watch.ps1` for style. Script runs: prepend cargo bin to PATH if needed, `cargo test --workspace`, `pwsh -NoProfile -File tools/build-wasm.ps1`, `node tests/wasm_abi.mjs`, `node tests/i18n_check.mjs`, reports PASS/FAIL per step and exits non-zero on failure. No secrets. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_polish_4_5",
    "file": "web/i18n_sims_4.js + web/i18n_sims_5.js",
    "role": "i18n: polish sims 37-60",
    "prompt": """Edit ONLY `web/i18n_sims_4.js` and `web/i18n_sims_5.js` (read them first). Without changing keys/ids/export names, polish every `explain_vi` to be 3-5 natural Vietnamese sentences (>=150 chars) explaining visible phenomenon, mechanism, and what to try; fix awkward phrasing or English leftovers; keep controls_vi/presets_vi idiomatic. Valid ES modules. Do NOT run node. Call finish immediately after edits."""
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
print(f"Completed {len(results)} Wave 24b tasks.")
