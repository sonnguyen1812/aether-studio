phase("Wave 25e — Vietnamese deep-dive docs for 16 more simulations (docs/sims-vi/*.md)")

SIMS = ["phonon_lattice", "precession", "double_pendulum", "bz_reaction", "kelvin_helmholtz", "turing", "hopfield", "rayleigh_benard", "ising_3d", "lotka_volterra", "chua_circuit", "coupled_pendulums", "izhikevich_network", "three_body", "fitzhugh_nagumo", "mandelbulb"]

TASKS = [
  {
    "id": f"vi_doc_{sid}",
    "file": f"docs/sims-vi/{sid}.md",
    "role": f"Tài liệu tiếng Việt: {sid}",
    "prompt": f"""Create ONLY `docs/sims-vi/{sid}.md` (~70-110 dòng, tiếng Việt có dấu đầy đủ, chất lượng giáo khoa). Đọc `crates/aether-core/src/sims/{sid}.rs` (META, CONTROLS, PRESETS, thuật toán chính, metrics) và tìm mục tương ứng trong `web/i18n_sims_*.js` để tham khảo cách diễn đạt. Viết tài liệu gồm: (1) Hiện tượng quan sát được trên màn hình; (2) Cơ chế vật lý/toán học đúng với code (phương trình từ META, thuật toán, tham số chính); (3) Bảng điều khiển (mọi khóa control, ý nghĩa, miền giá trị, mặc định) và cấu hình mẫu (mọi preset id + mô tả); (4) Chỉ số đo lường (metrics) và cách đọc; (5) 2-3 thí nghiệm gợi ý (chọn preset/tham số cụ thể, quan sát gì, câu hỏi); (6) Hạn chế mô hình ngắn. Chính xác theo code, không bịa. Write ONE write_file then finish."""
  }
  for sid in SIMS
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
print(f"Completed {len(results)} Wave 25e tasks.")
