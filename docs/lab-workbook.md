# Aether Lab Workbook

Structured, reproducible lab experiments across Aether's live computational physics simulations. Each lab lists its objective, simulation, preset, exact UI controls, procedure, telemetry to record, analysis questions, expected qualitative behavior, and simulation reference.

---

## Lab 1: Double Pendulum Chaos (`double_pendulum`)
- **Objective:** Compare regular small-angle motion with chaotic orbits, measure near-separatrix sensitivity, and test energy decay under damping.
- **Sim / Preset / Controls:** `periodic_small` (theta1 = 0.25 rad, theta2 = -0.1 rad); `chaotic` (theta1 = 2.094 rad / 120°, theta2 = 0°); `near_separatrix` (theta1 = 2.4 rad, theta2 = -0.2 rad). Set `damping = 0.2` on `chaotic`; nudge `theta1` by `+1°` (138° to 139°); left-click kicks forward (`w1 += 1.5, w2 -= 1.05`).
- **Procedure:** (1) Run `periodic_small` for ~5 s and record metrics. (2) Run `chaotic` at `damping = 0`; inspect the tip trail and `(theta1, w1)` phase-space inset. (3) Run `near_separatrix`, then reset with `theta1 + 1°` and compare divergence. (4) Run `chaotic` with `damping = 0.2` and watch energy settle.
- **Record:** `Energy`, `Max Angle` (rad), `Tip Speed`, `Lyapunov Estimate`, `Steps`.
- **Analysis Questions:** Why does `Lyapunov Estimate` jump from near 0 to positive outside the small-angle regime? How quickly does a 1° nudge shift the first flip?
- **Expected Result:** `periodic_small` yields a closed trail, low Lyapunov estimate, and `Energy ≈ 1.000`; `chaotic` fills a dense web with `Lyapunov Estimate > 0` and `Max Angle` exceeding π; `damping = 0.2` drives `Energy` toward 0 as motion settles.
- **Sim Doc:** [`sims-en/double_pendulum.md`](sims-en/double_pendulum.md)

## Lab 2: Slime Mold Maze Solving & Shuttle Streaming (`slime_mold`)
- **Objective:** Verify Tero–Nakagaki shortest-path pruning in a braided maze and Kuramoto phase-locking in peristaltic shuttle streaming.
- **Sim / Preset / Controls:** `Maze Shortest Path` (`behavior_mode = maze`, Seed 1337): test `flow_gamma = 1.0`, `1.8`, `2.5` at `mortality = 0.35`, plus `mortality = 0.80` at γ = 2.5. `Shuttle Streaming` (`behavior_mode = streaming`): defaults, then `time_scale = 0.2` vs `2.0`.
- **Procedure:** (1) In `maze`, run each γ setting and record metrics at `Steps = 40, 80, 120`. (2) In `streaming`, record at `Steps = 30, 120, 300, 600`, tracking sign changes of `Flow Reversal`.
- **Record:** `Mode`, `Trail Mass`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Steps`.
- **Analysis Questions:** Why does higher γ prune dead-end loops faster than γ = 1.0? Does `Sync Order` rise before periodic flow reversal locks in?
- **Expected Result:** In `maze`, γ = 1.0 stays diffuse with many veins; γ = 1.8–2.5 drops `Active Veins` and converges `Path Length` toward the shortest route. In `streaming`, `Sync Order` rises toward 1 and `Flow Reversal` alternates sign periodically.
- **Sim Doc:** [`sims-en/slime_mold.md`](sims-en/slime_mold.md), [`slime-mold-lab.md`](slime-mold-lab.md)

## Lab 3: Ising Phase Transition (`ising`)
- **Objective:** Locate the critical temperature `Tc ≈ 2.269` and compare local single-spin dynamics against Wolff cluster flips.
- **Sim / Preset / Controls:** `ferromagnetic` (T = 1.2), `paramagnetic` (T = 4.5), `critical` (T = 2.269, checkerboard), `wolff_critical` (T = 2.269, Wolff). Sweep `temperature` = 1.8, 2.1, 2.269, 2.4, 2.7 (Reset after changing T so accumulators stay clean). Optional: `quench` (T = 0.5) and `kawasaki` exchange.
- **Procedure:** (1) Run `ferromagnetic` and `paramagnetic`, recording metrics. (2) Compare equilibration speed of `Cv`, `chi`, and `Binder U4` between `critical` and `wolff_critical`. (3) Sweep T across `Tc` and record the observables.
- **Record:** `Magnetization` / `|Magnetization|`, `Energy / spin`, `Domain walls` (%), `Specific Heat Cv`, `Susceptibility chi`, `Binder U4`, `Acceptance`.
- **Analysis Questions:** Why do `Cv` and `chi` peak near `Tc`? How does Wolff clustering overcome critical slowing down?
- **Expected Result:** Below `Tc`, `|M| → 1`, `E/N → -2`, domain walls stay low, and `Binder U4 → 0.667`; above `Tc`, `|M| → 0`, `E/N → 0`, domain walls ≈ 50%, and `U4 → 0`. `Cv` and `chi` peak at `Tc`; `wolff_critical` equilibrates much faster than `critical`.
- **Sim Doc:** [`sims-en/ising.md`](sims-en/ising.md)

## Lab 4: Rayleigh–Bénard Convection Onset (`rayleigh_benard`)
- **Objective:** Find the Rayleigh number threshold for convective onset and inspect roll structure and Prandtl-number dependence.
- **Sim / Preset / Controls:** `conduction` (Ra = 1000, buoyancy = 0.5 → Ra_eff = 500), `onset` (Ra = 1800), `rolls` (Ra = 8000). Step `rayleigh` through 1500, 2000, 4000; switch `view_mode` across `temp`, `vorticity`, `speed`; vary `prandtl` = 0.2, 1.0, 5.0, 10.0 on `rolls`.
- **Procedure:** (1) Run `conduction` to steady state and record metrics. (2) Raise `rayleigh` step by step; note where `Nusselt Number > 1.05` and `Kinetic Energy > 0`. (3) On `rolls`, inspect `vorticity` and `speed` views for vortex cores and vertical jets. (4) Record `Nusselt Number` and `Max Speed` across `prandtl`.
- **Record:** `Nusselt Number`, `Max Speed`, `Kinetic Energy`, `Steps`.
- **Analysis Questions:** Why does `Nu` stay near 1.0 below onset? Where are the strongest vertical jets relative to warm and cold plumes? How does `Pr` alter plume sharpness?
- **Expected Result:** Below onset, temperature forms near-horizontal bands with `Nu ≈ 1.0` and `Kinetic Energy ≈ 0`. Near `Ra ≈ 1800`, `Nu` exceeds 1.05 as rolls grow. At `rolls`, counter-rotating convection cells form; `vorticity`/`speed` show fast vertical jets beside rising warm and sinking cold plumes.
- **Sim Doc:** [`sims-en/rayleigh_benard.md`](sims-en/rayleigh_benard.md)

## Lab 5: Quantum Walk Ballistic Spreading (`quantum_walk`)
- **Objective:** Distinguish unitary ballistic spreading (`σ ∝ t`) from dephased diffusive spreading (`σ ∝ √t`).
- **Sim / Preset / Controls:** `hadamard_ballistic` (coin_angle = π/4 ≈ 0.785, decoherence = 0, initial_width = 0); `decoherent` (decoherence = 0.12); sweep `decoherence` = 0.0, 0.02, 0.06, 0.12, 0.25 at coin_angle = 0.785; check `view_mode = phase`, `grover_coin`, and `localized`.
- **Procedure:** (1) Run `hadamard_ballistic` and record metrics at `Steps ≈ 10, 20, 40`. (2) Switch to `decoherent` and repeat at the same step counts. (3) Sweep `decoherence` at fixed `Steps = 40`. (4) Switch to `phase` view to inspect interference fringes.
- **Record:** `Spread (σ)`, `Mean Position`, `Norm`, `Peak Probability`, `Inverse IPR`, `Entropy`, `Steps`.
- **Analysis Questions:** Is `σ(40)/σ(20)` near 2 (ballistic) or near √2 (diffusive)? At what dephasing strength do phase fringes disappear?
- **Expected Result:** `hadamard_ballistic` produces two symmetric ballistic fronts with nearly linear `σ(t)` and `Norm ≈ 1.0000` until boundaries are hit; `decoherent` washes out interference into a diffusive Gaussian with slower `σ` growth, lower `Peak Probability`, and higher `Entropy`.
- **Sim Doc:** [`sims-en/quantum_walk.md`](sims-en/quantum_walk.md)

## Lab 6: FPU Chain — Fermi Recurrence (`fpu_chain`)
- **Objective:** Observe Fermi–Pasta–Ulam–Tsingou recurrence in a weakly nonlinear chain and measure its shift with nonlinearity.
- **Sim / Preset / Controls:** `recurrence` (α = 0.25, β = 0.15, fundamental mode); `alpha_chain` (α = 0.25, β = 0.0) tested at α = 0 (linear limit), 0.1, 0.25, 0.5; `beta_chain` (α = 0, β = 0.3); keep `damping = 0`, use `view_mode = energy`.
- **Procedure:** (1) Run `recurrence`, watch `Recurrence` dip then climb back near 1.0; record recurrence period and `Energy Drift`. (2) Reset and test α = 0, 0.1, 0.25, 0.5 with β = 0; compare recurrence times. (3) Switch to `energy` view to see mode dispersion and refocusing.
- **Record:** `Recurrence`, `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift` (%), `Max Displacement`, `Steps`.
- **Analysis Questions:** Why does α = β = 0 preserve the initial mode forever? Does stronger nonlinearity shorten or lengthen the recurrence time?
- **Expected Result:** At α = β = 0, `Recurrence` stays near 1; `recurrence` dips near 0 before returning near 1.0 while `Energy Drift` stays near 0% at `damping = 0`; stronger nonlinearity shortens recurrence and eventually breaks clean refocusing.
- **Sim Doc:** [`sims-en/fpu_chain.md`](sims-en/fpu_chain.md)

## Lab 7: Lorenz Lyapunov Divergence (`lorenz`)
- **Objective:** Measure a positive largest Lyapunov exponent, confirm dissipative contraction, and test step-size sensitivity.
- **Sim / Preset / Controls:** `lorenz_classic` (σ = 10, ρ = 28, β = 8/3, dt = 0.004); sweep `rho` down through 24, 20, 15, 10, 5; compare `lorenz_wide` (σ = 16, ρ = 45.92, β = 4.0); change `dt` from 0.004 to 0.02 and 0.0005. Optional: `rossler_spiral` with `rho` (c) from 2.5 to 5.7.
- **Procedure:** (1) Run `lorenz_classic` to `Time ≈ 10–20` and record `Lyapunov λ`, `Divergence`, `Speed |v|`. (2) Step `rho` downward through 24, 20, 15, 5 and track trail geometry and λ. (3) Compare `lorenz_wide`. (4) Test `dt = 0.02` vs `0.0005`.
- **Record:** `Lyapunov λ`, `Divergence`, `Speed |v|`, `Position (x, y, z)`, `Time`.
- **Analysis Questions:** How can `Divergence = -13.67 < 0` coexist with chaos (`λ > 0`)? How does coarse `dt = 0.02` distort the orbit or trigger auto-reset?
- **Expected Result:** `lorenz_classic` traces the two-lobed butterfly with `λ ≈ 0.9 > 0` and `Divergence = -σ - 1 - β ≈ -13.67`; lowering `rho` below ~24.74 collapses to fixed points (`λ ≤ 0`); `lorenz_wide` widens wings and raises λ; `dt = 0.02` degrades accuracy or triggers blow-up auto-reset due to amplified truncation error.
- **Sim Doc:** [`sims-en/lorenz.md`](sims-en/lorenz.md)

## Lab 8: Wave Interference (`wave`)
- **Objective:** Verify `λ = c/f` against double-slit fringe spacing and compare reflective standing modes with absorbing boundaries.
- **Sim / Preset / Controls:** `double_slit` (c = 150, f = 1.4, γ = 0.22, `double`, barrier on, absorbing); sweep `frequency` = 0.7, 1.4, 2.1, 2.8 Hz and `wave_speed` = 80, 150, 240 at f = 1.4. `standing_modes` (reflective, γ = 0.02, source none): test `damping = 0.0` vs `0.10`, then switch `boundary = absorbing`.
- **Procedure:** (1) Run `double_slit`, record `Wavelength`, `Peak |u|`, `Wave Energy`, and count bright lobes along the right edge. (2) Repeat across `frequency` and `wave_speed`. (3) Run `standing_modes` and compare `Wave Energy` decay between reflective/absorbing walls and γ = 0.0 vs 0.10.
- **Record:** `Frequency`, `Wavelength` (cells), `Peak |u|`, `Wave Energy`, `Obstacle Cells`, `Steps`.
- **Analysis Questions:** At fixed c = 150, how does doubling f change visible lobes compared with `d = 0.34h`? Why do reflective walls trap modes while sponge margins drain them?
- **Expected Result:** `Wavelength = c/f`; increasing f shortens λ and packs fringes tighter; increasing c lengthens λ and widens lobes. `standing_modes` retains persistent standing waves at γ = 0, decays as `exp(-2γt)` for γ > 0, and drains rapidly under `absorbing` boundaries.
- **Sim Doc:** [`sims-en/wave.md`](sims-en/wave.md)

## Lab 9: Maxwell 2D Double Slit (`maxwell_2d`)
- **Objective:** Observe electromagnetic double-slit diffraction/interference and compare continuous-wave and pulse propagation.
- **Sim / Preset / Controls:** `double_slit` (barrier at x = 0.55W with two 5-cell slits around y = 48 ± 8, ε = 20); sweep `frequency` = 6.0, 12.0, 18.0, 24.0; toggle `view_mode` across `ez`, `hy`, `energy`; switch `source_mode = pulse`. Optional: `scattering` + right-drag dielectric patch (`epsilon_obs = 8.0`) + left-click `Ez = 2.0` impulse.
- **Procedure:** (1) Run `double_slit` in `cw`/`ez` and record `Field Energy` and `Max |Ez|`. (2) Sweep `frequency` and count interference lobes behind the barrier. (3) Inspect `hy` and `energy` views, then run `pulse` to observe transmission and soft-border damping. (4) Paint a dielectric scatterer and watch wavelength compress inside ε > 1.
- **Record:** `Field Energy`, `Max |Ez|`, `Steps` (plus observed lobe count).
- **Analysis Questions:** Why does higher frequency pack fringes closer behind the slits? Why does the 4-cell ×0.985 soft border leave a small reflected tail?
- **Expected Result:** Two diffracted wavefronts interfere downstream; higher `frequency` shrinks wavelength and tightens fringes. `hy` oscillates in quadrature with `ez`; `energy` highlights constructive lobes. `pulse` crosses the grid with weak border reflection; inside painted ε > 1 the wave slows and shortens its wavelength.
- **Sim Doc:** [`sims-en/maxwell_2d.md`](sims-en/maxwell_2d.md)

## Lab 10: Orbital Resonance & Kirkwood Gaps (`orbital_resonance`)
- **Objective:** Observe mean-motion resonance clearing (Kirkwood gaps) and test L4 Trojan cloud confinement.
- **Sim / Preset / Controls:** `kirkwood` with `asteroids = 600`, `planet_mass = 0.001`, `planet_radius = 2.5`, `trail_length = 80`, `time_scale = 3.0`. Test `trojan` at `planet_mass = 0.0005` vs `0.01`; left-click at radii ~1.8 and ~3.8 to move `planet_radius`.
- **Procedure:** (1) Run `kirkwood` long enough for cleared bands to form; record `Mean Radius`, `Resonant Fraction`, `Escaped Fraction`. (2) Compare cleared gaps against reference rings `r = R_p / (p/q)^(2/3)`. (3) Run `trojan` at low and high `planet_mass`, observing cloud spread near 60°. (4) Move `planet_radius` and verify gaps scale with `R_p`.
- **Record:** `Mean Radius`, `Resonant Fraction`, `Escaped Fraction`, `Steps`.
- **Analysis Questions:** Why do asteroids at resonance receive repeated in-phase kicks? How do 3:1 and 2:1 gap radii shift when `planet_radius` changes?
- **Expected Result:** Cleared gaps appear near the 3:1 (`r ≈ 0.48 R_p`), 2:1 (`0.63 R_p`), and 3:2 (`0.76 R_p`) rings; `Resonant Fraction` drops as resonant bands deplete and `Escaped Fraction` rises from scattered orbits. In `trojan`, higher `planet_mass` confines the 60° L4 cloud more tightly.
- **Sim Doc:** [`sims-en/orbital_resonance.md`](sims-en/orbital_resonance.md)

## Lab 11: FPU Chain — Energy Equipartition & Thermalization (`fpu_chain`)
- **Objective:** Contrast broadband thermalization with recurrence, observe localized soliton packets, and measure damping decay.
- **Sim / Preset / Controls:** `thermal` (α = 0.25, β = 0.1, random initial noise via `seed`); test `seed = 42, 1337, 2024`; test strong nonlinearity `alpha = 1.0, beta = 1.0` from `recurrence`; run `localized_packet` in `view_mode = energy`; on `thermal`, set `damping = 0.005` then `0.02`.
- **Procedure:** (1) Run `thermal` at `damping = 0`, recording `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift`, and `Recurrence` over time. (2) Compare `Recurrence` for weak vs strong nonlinearity. (3) Watch `localized_packet` split into soliton-like pulses that pass through each other. (4) Add `damping = 0.005` and `0.02`, watching the bottom K/U energy bar shrink.
- **Record:** `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift` (%), `Recurrence`, `Max Displacement`, `Steps`.
- **Analysis Questions:** Why does `Recurrence` hover near 0 for `thermal` while returning near 1 for `recurrence`? Does damping drain kinetic or potential energy first?
- **Expected Result:** `thermal` at `damping = 0` conserves total energy (`Energy Drift ≈ 0%`) while K and U trade off and `Recurrence` stays near 0 without refocusing. Strong nonlinearity breaks recurrence rapidly; `localized_packet` yields interacting localized energy pulses; `damping > 0` decays `Total Energy` to 0 as the chain settles.
- **Sim Doc:** [`sims-en/fpu_chain.md`](sims-en/fpu_chain.md)

## Lab 12: Belousov–Zhabotinsky Spiral Waves (`bz_reaction`)
- **Objective:** Observe spiral rotor formation from broken wave tips and measure front speed dependence on `D_u` and `epsilon`.
- **Sim / Preset / Controls:** `spiral_wave`, `broken_wave` (use `view_mode = u` and `v`), `target_waves`, `pacemaker`, `turbulence`. On `spiral_wave`, test `diff_u = 0.35` and `epsilon = 0.01`; on `pacemaker`, test `epsilon = 0.06` and `feed_rate = 0.04`. Optional: right-click paints `v = 0.8` barrier, left-click seeds `u = 1.0`.
- **Procedure:** (1) Run `broken_wave` in `u` view and watch free ends curl into counter-rotating spirals. (2) Run `spiral_wave` at defaults, recording metrics; repeat with `diff_u = 0.35` and `epsilon = 0.01`. (3) Run `pacemaker` with `epsilon = 0.06`, `feed_rate = 0.04`, tracking `Excited Fraction` oscillation period. (4) Paint a `v = 0.8` stripe ahead of a front and test re-excitation after recovery.
- **Record:** `Excited Fraction`, `Mean Inhibitor`, `Wave Speed`, `Steps`.
- **Analysis Questions:** Why do the two broken wave ends curl in opposite directions? How does `Wave Speed ≈ √(D_u/ε)` respond to increasing `diff_u` and lowering `epsilon`?
- **Expected Result:** `broken_wave` curls into two opposite-sense rotors; `spiral_wave` rotates steadily with periodic `Excited Fraction`; raising `diff_u` or lowering `epsilon` increases `Wave Speed` and widens spiral pitch; `pacemaker` emits concentric target waves, while painted `v = 0.8` blocks fronts until inhibitor decays.
- **Sim Doc:** [`sims-en/bz_reaction.md`](sims-en/bz_reaction.md)
