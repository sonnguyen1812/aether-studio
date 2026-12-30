# Heat Engine

**Category:** Thermodynamics · **Default colormap:** inferno

## What You See on Screen
The canvas shows a live thermodynamic engine dashboard with two coupled views:

- **Left:** a piston–cylinder schematic containing `Molecules` dots drifting in the gas chamber. Dot colour tracks gas temperature between `T_cold` (cool blue-grey) and `T_hot` (hot red-orange). A movable piston face compresses and expands the gas each stroke, while the bottom (red) hot reservoir and top (blue) cold reservoir show red or blue heat-transfer markers during isothermal/isochoric heat exchange.
- **Right:** a real-time **PV diagram** (`P` vs. `V`) tracing the closed cycle. The path already completed in the current cycle is highlighted in gold, the remaining path in teal, and a bright dot marks the instantaneous state `(V, P)`.

Dragging horizontally on the cylinder scrubs the engine's cycle phase directly to the nearest volume state.

## Physical and Mathematical Mechanism
The simulation models an ideal gas (`γ = 1.4`, `c_v = 2.5`, `c_p = 3.5`) executing a four-stroke cyclic process over normalized volume `V ∈ [1, r]`, where `r` is the compression ratio:

```
W = Q_in − Q_out,   η = W / Q_in
```

Effective temperatures are `T_c = clamp(t_cold, 50, 1190)` and `T_h = max(t_hot, T_c + 20)`. Each mode maps cycle phase `φ ∈ [0, 1)` (four quarters `st = 0..3`) to `(V, T)` and ideal pressure `P = T / V`:

- **Carnot (`mode 0`):** isothermal expansion at `T_H` (`V: 1→r`), isentropic expansion (`T: T_H→T_c`), isothermal compression at `T_c`, isentropic compression back to `T_H`. `Q_in = T_H·ln r`, `W = Q_in(1 − T_c/T_H)`, achieving `η = 1 − T_c/T_H`.
- **Stirling (`mode 1`):** isothermal expansion at `T_H`, isochoric cooling at `V = r`, isothermal compression at `T_c`, isochoric heating at `V = 1`; uses the same ideal efficiency expression `η = 1 − T_c/T_H`.
- **Otto (`mode 2`):** isentropic compression (`T_c → T₂ = T_c·r^(γ−1)`), isochoric heating (`T₂ → T₃ = max(T_H, T₂+5)`), isentropic expansion to `T₄`, isochoric cooling. `Q_in = c_v(T₃ − T₂)`.
- **Diesel (`mode 3`):** isentropic compression, isobaric heating (`V: 1→v_c = min(T₃/T₂, r)`, `T = T₂·V`), isentropic expansion, isochoric cooling. `Q_in = c_p(T₃ − T₂)`.
- **Rankine (`mode 4`, simplified):** `V = 1` heating `T_c→T_H`, expansion `T = T_H·V^(−0.25)`, isothermal return at `T_c`. Uses an approximate cycle formula `Q_in = T_H(1 + 0.5(r−1))`, `W = 0.75·Q_in·(1 − T_c/T_H)`.

Each frame advances phase by `dφ = clamp(dt, 0, 0.1) · speed · time_scale · (0.25 + 0.5·load)` and accumulates `work`, `heat_in`, and `heat_out` weighted by `dφ`.

## Controls
| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `t_hot` | Hot | 300 – 1200 K, step 10 | 600 K | Hot reservoir temperature `T_H` |
| `t_cold` | Cold | 100 – 500 K, step 10 | 300 K | Cold reservoir temperature `T_c` |
| `compression_ratio` | Compression (`r`) | 2.0 – 12.0, step 0.1 | 6.0 | Volume ratio `V_max/V_min` |
| `load` | Load | 0.0 – 1.0, step 0.05 | 0.5 | Scales cycle speed via `0.25 + 0.5·load` |
| `speed` | Speed | 0.1 – 3.0, step 0.1 | 1.0 | Engine cycle speed multiplier |
| `molecule_count` | Molecules | 10 – 120, step 1 | 48 | Number of rendered gas particles |
| `time_scale` | Time Scale | 0.1 – 4.0, step 0.1 | 1.0 | Global speed multiplier |
| `seed` | Seed | 1 – 9999, step 1 | 42 | Seeds initial molecule positions/velocities |

### Presets
- **`carnot` — Carnot** (`T_H=600 K, T_c=300 K, r=6`): ideal `η = 50%` two-isotherm cycle.
- **`stirling` — Stirling** (`T_H=700 K, T_c=300 K, r=4`): ideal `η ≈ 57.1%` with isochoric legs.
- **`otto` — Otto** (`T_H=900 K, T_c=300 K, r=8`): spark-ignition style constant-volume heat addition.
- **`diesel` — Diesel** (`T_H=1000 K, T_c=300 K, r=10`): constant-pressure heat addition with cutoff ratio `v_c`.
- **`rankine` — Rankine** (`T_H=800 K, T_c=300 K, r=5`): simplified steam-cycle analogue.

## Metrics and How to Read Them
- **Efficiency (primary):** `η = (Work / Heat In) × 100%`, accumulated since the last reset. For Carnot it converges to `1 − T_c/T_H`.
- **Work Output (J):** cumulative net work `∮P dV` produced over all elapsed cycles.
- **Heat In (J) / Heat Out (J):** cumulative heat absorbed from the hot reservoir and rejected to the cold reservoir.
- **Temperature (K):** instantaneous gas temperature `T(φ)` for the current piston phase.
- **Steps:** number of simulation frames elapsed.

## Guided Experiments
1. **Carnot bound.** Load `carnot` (`T_H=600 K, T_c=300 K`) and let it run through at least one full cycle; verify `Efficiency` approaches `50.0%`. Raise `t_hot` to `900 K` and `t_cold` to `200 K` (wait a cycle or reset). *Question: does `η` follow `1 − T_c/T_H` and why does raising `r` not change ideal Carnot efficiency?*
2. **Compression ratio in Otto vs. Diesel.** Load `otto` and record `Efficiency` after a cycle. Change `compression_ratio` from `8.0` to `4.0`. Then load `diesel` and compare `Efficiency` and `Heat In` against `otto` at similar `T_H`. *Question: why does Otto efficiency depend on `r^(γ−1)` while Diesel also depends on the cutoff volume `v_c`?*
3. **Scrub the PV loop.** Load `stirling`, pause or lower `load = 0.0`, and drag horizontally across the cylinder. Watch the piston, molecule density, temperature colour, and PV marker move in sync. *Question: during which two strokes is the gas temperature constant, and when does heat enter or leave?*

## Model Limitations
- The gas state follows closed-form ideal-gas kinematics `(V, T, P = T/V)`; the drifting molecules are illustrative and do not collide with or drive the piston dynamically.
- `Rankine` is a simplified placeholder cycle (`W = 0.75·Q_in·(1−T_c/T_H)`) without steam tables, phase change, or a pump.
- `Stirling` omits regenerator heat recovery and uses the ideal Carnot efficiency formula.
- `Efficiency` accumulates from reset over time; changing temperatures or compression ratio mid-cycle mixes old and new cycle metrics until the next reset.
