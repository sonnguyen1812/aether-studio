phase("Wave 28 — Retry izhikevich/three_body/fitzhugh + VI index, glossaries EN/VI, VI docs sync & i18n polish")

TASKS = [
  {
    "id": "izhikevich_retry",
    "file": "crates/aether-core/src/sims/izhikevich_network.rs",
    "role": "Rust sim retry: Izhikevich Network",
    "prompt": """Rewrite ONLY `crates/aether-core/src/sims/izhikevich_network.rs` (stub compiles). Do NOT read other sim files. Keep exact META/CONTROLS/PRESETS ids. Keep <=210 lines total. Improvements: N=100 neurons, Izhikevich parameters by preset (tonic_spiking RS a=0.02 b=0.2 c=-65 d=8; synchronized_burst IB with strong coupling & input; asynchronous random; chattering CH a=0.02 b=0.2 c=-50 d=2; fast_spiking FS a=0.1 b=0.2 c=-65 d=2); step advances 2 ms split into 4 Euler substeps dt=0.5; after each spike v=c, u+=d, and add synaptic current coupling*2*sign to all other neurons (clamped v); store spike history ring buffer 100x80 (Vec<Vec<f32>> or flat) for raster. Render drawlist: left half = raster (last 80 steps × 100 neurons: bright horizontal marks for spikes, using segments or small circles), right half = 10x10 grid of neurons as circles colored copper/blue by excitability & membrane potential glow; total circles multiple of 7. Pointer stimulates nearest neuron. Metrics: Firing Rate (fraction fired per frame), Sync Index, Mean Voltage, Steps. primary Firing Rate.
Tests (3): tonic_spiking fires (firing rate > 0.005 within 50 steps at input_current 5); presets all finite & bounded; render emits finite circles/segments & pointer works.
Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "three_body_retry",
    "file": "crates/aether-core/src/sims/three_body.rs",
    "role": "Rust sim retry: Three-Body Problem",
    "prompt": """Rewrite ONLY `crates/aether-core/src/sims/three_body.rs` (stub compiles). Do NOT read other sim files. Keep exact META/CONTROLS/PRESETS ids. Keep <=210 lines total. Improvements: velocity Verlet (8 substeps, h<=0.002) with exact Newtonian gravity + softening; presets figure_eight (existing exact initial conditions), lagrange (equilateral r=1, v=0.5 tangential), chaotic, hierarchical, burrau (masses 3,4,5; set mass override in apply_preset only, not reset); camera auto-scale = clamp(0.14*min(w,h) / max(1.2, max|pos|), 6.0, 60.0) px/unit so trails stay in view; trails length capped; pointer kicks body 0; metrics: Energy (E/E0), Momentum (|Σmv|), Min Distance, Steps; primary Energy.
Tests (3): figure_eight energy drift < 1e-3 over 150 steps and returns near start after period ~6.3259 (or at least bounded periodic orbit); momentum conserved < 1e-4; render finite segments/circles & presets/pointer work.
Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "fitzhugh_retry",
    "file": "crates/aether-core/src/sims/fitzhugh_nagumo.rs",
    "role": "Rust sim retry: FitzHugh–Nagumo Medium",
    "prompt": """Rewrite ONLY `crates/aether-core/src/sims/fitzhugh_nagumo.rs` (stub compiles). Do NOT read other sim files. Keep exact META/CONTROLS/PRESETS ids. Keep <=220 lines total. Improvements: 96x96 toroidal FHN, Euler substeps h<=0.2; presets: traveling_pulse (v=1.2 on x=0..1 column), spiral_wave (broken front: v=1.2 for x=cx and y<cy plus left half v=1.2? design so a free end curls into spiral: set v=1.2 on cells with x>=cx and y==cy..cy+2? Standard: set v=1.2 on vertical segment x=cx for y>=cy and horizontal segment y=cy for x>=cx; plus w=0.5 on one side), periodic (stimulus oscillates + noise), quiescent (v=-1,w=0), depressed (v=-1.2,w=0.6); pointer excites/hyperpolarizes; view_mode v/w/both; render write_field (fire, v+2 in 0..4). Metrics: Excited Fraction, Mean Recovery, Steps. primary Excited Fraction.
Tests (3): traveling_pulse excitation spreads (excited fraction > 0.005 after 30 steps and changes over time); spiral_wave bounded finite & non-uniform after 60 steps; render finite RGBA & presets/pointer work.
Write ONE write_file then IMMEDIATELY finish. Do NOT run cargo."""
  },
  {
    "id": "vi_sims_index",
    "file": "docs/sims-vi/README.md",
    "role": "Danh mục tài liệu mô phỏng VI",
    "prompt": """Create ONLY `docs/sims-vi/README.md` (~110-150 lines, tiếng Việt có dấu). List all files in `docs/sims-vi/` (read directory listing or `crates/aether-core/src/sims/mod.rs`), group by category (Cơ học, Chất lỏng, Sóng, Hỗn loạn, Mạng/Sinh học, Vật liệu/Thống kê, Thiên văn/Tương đối, Lượng tử, v.v.) and provide a markdown table with link `[id](id.md)`, tên tiếng Việt (lấy từ `web/i18n_sims_*.js` nếu tiện, hoặc tên tự nhiên), và mô tả 1 dòng. Cũng link tới docs/slime-mold-vi.md và docs/huong-dan-vi.md. Chính xác, không bịa file không tồn tại. Write ONE write_file then finish."""
  },
  {
    "id": "glossary_vi",
    "file": "docs/thuat-ngu-vi.md",
    "role": "Thuật ngữ vật lý Anh–Việt",
    "prompt": """Create ONLY `docs/thuat-ngu-vi.md` (~150-220 dòng, tiếng Việt có dấu). Đọc nhanh tên/mô tả sim trong `crates/aether-core/src/sims/*.rs` (META) và `web/i18n_sims_*.js`. Tạo bảng thuật ngữ Anh – Việt (khoảng 100-140 thuật ngữ) dùng trong Aether: cơ học, chất lỏng, sóng, điện từ, lượng tử, nhiệt động, hỗn loạn, mạng/sinh học (gồm slime mold: stigmergy, chemotaxis, shuttle streaming, habituation, anticipation, conductance...), thống kê, thiên văn. Mỗi dòng: English | Tiếng Việt | Giải thích ngắn 1 câu. Chính xác khoa học. Write ONE write_file then finish."""
  },
  {
    "id": "glossary_en",
    "file": "docs/glossary.md",
    "role": "Glossary (EN)",
    "prompt": """Create ONLY `docs/glossary.md` (~130-190 lines English). Read sim META names in `crates/aether-core/src/sims/*.rs` (grep). Produce an alphabetical glossary (~100-130 terms) used across Aether: mechanics, fluids, waves, electromagnetism, quantum, thermodynamics, chaos, statistical physics, complex systems/biology (stigmergy, chemotaxis, shuttle streaming, habituation, anticipation, Poiseuille flow, Kirchhoff law), astronomy. Each entry: **Term** — concise 1-2 sentence definition. Accurate. Write ONE write_file then finish."""
  },
  {
    "id": "i18n_sims_6_polish",
    "file": "web/i18n_sims_6.js",
    "role": "i18n: polish sims 61-83 VI",
    "prompt": """Edit ONLY `web/i18n_sims_6.js` (read it first; do NOT change keys/ids/export name). Review all entries (including newer sims turing, hopfield, rayleigh_benard, ising_3d, lotka_volterra, chua_circuit, coupled_pendulums, izhikevich_network, three_body, fitzhugh_nagumo, mandelbulb, double_pendulum, bz_reaction, kelvin_helmholtz, slime_mold handled in i18n.js): ensure every `explain_vi` is 3-5 natural Vietnamese sentences (>=150 chars) with visible phenomenon, accurate mechanism, what to try; fix awkward phrases. Valid ES module. Do NOT run node. Call finish immediately after edit."""
  },
  {
    "id": "experiments_vi_expand",
    "file": "docs/experiments-vi.md",
    "role": "Bổ sung thí nghiệm VI cho sim mới",
    "prompt": """Edit ONLY `docs/experiments-vi.md` (read it first; keep existing content). Append a new section "Thí nghiệm cho các mô phỏng Wave 21-24" with 2-3 guided experiments each (Vietnamese) for: double_pendulum, bz_reaction, kelvin_helmholtz, turing, hopfield, rayleigh_benard, ising_3d, lotka_volterra, chua_circuit, coupled_pendulums, izhikevich_network, three_body, fitzhugh_nagumo, mandelbulb. Use actual presets/controls from those sim files; accurate, concise. Call finish immediately after edit."""
  },
  {
    "id": "huong_dan_vi_sync3",
    "file": "docs/huong-dan-vi.md",
    "role": "Đồng bộ hướng dẫn VI (83 sims)",
    "prompt": """Edit ONLY `docs/huong-dan-vi.md` (read it first). Update for current state: 83 mô phỏng, phím L đổi ngôn ngữ, docs/sims-vi/ (tài liệu từng mô phỏng), docs/thuat-ngu-vi.md, docs/faq-vi.md, docs/i18n-vi.md, docs/experiments-vi.md, docs/slime-mold-faq-vi.md, docs/lo-trinh-vi.md, docs/lich-su-phien-ban-vi.md; mention /api/sims & /health server endpoints and Export/Import State JSON. Keep structure/voice. Call finish immediately after edit."""
  },
  {
    "id": "readme_vi_sync3",
    "file": "README.vi.md",
    "role": "Đồng bộ README VI (83 sims)",
    "prompt": """Edit ONLY `README.vi.md` (read it first). Update counts 80 -> 83 and add new sims rows (three_body, fitzhugh_nagumo, mandelbulb) and docs links (docs/sims-vi/, docs/thuat-ngu-vi.md, docs/faq-vi.md, docs/i18n-vi.md). Keep Vietnamese style. Call finish immediately after edit."""
  },
  {
    "id": "i18n_ui_polish2",
    "file": "web/i18n_ui.js",
    "role": "i18n: polish UI Vietnamese consistency",
    "prompt": """Edit ONLY `web/i18n_ui.js` (read it first; do NOT change keys or en values except typos). Review all `vi` strings for natural, consistent Vietnamese terminology (Mô phỏng, Cấu hình mẫu, Tham số, Đo lường, Hiện tượng & Giải thích, Sổ thí nghiệm, Đặt lại, Chạy / Tạm dừng); fix awkward machine-translated phrasing; keep technical terms (FPS, CSV, PNG, JSON, URL, WASM, credit). Valid ES module, same key set. Do NOT run node. Call finish immediately after edit."""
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
print(f"Completed {len(results)} Wave 28 tasks.")
