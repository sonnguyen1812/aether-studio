# Aether Physics Simulation Catalog

This catalog lists every simulation registered in `crates/aether-core/src/sims/mod.rs` (89 simulations total), grouped by category. Simulation IDs, names, categories, and governing equations are taken directly from each simulation's `META` definition.

## Summary by Category

| Category | Count | Simulation IDs |
|---|---|---|
| Acoustics | 1 | `chladni` |
| Astrophysics | 1 | `grav_wave` |
| Biology | 2 | `slime_mold`, `turing` |
| Chaos | 7 | `billiards`, `chaos_map`, `chua_circuit`, `lorenz`, `magnetic_pendulum`, `pendulum`, `rossler_attractor` |
| Chemistry | 1 | `bz_reaction` |
| Complex Systems | 7 | `celauto`, `epidemic`, `falling_sand`, `hopfield`, `lotka_volterra`, `traffic`, `wildfire` |
| Electromagnetism | 4 | `electrostatic`, `em_wave`, `maxwell_2d`, `plasma` |
| Emergence | 3 | `boids`, `kuramoto`, `physarum` |
| Fluid | 10 | `airfoil`, `fluid`, `kelvin_helmholtz`, `ocean_wave`, `porous_flow`, `rayleigh_benard`, `rayleigh_taylor`, `shock_tube`, `sph`, `vortex` |
| Fractals | 3 | `fractal`, `mandelbulb`, `raymarch3d` |
| Geophysics | 2 | `erosion`, `seismic` |
| Gravity | 7 | `blackhole`, `nbody`, `orbital3d`, `orbital_resonance`, `precession`, `spiral_galaxy`, `three_body` |
| Growth | 1 | `dla` |
| Magnetism | 1 | `spin_wave` |
| Mechanics | 6 | `cloth`, `coupled_pendulums`, `double_pendulum`, `elastic_beam`, `fpu_chain`, `rigid_body` |
| Neuroscience | 2 | `fitzhugh_nagumo`, `izhikevich_network` |
| Optics | 2 | `fourier_optics`, `rayoptics` |
| Patterns | 6 | `cahn_hilliard`, `crystal_growth`, `lenia`, `phyllotaxis`, `quasicrystal`, `reaction` |
| Plasma | 2 | `mhd`, `plasma_pic` |
| Quantum | 5 | `bloch`, `gpe`, `hydrogen`, `quantum`, `quantum_walk` |
| Relativity | 1 | `relativity` |
| Statistical | 9 | `brownian`, `galton`, `hard_disks`, `ising`, `ising_3d`, `molecular_dynamics`, `percolation`, `phonon_lattice`, `sandpile` |
| Statistical Physics | 1 | `stochastic_resonance` |
| Thermodynamics | 2 | `heat_engine`, `heat_flow` |
| Waves | 3 | `sine_gordon`, `soliton`, `wave` |

## Acoustics

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `chladni` | Chladni Plate Modes | Acoustics | `∇⁴u = k⁴u,  ψ = sin(mπx)sin(nπy) or J_m(kr)cos(mθ)` | Vibrating rectangular and circular plate eigenmodes with sand settling on nodal lines. |

## Astrophysics

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `grav_wave` | Gravitational Wave Chirp | Astrophysics | `f_orb = sqrt(GM/a^3), h ~ (M/a)/D, da/dt = -(64/5) m1 m2 M / a^3` | Inspiraling compact binary emitting quadrupole gravitational waves with chirping frequency. |

## Biology

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `slime_mold` | Slime Mold (Physarum polycephalum) | Biology | `dD/dt = \|Q\|^γ − μD,  Q = (D/L)Δp,  ∂Φ/∂t = D∇²Φ − δΦ + deposit,  θ' = θ ± Δθ` | Plasmodium chemotactic foraging, adaptive flow-network maze solving, and shuttle streaming. |
| `turing` | Turing Patterns (Morphogenesis) | Biology | `∂a/∂t = D_a∇²a + ρ(a²/h − μ_a a),  ∂h/∂t = D_h∇²h + ρ(a² − μ_h h)` | Gierer–Meinhardt activator–inhibitor symmetry breaking into spots, stripes, and labyrinths. |

## Chaos

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `billiards` | Chaotic Billiards | Chaos | `p(t+dt) = p + v dt,  v' = v − 2(v·n)n  (\|v\| conserved)` | Elastic billiard trajectories in Sinai, stadium, circular, mushroom, and triangular tables. |
| `chaos_map` | Chaos Maps & Bifurcation | Chaos | `x_{n+1} = r x_n (1 − x_n); Hénon: x' = 1 − a x² + y, y' = 0.3x; Standard: p' = p + K sin θ` | Logistic bifurcation, Lyapunov curves, cobweb orbits, Hénon, standard, and tent maps. |
| `chua_circuit` | Chua's Circuit | Chaos | `x' = α(y − x − f(x)),  y' = x − y + z,  z' = −βy,  f(x) = m1 x + ½(m0 − m1)(\|x+1\| − \|x−1\|)` | Autonomous piecewise-linear circuit producing the double-scroll chaotic attractor. |
| `lorenz` | Strange Attractors | Chaos | `Lorenz: dx/dt = σ(y − x), dy/dt = x(ρ − z) − y, dz/dt = xy − βz` | Four classical 3D strange attractors integrated with RK4, showing stretch-and-fold dynamics. |
| `magnetic_pendulum` | Magnetic Pendulum Chaos | Chaos | `a = -k*pull*r - c*v + sum s*(m_i - r)/(\|m_i - r\|^2 + eps^2)^(3/2)` | Magnetic pendulum bob with trails and a fractal basin map of final attractors. |
| `pendulum` | Double Pendulum Chaos | Chaos | `(m₁+m₂)l₁²θ̈₁ + m₂l₁l₂ cos(θ₁−θ₂)θ̈₂ = −m₂l₁l₂θ̇₂² sin(θ₁−θ₂) − (m₁+m₂)g l₁ sin θ₁` | Coupled double pendulum with RK4 integration, ghost ensembles, and energy tracking. |
| `rossler_attractor` | Rössler Attractor | Chaos | `dx/dt = −y − z,  dy/dt = x + a y,  dz/dt = b + z(x − c)` | Single-scroll chaotic attractor with sharp z-spikes, period-doubling, and funnel regimes. |

## Chemistry

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `bz_reaction` | Belousov–Zhabotinsky Reaction | Chemistry | `∂u/∂t = D_u∇²u + (1/ε)(u − u² − f v (u−q)/(u+q)),  ∂v/∂t = D_v∇²v + u − v` | Excitable Oregonator medium with autocatalytic waves, refractory wake, and spiral waves. |

## Complex Systems

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `celauto` | Cellular Automata Zoo | Complex Systems | `s(t+1) = F(N(s(t), r), s(t))` | Toroidal zoo of Life, HighLife, Brian's Brain, Rule 110, Wireworld, and Langton's Ant. |
| `epidemic` | Spatial Epidemic SIR | Complex Systems | `dS/dt=-beta*S*I/N-v, dI/dt=beta*S*I/N-gamma*I, dR/dt=gamma*I, Reff=R0*S/N` | Spatial SIR/SEIR cellular epidemic spread with infection and isolation brush tools. |
| `falling_sand` | Falling Sand Automaton | Complex Systems | `x(t+1) = F(x(t), neighbors); sand/water/oil settle downward, fire/steam rise` | Powder and fluid cellular-automaton sandbox with combustion, steam, and plant growth. |
| `hopfield` | Hopfield Network Memory | Complex Systems | `w_ij = (1/N) Σ_μ ξ_i^μ ξ_j^μ (i≠j),  E = −½ Σ w_ij s_i s_j,  s_i ← sign(Σ_j w_ij s_j)` | Hebbian associative memory recovering corrupted pixel patterns via energy descent. |
| `lotka_volterra` | Lotka–Volterra Predator–Prey | Complex Systems | `dx/dt = αx − βxy,  dy/dt = δxy − γy` | Coupled predator–prey oscillations with closed phase-space orbits and phase lag. |
| `traffic` | Traffic Flow CA | Complex Systems | `v ← min(v + 1, v_max, gap); p_brake ⇒ v − 1; x ← x + v (mod L)` | Nagel–Schreckenberg multi-lane ring road producing phantom traffic jams. |
| `wildfire` | Wildfire Spread CA | Complex Systems | `P(burn) = p0 * fuel * (1 - moisture) * (1 + w·u) * exp(k * dh)` | Cellular-automaton wildfire over noisy terrain with fuel, wind embers, and firebreaks. |

## Electromagnetism

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `electrostatic` | 2D Electrostatics | Electromagnetism | `∇²φ = -ρ/ε₀,  E = -∇φ,  U = ½∫\|E\|² dA` | 2D Poisson/Laplace SOR solver for dipoles, capacitors, quadrupoles, and Faraday cages. |
| `em_wave` | 1D Maxwell EM Waves | Electromagnetism | `∂B_z/∂t = -∂E_y/∂x,  ∂E_y/∂t = -(1/ε) ∂B_z/∂x,  ε = n²` | 1D Yee-grid FDTD Maxwell solver with dielectric slabs, Fabry–Perot cavity, and absorbing boundaries. |
| `maxwell_2d` | 2D Maxwell FDTD | Electromagnetism | `∂Hx/∂t = -∂Ez/∂y,  ∂Hy/∂t = ∂Ez/∂x,  ∂Ez/∂t = (1/ε)(∂Hy/∂x - ∂Hx/∂y - Jz)` | 2D TMz Yee-grid FDTD with double-slit interference, dielectric lens, waveguide, cavity, and scattering. |
| `plasma` | Charged Particle Plasma | Electromagnetism | `m dv/dt = q (E + v x B),  dx/dt = v` | Boris-pushed charged particles exhibiting ExB drift, magnetic mirror, Penning trap, and orbits. |

## Emergence

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `boids` | Boids Flocking | Emergence | `v' = w_s S + w_a A + w_c C,  φ = \|Σ v̂_i\| / N` | Reynolds flocking via separation, alignment, and cohesion with interactive attractor/repeller. |
| `kuramoto` | Kuramoto Synchronization | Emergence | `dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j - θ_i)` | Coupled phase oscillators on a circle showing spontaneous synchronization and order parameter dynamics. |
| `physarum` | Physarum Slime Mold | Emergence | `∂Φ/∂t = D∇²Φ − δΦ + Σ q·δ(x−x_i),  θ' = θ + Δθ·sign(Φ_R − Φ_L)` | Slime-mold agents sensing chemoattractant trails, steering, and depositing pheromone on a torus. |

## Fluid

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `airfoil` | Joukowski Airfoil Flow | Fluid | `z = ζ + a²/ζ,  Γ = 4πRU sin(α+β),  Cp = 1 - \|V\|²/U²` | 2D ideal potential flow around a Joukowski airfoil via conformal mapping. |
| `fluid` | Lattice Boltzmann Fluid | Fluid | `f_i(x+c_i,t+1) = f_i - ω(f_i - f_i^eq(ρ,u)),  ν = (1/ω - 1/2)/3` | D2Q9 lattice Boltzmann fluid with BGK collisions, bounce-back obstacles, dye, and buoyancy. |
| `kelvin_helmholtz` | Kelvin–Helmholtz Instability | Fluid | `dx_i/dt = −(1/2π) Σ_{j≠i} Γ_j (y_i−y_j)/r²_{ij},  dy_i/dt = (1/2π) Σ_{j≠i} Γ_j (x_i−x_j)/r²_{ij}` | 2D shear layer of point vortices rolling up into billows and merging. |
| `ocean_wave` | Nonlinear Ocean Waves | Fluid | `omega^2 = g*k + sigma*k^3` | Directional Stokes/Gerstner ocean spectrum with gravity-capillary dispersion and buoy advection. |
| `porous_flow` | Darcy Flow in Porous Media | Fluid | `div(K grad p) = 0,  v = -(K/mu) grad p` | 2D Darcy flow through heterogeneous porous media with passive dye transport. |
| `rayleigh_benard` | Rayleigh–Bénard Convection | Fluid | `∂ω/∂t + u·∇ω = ν∇²ω + Ra·∂T/∂x,  ∂T/∂t + u·∇T = κ∇²T,  u = ∇×ψ, ∇²ψ = −ω` | Boussinesq thermal convection transitioning from conduction to plumes and convection rolls. |
| `rayleigh_taylor` | Rayleigh–Taylor Instability | Fluid | `∂ω/∂t + u·∇ω = ν∇²ω − g A ∂ρ/∂x,  ∂ρ/∂t + u·∇ρ = κ∇²ρ,  ∇²ψ = −ω` | Wave 35 full implementation: heavy-over-light fluid roll-up with mushroom bubbles, fingers, and mixing fraction. |
| `shock_tube` | 1D Euler Shock Tube | Fluid | `∂U/∂t + ∂F(U)/∂x = 0,  U = [ρ, ρu, E],  F = [ρu, ρu² + p, u(E + p)],  p = (γ-1)(E - ρu²/2)` | Compressible 1D Euler HLL shock tube forming shocks, contacts, and rarefactions. |
| `sph` | SPH Fluid Particles | Fluid | `ρ_i = Σ m W_poly6(r,h),  a_i = -Σ m (P_i/ρ_i² + P_j/ρ_j²) ∇W_spiky + μ Σ m (v_j-v_i)/ρ_j ∇²W` | 2D Smoothed Particle Hydrodynamics with Poly6 density, Spiky pressure, and viscosity. |
| `vortex` | Point Vortex Dynamics | Fluid | `dx_i/dt = Σ_j Γ_j (y_i−y_j)/r²,  dy_i/dt = −Σ_j Γ_j (x_i−x_j)/r²,  H = −Σ_{i<j} Γ_i Γ_j ln r_ij` | Hamiltonian 2D point vortices with softened cores, dipoles, and Kármán street presets. |

## Fractals

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `fractal` | Fractal Explorer | Fractals | `z_{n+1} = z_n^2 + c` | Interactive Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Celtic, Phoenix, and Multibrot fractals. |
| `mandelbulb` | Mandelbulb Fractal | Fractals | `z_{n+1} = z_n^p + c  (p = 8, spherical coordinates),  DE = ½ \|z\| ln\|z\| / \|dz\|` | Raymarched 3D Mandelbulb with distance-estimator shading and orbit-trap colouring. |
| `raymarch3d` | 3D Raymarched Fractals | Fractals | `p_{k+1} = p_k^n + c;  d(p) ≈ 0.5 ln(r) r / dr` | Sphere-traced SDF studio with Mandelbulb, Mandelbox, Menger sponge, Gyroid, and Torus Knot. |

## Geophysics

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `erosion` | Hydraulic Terrain Erosion | Geophysics | `capacity = max(-Δh · v · w, c_min); erode = min((capacity − s)·k_e, −Δh)` | Procedural fractal heightmap eroded by downhill water droplets carving and depositing sediment. |
| `seismic` | 2D Seismic Elastic Waves | Geophysics | `ρ ∂v/∂t = ∇·σ,  ∂σ/∂t = λ(∇·v)I + μ(∇v + ∇vᵀ)` | Staggered-grid FDTD P-SV elastic waves with free surface, layered crust, and basin amplification. |

## Gravity

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `blackhole` | Gravitational Lensing | Gravity | `alpha = 4GM/(c^2 b),  b_crit = (3*sqrt(3)/2) Rs,  theta_E = sqrt(4 Rs / D)` | Per-pixel Schwarzschild ray bending with shadow, photon ring, Einstein ring, and accretion disk. |
| `nbody` | N-Body Gravity | Gravity | `a_i = Σ_j G m_j (r_j - r_i) / (\|r_j - r_i\|² + ε²)^{3/2}` | Barnes–Hut quadtree gravity with symplectic leapfrog for galaxy collisions and figure-8 orbits. |
| `orbital3d` | 3D Orbital Mechanics | Gravity | `a_i = Σ_j G m_j (r_j - r_i) / (\|r_j - r_i\|² + ε²)^{3/2}` | Interactive 3D orbital sandbox with perspective camera, leapfrog gravity, and orbit trails. |
| `orbital_resonance` | Orbital Resonances (Restricted 3-Body) | Gravity | `r'' = -GM_sun r / \|r\|^3 + GM_p [(r_p - r)/\|r_p - r\|^3 - r_p/R_p^3]` | Restricted three-body asteroid belt forming Kirkwood gaps, L4/L5 Trojan clouds, and 3:2 Plutinos. |
| `precession` | Orbital Precession | Gravity | `a = -GM r/r³ - g·GM·h² r/r⁵` | Relativistic perihelion advance producing rosette orbits under a 1/r⁴ GR correction. |
| `spiral_galaxy` | Spiral Galaxy Density Waves | Gravity | `Phi = v_c^2 ln(r) + A cos(m(theta - Omega_p t) - k ln r)` | 2D Lin–Shu density-wave spiral galaxy in a logarithmic potential. |
| `three_body` | Three-Body Problem | Gravity | `r_i'' = G Σ_{j≠i} m_j (r_j − r_i) / (\|r_j − r_i\|² + ε²)^{3/2}` | Three mutually gravitating masses with figure-eight, Lagrange equilateral, and chaotic orbits. |

## Growth

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `dla` | Diffusion-Limited Aggregation | Growth | `N(R) ~ R^Df,  walker sticks with probability p on 4-neighbor contact` | Random-walk walkers sticking on contact to form fractal clusters (DLA, Eden, percolation). |

## Magnetism

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `spin_wave` | Spin Waves & Magnons | Magnetism | `ds_i/dt = -s_i × H_eff - α s_i × (s_i × H_eff),  H_eff = J(s_{i-1}+s_{i+1}) + B ẑ + K(s_i·e)e + h_drive` | 1D Heisenberg spin chain evolved with Landau–Lifshitz–Gilbert dynamics under drive and damping. |

## Mechanics

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `cloth` | Mass-Spring Cloth | Mechanics | `x_{t+1} = 2x_t - x_{t-1} + a·Δt²;  F = -k(\|p_j - p_i\| - L₀) + P·n̂` | Verlet mass-spring cloth with shear/bend springs, wind, pressure, tearing, and collisions. |
| `coupled_pendulums` | Coupled Pendulum Chain | Mechanics | `θ_i'' = −(g/L) sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γ θ_i'` | Spring-coupled pendulum chain showing normal modes, beating, and dispersive wavepackets. |
| `double_pendulum` | Double Pendulum Chaos | Mechanics | `θ1'' = (−g(2m1+m2)sinθ1 − m2 g sin(θ1−2θ2) − 2sin(θ1−θ2)m2(θ2'^2 l2 + θ1'^2 l1 cos(θ1−θ2))) / (l1(2m1+m2−m2cos2(θ1−θ2)))` | Exact Lagrangian double pendulum with sensitive dependence, flips, and a fading phase-space trail. |
| `elastic_beam` | Elastic Beam Buckling | Mechanics | `ρ A ü = ∂/∂x(EI ∂²u/∂x²) + ρ A g,  \|p_{i+1} - p_i\| = L0` | Large-deflection discrete elastica showing cantilever sag, Euler buckling, and snap-through arches. |
| `fpu_chain` | FPU Nonlinear Chain | Mechanics | `q̈ᵢ = (qᵢ₊₁ − 2qᵢ + qᵢ₋₁) + α[(qᵢ₊₁−qᵢ)² − (qᵢ−qᵢ₋₁)²] + β[(qᵢ₊₁−qᵢ)³ − (qᵢ−qᵢ₋₁)³]` | Fermi–Pasta–Ulam–Tsingou lattice of 128 masses with quadratic/quartic springs showing Fermi recurrence. |
| `rigid_body` | Rigid Body Dynamics | Mechanics | `I₁ω̇₁ = (I₂−I₃)ω₂ω₃ + τ₁, q̇ = ½ q ⊗ (0, ω)` | Torque-free 3D Euler equations with quaternions and the Dzhanibekov flip. |

## Neuroscience

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `fitzhugh_nagumo` | FitzHugh–Nagumo Excitable Medium | Neuroscience | `∂v/∂t = v − v³/3 − w + D∇²v + I,  ∂w/∂t = ε(v + β − γw)` | 2D excitable nerve tissue with traveling action potentials, refractory tails, and spiral waves. |
| `izhikevich_network` | Izhikevich Spiking Network | Neuroscience | `v' = 0.04v² + 5v + 140 − u + I(t),  u' = a(bv − u);  if v ≥ 30 mV: v ← c, u ← u + d` | Wave 35 full implementation: 100 excitatory/inhibitory spiking neurons with membrane traces and population rhythms. |

## Optics

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `fourier_optics` | Fourier Optics & Diffraction | Optics | `I = \|FFT(aperture)\|^2, Fresnel = \|IFFT(FFT(a) * exp(-i pi lambda z (fx^2+fy^2)))\|^2` | 2D scalar Fraunhofer and Fresnel diffraction from apertures via FFT. |
| `rayoptics` | Ray Optics Lab | Optics | `n1 sin(theta1) = n2 sin(theta2),  1/f = 1/do + 1/di` | 2D geometric ray tracing with mirrors, thin lenses, Snell refraction, and prism dispersion. |

## Patterns

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `cahn_hilliard` | Cahn-Hilliard Phase Separation | Patterns | `dc/dt = M*lap(mu), mu = c^3 - c - kappa*lap(c)` | Spinodal decomposition and coarsening of a binary mixture on a periodic grid. |
| `crystal_growth` | Dendritic Crystal Growth | Patterns | `dT/dt = D * nabla^2 T,  P_attach ~ p * (1 + A cos(n theta)) * (T_supercool / T_ambient)` | Anisotropic diffusion-limited dendritic crystal growth with supercooling and surface tension. |
| `lenia` | Lenia Continuous Automata | Patterns | `A(t+1) = clamp(A + dt * (2*exp(-((K*A - mu)/sigma)^2) - 1), 0, 1)` | Continuous cellular automata with a radial ring kernel and Gaussian growth producing self-organizing life. |
| `phyllotaxis` | Phyllotaxis Golden Angle | Patterns | `r_n = sqrt(n / N), θ_n = n · α` | Meristem primordia emitted at the golden divergence angle with spiral pull. |
| `quasicrystal` | Quasicrystal & Diffraction | Patterns | `psi(r) = sum_i cos(k_i . r + phi_i), k_i at 2 pi i / n; I(q) = log(1 + \|FFT(psi)\|^2)` | Quasiperiodic n-fold plane-wave pattern with its FFT diffraction pattern. |
| `reaction` | Reaction-Diffusion | Patterns | `GS: u_t=Du*lap(u)-u*v^2+F(1-u), v_t=Dv*lap(v)+u*v^2-(F+k)v \| FHN/Barkley: excitable spiral waves` | Gray–Scott, FitzHugh–Nagumo, Brusselator, and Barkley media forming corals, mazes, and spirals. |

## Plasma

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `mhd` | Magnetohydrodynamics | Plasma | `ω_t + {ψ,ω} = {A,j} + ν∇²ω,  A_t + {ψ,A} = η∇²A` | 2D incompressible MHD in vorticity-flux form with a spectral Poisson solver. |
| `plasma_pic` | Plasma PIC (1D) | Plasma | `dE/dx = rho - n0,  dv/dt = E,  dx/dt = v` | 1D periodic electrostatic particle-in-cell simulation with CIC deposition and leapfrog push. |

## Quantum

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `bloch` | Bloch Oscillations | Quantum | `i ∂ψ/∂t = [-1/2 ∂²/∂x² + V₀ cos(2πx/a) - F x] ψ` | 1D wave packet on a periodic ring in a cosine lattice under constant force via split-step Fourier. |
| `gpe` | Bose-Einstein Condensate | Quantum | `i ∂ψ/∂t = [-1/2 ∇² + g\|ψ\|² + V(r)] ψ` | 2D Gross–Pitaevskii condensate with vortices, dark solitons, breathing modes, and quantum turbulence. |
| `hydrogen` | Hydrogen Atom Orbitals | Quantum | `ψ_nlm(r,θ,φ) = R_nl(r) Y_lm(θ,φ),  E_n = -13.6 / n² eV` | 2D cross-sections of hydrogenic orbitals with spherical harmonics, Laguerre polynomials, and nodal contours. |
| `quantum` | Quantum Wave Packet | Quantum | `iℏ ∂ψ/∂t = [-(ℏ²/2m)∇² + V(x,y)] ψ` | 2D Schrödinger wave-packet evolution with double slits, tunneling, and harmonic traps. |
| `quantum_walk` | Discrete Quantum Walk | Quantum | `|ψ(t+1)⟩ = S · (I ⊗ C(θ)) |ψ(t)⟩,  C(θ)=[[cosθ, sinθ],[sinθ, −cosθ]],  S|x,L⟩=|x−1,L⟩, S|x,R⟩=|x+1,R⟩` | 1D discrete-time quantum walk with tunable coin and dephasing showing ballistic vs diffusive spreading. |

## Relativity

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `relativity` | Special Relativity Doppler | Relativity | `D = 1 / (γ (1 − β cos θ)),  γ = 1 / √(1 − β²)` | Relativistic moving-source wavefronts with Lorentz contraction, Doppler shift, aberration, and time dilation. |

## Statistical

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `brownian` | Brownian Motion & Langevin | Statistical | `dx = (v_drift - (k/γ)x + v_active) dt + √(2kT/γ) dW ; MSD(t) = 4Dt, D = kT/γ` | Overdamped Langevin particles with drag, thermal noise, optical trap, drift, and MSD inset. |
| `galton` | Galton Board & Monte Carlo | Statistical | `B(k) = C(n,k) p^k (1-p)^(n-k),  N(x) ~ exp(-(x-np)^2 / 2np(1-p))` | Galton-board binomial histogram against a normal curve, plus Monte Carlo Pi and random-walk modes. |
| `hard_disks` | Hard-Disk Molecular Dynamics | Statistical | `m v' = m v + 2(v·n)n  (elastic),  T = ⟨v²⟩/2,  f(v) = (v/T) e^{−v²/2T}` | 2D hard-disk gas with elastic collisions, velocity rescaling thermostat, and Maxwell–Boltzmann histogram. |
| `ising` | Ising Model | Statistical | `E = -sum J_ij s_i s_j - H sum s_i,  P = min(1, exp(-dE/T))` | 2D Ising Monte Carlo with Metropolis, checkerboard, Kawasaki, and Wolff dynamics plus observables. |
| `ising_3d` | 3D Ising Model | Statistical | `H = −J Σ_<ij> s_i s_j − h Σ_i s_i,  P(ΔE) = exp(−ΔE / k_B T),  ΔE = 2 s_i (J Σ_nn s_j + h)` | 3D cubic-lattice Ising Metropolis Monte Carlo showing spontaneous magnetization near Tc. |
| `molecular_dynamics` | Lennard-Jones Molecular Dynamics | Statistical | `U(r)=4*eps*((sigma/r)^12-(sigma/r)^6), F=24*eps*(2*(sigma/r)^12-(sigma/r)^6)/r^2*dr` | 2D Lennard-Jones fluid with velocity Verlet, thermostat, and radial distribution function g(r). |
| `percolation` | Percolation & Clusters | Statistical | `p_c(site, square) = 0.592746; P_inf = S_max / N` | 2D site/bond percolation with union-find cluster labeling and spanning-cluster threshold. |
| `phonon_lattice` | 2D Phonon Lattice | Statistical | `m u'' = k sum_nn (u_j - u_i),  omega(k) = 2 sqrt(k/m) \|sin(k a / 2)\|` | 2D square lattice of masses and springs exhibiting normal modes, dispersion, and thermal vibrations. |
| `sandpile` | Abelian Sandpile | Statistical | `z(x,y) ≥ 4 ⇒ z(x,y) −= 4, z(neighbors) += 1` | 2D Abelian sandpile at threshold 4 with bulk relaxation, avalanche tracking, and self-organized criticality. |

## Statistical Physics

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `stochastic_resonance` | Stochastic Resonance | Statistical Physics | `V(x) = barrier*(x^2 - x0^2)^2/x0^4 - drive_amp*x*cos(2*pi*drive_freq*t)` | Particles in a driven double-well potential with damping and Gaussian noise showing resonance. |

## Thermodynamics

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `heat_engine` | Heat Engine | Thermodynamics | `W = Q_in - Q_out, eta = W / Q_in` | Ideal gas piston engine cycle with live PV diagram and hot/cold reservoirs. |
| `heat_flow` | Heat Flow | Thermodynamics | `dT/dt = div(k(x,y) grad T) + S(x,y)` | 2D heterogeneous heat diffusion with sources, sinks, and brush-painted conductivity. |

## Waves

| ID | Name | Category | Governing Equation | Phenomenon |
|---|---|---|---|---|
| `sine_gordon` | Sine-Gordon Solitons | Waves | `∂²u/∂t² = c² ∂²u/∂x² - m·sin(u) - γ ∂u/∂t` | 1D periodic ring supporting kinks, antikinks, breathers, and phonon packets as a kymograph. |
| `soliton` | KdV Solitons | Waves | `∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0,  u = (2κ²/nl) sech²(κ(x - 2·disp·nl·A·t))` | 1D Korteweg–de Vries solitons colliding elastically and preserving shape. |
| `wave` | Wave Interference | Waves | `∂²u/∂t² + 2γ ∂u/∂t = c² ∇²u + S(x, y, t)` | 2D damped wave equation with double-slit interference, standing modes, and Mach cones. |
