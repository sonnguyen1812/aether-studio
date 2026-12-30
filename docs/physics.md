# Aether Physics Reference

## Gravity — N-Body (`nbody`)
- **Algorithm**: Barnes-Hut quadtree (`O(N log N)`), direct sum for `N <= 32`.
- **Integrator**: Symplectic leapfrog (kick-drift-kick), 1 acceleration evaluation per step.
- **Force**: `a_i = Σ_j G m_j (r_j - r_i) / (|r_j - r_i|² + ε²)^{3/2}`
- **Presets**: Galaxy Collision (two zero-momentum disks), Solar System (Keplerian orbits + moons), Figure-8 Three-Body Choreography (Chenciner-Montgomery), Binary Star Disk, Cluster Collapse.
- **Invariants tested**: energy drift `< 2%` on figure-8, `< 5%` on solar system.

## Fluid — Lattice Boltzmann (`fluid`)
- **Algorithm**: 2D D2Q9 Lattice Boltzmann Method with BGK collision, streaming, bounce-back / obstacle walls, buoyancy force, and mouse force injection.
- **Observables**: density, velocity field, vorticity/curl magnitude, dye advection.

## Waves — 2D Wave Equation (`wave`)
- **Algorithm**: explicit finite-difference wave equation `∂²u/∂t² = c² ∇²u` with damping and boundary conditions.
- **Features**: mouse pulse injection, continuous harmonic sources, double-slit barrier, presets for interference and reflection.

## Chaos — Double Pendulum (`pendulum`)
- **Algorithm**: RK4 integration of coupled Lagrangian equations for two/three-link pendulums.
- **Observables**: total mechanical energy, energy drift, phase-space trajectories, Lyapunov-like divergence between nearby initial conditions.

## Chaos — Strange Attractors (`lorenz`)
- **Systems**: Lorenz (`σ, ρ, β`), Rössler, Aizawa, Thomas.
- **Algorithm**: RK4 with 3D perspective projection (`Vec3::project`) and pointer-controlled yaw/pitch/zoom.

## Patterns — Reaction-Diffusion (`reaction`)
- **Algorithm**: Gray-Scott two-species reaction-diffusion `∂u/∂t = Du ∇²u - uv² + F(1-u)`, `∂v/∂t = Dv ∇²v + uv² - (F+k)v`.
- **Presets**: Coral, Mitosis, Maze, Spots, Worms, Solitons.

## Electromagnetism — Plasma (`plasma`)
- **Algorithm**: Boris pusher / RK4 for charged particles in uniform E/B (ExB drift), magnetic mirror bottle, Penning trap, current-wire dipole, and Coulomb interaction.

## Fractals (`fractal`)
- **Sets**: Mandelbrot, Julia, Burning Ship, Newton.
- **Coloring**: smooth escape-time iteration count mapped through scientific colormaps; interactive pan and zoom.

## Quantum — Wave Packet (`quantum`)
- **Algorithm**: 2D split-step Fourier method (`crate::math::fft::fft2d`) for `iħ ∂ψ/∂t = -ħ²/(2m) ∇²ψ + Vψ`.
- **Potentials**: free dispersion, harmonic trap, double slit, barrier tunneling, vortex pair.
- **Invariants tested**: probability norm conservation (`< 1e-4` drift), dispersion, harmonic confinement.

## Statistical Mechanics — Ising Model (`ising`)
- **Algorithm**: 2D Metropolis Monte Carlo with periodic boundary conditions, coupling `J`, external field `H`, temperature `T`; critical temperature `Tc ≈ 2.269 J/kB`.
- **Observables**: magnetization `|m|`, energy per spin, domain walls.

## Statistical Mechanics — Abelian Sandpile (`sandpile`)
- **Algorithm**: Abelian sandpile toppling at threshold 4 with avalanche tracking and self-organized criticality.
- **Invariant tested**: total grain conservation (`added = Σheight + 4·topplings`).

## Mechanics — Mass-Spring Cloth (`cloth`)
- **Algorithm**: Verlet integration with structural, shear, and bend constraints; gravity, wind, damping, pinned nodes, pointer interaction.

## Emergence — Boids Flocking (`boids`)
- **Algorithm**: Reynolds flocking (separation, alignment, cohesion, vision radius, speed limits, mouse attractor/repeller, wrap or boundary steering).
- **Observables**: polarization/order parameter, mean speed, neighbor count.

## Waves — KdV Solitons (`soliton`)
- **Equation**: `∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0`, exact soliton `u = (2κ²/nl) sech²(κ(x - 2·disp·nl·A·t))`.
- **Algorithm**: 1D split-step Fourier (`N = 256`, `L = 64`, periodic): linear dispersion half-step `exp(i·disp·k³·h/2)` in Fourier space (`fft1d`) sandwiched around an RK4 nonlinear advection step using conservative flux `-3·nl/(2Δx)·(u_{i+1}² - u_{i-1}²)`, with adaptive sub-stepping and optional exponential damping.
- **Observables**: soliton peaks, L2 norm, mass `∫u dx`, scrolling space-time kymograph.

## Electromagnetism — 1D Maxwell EM Waves (`em_wave`)
- **Equation**: `∂B_z/∂t = -∂E_y/∂x`, `∂E_y/∂t = -(1/ε) ∂B_z/∂x`, with dielectric `ε = n²`.
- **Algorithm**: 1D Yee staggered-grid FDTD (`NX = 400`), CFL parameter `s ∈ [0.1, 0.9]`, Gaussian pulse or continuous harmonic source, Mur first-order absorbing boundaries or reflective walls, optional exponential damping, dielectric slab with reflection/transmission diagnostics.
- **Presets**: Vacuum Pulse, Dielectric Slab, Fabry-Perot Cavity, Standing Wave, Impedance Mismatch.

## Quantum — Hydrogen Atom Orbitals (`hydrogen`)
- **Equation**: `ψ_nlm(r,θ,φ) = R_nl(r) Y_lm(θ,φ)`, energy levels `E_n = -13.6 / n² eV`.
- **Algorithm**: analytical hydrogenic eigenstates: associated Laguerre polynomials via three-term recurrence for `R_nl(r)` and associated Legendre recurrence for real spherical harmonics `Y_lm(θ,φ)`; 2D cross-sections (`xz`/`xy`/`yz`) of `|ψ_nlm|²` with phase hue, nodal contours, zoom/pan, and hybrid superposition.
- **Presets**: 1s, 2s, 2p, 3d, 4f, Hybrid Superposition.

## Statistical Mechanics — Brownian Motion & Langevin (`brownian`)
- **Equation**: overdamped Langevin `dx = (v_drift - (k/γ)x + v_active) dt + √(2kT/γ) dW`; `MSD(t) = 4Dt`, `D = kT/γ`.
- **Algorithm**: Euler-Maruyama integration in 2D with Gaussian noise (`√(2T/γ·dt)`), linear drag `γ`, harmonic optical trap `k`, constant drift, self-propelled active particles (rotating heading), pointer vortex force, trails and live `MSD(t)` vs `4Dt` inset.
- **Presets**: Free Diffusion, Optical Trap, Drift Flow, Active Matter, Colloid Mix.

## Patterns — Dendritic Crystal Growth (`crystal_growth`)
- **Equation**: `dT/dt = D ∇²T`, attachment probability `P_attach ~ p · (1 + A cos(nθ)) · (T_supercool / T_ambient)`.
- **Algorithm**: anisotropic diffusion-limited aggregation on a `140×140` grid: 4-neighbor discrete Laplacian temperature diffusion with supercooling depletion and crystal heat sink, stochastic frontier attachment with surface-tension anisotropy (`6`-fold, `4`-fold, or isotropic), symmetry replication (`n`-fold rotation), multiple crystal seeds.
- **Presets**: Snowflake, Dendrite, Hoarfrost, Sea Ice, Coral Crystal.

## Geophysics — 2D Seismic Elastic Waves (`seismic`)
- **Equation**: `ρ ∂v/∂t = ∇·σ`, `∂σ/∂t = λ(∇·v)I + μ(∇v + ∇vᵀ)` (P-SV elastodynamics, `vp = √((λ+2μ)/ρ)`, `vs = √(μ/ρ)`).
- **Algorithm**: velocity-stress staggered-grid FDTD on 2D grid with Gaussian pulse sources, free-surface boundary, quadratic sponge absorbing layer, CFL-limited sub-stepping (`0.55/(vp_max√2)`), layered crust, basin velocity inversion, and fault rupture line source.
- **Presets**: Earthquake Point Source, Layered Crust, Basin Amplification, Fault Rupture, Lamb's Problem.

## Mechanics — Rigid Body Dynamics (`rigid_body`)
- **Equation**: Euler's equations `I₁ω̇₁ = (I₂−I₃)ω₂ω₃ + τ₁` (cyclic) with quaternion kinematics `q̇ = ½ q ⊗ (0, ω)`.
- **Algorithm**: RK4 integration of body-frame angular velocity `ω` and unit quaternion `q` (re-normalized each step), optional damping and gravity torque, 3D perspective rendering of principal axes and box; tracks rotational energy, angular momentum, and quaternion norm error.
- **Presets**: Dzhanibekov Flip, Stable Spin, Tumbling Box, Asymmetric Top, Precessing Gyro.

## Statistical Mechanics — Percolation & Clusters (`percolation`)
- **Equation**: `p_c(site, square) = 0.592746`, order parameter `P_∞ = S_max / N`.
- **Algorithm**: 2D site and bond percolation on a `96×96` lattice with union-find (path-compressed) cluster labeling, spanning cluster detection across opposite boundaries, invasion percolation growth, and interactive `p` sweep through the critical threshold `p_c ≈ 0.5927`.
- **Presets**: Random Site, Spanning Cluster, Near Threshold, Invasion Growth, Lattice Clusters.

## Quantum — Bose-Einstein Condensate (`gpe`)
- **Equation**: 2D Gross-Pitaevskii equation `i ∂ψ/∂t = [-1/2 ∇² + g|ψ|² + V(r)] ψ`.
- **Algorithm**: 2D split-step Fourier (`N = 64`, `L = 16`, periodic) alternating kinetic half/full steps `exp(-i k² dt/2)` via `fft2d` with position-space potential + nonlinear interaction phase `exp(-i(V + g|ψ|²)dt)`, optional dissipation, vortex phase imprinting, harmonic trap, and phase-winding vortex detection.
- **Presets**: Vortex Lattice, Dark Soliton, Breathing Condensate, Dipole Oscillation, Quantum Turbulence.

## Mechanics — Elastic Beam Buckling (`elastic_beam`)
- **Equation**: large-deflection discrete elastica `ρA ü = ∂/∂x(EI ∂²u/∂x²) + ρAg`, inextensible segment constraint `|p_{i+1} - p_i| = L0`.
- **Algorithm**: discrete chain of `12–64` nodes with second-difference bending forces, gravity, damping, Verlet position integration, and 4 Gauss-Seidel distance-constraint projection iterations per substep; supports fixed/pinned anchors, end compression, sinusoidal base drive, and pointer dragging.
- **Presets**: Cantilever Sag, Buckling Column, Bridge Span, Driven Oscillator, Snap Arch.

## Chaos — Magnetic Pendulum (`magnetic_pendulum`)
- **Equation**: `a = -k·pull·r - c·v + Σ_i s (m_i - r)/(|m_i - r|² + ε²)^{3/2}` with `ε² = 0.015`.
- **Algorithm**: RK4 integration (sub-stepped) of 2D damped pendulum over two or three inverse-cube magnetic wells, optional rotational drive term, trail history, and a `24×18` grid integration for fractal basin-of-attraction coloring.
- **Presets**: Three Magnets, Fractal Basins, Two Magnets, Driven Swirl, Chaotic Swarm.

## Magnetism — Spin Waves & Magnons (`spin_wave`)
- **Equation**: Landau-Lifshitz-Gilbert `ds_i/dt = -s_i × H_eff - α s_i × (s_i × H_eff)`, `H_eff = J(s_{i-1}+s_{i+1}) + B ẑ + K(s_i·e)e + h_drive`.
- **Algorithm**: 1D classical Heisenberg spin chain (`N = 56`) with explicit Euler step followed by unit-sphere renormalization per substep; exchange, Zeeman, anisotropy, Gilbert damping, oscillatory drive, random spin-glass bonds, and domain-wall/ferromagnetic-resonance diagnostics.
- **Presets**: Spin Wave Packet, Domain Wall, Ferromagnetic Resonance, Antiferromagnetic Chain, Spin Glass.

## Plasma — Magnetohydrodynamics (`mhd`)
- **Equation**: 2D incompressible MHD in vorticity-flux form `ω_t + {ψ,ω} = {A,j} + ν∇²ω`, `A_t + {ψ,A} = η∇²A` (Poisson brackets, `ψ = ∇⁻²ω`, `j = ∇⁻²A`).
- **Algorithm**: `64×64` pseudo-spectral Poisson solve (`fft2d`) for streamfunction `ψ` and current `j`, 2nd-order central finite differences for gradients/Laplacian and Poisson brackets, RK2 (midpoint) time stepping with CFL + viscous sub-stepping; `B = (∂_y A, -∂_x A)`.
- **Presets**: Orszag-Tang Vortex, Current Sheet, Kelvin-Helmholtz, Magnetosonic Pulse, Taylor-Green MHD.

## Optics — Fourier Optics & Diffraction (`fourier_optics`)
- **Equation**: Fraunhofer `I = |FFT(aperture)|²`; Fresnel `I = |IFFT(FFT(a) · exp(-iπλz(f_x²+f_y²)))|²`.
- **Algorithm**: `64×64` 2D scalar diffraction using `fft2d`: binary aperture masks (single/double slit, circular Airy, hexagonal, grating), optional quadratic Fresnel transfer-function phase ramp, fftshift centering, and log-scaled intensity display.
- **Presets**: Single Slit, Double Slit, Airy Disk, Hexagonal Aperture, Diffraction Grating.

## Statistical Mechanics — Lennard-Jones Molecular Dynamics (`molecular_dynamics`)
- **Equation**: pairwise Lennard-Jones potential `V(r) = 4ε[(σ/r)¹² - (σ/r)⁶]`, force `F(r) = -∇V`, Newton's equations `m r̈ = F`.
- **Algorithm**: 2D/3D particle molecular dynamics with truncated/shifted Lennard-Jones forces, velocity-Verlet (or symplectic leapfrog) integration, periodic boundaries, and thermostat control; tracks kinetic/total energy and temperature.
- **Observables**: kinetic/potential/total energy, temperature, pressure, velocity distribution.

## Plasma — 1D Electrostatic PIC (`plasma_pic`)
- **Equation**: Vlasov-Poisson / particle equations `dx/dt = v`, `dv/dt = (q/m) E`, `∂²φ/∂x² = -ρ/ε₀`, `E = -∂φ/∂x`.
- **Algorithm**: 1D electrostatic particle-in-cell: macroparticle push (Boris/leapfrog) on a periodic grid, charge deposition to grid (cloud-in-cell / nearest-grid-point), Poisson field solve (FFT or finite-difference), and field interpolation back to particles.
- **Observables**: two-stream / Landau damping growth, plasma frequency, phase-space `(x, v)` structures, electric field energy.

## Patterns — Quasicrystal & Diffraction (`quasicrystal`)
- **Equation**: multi-wave interference `ψ(r) = Σ_j cos(k_j · r + φ_j)` with `n`-fold rotational wavevectors `k_j` (e.g., 5-, 8-, or 12-fold), diffraction intensity `I(q) = |FFT(ψ)|²`.
- **Algorithm**: `n`-fold plane-wave superposition on a 2D grid with optional phason/twist phase control, combined with 2D FFT (`fft2d`) to produce sharp non-crystallographic Bragg peaks; supports real-space and reciprocal-space views.
- **Presets**: 5-fold, 7-fold, 8-fold, 12-fold quasicrystals.

## Fluid — Joukowski Airfoil Flow (`airfoil`)
- **Equation**: complex potential of uniform flow + vortex around a cylinder `w(ζ) = U(ζ e^{-iα} + R² e^{iα}/ζ) + (iΓ/2π) ln ζ`, mapped by Joukowski `z = ζ + a²/ζ`; Kutta condition `Γ = 4π U R sin(α + β)` sets circulation at trailing edge.
- **Algorithm**: analytical potential-flow evaluation on a 2D grid via conformal mapping of a circle with camber/thickness parameters, velocity `dw/dz = (dw/dζ)/(dz/dζ)` for streamlines, pressure coefficient `C_p = 1 - |v/U|²`, and lift `L' = ρ U Γ`.
- **Observables**: streamlines, `C_p` distribution, lift coefficient `C_L`, stagnation points, circulation.

## Fluid — 1D Euler Shock Tube (`shock_tube`)
- **Equation**: 1D compressible Euler equations `∂U/∂t + ∂F(U)/∂x = 0`, with conservative state `U = [ρ, ρu, E]`, flux `F = [ρu, ρu² + p, u(E + p)]`, and ideal-gas pressure `p = (γ - 1)(E - ρu²/2)`, sound speed `c = √(γp/ρ)`.
- **Algorithm**: `N = 256` finite-volume grid on `L = 1.0` using the HLL approximate Riemann solver with wave speeds `S_L = min(u_L - c_L, u_R - c_R)`, `S_R = max(u_L + c_L, u_R + c_R)`, forward Euler flux update, CFL-limited sub-stepping (`h_cfl = 0.4 Δx / max(|u| + c)`, up to 16 substeps), positivity clamping on density and energy, density kymograph history (`192` rows) plus live bottom waveform, and pointer Gaussian pressure injection.
- **Presets**: Sod Shock Tube, Blast Wave, Shu-Osher, Strong Shock, Contact Discontinuity.
- **Observables**: max density, max pressure, shock speed, CFL, steps.
- **Invariants tested**: positivity of density and pressure across presets, Sod rarefaction/contact/shock structure, shock speed bounds.

## Thermodynamics — 2D Heat Conduction (`heat_flow`)
- **Equation**: heterogeneous heat diffusion `∂T/∂t = ∇·(k(x,y) ∇T) + S(x,y)` with spatially varying conductivity `k`, diffusivity scaling, and source/sink terms.
- **Algorithm**: 2D explicit finite-difference grid (`64×64` or `96×96`) with conservative face-averaged conductances `0.5(k_i + k_j)(T_j - T_i)`, CFL-limited sub-stepping (`1..12` substeps), fixed-temperature Dirichlet regions/sinks, moving orbital source, pointer temperature brush, and view modes for temperature, conductivity, and heat flux magnitude `k|∇T|`.
- **Presets**: Uniform Rod, Composite Wall, Heat Sink, Moving Source, Cold Spot.
- **Observables**: mean/max/min temperature, gradient energy `Σ|∇T|²`, steps.

## Statistical Physics — Stochastic Resonance (`stochastic_resonance`)
- **Equation**: driven bistable double-well Langevin system with potential `V(x) = barrier·(x² - 1)² - A x cos(2π f t)`, equation of motion `ẍ = -4·barrier·x(x² - 1) + A cos(2π f t) - γ ẋ + √(2D) ξ(t)`.
- **Algorithm**: `120–300` particles advanced by sub-stepped Euler-Maruyama (`h ≤ 0.008`) with Gaussian white noise (`xorshift64*` + Box-Muller), position/velocity clamping, inter-well switch counting, synchronization accumulator, and DrawList rendering of the double-well curve, particle trails, and scrolling mean-position vs drive waveform.
- **Presets**: Stochastic Resonance, Bistable Switch, Periodic Escapes, Kramers Escape, Synchronization.
- **Observables**: switching rate, mean position, synchronization, energy, steps.

## Astrophysics — Gravitational Wave Chirp (`grav_wave`)
- **Equation**: compact binary quadrupole inspiral with Keplerian frequency `f_orb = √(GM/a³)`, GW frequency `f_GW = 2 f_orb`, strain `h ~ (0.25 M / a) / D · 1/(1 - e²) · e^{-2.5 t_rd}`, orbital decay `da/dt = -(64/5) m₁ m₂ M / [a³ (1 - e²)^{7/2}]` (scaled), and chirp rate `df_GW/dt = 1.5 f_GW (da/dt)/a`.
- **Algorithm**: explicit first-order decay of orbital separation `a` (clamped at merger threshold `0.28` triggering exponential ringdown), orbital phase integration `φ̇ = 4 f_orb`, analytic 2D quadrupole radiation pattern `h(r,θ) ∝ (a/(r+0.35)) e^{-0.45r} cos(2(θ-φ) + k r)` plus near-field term, companion chirp/ringdown waveform strip, and pointer scrubbing of phase/separation.
- **Presets**: Binary Inspiral, Chirp, Ringdown, Circular Orbit, Extreme Mass Ratio.
- **Observables**: GW frequency, strain amplitude, chirp rate, separation, steps.

## Patterns — Cahn-Hilliard Phase Separation (`cahn_hilliard`)
- **Equation**: Cahn-Hilliard phase-field model `∂c/∂t = M ∇²μ`, `μ = c³ - c - κ ∇²c`, from the Ginzburg-Landau free energy `F = ∫[(c² - 1)²/4 + (κ/2)|∇c|²] dx`.
- **Algorithm**: periodic `64×64` pseudo-spectral semi-implicit scheme via `fft2d`: nonlinear term `c³ - 2c` transformed to Fourier space, linear operator inverted implicitly with denominator `1 + dt·M·k²(1 + κ k²)`, inverse FFT back to real space; smoothed-noise/droplet/wetting initialization with mean-composition preservation, pointer painting/erasing, and connected-domain counting.
- **Presets**: Spinodal Decomposition, Droplets, Bicontinuous, Coarsening, Wetting Film.
- **Observables**: free energy, interface length, mean composition, domain count.
- **Invariants tested**: free-energy decay, interface growth, mean composition conservation (`< 1e-6`).

## Waves — Sine-Gordon Solitons (`sine_gordon`)
- **Equation**: 1D damped sine-Gordon equation `∂²u/∂t² = c² ∂²u/∂x² - m sin(u) - γ ∂u/∂t` on a periodic ring (`N = 256`, `L = 64`); exact kink/antikink `u = 4 arctan(exp(±γ_L (x - vt)/w))` with width `w = 1/√m`, Lorentz factor `γ_L = 1/√(1 - v²/c²)`, and energy `E = ∫[½v² + ½c²u_x² + m(1 - cos u)] dx`.
- **Algorithm**: 1D finite-difference Laplacian with periodic wrap, velocity-Verlet (kick-drift-kick) sub-stepped at CFL `h_max = 0.4 Δx / c`; presets initialize kink-antikink, breather, kink-kink, Gaussian phonon wave packet, and multi-kink chain; pointer injects kink profile; kymograph and live waveform rendering with kink counting via `cos(u)` crossings.
- **Presets**: Kink-Antikink Collision, Breather Oscillation, Kink-Kink Collision, Phonon Wave Packet, Sine-Gordon Chain.
- **Observables**: max amplitude, soliton energy, kink count, speed, steps.

## Quantum — Bloch Oscillations (`bloch`)
- **Equation**: 1D tight-binding Schrödinger equation `iħ ∂ψ_n/∂t = -J(ψ_{n+1} + ψ_{n-1}) + F a n ψ_n`, Bloch dispersion `E(k) = -2J cos(ka)`, group velocity `v_g = (2Ja/ħ) sin(ka)`, Bloch frequency `ω_B = Fa/ħ`, period `T_B = 2πħ/(Fa)`, amplitude `A_B = 2J/(Fa)`, and Wannier-Stark ladder spacing `ΔE = Fa`.
- **Algorithm**: unitary time evolution on an `N`-site 1D tight-binding lattice (split-step/Crank-Nicolson or RK4) with Gaussian wave-packet initialization, optional on-site disorder, and diagnostics for site probabilities `|ψ_n|²`, mean position, packet width, mean velocity, and band energy.
- **Presets**: Bloch Oscillation, Wannier-Stark Ladder, Landau-Zener Tunneling, Free Packet, Band Scan.

## Fluid — Nonlinear Ocean Waves (`ocean_wave`)
- **Equation**: gravity-capillary dispersion `ω² = g k + σ k³`; directional surface elevation synthesized from `12` components with weak Stokes second-harmonic correction `η = Σ a_i [sin θ_i + ½(k₀ a) cos² θ_i sin θ_i]`, `θ_i = k_i (x cos α_i + y sin α_i) - ω_i t + φ_i`; wave energy `E = Σ ½ g a_i²`; impulse rings propagate at speed `3.0` with Gaussian-cosine packet decay.
- **Algorithm**: analytic multi-component directional spectrum (`WAVES = 12`, seeded LCG wavenumbers around `k₀ = 2π/λ`, angular spread, `1/(1 + 2.2 f)` rolloff, wind scaling, normalized to wave height), real-time surface evaluation over a resolution-capped grid, gradient-based foam/caustic shading, `14` orbital buoys advected by phase velocities `ω a cos θ · 0.35`, and pointer impulse rings.
- **Presets**: Swell, Storm Sea, Rogue Wave, Capillary Ripples, Ship Wake.
- **Observables**: wave height, steepness `H·k`, wave energy, period, steps.

## Fluid — Darcy Flow in Porous Media (`porous_flow`)
- **Equation**: Darcy's law `q = -(K/μ) ∇p` coupled with incompressible mass conservation `∇·((K(x,y)/μ) ∇p) = 0` (or pressure diffusion `φ μ c_t ∂p/∂t = ∇·(K ∇p)`) and tracer/saturation transport `∂s/∂t + ∇·(s q) = 0`.
- **Algorithm**: 2D heterogeneous permeability grid with a finite-difference/iterative pressure-Poisson solve (e.g. SOR or relaxation) for pressure `p`, face-centered Darcy flux `q = -(K/μ) ∇p`, boundary source/sink wells, and optional saturation/tracer advection through the permeability field.
- **Observables**: pressure field, Darcy flux magnitude, permeability distribution, flow rate, saturation/tracer front.

## Thermodynamics — Thermodynamic Heat Engine (`heat_engine`)
- **Equation**: ideal-gas law `PV = nRT`, internal energy `U = (f/2) nRT`, first law `dU = δQ - δW` with `δW = P dV`; isothermal `PV = const`, adiabatic `PV^γ = const`, Carnot efficiency `η_C = 1 - T_C/T_H`, cycle work `W = ∮ P dV`, and efficiency `η = W/Q_H`.
- **Algorithm**: quasi-static thermodynamic cycle integration on a `(P, V)` indicator diagram (e.g. Carnot/Otto/Stirling cycles) with animated piston/working-fluid state, hot/cold reservoir heat exchange, and live accounting of work, heat, efficiency, and entropy change.
- **Observables**: pressure, volume, temperature, cycle work, heat absorbed/rejected, thermal efficiency.

## Relativity — Special Relativity Doppler (`relativity`)
- **Equation**: Lorentz factor `γ = 1/√(1 - β²)` (`β = v/c`), relativistic Doppler shift `f_obs = f_emit √(1 - β²)/(1 - β cos θ)`, aberration `cos θ' = (cos θ - β)/(1 - β cos θ)`, Doppler factor `δ = 1/[γ(1 - β cos θ)]`, relativistic beaming `I_obs = δ⁴ I_emit`, and time dilation `dt' = γ dτ`.
- **Algorithm**: analytic relativistic wavefront/ray transformation under Lorentz boosts in 2D/3D perspective, mapping emitted wavefronts and emitter trajectories to the observer frame with Doppler frequency/color shifting, beaming intensity, and optional light-clock / twin-paradox time-dilation visualization.
- **Observables**: boost velocity `β`, Doppler-shifted frequency/color, aberration angle, beaming intensity, proper vs coordinate time.
