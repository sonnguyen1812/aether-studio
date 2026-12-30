phase("Wave 52 — Quick navigation, learning pitfalls, next steps EN, closing summary")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "quick_nav_vi",
    "file": "docs/muc-luc-nhanh-vi.md",
    "role": "Docs: quick navigation VI",
    "prompt": """Create ONLY `docs/muc-luc-nhanh-vi.md` (~40-65 lines Vietnamese with full diacritics). Read `docs/muc-luc-tai-lieu-vi.md` (skim) and `docs/simulations.md` (skim). Write a super-compact "start here" navigation page with 12-15 top links grouped by need (Mới bắt đầu, Học theo chủ đề, Bài tập/đề thi, Nấm nhầy Physarum, Tra cứu nhanh, Phát triển). Accurate links to existing files. Write ONE file then finish.""",
  },
  {
    "id": "learning_pitfalls_vi",
    "file": "docs/loi-thuong-gap-khi-hoc-vi.md",
    "role": "Docs: learning pitfalls VI",
    "prompt": """Create ONLY `docs/loi-thuong-gap-khi-hoc-vi.md` (~55-80 lines Vietnamese with full diacritics). Read `docs/huong-dan-vi.md`, `docs/faq-vi.md` (skim), `docs/truc-giac-vat-ly-vi.md` (skim). Write 12 common pitfalls when learning physics with simulations (confusing visual scaling with physical units, misreading colormaps, changing many parameters at once, ignoring numerical instability, thinking chaos = random, thinking slime mold model = real organism in every detail, trusting single runs) with how to avoid each. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "next_steps_en",
    "file": "docs/next-steps.md",
    "role": "Docs: next steps EN",
    "prompt": """Create ONLY `docs/next-steps.md` (~45-70 lines English). Read `docs/roadmap.md`, `docs/contributing.md` (skim), `docs/documentation-index.md` (skim). Write a concise guide to what a user can do next after exploring Aether: learn with curriculum/exercises, do research projects, teach with guides/exams, extend the codebase with new sims (link code-tour/contributing/testing), run CLI benchmarks, share feedback. Accurate links. Write ONE file then finish.""",
  },
  {
    "id": "closing_summary_vi",
    "file": "docs/loi-ket-du-an-vi.md",
    "role": "Docs: closing summary VI",
    "prompt": """Create ONLY `docs/loi-ket-du-an-vi.md` (~45-70 lines Vietnamese with full diacritics). Read `README.vi.md`, `docs/tong-ket-du-an-vi.md`, `docs/nhat-ky-phat-trien-vi.md` (skim). Write a warm, concise closing summary of the Aether project in Vietnamese: what was built (89 sims, bilingual VI/EN, Physarum model, UI, tests, docs), how to start in 3 commands, and a short thank-you/next-adventure note. Accurate; no fabricated numbers. Write ONE file then finish.""",
  },
]

async def run_task(t):
    prompt = COMMON.format(file=t["file"]) + "\n" + t["prompt"] + "\n\nWhen finished, call `finish` with an object: `{\"files\": [\"...\"], \"summary\": \"...\", \"notes\": \"...\"}`."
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
print(f"Completed {len(results)} Wave 52 tasks.")
