# Aether Physics Cheatsheet

One-page reference for the governing equations, key parameters, and live metrics used across Aether's 89 simulations (catalog: [`physics-catalog.md`](physics-catalog.md), full write-ups: [`simulations.md`](simulations.md), [`simulations-extended.md`](simulations-extended.md)). Most simulations are nondimensionalized; `time_scale` only speeds up wall-clock stepping, while `dt` sets the base numerical step (sub-stepped to respect CFL/stability limits).

## 1. Mechanics & Chaos

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| Double pendulum (`pendulum`) | Coupled Lagrangian `(m₁+m₂)l₁²θ̈₁ + m₂l₁l₂cos(θ₁−θ₂)θ̈₂ = −m₂l₁l₂θ̇₂²sin(θ₁−θ₂) − (m₁+m₂)g l₁ sinθ₁` (RK4) | `m1,m2,l1,l2,g,damping`, ghost count | Total Energy (J), Energy Drift %, Max Divergence (m), Lyapunov λ (s⁻¹) |
| Strange attractors (`lorenz`) | Lorenz `ẋ=σ(y−x), ẏ=x(ρ−z)−y, ż=xy−βz`; Rössler/Aizawa/Thomas variants (RK4 + tangent) | `sigma,rho,beta,dt` | Position, Speed `\|v\|`, Divergence `div F`, Lyapunov λ |
| Chaos maps (`chaos_map`), billiards, Chua, magnetic pendulum | Logistic `xₙ₊₁=r xₙ(1−xₙ)`, Hénon, standard map; elastic reflections `v' = v − 2(v·n)n`; magnetic inverse-cube pull | Map/r-table params, `K`, `m_i` | Lyapunov exponent, orbit/bifurcation plot, flip/escape counts |
| Rigid body / elastic / FPU / cloth (`rigid_body`, `elastic_beam`, `fpu_chain`, `cloth`) | Euler's equations `I₁ω̇₁=(I₂−I₃)ω₂ω₃+τ₁`; elastica `ρA ü = ∂ₓ(EI ∂²u/∂x²)+ρAg`; FPU `q̈ᵢ = Δq + αΔq² + βΔq³`; Verlet constraints | `stiffness`, `gravity`, `wind`, `α`, `β`, `damping` | Rotational energy, angular momentum, total/kinetic energy, recurrence |

## 2. Waves & Optics

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| Wave interference (`wave`) | `∂²u/∂t² + 2γ ∂u/∂t = c²∇²u + S(x,y,t)`; explicit 5-point FD, CFL `c·dt ≤ 0.45` | `wave_speed`, `damping`, `frequency`, `source_mode`, `boundary` | Wavelength `λ = c/f`, Peak `\|u\|`, Wave Energy `½⟨u²⟩` |
| Solitons (`soliton`, `sine_gordon`, `ocean_wave`) | KdV `u_t + 6·nl·u u_x + disp·u_xxx = 0` (split-step Fourier); `u_tt = c²u_xx − m sin u − γu_t`; `ω² = gk + σk³` | `nl`, `disp`, `c`, `m`, `γ`, `wave_height` | Soliton peaks/count, L2 norm, mass `∫u dx`, kink speed, wave energy |
| Acoustics (`chladni`) | Plate biharmonic `∇⁴u = k⁴u`; rectangular `sin(mπx)sin(nπy)` / circular Bessel modes | Mode indices `(m,n)`, drive frequency | Nodal-line pattern, mode number |
| Optics (`rayoptics`, `fourier_optics`, `quasicrystal`) | Snell `n₁sinθ₁ = n₂sinθ₂`, lens `1/f = 1/dₒ + 1/dᵢ`; Fraunhofer `I = \|FFT(aperture)\|²`; Fresnel phase `exp(−iπλz(fₓ²+f_y²))` | `n`, `f`, aperture mask, `λ`, `z` | Focal/ray positions, intensity pattern, Bragg peaks |

## 3. Quantum

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| Wave packet (`quantum`) | `iħ ∂ψ/∂t = [−(ħ²/2m)∇² + V(x,y)]ψ`; Strang split-step FFT (unitary) | `hbar`, `mass`, `potential_strength`, `barrier_height`, `dt` | Norm `⟨ψ\|ψ⟩` (≈1), `⟨H⟩`, Kinetic/Potential E, Centroid, Width σ |
| Bose–Einstein condensate (`gpe`) | `i ∂ψ/∂t = [−½∇² + g\|ψ\|² + V(r)]ψ` (split-step, `64²`) | Interaction `g`, trap strength, dissipation | Condensate energy, vortex count, phase winding |
| Bloch / quantum walk (`bloch`, `quantum_walk`) | Tight-binding `iħ ψ̇ₙ = −J(ψₙ₊₁+ψₙ₋₁)+Fanψₙ`; coin+shift `\|ψ(t+1)⟩ = S(I⊗C(θ))\|ψ(t)⟩` | `J`, force `F`, coin `θ`, decoherence | Band energy, mean position/velocity, spread σ (ballistic vs diffusive) |
| Hydrogen (`hydrogen`) | `ψ_nlm = R_nl(r)Y_lm(θ,φ)`, `E_n = −13.6/n² eV` | `n,l,m`, superposition weights | Nodal structure, `\|ψ\|²` cross-section |

## 4. Fluids & Thermodynamics

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| Lattice Boltzmann (`fluid`) | D2Q9 BGK `fᵢ(x+cᵢ,t+1) = fᵢ − ω(fᵢ − fᵢᵉᵍ)`, `ν = (1/ω − ½)/3`, `fᵢᵉᵍ = wᵢρ[1+3(cᵢ·u)+4.5(cᵢ·u)²−1.5\|u\|²]` | `omega` (0.6–1.9), `buoyancy`, `dye` | Viscosity ν, Max/Mean Speed, Reynolds `Re = 0.1·ny/ν`, Total Dye |
| SPH, point vortices, KH (`sph`, `vortex`, `kelvin_helmholtz`) | `ρᵢ=Σm W_poly6`, pressure `Pᵢ∝max(0,ρᵢ−ρ₀)`, `aᵢ=−Σm(Pᵢ/ρᵢ²+Pⱼ/ρⱼ²)∇W_spiky`; Biot–Savart `dxᵢ/dt = −(1/2π)ΣΓⱼ(yᵢ−yⱼ)/r²` | Smoothing `h`, stiffness, softening `ε²`, `Γ` | Kinetic energy, enstrophy, vortex/particle positions |
| Boussinesq / compressible (`rayleigh_benard`, `rayleigh_taylor`, `shock_tube`, `airfoil`) | `ω_t + u·∇ω = ν∇²ω + Ra ∂ₓT` (or `−gA ∂ₓρ`); Euler `U_t + F(U)_x = 0`, `c=√(γp/ρ)`; Joukowski `Γ=4πUR sin(α+β)` | `Ra`, `Pr`, Atwood `A`, `γ`, `ε_r` | Nusselt number, Mixing Fraction (`0.2<ρ<0.8`), max ρ/p, shock speed, `C_L` |
| Heat & engines (`heat_flow`, `heat_engine`) | `∂T/∂t = ∇·(k(x,y)∇T) + S`; `PV=nRT`, `η = W/Q_H`, Carnot `η_C = 1 − T_C/T_H` | `k`, source/sink, reservoir temps | Mean/max/min T, gradient energy, work, efficiency, ΔS |

## 5. Electromagnetism & Plasma

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| Charged particles (`plasma`) | Lorentz `dv/dt = (q/m)(E + v×B)`, Boris pusher; E×B, mirror, Penning, dipole, Coulomb fields | `field_mode`, `b_strength`, `e_strength`, `charge` | Avg Speed, Cyclotron radius `r_c = v/(\|q/m\|B)`, `ω_c = \|q/m\|B`, Mean Kinetic E |
| Maxwell FDTD (`em_wave`, `maxwell_2d`) | Yee grid `∂Hₓ/∂t = −∂E_z/∂y`, `∂H_y/∂t = ∂E_z/∂x`, `∂E_z/∂t = (1/ε)(∂H_y/∂x − ∂Hₓ/∂y − J_z)`; `v = c/√ε` | `frequency`, `epsilon_bg/obs`, CFL `c·dt ≤ 0.707` | Field Energy `⟨E_z²⟩`, Max `\|E_z\|` |
| Electrostatics (`electrostatic`) | `∇²φ = −ρ/ε₀`, `E = −∇φ`, `U = ½∫\|E\|² dA` (SOR) | Charge layout, `ε₀` | Field energy, potential |
| Plasma (`plasma_pic`, `mhd`) | `∂²φ/∂x² = −ρ/ε₀` with CIC deposition + leapfrog; incompressible MHD `ω_t + {ψ,ω} = {A,j} + ν∇²ω`, `A_t + {ψ,A} = η∇²A` | `q/m`, `n₀`, `ν`, `η`, Alfvén `α` | Plasma frequency, electric-field energy, magnetic/kinetic energy |

## 6. Statistical Mechanics & Materials

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| Ising (`ising`, `ising_3d`) | `E = −J Σ⟨ij⟩ sᵢsⱼ − H Σsᵢ`, `ΔE = 2sᵢ(JΣ_nn sⱼ + H)`, `P = min(1, e^{−ΔE/T})`, `T_c ≈ 2.269 J/k_B` | `temperature`, `field`, `coupling`, update order | Magnetization `m`/`\|m\|`, Energy/spin, Domain-wall % |
| Molecular dynamics (`molecular_dynamics`, `hard_disks`) | Lennard-Jones `V(r)=4ε[(σ/r)¹²−(σ/r)⁶]`; elastic disks `mv' = mv + 2(v·n)n` | `ε`, `σ`, density, thermostat `T` | Kinetic/total E, temperature, pressure, `g(r)`, speed histogram |
| Percolation / sandpile / phonons (`percolation`, `sandpile`, `phonon_lattice`) | `p_c(site) = 0.592746`, `P_∞ = S_max/N`; topple `z ≥ 4 ⇒ z−=4, nbrs+=1`; `ω(k) = 2√(k/m)\|sin(ka/2)\|` | Occupancy `p`, threshold `th`, spring `k` | Spanning cluster size, avalanche size/mean, dispersion, MSD |
| Brownian / stochastic resonance (`brownian`, `stochastic_resonance`, `galton`) | Overdamped Langevin `dx = (v_drift − (k/γ)x)dt + √(2kT/γ)dW`, `MSD = 4Dt`, `D=kT/γ`; driven double-well | `T`, drag `γ`, trap `k`, noise `D`, drive `A,f` | MSD(t), mean position, switching rate, histogram vs binomial |
| Phase separation / growth (`cahn_hilliard`, `reaction`, `crystal_growth`, `dla`) | `∂c/∂t = M∇²μ`, `μ = c³ − c − κ∇²c`; Gray-Scott `u_t = Dᵤ∇²u − uv² + F(1−u)`, `v_t = D_v∇²v + uv² − (F+k)v`; `N(R) ~ R^{D_f}` | `F`, `k`, `Dᵤ`, `D_v`, `M`, `κ`, anisotropy | Free energy, interface length, domain count, B mass, coverage %, fractal dimension |

## 7. Biology & Complex Systems

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| Excitable media (`fitzhugh_nagumo`, `bz_reaction`, `turing`) | `v_t = v − v³/3 − w + D∇²v + I`, `w_t = ε(v+β−γw)`; Oregonator; Gierer–Meinhardt `a_t = D_a∇²a + ρa²/h − μ_a a` | `stimulus`, `ε`, `β`, `γ`, `D`, feed/decay | Excited fraction (`v>0`), mean recovery, pattern contrast |
| Neural networks (`izhikevich_network`) | `v' = 0.04v² + 5v + 140 − u + I`; spike reset `v ≥ 30 mV ⇒ v←c, u←u+d` | `a,b,c,d`, synaptic gain, input current | Firing rate, membrane traces, population rhythm |
| Collective motion (`boids`, `kuramoto`, `physarum`, `slime_mold`) | Reynolds steering `a = w_s S + w_a A + w_c C`; Kuramoto `θ̇ᵢ = ωᵢ + (K/degᵢ)Σsin(θⱼ−θᵢ)`; trail `∂Φ/∂t = D∇²Φ − δΦ + deposit`, conductance `dD/dt = \|Q\|^γ − μD` | `separation/alignment/cohesion`, `K`, `spread`, `agents`, `behavior_mode` | Order `φ` or `r` (0 disordered → 1 synchronized), mean speed, trail mass, active veins, sync order |
| Population / epidemic / CA (`lotka_volterra`, `epidemic`, `traffic`, `hopfield`, `celauto`, `falling_sand`, `wildfire`, `lenia`) | `ẋ = αx − βxy`, `ẏ = δxy − γy`; SIR `dS/dt = −βSI/N`, `dI/dt = βSI/N − γI`, `R_eff = R₀S/N`; Nagel–Schreckenberg `v ← min(v+1, v_max, gap)`; Hopfield `w_ij = (1/N)Σξᵢξⱼ` | `α,β,δ,γ`, `R₀`, `v_max`, density, learning patterns | Prey/predator, infected fraction `I`, jam flow, overlap, active cells |

## 8. Astronomy & Gravity

| System | Core equation | Key params | Primary metrics |
|---|---|---|---|
| N-body / three-body (`nbody`, `three_body`, `orbital3d`) | `aᵢ = Σ G mⱼ(rⱼ−rᵢ)/(\|rⱼ−rᵢ\|²+ε²)^{3/2}`; Barnes-Hut quadtree (`θ`), symplectic leapfrog; `K = Σ½m\|v\|²`, `U = −ΣGmᵢmⱼ/√(r²+ε²)` | `G`, `softening ε`, `theta`, `dt`, `count` | Kinetic/Potential/Total E, Energy Drift `(E−E₀)/\|E₀\|·100%`, normalized `E/\|E₀\|` |
| Restricted 3-body / resonance (`orbital_resonance`) | `r'' = −GM_sun r/\|r\|³ + GM_p[(r_p−r)/\|r_p−r\|³ − r_p/R_p³]`, planet `ω = R_p^{−3/2}` | `planet_mass`, `planet_radius`, `asteroids` | Mean radius, resonant fraction (2:1, 3:1, 3:2), gap structure |
| Relativistic orbits / lensing (`precession`, `blackhole`, `grav_wave`, `spiral_galaxy`) | `a = −GM r/r³ − g·GM·h² r/r⁵`; Schwarzschild deflection `α = 4GM/(c²b)`, `b_crit = (3√3/2)R_s`, `θ_E = √(4R_s/D)`; quadrupole `f_orb = √(GM/a³)`, `f_GW = 2f_orb`, `da/dt = −(64/5)m₁m₂M/[a³(1−e²)^{7/2}]` | `g` (precession), impact parameter, binary masses/separation | Perihelion advance, Einstein-ring radius, GW frequency, strain, chirp rate `df_GW/dt` |
| Relativity (`relativity`) | `γ = 1/√(1−β²)`, Doppler `f_obs = f_emit√(1−β²)/(1−βcosθ)`, beaming `I_obs = δ⁴I_emit` | `β = v/c`, viewing angle θ | Boost β, shifted frequency, beaming intensity, proper vs coordinate time |

## Interpreting Common Metrics

- **Energy Drift %**: `(E − E₀)/scale · 100%`; near 0 for symplectic/unitary integrators. Positive secular growth means `dt` is too coarse or `softening`/`theta` too aggressive; negative drift usually means explicit damping.
- **Lyapunov λ**: Largest finite-time exponent; `λ > 0` signals chaos (sensitivity to initial conditions). In `pendulum` it is a non-renormalized ratio `ln(d_max/d₀)/t` and saturates once divergence reaches system size; in `lorenz` it is Benettin-renormalized via the variational tangent.
- **Max Divergence / Ghost spread**: Euclidean distance between the reference orbit and perturbed ghost trajectories; grows roughly `∝ d₀ e^{λt}` until saturation.
- **Norm `⟨ψ|ψ⟩`**: Probability integral; stays ≈ 1 under unitary split-step evolution (drift < 1e-4), but pointer injection adds amplitude without renormalizing.
- **Wave Energy / Field Energy**: Mean `½u²` (waves) or `⟨E_z²⟩` (Maxwell); potential proxy only in `wave` (kinetic term omitted). Oscillations indicate standing modes; exponential decay indicates damping or sponge absorption.
- **Viscosity ν / Reynolds Re (`fluid`)**: `ν = (1/ω − ½)/3`; `Re = 0.1·ny/ν`. Low `ω` → high viscosity → steady flow; high `ω` (near 1.9) → low viscosity → unsteady vortex shedding.
- **Magnetization / Order parameter `φ`/`r`**: `0` = disordered/uncorrelated, `1` = fully ordered/synchronized; sudden change near `T_c ≈ 2.269` (Ising) or coupling threshold `K_c` (Kuramoto) marks a phase transition.
- **Excited fraction / Mixing fraction / Coverage**: Spatial fractions (`v > 0`, `0.2 < ρ < 0.8`, `v > 0.15`); plateaus mark saturation, fronts mark wave propagation.
- **Normalized Energy (`three_body`)**: `E / |E₀|`; constant ≈ 1 confirms conservation; drift reveals integrator/softening error.
- **Steps / Time**: Numerical progress counters (substeps or frames); changing `time_scale` changes steps/frame, not the physics trajectory per simulated time.
