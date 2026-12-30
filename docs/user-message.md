# Welcome to Aether

Aether is a computational physics and chaos studio — a browser playground with **89 real-time simulations** running on a pure, zero-dependency Rust engine compiled to WebAssembly. From gravity and fluids to quantum wave packets, fractals, and living slime mold, every simulation is interactive, deterministic, and backed by real equations.

## What you can do

- **Explore 89 simulations** across gravity, fluids, waves, chaos, patterns, quantum, electromagnetism, plasma, statistical physics, mechanics, biology, optics, geophysics, and more.
- **Play with real physics live** — drag on the canvas to poke a double pendulum, paint reaction-diffusion patterns, seed crystal growth, or stamp food for slime mold.
- **Learn while you watch** — live metrics, telemetry plots, a phenomenon explanation panel, and curated preset scenes show what is happening and why.
- **Keep and share your work** — export PNG and CSV, save snapshots in the Lab Notebook, copy a share link, and use the command palette (`Ctrl+K`) to jump anywhere.
- **Work in English or Vietnamese** — press `L` to switch language, or toggle between the dark instrument theme and the Archive Paper light theme.

## Three steps to start

1. **Serve the studio** from the repository root (a prebuilt WASM engine is already checked in):

   ```powershell
   cargo build --release -p aether-server
   .\target\release\aether-server.exe 4173 web
   ```

   Open `http://127.0.0.1:4173/` in a modern browser. (Don't open `web/index.html` via `file://`.)

2. **Press `L`** to switch the interface to English if it starts in Vietnamese, then press `Space` to run the current simulation.

3. **Find a simulation** — pick one from the left rail, or press `Ctrl+K` and type a name like "double pendulum" or "slime mold". Open **Phenomenon & Explanation** in the right rail to read what you're seeing.

## New and worth a look

- **Slime mold (`slime_mold`)** under **Biology** — a Physarum polycephalum plasmodium with four behavior modes: **Foraging Network**, **Maze Shortest Path**, **Shuttle Streaming**, and **Memory**. Left-drag stamps food, right-drag stamps repellent.
- **New simulations** across the catalog — including Rayleigh–Taylor instability, 3D Ising, 2D Maxwell FDTD, spin waves, FPU chain, relativistic precession, Izhikevich spiking network, and more.
- **Studio upgrades** — metric history chart with CSV export, command palette (`Ctrl+K`), share links, bilingual EN/VI interface, Archive Paper light theme, offline PWA caching, and the Lab Notebook.

## Help and documentation

- **New here?** Start with the [Quickstart](quickstart.md) or the [Guided Tour](guided-tour.md).
- **Slime mold deep dive:** [Slime mold reference](slime-mold.md), [Lab worksheets](slime-mold-lab.md), and [FAQ](slime-mold-faq.md).
- **Learn by topic:** [Tutorials](tutorials-en/) and [Exercises](exercises-en/).
- **Every control and shortcut:** [User Guide](user-guide.md) · [FAQ](faq.md) · [Vietnamese guide](huong-dan-vi.md).
- **Simulation catalog and CLI:** [README](../README.md) · [Simulation reference](simulations.md) · [Change log](../CHANGELOG.md).
- **Need to rebuild the engine?** See [Installation](installation.md).

## Dive in

Pick a preset, drag on the canvas, and break something — every simulation resets cleanly with `R`. Press `?` at any time for the shortcut overlay, and see where a single click can take you.
