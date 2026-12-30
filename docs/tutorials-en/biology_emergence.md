# Biology & Self-Organization: Emergent Patterns in Aether

## 1. Introduction & Learning Goals

A slime mold has no brain, a boid follows only three steering rules, and a chemical wave obeys two coupled equations—yet each produces ordered structures: vein networks, murmurations, spots, stripes, and spiral waves. In this tutorial you will run eleven Aether simulations across biology, chemistry, and complex systems, tune their controls, and connect local rules to emergent patterns.

By the end you will be able to:
- Explain how chemotaxis, trail reinforcement, and decay produce vein networks in `slime_mold` and `physarum`.
- Trigger and measure a flocking order transition with separation, alignment, and cohesion in `boids`.
- Grow Turing patterns and excitable waves in `turing`, `reaction`, and `bz_reaction`.
- Study spatial contagion, dendritic crystal growth, and wildfire spread in `epidemic`, `crystal_growth`, and `wildfire`.
- Explore discrete rule-based emergence in `celauto` and `falling_sand`.
- Read the **Phenomenon & Explanation** panel and use live metrics to test hypotheses.

## 2. Setup & English/Vietnamese UI

1. Open Aether in a browser and choose a simulation from the top-bar selector or the left rail (search by name or id, e.g. `slime_mold`).
2. Use the **EN / VI** toggle in the top bar to switch between English and Vietnamese. Panel titles, presets, controls, and explanations update with the language.
3. On the right rail, load a starting point under **Presets** (*Cấu hình mẫu*), then adjust **Parameters** (*Tham số*). Press **Space** to play/pause, `.` to single-step, **R** to reset, and `[` / `]` to cycle presets. The governing equation appears under the canvas.
4. The **Phenomenon & Explanation** panel (*Hiện tượng & Giải thích*) displays the selected simulation's physical model and equation. The **Telemetry** panel (*Đo lường*) plots the primary metric and lists live values.
5. **Pointer basics:** left-drag usually injects, feeds, or paints; right-drag usually repels, isolates, draws barriers, or erases; the mouse wheel changes brush radius, pointer strength, wind direction, or speed depending on the simulation.

## 3. Step-by-Step Guided Tutorials

### Exercise 1 — Chemotaxis & Adaptive Transport (`slime_mold`, `physarum`)

1. Select `slime_mold` and load the `chemotaxis` ("Chemotaxis & Aversion") preset. Defaults: 3500 agents, sensor angle 22.5°, sensor offset 9 cells, turn angle 45°, trail decay 0.04, diffusion 0.35.
2. **Observe:** three food patches surround a vertical repellent strip. `Food Reached` climbs and `Active Veins` grows as trails bridge the patches. Left-drag stamps food; right-drag stamps repellent.
3. Switch to the `maze` ("Maze Shortest Path") preset. Watch `Active Veins` drop and `Path Length` converge as dead-end loops are pruned. Raise `flow_gamma` from 1.8 to 2.4 and `mortality` from 0.35 to 0.6: tube pruning accelerates.
4. Try `shuttle` ("Shuttle Streaming") and watch `Flow Reversal` alternate sign while `Sync Order` rises. Try `habituation` ("Habituation & Memory"), lower `stimulus_period` from 30 to 15, and track `Habituation` and `Anticipation`.
5. Compare `physarum` presets `network` (4000 agents) and `two_blobs`: `Heading Entropy` falls as trails condense into a shared network, while `Total Trail Mass` grows. In `swirl` (sensor angle 42°, turn angle 40°, move speed 1.25), trails form rotating lanes. Left-drag feeds; right-drag repels; the wheel changes pointer strength.
6. **Mechanism:** Physarum agents sense trail at forward and ±`sensor_angle_deg`, steer toward the strongest side, and deposit pheromone that diffuses and decays. The maze solver uses Tero–Nakagaki adaptive conductance, `dD/dt = |Q|^γ − μD`, with Kirchhoff pressure flow `Q = (D/L)Δp`.
7. **Question:** Why does a larger `flow_gamma` prune dead-end loops faster in `maze`, and how does the shared trail field give individual agents collective memory in `chemotaxis`?

### Exercise 2 — Flocking & Local Steering (`boids`)

1. Select `boids` and load `murmuration` (300 boids, separation 1.4, alignment 1.5, cohesion 1.0, vision radius 75 px, max speed 150 px/s, trail length 10). Watch `Order φ`.
2. Set `count` to 200, `separation` to 0.0, `cohesion` to 0.0, `alignment` to 2.0, and `vision_radius` to 140 px. `Order φ` climbs from disordered toward > 0.75. Lower `vision_radius` to 40 px and watch order drop; `Avg Neighbors` explains why.
3. Load `vortex` (240 boids, vision 90 px) and `swarm` (200 boids, alignment 0.7, cohesion 1.6, vision 55 px). Compare the trail patterns with `Order φ`.
4. Load `predator`: it starts with an active 180 px repeller at the center. Left-drag attracts, right-drag repels, and the wheel adjusts strength. Toggle `wrap` off to compare toroidal wrapping with boundary steering.
5. **Mechanism:** each boid sums weighted velocity-error forces for separation (within `max(0.45·vision, 12) px`), alignment, and cohesion. The global polarization is `φ = |Σ v̂_i| / N`.
6. **Question:** Why can `vortex` look highly organized in its trails while `Order φ` stays modest? What happens to `Order φ` when `vision_radius` is too small to percolate alignment across the flock?

### Exercise 3 — Morphogenesis & Excitable Media (`turing`, `reaction`, `bz_reaction`)

1. Select `turing` and cycle through `spots`, `stripes`, `labyrinth`, and `self_rep`. For `spots` (production rate 0.08, decay rate 0.03, activator diffusion 0.08, inhibitor diffusion 0.8, saturation 0.05), watch `Pattern Contrast` grow and `Dominant Wavelength` stabilize. Left-drag adds activator; right-drag adds inhibitor.
2. Lower `Activator diffusion` to 0.04 or raise `Inhibitor diffusion` to 1.6 and observe the shorter wavelength (denser features).
3. Select `reaction`. Try Gray-Scott presets `coral` (Feed 0.0545, Kill 0.062), `mitosis` (0.0367, 0.0649), `maze` (0.029, 0.057), and `solitons` (0.014, 0.045), then excitable presets `spiral` (FitzHugh-Nagumo) and `scroll_pair` (Barkley). Left-drag paints/excites; right-drag draws a pacing barrier. Switch `Visualization` between B concentration, U concentration, Difference U - V, and Activity / Rate.
4. Select `bz_reaction` and load `spiral_wave`, `target_waves`, `pacemaker`, and `broken_wave`. With defaults (feed rate 0.08, time scale ε 0.02, diffusion u 0.2, v 0.08), left-click injects activator `u = 1.0` and right-click adds inhibitor `v = 0.8`; watch `Excited Fraction` and `Wave Speed`.
5. **Mechanism:** Gierer–Meinhardt couples a short-range activator `a` to a fast-diffusing inhibitor `h`, breaking symmetry into Turing patterns. Gray-Scott uses autocatalytic `u + 2v → 3v`; the Oregonator produces autocatalytic excitation with a refractory wake that supports rotating spiral waves.
6. **Question:** Why must `Inhibitor diffusion` be much larger than `Activator diffusion` for Turing patterns to emerge? What changes when you draw a pacing barrier across a spiral wave in `reaction`?

### Exercise 4 — Contagion, Growth & Terrain (`epidemic`, `crystal_growth`, `wildfire`)

1. Select `epidemic` and load `covid_wave` (transmission 0.22, recovery time 18, mobility 0.25, vaccination 0.10, initial infected 15). Watch S/I/R/V and `Reff`. Raise `vaccination` to 0.60 or load `high_vaccination` (0.70) and compare `Peak` and `Herd immunity`. Try `superspreader` (initial infected 45, mobility 0.55) and `second_wave` (reinfection on). Left-drag infects; right-drag isolates.
2. Select `crystal_growth` and load `snowflake` (6-fold, anisotropy 0.7, supercooling 1.0, attachment probability 0.55, diffusion 0.12). Switch `View` to `temperature` ("Supercooling") to see the depleted halo around growing tips. Compare `dendrite` (4-fold, anisotropy 0.9) and `sea_ice` (isotropic). Left-click seeds a new crystal; watch `Branches / Tips` and `Mean Symmetry`.
3. Select `wildfire` and load `forest_fire`, then `wind_driven` (wind direction 20°, wind speed 24 m/s, moisture 0.15). Try `firebreak` (vertical water strip), `crown_fire` (fuel density 0.92, wind 26 m/s, moisture 0.08, slope effect 1.6), and `island_volcano`. Left-drag ignites, right-drag paints firebreak, and the wheel changes wind direction by ±10°.
4. **Mechanism:** `epidemic` is a spatial SIR/SEIR cellular model with local transmission and random mobility swaps. `crystal_growth` combines diffusion-limited attachment with anisotropy and supercooling depletion. `wildfire` is a probabilistic cellular automaton driven by fuel, moisture, wind, slope, embers, and firebreaks.
5. **Question:** How does vaccination lower `Peak` relative to `R0` and the displayed herd-immunity threshold? Why do crystal tips grow fastest into the highest-supercooling regions?

### Exercise 5 — Rule-Based Emergence (`celauto`, `falling_sand`)

1. Select `celauto` and load `glider_gun`, `pulsar`, `soup`, `diode`, or `ether`, or switch `Rule` to `Langton's Ant`. Use `Clear` and `Step`, paint cells by left-drag, and watch `Live Cells`, `Activity`, and `Entropy`. Compare `soup` at `density` 0.28 versus 0.45.
2. Select `falling_sand` and load `terrarium` and `oil_fire`. Set `Material` to `water` with `brush_radius` 5, `gravity` 1.0, `temperature` 1.0. Paint water next to plants (plants grow into water) or fire near oil (oil ignites). Fire touching water turns to steam, which rises and condenses back to water. Right-drag erases.
3. **Mechanism:** `celauto` applies a local update `s(t+1) = F(N(s(t), r), s(t))` to every cell. `falling_sand` runs bottom-up powder/liquid settling followed by fire, steam, and plant reactions.
4. **Question:** Why does `glider_gun` sustain activity indefinitely while `soup` tends toward still lifes or extinction? In `falling_sand`, trace where the water mass goes after boiling into steam.

## 4. Tips & Common Pitfalls

- **Resets vs live updates:** In `slime_mold`, changing `agents`, `behavior_mode`, or `seed` resets the layout. In `boids`, changing `count` resets the flock, while `wrap` updates boundary handling live. In `epidemic`, `vaccination`, `initial_infected`, and `seed` reset the run.
- **Mode-specific controls:** `slime_mold` uses `flow_gamma` and `mortality` only in `maze` mode, and `stimulus_period` only in `habituation` mode. In `reaction`, `Feed` and `Kill` map to model-specific parameters (`F/k` for Gray-Scott, `a/b` or `ε` for FitzHugh-Nagumo, Brusselator, and Barkley).
- **Speed and visibility:** Increase `time_scale` or `steps_per_frame` to accelerate slow diffusion or CA runs; reduce them to inspect wave fronts. In `crystal_growth`, use the `temperature` view to see why growth stalls or branches.
- **Pointer gotchas:** Right-drag is not always erase: in `reaction` it draws a pacing barrier, in `wildfire` it paints a water firebreak, in `epidemic` it isolates, and in `turing` / `bz_reaction` it injects inhibitor. In `physarum` and `boids`, releasing the pointer deactivates the field (except `boids` `predator`, which starts with an active repeller).
- **Metric interpretation:** `Order φ` measures global alignment, not local grouping; `Heading Entropy` measures agent directional disorder, not trail structure; `R0` in `epidemic` is parameter-derived while `Reff` is the observed effective reproduction number.
- **Performance:** `physarum` at 12000 agents and `boids` near 600 boids run all-to-all neighbor scans; lower agent counts if frame rate drops.

## 5. Related Docs

- [Slime Mold](../sims-en/slime_mold.md)
- [Physarum Slime Mold](../sims-en/physarum.md)
- [Boids Flocking](../sims-en/boids.md)
- [Reaction-Diffusion](../sims-en/reaction.md)
- [Belousov–Zhabotinsky Reaction](../sims-en/bz_reaction.md)
- [Turing Patterns](../sims-en/turing.md)
- [Spatial Epidemic SIR](../sims-en/epidemic.md)
- [Dendritic Crystal Growth](../sims-en/crystal_growth.md)
- [Wildfire Spread CA](../sims-en/wildfire.md)
- [Cellular Automata Zoo](../sims-en/celauto.md)
- [Falling Sand Automaton](../sims-en/falling_sand.md)
