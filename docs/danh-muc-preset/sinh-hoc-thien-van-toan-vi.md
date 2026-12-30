# Danh mục Preset — Sinh học, Thiên văn, Hóa học & Fractal (Aether)

Tài liệu tổng hợp toàn bộ preset ID, tên hiển thị, ý nghĩa minh họa ngắn và các chỉ số (metrics) chính của 31 mô phỏng thuộc nhóm sinh học, tiến hóa, hệ phức hợp, phản ứng – khuếch tán, thiên văn – hấp dẫn – tương đối và fractal/3D/địa chất. Dữ liệu đối chiếu trực tiếp từ mã nguồn `crates/aether-core/src/sims/`.

## 1. Sinh học, Sinh thái, Thần kinh & Hệ phức hợp

| Mô phỏng (ID) | Tên hiển thị | Danh mục | Preset IDs | Chỉ số chính (Metrics) |
|---|---|---|---|---|
| `slime_mold` | Slime Mold (Physarum polycephalum) | Biology | `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation` | Mode, Trail Mass, Food Reached, Active Veins, Path Length, Mean Flow, Flow Reversal, Sync Order, Habituation, Anticipation, Steps |
| `physarum` | Physarum Slime Mold | Emergence | `network`, `aggregation`, `maze`, `swirl`, `two_blobs` | Agents, Total Trail Mass, Mean Speed, Heading Entropy, Steps |
| `boids` | Boids Flocking | Emergence | `murmuration`, `vortex`, `predator`, `split`, `swarm` | Boids, Order φ, Mean Speed, Avg Neighbors, Boundary |
| `turing` | Turing Patterns (Morphogenesis) | Biology | `spots`, `stripes`, `labyrinth`, `holes`, `self_rep` | Pattern Contrast, Activator Mass, Dominant Wavelength, Steps |
| `epidemic` | Spatial Epidemic SIR | Complex Systems | `covid_wave`, `fast_flu`, `high_vaccination`, `superspreader`, `second_wave` | S, I, R, V, R0, Reff, Peak, Herd immunity, Steps |
| `wildfire` | Wildfire Spread CA | Complex Systems | `forest_fire`, `wind_driven`, `firebreak`, `crown_fire`, `island_volcano` | Burning Cells, Burned Fraction, Perimeter, Peak Intensity, Steps |
| `celauto` | Cellular Automata Zoo | Complex Systems | `glider_gun`, `pulsar`, `soup`, `diode`, `ether` | Live Cells, Generation, Rule, Activity, Entropy |
| `lenia` | Lenia Continuous Automata | Patterns | `orbium`, `glider`, `multi_orbium`, `rings`, `bubbles`, `maze` | Biomass, Max Value, Active, Entropy, Center of Mass, Kernel R, Steps |
| `lotka_volterra` | Lotka–Volterra Predator–Prey | Complex Systems | `classic`, `stable`, `damped`, `outbreak`, `harvest` | Prey, Predators, Mean Prey (window), Mean Predators (window), Steps |
| `izhikevich_network` | Izhikevich Spiking Network | Neuroscience | `tonic_spiking`, `synchronized_burst`, `asynchronous`, `chattering`, `fast_spiking` | Firing Rate, Sync Index, Mean Voltage, Steps |
| `fitzhugh_nagumo` | FitzHugh–Nagumo Excitable Medium | Neuroscience | `traveling_pulse`, `spiral_wave`, `periodic`, `quiescent`, `depressed` | Excited Fraction, Mean Recovery, Steps |
| `traffic` | Traffic Flow CA | Complex Systems | `free_flow`, `critical_density`, `traffic_jam`, `autonomous_mix`, `phantom_jam` | Average Speed, Flow, Jam Fraction, Density, Steps |
| `kuramoto` | Kuramoto Synchronization | Emergence | `desync`, `critical`, `sync`, `traveling`, `chimera` | Order Parameter r, Mean Phase ψ, Phase Spread, Oscillators, Steps |

### Chi tiết Preset — Nhóm 1

| Mô phỏng | Preset ID — Tên | Ý nghĩa minh họa | Preset ID — Tên | Ý nghĩa minh họa |
|---|---|---|---|---|
| `slime_mold` | `foraging_network` — Foraging Network | Mạng kiếm ăn PTS đa tác tử với 3 cụm thức ăn và tăng cường đường mòn | `chemotaxis` — Chemotaxis & Aversion | Kiếm ăn có rào cản hóa học đẩy lùi (repellent) ở giữa bản đồ |
| `slime_mold` | `maze` — Maze Shortest Path | Mạng dẫn truyền thích nghi Tero–Nakagaki tự tìm đường ngắn nhất qua mê cung | `shuttle` — Shuttle Streaming | Dòng chảy nhu động tuần hoàn (shuttle) + đồng bộ pha Kuramoto trên lưới |
| `slime_mold` | `habituation` — Habituation & Memory | Quen dần với vùng gây khó chịu có phục hồi và dự báo chu kỳ kích thích | — | — |
| `physarum` | `network` — Network | 4 cụm mồi ngẫu nhiên hình thành mạng nấm nhầy trên vòng xuyến | `aggregation` — Aggregation | Tác tử gom về một khối trung tâm tạo cụm dày đặc |
| `physarum` | `maze` — Maze Solver | Hai cụm thức ăn hai bên sinh mạng nối tắt tối ưu | `swirl` — Swirl | Khởi tạo vòng tròn quay cùng chiều tạo xoáy mượt |
| `physarum` | `two_blobs` — Two Blobs | Hai cụm tách biệt cùng tiến hóa và cạnh tranh đường mòn | — | — |
| `boids` | `murmuration` — Murmuration | Đàn chim cân bằng tách–thẳng hàng–liên kết tiêu chuẩn | `vortex` — Vortex | Bầy đàn khởi tạo vòng quay đồng tâm tạo xoáy ổn định |
| `boids` | `predator` — Predator / Attractor | Điểm hút/đẩy tương tác ở giữa làm đàn bị dồn hoặc tản | `split` — Split Flock | Hai nửa đàn xuất phát ngược chiều va chạm và tách nhánh |
| `boids` | `swarm` — Tight Swarm | Cohesion cao, tầm nhìn ngắn tạo bầy đặc quánh | — | — |
| `turing` | `spots` — Spots | Chấm Turing đối xứng từ nhiễu nhỏ quanh trạng thái đồng nhất | `stripes` — Stripes | Dải ngang song song nhờ nhiễu dị hướng ban đầu |
| `turing` | `labyrinth` — Labyrinth | Họa tiết mê lộ uốn lượn nhờ khuếch tán ức chế mạnh | `holes` — Inverted Holes | Nền activator cao với đỉnh ức chế thưa tạo lỗ đảo nghịch |
| `turing` | `self_rep` — Self-Replication | Mầm activator thưa phân nhánh và tự nhân bản | — | — |
| `epidemic` | `covid_wave` — COVID-like Wave | Làn sóng SIR/SEIR cơ bản lan rộng rồi suy giảm | `fast_flu` — Fast Flu | Lây nhanh, hồi phục ngắn (8 bước), di chuyển cao |
| `epidemic` | `high_vaccination` — High Vaccination | Tiêm chủng 70% làm giảm mạnh đỉnh dịch | `superspreader` — Superspreader Hub | Nhiều ca nhiễm ban đầu và di chuyển cao tạo siêu lây lan |
| `epidemic` | `second_wave` — Second Wave / Reinfection | Bật tái nhiễm tạo làn sóng thứ hai sau đợt đầu | — | — |
| `wildfire` | `forest_fire` — Forest Fire | Cháy rừng chuẩn với gió 45°, độ ẩm 0.25, nhiên liệu 0.65 | `wind_driven` — Wind-Driven | Gió mạnh 24 m/s thổi ngọn lửa và tàn lửa sang phải |
| `wildfire` | `firebreak` — Firebreak Containment | Dải nước cách ly giữa bản đồ chặn đứng đám cháy | `crown_fire` — Crown Fire | Khô hạn, nhiên liệu dày, dốc cao tạo cháy lan dữ dội |
| `wildfire` | `island_volcano` — Island Volcano | Đảo nhiên liệu giữa biển nước, phun cháy từ đỉnh giữa đảo | — | — |
| `celauto` | `glider_gun` — Gosper Glider Gun | Súng phóng glider nổi tiếng của Conway Life | `pulsar` — Pulsar | Dao động tuần hoàn đối xứng bậc 3 của Life |
| `celauto` | `soup` — Random Soup | Môi trường sống ngẫu nhiên theo mật độ hiện tại | `diode` — Wireworld Diode | Cổng diode dẫn tín hiệu một chiều trong Wireworld |
| `celauto` | `ether` — Rule 110 Ether | Nền tuần hoàn Ether của Rule 110 lan lên trên | — | — |
| `lenia` | `orbium` — Orbium | Sinh vật tự hành kinh điển của Lenia (μ=0.10, σ=0.035, R=13) | `glider` — Glider | Mô hình glider bơi ổn định qua vòng xuyến |
| `lenia` | `multi_orbium` — Multi-Orbium | Năm Orbium tương tác chéo trên lưới | `rings` — Rings | Các vòng đồng tâm phát triển dạng sóng |
| `lenia` | `bubbles` — Bubbles | 14 bong bóng tròn ngẫu nhiên tự tổ chức | `maze` — Maze | Các dải kẻ sọc tạo thành mê lộ sống |
| `lotka_volterra` | `classic` — Classic Cycles | Quỹ đạo tuần hoàn đóng bảo toàn tích phân H | `stable` — Stable Equilibrium | Điểm cân bằng (x*=γ/δ, y*=α/β) gần như đứng yên |
| `lotka_volterra` | `damped` — Damped Spiral | Thêm số hạng giảm chấn 0.08x làm xoắn ốc tắt dần | `outbreak` — Prey Outbreak | Con mồi bùng nổ ban đầu với hiệu ứng Allee nhẹ |
| `lotka_volterra` | `harvest` — Harvesting | Khai thác cố định 0.55 đẩy hệ lệch cân bằng | — | — |
| `izhikevich_network` | `tonic_spiking` — Tonic Spiking | Mạng 100 nơ-ron RS/LTS phóng xung đều đặn | `synchronized_burst` — Synchronized Burst | Tế bào IB/LTS ghép nối mạnh tạo bùng phát đồng bộ |
| `izhikevich_network` | `asynchronous` — Asynchronous | Nhiễu cao, ghép nối yếu tạo phóng xung bất đồng bộ | `chattering` — Chattering | Tế bào CH phát chuỗi xung thưa trung gian |
| `izhikevich_network` | `fast_spiking` — Fast Spiking | Tế bào FS phóng xung tần số cao liên tục | — | — |
| `fitzhugh_nagumo` | `traveling_pulse` — Traveling Action Potential | Xung điện thế hoạt động lan từ biên qua mô 96×96 | `spiral_wave` — Spiral Wave | Sóng xoắn ốc kích thích lan mãi trong môi trường tái cực |
| `fitzhugh_nagumo` | `periodic` — Periodic Oscillation | Kích thích hình sin tuần hoàn trên toàn mô | `quiescent` — Quiescent | Mô tĩnh lặng, dùng chuột kích thích cục bộ để phát xung |
| `fitzhugh_nagumo` | `depressed` — Depressed / Refractory | Trạng thái ức chế sâu (v=-1.2, w=0.6) khó kích hoạt | — | — |
| `traffic` | `free_flow` — Free Flow | Mật độ 6% xe chạy gần tốc độ tối đa | `critical_density` — Critical Density | Mật độ 32% sát ngưỡng chuyển pha dòng tự do → tắc |
| `traffic` | `traffic_jam` — Traffic Jam | Mật độ 68% hình thành tắc nghẽn lan ngược | `autonomous_mix` — Autonomous Mix | 65% xe tự lái giảm xác suất phanh còn 30% |
| `traffic` | `phantom_jam` — Phantom Jam | Một xe sự cố đứng yên sinh kẹt xe ma không rõ nguyên nhân | — | — |
| `kuramoto` | `desync` — Desynchronized | Ghép nối yếu K=0.2, tần số phân tán rộng → r thấp | `critical` — Critical Transition | K=2.0 quanh ngưỡng chuyển pha đồng bộ |
| `kuramoto` | `sync` — Synchronized | K=8.0 mạnh làm toàn bộ dao động cùng pha | `traveling` — Traveling Wave | Topology vòng với pha xếp tuyến tính tạo sóng chạy |
| `kuramoto` | `chimera` — Chimera-like | Nửa vòng đồng bộ, nửa còn lại trôi pha (trạng thái chimera) | — | — |

## 2. Hóa học, Phản ứng – Khuếch tán & Mẫu hình

| Mô phỏng (ID) | Tên hiển thị | Danh mục | Preset IDs | Chỉ số chính (Metrics) |
|---|---|---|---|---|
| `reaction` | Reaction-Diffusion | Patterns | `spiral`, `scroll_pair`, `coral`, `mitosis`, `maze`, `spots`, `solitons` | Model, V mass, Peak V, Coverage, Feed F, Kill k, Steps |
| `bz_reaction` | Belousov–Zhabotinsky Reaction | Chemistry | `spiral_wave`, `target_waves`, `turbulence`, `broken_wave`, `pacemaker` | Excited Fraction, Mean Inhibitor, Wave Speed, Steps |
| `phyllotaxis` | Phyllotaxis Golden Angle | Patterns | `sunflower`, `fibonacci`, `vortex_flower`, `cactus`, `alternate_spiral` | Divergence Angle, Golden Error, Particle Count, Radius, Steps |

### Chi tiết Preset — Nhóm 2

| Mô phỏng | Preset ID — Tên | Ý nghĩa minh họa | Preset ID — Tên | Ý nghĩa minh họa |
|---|---|---|---|---|
| `reaction` | `spiral` — Spiral Wave | Sóng xoắn ốc FitzHugh-Nagumo trong môi trường kích thích | `scroll_pair` — Scroll Pair | Cặp cuộn sóng xoắn Barkley ngược chiều tạo sóng cuộn kép |
| `reaction` | `coral` — Coral | Gray-Scott (F=0.0545, k=0.062) mọc cành san hô | `mitosis` — Mitosis | GS (F=0.0367, k=0.0649) tách đôi giọt tế bào liên tục |
| `reaction` | `maze` — Maze | GS (F=0.029, k=0.057) tạo vân mê lộ | `spots` — Spots | GS (F=0.03, k=0.062) tạo chấm tròn ổn định |
| `reaction` | `solitons` — Solitons | GS (F=0.014, k=0.045) tạo sóng đơn độc tự bảo toàn | — | — |
| `bz_reaction` | `spiral_wave` — Spiral Wave | Một đầu sóng gãy cuộn thành xoắn ốc Oregonator | `target_waves` — Target Waves | Vùng kích thích tròn phát sóng vòng đồng tâm |
| `bz_reaction` | `turbulence` — Turbulence | Nhiễu ngẫu nhiên toàn lưới sinh hỗn loạn sóng hóa học | `broken_wave` — Broken Wave | Mặt sóng phẳng có hai khe hở sinh cặp xoắn ốc |
| `bz_reaction` | `pacemaker` — Pacemaker | Một điểm kích hoạt đơn lẻ đóng vai trò nút tạo nhịp | — | — |
| `phyllotaxis` | `sunflower` — Sunflower | Góc vàng 137.5°, 400 hạt, lực xoắn nhẹ 0.15 | `fibonacci` — Fibonacci 610 | 610 hạt mật độ cao tạo các chuỗi xoắn Fibonacci rõ |
| `phyllotaxis` | `vortex_flower` — Vortex Flower | Góc 99.5°, xoắn mạnh 0.65 tạo hoa xoáy | `cactus` — Cactus | Góc 136.5°, 260 hạt, tông màu đồng đơn sắc |
| `phyllotaxis` | `alternate_spiral` — Alternate Spiral | Góc bù 222.49° tạo cấu trúc xoắn xen kẽ | — | — |

## 3. Thiên văn, Hấp dẫn & Tương đối

| Mô phỏng (ID) | Tên hiển thị | Danh mục | Preset IDs | Chỉ số chính (Metrics) |
|---|---|---|---|---|
| `nbody` | N-Body Gravity | Gravity | `galaxy_collision`, `solar_system`, `figure_eight`, `binary_planets`, `cluster`, `plummer_cluster`, `galactic_merger`, `three_body_chaos` | Bodies, Kinetic E, Potential E, Total E, Energy Drift, Virial Ratio, COM Drift, Momentum, Steps |
| `orbital3d` | 3D Orbital Mechanics | Gravity | `solar_system_3d`, `binary_stars`, `figure_eight_3d`, `trojan_asteroids`, `inclined_planets` | Bodies, Total Energy, Energy Drift, Camera Yaw, Camera Pitch, Steps |
| `orbital_resonance` | Orbital Resonances (Restricted 3-Body) | Gravity | `kirkwood`, `trojan`, `plutinos`, `inner_belt`, `scattered` | Mean Radius, Resonant Fraction, Escaped Fraction, Steps |
| `spiral_galaxy` | Spiral Galaxy Density Waves | Gravity | `grand_design`, `flocculent`, `barred`, `m51_interaction`, `ring` | Pattern Speed, Arm Contrast, Mean Radius, Energy, Steps |
| `blackhole` | Gravitational Lensing | Gravity | `starfield_lens`, `einstein_ring`, `accretion_disk`, `binary_blackhole`, `extreme_shadow` | Lensing Deflection, Shadow Radius, Disk Flux, Photon Steps |
| `precession` | Orbital Precession | Gravity | `mercury`, `s2_star`, `binary_pulsar`, `eccentric_comet`, `newtonian_control` | Perihelion Advance, Orbital Period, Eccentricity, Energy, Steps |
| `grav_wave` | Gravitational Wave Chirp | Astrophysics | `binary_inspiral`, `chirp`, `ringdown`, `circular_orbit`, `extreme_mass_ratio` | GW Frequency, Strain Amplitude, Chirp Rate, Separation, Steps |
| `relativity` | Special Relativity Doppler | Relativity | `doppler_shift`, `relativistic_jet`, `twin_clock`, `aberration_cone`, `light_cone` | Doppler Factor, Gamma, Time Dilation, Wavefront Count, Steps |

### Chi tiết Preset — Nhóm 3

| Mô phỏng | Preset ID — Tên | Ý nghĩa minh họa | Preset ID — Tên | Ý nghĩa minh họa |
|---|---|---|---|---|
| `nbody` | `galaxy_collision` — Galaxy Collision | Hai đĩa thiên hà 130 bán kính lao vào nhau | `solar_system` — Solar System | Mặt Trời khối lượng 2400 + các hành tinh quỹ đạo gần tròn |
| `nbody` | `figure_eight` — Figure-8 Choreography | Quỹ đạo hình số 8 tuần hoàn của 3 vật khối lượng bằng nhau | `binary_planets` — Binary Star Disk | Hai sao nhị phân 900/700 với đĩa hành tinh bên ngoài |
| `nbody` | `cluster` — Cluster Collapse | Cụm sao phân bố bán kính 230 tự sụp hấp dẫn | `plummer_cluster` — Plummer Cluster | Cụm Plummer bán kính a=80 cân bằng gần virial |
| `nbody` | `galactic_merger` — Galactic Merger | Hai đĩa thiên hà cách 120 va chạm tạo đuôi thủy triều | `three_body_chaos` — Three-Body Chaos | Ba vật khối lượng 120/85/55 chuyển động hỗn loạn |
| `orbital3d` | `solar_system_3d` — Solar System 3D | 8 hành tinh nghiêng nhẹ quanh Mặt Trời trong phối cảnh 3D | `binary_stars` — Binary Stars | Hai sao nhị phân nghiêng 0.5 rad + vành đai quay quanh khối tâm |
| `orbital3d` | `figure_eight_3d` — Figure-8 3D | Đường số 8 ba vật nhúng trong không gian 3D nghiêng | `trojan_asteroids` — L4/L5 Trojan Asteroids | Sao Mộc + cụm tiểu hành tinh bám điểm Lagrange L4/L5 |
| `orbital3d` | `inclined_planets` — Inclined Planets | Nhiều hành tinh có độ nghiêng mặt phẳng quỹ đạo đa dạng | — | — |
| `orbital_resonance` | `kirkwood` — Kirkwood Gaps | Vành tiểu hành tinh r∈[1.6,3.6] bị cộng hưởng quét sạch thành khe | `trojan` — Trojan Clouds | Cụm tiểu hành tinh bám quanh góc L4=60° của hành tinh |
| `orbital_resonance` | `plutinos` — Plutinos (3:2) | Tiểu hành tinh tập trung tại cộng hưởng 3:2 (r≈3.9) | `inner_belt` — Inner Belt | Vành phía trong bán kính 1.4–2.0 |
| `orbital_resonance` | `scattered` — Scattered Disk | Đĩa phân tán rộng 2.0–5.5 bị hành tinh ném ra xa | — | — |
| `spiral_galaxy` | `grand_design` — Grand Design | 2 nhánh xoắn lớn rõ nét (bước 18°, nhiễu 0.35) | `flocculent` — Flocculent | 6 nhánh xoắn ngắn xốp (bước 32°, nhiễu 0.45) |
| `spiral_galaxy` | `barred` — Barred Spiral | Thêm thế thanh trung tâm tạo thiên hà xoắn có thanh | `m51_interaction` — M51 Interaction | Thêm thiên hà vệ tinh tương tác ở (2.2, 1.4) |
| `spiral_galaxy` | `ring` — Ring Galaxy | Thêm thế vòng bán kính 2.1 tạo thiên hà dạng vành | — | — |
| `blackhole` | `starfield_lens` — Starfield Lens | Bẻ cong ánh sao nền + đĩa bồi tụ mờ | `einstein_ring` — Einstein Ring | Khối lượng 1.6, tắt đĩa để làm nổi vành Einstein |
| `blackhole` | `accretion_disk` — Accretion Disk | Đĩa bồi tụ cường độ 1.5, nghiêng 0.35, hiệu ứng Doppler | `binary_blackhole` — Binary Black Hole | Hai lỗ đen lệch nhau tạo thấu kính kép và bóng kép |
| `blackhole` | `extreme_shadow` — Extreme Shadow | Khối lượng 2.2, zoom 1.35, photon ring dày và bóng lớn | — | — |
| `precession` | `mercury` — Mercury | Độ lệch tâm 0.2056, cường độ GR 0.015 mô phỏng Sao Thủy | `s2_star` — S2 Star | Quỹ đạo rất lệch tâm 0.884 quanh lỗ đen |
| `precession` | `binary_pulsar` — Binary Pulsar | e=0.617, khối lượng trung tâm 1.3 mô phỏng pulsar đôi | `eccentric_comet` — Eccentric Comet | Sao chổi lệch tâm 0.8 với bán trục lớn 1.3 |
| `precession` | `newtonian_control` — Newtonian Control | GR=0, e=0.5 làm đối chứng quỹ đạo Newton đóng kín | — | — |
| `grav_wave` | `binary_inspiral` — Binary Inspiral | Hệ đôi 0.6+0.5 thu hẹp quỹ đạo phát sóng hấp dẫn | `chirp` — Chirp | Quỹ đạo gần nhau (a=0.95) tần số quét tăng nhanh |
| `grav_wave` | `ringdown` — Ringdown | Bắt đầu ngay pha tắt dần sau sáp nhập (a=0.32) | `circular_orbit` — Circular Orbit | Quỹ đạo tròn chậm, biên độ strain ổn định |
| `grav_wave` | `extreme_mass_ratio` — Extreme Mass Ratio | Tỉ số khối lượng 1.8 : 0.2 lệch tâm nhẹ | — | — |
| `relativity` | `doppler_shift` — Doppler Shift | Nguồn chuyển động β=0.6 phát sóng tròn lệch tần số | `relativistic_jet` — Relativistic Jet | β=0.92, chế độ bản đồ Doppler dịch mạnh | 
| `relativity` | `twin_clock` — Twin Clock | β=0.8 hiển thị hai đồng hồ phòng thí nghiệm và riêng | `aberration_cone` — Aberration Cone | β=0.75 hiển thị chùm tia hội tụ quang sai |
| `relativity` | `light_cone` — Light Cone | β=0.4 phát dày mặt sóng minh họa nón ánh sáng | — | — |

## 4. Fractal, 3D Raymarch, Chất lưu & Địa chất

| Mô phỏng (ID) | Tên hiển thị | Danh mục | Preset IDs | Chỉ số chính (Metrics) |
|---|---|---|---|---|
| `fractal` | Fractal Explorer | Fractals | `mandelbrot_seashore`, `seahorse_valley`, `julia_spiral`, `burning_ship`, `newton`, `tricorn`, `multibrot_cubic` | Fractal, Max Iter, Zoom, Center, Interior, Mean Escape |
| `mandelbulb` | Mandelbulb Fractal | Fractals | `classic`, `power3`, `detail`, `zoom`, `satellite` | Power, Mean Iterations, Surface Fraction, Steps |
| `raymarch3d` | 3D Raymarched Fractals | Fractals | `mandelbulb`, `mandelbox`, `menger`, `gyroid`, `torusknot` | Shape, Raymarch Steps Avg, Distance, Camera Yaw, Camera Pitch, Steps |
| `vortex` | Point Vortex Dynamics | Fluid | `dipole`, `karman`, `ring`, `turbulence`, `merger` | Total Circulation, Hamiltonian Energy, Momentum, Max Speed, Steps |
| `dla` | Diffusion-Limited Aggregation | Growth | `dla_radial`, `dla_tree`, `eden_growth`, `percolation`, `directed_dla` | Mode, Particles Stuck, Cluster Radius, Fractal Dimension, Active Walkers |
| `falling_sand` | Falling Sand Automaton | Complex Systems | `hourglass`, `waterfall`, `terrarium`, `volcano`, `oil_fire`, `sandbox` | Sand, Water, Fire, Steam, Active Cells, Steps, Mean Fill |
| `erosion` | Hydraulic Terrain Erosion | Geophysics | `alpine_peaks`, `canyon_river`, `volcanic_island`, `sand_dunes`, `badlands` | Total Eroded, Sediment in Transit, Mean Height, Max Height, Roughness Variance, Droplets, Steps |

### Chi tiết Preset — Nhóm 4

| Mô phỏng | Preset ID — Tên | Ý nghĩa minh họa | Preset ID — Tên | Ý nghĩa minh họa |
|---|---|---|---|---|
| `fractal` | `mandelbrot_seashore` — Mandelbrot Seashore | Toàn cảnh bờ biển Mandelbrot kinh điển | `seahorse_valley` — Seahorse Valley | Zoom 25× vào Thung lũng Hải Mã (-0.745, 0.11) |
| `fractal` | `julia_spiral` — Julia Spiral | Tập Julia xoắn với c=-0.7269+0.1889i | `burning_ship` — Burning Ship | Fractal Burning Ship (abs rồi bình phương) |
| `fractal` | `newton` — Newton | Lưu vực hội tụ Newton bậc 3 của z³-1=0 | `tricorn` — Tricorn | Fractal Tricorn (liên hợp phức) |
| `fractal` | `multibrot_cubic` — Multibrot Cubic | Đa thức z³+c tạo đối xứng bậc ba | — | — |
| `mandelbulb` | `classic` — Classic Mandelbulb | Mandelbulb bậc 8 kinh điển (8 vòng lặp, zoom 1.6) | `power3` — Cubic Bulb | Biến thể bậc 3 mềm mại hơn |
| `mandelbulb` | `detail` — High Detail | 12 vòng lặp làm rõ chi tiết bề mặt gồ ghề | `zoom` — Close-Up Zoom | Zoom 3.0 cận cảnh cấu trúc fractal |
| `mandelbulb` | `satellite` — Satellite Bulb | Bậc 9, zoom 2.2 quan sát nhánh vệ tinh | — | — |
| `raymarch3d` | `mandelbulb` — Mandelbulb | Sphere-tracing Mandelbulb bậc 8 kèm bóng mềm và AO | `mandelbox` — Mandelbox | Fractal hộp gấp nếp không gian cổ điển |
| `raymarch3d` | `menger` — Menger Sponge | Bọt biển Menger đệ quy 3 mức | `gyroid` — Gyroid | Bề mặt tối tiểu Gyroid xoay động |
| `raymarch3d` | `torusknot` — Torus Knot | Nút thắt ba lá (p=3) xoay quanh trục | — | — |
| `vortex` | `dipole` — Vortex Dipole | Cặp xoáy đối cực tự dịch chuyển với vận tốc lý thuyết | `karman` — Karman Street | Chuỗi xoáy xen kẽ dấu mô phỏng vệt Kármán |
| `vortex` | `ring` — Ring Collapse | Vòng xoáy cùng dấu co lại do tương tác lẫn nhau | `turbulence` — Random Turbulence | Nhiều xoáy dấu ngẫu nhiên tạo hỗn loạn 2D |
| `vortex` | `merger` — Merger Pair | Hai cặp xoáy trái dấu tiến tới hợp nhất | — | — |
| `dla` | `dla_radial` — DLA Radial | Bước ngẫu nhiên kết dính tỏa tròn (12 walker/khung) | `dla_tree` — DLA Tree | Cành phân nhánh dạng cây hiển thị theo ID nhánh |
| `dla` | `eden_growth` — Eden Growth | Mọc dày đặc từ biên cụm theo mô hình Eden | `percolation` — Percolation | Thấm kín điểm với xác suất kết dính 0.7, tô mật độ |
| `dla` | `directed_dla` — Directed DLA | Walker thiên hướng kéo về tâm tạo mạng mọc thẳng | — | — |
| `falling_sand` | `hourglass` — Hourglass | Đồng hồ cát với hạt cát chảy qua eo hẹp | `waterfall` — Waterfall | Thác nước nhiều tầng đổ xuống bể và vách đá |
| `falling_sand` | `terrarium` — Terrarium | Bể kính có cát, nước, cây mọc, dầu và tường | `volcano` — Volcano | Núi lửa phun dầu–lửa chảy xuống hồ nước hai bên |
| `falling_sand` | `oil_fire` — Oil & Fire | Lớp dầu nổi trên nước bị đốt cháy lan sang cây | `sandbox` — Sandbox | Hộp cát chia ngăn với cát, nước, dầu và cây |
| `erosion` | `alpine_peaks` — Alpine Peaks | Địa hình núi cao fBm 5 octave bị mưa xói mòn | `canyon_river` — Canyon River | Thung lũng sông trung tâm bị dòng nước đào sâu |
| `erosion` | `volcanic_island` — Volcanic Island | Đảo hình nón núi lửa có miệng lõm bị mưa gọt giũa | `sand_dunes` — Sand Dunes | Cồn cát lượng giác với xói mòn chậm, bồi lắng cao |
| `erosion` | `badlands` — Badlands | Cao nguyên bậc thang bị xói mòn mạnh tạo rãnh sâu | — | — |

> Ghi chú: Tên chỉ số in đậm/tiếng Anh giữ nguyên theo chuỗi `metrics()` trong mã nguồn để đối chiếu trực tiếp với giao diện Aether. Các mô phỏng 3D/hình học (`orbital3d`, `blackhole`, `mandelbulb`, `raymarch3d`) và trường lưới (`slime_mold`, `reaction`, `turing`, `lenia`, `erosion`) hỗ trợ tương tác chuột để kéo xoay/pan/zoom hoặc vẽ trực tiếp lên trường.
