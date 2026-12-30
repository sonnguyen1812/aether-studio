# Aether — Comprehensive Review

Twenty mixed review questions across physics domains, combining core simulations with the newest Aether modules (`fpu_chain`, `quantum_walk`, `maxwell_2d`, `orbital_resonance`, `rayleigh_taylor`, `izhikevich_network`, `slime_mold`). Each item includes a question, guided steps where applicable, and an answer or hint.

Related docs: [Practice Exercises](README.md) · [Simulations Reference](../simulations.md) · [Simulation Guides](../sims-en/README.md) · [Slime Mold Reference](../slime-mold.md)

---

## Part 1 — Conceptual Questions

1. **FPU symmetry and harmonics** (`fpu_chain`)
   - **Question:** Why does a positive quadratic spring term (`alpha > 0`) break `q -> -q` symmetry and produce even harmonics, whereas `beta > 0` preserves symmetry and favors localized wavepackets?
   - **Hint / Answer:** Bond potential is `V(dr) = 1/2 dr^2 + (alpha/3) dr^3 + (beta/4) dr^4`; the cubic term is asymmetric under stretch vs. compression, while the quartic term is even so mode coupling keeps `q -> -q` parity and supports odd-harmonic solitons.

2. **Ballistic vs. diffusive spreading in quantum walks** (`quantum_walk`)
   - **Question:** Why does an ideal discrete-time quantum walk grow with `Spread (σ) ∝ t` instead of `√t`, and why does `decoherence > 0` restore diffusive spreading?
   - **Hint / Answer:** Unitary `S(I ⊗ C(θ))` preserves coherent phase interference between left/right paths, creating two outward-moving ballistic fronts. Per-site random phases `(r - 0.5) · 2π · d · 4` destroy path coherence so probability spreads classically as `σ ∝ √t`.

3. **Buoyancy sign and Atwood number in Rayleigh–Taylor** (`rayleigh_taylor`)
   - **Question:** In `∂ω/∂t = ν∇²ω - g A ∂ρ/∂x` with heavy fluid (`ρ = 1`) above light fluid (`ρ = 0`), why does the interface go unstable and what does `A` control?
   - **Hint / Answer:** The baroclinic source `-g A ∂ρ/∂x` drives opposite-sign vorticity across the interface, amplifying density gradients. Increasing `A` raises effective buoyancy `gA` and speeds up `Mixing Fraction` growth.

4. **Dielectric slowing and sponge reflections in Maxwell FDTD** (`maxwell_2d`)
   - **Question:** Why does raising `epsilon_bg` or painting `epsilon_obs` shorten wavelength, and why does the 4-cell `0.985` border still reflect a small tail?
   - **Hint / Answer:** `∂Ez/∂t = (1/ε)(∂Hy/∂x - ∂Hx/∂y - σEz - Jz)` gives wave speed `c ∝ 1/√ε`, so `λ ∝ 1/√ε` at fixed `frequency`. The `0.985` sponge is a gradual damping layer rather than a matched PML, leaving partial impedance reflection.

5. **Resonant clearing and L4 confinement** (`orbital_resonance`)
   - **Question:** Why do Kirkwood gaps clear at `r = R_p/2` (2:1) and `r = R_p/3` (3:1), and how does raising `planet_mass` affect the `trojan` cloud?
   - **Hint / Answer:** Repeated coherent planetary kicks at rational ratios `planet_radius / r = 2` or `3` pump asteroid eccentricity until scattering. At L4 (`θ ≈ 60°`, `1.0472 rad`), a heavier planet (`GM_p` up to `0.01`) deepens the co-orbital well and confines libration more tightly.

6. **Izhikevich reset and all-to-all spike kicks** (`izhikevich_network`)
   - **Question:** In `v' = 0.04v^2 + 5v + 140 - u + I`, what do `c` and `d` control at threshold `v >= 30 mV`, and why can strong coupling synchronize even inhibitory populations?
   - **Hint / Answer:** Crossing `30 mV` resets `v <- c` (post-spike recovery) and adds `u <- u + d` (adaptation). Every spike applies an instantaneous `Δv = coupling · sign · 2.0` to all other neurons, so large `coupling` produces population-wide flashes (`Sync Index -> 1`) regardless of sign.

---

## Part 2 — Applied on Aether

7. **Fermi recurrence sweep** (`fpu_chain`)
   - **Question:** How does nonlinearity control recurrence time and dispersion?
   - **Guided steps:** Load preset `recurrence` (`alpha = 0.25, beta = 0.15, damping = 0`), watch `Recurrence` (cosine similarity `⟨q, q0⟩/(‖q‖‖q0‖)`) and `Energy Drift`. Compare `alpha = 0.05`, `0.25`, `0.5`, then set `alpha = beta = 0`.
   - **Answer:** At `alpha = beta = 0` the fundamental mode stays harmonic (`Recurrence ≈ 1`). Weak nonlinearity lets `Recurrence` dip near 0 then refocus near 1 (Fermi recurrence); stronger nonlinearity shifts recurrence and hastens thermalization, while velocity Verlet (`h <= 0.015`) keeps `Energy Drift` small.

8. **Quantum walk localization, dephasing, and edge loss** (`quantum_walk`)
   - **Question:** How do coin angle, decoherence, and starting position change the HUD metrics?
   - **Guided steps:** Compare presets `localized` (`coin_angle = 0.001`), `hadamard_ballistic` (`π/4`), `decoherent` (`decoherence = 0.12`), and `wide_packet` (`initial_width = 8`). Track `Spread (σ)`, `Peak Probability`, `Inverse IPR`, `Entropy`, `Norm`.
   - **Answer:** `localized` stays pinned (`Inverse IPR ≈ 1`, high `Peak Probability`); `hadamard_ballistic` spreads linearly in `σ(t)`; `decoherent` blurs fringes into a broad Gaussian (`σ ∝ √t`, higher `Entropy`). Clicking near an edge (`center ≈ 4`) drops `Norm` below `1.0` as amplitude leaves the open 256-site lattice.

9. **Maxwell FDTD double-slit and pulse absorption** (`maxwell_2d`)
   - **Question:** How do frequency and source mode alter interference and field energy?
   - **Guided steps:** Run preset `double_slit` (`view_mode = ez`, `source_mode = cw`, `epsilon_bg = 1.0`), sweep `frequency` from `6` to `24`. Then switch `source_mode = pulse`, view `energy`, and track `Field Energy` and `Max |Ez|`.
   - **Answer:** Higher `frequency` shortens wavelength and packs diffraction fringes closer behind the `ε = 20` barrier (`x ≈ 0.55W`, slits at `y = 48 ± 8`). In `pulse` mode, `Field Energy` (mean `Ez^2`) spikes then decays as the wave exits, with a small reflected tail from the `0.985` border.

10. **Orbital resonance scaling and HUD quirk** (`orbital_resonance`)
    - **Question:** How do resonance radii move when `planet_radius` changes?
    - **Guided steps:** Run `plutinos` (`r = 3.9 ± 0.05`), then click to move `planet_radius` to `1.8` and `3.8`; read `Resonant Fraction` and `Mean Radius`. Compare `kirkwood` (`asteroids = 600, time_scale = 3.0, trail_length = 80`).
    - **Answer:** 3:2, 2:1, and 3:1 radii scale as `R_p/1.5, R_p/2, R_p/3` (`1.2, 0.9, 0.6` at `R_p = 1.8`; `2.53, 1.9, 1.27` at `R_p = 3.8`). `Resonant Fraction` flags `R_p/r` within `0.05` of `2` or `3` or `0.04` of `1.5`; `kirkwood` clears bands near `R_p/2` and `R_p/3`. Read `Mean Radius` from the metrics list because `primary_metric()` currently reports `0.0`.

11. **Rayleigh–Taylor mixing vs. diffusion and viscosity** (`rayleigh_taylor`)
    - **Question:** Which controls drive `Mixing Fraction`, and what does the current reduced solver actually compute?
    - **Guided steps:** Load `single_mode` (`view_mode = density`), raise `atwood` from `0.6` to `0.9`, compare `viscosity = 0.005` vs. `0.2` in `vorticity` view, and raise `diffusion` to `0.05`. Monitor `Mixing Fraction`.
    - **Answer:** `Mixing Fraction` counts cells with `0.2 < ρ < 0.8` (out of `6144`) and rises faster at `A = 0.9`. High `diffusion` blurs `ρ` even without roll-up; high `viscosity` smooths `vort`. In current code `psi = 0` (no Poisson/advection), `view_mode = speed` draws `ρ`, and all five presets share defaults.

12. **Slime mold maze pruning toward shortest path** (`slime_mold`)
    - **Question:** How does nonlinear flux reinforcement prune a redundant mesh?
    - **Guided steps:** Run preset `maze` (`behavior_mode = maze`), sweep `flow_gamma` (`1.0`, `1.8`, `2.5`) and `mortality = 0.35`. Track `Active Veins`, `Trail Mass`, `Mean Flow`, `Path Length`.
    - **Answer:** In `dD/dt = |Q|^γ - μD`, `γ > 1` concentrates conductance on high-flux edges (capped at `200`) while weak edges decay toward `1e-4`; `Active Veins` and `Trail Mass` drop and `Path Length` (BFS over `D >= 0.15·max(D)`) converges toward `shortest`. At `γ = 1.0` the graph stays diffuse.

13. **Slime mold shuttle streaming and habituation protocols** (`slime_mold`)
    - **Question:** How do phase synchronization and memory metrics behave in `streaming` and `memory` modes?
    - **Guided steps:** Run `shuttle` (`behavior_mode = streaming`) and watch `Mean Flow`, `Flow Reversal`, `Sync Order`. Then run `habituation` (`behavior_mode = memory`, `stimulus_period = 30`) and track `Habituation`, `Anticipation`, `Food Reached`.
    - **Answer:** In `shuttle`, Kuramoto coupling (`K = 0.8`, `ω ≈ 2π/60 ± 2.5%`) locks phases so `Sync Order -> 1` while `Flow Reversal ∈ [-1, 1]` oscillates at ~60 steps. In `habituation`, `h` grows (`+0.006`) in the strip band across 6-on cycles and decays (`-0.002`) in 2-off cycles; `Anticipation` is `1.0` in the cycle-3 withheld window then decays `×0.9/step`, and `Food Reached` rises as `(1 - 0.9h)` reduces repellent aversion.

14. **LBM vortex shedding vs. viscosity** (`fluid`)
    - **Question:** Why does lowering `omega` stop von Kármán vortex shedding?
    - **Guided steps:** Run `karman` (`omega = 1.72`, `view = curl`), then lower `omega` toward `0.6`. Read `Viscosity ν = (1/ω - 0.5)/3` and `Reynolds Re = 0.1·ny/ν`.
    - **Answer:** At `omega = 1.72`, `ν ≈ 0.0275` yields high enough `Re` for periodic shedding past the cylinder. Dropping to `omega = 0.6` raises `ν ≈ 0.417` and cuts `Re` sharply until viscosity damps the wake to steady flow; BGK requires `omega < 2`.

---

## Part 3 — Cross-Domain Synthesis

15. **Symplectic vs. dissipative time integration** (`nbody`, `fpu_chain`, `plasma`)
    - **Question:** Why do `nbody` (kick-drift-kick leapfrog), `fpu_chain` (velocity Verlet), and `plasma` (Boris pusher with `E = 0`) keep energy error bounded, unlike explicit Euler?
    - **Hint / Answer:** Leapfrog and velocity Verlet are symplectic (phase-space volume preserving) and Boris rotates velocity unitarily, so energy error oscillates boundedly when `dt` or `h` resolves fast timescales. Explicit Euler lacks time-reversibility/symplectic structure and drifts secularly.

16. **Double-slit interference across three wave equations** (`wave`, `maxwell_2d`, `quantum`)
    - **Question:** Compare `double_slit` in `wave`, `maxwell_2d`, and `quantum`: how do the fields, boundaries, and conservation metrics differ?
    - **Hint / Answer:** All show fringe spacing `Δθ ~ λ/d`, but `wave` solves damped scalar `∂²u/∂t² + 2γ∂u/∂t = c²∇²u` (`Wavelength = c/f`, potential proxy `Wave Energy = 0.5 mean(u^2)`), `maxwell_2d` evolves coupled `Ez, Hx, Hy` with `ε = 20` barriers and `Field Energy = mean(Ez^2)`, and `quantum` uses unitary split-step Fourier on a periodic box conserving `Norm ⟨ψ|ψ⟩ = 1` unless pointer-injected.

17. **Loss of coherence vs. physical and numerical smoothing** (`quantum_walk`, `wave`, `rayleigh_taylor`)
    - **Question:** How does `decoherence` in `quantum_walk` differ from `damping` in `wave` and `diffusion` in `rayleigh_taylor` in its effect on spreading?
    - **Hint / Answer:** `wave` damping and `rayleigh_taylor` diffusivity smooth amplitudes irreversibly while preserving linear/second-order PDE character; `quantum_walk` dephasing destroys phase interference between paths, changing the scaling law itself from ballistic `σ ∝ t` to diffusive `σ ∝ √t` while lowering `Inverse IPR` and raising `Entropy`.

18. **CFL limits vs. spectral unconditional stability** (`wave`, `maxwell_2d`, `quantum`)
    - **Question:** Why is `quantum` unconditionally stable at `dt = 0.02`, whereas `wave` substeps to `c·dt <= 0.45` and `maxwell_2d` caps `h <= 0.4` with `c = 0.5`?
    - **Hint / Answer:** `quantum` diagonalizes the Laplacian via `fft2d`, so the kinetic phase `exp(-i ħk² dt / 2m)` is exact and unitary for any `dt`. `wave` and `maxwell_2d` use local finite differences requiring explicit CFL bounds (`c·dt/dx < 1/√2` for 2D wave; `c = 0.5, h <= 0.4` for TMz FDTD).

19. **Lyapunov exponent estimation: finite-time vs. Benettin** (`pendulum`, `lorenz`)
    - **Question:** Why does `Lyapunov λ` in `pendulum` saturate over long runs while `lorenz` converges to a steady positive value?
    - **Hint / Answer:** `pendulum` tracks ghost bobs without renormalization (`λ = ln((d_max + 1e-12)/(d_0 + 1e-12))/t`), so once separation reaches `O(l)`, `λ -> 0`. `lorenz` integrates the tangent vector via the analytic Jacobian `J(p)v` and renormalizes every RK4 step (Benettin method).

20. **Emergent patterns: stigmergy, flow pruning, Turing fronts, and critical Ising** (`slime_mold`, `reaction`, `ising`)
    - **Question:** Contrast how structure forms in `slime_mold` (`foraging_network`, `maze`), Gray–Scott `reaction` (`coral`/`maze`), and `ising` near `T_c ≈ 2.269`.
    - **Hint / Answer:** `slime_mold` foraging is stigmergic (agents steer via `F, L, R` sensors on a diffusing/decaying `Φ` field), and `maze` prunes a flow graph via `|Q|^γ - μD`. `reaction` uses local autocatalysis `uv^2` balanced by `Du, Dv` diffusion (`F, k` select coral vs. maze). `ising` exhibits thermal critical fluctuations near `T_c = 2/ln(1 + √2)` with domain-wall proliferation and finite-size rounding on `96×96`.
