# Waves & Optics — Exercises

Hands-on problems for the wave, soliton, electromagnetism, acoustics, and optics simulations in Aether. Each item lists the simulation, preset, parameter changes, and diagnostic metric to read before consulting the answer.

## Tier 1 — Conceptual

### 1. Double-slit interference and frequency scaling
**Question:** Why do two coherent slits produce alternating high- and low-amplitude lobes downstream, and what happens to fringe spacing when the source frequency doubles at fixed wave speed?
**Aether:** Open **Wave Interference** → preset **Double Slit** (`c = 150 cell/s`, `f = 1.4 Hz`, `γ = 0.22 1/s`). Read **Wavelength** (`c/f ≈ 107.1 cell`), then raise **Source Freq f** to `2.8 Hz` and read **Wavelength** (`≈ 53.6 cell`).
**Answer:** Each slit acts as a coherent Huygens source; path-length difference `Δr = d sin θ` gives maxima at `mλ` and minima at `(m + ½)λ`. Doubling `f` at fixed `c` halves `λ`, compressing fringe spacing and doubling the number of lobes across the tank.

### 2. Slowing and reflection in a dielectric
**Question:** In a 1D medium with relative permittivity `ε = n²`, why does an EM pulse slow inside the slab and split at the boundary, while electric and magnetic energies stay balanced in vacuum?
**Aether:** Open **1D Maxwell EM Waves** → preset **Dielectric Slab** (`Index n = 2.0`, `Slab Width = 60`, Gaussian Pulse). Read **E Energy**, **B Energy**, **Reflection**, and **Transmission**.
**Answer:** Maxwell's equations give wave speed `c/n` inside the slab and a Fresnel impedance jump at the interface, reflecting part of the pulse and transmitting the rest. In a 1D traveling vacuum wave `|E| = c|B|`, so electric and magnetic energy densities are equal (`E Energy ≈ B Energy`).

### 3. Gravity–capillary dispersion of ocean waves
**Question:** In `ω² = gk + σk³`, which restoring force dominates long swell versus short ripples, and how does wavelength set the wave period?
**Aether:** Open **Nonlinear Ocean Waves** → compare presets **Capillary Ripples** (`Wavelength = 5 m`, `Capillary = 0.15`) and **Swell** (`Wavelength = 48 m`, `Capillary = 0.074`); read **Period** and **Steepness**.
**Answer:** Gravity (`gk`) dominates long waves; surface tension (`σk³`) dominates very short wavelengths. Longer waves have smaller `ω` and longer period (`≈ 5.54 s` for swell vs `≈ 1.77 s` for 5 m ripples). Lowering **Gravity** toward `0` isolates capillary waves, where `ω ∝ k^{3/2}`.

### 4. Why sand marks nodal lines on a Chladni plate
**Question:** Why does sand collect along dark nodal lines of a standing plate mode instead of at the vibrating antinodes?
**Aether:** Open **Chladni Plate Modes** → preset **Rectangular Modes** (`Rect (3, 4)`); watch **Sand Concentration** climb as particles settle and read **Nodal Fraction**.
**Answer:** Antinodes have maximum acceleration and eject sand; nodes have zero displacement (`ψ = 0`), so sand settles there. For `sin(3πx)sin(4πy)`, `m − 1 = 2` interior vertical and `n − 1 = 3` interior horizontal nodal lines form.

## Tier 2 — Applied on Aether

### 5. KdV soliton speed and elastic collision
**Question:** Why does the taller soliton overtake the shorter one, and which quantities survive their collision?
**Aether:** Open **KdV Solitons** → preset **Two-Soliton Collision** (`Soliton 1 Amp = 1.4`, `Soliton 2 Amp = 0.7`, `Dispersion = 1.0`, `Nonlinearity = 1.0`, `Damping = 0.0`). Read **Max Amplitude**, **L2 Norm**, **Mass**, and **Peaks** before and after the crossing; then try **Single Soliton** with **Dispersion** `1.0` vs `2.0`.
**Answer:** Soliton speed is `v = 2·disp·nl·A`, so `A = 1.4` travels twice as fast as `A = 0.7` and catches it. KdV solitons collide elastically: they re-emerge with a phase shift while **Max Amplitude** (`≈ 1.4`), **L2 Norm**, **Mass**, and **Peaks** (`2`) are preserved. Doubling **Dispersion** doubles the speed.

### 6. Impedance mismatch and Fresnel reflection
**Question:** How does raising refractive index contrast `n` from `2.0` to `3.5` change energy partitioning across a 1D slab?
**Aether:** Open **1D Maxwell EM Waves** → compare preset **Dielectric Slab** (`n = 2.0`, `slab = 60`) with **Impedance Mismatch** (`n = 3.5`, `slab = 30`, `pulse_width = 10`). Let the pulse clear the slab, then read **Reflection** and **Transmission**.
**Answer:** Single-interface normal-incidence power reflectivity is `R = ((n − 1)/(n + 1))²` (`≈ 11.1%` at `n = 2.0`, `≈ 30.9%` at `n = 3.5`). Multiple internal slab reflections interfere, increasing total **Reflection** and decreasing **Transmission** for larger impedance contrast.

### 7. Aperture width versus diffraction spread
**Question:** How does narrowing a slit affect far-field diffraction, and how does a circular aperture change the pattern?
**Aether:** Open **Fourier Optics & Diffraction** → preset **Single Slit** (Fraunhofer, `Slit Width = 0.25`). Read **Central Width** and **First Minimum**, lower **Slit Width** to `0.10`, then switch to **Airy Disk** (`Slit Width = 0.30`).
**Answer:** Far-field intensity is `|FFT(aperture)|²`, so angular width scales as `λ/a`: narrowing the slit widens the central lobe and pushes **First Minimum** outward. A circular aperture produces the 2D Airy pattern `(J₁(kr)/kr)²` with a bright central disk and concentric rings.

### 8. Prism dispersion, total internal reflection, and thin lens
**Question:** How do wavelength dispersion and critical angle govern ray splitting and internal reflection in geometric optics?
**Aether:** Open **Ray Optics Lab** → preset **Prism Rainbow Dispersion** (`Dispersion = 0.04`, `Rays = 9`); read **Dispersion Angle**, then set **Dispersion** to `0.10` and `0.0`. Inspect **Total Internal Reflection** (`n = 1.50`) for **Max Bounces**, and **Convex Lens Focus** (`Lens Focal = 0.22`) for **Focal Estimate**.
**Answer:** Refraction obeys `n₁ sin θ₁ = n₂ sin θ₂`; higher dispersion spreads the refractive index across wavelengths and enlarges **Dispersion Angle** (`0` collapses the rainbow). For glass `n = 1.50`, `θ_c = arcsin(1/1.5) ≈ 41.8°`: rays beyond `θ_c` reflect internally. In the lens scene, rays converge at `f =` **Focal Estimate** (`0.22 u`).

## Tier 3 — Advanced & Extensions

### 9. 2D Maxwell dielectric lens and waveguide guiding
**Question:** How do high-permittivity structures focus and confine 2D TMz waves, and why compare `Ez`, `Hy`, and `Energy Density` views?
**Aether:** Open **2D Maxwell FDTD** → preset **Dielectric Lens** (`Source Frequency = 12`, `Background εr = 1.0`, `Obstacle εr = 4.0`, Continuous Wave). Read **Field Energy** and **Max |Ez|**, cycle **View Mode** through **Electric Field Ez**, **Magnetic Field Hy**, and **Energy Density**, then try **Waveguide** and set **Obstacle εr** equal to **Background εr**.
**Answer:** A high-`εr` lens slows the center of the wavefront relative to the edges (`c/√εr`), curving rays inward to focus; in **Waveguide**, high-`εr` cladding confines `Ez` to the low-`εr` core. `Ez` shows phase oscillations, `Hy` highlights transverse magnetic structure, and **Energy Density** (`Ez² + Hx² + Hy²`) tracks guided power; matching `εr` removes the structure's contrast.

### 10. Sine-Gordon kinks versus dispersive phonons
**Question:** Why does a topological kink keep its shape after collision while a phonon packet spreads, and how does the mass term change both?
**Aether:** Open **Sine-Gordon Solitons** → preset **Kink-Antikink Collision** (`Wave Speed = 1.0`, `Mass Term = 1.0`, `Initial Velocity = 0.4`, `Damping = 0.0`); read **Soliton Energy**, **Kink Count**, and **Speed**. Compare **Phonon Wave Packet** and **Breather Oscillation**, then raise **Mass Term** to `2.0` and test **Damping** `0.15`.
**Answer:** A kink balances nonlinearity and dispersion with width `1/√m` and relativistic factor `γ = (1 − v²/c²)^{-1/2}`, allowing elastic rebound or breather capture. Small-amplitude phonons follow `ω = √(c²k² + m)`, so different `k` travel at different group velocities and the packet disperses. Larger **Mass Term** shortens kink width and speeds up breather oscillations; **Damping** drains **Soliton Energy**.

### 11. Elastic P/S wavefronts and sedimentary basin amplification
**Question:** Why do seismic sources emit two concentric wavefronts, and why does a soft basin amplify ground motion?
**Aether:** Open **2D Seismic Elastic Waves** → compare **Earthquake Point Source** (`P-Wave Speed = 140 cell/s`, `S-Wave Speed = 80 cell/s`) and **Basin Amplification** (`P = 150`, `S = 86`, basin speed `0.42×`). Read **P Front Radius**, **S Front Radius**, **Max Amplitude**, **Energy**, and **Layers**.
**Answer:** Elastic equations support compressional P waves (`vp`) and shear S waves (`vs`), so P leads S with ratio `r_P/r_S = vp/vs = 1.75`. The low-velocity basin creates an impedance contrast that refracts and traps wave energy inside slow sediments, boosting **Max Amplitude** and extending **Energy** dwell time.

### 12. Nonlinear ocean steepness, rogue waves, and impulse wakes
**Question:** How does wave steepness couple amplitude to breaking risk, and how does **Wave Energy** scale with wave height?
**Aether:** Open **Nonlinear Ocean Waves** → preset **Rogue Wave** (`Wave Height = 2.6 m`, `Wavelength = 36 m`, `Wind Speed = 14 m/s`); read **Steepness** and **Wave Energy**. Halve **Wave Height** to `1.3 m` and compare, then inspect **Ship Wake** or click the canvas to inject a circular impulse ring.
**Answer:** Steepness is `h·k = 2πh/λ`, measuring wave slope before crests break (`≈ 0.45` at `2.6 m`, `36 m`). Because **Wave Energy** sums `½g a_i²`, halving **Wave Height** cuts energy by roughly a factor of four while steepness halves, visibly reducing foam in the slope-based renderer. Canvas impulses launch a localized ring packet expanding over `~6 s`.
