# Aether Preset Catalog

Complete reference of all **89 simulations** and **467 presets** shipped in `crates/aether-core/src/sims/`.
Every preset ID below is copied verbatim from the `PRESETS` arrays in the Rust sources; pass it to
`apply_preset` on the matching simulation ID (as returned by `all_meta()` / `create_sim()`).

- Grouped by domain; each row lists the simulation ID, its full preset list, and a one-line demo note.
- Vietnamese deep-dive catalogs live in [`docs/danh-muc-preset/`](danh-muc-preset/).
- Total check: 79 sims × 5 presets, plus `cloth` (10), `fluid` (7), `falling_sand` (6), `fractal` (7),
  `ising` (8), `lenia` (6), `nbody` (8), `reaction` (7), `quantum` (7), `hydrogen` (6) = 467.

| Domain | Sims | Presets |
|---|---:|---:|
| Mechanics & Chaos | 13 | 70 |
| Waves, Acoustics & Optics | 6 | 30 |
| Electromagnetism, Plasma & Magnetism | 7 | 35 |
| Quantum | 5 | 28 |
| Fluid & Thermodynamics | 12 | 62 |
| Statistical Physics & Materials | 16 | 86 |
| Biology, Chemistry, Neuroscience & Complex Systems | 15 | 76 |
| Gravity, Astrophysics & Relativity | 9 | 48 |
| Fractals, Growth & Geophysics | 6 | 32 |

## 1. Mechanics & Chaos

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `billiards` | `sinai`, `stadium`, `circular`, `mushroom`, `lyapunov_pair` | Sinai, Bunimovich stadium, circular, mushroom tables; Lyapunov pair measures exponential divergence. |
| `chaos_map` | `logistic_bifurcation`, `period_doubling`, `chaos_windows`, `henon_attractor`, `cobweb_plot` | Logistic bifurcation, period doubling, Lyapunov windows, Hénon attractor, cobweb orbit. |
| `chua_circuit` | `double_scroll`, `single_scroll`, `periodic`, `funnel`, `chaos_2` | Piecewise-linear Chua diode: double scroll, single scroll, periodic orbit, funnel, alternate chaos. |
| `cloth` | `hanging_curtain`, `flag_in_wind`, `pinned_grid`, `low_gravity`, `stiff_sheet`, `flag_in_storm`, `balloon_inflate`, `curtain_drop`, `net_catch`, `torn_strip` | Verlet mass-spring cloth: curtains, flags in wind/storm, pinned net, balloon inflation, tearing. |
| `coupled_pendulums` | `fundamental`, `second`, `beat`, `localized`, `random` | Spring-linked pendulum chain: normal modes, energy beat, localized wavepacket, random phases. |
| `double_pendulum` | `chaotic`, `periodic_small`, `flip`, `high_energy`, `near_separatrix` | Chaotic default (θ₁=120°), small oscillation, full flip, high energy, near-separatrix. |
| `elastic_beam` | `cantilever_sag`, `buckling_column`, `bridge_span`, `driven_oscillator`, `snap_arch` | Cantilever sag, Euler buckling column, bridge span, driven oscillator, snap-through arch. |
| `fpu_chain` | `alpha_chain`, `beta_chain`, `localized_packet`, `thermal`, `recurrence` | 128-mass FPU chain: α/β nonlinearity, localized packet, thermal bath, Fermi recurrence. |
| `lorenz` | `lorenz_classic`, `rossler_spiral`, `aizawa_bubble`, `thomas_cyclone`, `lorenz_wide` | Lorenz butterfly plus Rössler, Aizawa, Thomas attractors and wide-wing Lorenz. |
| `magnetic_pendulum` | `three_magnets`, `fractal_basins`, `two_magnets`, `driven_swirl`, `chaotic_swarm` | Pendulum over 2/3 magnets, fractal basins map, driven swirl, chaotic swarm. |
| `pendulum` | `classic`, `near_periodic`, `high_energy`, `sensitivity`, `swarm` | Double pendulum with ghost divergence: near-periodic, high-energy, sensitivity pair, swarm. |
| `rigid_body` | `dzhanibekov`, `stable_spin`, `tumbling_box`, `asymmetric_top`, `precessing_gyro` | Torque-free 3D Euler top: Dzhanibekov flip, stable spin, tumbling box, precessing gyro. |
| `rossler_attractor` | `classic`, `period_doubling`, `funnel`, `möbius`, `sparse` | Classic Rössler band, period doubling, funnel chaos, Möbius band, sparse chaos. |

## 2. Waves, Acoustics & Optics

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `chladni` | `rectangular`, `square`, `circular`, `superposition`, `high_freq` | Rectangular, square, circular plate eigenmodes with sand settling on nodal lines. |
| `fourier_optics` | `single_slit`, `double_slit`, `airy_disk`, `hex_aperture`, `grating` | Fraunhofer/Fresnel diffraction: single/double slit, Airy disk, hex aperture, grating. |
| `rayoptics` | `convex_lens`, `concave_mirror`, `prism`, `tir`, `bench` | Geometric rays: convex lens, concave mirror, dispersive prism, TIR, lens bench. |
| `sine_gordon` | `kink_antikink`, `breather`, `kink_collision`, `phonon_packet`, `sine_gordon_chain` | Kink–antikink, breather, kink collision, phonon packet, periodic sine-Gordon chain. |
| `soliton` | `two_soliton`, `single_soliton`, `soliton_train`, `kdv_turbulence`, `wave_breaking` | KdV solitons: two-soliton collision, single soliton, train, turbulence, wave breaking. |
| `wave` | `double_slit`, `ripple_tank`, `standing_modes`, `corner_reflection`, `sonic_boom` | Double-slit interference, ripple tank, standing modes, corner reflection, Mach cone. |

## 3. Electromagnetism, Plasma & Magnetism

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `electrostatic` | `dipole`, `capacitor`, `quadrupole`, `faraday_cage`, `point_pair` | 2D Poisson solver: dipole, capacitor, quadrupole, Faraday cage, like-charge pair. |
| `em_wave` | `vacuum_pulse`, `dielectric_slab`, `fabry_perot`, `standing_wave`, `impedance_mismatch` | 1D Maxwell: vacuum pulse, dielectric slab, Fabry–Pérot cavity, standing wave, mismatch. |
| `maxwell_2d` | `double_slit`, `lens`, `waveguide`, `scattering`, `cavity` | 2D FDTD Ez field: double-slit, dielectric lens, waveguide, scatterers, cavity. |
| `plasma` | `exb`, `mirror`, `penning`, `dipole`, `coulomb` | Test-particle orbits: ExB drift, magnetic mirror, Penning trap, dipole loop, Coulomb. |
| `mhd` | `orszag_tang`, `current_sheet`, `kelvin_helmholtz`, `magnetosonic`, `taylor_green` | Orszag–Tang vortex, current sheet, KH shear, magnetosonic pulse, Taylor–Green. |
| `plasma_pic` | `landau`, `two_stream`, `plasma_osc`, `bump_on_tail`, `ion_sheath` | 1D PIC: Landau damping, two-stream instability, plasma oscillation, bump-on-tail, ion sheath. |
| `spin_wave` | `packet`, `domain_wall`, `ferromagnetic_resonance`, `antiferromagnetic`, `spin_glass` | LLG Heisenberg chain: packet, domain wall, FMR drive, antiferromagnetic, spin glass. |

## 4. Quantum

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `bloch` | `bloch_oscillation`, `wannier_stark`, `band_transport`, `breathing_packet`, `landau_zener` | Bloch oscillation, Wannier–Stark ladder, band transport, breathing packet, Landau–Zener. |
| `gpe` | `vortex_lattice`, `dark_soliton`, `breathing_condensate`, `dipole_oscillation`, `quantum_turbulence` | BEC Gross–Pitaevskii: vortex lattice, dark soliton, breathing cloud, dipole mode, quantum turbulence. |
| `hydrogen` | `1s`, `2s`, `2p`, `3d`, `4f`, `hybrid` | Hydrogen orbitals 1s–4f with radial/angular nodes, plus 2p hybrid superposition. |
| `quantum` | `free_packet`, `harmonic`, `double_slit`, `barrier`, `resonant_double_barrier`, `triple_slit`, `vortex_pair` | Split-step wave packet: free, harmonic, double/triple slit, barrier, resonant tunneling, vortex pair. |
| `quantum_walk` | `hadamard_ballistic`, `grover_coin`, `localized`, `decoherent`, `wide_packet` | Discrete walk: Hadamard ballistic, Grover coin, Zeno-like localized, dephased, wide packet. |

## 5. Fluid & Thermodynamics

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `airfoil` | `symmetric_airfoil`, `cambered_wing`, `high_aoa`, `high_circulation`, `flat_plate` | Joukowski potential flow: symmetric/cambered wing, high AoA, high circulation, flat plate. |
| `fluid` | `karman`, `plume`, `dam_break`, `jet`, `swirl`, `cavity`, `rayleigh_taylor` | D2Q9 LBM: Kármán vortex street, plume, dam break, jet, swirl, cavity, Rayleigh–Taylor. |
| `kelvin_helmholtz` | `classic`, `double_shear`, `strong_shear`, `low_noise`, `turbulent` | Shear-layer roll-up: classic, double/strong shear, low noise, turbulent. |
| `ocean_wave` | `swell`, `storm_sea`, `rogue_wave`, `capillary_ripples`, `ship_wake` | Nonlinear ocean waves: swell, storm sea, rogue wave, capillary ripples, ship wake. |
| `porous_flow` | `layered`, `channel`, `obstacle`, `random_field`, `injection` | Darcy flow: layered media, channel, obstacle, random field, central injection. |
| `rayleigh_benard` | `conduction`, `onset`, `rolls`, `plumes`, `turbulent` | Boussinesq convection from conduction (Ra=1000) through onset and rolls to turbulence. |
| `rayleigh_taylor` | `single_mode`, `multi_mode`, `bubble_spike`, `weak_gravity`, `turbulent` | Heavy-over-light interface: single/multi-mode fingers, bubble–spike, weak g, turbulent mix. |
| `shock_tube` | `sod`, `blast_wave`, `shu_osher`, `strong_shock`, `contact_discontinuity` | 1D Euler HLL: Sod, blast wave, Shu–Osher, strong shock, contact discontinuity. |
| `sph` | `dam_break`, `droplet_impact`, `fountain`, `wave_pool`, `two_cluster` | SPH particles: dam break, droplet impact, fountain, wave pool, two-cluster collision. |
| `vortex` | `dipole`, `karman`, `ring`, `turbulence`, `merger` | 2D point vortices: dipole, Kármán street, ring collapse, random turbulence, merger. |
| `heat_engine` | `carnot`, `stirling`, `otto`, `diesel`, `rankine` | Thermodynamic cycle diagrams: Carnot, Stirling, Otto, Diesel, Rankine. |
| `heat_flow` | `uniform_rod`, `composite_wall`, `heat_sink`, `moving_source`, `cold_spot` | Heat equation: uniform rod, composite wall, heat sink, moving source, cold spot. |

## 6. Statistical Physics & Materials

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `brownian` | `free_diffusion`, `optical_trap`, `drift_flow`, `active_matter`, `colloid_mix` | Overdamped Langevin: free diffusion, optical trap, drift, active matter, colloid mix. |
| `galton` | `fair`, `biased`, `wide`, `gaussian`, `monte_carlo_pi` | Galton board fair/biased/wide/Gaussian bins plus Monte Carlo π. |
| `hard_disks` | `gas_equilibrium`, `heating`, `cooling`, `piston`, `lorentz` | Hard-disk MD: equilibrium gas, heating/cooling, piston compression, Lorentz gas. |
| `ising` | `ferromagnetic`, `critical`, `quench`, `domain_wall`, `wolff_critical`, `spin_glass`, `paramagnetic`, `nucleation` | 2D Ising: ferro, critical (Tc=2.269), quench, domain wall, Wolff, spin glass, paramagnetic, nucleation. |
| `ising_3d` | `ferromagnetic`, `critical`, `paramagnetic`, `domain_wall`, `quench` | 10³-spin 3D Ising: ferro, near Tc≈4.5, paramagnetic, domain wall, thermal quench. |
| `molecular_dynamics` | `gas`, `liquid`, `crystal`, `coexistence`, `cluster_collapse` | Lennard-Jones MD: gas, liquid, crystal, liquid–gas coexistence, cluster collapse. |
| `percolation` | `random_site`, `spanning`, `threshold`, `invasion`, `lattice` | Site/bond percolation: random site, spanning cluster, near threshold, invasion, lattice. |
| `phonon_lattice` | `acoustic_mode`, `optical_mode`, `wavepacket`, `defect`, `thermal_vibrations` | 2D lattice vibrations: acoustic/optical modes, wavepacket, defect mode, thermal vibrations. |
| `sandpile` | `central_point`, `random_rain`, `two_sources`, `inverted_hole`, `avalanche` | Abelian sandpile: central drop, random rain, two sources, inverted hole, avalanche. |
| `stochastic_resonance` | `stochastic_resonance`, `bistable_switch`, `periodic_escapes`, `kramers_escape`, `synchronization` | Driven double well: SR, bistable switch, periodic escapes, Kramers escape, synchronization. |
| `cahn_hilliard` | `spinodal`, `droplets`, `bicontinuous`, `coarsening`, `wetting` | Binary phase separation: spinodal, droplets, bicontinuous, coarsening, wetting film. |
| `crystal_growth` | `snowflake`, `dendrite`, `hoarfrost`, `sea_ice`, `coral` | Anisotropic dendritic growth: snowflake, dendrite, hoarfrost, sea ice, coral. |
| `lenia` | `orbium`, `glider`, `multi_orbium`, `rings`, `bubbles`, `maze` | Continuous cellular automata: Orbium, glider, multi-orbium, rings, bubbles, maze. |
| `phyllotaxis` | `sunflower`, `fibonacci`, `vortex_flower`, `cactus`, `alternate_spiral` | Golden-angle 137.5° sunflower, Fibonacci 610, vortex flower, cactus, alternate spiral. |
| `quasicrystal` | `five_fold`, `seven_fold`, `eight_fold`, `ten_fold`, `diffraction` | 5/7/8/10-fold quasipatterns plus FFT diffraction peak view. |
| `reaction` | `spiral`, `scroll_pair`, `coral`, `mitosis`, `maze`, `spots`, `solitons` | Gray-Scott/FHN/Brusselator/Barkley: spiral, scroll pair, coral, mitosis, maze, spots, solitons. |

## 7. Biology, Chemistry, Neuroscience & Complex Systems

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `slime_mold` | `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation` | Physarum plasmodium: foraging network, chemotaxis, maze solver, shuttle streaming, habituation. |
| `turing` | `spots`, `stripes`, `labyrinth`, `holes`, `self_rep` | Gierer–Meinhardt morphogenesis: spots, stripes, labyrinth, inverted holes, self-replication. |
| `bz_reaction` | `spiral_wave`, `target_waves`, `turbulence`, `broken_wave`, `pacemaker` | Oregonator BZ medium: spiral wave, target waves, turbulence, broken wave, pacemaker. |
| `fitzhugh_nagumo` | `traveling_pulse`, `spiral_wave`, `periodic`, `quiescent`, `depressed` | Excitable tissue: traveling pulse, spiral wave, periodic drive, quiescent, depressed. |
| `izhikevich_network` | `tonic_spiking`, `synchronized_burst`, `asynchronous`, `chattering`, `fast_spiking` | Spiking network: tonic, synchronized burst, asynchronous, chattering, fast spiking. |
| `boids` | `murmuration`, `vortex`, `predator`, `split`, `swarm` | Reynolds flocking: murmuration, vortex, predator/attractor, split flock, tight swarm. |
| `kuramoto` | `desync`, `critical`, `sync`, `traveling`, `chimera` | Phase oscillators: desync, critical coupling, sync, traveling wave, chimera. |
| `physarum` | `network`, `aggregation`, `maze`, `swirl`, `two_blobs` | Agent slime mold: network, aggregation, maze solver, swirl, two blobs. |
| `celauto` | `glider_gun`, `pulsar`, `soup`, `diode`, `ether` | CA zoo: Gosper glider gun, pulsar, random soup, Wireworld diode, Rule 110 ether. |
| `epidemic` | `covid_wave`, `fast_flu`, `high_vaccination`, `superspreader`, `second_wave` | Spatial SIR: COVID-like wave, fast flu, high vaccination, superspreader, second wave. |
| `falling_sand` | `hourglass`, `waterfall`, `terrarium`, `volcano`, `oil_fire`, `sandbox` | Falling-sand automaton: hourglass, waterfall, terrarium, volcano, oil & fire, sandbox. |
| `hopfield` | `letter_A`, `letter_X`, `noisy_recall`, `crosstalk`, `energy_descent` | Hopfield memory: recall A/X, noisy recall, crosstalk, energy descent. |
| `lotka_volterra` | `classic`, `stable`, `damped`, `outbreak`, `harvest` | Predator–prey: classic cycles, stable point, damped spiral, prey outbreak, harvest. |
| `traffic` | `free_flow`, `critical_density`, `traffic_jam`, `autonomous_mix`, `phantom_jam` | Nagel–Schreckenberg ring road: free flow, critical density, jam, autonomous mix, phantom jam. |
| `wildfire` | `forest_fire`, `wind_driven`, `firebreak`, `crown_fire`, `island_volcano` | Terrain CA fire: forest fire, wind-driven, firebreak, crown fire, island volcano. |

## 8. Gravity, Astrophysics & Relativity

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `blackhole` | `starfield_lens`, `einstein_ring`, `accretion_disk`, `binary_blackhole`, `extreme_shadow` | Schwarzschild ray bending: starfield lens, Einstein ring, accretion disk, binary BH, extreme shadow. |
| `nbody` | `galaxy_collision`, `solar_system`, `figure_eight`, `binary_planets`, `cluster`, `plummer_cluster`, `galactic_merger`, `three_body_chaos` | Direct N-body: galaxy collision, solar system, figure-eight, binary planets, cluster, Plummer, merger, 3-body chaos. |
| `orbital3d` | `solar_system_3d`, `binary_stars`, `figure_eight_3d`, `trojan_asteroids`, `inclined_planets` | 3D orbital view: solar system, binary stars, figure-eight, Trojans, inclined planets. |
| `orbital_resonance` | `kirkwood`, `trojan`, `plutinos`, `inner_belt`, `scattered` | Restricted 3-body: Kirkwood gaps, Trojans, plutinos 3:2, inner belt, scattered disk. |
| `precession` | `mercury`, `s2_star`, `binary_pulsar`, `eccentric_comet`, `newtonian_control` | Perihelion advance: Mercury, S2 star, binary pulsar, eccentric comet, Newtonian control. |
| `spiral_galaxy` | `grand_design`, `flocculent`, `barred`, `m51_interaction`, `ring` | Density-wave galaxy: grand design, flocculent, barred, M51 interaction, ring. |
| `three_body` | `figure_eight`, `lagrange`, `chaotic`, `hierarchical`, `burrau` | Figure-eight choreography, Lagrange triangle, chaotic scattering, hierarchical binary, Burrau 3-4-5. |
| `grav_wave` | `binary_inspiral`, `chirp`, `ringdown`, `circular_orbit`, `extreme_mass_ratio` | Binary inspiral, chirp, ringdown, circular orbit, extreme mass ratio. |
| `relativity` | `doppler_shift`, `relativistic_jet`, `twin_clock`, `aberration_cone`, `light_cone` | Doppler shift, relativistic jet, twin clock, aberration cone, light cone. |

## 9. Fractals, Growth & Geophysics

| Simulation | Preset IDs | Demo note |
|---|---|---|
| `fractal` | `mandelbrot_seashore`, `seahorse_valley`, `julia_spiral`, `burning_ship`, `newton`, `tricorn`, `multibrot_cubic` | Mandelbrot seashore/Seahorse Valley, Julia spiral, Burning Ship, Newton, Tricorn, cubic Multibrot. |
| `mandelbulb` | `classic`, `power3`, `detail`, `zoom`, `satellite` | 3D Mandelbulb: classic power 8, cubic bulb, high detail, close-up zoom, satellite bulb. |
| `raymarch3d` | `mandelbulb`, `mandelbox`, `menger`, `gyroid`, `torusknot` | SDF raymarch: Mandelbulb, Mandelbox, Menger sponge, Gyroid, Torus Knot. |
| `dla` | `dla_radial`, `dla_tree`, `eden_growth`, `percolation`, `directed_dla` | Aggregation: radial DLA, tree DLA, Eden growth, percolation, directed DLA. |
| `erosion` | `alpine_peaks`, `canyon_river`, `volcanic_island`, `sand_dunes`, `badlands` | Hydraulic erosion: alpine peaks, canyon river, volcanic island, sand dunes, badlands. |
| `seismic` | `earthquake`, `layered`, `basin`, `fault`, `lamb` | 2D P-SV FDTD: earthquake source, layered crust, basin amplification, fault rupture, Lamb's problem. |
