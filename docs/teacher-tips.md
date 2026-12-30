# Teacher Tips — Running Aether in Class

Practical habits for instructors using Aether in a lecture hall or computer lab. Pair this with the [Teaching Guide](teaching-guide.md) (lesson plans) and the [Syllabus](syllabus.md) (12-week pacing).

## 5-Minute Pre-Class Setup

- **Open a deep link, not a blank tab.** Prepare `?sim=<id>&preset=<preset>&lang=en` URLs (for example `?sim=pendulum&preset=sensitivity&lang=en`) so every station lands on the right simulation and preset. The top-bar **Share link** button copies the same URL.
- **Check the basics once.** Aether runs client-side via WebAssembly with no install; use a WebGL/WebGPU-capable browser (Chrome, Edge, Firefox, Safari) with at least 8 GB RAM. Confirm the loading overlay clears and the FPS badge is live.
- **Projector pass.** Press `F` for fullscreen and `T` to switch between dark oxidized-copper and Archive Paper light themes. Cycle colormaps with `P`; grayscale is available for low-contrast projectors.
- **Seed the Lab Notebook.** Lab Notebook snapshots live in browser `localStorage` (`aether-notebook-v1`, max 40 entries). Tell students to **Export Notebook** (JSON) and **Export CSV** before clearing browser data or switching machines.
- **Know the reset rules.** Changing `behavior_mode`, `agents`, or `seed` resets a simulation; clicking a preset resets plot history; editing any parameter clears the active preset highlight.

## Prediction-First Teaching

- **Commit before running.** Use the four-step inquiry cycle: **Predict → Run 10–20 s → Vary one parameter → Explain.** Have students write a quantitative prediction (sign and rough magnitude of the HUD metric) before pressing `Space`.
- **Ask for a falsifiable claim.** "Fringe spacing will halve when frequency doubles" beats "it will change." Compare the written prediction with the live metric pill.
- **Reveal the mechanism last.** Let students inspect the **Phenomenon & Explanation** panel after they have tested a hypothesis, not before; the panel translates with the UI language.

## Pair and Group Activities

- **2–3 students per workstation, rotating roles:** *driver* (mouse/keyboard), *recorder* (HUD metrics and parameter log), *skeptic* (predictions and error checks). Rotate every experiment.
- **Think–pair–share for predictions:** 30 s individual write, 60 s pair compare, then run once for the whole group.
- **Jigsaw presets:** assign each pair one preset from a module (for example `ising` `ferromagnetic`, `critical`, `paramagnetic`) and have groups compare `|Magnetization|` and `Domain walls` across the room.

## Presets for Controlled Comparisons

- **One parameter at a time.** Start from a preset, record baseline metrics, change exactly one slider, and reset (`R`) before the next trial.
- **Always log the configuration.** Record `dt`, `ω`, `T`, `F`, `k`, `softening`, `theta`, and grid/boundary settings alongside the metric — many HUD numbers depend directly on step size, resolution, and boundaries.
- **Pair presets deliberately.** Compare `near_periodic` vs. `sensitivity` (`pendulum`), absorbing vs. reflective `boundaries` on `double_slit` (`wave`), `single_mode` vs. `multi_mode` (`rayleigh_taylor`), and `hadamard_ballistic` vs. `decoherent` (`quantum_walk`).
- **Use keyboard shortcuts for smooth demos:** `Space` play/pause, `.` single-step, `R` reset, `[` / `]` previous/next preset, `/` search, `?` help, `Ctrl+K` command palette.

## Assessment Ideas

- **Prediction–observation–explanation exit ticket:** collect the written prediction, one exported HUD metric (CSV/PNG), and a 2–3 sentence mechanism explanation.
- **Controlled-comparison lab report:** require simulation ID, preset name, the single changed parameter, and evidence from **Export CSV** or **Metric history CSV** (`step,metric,value`).
- **Diagnose numerical error:** ask students to explain why `Energy Drift` grows at large `dt`, why coarse Barnes–Hut `theta` degrades accuracy, or why reflective walls degrade clean interference fringes.
- **Grade with the 4-level rubric** from the [Teaching Guide](teaching-guide.md): *Pass* (opens preset, reads HUD) → *Proficient* (one-parameter trend) → *Strong* (ties to equations, consistent logs) → *Exemplary* (controlled comparison, diagnoses numerical artifacts).
- **Portfolio evidence:** Lab Notebook export JSON plus exported CSVs make reproducibility checks easy; the sample exams in [Sample Exams](sample-exams.md) mirror Exam A/B practical formats.

## Accessibility and Language

- **Language toggle:** the UI defaults to Vietnamese (`vi`). Press `L` or use the top-bar button to switch to English; `?lang=en` or `?lang=vi` in the URL overrides the saved preference. The setting updates `<html lang>` and translates UI labels, simulation names, descriptions, explanations, controls, presets, and metric names.
- **Visual access:** switch to the light Archive Paper theme (`T`), use the grayscale palette (`P`), and enlarge with fullscreen (`F`). Colormap choice is per-simulation and does not change the physics.
- **Keyboard and search access:** `/` focuses the simulation search (matches name, category, ID, and Vietnamese text); `Ctrl+K` opens the command palette; `?` opens the shortcut help overlay.

## Common Student Misconceptions to Address

- **"The simulation is a validated measurement."** Aether is a teaching and exploration tool; discretization, softening, periodic/reflective boundaries, finite-size effects, and pointer-injected energy are all part of the result.
- **"Chaos means randomness."** Deterministic systems still follow fixed equations; sensitivity to a `10⁻⁴` initial offset produces exponential divergence, not stochastic noise.
- **"Positive Lyapunov λ means volume expands."** In `lorenz_classic`, `Lyapunov λ ≈ 0.9` while `Divergence ≈ -13.67` — stretching along unstable directions coexists with overall phase-space contraction.
- **"Higher `ω` means more turbulence."** In LBM `fluid`, `ν = (1/ω - 0.5)/3`, so *lowering* `ω` raises viscosity and lowers `Re`; vortex shedding ceases at low enough `Re`.
- **"Changing several sliders is still a fair test."** Without one-parameter-at-a-time trials and logged settings, trends cannot be attributed to a single physical cause.
- **"Zero magnetization at `T_c` means nothing is happening."** At `T = 2.269`, `|Magnetization|` fluctuates strongly around zero — the critical signature, not a failed run.
- **"The maze solver knows the shortest path."** In `slime_mold` `maze`, local flow feedback (`dD/dt = |Q|^γ - μD`) prunes dead ends without central control.
