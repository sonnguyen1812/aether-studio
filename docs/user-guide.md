# Aether User Guide

## Opening the Studio
1. Start the server:
   ```powershell
   .\target\release\aether-server.exe 4173 web
   ```
2. Open `http://127.0.0.1:4173/` in a modern browser.

## Interface
- **Header**: simulation selector, category label, live Delify credit badge (`$ remaining · hours left`), and transport buttons (step, play/pause, reset, fullscreen).
- **Left rail**: disciplines and simulations, grouped by category.
- **Center stage**: interactive simulation canvas. Use mouse drag/wheel for interaction (e.g., drag-rotate Lorenz, pan/zoom fractal, paint reaction-diffusion, inject wave pulses, push fluid/boids/cloth).
- **Bottom strip**: governing equation and live metrics readout.
- **Right rail**: presets, parameter sliders/toggles/selects, colormap selector, live telemetry plot and metrics table, and simulation description.

## Keyboard Shortcuts
- `Space`: Play / Pause
- `R`: Reset simulation
- `.`: Single step
- `F`: Toggle fullscreen on canvas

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
