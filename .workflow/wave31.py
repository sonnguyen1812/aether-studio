phase("Wave 31 — Vietnamese thematic tutorials (docs/tutorials-vi/*.md) + static UI consistency test")

TOPICS = [
    ("slime_mold", "Nấm nhầy Physarum polycephalum", "nấm nhầy Physarum polycephalum (slime_mold, physarum): hướng dẫn từng bước theo 4 chế độ (foraging, maze, streaming, memory), 5 cấp độ từ cơ bản đến nâng cao, bài tập quan sát, mẹo kéo chuột thả thức ăn/muối, liên kết docs/slime-mold-vi.md & docs/slime-mold-lab-vi.md"),
    ("chaos", "Hỗn loạn & hấp dẫn lạ", "các mô phỏng hỗn loạn (lorenz, double_pendulum, chua_circuit, rossler_attractor, chaos_map, logistic/bifurcation nếu có): cách đọc hấp dẫn lạ, độ nhạy điều kiện đầu, số mũ Lyapunov, thí nghiệm"),
    ("quantum_waves", "Sóng & lượng tử", "sóng và lượng tử (wave, soliton, em_wave, maxwell_2d, quantum, hydrogen, bloch, sine_gordon, chladni, ocean_wave, fourier_optics): giao thoa, nhiễu xạ, soliton, gói sóng, quỹ đạo nguyên tử, thí nghiệm"),
    ("fluids", "Chất lỏng & khí động", "chất lỏng (fluid, sph, rayleigh_benard, kelvin_helmholtz, rayleigh_taylor, airfoil, porous_flow, shock_tube, heat_flow, heat_engine): dòng chảy, bất ổn định, đối lưu, cánh nâng, thí nghiệm"),
    ("biology_emergence", "Sinh học & tự tổ chức", "sinh học/tự tổ chức (slime_mold, physarum, boids, reaction, bz_reaction, turing, epidemic, crystal_growth, wildfire, celauto, falling_sand): mẫu hình tự tổ chức, hóa hướng động, đàn chim, mẫu Turing, thí nghiệm"),
    ("astronomy", "Thiên văn & tương đối", "thiên văn/vũ trụ (nbody, orbital3d, three_body, orbital_resonance, spiral_galaxy, blackhole, precession, grav_wave, relativity): quỹ đạo, cộng hưởng, thiên hà xoắn ốc, lỗ đen, tiến động, sóng hấp dẫn, thí nghiệm"),
    ("materials_stats", "Vật liệu & vật lý thống kê", "vật liệu/thống kê (ising, ising_3d, sandpile, percolation, hard_disks, brownian, molecular_dynamics, cahn_hilliard, quasicrystal, galton, elastic_beam, rigid_body): chuyển pha, tách pha, tinh thể, khuếch tán, thí nghiệm"),
    ("fields_optics", "Trường & quang học", "trường/điện từ/quang (electrostatic, plasma, plasma_pic, mhd, rayoptics, fourier_optics, spin_wave, seismic, magnetic_pendulum): trường điện, plasma, MHD, quang hình, nhiễu xạ Fourier, sóng địa chấn, thí nghiệm"),
    ("mechanics", "Cơ học & kết cấu", "cơ học/kết cấu (pendulum, double_pendulum, coupled_pendulums, cloth, elastic_beam, rigid_body, magnetic_pendulum, billiards, galton, traffic, vortex, lenia, hopfield, lotka_volterra, izhikevich_network, three_body, fitzhugh_nagumo): dao động, va chạm, mạng lưới, thí nghiệm"),
]

TASKS = [
  {
    "id": f"tutorial_vi_{slug}",
    "file": f"docs/tutorials-vi/{slug}.md",
    "role": f"Tutorial VI: {slug}",
    "prompt": f"""Create ONLY `docs/tutorials-vi/{slug}.md` (~120-180 dòng, tiếng Việt có dấu đầy đủ, văn phong hướng dẫn thực hành hấp dẫn, chính xác). Chủ đề: {title}. Bao gồm: {desc}. Đọc `crates/aether-core/src/sims/<id>.rs` của các mô phỏng liên quan (META, CONTROLS, PRESETS) và `docs/sims-vi/<id>.md` nếu cần để trích đúng tên preset/tham số. Cấu trúc: (1) Giới thiệu & mục tiêu học tập; (2) Chuẩn bị & giao diện tiếng Việt (panel Hiện tượng & Giải thích); (3) Các bài hướng dẫn từng bước (3-5 bài, mỗi bài: chọn mô phỏng/preset, điều chỉnh tham số cụ thể, quan sát hiện tượng, giải thích cơ chế, câu hỏi); (4) Mẹo & lỗi thường gặp; (5) Liên kết tài liệu liên quan. Không bịa preset/tham số không tồn tại. Write ONE write_file then finish."""
  }
  for slug, title, desc in TOPICS
] + [
  {
    "id": "tutorials_index",
    "file": "docs/tutorials-vi/README.md",
    "role": "Danh mục tutorial VI",
    "prompt": """Create ONLY `docs/tutorials-vi/README.md` (~60-90 dòng, tiếng Việt có dấu). List all tutorial files in `docs/tutorials-vi/` (slime_mold.md, chaos.md, quantum_waves.md, fluids.md, biology_emergence.md, astronomy.md, materials_stats.md, fields_optics.md, mechanics.md — check actual files present) with link, chủ đề, danh sách mô phỏng liên quan, và thứ tự học gợi ý cho người mới. Link thêm docs/huong-dan-vi.md và docs/sims-vi/README.md. Accurate, no fabrication. Write ONE write_file then finish."""
  },
  {
    "id": "static_ui_check",
    "file": "tests/static_ui_check.mjs",
    "role": "Test: static UI/i18n consistency",
    "prompt": """Create ONLY `tests/static_ui_check.mjs` (Node 22+ ESM, zero deps). Read `web/index.html`, `web/app.js`, `web/sw.js`, `web/i18n.js`, `web/i18n_ui.js`, `web/manifest.webmanifest`. Verify without a browser: (1) index.html contains `#lang-toggle-btn`, `#sim-explanation`, `#explanation-panel`, `<html lang="vi">`, manifest link; (2) every `data-i18n`, `data-i18n-title`, `data-i18n-aria` key in index.html exists in both UI_STRINGS.en and UI_STRINGS.vi; (3) app.js imports from "./i18n.js" and references t(, simText, renderExplanation, applyLanguage, lang-toggle-btn; (4) sw.js CACHE starts with "aether-" and ASSETS includes "./i18n.js", "./i18n_ui.js", "./i18n_sims_1.js".."./i18n_sims_6.js", "./manifest.webmanifest", "./aether_core.wasm"; (5) manifest.webmanifest is valid JSON with name/short_name/start_url/display/icons; (6) i18n.js exports t, getLang, setLang, getSimText, SIM_TRANSLATIONS. Print "PASS static UI check" and exit 0, or print clear failure and exit 1. Do NOT run node. Write ONE write_file then finish."""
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
print(f"Completed {len(results)} Wave 31 tasks.")
