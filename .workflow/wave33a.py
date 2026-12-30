phase("Wave 33a (part 1/2) — Vietnamese question & exercise banks per topic (docs/bai-tap-vi/*.md)")

TOPICS = [
    ("co_hoc", "Cơ học & dao động", "pendulum, double_pendulum, coupled_pendulums, magnetic_pendulum, cloth, elastic_beam, rigid_body, billiards, galton, three_body"),
    ("hon_loan", "Hỗn loạn & động lực phi tuyến", "lorenz, double_pendulum, chua_circuit, rossler_attractor, chaos_map, magnetic_pendulum"),
    ("song", "Sóng & quang học", "wave, soliton, em_wave, maxwell_2d, ocean_wave, chladni, fourier_optics, rayoptics, sine_gordon, seismic"),
    ("luong_tu", "Vật lý lượng tử", "quantum, hydrogen, bloch, gpe, spin_wave, quasicrystal"),
    ("chat_long", "Chất lỏng & nhiệt động", "fluid, sph, rayleigh_benard, kelvin_helmholtz, rayleigh_taylor, airfoil, porous_flow, shock_tube, heat_flow, heat_engine"),
    ("dien_tu", "Điện từ & plasma", "electrostatic, plasma, plasma_pic, mhd, maxwell_2d, em_wave, spin_wave, magnetic_pendulum"),
    ("thong_ke", "Vật lý thống kê & vật liệu", "ising, ising_3d, sandpile, percolation, hard_disks, brownian, molecular_dynamics, cahn_hilliard, crystal_growth, quasicrystal"),
    ("sinh_hoc", "Sinh học & hệ phức hợp", "slime_mold, physarum, boids, reaction, bz_reaction, turing, epidemic, wildfire, celauto, lenia, hopfield, lotka_volterra, izhikevich_network, fitzhugh_nagumo, traffic, kuramoto"),
    ("thien_van", "Thiên văn & trọng lực", "nbody, orbital3d, three_body, orbital_resonance, spiral_galaxy, blackhole, precession, grav_wave, relativity"),
    ("toan_vat_ly", "Toán ứng dụng trong mô phỏng", "fractal, mandelbulb, phyllotaxis, galton, chaos_map, vortex, soliton, bloch, quantum, lenia"),
]

TASKS = [
  {
    "id": f"baitap_vi_{slug}",
    "file": f"docs/bai-tap-vi/{slug}.md",
    "role": f"Bài tập VI: {slug}",
    "prompt": f"""Create ONLY `docs/bai-tap-vi/{slug}.md` (~110-160 dòng, tiếng Việt có dấu đầy đủ). Chủ đề: {title}. Các mô phỏng liên quan: {sims}. Đọc nhanh META/CONTROLS/PRESETS của các mô phỏng chính trong `crates/aether-core/src/sims/<id>.rs` để câu hỏi khớp tham số/preset thật. Soạn bộ 10-12 câu hỏi & bài tập có đáp án/gợi ý giải chi tiết: chia 3 mức (Khái niệm, Vận dụng trên Aether với preset/tham số cụ thể + quan sát kỳ vọng, Nâng cao/mở rộng suy luận). Mỗi bài: câu hỏi, gợi ý thao tác trên giao diện (tên preset, chỉ số cần đọc), đáp án ngắn gọn giải thích cơ chế vật lý. Chính xác, không bịa preset/tham số. Write ONE write_file then finish."""
  }
  for slug, title, sims in TOPICS
] + [
  {
    "id": "baitap_vi_index",
    "file": "docs/bai-tap-vi/README.md",
    "role": "Danh mục bài tập VI",
    "prompt": """Create ONLY `docs/bai-tap-vi/README.md` (~50-80 dòng, tiếng Việt có dấu). Liệt kê các file trong `docs/bai-tap-vi/` (co_hoc.md, hon_loan.md, song.md, luong_tu.md, chat_long.md, dien_tu.md, thong_ke.md, sinh_hoc.md, thien_van.md, toan_vat_ly.md — kiểm tra file thực tế) với link, chủ đề, mô phỏng liên quan, và gợi ý cách dùng cho học sinh/sinh viên/giáo viên. Link docs/huong-dan-vi.md, docs/tutorials-vi/README.md, docs/sims-vi/README.md. Accurate. Write ONE write_file then finish."""
  },
  {
    "id": "baitap_vi_slime_mold",
    "file": "docs/bai-tap-vi/slime_mold.md",
    "role": "Bài tập chuyên sâu nấm nhầy",
    "prompt": """Create ONLY `docs/bai-tap-vi/slime_mold.md` (~110-160 dòng, tiếng Việt có dấu). Đọc `crates/aether-core/src/sims/slime_mold.rs` và `docs/slime-mold-vi.md`. Soạn 10-12 bài tập chuyên sâu về Physarum polycephalum: sinh học (hóa hướng động, dòng con thoi, trí nhớ/quen hóa), mô hình Jones 2010, bộ giải Tero–Nakagaki (Poiseuille, Kirchhoff, dD/dt), tính toán trên giao diện (chọn preset, đọc Active Veins/Path Length/Mean Flow/Sync Order/Habituation/Anticipation/Flow Reversal), câu hỏi mở & thiết kế thí nghiệm. Có đáp án/gợi ý. Chính xác. Write ONE write_file then finish."""
  },
]

TASKS = TASKS[:8]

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
print(f"Completed {len(results)} Wave 33 tasks.")
