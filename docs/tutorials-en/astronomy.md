# Astronomy & Relativity: Orbits, Galaxies, Black Holes, and Spacetime

## 1. Introduction & Learning Goals

Welcome to the **Astronomy & Relativity** track of Aether. In this hands-on tutorial you will drive nine computational physics simulations to explore how gravity shapes the universe across scales—from three-body choreographies and orbital resonances to spiral density waves, gravitational lensing, relativistic precession, gravitational-wave chirps, and special relativity.

By the end of this tutorial you will be able to:
- Explain how symplectic integrators, softening, and Barnes–Hut approximations affect orbital stability and energy conservation.
- Identify mean-motion resonances (Kirkwood gaps, L4/L5 Trojans, 3:2 plutinos) and spiral density waves in galactic disks.
- Interpret black-hole shadows, photon/Einstein rings, and Doppler-beamed accretion disks.
- Distinguish Newtonian from relativistic orbital dynamics using perihelion precession, inspiral chirps, and Doppler aberration.
- Verify physical claims quantitatively with on-screen metrics rather than relying on visuals alone.

## 2. Setup & English/Vietnamese UI

1. Launch the Aether studio in your browser (or via the local web build) and open the simulation picker. Relevant categories are **Gravity** (`nbody`, `orbital3d`, `three_body`, `orbital_resonance`, `spiral_galaxy`, `blackhole`, `precession`), **Astrophysics** (`grav_wave`), and **Relativity** (`relativity`).
2. Use the **EN / VI** language toggle to switch between English and Vietnamese UI labels. Each simulation provides a **Phenomenon** panel (Tiếng Việt: *Hiện tượng*) describing what appears on screen and an **Explanation** panel (*Giải thích*) with the governing equations and parameter meanings. Check both panels whenever a control's effect is unclear.
3. Each workspace contains the interactive canvas, **Play/Pause/Reset** controls, a control panel with **Scenario** presets and sliders, and a live **Metrics** readout (e.g., `Energy Drift`, `Virial Ratio`, `Perihelion Advance`, `GW Frequency`).
4. Pointer behavior depends on the simulation: camera orbit/pan (`orbital3d`, `blackhole`, `nbody`), velocity kicks (`three_body`, `precession`, `spiral_galaxy`), setting planet radius (`orbital_resonance`), or setting source position and speed `β` (`relativity`).

## 3. Step-by-Step Guided Tutorials

### Exercise 1 — Three-Body Choreography vs. Chaos (`three_body` & `orbital3d`)

- **Choose:** `three_body`, preset **Figure-Eight Choreography** (`figure_eight`); also open `orbital3d` preset **Figure-8 3D** (`figure_eight_3d`).
- **Set:** In `three_body`, keep `g = 1.0`, `m1 = m2 = m3 = 1.0`, `softening = 0.05`, `time_scale = 1.0`, `trail_length = 400`. Let it run through several cycles.
- **Observe:** All three masses chase each other along a single closed figure-eight loop while `Energy` stays near its initial value (`±1.0`) and `Momentum` stays near zero. Then click slightly off-axis on the canvas to kick Body 1: the symmetric loop rapidly breaks into chaotic motion. In `orbital3d`, drag to orbit the camera and watch the same choreography tilted in 3D with `softening = 0.05`, `dt = 0.002`.
- **Mechanism:** The preset initializes the Chenciner–Montgomery figure-8 solution, a special periodic solution of the three-body problem. Clicking adds a velocity impulse to Body 1, pushing the system off that measure-zero periodic orbit into sensitive chaotic scattering. The velocity-Verlet integrator conserves energy well at small steps, which is why `Energy` stays steady even as trajectories diverge.
- **Question:** After you kick Body 1, does `Energy` drift noticeably or does the orbit change purely because the initial conditions changed? Now switch to preset **Pythagorean Problem** (`burrau`, masses `[3, 4, 5]`) and compare `softening = 0.01` vs `0.2`: why does stronger softening alter close-encounter trajectories?

### Exercise 2 — Orbital Resonances & Trojan Clouds (`orbital_resonance` & `orbital3d`)

- **Choose:** `orbital_resonance`, preset **Kirkwood Gaps** (`kirkwood`).
- **Set:** `asteroids = 300`, `planet_mass = 0.001`, `planet_radius = 2.5`, `time_scale = 1.0`, `trail_length = 40`. Run for a while, then switch Scenario to **Trojan Clouds** (`trojan`). Also open `orbital3d` preset **L4/L5 Trojan Asteroids** (`trojan_asteroids`) with `count = 48`.
- **Observe:** In `kirkwood`, the asteroid belt between the Sun and the Jupiter-like planet is cleared into radial gaps where mean-motion resonances with the planet carve out orbits. In `trojan`, asteroids cluster around the `+60°` L4 and `-60°` L5 Lagrange points, librating as two clouds that follow the planet. In `orbital3d`, green and purple clouds sit at L4/L5 around the `incl = 0.12` planetary orbit.
- **Mechanism:** In the circular restricted three-body problem, the Sun–planet gravitational balance produces five equilibrium points. L4/L5 form stable equilateral configurations when the planet mass is small, while resonances at integer ratios of orbital periods pump asteroid eccentricities until they scatter out of the gap region. The `Resonant Fraction` metric counts asteroids whose orbital radius satisfies `planet_radius / r ≈ 1.5`, `2.0`, or `3.0`.
- **Question:** Click different radii on the `orbital_resonance` canvas to move `planet_radius` (clamped to `1.5–4.0`) and watch `Mean Radius` and `Resonant Fraction`. Why do the gap locations move outward when you move the planet outward? Try raising `planet_mass` to `0.01`—do the gaps widen and do Trojans stay trapped?

### Exercise 3 — Spiral Galaxy Density Waves (`spiral_galaxy` & `nbody`)

- **Choose:** `spiral_galaxy`, preset **Grand Design** (`grand_design`); compare with `flocculent` and `m51_interaction`. Optionally open `nbody` preset **Galactic Merger** (`galactic_merger`) or **Galaxy Collision** (`galaxy_collision`).
- **Set:** In `spiral_galaxy`, start with `arm_count = 2`, `pitch_angle = 18`, `pattern_speed = 0.30`, `perturbation = 0.35`, `star_count = 1200`, `trail_length = 8`. Sweep `pitch_angle` from `8` to `40` degrees and set `trail_length = 20` to trace individual stars.
- **Observe:** Stars trace curved blue-white to orange trails around the core, and `Arm Contrast` rises when arms are sharp. Changing `pitch_angle` unwraps the spiral from tightly wound to open; increasing `perturbation` strengthens the spiral density wave. In `m51_interaction`, a pale blue satellite perturbs the outer arm. In `nbody` `galactic_merger`, two counter-rotating disks with cores `420` and `380` collide and form tidal tails while `Energy Drift` stays bounded.
- **Mechanism:** `spiral_galaxy` integrates stars in a flat-rotation-curve logarithmic potential with a Lin–Shu spiral perturbation: stars move faster than the pattern speed and only linger in the arms, so the arms are density waves rather than material structures. `nbody` `galactic_merger` instead solves pairwise/Barnes–Hut self-gravity with a symplectic leapfrog step, producing genuine tidal debris.
- **Question:** With `trail_length = 20`, do stars orbit along the spiral arms or pass through them? How does `Arm Contrast` change as `pitch_angle` increases, and why does a fixed potential not capture disk self-gravity or dark-matter halo evolution?

### Exercise 4 — Black Hole Lensing & Accretion Disk (`blackhole`)

- **Choose:** `blackhole`, preset **Starfield Lens** (`starfield_lens`), then **Einstein Ring** (`einstein_ring`), **Accretion Disk** (`accretion_disk`), and **Extreme Shadow** (`extreme_shadow`).
- **Set:** Start with `starfield_lens` (`mass = 1.0`, `disk_intensity = 0.35`, `starfield_density = 0.7`, `photon_ring = true`). Sweep `mass` from `0.3` to `2.5`. Then load `accretion_disk` and vary `color_shift` from `0.0` to `1.0` and `disk_tilt` from `0.0` to `1.0`.
- **Observe:** A pure-black circular shadow sits at the center, bounded by a bright photon ring at `~1.05–1.16 b_crit` and a faint Einstein ring. As `mass` grows, `Shadow Radius` and `Lensing Deflection` increase and background stars stretch azimuthally. In `accretion_disk`, one side of the tilted disk is visibly brighter due to Doppler beaming (`color_shift` shifts the asymmetry). Drag to pan and scroll to zoom; when you pan `einstein_ring`, the symmetric ring breaks into arcs.
- **Mechanism:** The renderer uses a thin-lens Schwarzschild approximation: light bends by `α = 4GM/(c²b)`, photons inside the critical impact parameter `b_crit = (3√3/2) Rs` are captured, and the Einstein radius scales as `r_E = 2√Rs`. The accretion disk is a flattened ellipse with azimuthal brightness asymmetry `(1 + 0.36 cos φ)^2.6`, modeling relativistic beaming.
- **Question:** Does `Lensing Deflection` depend on `camera_zoom` or only on `mass`? Why is the photon ring distinct from the Einstein ring, and how does `Disk Flux` respond to `disk_tilt`?

### Exercise 5 — Precession, Gravitational Waves & Special Relativity (`precession`, `grav_wave`, `relativity`)

- **Choose:** `precession` (start with `newtonian_control`, then `mercury` and `s2_star`), `grav_wave` (`chirp` and `ringdown`), and `relativity` (`doppler_shift`, `relativistic_jet`, `twin_clock`).
- **Set:** In `precession`, run `newtonian_control` (`gr_strength = 0.0`, `eccentricity = 0.5`), then switch to `mercury` (`gr_strength = 0.015`, `eccentricity = 0.2056`). In `grav_wave`, load `chirp` (`mass1 = 0.8`, `mass2 = 0.7`, `eccentricity = 0.0`, `distance = 0.8`, `frequency_scale = 1.5`, `time_scale = 2.0`, `view_mode = chirp`) and double `distance` to `1.6`; compare with `ringdown`. In `relativity`, load `twin_clock` (`beta = 0.8`, `view_mode = clocks`) and `relativistic_jet` (`beta = 0.92`, `view_mode = doppler`).
- **Observe:** In `precession`, the Newtonian control closes into a fixed ellipse (`Perihelion Advance ≈ 0°`), whereas Mercury traces a slowly advancing rosette and `Perihelion Advance` climbs. In `grav_wave`, `GW Frequency` and `Chirp Rate` rise as `Separation` shrinks toward `0.28` while the bottom waveform compresses; doubling `distance` halves `Strain Amplitude`. `ringdown` decays exponentially until reset. In `relativity`, `twin_clock` shows the lab clock outpacing the proper clock (`Time Dilation ≈ γ`), and `relativistic_jet` bunches wavefronts forward with strong blueshift and an aberration cone.
- **Mechanism:** `precession` adds a phenomenological `1/r⁴` force correction `a = -GM r/r³ - g·GM·h² r/r⁵` that reproduces prograde perihelion advance. `grav_wave` uses a Peters-style inspiral law `da/dt ∝ m1 m2 M / [a³(1-e²)^{3.5}]` with quadrupole frequency `f_gw = 2 f_orb` and strain `h ∝ (M/a)/D`. `relativity` propagates circular light wavefronts at `c = 0.85` and applies `D = 1/[γ(1 - β cos θ)]` plus relativistic aberration and time dilation `γ = 1/√(1-β²)`.
- **Question:** Why does raising `eccentricity` in `grav_wave` shorten the inspiral and increase `Chirp Rate`? In `precession`, why does `s2_star` (`eccentricity = 0.884`) accumulate a larger advance per orbit than Mercury even at smaller `gr_strength`? At what `β` does `Gamma` reach `3.2`, and how does the forward `Doppler Factor` scale with `β`?

## 4. Tips & Common Pitfalls

- **Watch metrics, not just trails.** Energy drift near `0%` in `orbital3d`/`nbody` confirms healthy symplectic integration; large `dt`, high `time_scale`, or large Barnes–Hut `theta` degrade accuracy.
- **Live vs. reset parameters.** In `orbital3d`, changing `preset`, `count`, or `gravity` resets the simulation; `softening`, `dt`, `time_scale`, `trail_length`, and camera controls apply live. In `nbody`, changing `gravity` live does not recompute preset orbital speeds—reset after changing it.
- **Softening is not a collision.** Bodies in `nbody` and `orbital3d` pass through each other; softening only smooths short-range forces. Raising it too high blurs close encounters and changes reported potential energy.
- **Stub/static caveats.** `blackhole` is a static analytic thin-lens render (`step()` is a no-op), so use sliders, pan, and zoom rather than waiting for animation. In `orbital_resonance`, `eccentricity` (Asteroid Spread) is stored but does not currently alter asteroid initial velocities; `seed` in `three_body`/`precession` is deterministic and does not change initial conditions.
- **Model scope.** `spiral_galaxy` is a fixed logarithmic-potential density-wave toy with pre-biased arms, not self-gravitating N-body; `precession` uses a `1/r⁴` correction rather than full Schwarzschild geodesics; `grav_wave` uses a Newtonian Peters inspiral with a hard merger cutoff and automatic reset; `blackhole` uses thin-lens screen-space remapping rather than ray-traced null geodesics.

## 5. Related Docs

- [N-Body Gravity (`nbody`)](../sims-en/nbody.md)
- [3D Orbital Mechanics (`orbital3d`)](../sims-en/orbital3d.md)
- [Three-Body Problem (`three_body`)](../sims-en/three_body.md)
- [Spiral Galaxy Density Waves (`spiral_galaxy`)](../sims-en/spiral_galaxy.md)
- [Gravitational Lensing (`blackhole`)](../sims-en/blackhole.md)
- [Orbital Precession (`precession`)](../sims-en/precession.md)
- [Gravitational Wave Chirp (`grav_wave`)](../sims-en/grav_wave.md)
- [Special Relativity Doppler (`relativity`)](../sims-en/relativity.md)
- Orbital Resonances source: [`crates/aether-core/src/sims/orbital_resonance.rs`](../../crates/aether-core/src/sims/orbital_resonance.rs)
