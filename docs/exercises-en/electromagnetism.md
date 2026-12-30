# Electromagnetism & Plasma Exercises

Worked exercises and guided explorations for Aether's electromagnetism, plasma, and magnetism simulations. Each prompt lists the simulation, preset, controls to adjust, and metrics to read.

## Tier 1 — Conceptual

### 1. Equipotentials and field concentration (`electrostatic`)
**Question:** Why are electric field vectors perpendicular to equipotential contours, and where does the field concentrate in a parallel-plate geometry?
**Steps:** Open **2D Electrostatics**, select preset **Capacitor**, set Display Mode to **Equipotential Bands**, and enable **Field Vectors**. Read **Max |Potential|** and inspect band spacing between the plates and at their ends.
**Answer:** Because $\mathbf{E} = -\nabla\phi$, field arrows point downhill in potential and orthogonal to constant-$\phi$ contours. Between the plates (fixed at $+0.6$ and $-0.6$), equipotential bands are evenly spaced; near the plate ends the bands crowd together, showing fringing fields with high $|\mathbf{E}|$ and curvature.

### 2. Faraday shielding and uniqueness (`electrostatic`)
**Question:** Why does a closed grounded conductor keep its interior field-free even when a net charge sits inside?
**Steps:** Open **2D Electrostatics**, select preset **Faraday Cage** (grounded shell around a central $+q$ charge), switch Display Mode to **Field Magnitude**, and read **Total Field Energy** and **Max |Potential|**. Right-click to toggle conductor cells and break the shell.
**Answer:** The grounded shell pins $\phi = 0$ on its boundary, so uniqueness of Laplace's equation forces $\phi = 0$ everywhere inside. Induced negative surface charge on the inner wall cancels the enclosed flux by Gauss's law. Field energy remains near the shell boundary and outside; opening a gap lets the interior field leak out.

### 3. Cyclotron motion and $\mathbf{E}\times\mathbf{B}$ drift (`plasma`)
**Question:** Why is the $\mathbf{E}\times\mathbf{B}$ drift independent of charge sign and mass?
**Steps:** Open **Charged Particle Plasma**, select preset **ExB Drift** ($B = 1.0\text{ T}$, $E = 0.6\text{ V/m}$, $q/m = 1.0$). Read **Cyclotron $r_c$**, **Cyclotron $\omega_c$**, and **Avg Speed**. Change `charge` to $-1.0$ and reset.
**Answer:** The Lorentz force $q(\mathbf{E} + \mathbf{v}\times\mathbf{B})$ produces gyration at $\omega_c = |q|B/m$ around a guiding center drifting at $\mathbf{v}_d = (\mathbf{E}\times\mathbf{B})/B^2$. Here $\mathbf{E} = E\hat{x}$, $\mathbf{B} = B\hat{z}$, so $\mathbf{v}_d = -(E/B)\hat{y}$ with magnitude $0.6$, independent of $q/m$. Flipping charge reverses gyration handedness (changing $\omega_c$ magnitude only via $|q|$) while preserving drift direction.

### 4. Vacuum equipartition and dielectric slowdown (`em_wave`)
**Question:** How do electric and magnetic energies compare for a vacuum EM wave, and what changes inside a dielectric of index $n$?
**Steps:** Open **1D Maxwell EM Waves**, select preset **Vacuum Pulse** ($n = 1.0$, slab width $0$) and compare **E Energy** and **B Energy**. Switch to **Dielectric Slab** ($n = 2.0$, slab width $60$) and watch the pulse compress inside the slab.
**Answer:** In vacuum ($c = 1$ in grid units), Faraday's and Ampère's laws couple $E_y$ and $B_z$ symmetrically in phase, so **E Energy** $\approx$ **B Energy**. Inside a dielectric with $\varepsilon = n^2$, phase speed drops to $c/n$ ($0.5c$ for $n = 2$) and wavelength shrinks by $1/n$, while $E$ and $B$ energy densities remain balanced.

## Tier 2 — Applied on Aether

### 5. Dipole vs. quadrupole convergence (`electrostatic`)
**Question:** How do **Total Field Energy** and **Max |Potential|** compare between the Dipole and Quadrupole presets, and what does **Solver Residual** measure?
**Steps:** Open **2D Electrostatics**, choose **Dipole** with `solver_iterations` = 20, step a few frames, and read **Total Field Energy**, **Max |Potential|**, and **Solver Residual**. Switch to **Quadrupole** and compare.
**Answer:** Dipole places $+q$ and $-q$ at $x = c_x \pm 20$ (antisymmetric $\phi$, zero on the midplane); Quadrupole places four alternating charges at $\pm 14$ on a square with zero net charge and faster far-field decay. At equal `charge_strength`, the quadrupole's smaller separation and weaker far field yield lower **Max |Potential|** and **Total Field Energy**. Each step runs SOR sweeps ($\omega = 1.85$), reducing **Solver Residual** until energy plateaus; scaling `charge_strength` scales $\rho$ and field energy quadratically.

### 6. Magnetic mirror bottle (`plasma`)
**Question:** How does a magnetic mirror reflect particles, and how does raising `b_strength` affect trapped orbits?
**Steps:** Open **Charged Particle Plasma**, select preset **Magnetic Mirror** ($B = 1.2\text{ T}$, $E = 0$, $q/m = 1.0$, 18 particles). Watch the trails along the $x$-axis and read **Mean Kinetic E** and **Avg Speed**. Increase `b_strength` to $2.5\text{ T}$ and compare.
**Answer:** The mirror field $B_x = B(1 + 0.12x^2)$ strengthens with $|x|$. Conservation of magnetic moment $\mu = mv_\perp^2/(2B)$ converts $v_\parallel$ into $v_\perp$ as particles approach stronger $B$ until $v_\parallel$ reverses—reflection. Particles with small pitch angle $v_\perp/v_\parallel$ (inside the loss cone) escape along the axis. Raising `b_strength` tightens reflection without changing **Mean Kinetic E**, since static magnetic forces do no work.

### 7. Landau damping vs. two-stream instability (`plasma_pic`)
**Question:** How do **Field Energy** and **Total Energy** evolve in **Landau Damping** versus **Two-Stream Instability**?
**Steps:** Open **Plasma PIC (1D)**, run **Landau Damping** (temperature $1.0$, 256 particles) and watch **Field Energy**, **Kinetic Energy**, **Total Energy**, and **Field Peak**. Then run **Two-Stream Instability** (temperature $0.05$) and compare.
**Answer:** In **Landau Damping**, the initial density perturbation excites a coherent electric field that resonant thermal electrons surf and absorb, so **Field Energy** and **Field Peak** decay while **Kinetic Energy** rises slightly and **Total Energy** remains nearly conserved. In **Two-Stream Instability**, two counter-streaming beams ($\pm 0.9$) supply free energy to unstable electrostatic modes, causing **Field Energy** and **Field Peak** to grow sharply before trapping saturates the mode.

### 8. Cold plasma oscillation frequency (`plasma_pic`)
**Question:** Does the oscillation of **Field Energy** in the **Plasma Oscillation** preset match $\omega_p = \sqrt{q_m n_0/\varepsilon_0}$ in simulation units?
**Steps:** Open **Plasma PIC (1D)**, select **Plasma Oscillation** (temperature $0.01$, perturbation $0.02$). Watch **Field Energy** oscillate against **Steps** and estimate the period between peaks.
**Answer:** With $L = 2\pi$, $N_\text{cell} = 64$, $q/m = 1/64$, and $n = 256$, we have $n_0 = 256/(2\pi)$ and $\omega_p = \sqrt{(1/64)\cdot 256/(2\pi)} = \sqrt{2/\pi} \approx 0.798\text{ rad/time}$. The period is $T = 2\pi/\omega_p \approx 7.87$ time units ($\approx 394$ steps at `dt` $= 0.02$). Low temperature ($0.01$) minimizes thermal frequency shifts, so **Field Energy** oscillates cleanly near $\omega_p$ as electrons collectively slosh past the uniform ion background.

### 9. Dielectric reflection and impedance mismatch (`em_wave`)
**Question:** How does refractive index $n$ change **Reflection** and **Transmission** across a dielectric slab?
**Steps:** Open **1D Maxwell EM Waves**, compare **Dielectric Slab** ($n = 2.0$, slab width $60$) with **Impedance Mismatch** ($n = 3.5$, slab width $30$). After the pulse clears the slab, read **Reflection**, **Transmission**, and **Total Energy**.
**Answer:** Single-interface Fresnel power reflectance is $R = ((n-1)/(n+1))^2 \approx 0.111$ for $n = 2$ and $\approx 0.309$ for $n = 3.5$. Because each slab has two interfaces plus internal multiple reflections, **Reflection** (energy left of the slab) and **Transmission** (energy right of the slab) reflect combined Fabry–Pérot interference—stronger and more frequency-sensitive in the thinner, higher-contrast $n = 3.5$ slab. **Total Energy** stays nearly constant apart from weak damping and Mur boundary leakage.

### 10. Current sheet diffusion and $\nabla\cdot\mathbf{B} = 0$ (`mhd`)
**Question:** How does raising `resistivity` $\eta$ affect **Magnetic Energy** and **Max Current** in the **Current Sheet** preset, and why is **div B residual** negligible?
**Steps:** Open **Magnetohydrodynamics**, choose **Current Sheet** ($\eta = 0.002$, $\nu = 0.002$, Alfvén speed $1.0$, View = **Current j**). Record **Magnetic Energy**, **Max Current**, and **div B residual**. Raise `resistivity` to $0.02$, reset, and compare after the same number of steps.
**Answer:** The preset initializes $A = 0.4\ln\cosh((y-\pi)/0.4)$ plus a perturbation, concentrating $j = -\nabla^2 A$ in a thin sheet at $y = \pi$. Higher $\eta$ damps $A$ via $\eta\nabla^2 A$, diffusing the sheet faster and reducing **Max Current** and **Magnetic Energy** more rapidly. Because $\mathbf{B} = \nabla\times\mathbf{A}$ on a periodic grid via spectral Poisson inversion, **div B residual** remains near machine precision ($\sim 10^{-16}$–$10^{-8}$) for any $\eta$.

## Tier 3 — Advanced & Extensions

### 11. Fractal basins and damping (`magnetic_pendulum`)
**Question:** How does damping control sensitivity to initial conditions, and what does the 432-point basin map show?
**Steps:** Open **Magnetic Pendulum Chaos**, select **Fractal Basins** (`magnet_strength` $5.0$, `damping` $0.02$, Show Basins on). Inspect the basin colors and trail; read **Speed**, **Distance**, and **Nearest Magnet**. Increase `damping` to $0.45$, reset, and re-run.
**Answer:** The bob obeys an inverse-cube dipole attraction (softened by $\varepsilon^2 = 0.015$) plus harmonic pull and damping. At `damping` $= 0.02$, trajectories near separatrices are chaotic: tiny initial shifts flip **Nearest Magnet**, producing fractal boundaries across the $24\times 18$ basin map. Raising damping to $0.45$ drains kinetic energy before multiple passes, smoothing basin boundaries and settling the bob quickly with **Speed** $\to 0$ near a magnet.

### 12. Spin-wave precession, FMR, and domain walls (`spin_wave`)
**Question:** How do exchange $J$, anisotropy $K$, and damping $\alpha$ control precession, ferromagnetic resonance, and domain-wall width?
**Steps:** Open **Spin Waves & Magnons**, run **Spin Wave Packet** ($J = 1.0$, $B = 0.5$, $K = 0.2$, $\alpha = 0.02$) and track **Mz magnetization**, **Precession amplitude**, and **Total energy**. Then run **Ferromagnetic Resonance** ($J = 0.4$, $B = 1.0$, $K = 0.1$, `drive_amp` $= 0.35$, `drive_freq` $= 1.0$) and sweep `drive_freq` from $0.8$ to $3.0$. Finally run **Domain Wall** ($J = 1.0$, $K = 0.35$) and read **Domain wall width** while varying $K$.
**Answer:** The LLG equation $\dot{\mathbf{s}}_i = -\mathbf{s}_i\times\mathbf{H}_\text{eff} - \alpha\mathbf{s}_i\times(\mathbf{s}_i\times\mathbf{H}_\text{eff})$ precesses normalized spins (**|s| norm error** $\approx 0$) while $\alpha$ damps **Total energy** and **Precession amplitude**. For uniform ferromagnetic precession, $H_z \approx B + K + 2J \approx 1.9$ in the FMR preset, so sweeping `drive_freq` toward $\sim 1.9$ maximizes resonant response. In **Domain Wall**, width scales roughly as $\sqrt{J/K}$: raising $K$ narrows the wall while **Mz magnetization** stays near zero by symmetry.
