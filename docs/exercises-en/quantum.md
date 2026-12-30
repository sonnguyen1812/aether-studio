# Quantum Physics Exercises on Aether

A three-tier problem set spanning wave mechanics, atomic orbitals, solid-state transport, superfluid condensates, magnons, and quantum diffraction. Every exercise uses real Aether presets and metrics across the `quantum`, `hydrogen`, `bloch`, `gpe`, `spin_wave`, and `quasicrystal` simulations.

---

## Tier 1: Conceptual Foundations

### 1. Free Wave-Packet Spreading
**Question.** A Gaussian wave packet has minimum initial position-momentum uncertainty. Why does its spatial width grow over time in free space, and how does changing Planck's constant $\hbar$ or mass $m$ alter that spreading?
**Aether steps.** Open **Quantum Wave Packet**, choose preset **Free Packet** (`Potential Scale = 0.0`), let it run, and watch **Width σ** alongside **Kinetic E** and **Norm ⟨ψ|ψ⟩**. Try lowering **Planck ħ** to `0.2` and then raising **Mass m** to `3.0`.
**Answer & mechanism.** A localized Gaussian packet is a superposition of plane waves with momenta $\Delta p \ge \hbar/(2\Delta x)$. Because each $k$-component moves at group velocity $\hbar k/m$, faster components outrun slower ones and $\sigma(t)$ broadens. Increasing $\hbar$ or decreasing $m$ increases the velocity dispersion $\hbar/(2m\sigma)$ and accelerates spreading, while the unitary split-step Fourier evolution conserves **Norm ⟨ψ|ψ⟩** near `1.000000`.

### 2. Superposition and Multi-Slit Interference
**Question.** In the double-slit and triple-slit geometries, why does the probability density $|\psi|^2$ form interference fringes even though each particle is sent one at a time, and how does the pattern differ between two and three slits?
**Aether steps.** Open **Quantum Wave Packet**, run **Double Slit** in **Field View = Probability |ψ|²**, then compare **Triple Slit** and switch **Field View = Phase arg ψ**.
**Answer & mechanism.** Each slit acts as a coherent secondary source; amplitudes from different paths add before squaring ($|\psi_1+\psi_2|^2$ vs. $|\psi_1+\psi_2+\psi_3|^2$), producing constructive and destructive fringes from path-length phase differences. With three slits (`y = 0, ±1.2`), the interference envelope develops narrower principal maxima separated by weaker secondary peaks, while the phase view reveals 2π phase jumps between adjacent bright fringes.

### 3. Hydrogen Orbital Nodes, Degeneracy, and Radial Size
**Question.** Why do the `2s` and `2p` orbitals share the same energy $E_2 = -13.6/n^2 = -3.4\text{ eV}$ yet have different mean radii, and how does the **Nodes** count behave across shells?
**Aether steps.** Open **Hydrogen Atom Orbitals** and step through presets **1s Ground State**, **2s**, **2p**, **3d**, and **4f**. Read **Energy Eₙ**, **Mean Radius ⟨r⟩**, and **Nodes**; toggle **Phase Hue / Contour**.
**Answer & mechanism.** In the non-relativistic Coulomb potential, energy depends only on principal quantum number $n$ ($E_1 = -13.6$, $E_2 = -3.4$, $E_3 = -1.5111$, $E_4 = -0.85\text{ eV}$). Higher angular momentum $l$ raises the centrifugal barrier, giving a smaller mean radius $\langle r\rangle = \tfrac{1}{2}[3n^2 - l(l+1)]a_0$: `2p` ($l=1$) has $\langle r\rangle = 5.000\,a_0$ versus `2s` ($l=0$) at $6.000\,a_0$. Total nodes equal radial ($n-l-1$) plus angular ($l$), totaling $n-1$ (`0, 1, 2, 3`).

### 4. Rotational Order Without Periodicity
**Question.** Why can a quasicrystal display sharp 5-fold or 7-fold rotational symmetry—forbidden for periodic crystals—and still produce discrete diffraction peaks?
**Aether steps.** Open **Quasicrystal & Diffraction**, inspect **Five-Fold** (`Rotational Order = 5-fold`), then switch to **Diffraction Peaks** in **Mode = Diffraction (FFT)** and read **Peak Count** and **Contrast**.
**Answer & mechanism.** The crystallographic restriction theorem forbids 5-, 7-, 8-, and 10-fold symmetries in any periodic lattice. Superposing plane waves spaced by $2\pi/n$ (`Fold (n) = 5`) creates long-range orientational order without translational periodicity. Taking the 2D FFT maps this interference field to a sparse set of sharp Bragg-like spots in $q$-space (`Peak Count` > 5), just as in electron diffraction of quasicrystals.

---

## Tier 2: Applied Exercises on Aether

### 5. Quantum Tunneling Across a Potential Barrier
**Question.** In the **Barrier Tunneling** preset, the wave packet's kinetic energy lies below the barrier height. How does transmission depend on barrier width and height?
**Aether steps.** Open **Quantum Wave Packet**, select **Barrier Tunneling** (`Barrier Height V₀ = 3.0`, `Barrier Width = 0.5`, `Planck ħ = 0.5`, `Mass m = 1.0`). Let the packet cross, record **Transmitted** (`≈ 0.3–0.5`), then raise **Barrier Width** to `0.8` and reset, or raise **Barrier Height V₀** to `8.0` and reset.
**Answer & mechanism.** Even when $E < V_0$, the wavefunction decays exponentially inside the barrier as $e^{-\kappa x}$ with $\kappa = \sqrt{2m(V_0-E)}/\hbar$. Widening the barrier from `0.5` to `0.8` or deepening it from `3.0` to `8.0` increases $\kappa L$ and sharply reduces **Transmitted** while **Energy ⟨H⟩** and **Norm ⟨ψ|ψ⟩** remain conserved.

### 6. Momentum Kick and Energy Partitioning
**Question.** How does the **Phase Kick Δk** control change a packet's drift speed and energy without altering its initial spatial width?
**Aether steps.** Open **Quantum Wave Packet**, select **Free Packet** (`Packet Width σ = 0.7`, initial $k_x = 3.0$). Read baseline **Kinetic E** and **Centroid** after 2 s. Set **Phase Kick Δk** to `-2.0` (reset) and then `+2.0` (reset); observe **Kinetic E**, **Potential E**, and **Centroid** velocity.
**Answer & mechanism.** Multiplying $\psi$ by $e^{i\Delta k\,x}$ shifts the mean wavevector $k_x \to k_x + \Delta k$ without changing $|\psi(x)|^2$, leaving initial **Width σ** unchanged. Because $E_{\text{kin}} \approx \hbar^2(k_x+\Delta k)^2/(2m)$, `Δk = -2.0` reduces $k_x$ to $1.0$ (lower **Kinetic E**, slower x-drift), whereas `+2.0` boosts $k_x$ to $5.0$ (much higher **Kinetic E** and faster **Centroid** motion).

### 7. Bloch Oscillations vs. Wannier-Stark Localization
**Question.** Under a constant force $F$ in a periodic lattice, why does a wave packet oscillate instead of accelerating indefinitely, and what happens when $F$ increases?
**Aether steps.** Open **Bloch Oscillations**, run **Bloch Oscillation** (`Force F = 0.35`, `Lattice Depth V₀ = 2.0`, `Lattice Period a = 8.0`) and watch **Position** and **Group Velocity** in the lower kymograph. Compare with **Wannier-Stark Ladder** (`F = 0.8`, `V₀ = 3.5`, `a = 6.0`), then set **Force F = 0.0** on **Bloch Oscillation**.
**Answer & mechanism.** Constant force sweeps crystal momentum linearly across the Brillouin zone ($dk/dt = F$); at the zone edge, Bragg reflection reverses group velocity, giving a Bloch period $T_B = 2\pi/F$ (shorter in **Wannier-Stark Ladder**, $T_B \approx 7.85$ vs. $\approx 17.95$) and tighter real-space oscillation amplitude $\propto \text{bandwidth}/F$. Setting **Force F = 0.0** removes Bragg reflection, leaving dispersive packet spreading and ring revivals instead of coherent Bloch oscillation.

### 8. Quantized Vortices and Nonlinearity in a BEC
**Question.** How do phase singularities appear in the Gross-Pitaevskii condensate, and what breaks their persistence?
**Aether steps.** Open **Bose-Einstein Condensate**, select **Vortex Lattice** (`Nonlinearity g = 80`, `Vortices = 4`). Read **Vortices** and **Peak Density**, switch **View Mode = Phase arg(ψ)** to see 2π phase windings around density zeros, then lower **Nonlinearity g** to `0` and reset; finally restore `g = 80` and raise **Dissipation γ** to `0.2`.
**Answer & mechanism.** Imprinted vortices are topologically quantized phase windings protected by the nonlinear interaction term $g|\psi|^2$, so **Vortices** stays $\ge 4$ in the density holes. At $g = 0$ the equation reduces to the linear Schrödinger equation and vortices disperse freely rather than holding a lattice. Adding **Dissipation γ = 0.2** multiplies the amplitude by $e^{-\gamma\,dt}$ each step, causing **Norm (particles)** and **Energy** to decay.

### 9. Magnon Precession, Damping, and Domain Walls
**Question.** How do exchange $J$, anisotropy $K$, and Gilbert damping $\alpha$ govern ferromagnetic resonance and domain-wall width in the spin chain?
**Aether steps.** Open **Spin Waves & Magnons**. First run **Ferromagnetic Resonance** (`J = 0.4`, `B = 1.0`, `K = 0.1`, `α = 0.01`, `Drive Amp = 0.35`, `Drive Freq = 1.0`) and read **Precession amplitude**, **Mz magnetization**, and **|s| norm error**. Set **Drive Amp = 0.0** and raise **Damping α** to `0.2`. Then run **Domain Wall** (`J = 1.0`, `B = 0.05`, `K = 0.35`) and vary **Exchange J** (`0.2` vs `2.0`) and **Anisotropy K** (`0.1` vs `1.2`), reading **Domain wall width** and **Total energy**.
**Answer & mechanism.** An oscillating field along $x$ drives uniform precession at frequency $\omega \approx B + (2J+K)\langle s_z\rangle$; setting **Drive Amp = 0** lets Gilbert damping align spins toward $+\hat{z}$ (**Mz** $\to +1$, **Precession amplitude** $\to 0$), while renormalization keeps **|s| norm error** $\sim 10^{-16}$. In the **Domain Wall** state, exchange energy favors smooth twisting while anisotropy favors sharp alignment: wall width scales as $\sqrt{J/K}$, so larger $J$ broadens it and larger $K$ sharpens it.

---

## Tier 3: Advanced & Extensions

### 10. Resonant Double-Barrier Tunneling and $\hbar$/$m$ Scaling
**Question.** Why does a double-barrier potential create narrow transmission resonances, and how does changing $\hbar$ or mass $m$ shift the tunneling probability at fixed barrier parameters?
**Aether steps.** Open **Quantum Wave Packet**, select **Resonant Double Barrier** (`Barrier Height V₀ = 6.0`, `Barrier Width = 0.5`, barriers centered at $x = \pm 0.7$, `Planck ħ = 0.5`, `Mass m = 1.0`). Run to completion and note **Transmitted**, then compare **Barrier Tunneling** (`V₀ = 3.0` single barrier). On **Resonant Double Barrier**, vary **Barrier Width** (`0.2` vs `0.8`) and **Planck ħ** (`0.3` vs `0.9`), resetting each time.
**Answer & mechanism.** Two barriers form a quasi-bound well between $x = -0.7$ and $+0.7$; when the packet energy matches a quasi-bound state, Fabry-Pérot-like constructive interference creates a resonant transmission peak (enhancing **Transmitted** relative to off-resonance detuning). Thinner barriers (`0.2`) widen and raise the resonance peak; increasing $\hbar$ or $m$ increases $\kappa \propto \sqrt{m(V_0-E)}/\hbar$ and lowers overall tunneling, while also shifting the quasi-bound energy levels.

### 11. Kohn's Theorem and Dark-Soliton Stability
**Question.** In a harmonic trap, why is the center-of-mass dipole oscillation frequency independent of interaction strength $g$ (Kohn's theorem), and how does a dark soliton behave in the 2D condensate?
**Aether steps.** Open **Bose-Einstein Condensate**, run **Dipole Oscillation** (`g = 35`, `Trap Strength = 1.2`, `Trap Radius = 5.0`). Observe the sloshing period in density view; change **Nonlinearity g** to `80` and reset to compare the dipole period. Then run **Dark Soliton** (`g = 60`, `Trap Strength = 1.0`) and watch **Peak Density**, **Vortices**, and **Energy** over time.
**Answer & mechanism.** Because the interparticle interaction $g|\psi|^2$ is translation-invariant and quadratic trap forces depend only on center of mass, Kohn's theorem guarantees the dipole sloshing frequency $\omega = \sqrt{\text{Trap Strength}}/\text{Trap Radius}$ does not depend on $g$. In **Dark Soliton**, the initial $\tanh(x/w)$ density notch is a grey/dark soliton of the 2D BEC; with zero dissipation it sheds sound waves and drifts slowly, and right-clicking injects a vortex–antivortex dipole whose nonlinear annihilation feeds turbulence.

### 12. Phason Shifts, Wave-Number Scaling, and Bragg Peaks
**Question.** How does a phason shift rearrange a quasicrystal's local geometry while preserving rotational symmetry, and how does wave number affect the diffraction pattern?
**Aether steps.** Open **Quasicrystal & Diffraction**, select **Seven-Fold** (`Fold = 7`, `Wave Number = 7.0`, `Amplitude Mod = 0.15`, `Phason Shift = 0.4`) and sweep **Phason Shift** from `0.0` to `3.0` in **Real Space**, watching **Contrast** and **Entropy**. Next select **Diffraction Peaks** (`Fold = 5`, `Wave Number = 6.0`), switch **Resolution = 128 x 128**, and vary **Wave Number** (`3.0` vs `12.0`), recording **Peak Count**.
**Answer & mechanism.** Each plane wave acquires phase $\phi_i = \text{Phason}\cdot(1+\varphi\,i)$ ($\varphi$ the golden ratio), sliding local tiles/patches without changing the $2\pi i/n$ wavevector set, so **Rotational Order** remains $n$-fold while local contrast and entropy shift. Raising **Wave Number** scales $k = \text{Wave Number}\cdot\pi$, shrinking real-space cells and pushing Bragg peaks outward in reciprocal space; in the fixed FFT window, higher **Wave Number** at `128 x 128` resolves more narrow peaks before approaching the grid cutoff.
