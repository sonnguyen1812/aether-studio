# Bản đồ ứng dụng thực tiễn và giáo dục của Aether

Aether gồm 89 kịch bản mô phỏng khoa học tính toán (13 mô phỏng lõi và 76 mở rộng). Tài liệu này nhóm các kịch bản theo lĩnh vực ứng dụng thực tiễn và giáo dục, kèm mã mô phỏng (`id`) và preset tiêu biểu.

## 1. Giáo dục (Vật lý, Toán, Hóa học, Sinh học)

- **Cơ học và dao động**: `pendulum` (`classic`, `sensitivity`), `double_pendulum`, `cloth` (`flag_in_wind`), `rigid_body`, `elastic_beam`, `coupled_pendulums`.
- **Thiên văn và trọng lực**: `nbody` (`solar_system`, `figure_eight`), `three_body` (`lagrange`, `burrau`), `orbital_resonance` (`kirkwood`, `trojan`), `orbital3d` (`solar_system_3d`), `precession`.
- **Sóng và quang học**: `wave` (`double_slit`, `ripple_tank`), `rayoptics` (`convex_lens`, `prism`, `tir`), `chladni`, `fourier_optics`.
- **Điện từ và vật lý hiện đại**: `plasma` (`exb`, `mirror`, `penning`), `maxwell_2d` (`double_slit`, `waveguide`), `electrostatic` (`dipole`), `quantum` (`double_slit`, `barrier`), `hydrogen`, `gpe`, `relativity`.
- **Nhiệt học và thống kê**: `ising` (`critical`, `domain_wall`), `ising_3d`, `heat_flow`, `heat_engine` (`carnot`, `otto`), `hard_disks`, `molecular_dynamics`.
- **Sinh học và hóa học**: `fitzhugh_nagumo` (`traveling_pulse`, `spiral_wave`), `izhikevich_network`, `bz_reaction`, `turing`, `reaction` (`coral`, `mitosis`), `lotka_volterra`, `epidemic`, `phyllotaxis`.

## 2. Nghiên cứu và kiểm chứng mô hình số

- **Động lực học thiên thể**: `nbody` (Barnes-Hut, `cluster`, `galaxy_collision`), `orbital_resonance` (`plutinos`, `scattered`), `spiral_galaxy`, `blackhole`, `grav_wave` (`gw150914`, `bns`).
- **Thủy động lực học và plasma**: `fluid` (`karman`, `jet`, `plume`), `sph`, `rayleigh_taylor` (`single_mode`, `turbulent`), `kelvin_helmholtz`, `rayleigh_benard`, `mhd`, `plasma_pic`, `shock_tube`, `airfoil`, `porous_flow` (`channeling`, `seepage`), `ocean_wave` (`rogue_wave`, `jongswrap_sea`).
- **Hệ động lực phi tuyến và hỗn loạn**: `lorenz` (`lorenz_classic`, `rossler_spiral`), `rossler_attractor` (`period_doubling`), `chua_circuit`, `chaos_map`, `magnetic_pendulum`, `fpu_chain`, `soliton`, `sine_gordon` (`kink_antikink`, `breather`).
- **Vật liệu và trường tinh thể**: `crystal_growth`, `cahn_hilliard` (`spinodal`, `coarsening`), `phonon_lattice`, `spin_wave`, `quasicrystal`, `seismic`, `bloch` (`bloch_osc`, `wannier_stark`).

## 3. Minh họa thuật toán và khoa học máy tính

- **Tối ưu, tự tổ chức và mạng nơ-ron**: `boids` (`murmuration`, `predator`), `kuramoto` (`sync`, `critical`, `chimera`), `hopfield`, `lenia`.
- **Mô phỏng ngẫu nhiên và Monte Carlo**: `galton`, `brownian`, `ising` (`nucleation`), `sandpile` (`central_point`, `random_rain`, `avalanche`).
- **Tăng trưởng, mạng lưới và tự động máy**: `dla` (`dla_radial`, `dla_tree`, `eden_growth`), `percolation`, `slime_mold` (`physarum`), `celauto`, `falling_sand`, `traffic`, `wildfire`.
- **Đồ họa, hình học phân dạng và tối ưu hóa**: `fractal` (`mandelbrot_seashore`, `julia_spiral`, `newton`), `mandelbulb` (`classic`, `detail`), `raymarch3d`, `cloth` (Verlet + ràng buộc), `nbody` (cây tứ phân Barnes-Hut).

## 4. Truyền thông khoa học và trực quan hóa

- **Hình ảnh biểu tượng**: `lorenz` (`lorenz_classic`, `aizawa_bubble`), `mandelbulb` (`classic`, `power3`), `blackhole` (thấu kính hấp dẫn), `nbody` (`galaxy_collision`), `spiral_galaxy`.
- **Hiệu ứng ấn tượng**: `reaction` (`coral`, `maze`, `spots`), `sine_gordon` (`breather`), `dla` (`dla_tree`), `boids` (`murmuration`), `cloth` (`flag_in_wind`), `ocean_wave` (`rogue_wave`), `maxwell_2d` (`double_slit`).
- **Trình bày khái niệm trừu tượng**: `quantum` (`free_packet`, `barrier`), `grav_wave` (`gw150914`), `orbital_resonance` (`kirkwood`), `chladni` (mẫu hình âm thanh), `phyllotaxis` (góc vàng).

## 5. Mô hình hóa kỹ thuật và ứng dụng liên ngành

- **Giao thông và lan truyền**: `traffic` (dòng xe), `epidemic` (SIR không gian), `wildfire` (cháy rừng), `stochastic_resonance`.
- **Kết cấu, vật liệu và địa chất**: `cloth` (`stiff_sheet`, `pinned_grid`), `elastic_beam` (mất ổn định uốn), `crystal_growth` (nhánh cây), `seismic` (sóng địa chấn), `porous_flow` (`fracture`, `injection`).
- **Năng lượng và nhiệt**: `heat_engine` (`carnot`, `stirling`, `irreversible`), `heat_flow`, `rayleigh_benard`, `mhd` (từ thủy động lực học).
- **Sinh thái và hệ thống phức hợp**: `lotka_volterra`, `slime_mold` (`physarum`), `kuramoto` (`chimera`), `hopfield`.

## Ghi chú sử dụng

- Mỗi mô phỏng chạy độc lập trên trình duyệt qua WebAssembly, không cần máy chủ tính toán.
- Để minh họa trên lớp, nên chọn preset có thông số ổn định mặc định rồi điều chỉnh một tham số duy nhất tại một thời điểm.
- Tham chiếu đầy đủ phương trình và preset nằm trong `docs/simulations.md` và `docs/simulations-extended.md`.
