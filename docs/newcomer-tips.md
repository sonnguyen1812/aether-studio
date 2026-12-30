# Aether Newcomer Tips

Ten practical habits for your first session in the Aether computational physics studio.

1. **Serve the studio over HTTP, never `file://`.** From the repo root, run `.\target\release\aether-server.exe 4173 web` and open `http://127.0.0.1:4173/`. A prebuilt `web/aether_core.wasm` is checked in, and opening `web/index.html` directly blocks ES modules and WebAssembly loading.

2. **Switch to English right away if you prefer (`L`).** Aether defaults to Vietnamese (`vi`). Press `L` (or click the top-bar `EN` button, or add `?lang=en`) to toggle languages; your choice is saved in `localStorage`.

3. **Use `Ctrl+K` / `Cmd+K` to jump anywhere.** The command palette searches all 89 simulations by name, category, ID, or description and runs quick actions like toggle theme, reset, copy share link, and play/pause. Navigate with `↑`/`↓`, run with `Enter`, and close with `Esc`.

4. **Memorize the core transport keys.** `Space` plays or pauses, `R` resets cleanly, `.` advances a single 1/60 s step, `F` toggles stage fullscreen, `/` focuses the simulation search box, and `?` opens the shortcut overlay.

5. **Drag directly on the canvas — and try right-click.** Pointer drags poke pendulums, paint fields, or seed particles. Left and right buttons often do opposite things (for example, `slime_mold`: left-drag stamps food, right-drag stamps repellent; `epidemic`: left infect, right isolate).

6. **Start from a preset before tweaking sliders.** Curated presets in the right rail (or `[` / `]`) give sensible scenes and reset plot history. Moving any slider clears the active preset highlight, so pick a preset first, then tune parameters.

7. **Expect a few controls to reset the simulation.** Changing `behavior_mode`, `agents`, or `seed` restarts the run instead of mutating it in place. Also note that heavy field solvers use fixed internal grids (such as `160×120` for `slime_mold`), so resizing the window does not increase grid resolution.

8. **Read "Phenomenon & Explanation" while watching telemetry.** The right rail explains the physics and displays live metric pills, telemetry, and a Metric history chart (up to 300 samples). The history chart clears on simulation switch, preset change, or reset until fresh samples arrive.

9. **Pause or shrink the stage if FPS drops.** Watch the top-bar FPS badge; on heavy sims (`seismic`, `wave`, `blackhole`, `raymarch3d`, or high-agent `slime_mold`), lower substep/particle controls first. Display-sized solvers (`seismic`, `wave`, `erosion`, `chladni`) scale directly with canvas size, so exiting fullscreen (`F`) helps.

10. **Capture findings with the Notebook and clear stale WASM cache after edits.** Save/restore up to 40 snapshots in the Lab Notebook, export PNG/CSV/State JSON, or copy a live share link. If you rebuild Rust code and see old behavior in the browser, run `tools/build-wasm.ps1` and bump `CACHE` in `web/sw.js` (or clear site data in DevTools).
