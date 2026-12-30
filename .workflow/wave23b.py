phase("Wave 23b — Quality: docs (CLI, WASM ABI, i18n VI, FAQ slime mold, testing, visual design), PWA manifest, i18n metrics audit, a11y CSS, server tests")

TASKS = [
  {
    "id": "pwa_manifest",
    "file": "web/manifest.webmanifest + web/index.html + web/sw.js",
    "role": "PWA: manifest + SW cache bump",
    "prompt": """Create `web/manifest.webmanifest` (name "Aether — Computational Physics Studio", short_name "Aether", start_url "./", display "standalone", background_color "#0b0e11", theme_color "#d18a45", icons: use ./favicon.svg any + maskable). Link it in `web/index.html` head (`<link rel="manifest" href="./manifest.webmanifest" />`) and add theme-color meta. Update `web/sw.js`: CACHE "aether-v23", add "./manifest.webmanifest" and "./i18n.js" etc to ASSETS (verify list complete). Keep existing features. Do NOT run node. Call finish immediately after edits."""
  },
  {
    "id": "a11y_css",
    "file": "web/styles.css",
    "role": "CSS: a11y + print + polish",
    "prompt": """Edit ONLY `web/styles.css` (read tail and key sections first). Add: (1) prefers-reduced-motion already exists? verify and ensure transitions disabled for .lang-toggle-btn too; (2) print stylesheet hiding rails/topbar and showing canvas + explanation; (3) improved focus-visible outlines for .sim-item, .preset-btn, select, input[type=range]; (4) min touch target 36px for .lang-toggle-btn and .rail-toggle on mobile; (5) ensure all font-size >= 11px, no side-tab accent borders, no accent border on rounded cards, no violet/lavender, no gradient text, no glass blur, no nested cards, no emoji. Do NOT edit HTML/JS. Call finish immediately after edits."""
  },
  {
    "id": "server_tests",
    "file": "crates/aether-server/src/main.rs",
    "role": "Server: unit tests for routes/MIME",
    "prompt": """Edit ONLY `crates/aether-server/src/main.rs` (read it first; keep existing behavior). Append #[cfg(test)] mod tests with unit tests for pure helper functions: content-type mapping (.js -> text/javascript, .wasm -> application/wasm, .svg -> image/svg+xml, .webmanifest -> application/manifest+json, .woff2 -> font/woff2, .json -> application/json, unknown -> application/octet-stream), /health JSON contains status ok, /api/sims JSON parses and has >= 76 entries. Refactor helpers into pure functions if needed. Do NOT run cargo. Call finish immediately after edit."""
  },
  {
    "id": "docs_cli",
    "file": "docs/cli.md",
    "role": "Docs: CLI reference",
    "prompt": """Create ONLY `docs/cli.md` (~100-150 lines English). Read `crates/aether-cli/src/main.rs` and `Cargo.toml`. Document every subcommand and flag accurately (list, list --json, list --category, info <id>, run, bench, bench-suite, convergence, validate, metrics, etc. — read actual code), example outputs, exit codes if any. No fabrication. Write ONE write_file then finish."""
  },
  {
    "id": "docs_wasm_abi",
    "file": "docs/wasm-abi.md",
    "role": "Docs: WASM ABI reference",
    "prompt": """Create ONLY `docs/wasm-abi.md` (~110-160 lines English). Read `crates/aether-wasm/src/lib.rs` and `tests/wasm_abi.mjs`. Document every exported function, memory layout convention (scratch buffer, pixel buffer, drawlist segments/circles, metrics JSON, meta JSON), render modes (0 field RGBA, 1 drawlist), pointer kinds, param types, build command (tools/build-wasm.ps1), and how web/app.js calls them. Accurate to code. Write ONE write_file then finish."""
  },
  {
    "id": "docs_i18n_vi",
    "file": "docs/i18n-vi.md",
    "role": "Tài liệu bản địa hóa tiếng Việt",
    "prompt": """Create ONLY `docs/i18n-vi.md` (~100-150 dòng, tiếng Việt có dấu). Đọc `web/i18n.js`, `web/i18n_ui.js`, `docs/localization.md`. Giải thích bằng tiếng Việt: kiến trúc i18n (mặc định vi, localStorage aether-lang, ?lang=en|vi, nút VI/EN, phím L), cấu trúc UI_STRINGS và SIM_TRANSLATIONS, cách panel "Hiện tượng & Giải thích" hoạt động, quy trình thêm bản dịch cho mô phỏng mới (gồm controls_vi/options_vi/presets_vi), cách chạy tests/i18n_check.mjs và xử lý lỗi thiếu khóa. Chính xác theo code. Write ONE write_file then finish."""
  },
  {
    "id": "docs_slime_faq_en",
    "file": "docs/slime-mold-faq.md",
    "role": "Docs: Slime mold FAQ (EN)",
    "prompt": """Create ONLY `docs/slime-mold-faq.md` (~90-130 lines English). Read `crates/aether-core/src/sims/slime_mold.rs` and `docs/slime-mold.md`. Q&A FAQ (~12 questions): Is it a fungus? Why does it solve mazes without a brain? How does Aether model foraging vs maze vs shuttle streaming vs memory? What is Flow Reversal / Sync Order / Habituation / Anticipation? How do I add food/repellent? Why does maze converge to a path? What are the limits of the model? What real papers back this? Where do I read more? Accurate to code. Write ONE write_file then finish."""
  },
  {
    "id": "docs_slime_faq_vi",
    "file": "docs/slime-mold-faq-vi.md",
    "role": "FAQ nấm nhầy tiếng Việt",
    "prompt": """Create ONLY `docs/slime-mold-faq-vi.md` (~90-140 dòng, tiếng Việt có dấu). Đọc `crates/aether-core/src/sims/slime_mold.rs` và `docs/slime-mold-vi.md`. Viết FAQ (~12 câu hỏi): Nấm nhầy có phải nấm thật không? Vì sao không có não mà giải được mê cung? Aether mô phỏng 4 chế độ thế nào? Các chỉ số Flow Reversal, Sync Order, Habituation, Anticipation nghĩa là gì? Cách thêm thức ăn/muối bằng chuột? Vì sao mê cung hội tụ về đường ngắn nhất? Hạn chế mô hình? Nghiên cứu gốc nào? Đọc thêm ở đâu? Chính xác theo code. Write ONE write_file then finish."""
  },
  {
    "id": "docs_testing",
    "file": "docs/testing.md",
    "role": "Docs: Testing guide",
    "prompt": """Create ONLY `docs/testing.md` (~100-140 lines English). Read `Cargo.toml`, `tests/` directory files, `crates/aether-core/tests/*.rs` headers, `tools/` scripts. Document all test suites and commands: cargo test --workspace (unit tests in sims, physics_validation, convergence, property_fuzz, slime_mold_behavior), node tests/wasm_abi.mjs, node tests/i18n_check.mjs, tests/ui_e2e.mjs (browser/dev-browser), tools/build-wasm.ps1, CI-style workflow, how to add validation tests, known runtime budgets. Accurate to repo. Write ONE write_file then finish."""
  },
  {
    "id": "docs_visual_design",
    "file": "docs/visual-design.md",
    "role": "Docs: Visual design system",
    "prompt": """Create ONLY `docs/visual-design.md` (~90-130 lines English). Read `web/styles.css` (variables/themes/typography), `web/index.html`. Document the two themes (Oxidized Copper dark + Archive Paper), color tokens, fonts (Newsreader, IBM Plex Sans/Mono, self-hosted), layout grid (topbar, left rail, stage, right rail), component rules, anti-AI-slop craft floor rules (>=11px fonts, no side-tab accent borders, no violet/lavender, no gradient text, no glass blur, no nested cards, no emoji, focus-visible, reduced motion), how to add new UI consistently. Accurate to CSS. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_metrics_audit",
    "file": "web/i18n_ui.js",
    "role": "i18n: audit all metric labels VI",
    "prompt": """Edit ONLY `web/i18n_ui.js` (read it first). Extract every metric label string from all Rust sims (`crates/aether-core/src/sims/*.rs`: patterns like ("Label".into(), ...) inside metrics() functions) — use grep/Select-String or read files as needed — and ensure `en.metrics` and `vi.metrics` contain an accurate Vietnamese translation for EVERY metric label not already present. Keep existing entries and all other keys intact. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "readme_vi_sync2",
    "file": "README.vi.md",
    "role": "README VI: add docs links & 80 note?",
    "prompt": """Edit ONLY `README.vi.md` (read it first). Add/update a "Tài liệu" section linking docs/slime-mold-vi.md, docs/slime-mold-lab-vi.md, docs/huong-dan-vi.md, docs/experiments-vi.md, docs/slime-mold-faq-vi.md, docs/i18n-vi.md, docs/architecture.md, docs/cli.md, docs/wasm-abi.md, docs/testing.md, docs/visual-design.md, docs/slime-mold-math-notes.md, docs/slime-mold-faq.md. Mention phím tắt L đổi ngôn ngữ. Keep 76-sim counts unchanged for now (another wave updates to 80). Accurate. Call finish immediately after edit."""
  },
  {
    "id": "docs_guide_en_sync",
    "file": "docs/user-guide.md",
    "role": "User guide EN: sync features",
    "prompt": """Edit ONLY `docs/user-guide.md` (read it and `web/app.js` first). Update for current app: 76+ sims, L shortcut toggles language, Export/Import State JSON buttons, server /api/sims & /health, slime mold 4 modes & explanations panel, lab notebook. Keep concise. Call finish immediately after edit."""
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
print(f"Completed {len(results)} Wave 23b tasks.")
