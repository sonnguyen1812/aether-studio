# Aether Validation Catalog

This catalog summarizes what the Aether test suite verifies, grouped by physical domain. Every test name below is taken directly from the integration tests under `crates/aether-core/tests/`; no tests are listed that do not exist.

## Suite layout

| File | Tests | Purpose |
| --- | --- | --- |
| `physics_validation.rs` | 80 | Cross-simulation physics checks through the public `Simulation`/`AetherEngine` API |
| `legacy_validation.rs` | 6 | Legacy physics checks for six core sims (wave, pendulum, Lorenz, reaction-diffusion, Ising, sandpile) |
| `convergence.rs` | 6 | Numerical order, step-size scaling, FFT, Barnes-Hut |
| `property_fuzz.rs` | 5 | Engine-wide registry, render, random-param/pointer fuzz, presets, determinism |
| `state_roundtrip.rs` | 1 | State roundtrip and metric finiteness (currently counts skipped sims because `state_json`/`load_state` are not exposed) |

Shared invariants: energy/norm/mass conservation, boundedness and finiteness (no `NaN`/`inf`), expected growth/decay signs, convergence with step size, same-seed determinism, and in-bounds drawlists/renders.

## Mechanics & chaos

- `nbody_figure_eight_conserves_energy_and_stays_bounded`: relative energy drift < 2% over 600 steps; bodies stay finite and within radius 200.
- `three_body_figure_eight_conserves_energy_and_momentum`: energy drift < 1e-2; center of mass within 2 px of frame center (momentum conservation).
- `pendulum_conserves_energy_over_1000_steps`: energy drift < 1e-3 over 1000 steps; `legacy_validation.rs::pendulum_conserves_energy_at_small_amplitude` repeats this with zero damping and small amplitude.
- `double_pendulum_conserves_energy_and_amplifies_tiny_perturbation`: undamped drift < 1%; a 1e-6 rad perturbation diverges > 1 px after 900 steps.
- `coupled_pendulums_fundamental_frequency_and_undamped_energy`: fundamental mode frequency matches the analytical formula within 2%; energy drift < 1%.
- `rigid_body_torque_free_conserves_energy_and_angular_momentum`: Dzhanibekov preset keeps rotational energy and angular momentum drift < 1e-3 and quaternion norm error < 1e-6.
- `billiards_conserves_speed_stays_inside_and_bounces_increase`: speed conserved within 1e-2; bounces increase; Lyapunov/divergence finite; drawlist in bounds.
- `hard_disks_conserves_kinetic_energy_and_keeps_speeds_bounded`: kinetic energy drift < 1e-4; temperature stable within 1e-3; elastic collisions occur; pressure positive.
- `cloth_stays_finite_and_bounded_under_gravity_and_wind`: 192-node cloth finite under gravity and wind; kinetic energy >= 0; finite drawlist.
- `elastic_beam_cantilever_sags_column_buckles_and_renders`: cantilever sags > 10 px; a compressed column buckles laterally > 5x the straight case and has mode >= 2.
- `lorenz_orbit_bounded_and_sensitive`: Lyapunov in (0.2, 2.0), bounded orbit, negative divergence; `legacy_validation.rs::lorenz_bounded_attractor_and_sensitive_to_initial_condition` confirms two seeds diverge > 1.0.
- `chaos_map_logistic_fixed_point_chaos_and_render`: r=2.8 gives a Period-1 fixed point and negative Lyapunov; r=4 gives Chaotic regime with invariant mean ~0.5; bifurcation/cobweb/lyapunov views render finitely.
- `chua_circuit_double_scroll_stays_bounded_and_visits_both_scrolls`: state stays < 50 over 600 steps and visits both scrolls (x < -1 and x > 1).
- `rossler_attractor_bounded_finite_and_nontrivial`: state bounded < 80, z excursions > 1.
- `rayleigh_taylor_mixing_grows_and_presets_stay_finite`: mixing fraction grows > 0.02; all presets finite.

## Waves, optics & oscillations

- `wave_is_stable_at_max_dt_over_200_steps`: stable at max dt, energy finite < 1e3, peak |u| in (0, 50), varied cyanotype render.
- `legacy_validation.rs::wave_pulse_propagates_reflects_and_energy_is_finite`: pulse propagates/reflects with reflective boundary; energy and peak finite.
- `soliton_single_translates_at_kdv_speed_and_conserves_l2`: soliton moves at the KdV speed within 0.6 cells; L2 norm drift < 5%.
- `sine_gordon_kink_antikink_collision_stays_finite_and_bounded`: collision energy stays below 4x initial; amplitude < 20.
- `em_wave_pulse_propagates_at_c_and_slab_splits_energy`: pulse travels at speed c; dielectric slab splits reflection + transmission ~ 1 (+/-1e-2).
- `maxwell_2d_double_slit_stays_finite_bounded_and_energetic`: field energy > 0, Max |Ez| < 25.
- `fourier_optics_single_slit_symmetric_double_slit_scales_and_render_non_uniform`: symmetric single-slit peak; fringe spacing shrinks with slit separation (Fraunhofer); longer wavelength widens pattern (Fresnel); Fresnel kernel depends only on wavelength * propagation distance.
- `grav_wave_chirp_frequency_increases_and_strain_decays_with_distance`: frequency chirps upward, binary separation shrinks, strain decreases with distance.
- `ocean_wave_phase_speed_matches_dispersion_and_amplitude_increases_energy`: phase speed and period match gravity-capillary dispersion; energy grows with amplitude.
- `seismic_p_wave_propagates_at_vp_and_energy_finite`: P wavefront advances at Vp within 10 cells; energy and amplitude finite.
- `phonon_lattice_mode_frequency_matches_dispersion_and_energy_conserved`: mode frequency matches 2D dispersion; phonon energy drift < 5e-3; kinetic energy oscillates.
- `fpu_chain_conserves_energy_and_recurs` and `fpu_chain_modal_energy_and_recurrence_behavior`: FPU chain conserves energy (drift < 10% / < 5%), modal energy spreads, recurrence in [-1.1, 1.1].

## Quantum & atomic

- `quantum_norm_is_conserved`: norm <psi|psi> starts at ~1 and drifts < 1e-4 over 60 steps (free packet).
- `hydrogen_energy_spectrum_and_orbital_nodes`: E_n = -13.6/n^2 within 1e-3 for n=1..4; 1s peaks at origin; 2p shows an angular node.
- `gpe_conserves_norm_and_evolves_vortex_and_dipole_presets`: particle norm drift < 2% for vortex-lattice and dipole presets; state evolves.
- `spin_wave_precesses_at_larmor_frequency_damps_to_field_and_preserves_norm`: precession frequency matches B=1 within 0.1; spin norm < 1e-6; damping drives Mz > 0.999 and halves precession amplitude.
- `bloch_norm_conserved_and_com_oscillates`: Bloch norm drift < 1e-4; center-of-mass oscillates with span > 0.05.
- `quantum_walk_norm_and_ballistic_spread`: norm ~1 (+/-0.05), ballistic spread > 5, localized preset spreads less; `quantum_walk_decoherence_reduces_spread` confirms decoherence lowers spread.

## Fluids, thermodynamics & plasma

- `fluid_conserves_scalar_and_keeps_velocities_finite`: dye scalar drift < 12%; velocities finite and bounded.
- `vortex_dipole_translates_conserves_momentum_and_finite_energy`: dipole translates at Gamma/(2d) within 2%; momentum drift < 5%; total circulation zero.
- `kelvin_helmholtz_enstrophy_finite_and_circulation_conserved`: circulation drift < 10%; enstrophy positive; every preset has vortices and finite drawlist.
- `shock_tube_sod_positivity_shock_rarefaction_and_strong_shock_comparison`: density/pressure positive, CFL <= 1, shock moves right; strong shock has higher pressure and speed than Sod.
- `airfoil_symmetric_lift_positive_for_positive_aoa_and_zero_at_zero_aoa`: symmetric foil gives Cl > 0 at positive AoA, 0 at 0 deg, < 0 at negative AoA.
- `porous_flow_finite_and_higher_permeability_increases_flow`: positive flow; higher permeability raises flow > 1.5x.
- `rayleigh_benard_rolls_convect_and_conduction_stays_finite`: rolls preset has Nusselt > 1 and kinetic energy > 0; conduction preset stays finite.
- `heat_flow_gradient_energy_decays_and_steady_sink_bounds_max_temp`: gradient energy decays; max temp bounded by sink temperature floor.
- `heat_engine_carnot_efficiency_and_positive_work`: Carnot efficiency matches (1 - Tc/Th)*100% within 2%; positive work output.
- `cahn_hilliard_mean_composition_conserved_and_free_energy_decays`: mean composition drift < 1e-4; free energy decays; interface length grows; domains exist.
- `plasma_conserves_kinetic_energy_in_uniform_b_field`: kinetic energy drift < 1e-4 in a static B field; 20 particles.
- `plasma_pic_plasma_frequency_and_landau_damping`: first mode oscillates at omega_p within 25%; Landau damping decays mode amplitude > 50% while field energy stays finite.
- `mhd_preserves_div_b_energies_decay_with_resistivity_and_orszag_tang_evolves`: div B residual < 1e-8; higher resistivity lowers magnetic energy; Orszag-Tang field evolves.
- `stochastic_resonance_noise_and_drive_response`: higher noise raises switching rate; drive synchronizes ensemble and shifts mean position.

## Statistical, materials & background fields

- `ising_low_temperature_orders_high_temperature_disorders`: ferromagnetic |M| > 0.9, paramagnetic |M| < 0.2; `legacy_validation.rs::ising_low_temp_orders_high_temp_disorders` repeats this with Energy/spin and Domain walls finiteness.
- `ising_3d_low_temperature_orders_and_high_temperature_disorders`: T=1 gives |m| > 0.8; T=8 gives |m| < 0.3.
- `sandpile_conserves_grains_and_relaxes`: 250 grains added, zero lost to sink, topples occur; `legacy_validation.rs::sandpile_avalanche_conserves_grains_and_stays_bounded` adds Last/Mean Avalanche finiteness.
- `percolation_threshold_connectivity_and_spanning_cluster`: cluster count drops and largest cluster grows from p=0.25 to p=0.60; p=1 spans the grid.
- `crystal_growth_seed_symmetry_and_anisotropy`: snowflake 6-fold symmetry > 0.7, multiple tips, anisotropy increases tips.
- `molecular_dynamics_crystal_stays_ordered_and_temperature_regulated`: 140-particle crystal stays ordered (mean displacement < 15% box width); Berendsen and Langevin thermostats regulate temperature within +/-0.35.
- `brownian_free_msd_linear_and_trap_confines`: D = kT/gamma = 10; MSD grows linearly (ratio ~2); optical trap confines (<r^2> < 40).
- `quasicrystal_five_fold_symmetry_peaks_and_diffraction_non_uniform`: 72-degree rotational correlation > 0.75; diffraction mode has strong contrast and >= 5 Bragg peaks.
- `reaction_diffusion_stays_bounded_and_evolves`: V mass grows, peak V <= 1.2, coverage in [0, 100]%; `legacy_validation.rs::reaction_forms_non_uniform_pattern_with_bounded_mass` checks bounded mass and non-uniform render.
- `bz_reaction_excitation_spreads_and_fields_stay_bounded`: excited fraction grows in [0, 1]; inhibitor in [0, 4].
- `turing_pattern_contrast_grows_from_near_uniform_state`: initial contrast < 0.5, grows > 0.05 after 80 steps.
- `hopfield_deterministic_recall_lowers_energy_and_improves_overlap`: energy decreases and overlap with stored pattern rises > 0.7.

## Biology, Physarum & astronomy

- `slime_mold_conductance_prunes_to_shortest_path`: Physarum maze network prunes veins (<= 1.25x), shortens path length, keeps mean flow positive.
- `slime_mold_streaming_phase_sync`: shuttle preset yields Sync Order in [0.5, 1.0] and Trail Mass > 0.15.
- `boids_positions_finite_and_alignment_orders_flock`: alignment-only settings raise order parameter by > 0.25; positions finite.
- `lotka_volterra_classic_conserves_hamiltonian_and_stays_positive`: prey and predator stay positive; Hamiltonian drift < 1e-2 over 200 steps.
- `fitzhugh_nagumo_traveling_pulse_spreads_excitation`: excited fraction > 0.005; recovery field in [-2, 3].
- `izhikevich_tonic_spiking_fires_and_all_presets_stay_finite`: tonic spiking fires (peak/mean rate > 0.01); all presets finite.
- `magnetic_pendulum_damping_settles_near_magnet_and_initial_positions_differ`: damped bob settles near a magnet (d < 0.45, v < 0.3); mirrored starts settle at different magnets.
- `precession_newtonian_closed_and_gr_advances_perihelion`: Newtonian orbit precesses < 0.1 deg; GR adds > 1 deg perihelion advance.
- `spiral_galaxy_flat_rotation_curve_and_arm_contrast`: 1200 stars orbit at flat circular speed ~1 (+/-2%); all presets have arm contrast in [0, 1] and finite render.
- `orbital_resonance_kirkwood_stays_bounded_and_finite`: Kirkwood asteroids stay within radius < 25; metrics finite.
- `relativity_doppler_factor_formula_and_high_beta_wavefronts`: gamma and Doppler formulas match 1e-12; beta=0.75 sim has >= 4 wavefronts and metrics match within 1e-3.
- `phyllotaxis_golden_angle_packs_better_than_bad_angle`: golden angle error < 0.01 and minimum spacing > 3x the 90-degree case.
- `fractal_mandelbrot_interior_and_exterior`: interior point renders black, exterior escapes > 20, interior fraction in (3%, 50%).
- `mandelbulb_renders_non_uniform_finite_rgba_and_presets`: opaque RGBA, > 8 colors, rotation changes frame, all presets finite.
- `raymarch3d_renders_non_uniform_finite_pixels`: varied pixels, finite average steps and distance.
- `chladni_nodal_lines_have_lower_amplitude_and_render_non_uniform`: antinode brighter than nodal line; sand concentrates on nodal lines.
- `falling_sand_piles_and_fire_water_interact`: sand conserved and piles on floor; water extinguishes fire and produces steam.
- `celauto_life_blinker_oscillates_and_block_is_still_life`: blinker period-2 oscillation; 2x2 block is a still life.
- `wildfire_spreads_leaves_ash_and_moisture_reduces_burn`: fire spreads and leaves ash; higher moisture reduces burned fraction.
- `erosion_changes_terrain_and_preserves_bounds`: cumulative erosion grows, heights in [0, 4], peaks never raised, terrain changes.

## Numerical convergence (`convergence.rs`)

- `rk4_harmonic_oscillator_order_four`: average RK4 convergence order on a harmonic oscillator > 3.5.
- `velocity_verlet_energy_conservation_and_scaling`: halving dt cuts energy error ~4x; 5000-step run drift < 1e-2.
- `fft_roundtrip_parseval_and_2d`: 1D FFT (n = 16, 64, 256) and 2D FFT (8x16) satisfy Parseval and roundtrip within 1e-10.
- `figure_eight_energy_drift_small_and_scales_with_dt`: figure-8 drift < 2% at dt = 0.004 and 0.002; halving dt does not increase drift.
- `quantum_norm_conserved_over_100_steps`: norm starts within 1e-6 of 1 and drifts < 1e-4 over 100 steps (harmonic preset).
- `barnes_hut_solar_system_energy_bounded_across_theta`: 36-body solar system drift < 5% at theta = 0.3 and 0.9; smaller theta is not worse.

## Property fuzz, state roundtrip & engine invariants

### `property_fuzz.rs` (240x180, seeds 42 / 1000+config)

- `all_sims_listed`: `all_meta()` lists at least 13 sims with non-empty, unique ids.
- `every_sim_runs_and_renders`: every sim creates, runs 30 steps, renders mode 0 (non-zero RGBA pixels) or 1 (finite drawlist), keeps all buffers finite, and emits valid metrics JSON without `NaN`/`inf`.
- `random_params_and_pointer_fuzz`: 3 random valid control configurations (Range/Toggle/Select) plus random Down/Move/Up/Wheel pointer events per sim; after 15 steps render buffers and metrics JSON stay finite and valid.
- `presets_all_apply`: every preset of every sim applies, runs 15 steps, and renders finitely.
- `same_seed_deterministic_across_sims`: two engines with the same sim, preset, and seed 42 produce byte-identical `metrics_json()` after 10 steps; seed 43 still runs finitely.

### `state_roundtrip.rs`

- `state_roundtrip_all_sims`: for every sim, create, step 5 times, assert non-empty metric keys and finite metrics/primary metric; since `Simulation` exposes no `state_json`/`load_state`, restoration is counted as `skipped` and the test asserts `tested + skipped == total`. The recreated sim runs 3 more steps with finite metrics.

### Shared invariants in `physics_validation.rs`

- `assert_drawlist_finite` checks all segments (8 f32) and circles (7 f32) are finite, in-bounds, with positive radius.
- Many tests assert opaque render alpha (255) and non-uniform color counts (> 1 or > 8 colors).
- Tests assert `primary_metric()` is finite and matches the corresponding named metric.
