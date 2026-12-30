# Heat Flow (`heat_flow`)

## What You See on Screen

A 2D temperature map on an `n × n` grid (`64 × 64` or `96 × 96`) rendered with the `inferno` colormap and auto-scaled to the active field's `[min, max]` range. Depending on **View Mode**, the canvas shows temperature `T(x,y)`, the conductivity map `k(x,y)`, or heat-flux magnitude `k · |∇T|`. Clicking or dragging on the canvas paints heat (`+8`) or cools (`-8`) in a circular brush; holding the secondary button cools instead.

## Physical and Mathematical Mechanism

The simulation solves a 2D heterogeneous heat-diffusion equation with volumetric sources and Dirichlet sinks:

- Governing equation: `dT/dt = div(k(x,y) ∇T) + S(x,y)`, discretized on a uniform `n × n` grid using arithmetic face conductivities `0.5 · (k_i + k_j) · diffusivity`:
  `ΔT_i = h · [0.5(k_i + k_x⁺)(T_x⁺ - T_i) - 0.5(k_i + k_x⁻)(T_i - T_x⁻) + 0.5(k_i + k_y⁺)(T_y⁺ - T_i) - 0.5(k_i + k_y⁻)(T_i - T_y⁻) + S_i · source_strength]`.
- Boundaries: zero-gradient (no-flux) Neumann boundaries; missing edge neighbors fall back to the cell itself.
- Time integration and substepping: effective step `dt_eff = clamp(dt · time_scale, 1e-4, 0.1)`, split into `sub = clamp(ceil(dt_eff / (0.2 / max(max_k · diffusivity, 0.05))), 1, 12)` explicit substeps `h = dt_eff / sub`, where `max_k = max(k_map) · conductivity`.
- Clamping and sinks: after each substep, temperature is clamped to `[-40, 150]`. Active sink disks overwrite `T = sink_temp`; `composite_wall` fixes left (`x/n < 0.12`) to `22.0` and right (`x/n > 0.88`) to `sink_temp`.
- Moving source: in `moving_source`, the source center follows `t = 1.4 · time`, `src_x = 0.5 + 0.32 cos(t)`, `src_y = 0.5 + 0.28 sin(1.7 t)`, injecting `h · source_strength · 4.0` within radius `0.045`.
- Flux view: `k_map · sqrt(gx² + gy²)` using central differences for `gx, gy` and clamping edges.

## Controls and Presets

| Key | Label | Type / Range | Step | Default |
|---|---|---|---|---|
| `conductivity` | Conductivity | range `0.05 .. 4.0` | `0.05` | `1.0` |
| `diffusivity` | Diffusivity | range `0.05 .. 4.0` | `0.05` | `1.0` |
| `source_strength` | Source Strength | range `0.0 .. 20.0` | `0.5` | `6.0` |
| `sink_temp` | Sink Temp | range `-20.0 .. 40.0` | `1.0` | `0.0` |
| `view_mode` | View Mode | `temperature` (Temperature), `conductivity` (Conductivity), `flux` (Heat Flux) | — | `temperature` |
| `time_scale` | Time Scale | range `0.1 .. 4.0` | `0.1` | `1.0` |
| `resolution` | Resolution | `64` (64 × 64), `96` (96 × 96) | — | `64` |
| `seed` | Seed | range `1 .. 9999` | `1` | `42` |

Changing `resolution` rebuilds the active preset at the new grid size. The pointer brush has radius `max(n/12, 2)` cells, adds `+8.0` on normal paint and `-8.0` when `buttons & 2 != 0`, clamping cells to `[-40, 120]`.

| Preset ID | Name | Initial Setup |
|---|---|---|
| `uniform_rod` | Uniform Rod | Uniform `k = conductivity`; horizontal hot strip `T = 25` at `y = 0.5`, `x ∈ [0.375, 0.625]`; background `sink_temp`; no sink |
| `composite_wall` | Composite Wall | Three vertical slabs `k = 0.25, 2.5, 0.7` (× `conductivity`) at `x/n < 0.33`, `< 0.66`, rest; left wall `T = 22`, right wall `T = sink_temp` |
| `heat_sink` | Heat Sink | High-conductivity disk (`4.0 × conductivity`, radius `0.14`) at `(0.75, 0.5)`; hot cell `18.0` at `(0.2, 0.2)`; point source at `(0.15, 0.2)`; Dirichlet sink radius `0.12` at `(0.75, 0.5)` |
| `moving_source` | Moving Source | Lissajous moving source starting at `(0.25, 0.5)` with no sink |
| `cold_spot` | Cold Spot | Background `T = 18.0`; circular Dirichlet sink at `(0.5, 0.5)` radius `0.15` held at `sink_temp` |

## Metrics

- **Mean Temp**: spatial average of `T` across all `n²` cells.
- **Max Temp**: maximum cell temperature.
- **Min Temp**: minimum cell temperature.
- **Gradient Energy**: `Σ [(T_{x+1,y} - T_{x,y})² + (T_{x,y+1} - T_{x,y})²]` over forward neighbors; falls as heat spreads and rises near sharp sources or walls.
- **Steps**: number of outer `step()` calls.

## Guided Experiments

1. **Diffusion without sources.** Load `uniform_rod`, set `source_strength = 0.0` (no sink circle exists in this preset), and run 60–100 steps. Watch `Max Temp` fall and `Gradient Energy` decrease while `Mean Temp` stays near its initial value.
2. **Thermal resistance in a layered wall.** Load `composite_wall` and toggle `view_mode` between `temperature`, `conductivity`, and `flux`. Compare the temperature drop across the low-`k` slab (`0.25`), high-`k` slab (`2.5`), and right slab (`0.7`). Which slab carries the steepest gradient, and why is the heat-flux band roughly uniform across interfaces?
3. **Moving source and time scale.** Load `moving_source`, increase `source_strength` to `12.0`, and switch between `temperature` and `flux`. Track the periodic Lissajous hotspot and check how `time_scale` changes the orbit rate versus diffusion smoothing.

## Model Limitations

- 2D scalar isotropic diffusion only; no advection, radiation, phase transitions, or anisotropic `k(x,y)` tensors.
- Sinks and fixed walls are hard Dirichlet overwrites applied every substep; temperatures are clamped to `[-40, 150]` and brush strokes to `[-40, 120]`.
- `conductivity` scales `k_map` when a preset is built, whereas `diffusivity` scales the flux during stepping; changing `conductivity` without rebuilding a preset does not rescale `k_map` in the flux term.
- Boundaries are no-flux (heat stays inside the box), and `seed` is stored but unused.
