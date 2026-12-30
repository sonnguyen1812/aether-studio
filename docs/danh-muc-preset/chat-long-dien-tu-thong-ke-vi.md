# Danh mục preset: Chất lỏng, Nhiệt – Điện từ – Plasma và Thống kê – Vật liệu

Tài liệu tổng hợp toàn bộ preset (ID, tên hiển thị, nội dung minh họa) và các chỉ số đo (`metrics`) của 26 mô phỏng trong `crates/aether-core/src/sims/`, bám sát mã nguồn hiện hành.

## 1. Cơ học chất lỏng và dòng chảy (Fluid)

### `fluid` — Lattice Boltzmann Fluid (D2Q9 BGK)
| Preset ID | Tên | Minh họa |
|---|---|---|
| `karman` | Karman Vortex Street | Dòng vào quanh trụ tròn, tách xoáy Kármán |
| `plume` | Thermal Plume | Cột khói nổi nhiệt từ nguồn đáy |
| `dam_break` | Dam Break | Cột chất lỏng vỡ đập lan sang phải |
| `jet` | Jet | Tia dòng vào giữa miền |
| `swirl` | Swirl | Hai xoáy đối xứng ngược chiều |
| `cavity` | Lid-Driven Cavity | Nắp trượt tạo xoáy trong khoang kín |
| `rayleigh_taylor` | Rayleigh-Taylor | Lớp mật độ nặng trên nhẹ với nhiễu sóng |

Metrics: `Viscosity ν`, `Max Speed`, `Mean Speed`, `Reynolds Re`, `Total Dye`, `Steps`.

### `sph` — SPH Fluid Particles (Poly6/Spiky)
| Preset ID | Tên | Minh họa |
|---|---|---|
| `dam_break` | Dam Break | Khối hạt SPH đổ tràn từ trái |
| `droplet_impact` | Droplet Impact | Giọt hạt rơi đập vào lớp chất lỏng đáy |
| `fountain` | Fountain | Cụm hạt phun thẳng đứng lên |
| `wave_pool` | Wave Pool | Dải hạt ngang tạo sóng bể |
| `two_cluster` | Two Cluster Collision | Hai cụm hạt lao vào nhau |

Metrics: `Particles`, `Kinetic E`, `Mean Speed`, `Density Min`, `Density Max`, `Steps`.

### `rayleigh_benard` — Rayleigh–Bénard Convection
| Preset ID | Tên | Minh họa |
|---|---|---|
| `conduction` | Conduction | Ra thấp (1000), dẫn nhiệt thuần |
| `onset` | Onset of Convection | Ra = 1800, ngưỡng bắt đầu đối lưu |
| `rolls` | Convection Rolls | Ra = 8000, cuộn đối lưu đều |
| `plumes` | Thermal Plumes | Ra = 15000, chùm nhiệt nổi |
| `turbulent` | Turbulent Convection | Ra = 40000, đối lưu rối |

Metrics: `Nusselt Number`, `Max Speed`, `Kinetic Energy`, `Steps`.

### `kelvin_helmholtz` — Kelvin–Helmholtz Instability
| Preset ID | Tên | Minh họa |
|---|---|---|
| `classic` | Classic Roll-Up | Lớp cắt đơn cuộn thành xoáy điển hình |
| `double_shear` | Double Shear | Hai lớp cắt song song |
| `strong_shear` | Strong Shear | Lực cắt mạnh, nhiễu lớn |
| `low_noise` | Low Noise | Nhiễu nhỏ, cuộn chậm và sạch |
| `turbulent` | Turbulent | Nhiễu cao, xoáy trộn rối |

Metrics: `Enstrophy`, `Circulation`, `Max Vorticity`, `Vortex Count`, `Steps`.

### `rayleigh_taylor` — Rayleigh–Taylor Instability
| Preset ID | Tên | Minh họa |
|---|---|---|
| `single_mode` | Single-Mode Mushroom | Một bong bóng nấm đơn |
| `multi_mode` | Multi-Mode Fingers | Nhiều ngón tay bất ổn định |
| `bubble_spike` | Bubble & Spike | Bong bóng nổi và gai chìm rõ |
| `weak_gravity` | Weak Gravity | Trọng lực yếu, Atwood thấp |
| `turbulent` | Turbulent Mixing | Trộn rối mạnh |

Metrics: `Mixing Fraction`, `Interface Thickness`, `Kinetic Energy`, `Steps`.

### `airfoil` — Joukowski Airfoil Flow
| Preset ID | Tên | Minh họa |
|---|---|---|
| `symmetric_airfoil` | Symmetric Airfoil | Cánh đối xứng, camber 0 |
| `cambered_wing` | Cambered Wing | Cánh cong có camber 0.08 |
| `high_aoa` | High AoA | Góc tấn 15° |
| `high_circulation` | High Circulation | Tuần hoàn tăng (boost 1.8) |
| `flat_plate` | Flat Plate | Bản phẳng mỏng |

Metrics: `Lift Coefficient Cl`, `Stagnation Angle`, `Max Speed`, `Min Cp`, `Steps`.

### `porous_flow` — Darcy Flow in Porous Media
| Preset ID | Tên | Minh họa |
|---|---|---|
| `layered` | Layered | Các lớp thấm xếp tầng |
| `channel` | Channel | Kênh dẫn thấm cao giữa miền |
| `obstacle` | Obstacle | Vật cản thấm thấp dạng đĩa |
| `random_field` | Random Field | Trường thấm ngẫu nhiên theo ô |
| `injection` | Injection | Vùng phun thấm cao ở tâm |

Metrics: `Flow Rate`, `Pressure Drop`, `Mean Speed`, `Dye Mass`, `Steps`.

### `shock_tube` — 1D Euler Shock Tube
| Preset ID | Tên | Minh họa |
|---|---|---|
| `sod` | Sod Shock Tube | Trạng thái Sod kinh điển |
| `blast_wave` | Blast Wave | Sóng nổ áp suất trái cao |
| `shu_osher` | Shu-Osher | Sóng xung kích qua nhiễu mật độ |
| `strong_shock` | Strong Shock | Xung kích mạnh (p_trái = 100) |
| `contact_discontinuity` | Contact Discontinuity | Gián đoạn tiếp xúc đẳng áp |

Metrics: `Max Density`, `Max Pressure`, `Shock Speed`, `CFL`, `Steps`.

## 2. Nhiệt động lực học (Thermodynamics)

### `heat_flow` — Heat Flow
| Preset ID | Tên | Minh họa |
|---|---|---|
| `uniform_rod` | Uniform Rod | Thanh dẫn nhiệt đều với điểm nóng giữa |
| `composite_wall` | Composite Wall | Tường ghép 3 lớp dẫn nhiệt khác nhau |
| `heat_sink` | Heat Sink | Nguồn nhiệt và vùng tản nhiệt tròn |
| `moving_source` | Moving Source | Nguồn nhiệt di chuyển |
| `cold_spot` | Cold Spot | Nền nóng có điểm lạnh trung tâm |

Metrics: `Mean Temp`, `Max Temp`, `Min Temp`, `Gradient Energy`, `Steps`.

### `heat_engine` — Heat Engine
| Preset ID | Tên | Minh họa |
|---|---|---|
| `carnot` | Carnot | Chu trình Carnot thuận nghịch |
| `stirling` | Stirling | Chu trình Stirling |
| `otto` | Otto | Chu trình Otto |
| `diesel` | Diesel | Chu trình Diesel |
| `rankine` | Rankine | Chu trình Rankine |

Metrics: `Efficiency`, `Work Output`, `Heat In`, `Heat Out`, `Temperature`, `Steps`.

## 3. Điện từ học và plasma (Electromagnetism / Plasma)

### `electrostatic` — 2D Electrostatics
| Preset ID | Tên | Minh họa |
|---|---|---|
| `dipole` | Dipole | Cặp điện tích trái dấu |
| `capacitor` | Capacitor | Hai bản dẫn điện song song |
| `quadrupole` | Quadrupole | Bốn điện tích xen kẽ dấu |
| `faraday_cage` | Faraday Cage | Vỏ dẫn kín bao điện tích bên trong |
| `point_pair` | Point Charge Pair | Hai điện tích điểm cùng dấu |

Metrics: `Total Field Energy`, `Max |Potential|`, `Charge Count`, `Solver Residual`, `Steps`.

### `plasma` — Charged Particle Plasma
| Preset ID | Tên | Minh họa |
|---|---|---|
| `exb` | ExB Drift | Trôi ExB dưới điện và từ trường chéo |
| `mirror` | Magnetic Mirror | Bẫy từ gương |
| `penning` | Penning Trap | Bẫy Penning điện kết hợp từ |
| `dipole` | Dipole Loop | Quỹ đạo quanh lưỡng cực từ |
| `coulomb` | Coulomb Orbit | Quỹ đạo Coulomb hút |

Metrics: `Mode`, `Particles`, `Avg Speed`, `Cyclotron r_c`, `Cyclotron ω_c`, `Mean Kinetic E`.

### `plasma_pic` — Plasma PIC (1D)
| Preset ID | Tên | Minh họa |
|---|---|---|
| `landau` | Landau Damping | Suy giảm Landau của sóng plasma |
| `two_stream` | Two-Stream Instability | Bất ổn định hai dòng ngược chiều |
| `plasma_osc` | Plasma Oscillation | Dao động plasma lạnh |
| `bump_on_tail` | Bump-on-Tail | Đuôi phân bố có bướu gây bất ổn |
| `ion_sheath` | Ion Sheath | Vỏ ion có trôi |

Metrics: `Field Energy`, `Kinetic Energy`, `Total Energy`, `Momentum`, `Field Peak`, `Steps`.

### `mhd` — Magnetohydrodynamics
| Preset ID | Tên | Minh họa |
|---|---|---|
| `orszag_tang` | Orszag-Tang Vortex | Xoáy Orszag–Tang chuẩn |
| `current_sheet` | Current Sheet | Lớp dòng điện mỏng bất ổn |
| `kelvin_helmholtz` | Kelvin-Helmholtz | Lớp cắt MHD cuộn xoáy |
| `magnetosonic` | Magnetosonic Pulse | Xung từ âm |
| `taylor_green` | Taylor-Green MHD | Dòng Taylor–Green kèm từ trường |

Metrics: `Magnetic Energy`, `Kinetic Energy`, `Max Current`, `div B residual`, `Steps`.

## 4. Vật lý thống kê và hệ nhiều hạt (Statistical)

### `ising` — Ising Model (2D)
| Preset ID | Tên | Minh họa |
|---|---|---|
| `ferromagnetic` | Ferromagnetic | Pha sắt từ trật tự, T = 1.2 |
| `critical` | Critical Point (Tc=2.269) | Điểm tới hạn T = 2.269 |
| `quench` | First-Order Quench | Làm nguội nhanh xuống T = 0.5 |
| `domain_wall` | Domain Wall | Thành vách miền thẳng |
| `wolff_critical` | Wolff Critical | Thuật toán cụm Wolff tại Tc |
| `spin_glass` | Spin Glass (Random J) | Thủy tinh spin với 70% liên kết đảo |
| `paramagnetic` | Paramagnet | Pha thuận từ nhiệt độ cao |
| `nucleation` | Nucleation | Mầm đảo spin dưới trường ngoài |

Metrics: `Magnetization`, `|Magnetization|`, `Energy / spin`, `Domain walls`, `Temperature`, `Field`, `Specific Heat Cv`, `Susceptibility chi`, `Binder U4`, `Acceptance`.

### `ising_3d` — 3D Ising Model
| Preset ID | Tên | Minh họa |
|---|---|---|
| `ferromagnetic` | Ferromagnetic Order | Mạng 10³ spin xếp hướng, T = 2.0 |
| `critical` | Near Critical Point | Gần Tc ≈ 4.5 |
| `paramagnetic` | Paramagnetic | Thuận từ T = 7.0 |
| `domain_wall` | Domain Wall | Vách miền phẳng chia nửa lập phương |
| `quench` | Thermal Quench | Làm nguội từ T = 7.0 xuống |

Metrics: `Magnetization`, `Energy per Spin`, `Susceptibility`, `Heat Capacity`, `Steps`.

### `sandpile` — Abelian Sandpile
| Preset ID | Tên | Minh họa |
|---|---|---|
| `central_point` | Central Point | Thả hạt tại tâm |
| `random_rain` | Random Rain | Mưa hạt ngẫu nhiên |
| `two_sources` | Two Sources | Hai nguồn thả hạt |
| `inverted_hole` | Inverted Hole | Hố âm đảo dấu cát |
| `avalanche` | Avalanche | Sạt lở do thêm nhiễu |

Metrics: `Source`, `Grains Added`, `Total Topples`, `Last Avalanche`, `Mean Avalanche`, `Lost to Sink`.

### `percolation` — Percolation & Clusters
| Preset ID | Tên | Minh họa |
|---|---|---|
| `random_site` | Random Site | Ngẫu nhiên lấp đầy tại p_c ≈ 0.5927 |
| `spanning` | Spanning Cluster | Cụm xuyên khung tại p = 0.68 |
| `threshold` | Near Threshold | Lân cận ngưỡng thấm |
| `invasion` | Invasion Growth | Xâm lấn từng bước |
| `lattice` | Lattice Clusters | Thấm liên kết (bond) tại p = 0.5 |

Metrics: `Occupied Fraction`, `Cluster Count`, `Largest Cluster`, `Spanning`, `Order Parameter`, `Steps`.

### `hard_disks` — Hard-Disk Molecular Dynamics
| Preset ID | Tên | Minh họa |
|---|---|---|
| `gas_equilibrium` | Gas Equilibrium | Khí đĩa cứng cân bằng nhiệt |
| `heating` | Heating | Tăng nhiệt độ T = 2.8 |
| `cooling` | Cooling | Hạ nhiệt độ T = 0.35 |
| `piston` | Piston Compression | Pittông dao động nén khí |
| `lorentz` | Lorentz Gas | Khí Lorentz với tâm tán xạ cố định |

Metrics: `Temperature`, `Kinetic Energy`, `Pressure`, `Collisions`, `Mean Speed`.

### `brownian` — Brownian Motion & Langevin
| Preset ID | Tên | Minh họa |
|---|---|---|
| `free_diffusion` | Free Diffusion | Khuếch tán tự do, MSD tuyến tính |
| `optical_trap` | Optical Trap | Bẫy quang điều hòa |
| `drift_flow` | Drift Flow | Dòng trôi theo phương x |
| `active_matter` | Active Matter | Hạt tự đẩy chủ động |
| `colloid_mix` | Colloid Mix | Hỗn hợp keo khuếch tán và tự đẩy |

Metrics: `MSD`, `Diffusion D`, `Mean speed`, `Trap energy`, `Steps`.

### `molecular_dynamics` — Lennard-Jones Molecular Dynamics
| Preset ID | Tên | Minh họa |
|---|---|---|
| `gas` | Gas | Pha khí mật độ thấp |
| `liquid` | Liquid | Pha lỏng cân bằng |
| `crystal` | Crystal | Mạng tinh thể nhiệt độ thấp |
| `coexistence` | Coexistence | Đồng tồn tại lỏng–khí |
| `cluster_collapse` | Cluster Collapse | Cụm hạt co lại dưới lực hút |

Metrics: `Temperature`, `Potential Energy`, `Kinetic Energy`, `Total Energy`, `Pressure`, `Steps`.

### `phonon_lattice` — 2D Phonon Lattice
| Preset ID | Tên | Minh họa |
|---|---|---|
| `acoustic_mode` | Acoustic Mode | Mode âm học (nút k = 0) |
| `optical_mode` | Optical Mode | Mode quang học lệch pha |
| `wavepacket` | Wavepacket | Gói sóng lan truyền |
| `defect` | Defect Mode | Mode khu trú quanh khuyết tật |
| `thermal_vibrations` | Thermal Vibrations | Dao động nhiệt ngẫu nhiên |

Metrics: `Mode Frequency`, `Max Displacement`, `Kinetic Energy`, `Potential Energy`, `Steps`.

## 5. Mẫu hình, hệ phức hợp và cộng hưởng ngẫu nhiên

### `cahn_hilliard` — Cahn-Hilliard Phase Separation
| Preset ID | Tên | Minh họa |
|---|---|---|
| `spinodal` | Spinodal Decomposition | Phân hủy spinodal đối xứng |
| `droplets` | Droplets | Tách pha thành giọt |
| `bicontinuous` | Bicontinuous | Cấu trúc hai pha liên tục |
| `coarsening` | Coarsening | Thô hóa miền theo thời gian |
| `wetting` | Wetting Film | Màng thấm ướt thành |

Metrics: `Free Energy`, `Interface Length`, `Mean Composition`, `Domain Count`, `Steps`.

### `crystal_growth` — Dendritic Crystal Growth
| Preset ID | Tên | Minh họa |
|---|---|---|
| `snowflake` | Snowflake | Hoa tuyết đối xứng 6 nhánh |
| `dendrite` | Dendrite | Nhánh đuôi gai đối xứng 4 |
| `hoarfrost` | Hoarfrost | Sương muối đối xứng 6 |
| `sea_ice` | Sea Ice | Tinh thể băng biển đẳng hướng |
| `coral` | Coral Crystal | Tinh thể dạng san hô 4 nhánh |

Metrics: `Crystal Fraction`, `Radius`, `Branches / Tips`, `Mean Symmetry`, `Steps`.

### `hopfield` — Hopfield Network Memory
| Preset ID | Tên | Minh họa |
|---|---|---|
| `letter_A` | Recall Letter A | Nhớ lại chữ A từ mẫu nhiễu nhẹ |
| `letter_X` | Recall Letter X | Nhớ lại chữ X |
| `noisy_recall` | Noisy Recall | Khôi phục với nhiễu đầu vào 35% |
| `crosstalk` | Crosstalk | 8 mẫu lưu gây nhiễu chéo |
| `energy_descent` | Energy Descent | Hạ năng lượng về mẫu T |

Metrics: `Overlap`, `Recall Accuracy`, `Energy`, `Steps`.

### `stochastic_resonance` — Stochastic Resonance
| Preset ID | Tên | Minh họa |
|---|---|---|
| `stochastic_resonance` | Stochastic Resonance | Cộng hưởng ngẫu nhiên trong giếng đôi |
| `bistable_switch` | Bistable Switch | Chuyển trạng thái hai giếng |
| `periodic_escapes` | Periodic Escapes | Thoát giếng tuần hoàn |
| `kramers_escape` | Kramers Escape | Thoát Kramers nhiệt kích hoạt |
| `synchronization` | Synchronization | Đồng bộ nhảy giếng theo kích thích |

Metrics: `Switching Rate`, `Mean Position`, `Synchronization`, `Energy`, `Steps`.
