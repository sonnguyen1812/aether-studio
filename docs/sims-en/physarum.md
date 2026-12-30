# Physarum Slime Mold (`physarum`)

## 1. What You See on Screen

A dark copper-toned canvas showing luminous slime-mold transport networks growing from thousands of microscopic agents. Bright veins and nodes trace where pheromone accumulates, while dim regions fade as the trail decays. Agents move on a wrapping torus, so structures that exit one edge reappear on the opposite side. Left-drag attracts agents and paints food; right-drag repels them.

## 2. Physical & Mathematical Mechanism

A particle-field model of *Physarum polycephalum* on a 160×120 toroidal grid:

```
∂Φ/∂t = D∇²Φ − δΦ + Σ q·δ(x−x_i),  θ' = θ + Δθ·sign(Φ_R − Φ_L)
```

- **Sensing**: Each agent probes three cells at distance `sensor_offset` ahead: front `Φ_F`, front-left `Φ_L` (angle `−sensor_angle`), and front-right `Φ_R` (angle `+sensor_angle`).
- **Steering**: If `Φ_F ≥ Φ_L` and `Φ_F ≥ Φ_R`, continue straight. Otherwise turn `−turn_angle` if `Φ_L > Φ_R`, `+turn_angle` if `Φ_R > Φ_L`, or add random jitter `±0.25·turn_angle` when left and right tie. Pointer steering rotates headings toward (or away from) the cursor within radius `clamp(8√strength, 3, 24)`.
- **Motion & deposit**: Agents advance `(cos θ, sin θ) · move_speed`, wrap modulo grid size, and add `deposit_amount` to their cell (capped at `1e4`).
- **Diffusion & decay**: A 3×3 binomial blur `(4c + 2(N+S+W+E) + (NW+NE+SW+SE)) / 16` is mixed with `diffusion_rate`, then multiplied by `(1 − decay_rate)` and floored at 0.

## 3. Controls & Presets

| Key | UI Label | Range / Step | Default | Meaning |
|---|---|---|---|---|
| `agent_count` | Agents | 200–12000 (step 200) | 4000 | Number of agents; triggers reset |
| `sensor_angle_deg` | Sensor Angle | 5–90 (1°) | 22.5° | Half-angle between front and side sensors |
| `sensor_offset` | Sensor Offset | 2–30 (0.5) | 9.0 cells | Forward probing distance |
| `turn_angle_deg` | Turn Angle | 5–90 (1°) | 30.0° | Steering step per step |
| `move_speed` | Move Speed | 0.1–3.0 (0.1) | 1.0 | Agent step length (cells/step) |
| `deposit_amount` | Deposit | 0.05–5.0 (0.05) | 1.0 | Pheromone added per agent per step |
| `decay_rate` | Decay Rate | 0–0.2 (0.005) | 0.04 | Fractional trail loss per step `δ` |
| `diffusion_rate` | Diffusion | 0–1.0 (0.05) | 0.5 | Blend weight toward blurred trail `D` |

Pointer: left-drag steers nearby agents inward and stamps food (`+2.0/step`, radius `clamp(5√s, 2, 14)`); right-drag repels agents without depositing; wheel adjusts pointer strength (`×1.15` / `×0.85`, range `0.25–4.0`).

**Presets** (each sets all 8 parameters and resets):
- `network`: 4000 agents, `22.5° / 9 / 30° / speed 1.0 / deposit 1.0 / decay 0.04 / diffusion 0.5`; random agents plus four small food blobs form an interconnected vein network.
- `aggregation`: 5000 agents, `18° / 8 / 28° / 0.9 / 1.4 / 0.025 / 0.45`; radial Gaussian cluster (`σ = 22`) around a central blob collapses into a dense aggregate.
- `maze` (alias `maze_solver`): 4500 agents, `35° / 14 / 35° / 0.85 / 1.2 / 0.03 / 0.55`; two strong food sources at `(0.2W, 0.5H)` and `(0.8W, 0.5H)` with horizontally biased agents build a bridge between them.
- `swirl`: 4000 agents, `42° / 11 / 40° / 1.25 / 1.1 / 0.035 / 0.5`; 24 food blobs on a ring of radius `0.32H` with tangentially launched agents produce rotating spirals.
- `two_blobs` (alias `two-blobs`): 4000 agents, `24° / 10 / 30° / 1.0 / 1.2 / 0.04 / 0.5`; two colonies at `(0.25W, 0.5H)` and `(0.75W, 0.5H)` grow, compete, and link.

## 4. Metrics

- **Agents**: Active agent count.
- **Total Trail Mass** (primary): Sum of all positive pheromone values on the grid; rises with deposition and settles when decay balances production.
- **Mean Speed**: Current `move_speed` in cells per step.
- **Heading Entropy**: Normalized Shannon entropy (12 angular bins, `0–1`) of agent headings. Near `1.0` means isotropic random motion; drops as agents align into streams.
- **Steps**: Simulation steps since reset.

## 5. Guided Experiments

1. **Network vs. collapse**: Start from `network` and compare with `aggregation` at the same `agent_count = 4000`. Watch Heading Entropy and Total Trail Mass: why does `aggregation` align all headings faster?
2. **Decay and diffusion tuning**: In `network`, set `decay_rate = 0.0` and `diffusion_rate = 1.0` — does the network blur into a uniform haze? Now try `decay_rate = 0.15` and `diffusion_rate = 0.05`: what happens to vein sharpness and Total Trail Mass?
3. **Interactive bridging**: Apply `maze`, let two clusters form for ~100 steps, then hold left-drag midway between them for 20 steps and release. Does the food stamp create a permanent bridge or does it decay away once you stop painting?

## 6. Model Limitations

- Pure 2D toroidal domain: no physical walls or obstacle masks; patterns wrap across edges, and `maze` is a two-source bridging setup rather than a true obstacle maze.
- Agents interact only through a scalar chemoattractant field capped at `1e4` per cell; there is no body exclusion, fluid drag, or multi-species signaling.
- Heading entropy uses only 12 coarse angle bins and measures agent direction, not structural connectivity.
- `diffusion_rate` uses a single 3×3 binomial stencil regardless of value, and parameter changes apply immediately without resetting except `agent_count`.
