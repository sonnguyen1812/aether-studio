phase("Wave 55 — Final quick orientation sheets and mini indexes")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "checklist_5min_vi",
    "file": "docs/checklist-5-phut-vi.md",
    "role": "Docs: 5-minute checklist VI",
    "prompt": """Create ONLY `docs/checklist-5-phut-vi.md` (~35-50 lines Vietnamese with full diacritics). Read `docs/bat-dau-nhanh-vi.md` (skim) and `web/index.html`. Write a numbered 5-minute orientation checklist for opening Aether the first time (serve -> open -> choose sim -> switch language -> read explanation -> change preset -> watch chart -> export). Accurate. Write ONE file then finish.""",
  },
  {
    "id": "tour_5min_en",
    "file": "docs/5-minute-tour.md",
    "role": "Docs: 5-minute tour EN",
    "prompt": """Create ONLY `docs/5-minute-tour.md` (~35-50 lines English). Read `docs/quickstart.md` (skim) and `docs/guided-tour.md` (skim). Write a numbered 5-minute first-time tour (serve -> open -> pick sim -> toggle language -> read explanation -> change preset -> read chart -> share/export). Accurate. Write ONE file then finish.""",
  },
  {
    "id": "slime_faq_en_quick",
    "file": "docs/slime-mold-quick-faq.md",
    "role": "Docs: quick Physarum FAQ EN",
    "prompt": """Create ONLY `docs/slime-mold-quick-faq.md` (~40-60 lines English). Read `crates/aether-core/src/sims/slime_mold.rs` (skim) and `docs/slime-mold-faq.md` (skim). Write a quick 10-question FAQ for the slime_mold simulation: modes, presets, maze/foraging/streaming/memory, key metrics, limitations. Accurate to code. Write ONE file then finish.""",
  },
  {
    "id": "difficulty_table_vi",
    "file": "docs/bang-do-kho-vi.md",
    "role": "Docs: difficulty table VI",
    "prompt": """Create ONLY `docs/bang-do-kho-vi.md` (~40-60 lines Vietnamese with full diacritics). Read `docs/simulations.md` (skim). Write a compact table classifying representative sims by difficulty (Nhập môn / Trung cấp / Nâng cao) with the best preset to start and one metric to watch. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "newcomer_tips_en",
    "file": "docs/newcomer-tips.md",
    "role": "Docs: newcomer tips EN",
    "prompt": """Create ONLY `docs/newcomer-tips.md` (~35-50 lines English). Read `docs/user-message.md` and `docs/learning-pitfalls` equivalent (docs/user-guide.md skim). Write 10 practical tips for a newcomer opening Aether for the first time. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "mini_index_vi",
    "file": "docs/muc-luc-tat-vi.md",
    "role": "Docs: mini index VI",
    "prompt": """Create ONLY `docs/muc-luc-tat-vi.md` (~35-50 lines Vietnamese with full diacritics). Read `docs/muc-luc-nhanh-vi.md` (skim). Write a compact 25-link mini index of the most useful Aether docs for quick access. Accurate existing links. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 55 tasks.")
