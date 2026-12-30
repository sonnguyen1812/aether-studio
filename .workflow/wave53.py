phase("Wave 53 — Applications map VI, user message EN, quick Physarum FAQ VI")

COMMON = """Read C:\\Users\\AvadaGroup\\.gemini\\config\\plugins\\pstack\\skills\\poteto-mode\\worker.md before anything else.

You are working on the Aether Rust + WebAssembly computational physics studio in `d:\\tools\\random\\aether`.

Target file(s): `{file}` — edit/create ONLY these files. Other agents are editing different files concurrently in the same workspace, so do NOT touch other files and do NOT run `cargo build`/`cargo test`/`git`/`node`.

IMPORTANT TURN LIMIT: Read only the files you need, write/edit the target file, and then IMMEDIATELY call `finish` as your very next action. Do not run any commands or extra verification after writing.
"""

TASKS = [
  {
    "id": "applications_map_vi",
    "file": "docs/ban-do-ung-dung-vi.md",
    "role": "Docs: applications map VI",
    "prompt": """Create ONLY `docs/ban-do-ung-dung-vi.md` (~45-70 lines Vietnamese with full diacritics). Read `docs/simulations.md` (skim). Write a map of real-world/educational applications of Aether simulations grouped by field (giáo dục, nghiên cứu, minh họa thuật toán, truyền thông khoa học, mô hình hóa) with specific sim ids/presets for each. Accurate. Write ONE file then finish.""",
  },
  {
    "id": "user_message_en",
    "file": "docs/user-message.md",
    "role": "Docs: user message EN",
    "prompt": """Create ONLY `docs/user-message.md` (~40-65 lines English). Read `README.md`, `docs/quickstart.md`, `docs/next-steps.md` (skim). Write a welcoming concise user message: what Aether offers, 3-step start, highlight slime mold & new sims/UI, where to get help/docs, and invitation to explore. Accurate links. Write ONE file then finish.""",
  },
  {
    "id": "slime_quick_faq_vi",
    "file": "docs/faq-nam-nhay-nhanh-vi.md",
    "role": "Docs: quick Physarum FAQ VI",
    "prompt": """Create ONLY `docs/faq-nam-nhay-nhanh-vi.md` (~50-75 lines Vietnamese with full diacritics). Read `crates/aether-core/src/sims/slime_mold.rs` (skim), `docs/slime-mold-faq-vi.md` (skim). Write a quick 12-question FAQ specifically on the slime_mold simulation: modes, presets, how to run maze/foraging/streaming/memory, metrics meaning, why veins prune, how to reset/compare, limitations. Accurate to code. Write ONE file then finish.""",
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
print(f"Completed {len(results)} Wave 53 tasks.")
