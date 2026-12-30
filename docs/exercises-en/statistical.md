# Exercises — Statistical Physics & Materials

These 12 exercises cover collective phenomena, phase transitions, stochastic transport, and pattern formation across Aether's ten statistical and materials simulations. Work through the three tiers in order, using the named presets and reading the live HUD metrics.

### Simulation & Preset Index
| Simulation | Key Presets | Primary Metrics to Watch |
|---|---|---|
| Ising Model | Critical Point (Tc=2.269), Wolff Critical, Spin Glass (Random J) | Magnetization, Domain walls, Specific Heat Cv, Susceptibility chi, Binder U4 |
| 3D Ising Model | Near Critical Point, Thermal Quench, Domain Wall | Magnetization, Energy per Spin, Susceptibility, Heat Capacity |
| Abelian Sandpile | Central Point, Avalanche, Two Sources, Inverted Hole | Grains Added, Total Topples, Last Avalanche, Lost to Sink |
| Percolation & Clusters | Near Threshold, Spanning Cluster, Lattice Clusters, Invasion Growth | Largest Cluster, Spanning, Order Parameter, Cluster Count |
| Hard-Disk Molecular Dynamics | Gas Equilibrium, Heating, Cooling, Piston Compression | Temperature, Pressure, Collisions, Mean Speed |
| Brownian Motion & Langevin | Free Diffusion, Optical Trap, Drift Flow, Active Matter | MSD, Diffusion D, Mean speed, Trap energy |
| Lennard-Jones Molecular Dynamics | Gas, Liquid, Crystal, Coexistence, Cluster Collapse | Temperature, Potential Energy, Pressure, g(r) |
| Cahn-Hilliard Phase Separation | Spinodal Decomposition, Coarsening, Droplets, Wetting Film | Free Energy, Interface Length, Mean Composition, Domain Count |
| Dendritic Crystal Growth | Snowflake, Dendrite, Hoarfrost, Sea Ice, Coral Crystal | Crystal Fraction, Radius, Branches / Tips, Mean Symmetry |
| Quasicrystal & Diffraction | Five-Fold, Seven-Fold, Eight-Fold, Ten-Fold, Diffraction Peaks | Rotational Order, Peak Count, Contrast, Entropy |

### Lab Reporting Conventions
- Record preset name and parameter values before letting the simulation equilibrate.
- Compare steady-state averages after several correlation times, not single-frame snapshots.
- Note dimensionless units: `J = k_B = 1` in Ising/sandpile, `ε = σ = m = 1` in Lennard-Jones MD, and `k_B = m = 1` in hard disks.

---

## Tier 1 — Conceptual Foundations

### 1. Spontaneous Symmetry Breaking and Domain Walls (Ising Model)
**Question:** Why does a 2D Ising lattice with zero external field (`h = 0`) retain a nonzero spontaneous magnetization below `Tc = 2.269 J/kB` but break into domain walls above it?
**Aether steps:** Open **Ising Model**. Load **Ferromagnetic** (`T = 1.2`, `h = 0.05`, ordered) and compare with **Paramagnet** (`T = 4.5`, `h = 0`, random). Read `Magnetization`, `Domain walls`, and `Energy / spin`.
**Answer:** Below `Tc = 2/ln(1+√2) ≈ 2.269 J/kB`, ferromagnetic bond alignment lowers free energy enough to outweigh entropy, so a single spin cluster dominates and domain-wall fraction stays near zero. Above `Tc`, thermal fluctuations overwhelm bond energy (`ΔE ≈ 4J` per flipped interior spin), entropy wins, `|Magnetization| → 0`, and the fraction of disagreeing bonds (domain walls) rises toward 50%.

### 2. Equipartition and the 2D Maxwell–Boltzmann Speed Distribution (Hard-Disk MD)
**Question:** In a 2D gas of identical hard disks (`k_B = m = 1`), what is the relationship between temperature `T` and mean squared speed `⟨v²⟩`, and why does the speed histogram peak at `v = √T` rather than `v = 0`?
**Aether steps:** Open **Hard-Disk Molecular Dynamics**. Load **Gas Equilibrium** (`T = 1.0`), enable `Show MB Curve`, and read `Temperature`, `Mean Speed`, and the bottom-right speed inset.
**Answer:** By equipartition, each of the two translational degrees of freedom carries `½ k_B T`, so `⟨v²⟩ = 2T` and `T = ⟨v²⟩/2`. In 2D polar velocity coordinates the density of states carries a phase-space factor `v`, giving the Rayleigh distribution `f(v) = (v/T) e^{-v²/(2T)}`. The `v` factor suppresses `v = 0` and places the mode at `v = √T` (mean speed `√(πT/2)`), matching the overlaid curve.

### 3. Abelian Relaxation and Conservation in the Sandpile
**Question:** In the Abelian sandpile (`threshold = 4`), does the final stable configuration depend on the order in which unstable cells topple? How can grains still be conserved when the grid has open boundaries?
**Aether steps:** Open **Abelian Sandpile**. Load **Central Point** (`add_rate = 24`, empty) and then **Avalanche** (random prefill, `add_rate = 32`, topples view). Watch `Grains Added`, `Total Topples`, and `Lost to Sink`.
**Answer:** Because toppling operators commute (adding `-4` at a cell and `+1` to its four neighbors is a linear Laplacian operation), the final relaxed state is independent of toppling order—the defining "Abelian" property. Open edges act as a sink: every grain that would move past the boundary increments `Lost to Sink`, so total grains satisfy `Grains Added = Σ z(x,y) + Lost to Sink`.

### 4. Conserved Order Parameter vs. Quasiperiodic Order
**Question:** Why does Cahn–Hilliard phase separation conserve `Mean Composition` while growing domains, whereas a quasicrystal diffraction pattern shows sharp peaks with 5-fold symmetry forbidden to periodic crystals?
**Aether steps:** Open **Cahn–Hilliard Phase Separation** (**Spinodal Decomposition**) and **Quasicrystal & Diffraction** (**Diffraction Peaks**). Compare `Mean Composition` / `Interface Length` with `Rotational Order` / `Peak Count`.
**Answer:** Cahn–Hilliard evolves a conserved scalar field via `∂c/∂t = M ∇²μ` (a divergence), so `∫ c dA` is invariant while interfaces shorten. Quasicrystals are built from incommensurate plane waves `ψ(r) = Σ cos(k_i·r + φ_i)` with `k_i` rotated by `2π/n`; their Fourier transform has delta-function Bragg peaks despite lacking translational periodicity, evading the crystallographic restriction that bans 5-, 7-, 8-, or 10-fold symmetry in periodic lattices.

---

## Tier 2 — Applied on Aether

### 5. Critical Fluctuations and Wolff Clustering (2D Ising)
**Question:** At `Tc = 2.269 J/kB`, how do local Metropolis flips and Wolff cluster flips differ in critical slowing down and acceptance?
**Aether steps:** Open **Ising Model**. Load **Critical Point (Tc=2.269)** (`Checkerboard`, `T = 2.269`, random start) and let it run, noting `Acceptance`, `Susceptibility chi`, `Specific Heat Cv`, and `Binder U4`. Now switch to **Wolff Critical** (`Wolff Cluster`) and compare the same metrics.
**Answer:** At `Tc`, single-spin flips suffer critical slowing down because flipping one spin inside a correlated domain costs surface energy, so `Acceptance` drops and `chi`/`Cv` fluctuate slowly around the critical region. Wolff flips a whole correlated cluster of probability `1 - exp(-2J/T)`, keeping effective `Acceptance` high and decorrelating `|Magnetization|` rapidly; `Binder U4 = 1 - ⟨m⁴⟩/(3⟨m²⟩²)` approaches the critical crossing between `2/3` (ordered) and `0` (disordered).

### 6. 3D Phase Transition and Thermal Quench (3D Ising Model)
**Question:** How does the cubic 3D Ising lattice (`Tc ≈ 4.51 J`) behave during a slow quench from `T = 7.0` to `T = 1.5`, and why is the 3D transition sharper than in 2D?
**Aether steps:** Open **3D Ising Model**. Load **Near Critical Point** (`T = 4.5`, random) and observe `Magnetization`, `Susceptibility`, `Heat Capacity`. Reload **Thermal Quench** (cools `7.0 → 1.5` over 240 frames) and track `Magnetization` and `Energy per Spin` until domains freeze.
**Answer:** Near `Tc ≈ 4.51 J`, `Susceptibility` and `Heat Capacity` spike as correlation length grows. During **Thermal Quench**, the lattice starts paramagnetic (`|m| ≈ 0`), nucleates growing correlated clusters below `Tc`, and freezes into a multi-domain state whose `Energy per Spin` reflects `L² = 100`-site domain-wall sheets. In 3D each spin has 6 neighbors (vs. 4 in 2D), making the transition sharper and increasing `Tc`.

### 7. Liquid Structure Factor and Phases (Lennard-Jones MD)
**Question:** How does the radial distribution function `g(r)` distinguish Lennard-Jones gas, liquid, and hexagonal crystal phases, and what does `Pressure` do during phase coexistence?
**Aether steps:** Open **Lennard-Jones Molecular Dynamics**. Load **Gas** (`ρ = 0.08`, `T = 1.8`), **Liquid** (`ρ = 0.72`, `T = 0.9`), and **Crystal** (`ρ = 0.85`, `T = 0.15`, hexagonal layout). Compare the `g(r)` curve, `Temperature`, `Potential Energy`, and `Pressure`; then check **Coexistence** (`ρ = 0.45`, `T = 0.75`).
**Answer:** `g(r) = 0` for `r < σ` (hard-core exclusion), with a first peak near the LJ minimum `r ≈ 2^{1/6}σ ≈ 1.12σ`. In **Gas**, `g(r)` decays quickly to `1`; in **Liquid**, oscillations persist over 2–3 shells before damping; in **Crystal**, sharp peaks and a split second peak reflect hexagonal lattice shells. In **Coexistence**, particles separate into a dense liquid slab and vapor, yielding intermediate `Potential Energy` and lower `Pressure`.

### 8. Diffusion Coefficient and Optical Trapping (Brownian Motion)
**Question:** Why does `MSD(t)` grow linearly as `4Dt` with `D = kT/γ` in free diffusion, yet saturate when an optical trap is enabled?
**Aether steps:** Open **Brownian Motion & Langevin**. Load **Free Diffusion** (`T = 6.0`, `γ = 0.6`, `trap = 0`), watch the `MSD(t)` inset against the cyan `4Dt` line, and read `MSD` and `Diffusion D` (`6.0/0.6 = 10.0 px²/s`). Then load **Optical Trap** (`trap = 3.5`, `T = 4.0`, `γ = 0.8`) and watch `Trap energy` and the inset.
**Answer:** Unbiased 2D Brownian motion has `⟨r²(t)⟩ = 4Dt` with Einstein relation `D = k_B T / γ`. Adding the harmonic force `-k x` confines trajectories to a Gaussian steady state with `⟨x²⟩ = k_B T / k`, so `MSD` saturates and `Trap energy = ½ k ⟨r²⟩` approaches `k_B T` (the two quadratic potential degrees of freedom each store `½ k_B T`), pulling the orange curve flat below the `4Dt` reference.

---

## Tier 3 — Advanced & Extensions

### 9. Percolation Thresholds: Site vs. Bond vs. Invasion
**Question:** Why does **Lattice Clusters** (`bond` mode, `p = 0.5`) already percolate while **Near Threshold** (`site` mode, `p = 0.5927`) sits right at the critical threshold on a square lattice?
**Aether steps:** Open **Percolation & Clusters**. Compare **Near Threshold** (`site`, `p = 0.5927`), **Spanning Cluster** (`site`, `p = 0.68`), and **Lattice Clusters** (`bond`, `p = 0.5`). Read `Largest Cluster`, `Spanning`, `Cluster Count`, and `Order Parameter`. Then inspect **Invasion Growth** (`p = 0.55`).
**Answer:** On the 2D square lattice, bond percolation has exact threshold `p_c(bond) = 0.5`, whereas site percolation has `p_c(site) ≈ 0.5927` because removing a site deletes all 4 incident bonds. At `p = 0.5927`, cluster sizes follow a power law and `Spanning` flickers between `0` and `1`; at `p = 0.68`, a macroscopic spanning cluster makes `Order Parameter = S_max/N` nonzero. **Invasion Growth** greedily floods the minimum-weight frontier path, bypassing uniform dilution to reach spanning at `p = 0.55`.

### 10. Coarsening Dynamics and Boundary Wetting (Cahn–Hilliard)
**Question:** During spinodal coarsening, why does `Interface Length` decrease while `Free Energy` drops and `Domain Count` falls, and how does **Wetting Film** alter the morphology?
**Aether steps:** Open **Cahn–Hilliard Phase Separation**. Load **Coarsening** (`κ = 2.0`, `noise = 0.2`, `time_scale = 2.0`), track `Free Energy`, `Interface Length`, `Domain Count`, and `Mean Composition` over time; toggle View to `Chemical potential`. Then compare **Droplets** and **Wetting Film** (`mean_c = -0.5`).
**Answer:** Inside the spinodal region (`|c| < 1/√3`), short-wavelength fluctuations are unstable and grow, then domains coarsen by diffusive Ostwald ripening so characteristic domain size grows `R(t) ~ t^{1/3}` and `Interface Length` decays roughly as `t^{-1/3}` while `Free Energy` relaxes monotonically and `Mean Composition` stays constant. **Wetting Film** starts with `c = +0.8` strips at `y < 4` and `y ≥ 60`; boundary films remain pinned while the bulk (`mean_c = -0.5`) nucleates droplets.

### 11. Mullins–Sekerka Instability in Dendritic Growth
**Question:** Why does stronger anisotropy and supercooling turn a compact crystal into a sharp branched dendrite, and what happens when anisotropy is reduced?
**Aether steps:** Open **Dendritic Crystal Growth**. Compare **Snowflake** (`aniso = 0.7`, `supercooling = 1.0`, `diff = 0.12`, 6-fold), **Dendrite** (`aniso = 0.9`, `supercooling = 1.2`, `attach = 0.45`, 4-fold), **Hoarfrost** (`aniso = 0.3`, `diff = 0.05`, `attach = 0.7`), and **Sea Ice** (`aniso = 0.15`, isotropic). Read `Crystal Fraction`, `Radius`, `Branches / Tips`, and `Mean Symmetry`.
**Answer:** Growth releases latent heat (modeled as depleting `Supercooling` field `T` to `sink = 0.05` at occupied cells), destabilizing a smooth interface via the Mullins–Sekerka instability: protruding tips access fresh ambient supercooling and outgrow valleys. Anisotropy `1 - A + A cos³(nθ)` concentrates attachment along `n` preferred axes, raising `Branches / Tips` while preserving `Mean Symmetry` near `1.0`. Lower anisotropy (`Hoarfrost`, `Sea Ice`) yields denser, rounder or isotropic fronts (`Sea Ice` isotropic symmetry).

### 12. Quasicrystal Diffraction and Phason Shifts
**Question:** How does `Peak Count` change between real space and FFT diffraction for 5-fold and 7-fold patterns, and how does increasing `Resolution` or varying `Phason Shift` affect the diffraction peaks?
**Aether steps:** Open **Quasicrystal & Diffraction**. Load **Five-Fold**, **Seven-Fold**, **Eight-Fold**, and **Ten-Fold**; record `Rotational Order`, `Peak Count`, `Contrast`, `Entropy`. Load **Diffraction Peaks** (`5-fold`, `64 x 64`), then change `Resolution` to `128 x 128` and sweep `Phason Shift` from `0` to `~3.14`.
**Answer:** In real space `Peak Count` counts local intensity maxima of the superposition, while in **Diffraction (FFT)** the centered log-intensity `ln(1 + |FFT(ψ)|²)` isolates sharp reciprocal-space Bragg peaks arranged with the same `n`-fold rotational symmetry, giving fewer, higher-contrast peaks (`Contrast` rises). Raising `Resolution` to `128 x 128` samples finer `q`-space and sharpens peaks, increasing `Peak Count`. `Phason Shift` advances the phases `φ_i = φ(1 + φ_golden i)`, sliding the quasiperiodic pattern along its internal phason coordinate while preserving the `n`-fold peak symmetry.
