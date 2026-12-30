# Next Steps After Exploring Aether

Finished the [guided tour](guided-tour.md) or [project overview](project-showcase.md)? Here are practical ways to keep going with Aether's 89 registered simulations.

## 1. Learn with curriculum, tutorials, and exercises

- Follow the 8-week self-study path in [curriculum.md](curriculum.md) ([Vietnamese](lo-trinh-hoc-tap-vi.md)).
- Work through subject tracks in [tutorials-en/README.md](tutorials-en/README.md) or [tutorials-vi/README.md](tutorials-vi/README.md) (9 tracks covering mechanics, chaos, fluids, fields/optics, quantum, materials/stats, astronomy, biology, and slime mold).
- Practice with 12 problem sets in [exercises-en/README.md](exercises-en/README.md) or [bai-tap-vi/README.md](bai-tap-vi/README.md).
- Run guided challenges in [experiments.md](experiments.md) ([experiments-vi.md](experiments-vi.md)) and reproducible labs in [lab-workbook.md](lab-workbook.md) ([so-tay-thi-nghiem-vi.md](so-tay-thi-nghiem-vi.md)).
- Look up equations, presets, and controls in [sims-en/README.md](sims-en/README.md) / [sims-vi/README.md](sims-vi/README.md), [glossary.md](glossary.md), and [references.md](references.md).

## 2. Run independent research projects

- Read deep-dive notes and methodology in [chuyen-sau/README.md](chuyen-sau/README.md) and compare simulation families in [so-sanh/README.md](so-sanh/README.md).
- Replicate or extend the Physarum studies in [slime-mold.md](slime-mold.md), [slime-mold-math-notes.md](slime-mold-math-notes.md), [slime-mold-experiments.md](slime-mold-experiments.md), and [slime-mold-model-review.md](slime-mold-model-review.md).
- Use [case-studies-vi.md](case-studies-vi.md) for worked research/teaching scenarios, and [roadmap.md](roadmap.md) for open scientific questions (e.g. SRHD, 3D fluid, MHD deepening).
- Export metrics history or recording CSV files from the studio to analyze runs, or script headless sweeps with `aether-cli`.

## 3. Teach, assess, and run workshops

- Plan classes with seven hands-on modules in [teaching-guide.md](teaching-guide.md) or [giao-an-giang-day-vi.md](giao-an-giang-day-vi.md).
- Assign assessments from [sample-exams.md](sample-exams.md) ([de-thi-mau-vi.md](de-thi-mau-vi.md)), [slime-mold-lab.md](slime-mold-lab.md) ([slime-mold-lab-vi.md](slime-mold-lab-vi.md)), and [slime-mold-quiz.md](slime-mold-quiz.md).
- Share classroom shortcuts via [cheatsheet.md](cheatsheet.md) ([cheatsheet-vi.md](cheatsheet-vi.md)) and the studio walkthrough in [user-guide.md](user-guide.md) ([huong-dan-vi.md](huong-dan-vi.md)).

## 4. Extend the codebase with new simulations

- Start with the source walkthrough in [code-tour.md](code-tour.md) ([code-tour-vi.md](code-tour-vi.md)), [architecture.md](architecture.md), and [numerical-methods.md](numerical-methods.md).
- Follow [contributing.md](contributing.md) ([dong-gop-vi.md](dong-gop-vi.md)) for determinism, validation invariants, i18n keys, and UI rules, and see [exercises-en/new-simulations.md](exercises-en/new-simulations.md) for ideas.
- Run tests per [testing.md](testing.md): `pwsh tools/check-all.ps1`, `node tests/static_ui_check.mjs`, and (for UI edits) `node tests/ui_e2e.mjs`.
- Rebuild WASM with `pwsh tools/build-wasm.ps1` after Rust changes; ABI details are in [wasm-abi.md](wasm-abi.md) and [wasm-internals.md](wasm-internals.md).
- Pick a proposal from [roadmap.md](roadmap.md) or check [../CHANGELOG.md](../CHANGELOG.md) for conventions.

## 5. Run CLI benchmarks and headless analysis

Build and run the native CLI (see [cli.md](cli.md) and [cli-server-guide.md](cli-server-guide.md)):

```sh
cargo build -p aether-cli --release
aether-cli list
aether-cli info <sim_id>
aether-cli run <sim_id> [steps] [preset]
aether-cli bench 60
aether-cli bench-suite 60
aether-cli convergence
aether-cli validate
aether-cli fuzz 4
aether-cli metrics <sim_id> --steps 120 --format csv
aether-cli render <sim> 60 frame.ppm [preset] [width] [height] [colormap]
aether-cli gallery ./gallery
```

Compare results against [benchmarks.md](benchmarks.md), [benchmark-report.md](benchmark-report.md), and [performance.md](performance.md).

## 6. Share feedback and contribute back

- Report bugs, rough edges, or physics/model discrepancies with the exact preset, seed, parameters, and exported CSV/PNG or CLI JSON output; note known limits in [performance.md](performance.md) and [roadmap.md](roadmap.md).
- Check [faq.md](faq.md) ([faq-vi.md](faq-vi.md)) and [khac-phuc-su-co-vi.md](khac-phuc-su-co-vi.md) before filing build or UI issues.
- Propose improvements or new simulations by referencing [roadmap.md](roadmap.md), [contributing.md](contributing.md), and [documentation-index.md](documentation-index.md).
