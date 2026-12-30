# Kiểm chứng vật lý Aether (tiếng Việt)

Tài liệu này tổng hợp những gì bộ kiểm thử xác nhận cho từng lĩnh vực vật lý của Aether. Toàn bộ số liệu lấy trực tiếp từ mã nguồn kiểm thử trong `crates/aether-core/tests/` — không liệt kê bài test nào không tồn tại.

## Cấu trúc bộ kiểm thử vật lý

| Tệp | Số test | Vai trò |
| --- | --- | --- |
| `physics_validation.rs` | 80 | Kiểm chứng vật lý xuyên mô phỏng qua API công khai `Simulation`/`AetherEngine` |
| `legacy_validation.rs` | 6 | Các kiểm chứng vật lý "di sản" cho 6 mô phỏng cốt lõi (sóng, con lắc, Lorenz, phản ứng, Ising, đống cát) |
| `convergence.rs` | 6 | Nghiên cứu bậc hội tụ số học, bước thời gian, FFT, Barnes-Hut |
| `property_fuzz.rs` | 5 | Kiểm tra toàn cục mọi mô phỏng: registry, render, tham số ngẫu nhiên, preset, tính tất định |
| `state_roundtrip.rs` | 1 | Kiểm tra roundtrip trạng thái và tính hữu hạn của metric (hiện bỏ qua có đếm do chưa có API `state_json`/`load_state`) |

Các nguyên lý chung được kiểm tra: bảo toàn năng lượng/chuẩn (norm)/khối lượng, tính bị chặn và hữu hạn (không `NaN`/`inf`), xu hướng tăng/giảm đúng dấu vật lý, hội tụ theo bước thời gian, tính tất định theo seed, và render/drawlist nằm trong khung hình.

## Cơ học và hỗn loạn

- `nbody_figure_eight_conserves_energy_and_stays_bounded`: sai lệch năng lượng tương đối < 2% sau 600 bước, mọi thiên thể hữu hạn và bán kính < 200.
- `three_body_figure_eight_conserves_energy_and_momentum`: năng lượng ổn định (drift < 1e-2), khối tâm giữ trong 2 px quanh tâm (bảo toàn động lượng).
- `pendulum_conserves_energy_over_1000_steps`: năng lượng con lắc đơn drift < 1e-3 sau 1000 bước; `legacy_validation.rs::pendulum_conserves_energy_at_small_amplitude` kiểm tra cùng bất biến với damping = 0 và biên độ nhỏ.
- `double_pendulum_conserves_energy_and_amplifies_tiny_perturbation`: năng lượng không tắt dần drift < 1%, nhiễu 1e-6 rad gây phân kỳ > 1 px sau 900 bước.
- `coupled_pendulums_fundamental_frequency_and_undamped_energy`: tần số mode cơ bản khớp công thức giải tích trong 2%, năng lượng drift < 1%.
- `rigid_body_torque_free_conserves_energy_and_angular_momentum`: chuyển động Dzhanibekov bảo toàn năng lượng quay và mômen động lượng < 1e-3, sai số chuẩn quaternion < 1e-6.
- `billiards_conserves_speed_stays_inside_and_bounces_increase`: tốc độ bảo toàn trong 1e-2, số va chạm tăng, Lyapunov/divergence hữu hạn, drawlist nằm trong khung.
- `hard_disks_conserves_kinetic_energy_and_keeps_speeds_bounded`: động năng drift < 1e-4, nhiệt độ ổn định < 1e-3, có va chạm đàn hồi, áp suất dương.
- `cloth_stays_finite_and_bounded_under_gravity_and_wind`: lưới 192 nút hữu hạn dưới trọng lực + gió, kinetic E ≥ 0, drawlist hữu hạn.
- `elastic_beam_cantilever_sags_column_buckles_and_renders`: dầm công-xôn võng > 10 px; cột chịu nén 0.35 cong ngang gấp > 5 lần cột thẳng và mode ≥ 2.
- `lorenz_orbit_bounded_and_sensitive`: Lyapunov trong (0.2, 2.0), quỹ đạo bị chặn, divergence âm; `legacy_validation.rs::lorenz_bounded_attractor_and_sensitive_to_initial_condition` xác nhận hai seed khác nhau phân kỳ > 1.0.
- `chaos_map_logistic_fixed_point_chaos_and_render`: r=2.8 cho điểm bất động Period-1 và Lyapunov âm; r=4 cho chế độ Chaotic với trung bình bất biến ~0.5; render ba chế độ bifurcation/cobweb/lyapunov hữu hạn.
- `chua_circuit_double_scroll_stays_bounded_and_visits_both_scrolls`: trạng thái bị chặn < 50 trong 600 bước, quỹ đạo thăm cả hai cuộn x < -1 và x > 1.
- `rossler_attractor_bounded_finite_and_nontrivial`: trạng thái bị chặn < 80, dao động z khác tầm thường (> 1).
- `rossler_attractor` (tiếp) và `rayleigh_taylor_mixing_grows_and_presets_stay_finite`: pha trộn Rayleigh-Taylor tăng > 0.02, mọi preset hữu hạn.

## Sóng, quang học và dao động

- `wave_is_stable_at_max_dt_over_200_steps`: ổn định tại dt lớn, năng lượng sóng hữu hạn < 1e3, đỉnh |u| trong (0, 50), render cyanotype biến thiên.
- `legacy_validation.rs::wave_pulse_propagates_reflects_and_energy_is_finite`: xung sóng lan truyền/phản xạ với biên phản xạ, năng lượng và biên độ hữu hạn.
- `soliton_single_translates_at_kdv_speed_and_conserves_l2`: soliton dịch chuyển đúng tốc độ KdV 2·disp·nonlin·amp trong 0.6 ô, chuẩn L2 drift < 5%.
- `sine_gordon_kink_antikink_collision_stays_finite_and_bounded`: năng lượng va chạm kink–antikink không vượt 4 lần ban đầu, biên độ < 20.
- `em_wave_pulse_propagates_at_c_and_slab_splits_energy`: xung điện từ lan truyền đúng tốc độ c, tấm điện môi chia năng lượng phản xạ + truyền qua ≈ 1 (±1e-2).
- `maxwell_2d_double_slit_stays_finite_bounded_and_energetic`: năng lượng trường > 0, Max |Ez| < 25.
- `fourier_optics_single_slit_symmetric_double_slit_scales_and_render_non_uniform`: vân đơn khe đối xứng; khoảng vân giảm khi tăng khoảng cách khe (Fraunhofer); bước sóng dài mở rộng vân (Fresnel); hạt nhân Fresnel chỉ phụ thuộc tích λ·z.
- `grav_wave_chirp_frequency_increases_and_strain_decays_with_distance`: tần số tăng (chirp), khoảng cách nhị phân co lại, biên độ biến dạng giảm theo khoảng cách.
- `ocean_wave_phase_speed_matches_dispersion_and_amplitude_increases_energy`: tốc độ pha khớp công thức phân tán trọng lực–mao dẫn, chu kỳ khớp, năng lượng tăng theo bình phương biên độ.
- `seismic_p_wave_propagates_at_vp_and_energy_finite`: mặt sóng P lan đúng vận tốc Vp trong 10 ô, năng lượng và biên độ hữu hạn.
- `acoustic` — `phonon_lattice_mode_frequency_matches_dispersion_and_energy_conserved`: tần số mode khớp phân tán 2D, năng lượng phonon drift < 5e-3, động năng dao động.
- `fpu_chain_conserves_energy_and_recurs` và `fpu_chain_modal_energy_and_recurrence_behavior`: năng lượng chuỗi FPU bảo toàn (drift < 10% / < 5%), truyền năng lượng mode tăng, recurrence trong [-1.1, 1.1].

## Lượng tử và nguyên tử

- `quantum_norm_is_conserved`: chuẩn ⟨ψ|ψ⟩ ban đầu ≈ 1, drift < 1e-4 sau 60 bước (gói tự do).
- `hydrogen_energy_spectrum_and_orbital_nodes`: năng lượng Eₙ = -13.6/n² khớp 1e-3 cho n=1..4; 1s đạt đỉnh tại tâm; 2p có nút góc (lobe sáng hơn nút).
- `gpe_conserves_norm_and_evolves_vortex_and_dipole_presets`: chuẩn hạt drift < 2% cho cả preset mạng xoáy và lưỡng cực, trạng thái tiến hóa.
- `spin_wave_precesses_at_larmor_frequency_damps_to_field_and_preserves_norm`: tần số tiến động Larmor khớp B=1 trong 0.1, chuẩn spin < 1e-6; có tắt dần thì Mz → > 0.999 và biên độ giảm một nửa.
- `bloch_norm_conserved_and_com_oscillates`: chuẩn Bloch drift < 1e-4, khối tâm dao động biên độ > 0.05.
- `quantum_walk_norm_and_ballistic_spread`: chuẩn ≈ 1 (±0.05), lan truyền ballistic σ > 5, preset localized lan chậm hơn; `quantum_walk_decoherence_reduces_spread` xác nhận mất kết hợp làm giảm σ.
- `hydrogen`, `gpe`, `spin_wave` và `bloch` đều kiểm tra render/field hữu hạn.

## Chất lưu, nhiệt động và plasma

- `fluid_conserves_scalar_and_keeps_velocities_finite`: thuốc nhuộm bảo toàn (drift < 12%), vận tốc hữu hạn và bị chặn.
- `vortex_dipole_translates_conserves_momentum_and_finite_energy`: lưỡng cực xoáy dịch chuyển đúng Γ/(2d) trong 2%, động lượng drift < 5%, hoàn lưu tổng bằng 0.
- `kelvin_helmholtz_enstrophy_finite_and_circulation_conserved`: hoàn lưu bảo toàn < 10%, enstrophy dương, mọi preset có xoáy và drawlist hữu hạn.
- `shock_tube_sod_positivity_shock_rarefaction_and_strong_shock_comparison`: mật độ/áp suất dương, CFL ≤ 1, sóng xung kích lan sang phải; strong shock có áp suất và tốc độ lớn hơn Sod.
- `airfoil_symmetric_lift_positive_for_positive_aoa_and_zero_at_zero_aoa`: cánh đối xứng cho Cl > 0 ở góc tấn dương, Cl = 0 ở 0°, Cl < 0 ở âm.
- `porous_flow_finite_and_higher_permeability_increases_flow`: lưu lượng dương, độ thấm cao hơn làm lưu lượng tăng > 1.5 lần.
- `rayleigh_benard_rolls_convect_and_conduction_stays_finite`: preset rolls có Nusselt > 1 và động năng > 0; conduction hữu hạn.
- `heat_flow_gradient_energy_decays_and_steady_sink_bounds_max_temp`: năng lượng gradient giảm, nhiệt độ bị chặn dưới nhiệt độ nguội.
- `heat_engine_carnot_efficiency_and_positive_work`: hiệu suất Carnot khớp (1 - Tc/Th)·100% trong 2%, công ra dương.
- `cahn_hilliard_mean_composition_conserved_and_free_energy_decays`: thành phần trung bình bảo toàn < 1e-4, năng lượng tự do giảm, độ dài giao diện tăng, có miền pha.
- `plasma_conserves_kinetic_energy_in_uniform_b_field`: động năng drift < 1e-4 trong từ trường đều, 20 hạt.
- `plasma_pic_plasma_frequency_and_landau_damping`: mode 1 dao động đúng tần số plasma ω_p (sai < 25%), Landau damping làm biên độ mode giảm > 50% khi trường vẫn hữu hạn.
- `mhd_preserves_div_b_energies_decay_with_resistivity_and_orszag_tang_evolves`: div B < 1e-8, điện trở suất cao làm giảm năng lượng từ, trường Orszag–Tang tiến hóa.
- `stochastic_resonance_noise_and_drive_response`: nhiễu cao tăng tốc độ chuyển trạng thái, lực dẫn đồng bộ tập hợp hạt.

## Thống kê, vật liệu và trường nền

- `ising_low_temperature_orders_high_temperature_disorders`: sắt từ |M| > 0.9 ở nhiệt độ thấp, thuận từ |M| < 0.2 ở nhiệt độ cao; `legacy_validation.rs::ising_low_temp_orders_high_temp_disorders` kiểm tra tương tự kèm Energy/spin và Domain walls hữu hạn.
- `ising_3d_low_temperature_orders_and_high_temperature_disorders`: T=1 cho |m| > 0.8, T=8 cho |m| < 0.3.
- `sandpile_conserves_grains_and_relaxes`: 250 hạt được thêm, không mất ra biên, có đổ sập; `legacy_validation.rs::sandpile_avalanche_conserves_grains_and_stays_bounded` kiểm tra thêm Last/Mean Avalanche hữu hạn.
- `percolation_threshold_connectivity_and_spanning_cluster`: tại p=0.25 và p=0.60, số cụm giảm và cụm lớn nhất tăng (ngưỡng thấm); p=1 cho một cụm chiếm toàn bộ.
- `crystal_growth_seed_symmetry_and_anisotropy`: hoa tuyết 6 đối xứng (Mean Symmetry > 0.7), nhiều nhánh, dị hướng tăng số nhánh.
- `molecular_dynamics_crystal_stays_ordered_and_temperature_regulated`: tinh thể 140 hạt giữ trật tự (dịch chuyển trung bình < 15% cạnh hộp), điều nhiệt Berendsen và Langevin điều chỉnh nhiệt độ về đích ±0.35.
- `brownian_free_msd_linear_and_trap_confines`: D = kT/γ = 10, MSD tăng tuyến tính theo thời gian (tỉ lệ ~2), bẫy quang giữ hạt (<r²> < 40).
- `quasicrystal_five_fold_symmetry_peaks_and_diffraction_non_uniform`: ảnh có đối xứng quay 72° (tương quan > 0.75), chế độ nhiễu xạ có tương phản mạnh và ≥ 5 đỉnh Bragg.
- `reaction_diffusion_stays_bounded_and_evolves`: khối lượng V tăng, đỉnh V ≤ 1.2, coverage trong [0, 100]%; `legacy_validation.rs::reaction_forms_non_uniform_pattern_with_bounded_mass` kiểm tra mẫu hữu hạn.
- `bz_reaction_excitation_spreads_and_fields_stay_bounded`: tỉ lệ kích thích tăng trong [0, 1], chất ức chế trong [0, 4].
- `turing_pattern_contrast_grows_from_near_uniform_state`: tương phản ban đầu < 0.5, tăng > 0.05 sau 80 bước.
- `hopfield_deterministic_recall_lowers_energy_and_improves_overlap`: năng lượng giảm và độ chồng lấp với mẫu nhớ tăng > 0.7.
- `spin_wave`, `mhd`, `cahn_hilliard`, `ising_3d`, `percolation` cũng kiểm tra render/drawlist.

## Sinh học, Physarum và thiên văn

- `slime_mold_conductance_prunes_to_shortest_path`: mạng Physarum trong mê cung cắt tỉa ống dẫn (veins không tăng > 25%), độ dài đường đi rút ngắn, lưu lượng trung bình dương.
- `slime_mold_streaming_phase_sync`: preset shuttle đạt Sync Order trong [0.5, 1.0], Trail Mass > 0.15.
- `boids_positions_finite_and_alignment_orders_flock`: chỉ bật alignment (tắt separation/cohesion) làm tham số trật tự tăng > 0.25, mọi vị trí hữu hạn.
- `lotka_volterra_classic_conserves_hamiltonian_and_stays_positive`: quần thể mồi và thú săn luôn dương, Hamiltonian bảo toàn sai lệch < 1e-2 qua 200 bước.
- `fitzhugh_nagumo_traveling_pulse_spreads_excitation`: xung lan truyền với tỉ lệ kích thích > 0.005, trường phục hồi trong [-2, 3].
- `izhikevich_tonic_spiking_fires_and_all_presets_stay_finite`: tonic spiking phát xung (tỉ lệ đỉnh/trung bình > 0.01), mọi preset hữu hạn.
- `magnetic_pendulum_damping_settles_near_magnet_and_initial_positions_differ`: con lắc từ tính tắt dần dừng gần nam châm (d < 0.45, v < 0.3); điểm xuất phát đối xứng dừng ở các nam châm khác nhau.
- `precession_newtonian_closed_and_gr_advances_perihelion`: quỹ đạo Newton đóng (tiến động < 0.1°), thêm hiệu ứng GR làm tiến động > 1°.
- `spiral_galaxy_flat_rotation_curve_and_arm_contrast`: 1200 ngôi sao quay với vận tốc tròn phẳng ≈ 1 (±2%); mọi preset có Arm Contrast trong [0, 1] và render hữu hạn.
- `orbital_resonance_kirkwood_stays_bounded_and_finite`: tiểu hành tinh Kirkwood bị chặn bán kính < 25, metric hữu hạn.
- `relativity_doppler_factor_formula_and_high_beta_wavefronts`: gamma và công thức Doppler khớp 1e-12; mô phỏng β=0.75 có ≥ 4 mặt sóng và metric khớp 1e-3.
- `phyllotaxis_golden_angle_packs_better_than_bad_angle`: góc vàng cho sai số < 0.01 và khoảng cách tối thiểu gấp > 3 lần góc 90°.
- `fractal_mandelbrot_interior_and_exterior`: điểm trong (0,0) tô đen, điểm ngoài thoát > 20, tỉ lệ interior trong (3%, 50%).
- `mandelbulb_renders_non_uniform_finite_rgba_and_presets`: ảnh RGBA đục, > 8 màu, xoay camera làm khung hình thay đổi, mọi preset hữu hạn.
- `raymarch3d_renders_non_uniform_finite_pixels`: pixel biến thiên, số bước trung bình và khoảng cách hữu hạn.
- `chladni_nodal_lines_have_lower_amplitude_and_render_non_uniform`: bụng dao động sáng hơn đường nút; hạt cát tập trung lên đường nút.
- `falling_sand_piles_and_fire_water_interact`: cát bảo toàn và tích tụ dưới đáy; nước dập lửa tạo hơi nước.
- `celauto_life_blinker_oscillates_and_block_is_still_life`: blinker dao động chu kỳ 2, khối 2×2 bất động.
- `wildfire_spreads_leaves_ash_and_moisture_reduces_burn`: lửa lan rộng và để lại tro; độ ẩm cao làm giảm tỉ lệ cháy.
- `erosion_changes_terrain_and_preserves_bounds`: xói mòn tích lũy tăng, độ cao trong [0, 4], không nâng đỉnh, địa hình thay đổi.
- `seismic`, `ocean_wave`, `phyllotaxis`, `chladni`, `mandelbulb` đều có kiểm tra hữu hạn của render.

## Kiểm chứng hội tụ số học (`convergence.rs`)

- `rk4_harmonic_oscillator_order_four`: bậc hội tụ trung bình của RK4 trên dao động điều hòa > 3.5 (xấp xỉ bậc 4).
- `velocity_verlet_energy_conservation_and_scaling`: sai số năng lượng giảm ~4 lần khi giảm nửa dt; chạy dài 5000 bước có drift < 1e-2.
- `fft_roundtrip_parseval_and_2d`: FFT 1D (n = 16, 64, 256) và 2D (8×16) thỏa Parseval và roundtrip với sai số < 1e-10.
- `figure_eight_energy_drift_small_and_scales_with_dt`: bài toán 3 thân figure-8 có drift < 2% ở dt = 0.004 và 0.002, giảm dt không làm tăng drift.
- `quantum_norm_conserved_over_100_steps`: chuẩn lượng tử khớp 1 (1e-6) và drift < 1e-4 qua 100 bước ở preset harmonic.
- `barnes_hut_solar_system_energy_bounded_across_theta`: hệ mặt trời 36 thân với quadtree Barnes-Hut có drift < 5% ở theta = 0.3 và 0.9, theta nhỏ không kém hơn theta lớn.

## Fuzz thuộc tính, roundtrip trạng thái và bất biến engine

### `property_fuzz.rs` (khung 240×180, seed 42/1000+config)

- `all_sims_listed`: `all_meta()` có ít nhất 13 mô phỏng, id không rỗng và không trùng lặp.
- `every_sim_runs_and_renders`: mọi mô phỏng khởi tạo được, chạy 30 bước, render mode 0 (pixel buffer có dữ liệu khác 0) hoặc 1 (drawlist), mọi buffer (segment, circle, background) hữu hạn, metrics JSON hợp lệ và không chứa `NaN`/`inf`.
- `random_params_and_pointer_fuzz`: mỗi mô phỏng chạy 3 cấu hình với tham số ngẫu nhiên hợp lệ theo control (Range/Toggle/Select) và chuỗi sự kiện con trỏ Down/Move/Up/Wheel ngẫu nhiên, sau 15 bước vẫn render hữu hạn và metrics JSON hợp lệ.
- `presets_all_apply`: mọi preset của mọi mô phỏng áp dụng được, chạy 15 bước, render hữu hạn.
- `same_seed_deterministic_across_sims`: hai engine cùng mô phỏng + cùng preset + cùng seed 42 cho ra chuỗi `metrics_json()` giống hệt nhau sau 10 bước; seed 43 vẫn chạy hữu hạn.

### `state_roundtrip.rs`

- `state_roundtrip_all_sims`: với mọi mô phỏng, tạo sim, chạy 5 bước, xác nhận metric key không rỗng và mọi metric/primary metric hữu hạn; hiện API `Simulation` chưa có `state_json`/`load_state` nên phần khôi phục trạng thái được bỏ qua có đếm (`skipped`) và test khẳng định `tested + skipped == total`. Sim khôi phục được chạy thêm 3 bước và kiểm tra metric hữu hạn.

### Bất biến chung trong `physics_validation.rs`

- Helper `assert_drawlist_finite` kiểm tra mọi segment (8 f32) và circle (7 f32) hữu hạn, tọa độ nằm trong khung cho trước, bán kính > 0.
- Nhiều test kiểm tra ảnh render có alpha = 255 và không đồng nhất màu (nhiều màu > 1 hoặc > 8).
- Các test kiểm tra `primary_metric()` hữu hạn và khớp metric chính tương ứng.
