# Astronomy & Gravitational Physics Exercises

Aether provides nine interactive simulations covering celestial mechanics, astrophysics, and relativistic gravity: **N-Body Gravity**, **3D Orbital Mechanics**, **Three-Body Problem**, **Orbital Resonances**, **Spiral Galaxy Density Waves**, **Gravitational Lensing**, **Orbital Precession**, **Gravitational Wave Chirp**, and **Special Relativity Doppler**. Each exercise below pairs an analytical question with concrete UI steps, presets, and metrics.

---

## Tier 1: Conceptual Foundations

### 1. Conservation and Symplectic Integration in N-Body Systems
**Question:** Why does Aether's N-Body simulation use a kick-drift-kick leapfrog step rather than plain Euler integration, and what diagnostic reveals the difference?
**Steps:** Open **N-Body Gravity**, choose preset **Figure-8 Choreography** (`figure_eight`), run 500 steps, and read **Total E**, **Energy Drift**, **Virial Ratio**, and **COM Drift**. Then raise **Time Step** (`dt`) to `0.02` and compare.
**Answer:** Leapfrog is symplectic and time-reversible, so phase-space volume is preserved and energy error remains bounded and oscillatory instead of secularly drifting. In contrast, explicit Euler systematically injects energy. Because mutual gravitational forces are symmetric (`F_ij = -F_ji`) and the figure-8 starts with zero net momentum, **COM Drift** and **Momentum** stay near zero while **Total E** stays nearly constant until `dt` is too large for close approaches.

### 2. Why a Flat Rotation Curve Implies Dark Matter
**Question:** If nearly all galactic mass were concentrated in the visible disk and bulge, how should orbital speed scale with radius, and how does Aether model the observed flat curve?
**Steps:** Open **Spiral Galaxy Density Waves**, select preset **Grand Design** (`grand_design`), let it evolve, and read **Mean Radius**, **Arm Contrast**, and **Energy**.
**Answer:** In Newtonian gravity, orbital speed outside a centrally concentrated mass follows Kepler's law `v_c = sqrt(GM/r) ∝ r^(-1/2)`. Observed spiral galaxies instead keep `v_c` roughly constant to large radii. Aether uses the logarithmic potential `Φ = v_c² ln(r)`, producing `a_r = -v_c²/r` and a constant circular speed `v_c = 1`, representing the dark-matter halo. Spiral arms persist as Lin-Shu density waves rotating at **Pattern Speed** rather than material structures wrapping up.

### 3. Closed vs. Precessing Orbits
**Question:** Why is a purely Newtonian `1/r²` potential special for bound orbits, and what breaks orbital closure?
**Steps:** Open **Orbital Precession**, run preset **Newtonian Control** (`newtonian_control`) for several orbits, then switch to **Mercury** (`mercury`). Compare **Perihelion Advance**, **Eccentricity**, and **Orbital Period**.
**Answer:** Bertrand's theorem guarantees closed elliptical orbits only for `1/r` (gravity) and `r²` (harmonic) central potentials. In **Newtonian Control** (`GR Strength = 0`), the perihelion stays fixed (**Perihelion Advance** ≈ `0°`). Adding a relativistic `-g·GM·h² r / r⁵` correction (approximating general relativity's extra inverse-cube curvature term) breaks closure and rotates the ellipse each orbit.

---

## Tier 2: Applied Experiments in Aether

### 4. Virialization of a Sub-Virial Star Cluster
**Question:** Starting a self-gravitating star cluster below virial equilibrium (`2K/|W| < 1`), how do potential energy, kinetic energy, and the virial ratio evolve?
**Steps:** Open **N-Body Gravity**, apply **Plummer Cluster** (`plummer_cluster`, `count = 240`, `softening = 0.3`), and monitor **Kinetic E**, **Potential E**, **Virial Ratio** (`2K/|W|`), and **Energy Drift**.
**Answer:** The cluster is initialized at `0.7` of circular speed, so `2K/|W| < 1`. Gravity pulls the core inward, converting **Potential E** into **Kinetic E** during violent relaxation. As the core rebounds and outer stars expand, **Virial Ratio** rises toward `≈ 1` (the scalar virial theorem `2K + W = 0` for a bound steady cluster), while **Total E** remains nearly conserved. Test sensitivity to `dt` and `softening`; too-small softening or large `dt` increases **Energy Drift** during core collapse.

### 5. Three-Body Choreography vs. Chaos
**Question:** What distinguishes the periodic figure-8 orbit from the Pythagorean `3-4-5` zero-velocity problem?
**Steps:** Open **Three-Body Problem**. Run **Figure-Eight Choreography** (`figure_eight`) with `softening = 0.01` for ~400 steps and note **Energy** (`E/E0`), **Momentum**, and **Min Distance**. Then switch to **Pythagorean Problem** (`burrau`, masses `3, 4, 5` at zero velocity) and watch **Min Distance** and **Energy**.
**Answer:** **Figure-Eight** is an exact equal-mass periodic solution: all three bodies trace one figure-8 curve in phase, **Energy** stays `≈ 1.000`, **Momentum** stays near `0`, and **Min Distance** oscillates smoothly without close approaches. In **Burrau**, all three masses start at rest and fall toward their common center, triggering chaotic close encounters; **Min Distance** plunges repeatedly and **Energy** fluctuates more if `softening` is too large (`0.05` default) or `time_scale` is high. Click near a body to add an impulse and observe how slight perturbations break repeatability.

### 6. Mean-Motion Resonances and Kirkwood Gaps
**Question:** At what radius does a `2:1` or `3:1` exterior mean-motion resonance with a planet of orbital radius `R_p` occur, and how do Trojans stay trapped?
**Steps:** Open **Orbital Resonances**. Select **Kirkwood Gaps** (`kirkwood`, `planet_radius = 2.5`, `planet_mass = 0.001`) and note the four faint resonance rings (`3:1`, `5:2`, `7:3`, `2:1`) and **Resonant Fraction** / **Escaped Fraction**. Then switch to **Trojan Clouds** (`trojan`) and observe the asteroid cluster leading/trailing the planet by `60°` (`L4`/`L5`).
**Answer:** By Kepler's third law, `P ∝ r^(3/2)`, so a `k:1` exterior resonance (`P_p / P_a = k`) occurs at `r = R_p / k^(2/3)`: for `R_p = 2.5`, the `3:1` ring sits at `r ≈ 1.20` and `2:1` at `r ≈ 1.57`. Repeated conjunctions at the same orbital phase pump asteroid eccentricity until orbits cross or scatter (`Escaped Fraction` increases; escaped asteroids respawn at their initial radius). In **Trojan Clouds**, the planet's mass and the Sun's mass balance at the equilateral Lagrange points `L4`/`L5` (`±60°` from the planet), forming horseshoe/tadpole librations around `θ = ±π/3`.

### 7. Relativistic Doppler Beaming and Time Dilation
**Question:** For a source moving at `β = v/c = 0.8`, what are the forward Doppler factor `D`, Lorentz factor `γ`, and clock ratio?
**Steps:** Open **Special Relativity Doppler**, apply **Twin Clock** (`twin_clock`, `beta = 0.8`, `view_mode = clocks`), and read **Doppler Factor**, **Gamma**, and **Time Dilation**. Then switch to **Relativistic Jet** (`relativistic_jet`, `beta = 0.92`, `view_mode = doppler`) and inspect the color asymmetry and forward wavefront bunching.
**Answer:** `γ = 1 / sqrt(1 - β²) = 1 / 0.6 ≈ 1.6667` (matching **Gamma** and **Time Dilation**). Forward Doppler factor `D = sqrt((1 + β)/(1 - β)) = sqrt(9) = 3.0`, while backward is `1/3`. At `β = 0.92`, `γ ≈ 2.552` and `D ≈ 4.90`, strongly beaming radiation ahead and blue-shifting leading wavefronts while red-shifting trailing ones.

### 8. Gravitational Wave Chirp from Compact Binary Inspiral
**Question:** How do gravitational-wave frequency and strain evolve as a compact binary loses orbital separation?
**Steps:** Open **Gravitational Wave Chirp**, choose **Chirp** (`chirp`, `m1 = 0.8`, `m2 = 0.7`, `e = 0`, `time_scale = 2.0`) and watch the waveform strip and **GW Frequency**, **Chirp Rate**, **Separation**, and **Strain Amplitude**. Then compare with **Ringdown** (`ringdown`).
**Answer:** Quadrupole radiation carries energy and angular momentum away, shrinking separation `a` (`da/dt ∝ -m1 m2 M / a³`). By Kepler's law, `f_orb ∝ a^(-3/2)` and GW frequency is twice orbital frequency (`f_GW = 2 f_orb`), so as `a` drops from `0.95` toward `0.28`, **GW Frequency** sweeps upward (chirp) and **Chirp Rate** accelerates. **Strain Amplitude** grows as `1/(a·D)`, then after merger enters exponential ringdown decay (`exp(-2.5 t)`).

---

## Tier 3: Advanced Extensions

### 9. Schwarzschild Shadow Scaling and Lensing Deflection
**Question:** How does the shadow radius and light deflection depend on black hole mass (`Rs`), and why does **Extreme Shadow** differ from **Starfield Lens**?
**Steps:** Open **Gravitational Lensing**. Compare **Starfield Lens** (`starfield_lens`, `mass = 1.0`) and **Extreme Shadow** (`extreme_shadow`, `mass = 2.2`, `zoom = 1.35`). Read **Lensing Deflection**, **Shadow Radius**, **Disk Flux**, and toggle **Photon Ring**. Then try **Accretion Disk** (`accretion_disk`) and vary **Doppler Shift**.
**Answer:** In the sim, `Rs ∝ mass`, the shadow boundary is set by the critical impact parameter `b_crit = (3√3/2) Rs ≈ 2.598 Rs`, and the reported **Lensing Deflection** scales as `4 Rs` (in radians). Increasing `mass` from `1.0` to `2.2` increases **Shadow Radius** roughly proportionally to `mass × camera_zoom` and deflection from `~32.1°` to `~70.6°`. The thin bright ring just outside the shadow is the **Photon Ring** (photons orbiting near `1.5 Rs`). In **Accretion Disk**, orbital motion produces Doppler beaming/asymmetry across the inner edge (`inner = 2.6 Rs`), tunable via **Doppler Shift**.

### 10. Density-Wave Contrast vs. Galactic Perturbation
**Question:** How do arm count, pitch angle, and perturbation strength affect **Arm Contrast**, and what happens when a satellite perturbs the disk?
**Steps:** Open **Spiral Galaxy Density Waves**. Compare **Grand Design** (`grand_design`: 2 arms, pitch `18°`, perturbation `0.35`) with **Flocculent** (`flocculent`: 6 arms, pitch `32°`) and **M51 Interaction** (`m51_interaction`: satellite companion at `(2.2, 1.4)`). Lower **Perturbation** to `0.0` and read **Arm Contrast**.
**Answer:** **Arm Contrast** measures the density modulation across angular phase bins (`(max - min)/max`). With `perturbation = 0`, stars remain on smooth circular orbits (`v_c = 1`) and **Arm Contrast** collapses toward the initial seed value and diffuses as differential rotation shears it. Nonzero perturbation maintains the logarithmic spiral potential `cos(m(θ - Ω_p t) - k ln r)`. **Flocculent**'s 6 arms and larger pitch angle (`32°`) spread the wave across more azimuthal lobes, whereas **M51 Interaction** adds a moving point mass that triggers transient tidal bridges and density waves.

### 11. Fitting Relativistic Precession Dependence on Eccentricity and GR Strength
**Question:** Does perihelion advance per orbit depend more strongly on `gr_strength` or on orbital `eccentricity`, and what happens to the orbit at high eccentricity (`S2 Star`)?
**Steps:** Open **Orbital Precession**. Run **S2 Star** (`s2_star`, `ecc = 0.884`, `gr = 0.008`) and **Mercury** (`mercury`, `ecc = 0.2056`, `gr = 0.015`). Record **Perihelion Advance**, **Orbital Period**, and **Eccentricity** after several orbits; then set **GR Strength** to `0.05` on `mercury` and compare.
**Answer:** The extra `1/r⁴` force scales linearly with `gr_strength` and grows sharply near perihelion `r_p = a(1 - e)`. For small `gr`, the advance per orbit scales roughly as `Δω ∝ gr / (a(1 - e²))` (increasing with eccentricity and `gr`, and decreasing with semi-major axis `a`). Thus **S2 Star** with `e = 0.884` has a tiny perihelion distance despite `gr = 0.008`, producing a visible rosette; increasing `gr` on **Mercury** widens the angular step between successive orange perihelion markers (**Perihelion Advance** rises linearly with `gr`).

### 12. Hierarchical Three-Body Stability and Escape Energy
**Question:** In the **Hierarchical Binary** preset, why does the distant third body remain bound while an injected kick can destabilize the system?
**Steps:** Open **Three-Body Problem**, apply **Hierarchical Binary** (`hierarchical`), record **Energy**, **Momentum**, and **Min Distance** over ~400 steps. Then switch to **Chaotic Scattering** (`chaotic`) or inject an impulse by clicking near a mass.
**Answer:** In **Hierarchical Binary**, two close equal masses orbit at separation `2` while a third orbits at radius `3` with matched tangential speed; as long as the outer pericenter is much larger than the inner binary semi-major axis (`r_out ≫ a_in`), the system acts as an effective Kepler two-body problem and stays stable with **Energy** near `1.0`. Once perturbations make outer pericenter comparable to inner separation, three-body resonance transfers energy between inner and outer orbits, driving ejection of the lightest body (leaving total **Energy** of the surviving binary more negative while momentum stays conserved).
