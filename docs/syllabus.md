# Computational Physics with Aether — 12-Week Course Syllabus

**Level:** Upper-division undergraduate / introductory graduate (3 credits) · **Format:** 12 weeks, 1 lecture + 1 two-hour computer lab per week
**Prerequisite:** Introductory classical mechanics, electricity & magnetism, modern physics, and single-variable calculus (ordinary differential equations recommended).
**Platform:** [Aether](user-guide.md), a Rust → WebAssembly computational physics studio with 89 simulations (13 core in `aether-core`, 76 extended) that run directly in a web browser.

## Course Description

This course teaches computational physics through guided experimentation with Aether. Students run live numerical models of classical mechanics, chaos, waves, optics, fluids, thermodynamics, electromagnetism, plasma, quantum mechanics, statistical physics, materials, complex systems, astronomy, and applied mathematics. Emphasis is placed on the full scientific loop: formulating governing equations, choosing and inspecting numerical schemes, predicting one-parameter trends before running a simulation, logging HUD metrics to the Lab Notebook (CSV/PNG), and diagnosing numerical artifacts such as finite time step, grid resolution, boundary conditions, and softening.

## Learning Outcomes

By the end of the course, students will be able to:

1. **Explain** the governing equations, discretization schemes, and stability conditions of core physics simulations (RK4, leapfrog, LBM D2Q9, FDTD, split-step Fourier, Metropolis Monte Carlo, Boris pusher, PIC, and others).
2. **Operate** Aether presets and controls to reproduce canonical phenomena and measure live HUD metrics across all course domains.
3. **Design** controlled single-parameter experiments, predict outcomes quantitatively, and compare measurements with analytic scaling laws.
4. **Diagnose** numerical error sources (e.g., `dt`, grid size, `softening`, `theta`, boundary masks, finite-size rounding) and propose mitigations.
5. **Communicate** computational evidence in structured lab reports with plots, CSV/PNG exports, and physical interpretation.
6. **Critique** model limitations and design one extended independent investigation (capstone) using exported Aether telemetry.

## Weekly Schedule

| Wk | Topic | Simulations & Presets | Readings / Tutorials | Assignment |
|---|---|---|---|---|
| 1 | Orientation & Scientific Computing Workflow | `pendulum` (`classic`, `sensitivity`); tour of HUD, Lab Notebook, pointer controls | [User Guide](user-guide.md), [Teaching Guide](teaching-guide.md) | Lab 1: HUD/CSV logging; sign-in & tool check |
| 2 | Mechanics, Rigid Bodies & Deterministic Chaos | `pendulum` (`near_periodic`, `sensitivity`), `double_pendulum` (`chaotic`, `near_separatrix`), `rigid_body` (`dzhanibekov`, `stable_spin`), `chaos_map` (`logistic_bifurcation`, `period_doubling`, `chaos_windows`), `lorenz` (`lorenz_classic`, `rossler_spiral`) | [mechanics](tutorials-en/mechanics.md) (L1–2), [chaos](tutorials-en/chaos.md) (L1–3); [simulations](simulations.md) §4–5 | [mechanics](exercises-en/mechanics.md) Ex. 1, 2, 7; [chaos](exercises-en/chaos.md) Ex. 1.1, 2.1; Mini-project 1 (energy conservation, `Lyapunov λ`, periodic windows) |
| 3 | Waves, Interference & Fourier Optics | `wave` (`Double Slit`, `Standing Modes`), `fourier_optics` (`Single Slit`, `Double Slit`, `Airy Disk`) | [quantum_waves](tutorials-en/quantum_waves.md) (L1, 3); [simulations](simulations.md) §3 | [waves_optics](exercises-en/waves_optics.md) Ex. 4, 8; Mini-project 2 (λ = c/f scaling, slit-width vs fringe spacing) |
| 4 | Ray Optics, Dispersion & Solitons | `rayoptics` (`convex_lens`, `prism`), `soliton` (`Single Soliton`, `Two-Soliton Collision`) | [fields_optics](tutorials-en/fields_optics.md) (L4) | [waves_optics](exercises-en/waves_optics.md) Ex. 9, 12; Mini-project 2 continued (elastic soliton collision kymograph) |
| 5 | Fluids, Aerodynamics & Thermodynamics | `fluid` (`Karman Vortex Street`), `rayleigh_benard` (`Conduction`, `Onset of Convection`, `Convection Rolls`), `airfoil` (`Flat Plate`, `Cambered Wing`), `heat_engine` (`Carnot`, `Otto`), `shock_tube` (`Sod Shock Tube`) | [fluids](tutorials-en/fluids.md) (L1, 3–5); [simulations](simulations.md) §2 | [fluids_thermo](exercises-en/fluids_thermo.md) Ex. 3, 5, 7, 11; Mini-project 3 (`Re` vs `ω`, `Nu` vs `Ra`, `Cl ≈ 2π sin α`) |
| 6 | Electromagnetism, Field Optics & Plasma | `electrostatic` (`capacitor`, `faraday_cage`), `em_wave` (`Dielectric Slab`, `Impedance Mismatch`), `maxwell_2d` (`Double Slit Interference`, `Dielectric Lens`), `plasma_pic` (`landau`, `two_stream`) | [fields_optics](tutorials-en/fields_optics.md) (L1–3), [quantum_waves](tutorials-en/quantum_waves.md) (L2) | [electromagnetism](exercises-en/electromagnetism.md) Ex. 5, 7, 10, 11; Mini-project 4 (Faraday shielding, reflection coefficient, Landau damping) |
| 7 | Midterm Practical Assessment | Exam A simulations: `pendulum`, `fluid`, `rayleigh_benard`, `ising`, `sandpile`, `fpu_chain` | Review [Sample Exams](sample-exams.md) Exam A and answer key | **Midterm Practical (Exam A format, 90–120 min)**; Mini-project 4 due |
| 8 | Quantum Mechanics & Matter Waves | `quantum` (`Free Packet`, `Barrier Tunneling`, `Resonant Double Barrier`), `hydrogen` (`1s`, `2p`, `3d`), `bloch` (`Bloch Oscillation`, `Wannier-Stark Ladder`), `gpe` (`Vortex Lattice`) | [quantum_waves](tutorials-en/quantum_waves.md) (L5); [simulations](simulations.md) §9 | [quantum](exercises-en/quantum.md) Ex. 1.1, 1.2, 2.1, 2.5; Mini-project 5 (tunneling suppression, `Norm ≈ 1`, `Eₙ = −13.6/n² eV`) |
| 9 | Statistical Physics & Materials | `ising` (`critical`, `paramagnetic`, `wolff_critical`), `molecular_dynamics` (`gas`, `liquid`, `crystal`), `cahn_hilliard` (`spinodal`, `coarsening`), `quasicrystal` (`Five-Fold`, `Diffraction Peaks`) | [materials_stats](tutorials-en/materials_stats.md) (L1–2, 4); [simulations](simulations.md) §10 | [statistical](exercises-en/statistical.md) Ex. 1, 2, 8, 12; Mini-project 6 (`|Magnetization|`, `Cv`, `χ` near `T_c = 2.269`, `g(r)`, coarsening) |
| 10 | Biology, Complex Systems & Slime Mold | `slime_mold` (`Foraging Network`/`foraging_network`, `Maze Shortest Path`/`maze`, `Shuttle Streaming`/`shuttle`, `Habituation & Memory`/`habituation`), `physarum` (`network`, `aggregation`, `swirl`), `boids` (`murmuration`, `split`), `turing` (`spots`, `stripes`) | [slime_mold](tutorials-en/slime_mold.md) (Levels 1–5), [biology_emergence](tutorials-en/biology_emergence.md) (L1–3); [slime-mold](slime-mold.md) | [slime_mold](exercises-en/slime_mold.md) Ex. 4, 5, 11; [biology](exercises-en/biology.md) Ex. 2, 5, 6; Mini-project 7 (maze benchmark, `Flow Reversal`, `Sync Order`) |
| 11 | Astronomy, Relativity & Applied Math | `orbital3d` (`Solar System 3D`, `Trojan Asteroids`), `three_body` (`Figure-Eight Choreography`, `Pythagorean Problem`), `blackhole` (`Einstein Ring`, `Accretion Disk`), `grav_wave` (`Chirp`), `traffic` (`Free Flow`, `Critical Density`, `Traffic Jam`), `celauto` (`Gosper Glider Gun`, `Pulsar`) | [astronomy](tutorials-en/astronomy.md) (L1, 4–5), [mechanics](tutorials-en/mechanics.md) (L5) | [astronomy](exercises-en/astronomy.md) Ex. 2, 9, 11; [applied_math](exercises-en/applied_math.md) Ex. 1, 7; Mini-project 8 (shadow radius vs mass, GW chirp, traffic fundamental diagram) |
| 12 | Special Topics, Capstone Symposium & Final Review | `quantum_walk` (`hadamard_ballistic`, `decoherent`, `grover_coin`), `fpu_chain` (`recurrence`, `beta_chain`, `localized_packet`) | [quantum-walk-vi](quantum-walk-vi.md), [fpu-chain-vi](fpu-chain-vi.md), [glossary](glossary.md), [Sample Exams](sample-exams.md) Exam B | Capstone report & symposium presentation; **Final Exam (Exam B format + comprehensive)** |

**Weekly routine:** read the assigned tutorial and each simulation's *Phenomena & Explanation* panel → run presets and vary **one parameter at a time** → record HUD metrics and save CSV/PNG snapshots to the Lab Notebook → complete assigned exercises (predict before checking) → submit the weekly mini-project and answer checkpoint questions from the [8-week curriculum](curriculum.md).

## Assessment Breakdown

| Component | Weight | Notes |
|---|---|---|
| Weekly exercises & checkpoint quizzes | 15% | Practice sets in `exercises-en/`; short concept checks from weekly checkpoint questions |
| Lab portfolio / mini-projects (Weeks 2–11) | 30% | One-page note per week with goals, presets run, 2–3 HUD metrics backed by CSV/PNG evidence, and physical interpretation |
| Midterm practical exam (Week 7, Exam A format) | 20% | 4 conceptual + 4 applied Aether tasks + 2 advanced questions; 90–120 min |
| Capstone investigation & symposium (Week 12) | 20% | 2–3 page investigation expanding one topic (e.g., `slime_mold`, `lorenz`, `ising`) using exported Aether telemetry, plus 10-minute talk |
| Final exam (Week 12, Exam B format + comprehensive) | 15% | 4 conceptual + 4 applied Aether tasks + 2 advanced questions |

**Grading rubric (per lab/project):** (1) *Pass* — opens correct presets and reads HUD metrics; (2) *Proficient* — varies one parameter and describes trends accurately; (3) *Strong* — connects trends to governing equations and logs consistent data; (4) *Exemplary* — designs controlled comparisons and diagnoses numerical error sources (`dt`, grid resolution, boundaries). Passing requires explaining governing equations, predicting one-parameter trends correctly, and answering checkpoint questions for at least 6 of 8 core units.

## Lab & Computer Requirements

- **Hardware:** Any modern laptop or lab workstation with a WebGL/WebGPU-capable browser (Chrome, Edge, Firefox, or Safari) and at least 8 GB RAM; no installation required because Aether compiles Rust to WebAssembly and runs client-side.
- **Classroom setup:** 2–3 students per workstation rotating **driver** (mouse/keyboard), **recorder** (HUD metrics/notes), and **skeptic** (predictions/error checks); follow the four-step inquiry cycle (Predict → Run 10–20 s → Vary one parameter → Explain).
- **Controls:** Left-click/drag usually interacts physically (drag bobs, splash fluid, paint seeds/charges); right-click is a secondary tool (repel boids/slime mold, cut cloth springs, paint dielectrics in `maxwell_2d`); mouse wheel tunes key parameters or brush radius.
- **Software & exports:** Local or course-hosted Aether build; Lab Notebook for CSV/PNG snapshots. Optional for source inspection: Rust toolchain (`cargo`/`wasm-pack`) and a local browser; the full simulation reference is [simulations.md](simulations.md) and [simulations-extended.md](simulations-extended.md).
- **Recording discipline:** Always log parameter values (`dt`, `ω`, `T`, `F`, `k`, `softening`, `theta`) alongside metrics, because many metrics depend directly on step size, grid resolution, and boundary conditions.

## Academic Integrity & Usage Notes

- **Independent interpretation:** Lab reports, exam answers, and capstone analyses must be written individually even when experiments are run in pairs; shared data collection must be acknowledged.
- **Evidence-based claims:** All reported numbers must come from recorded Aether HUD readings or Lab Notebook exports; fabricated or selectively edited metrics are treated as academic misconduct. Reset between parameter sweeps when required (e.g., `ising` temperature sweeps) and state when a control triggers `reset()`.
- **Cite configurations:** Report simulation ID, preset name, and changed parameters so results are reproducible by the instructor.
- **Model honesty:** Simulations are approximations — note discretization, softening, periodic or reflective boundaries, finite-size effects, and pointer-injected energy when interpreting results. Aether is a teaching and exploration tool, not a validated production solver; do not present its outputs as empirical measurements of real physical systems.
- **Tool use:** Web browsing, calculators, and notes are permitted for exercises; external AI assistance must be disclosed and must not replace your own predictions or analysis.
- **Respect shared workstations:** Do not modify course-hosted build files or other students' Lab Notebook exports.

## Course Materials & Links

- [8-Week Self-Study Curriculum](curriculum.md) · [Teaching Guide & Lesson Plans](teaching-guide.md) · [Simulations Reference](simulations.md) · [Extended Simulations](simulations-extended.md)
- [Topic Tutorials](tutorials-en/README.md) · [Simulation Guides](sims-en/README.md) · [Practice Exercises](exercises-en/README.md) · [Sample Exams & Answer Keys](sample-exams.md)
- [Special Topics: Slime Mold](slime-mold.md) · [FPU Nonlinear Chain](fpu-chain-vi.md) · [Quantum Walk](quantum-walk-vi.md) · [Experiments](experiments.md) · [Glossary](glossary.md) · [User Guide](user-guide.md)
