# Aether Quickstart — 5 Minutes to Your First Discovery

Get the browser studio running, explore the double pendulum, and learn the tools you will use in every simulation.

## 1. Serve the Studio

A prebuilt `web/aether_core.wasm` is checked in, so you can launch immediately from the repository root:

```powershell
cargo build --release -p aether-server
.\target\release\aether-server.exe 4173 web
```

(If the release binary exists, just run `.\target\release\aether-server.exe 4173 web` — the defaults are already port `4173` and web root `web`.)

Open `http://127.0.0.1:4173/` in a modern browser. Any static server pointed at `web/` works too, as long as it sends `.wasm` as `application/wasm`. Do **not** open `web/index.html` via `file://` — ES modules and `WebAssembly.instantiate` require HTTP. See [installation.md](installation.md) if you also need to rebuild the WASM engine.

## 2. Switch to English (if needed)

The interface defaults to Vietnamese. Press `L` (or click the `EN` button in the top bar) to switch to English; `L` again switches back to `VI`. Your choice is remembered in `localStorage`.

## 3. Open the Double Pendulum

Find `double_pendulum` (*Double Pendulum Chaos*, under **Mechanics**) in the left rail — or use the top dropdown, or press `Ctrl+K` / `Cmd+K` and type "double pendulum". Press `Space` to play and watch the fading trail of the lower bob.

## 4. Read the Phenomenon Explanation

In the right rail, scroll to **Phenomenon & Explanation** ("Hiện tượng & Giải thích"). It explains the physics you are seeing and updates automatically whenever you switch simulations or language.

## 5. Change Presets and Controls

- **Presets**: click a preset in the right rail (for example **Chaotic**, then **Small Oscillation**), or cycle with `[` / `]`. Each preset resets the plot history.
- **Parameters**: drag sliders under **Parameters** to change **Trail Length**, **Damping**, etc. — the simulation updates live.
- Drag on the canvas to inject an angular impulse (right-click injects the opposite impulse).
- Transport keys: `R` reset, `.` step one frame, `F` fullscreen, `?` shortcuts overlay.

## 6. Watch the Metric History Chart

Beneath the canvas, live metric pills show **Energy**, **Lyapunov Estimate**, and **Max Angle**. In the right rail, the **Metric history** panel plots the primary metric over up to 300 samples in real time, alongside the **Telemetry** plot and metrics table.

## 7. Export CSV and PNG

From the right rail:

- **Metric history → Export CSV** downloads `metric-history-<sim>.csv` (columns `step,metric,value`).
- **Export → Export PNG** downloads `aether-<sim>.png` of the current canvas frame.
- **Export → Export CSV** downloads `aether-<sim>-telemetry.csv` for the telemetry plot history.

**Export State / Import State (JSON)** saves and restores the simulation, preset, colormap, seed, parameters, and notebook.

## 8. Share a Link

Click **Share link** ("Chia sẻ liên kết") in the top bar — or **Copy URL** in the Export panel — to copy a deep link (`?sim=...&preset=...&lang=...`) to your clipboard. The URL hash also updates live with your parameters, so you can copy the address bar directly.

## 9. Use the Command Palette

Press `Ctrl+K` (or `Cmd+K` on macOS), or click the **Command** / **Lệnh** button in the top bar, and type to search every simulation or quick action (toggle language, reset, copy share link, toggle theme, open help, play/pause). Navigate with `↑` / `↓`, run with `Enter`, close with `Esc`.

## Next Steps

- **Guided tour**: [guided-tour.md](guided-tour.md) — 12 representative simulations, each a 2–5 minute interaction.
- **Tutorials**: [tutorials-en/](tutorials-en/) — topic-by-topic walkthroughs (astronomy, chaos, fluids, quantum, and more).
- **Exercises**: [exercises-en/](exercises-en/) — hands-on challenges to test your understanding.
- **Slime mold**: open `slime_mold` under **Biology** and try **Foraging Network**, **Maze Shortest Path**, and **Shuttle Streaming**; left-drag stamps food, right-drag stamps repellent. See [slime-mold.md](slime-mold.md) and [slime-mold-lab.md](slime-mold-lab.md).
- **Full reference**: [user-guide.md](user-guide.md) for every control, shortcut, and export format, and [README.md](../README.md) for the simulation catalog and CLI.
