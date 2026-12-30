# Fields, Plasma, Optics & Waves

Welcome to the fields-and-optics tour of the Aether computational physics studio. In this guide you will move from static electric potentials to charged-particle orbits, collective plasma instabilities, magnetohydrodynamics, ray and Fourier optics, magnons, seismic elastic waves, and magnetic chaos — all running live in your browser via Rust + WebAssembly.

## What You Will Learn

By the end of this tutorial you will be able to:
- Read equipotential contours, electric field vectors, and conductor screening in 2D Poisson/Laplace problems.
- Distinguish single-particle guiding-center motion (`ExB` drift, magnetic mirrors) from self-consistent plasma dynamics (`PIC`, `MHD`).
- Compare geometric ray tracing with FFT-based Fraunhofer and Fresnel diffraction patterns.
- Tune Landau-Lifshitz-Gilbert spin dynamics to hit ferromagnetic resonance and inspect domain walls.
- Interpret P/S seismic wave fronts across layered crusts and basins, and explore sensitive dependence on initial conditions with a magnetic pendulum.

## Setup & Interface (English / Vietnamese)

Open Aether in any modern browser and select a simulation from the catalog by category (`Electromagnetism`, `Plasma`, `Optics`, `Magnetism`, `Geophysics`, `Chaos`).

- **Canvas**: Left-click, drag, or scroll directly on the viewport where supported by the sim.
- **Controls panel**: Adjust presets, sliders, dropdowns, and toggles in real time. Press **Reset** (or reselect a preset) to reinitialize the state.
- **Metrics panel**: Displays live diagnostics (energies, residuals, cyclotron radius, fringe counts, wave-front radii, etc.).
- **Phenomenon & Explanation panel**: Toggle the language selector between **English** and **Tiếng Việt** to read the physical phenomenon, governing equations, and variable glossary alongside your active run.
- **Colormaps**: Field-based sims default to `coolwarm`, `copper`, or `inferno`; switch colormaps in the viewer toolbar to inspect faint gradients.

---

## Guided Exercises

### Exercise 1 — Electrostatic Screening & Capacitors (`electrostatic`)

1. Open **2D Electrostatics** and choose preset **Faraday Cage** (`faraday_cage`).
2. Set **Display Mode** to `Equipotential Bands` and leave **Field Vectors** enabled. Increase **SOR Iterations/Step** to `40` if the residual is still settling.
3. Observe: the positive charge sits inside a grounded conductor box (`φ = 0`). Equipotential bands hug the inner wall, and the exterior potential stays nearly flat while **Total Field Energy** stabilizes.
4. Switch **Display Mode** to `Field Magnitude`. Drag the interior charge closer to one wall (left-click and drag) and observe the local field spike near the closest conductor edge.
5. Next, select preset **Capacitor** (`capacitor`), switch to **Equipotential Bands**, and compare the uniform parallel-plate interior with the fringing fields near the plate ends.
6. **Mechanism**: The solver relaxes `∇²φ = -ρ/ε₀` via Successive Over-Relaxation (SOR) and derives `E = -∇φ`. Grounded conductor cells pin `φ = 0`; free charges move freely, or right-click on the canvas to paint/erase grounded conductor cells yourself.
7. **Question**: Why does **Max |Potential|** stay bounded inside a grounded Faraday cage even if you add a second positive charge inside it?

### Exercise 2 — Guiding Centers, Plasma Instabilities & MHD (`plasma`, `plasma_pic`, `mhd`)

1. Open **Charged Particle Plasma** and load preset **ExB Drift** (`exb`, `B = 1.0 T`, `E = 0.6 V/m`). Watch the particles trace cycloidal loops whose net guiding-center drift is perpendicular to both `E` and `B`.
2. Raise **Magnetic Field B** to `2.0 T` and lower **Electric Field E** to `0.2 V/m`. Observe the **Cyclotron r_c** and **Cyclotron ω_c** metrics update; tighter gyro-orbits reduce the drift excursion.
3. Switch to preset **Magnetic Mirror** (`mirror`, `B = 1.2 T`) and then **Penning Trap** (`penning`, `B = 1.6 T`, `E = 0.8 V/m`). Click on the canvas to inject a local velocity kick and watch trapped particles bounce or orbit.
4. Open **Plasma PIC (1D)** and run preset **Landau Damping** (`landau`, `Temperature = 1.0`). Watch the coherent sinusoidal electric field (amber curve) decay as particles phase-mix in the phase-space plot, while **Field Energy** drops even though **Total Energy** is conserved.
5. Switch to preset **Two-Stream Instability** (`two_stream`, `Temperature = 0.05`). Observe the counter-streaming beams (`±0.9`) bunch into phase-space vortices as **Field Energy** grows rapidly.
6. Try **Plasma Oscillation** (`plasma_osc`) and watch the charge density oscillate near the plasma frequency `ω_p = √(q n₀ / (m L))`.
7. Open **Magnetohydrodynamics** with preset **Orszag-Tang Vortex** (`orszag_tang`, `Resistivity η = 0.002`, `Viscosity ν = 0.002`, `Alfven Speed = 1.0`). Cycle the **View** dropdown across `Current j`, `Vorticity ω`, and `|B| Field` as thin current sheets form.
8. Raise **Resistivity η** to `0.02` and compare how magnetic reconnection smooths sharp current structures; check that **div B residual** remains near machine precision.
9. **Question**: In `plasma_pic`, how can **Total Energy** remain nearly constant during Landau damping while **Field Energy** falls? Where does the missing field energy go?

### Exercise 3 — Geometric & Fourier Optics (`rayoptics`, `fourier_optics`)

1. Open **Ray Optics Lab** and run preset **Convex Lens Focus** (`convex_lens`, `Lens Focal = 0.22`, `Rays = 9`). Notice parallel rays from the source converge at the marked amber focal points. Drag the lens or source to test `1/f = 1/d_o + 1/d_i` and watch **Focal Estimate** change.
2. Switch to **Prism Rainbow Dispersion** (`prism`, `Dispersion = 0.04`) and increase **Dispersion** to `0.10`. Observe the spectral fan widen and track **Dispersion Angle** in the metrics panel.
3. Load **Total Internal Reflection** (`tir`, `Show Normals` on) and inspect how rays past the critical angle `θ_c = arcsin(1/1.5) ≈ 41.8°` reflect completely back into the medium.
4. Open **Fourier Optics & Diffraction** and run preset **Single Slit** (`single_slit`, `Mode = fraunhofer`, `Wavelength = 1.5 µm`, `Slit Width = 0.25`). Narrow **Slit Width** to `0.10` and watch the central diffraction maximum widen while **First Minimum** and **Central Width** grow.
5. Switch to preset **Double Slit** (`double_slit`, `Mode = fresnel`, `Slit Separation = 0.45`, `Propagation z = 30`). Toggle **Mode** between `fresnel` (near-field diffraction envelope) and `fraunhofer` (far-field interference fringes), and vary **Slit Separation** and **Wavelength** to verify fringe spacing scales with `λ z / d`.
6. Explore **Airy Disk** (`airy_disk`) and **Diffraction Grating** (`grating`) to see circular and multi-order symmetry; adjust **Log Gain** if outer orders look faint.
7. **Question**: In `fourier_optics`, doubling the slit width halves the central diffraction envelope width. What does that tell you about the Fourier-transform relationship between aperture width and far-field spread?

### Exercise 4 — Spin Waves & Magnons (`spin_wave`)

1. Open **Spin Waves & Magnons** and load preset **Ferromagnetic Resonance** (`ferromagnetic_resonance`: `Exchange J = 0.4`, `Field B = 1.0`, `Anisotropy K = 0.1`, `Damping α = 0.01`, `Drive Amp = 0.35`, `Drive Freq = 1.0`).
2. Observe uniform precession across the 1D spin chain, steady **Mz magnetization**, and low **|s| norm error**.
3. Sweep **Drive Freq** down to `0.5` and up to `1.8`, then lower **Damping α** to `0.002`. Notice precession amplitude peaks near the natural Larmor frequency set by `Field B` and anisotropy.
4. Load **Domain Wall** (`domain_wall`) and adjust **Exchange J** and **Anisotropy K**. Observe **Domain wall width** sharpen as anisotropy grows relative to exchange stiffness.
5. Test **Antiferromagnetic Chain** (`antiferromagnetic`, `J = -1.0`) to see staggered spin alignment, then **Spin Glass** (`spin_glass`) to see frustrated random bonds. Click and drag on the chain to twist local spins.
6. **Question**: Why does reducing **Damping α** sharpen resonance while making the precession ring for much longer after you change the drive?

### Exercise 5 — Seismic Elastic Waves & Magnetic Pendulum Chaos (`seismic`, `magnetic_pendulum`)

1. Open **2D Seismic Elastic Waves** and load preset **Lamb's Problem** (`lamb`: homogeneous half-space, `P-Wave Speed = 140 cell/s`, `S-Wave Speed = 80 cell/s`, `Damping = 0.02`). Watch the faster P-wave front outrun the slower S-wave front; compare **P Front Radius** and **S Front Radius**.
2. Switch to **Layered Crust** (`layered`, `Layer Depth = 0.45`, `Layer Contrast = 1.7`) and observe reflections and refractions at the horizontal velocity discontinuity.
3. Load **Basin Amplification** (`basin`, `Layer Depth = 0.6`, `Layer Contrast = 1.8`, `Damping = 0.04`). Notice the slow low-velocity elliptical basin traps energy, producing prolonged oscillations and higher **Max Amplitude**.
4. Click on the canvas to fire your own pulse and test **Fault Rupture** (`fault`).
5. Open **Magnetic Pendulum Chaos** and choose preset **Fractal Basins** (`fractal_basins`, `Magnet Strength = 5.0`, `Damping = 0.02`, `Show Basins` on). The red, green, and blue dots map which of the three magnets captures each starting point.
6. Compare with **Two Magnets** (`two_magnets`) and **Driven Swirl** (`driven_swirl`). Click near a basin boundary to drop the bob with a tiny perturbation and watch it jump unpredictably to another magnet.
7. **Question**: What happens to the fractal basin boundaries as you increase **Damping**? How does dissipation simplify the fate of trajectories near the separatrix?

---

## Tips & Common Pitfalls

- **Let electrostatic solvers converge**: `electrostatic` relaxes iteratively with SOR. If contours look jagged after dragging a charge, raise **SOR Iterations/Step** (e.g., `40–80`) until **Solver Residual** drops.
- **Don't confuse drift with free motion**: In `plasma`, `ExB Drift` wraps particles across the periodic box; click once to kick a particle and compare its gyro-radius against the **Cyclotron r_c** metric.
- **Check `Time Scale` vs `dt`**: In `plasma`, `plasma_pic`, `mhd`, and `seismic`, raising `Time Scale` multiplies effective substepping. If a simulation blows up or stutters, lower `Time Scale` or `Substep dt`.
- **Fourier optics contrast**: Bright central peaks can hide side lobes; increase **Log Gain** to reveal higher diffraction orders and Airy rings.
- **Spin-wave spin norm**: Watch **|s| norm error** in `spin_wave`; it should remain near `1e-6` or smaller. Very large `Time Scale` values can degrade accuracy.
- **Seismic stability**: Keep **S-Wave Speed** below **P-Wave Speed** (roughly `0.35–0.68 × vp`) and leave **Damping** above `0.02` for clean snapshots.

## Related Docs

- Sim references: [2D Electrostatics](../sims-en/electrostatic.md) · [Charged Particle Plasma](../sims-en/plasma.md) · [Plasma PIC (1D)](../sims-en/plasma_pic.md) · [Magnetohydrodynamics](../sims-en/mhd.md)
- Optics & waves: [Ray Optics Lab](../sims-en/rayoptics.md) · [Fourier Optics & Diffraction](../sims-en/fourier_optics.md) · [Spin Waves & Magnons](../sims-en/spin_wave.md)
- Geophysics & chaos: [2D Seismic Elastic Waves](../sims-en/seismic.md) · [Magnetic Pendulum Chaos](../sims-en/magnetic_pendulum.md)
