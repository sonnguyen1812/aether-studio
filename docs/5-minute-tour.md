# Aether 5-Minute Tour

Get from a fresh checkout to a running simulation, reading live physics, and sharing results in five minutes.

## 1. Serve the Studio

From the repository root (a prebuilt `web/aether_core.wasm` is already checked in):

```powershell
cargo build --release -p aether-server
.\target\release\aether-server.exe 4173 web
```

If the release binary is already built, just run `.\target\release\aether-server.exe` — it defaults to port `4173` and web root `web`.

## 2. Open in Your Browser

Visit `http://127.0.0.1:4173/` in a modern browser. Any static server pointed at `web/` works if it sends `.wasm` as `application/wasm`. Do **not** open `web/index.html` via `file://` — ES modules and `WebAssembly.instantiate` require HTTP.

## 3. Pick a Simulation

Choose `double_pendulum` (*Double Pendulum Chaos*, under **Mechanics**) from the left rail or top dropdown, or press `Ctrl+K` / `Cmd+K` and type "double pendulum". Press `Space` to play and watch the fading trail of the lower bob.

## 4. Toggle the Language

The UI starts in Vietnamese. Press `L` or click **EN** in the top bar to switch to English; press `L` again to return to `VI`. Your choice is saved in `localStorage`.

## 5. Read the Explanation

In the right rail, scroll to **Phenomenon & Explanation** ("Hiện tượng & Giải thích"). It explains the physics on screen and updates automatically whenever you change simulations or language.

## 6. Change Presets and Parameters

Click **Chaotic** then **Small Oscillation** in the right rail (or cycle with `[` / `]`). Each preset resets plot history. Drag sliders under **Parameters** (such as **Trail Length** and **Damping**) to update the simulation live. Drag on the canvas to inject an angular impulse; right-click injects the opposite impulse. Keys: `R` reset, `.` step one frame, `F` fullscreen, `?` shortcuts.

## 7. Read the Charts

Live metric pills beneath the canvas show **Energy**, **Lyapunov Estimate**, and **Max Angle**. In the right rail, **Metric history** plots the primary metric over up to 300 samples in real time alongside **Telemetry**.

## 8. Share and Export

Click **Share link** ("Chia sẻ liên kết") in the top bar — or **Copy URL** in the Export panel — to copy a deep link (`?sim=...&preset=...&lang=...`); the URL hash also updates live with your parameters. From the right rail, export **Metric history → Export CSV** (`metric-history-<sim>.csv`, columns `step,metric,value`), **Export → Export PNG** (`aether-<sim>.png`), or **Export → Export CSV** (`aether-<sim>-telemetry.csv`). Use **Export State / Import State (JSON)** to save or restore full simulation state.

## Keep Exploring

- **Quickstart**: [quickstart.md](quickstart.md)
- **Guided tour**: [guided-tour.md](guided-tour.md) — 12 representative simulations
- **Full reference**: [user-guide.md](user-guide.md) — every control, shortcut, and export format
