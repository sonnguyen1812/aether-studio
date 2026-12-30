# Aether User Guide

## Opening the Studio
1. Start the server:
   ```powershell
   .\target\release\aether-server.exe 4173 web
   ```
2. Open `http://127.0.0.1:4173/` in a modern browser.
3. After the first load, the offline service worker (`web/sw.js`) caches the studio assets so it can reopen without a network connection.

## Interface
- **Header**: simulation selector, category label, favorite star toggle, mobile panel toggles (`Simulations` / `Controls`), live FPS badge, live Delify credit badge (`$ remaining · hours left`), theme toggle (dark / paper), and transport buttons (step, play/pause, reset, fullscreen).
- **Left rail**: search filter (`Filter simulations…`), `Recent` group, `Favorites` group, and 53+ simulations grouped by discipline/category.
- **Center stage**: interactive simulation canvas. Use mouse drag/wheel for interaction (e.g., drag-rotate Lorenz, pan/zoom fractal, paint reaction-diffusion, inject wave pulses, push fluid/boids/cloth).
- **Bottom strip**: governing equation and live metrics readout.
- **Right rail**:
  - **Presets**: saved starting points plus `Next Preset` to cycle through them (`[` / `]`).
  - **Parameters**: live sliders, toggles, and selects.
  - **Palette**: field colormap selector (Viridis, Inferno, Plasma, Magma, Turbo, Coolwarm, Ocean, Fire, Neon, Copper, Cyanotype, Grayscale).
  - **Telemetry**: live metric history plot, current metrics table, and `Copy Metrics` button to copy the current metrics as CSV to the clipboard.
  - **Export**: `Export PNG` (current frame), `Export CSV` (telemetry history), `Record` (capture telemetry samples every 200 ms; click again to stop and download a CSV recording), `Copy URL` (shareable link with simulation, preset, colormap, and parameter overrides), `Randomize Seed`, `Randomize Params`, and `Next Preset`.
  - **Lab Notebook**: save, restore, delete, clear, and export JSON snapshots of the current simulation, parameters, colormap, recent plot tail, and metrics (up to 40 snapshots stored locally).
  - **Description**: physical model summary for the active simulation.

## Help Overlay
Press `?` (or click `Close` / press `Esc` / click outside the dialog) to open or dismiss the in-app help overlay listing shortcuts, controls, and the active physics note.

## Keyboard Shortcuts
- `Space`: Play / Pause
- `R`: Reset simulation
- `.`: Single step
- `F`: Toggle fullscreen on canvas
- `T`: Toggle dark / paper theme (persisted in localStorage)
- `S`: Toggle favorite for the active simulation
- `1`–`9`: Select simulation by list position
- `[` / `]`: Previous / next preset
- `?`: Open or close help overlay
- `Esc`: Close help overlay

## CLI & Headless Use
```powershell
# List registered simulations
.\target\release\aether-cli.exe list

# Run a simulation headless
.\target\release\aether-cli.exe run nbody 120 galaxy_collision

# Run benchmarks across all simulations
.\target\release\aether-cli.exe bench 60

# Export a field simulation frame to PPM
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
```
