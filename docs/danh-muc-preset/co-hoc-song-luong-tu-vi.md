# Danh mục Preset — Cơ học · Sóng · Lượng tử · Vi mô

Tra cứu toàn bộ preset của 32 mô phỏng trong Aether thuộc nhóm cơ học, hỗn loạn, sóng, điện từ, quang học, địa vật lý, từ tính, mẫu tuần hoàn và lượng tử. Preset ID dùng trực tiếp trong `apply_preset`; tên hiển thị lấy nguyên văn từ `PresetSpec`.
Cột **Sim · chỉ số chính** ghi ID mô phỏng, tên `SimMeta`, category và các chỉ số trả về bởi `metrics()` (dấu `*` là `primary_metric`). Mọi preset dưới đây đều tồn tại trong mã nguồn, không có mục suy diễn.

## Hỗn loạn (Chaos)
| Sim · chỉ số chính | Preset ID | Tên | Minh họa |
|---|---|---|---|
| **`pendulum`** — Double Pendulum Chaos · Chaos · Total Energy (J), Energy Drift (%), Max Divergence* (m), Lyapunov λ (s⁻¹), Pendulums, Time (s) | `classic` | Classic Chaotic | Con lắc kép RK4 mặc định (θ₁=2.0, θ₂=2.5, 1 ghost lệch 1e-4), quỹ đạo hỗn loạn tiêu chuẩn. |
| | `near_periodic` | Near-Periodic | Biên độ nhỏ (θ₁=0.28, θ₂=0.34), m₁=1.2, m₂=0.8, l₂=0.85; gần tuần hoàn, ghost bám sát. |
| | `high_energy` | High Energy | θ₁=2.7, θ₂=2.3, ω₁=3.2, ω₂=−2.8, 2 ghost; con lắc quay lộn nhiều vòng. |
| | `sensitivity` | Coupled Pair / Sensitivity | 4 ghost lệch 1e-4, trail 240; đo phân kỳ cặp quỹ đạo gần nhau. |
| | `swarm` | Swarm of 5 | 4 ghost (tổng 5 con lắc) lệch 1e-3, trail 200; đám đông tách nhau theo thời gian. |
| **`magnetic_pendulum`** — Magnetic Pendulum Chaos · Chaos · Speed*, Energy, Nearest Magnet, Distance, Trail, Steps | `three_magnets` | Three Magnets | 3 nam châm tam giác đều (ms=4.0, mr=0.7, damp 0.12, pull 0.35); con lắc hút về một cực. |
| | `fractal_basins` | Fractal Basins | Bật bản đồ lưu vực 24×18 (ms=5.0, damp 0.02, x0=0.05, trail 500); lưu vực phân dạng. |
| | `two_magnets` | Two Magnets | Cấu hình 2 nam châm đối xứng (mr=0.65, damp 0.14, x0=0.12); lưu vực hai cực. |
| | `driven_swirl` | Driven Swirl | Thêm lực tuần hoàn sin(1.8t) (ms=3.5, damp 0.06, ts=1.2, x0=0.3); quỹ đạo xoáy cưỡng bức. |
| | `chaotic_swarm` | Chaotic Swarm | ms=6.0, damp=0.02, x0=0.01, trail 600; quỹ đạo hỗn loạn kéo dài, gần như không tắt. |
| **`billiards`** — Chaotic Billiards · Chaos · Table, Speed \|v\|, Bounces, Wall Hits, Divergence, Lyapunov λ* | `sinai` | Sinai Billiard | Bàn vuông có chướng ngại tròn r=0.18, speed 1.2; billiard Sinai hỗn loạn. |
| | `stadium` | Stadium (Bunimovich) | Sân vận động Bunimovich, speed 1.3; hỗn loạn hoàn toàn, không chướng ngại. |
| | `circular` | Circular (Integrable) | Bàn tròn, speed 1.1; hệ khả tích, tia lân cận không phân kỳ (Lyapunov ≈ 0). |
| | `mushroom` | Mushroom | Bàn nấm, speed 1.2; vùng hỗn loạn kết hợp đảo khả tích. |
| | `lyapunov_pair` | Lyapunov Pair | Sinai speed 1.4, bật Poincaré section; cặp tia lệch 1e-5 để ước lượng Lyapunov. |
| **`lorenz`** — Strange Attractors · Chaos · Attractor, Position, Speed \|v\|, Divergence, Lyapunov λ*, Time | `lorenz_classic` | Lorenz Butterfly | Lorenz mặc định (σ=10, ρ=28, β=8/3), dt 0.004, trail 2200; cánh bướm cổ điển. |
| | `rossler_spiral` | Rössler Spiral | Attractor Rössler, dt 0.008, trail 3000; xoắn ốc Rössler. |
| | `aizawa_bubble` | Aizawa Bubble | Attractor Aizawa, dt 0.006, trail 2600; bong bóng Aizawa. |
| | `thomas_cyclone` | Thomas Cyclone | Attractor Thomas, dt 0.012, trail 2600; xoáy Thomas. |
| | `lorenz_wide` | Lorenz Wide Wing | Lorenz σ=16, ρ=45.92, β=4.0, zoom 0.85, trail 2400; cánh Lorenz mở rộng. |
| **`rossler_attractor`** — Rössler Attractor · Chaos · x, y, z*, Speed, Steps | `classic` | Classic Rössler | a=0.2, b=0.2, c=5.7; dải hỗn loạn Rössler tiêu chuẩn. |
| | `period_doubling` | Period Doubling | c=4.0; chu kỳ đôi trước ngưỡng hỗn loạn. |
| | `funnel` | Funnel Chaos | c=14.0, b=0.1; phễu hỗn loạn mở rộng. |
| | `möbius` | Möbius Band | c=4.0, b=0.1; dải Möbius tuần hoàn. |
| | `sparse` | Sparse Chaos | c=6.5; hỗn loạn thưa với chu kỳ lặp dài hơn. |
| **`chua_circuit`** — Chua's Circuit · Chaos · x*, y, z, Speed, Steps | `double_scroll` | Double Scroll | α=15.6, β=28, m0=−1.143, m1=−0.714; cuộn kép Chua cổ điển. |
| | `single_scroll` | Single Scroll | α=10.5, β=14.87, m0=−1.27, m1=−0.68; cuộn đơn. |
| | `periodic` | Periodic Orbit | α=12, β=20, m0=−1, m1=−0.5, state (0.87, −2.28, −16.42); quỹ đạo tuần hoàn. |
| | `funnel` | Funnel | α=15.6, β=36; phễu xoắn ốc. |
| | `chaos_2` | Alternate Chaos | α=14, β=24, m0=−1.2, m1=−0.6; chế độ hỗn loạn thay thế. |
| **`chaos_map`** — Chaos Maps & Bifurcation · Chaos · Map, r/a/K, Lyapunov λ*, Orbit Mean, Regime, Points Plotted | `logistic_bifurcation` | Logistic Bifurcation | Logistic r=3.7, view bifurcation; biểu đồ phân nhánh logistic. |
| | `period_doubling` | Period Doubling | Logistic r=3.2, view cobweb; bước nhân đôi chu kỳ. |
| | `chaos_windows` | Chaos & Windows | Logistic r=3.9, view Lyapunov, 240 vòng; đường Lyapunov và cửa sổ tuần hoàn. |
| | `henon_attractor` | Hénon Attractor | Hénon r=1.4, x0=0.1, view cobweb; dãy Hénon hai chiều. |
| | `cobweb_plot` | Cobweb Plot | Logistic r=3.8, x0=0.2, view cobweb; quỹ đạo cobweb hỗn loạn. |
## Cơ học, Thống kê & Hấp dẫn
| Sim · chỉ số chính | Preset ID | Tên | Minh họa |
|---|---|---|---|
| **`double_pendulum`** — Double Pendulum Chaos · Mechanics · Energy*, Max Angle, Tip Speed, Lyapunov Estimate, Steps | `chaotic` | Chaotic | θ₁=120°, θ₂=0; chế độ hỗn loạn tiêu chuẩn (mặc định). |
| | `periodic_small` | Small Oscillation | θ₁=0.25 rad, θ₂=−0.1 rad; dao động nhỏ gần điều hòa. |
| | `flip` | Full Flip | θ₁=2.8, θ₂=0.2; con lắc lộn vòng qua đỉnh. |
| | `high_energy` | High Energy | θ₁=3.05, θ₂=0.05; quay nhanh với năng lượng cao. |
| | `near_separatrix` | Near Separatrix | θ₁=2.4, θ₂=−0.2; sát đường phân giới, chuyển động rất nhạy. |
| **`coupled_pendulums`** — Coupled Pendulum Chain · Mechanics · Total Energy*, Max Angle, Mean Angle, Steps | `fundamental` | Fundamental Mode | Biên độ sin(πi/(n−1)); mode chuẩn cơ bản, cả chuỗi đồng pha. |
| | `second` | Second Mode | Biên độ sin(2πi/(n−1)); mode bậc hai có một nút giữa. |
| | `beat` | Energy Beat | Nửa đầu chuỗi lệch biên độ; năng lượng truyền qua lại (beating). |
| | `localized` | Localized Wavepacket | Gói Gauss quanh n/4; wavepacket tán sắc lan dọc chuỗi lò xo. |
| | `random` | Random Phases | Biên độ ngẫu nhiên theo seed; nhiễu loạn ban đầu phân tán. |
| **`cloth`** — Mass-Spring Cloth · Mechanics · Nodes, Springs, Broken Springs, Kinetic E*, Max Speed, Strain Ratio, Center of Mass, Mean Depth, Wind, Pressure | `hanging_curtain` | Hanging Curtain | 16×14, ghim 2 góc trên, g=9.81, stiffness 0.60; rèm treo tĩnh. |
| | `flag_in_wind` | Flag in Wind | 20×12, ghim cạnh trái, gió 9, g=6; cờ bay trong gió. |
| | `pinned_grid` | Pinned Grid | 16×12, ghim 4 góc, gió 2.5; lưới căng dưới gió nhẹ. |
| | `low_gravity` | Low Gravity | 14×12, ghim 2 góc trên, g=1.6, gió 1.5; rèm rơi chậm. |
| | `stiff_sheet` | Stiff Sheet | 18×14, ghim cả cạnh trên, stiffness 0.95, tear 2.2, 10 vòng lặp; tấm cứng dễ rách. |
| | `flag_in_storm` | Flag in Storm | 20×12, ghim cạnh trái, gió 15, turbulence 1.5, tear 1.6; cờ bão có thể đứt. |
| | `balloon_inflate` | Balloon Inflate | 18×14, không ghim, pressure 1.6, g=0.4; vải phồng như bóng. |
| | `curtain_drop` | Curtain Drop | 18×14, không ghim, g=12, floor collision; rèm rơi xuống sàn. |
| | `net_catch` | Net Catch | 20×14, ghim 4 góc, stiffness 0.85, tear 3.2, floor; lưới hứng. |
| | `torn_strip` | Torn Strip | 10×22, ghim cạnh trên, tear 0.35, gió 5; dải vải xé thành mảnh. |
| **`elastic_beam`** — Elastic Beam Buckling · Mechanics · Max Deflection*, End Shortening, Max Curvature, Energy, Mode, Steps | `cantilever_sag` | Cantilever Sag | 36 nút, stiffness 2.5, g=500, damp 0.04; dầm công xôn võng dưới trọng lực. |
| | `buckling_column` | Buckling Column | stiffness 2.0, compression 0.35, g=0; oằn Euler dưới nén dọc trục. |
| | `bridge_span` | Bridge Span | stiffness 3.0, g=700, damp 0.05; nhịp cầu võng giữa hai gối. |
| | `driven_oscillator` | Driven Oscillator | drive_amp 18, drive_freq 1.2, g=200; dao động cưỡng bức từ đầu dầm. |
| | `snap_arch` | Snap Arch | stiffness 1.6, g=400, damp 0.03; vòm bật qua (snap-through). |
| **`rigid_body`** — Rigid Body Dynamics · Mechanics · \|ω\|, Rotational energy*, Angular momentum L, Quat norm error, Steps | `dzhanibekov` | Dzhanibekov Flip | I=[1.0, 2.5, 3.5], ω=(0.25, 3.0, 0.05); lật trục quán tính trung gian. |
| | `stable_spin` | Stable Spin | I=[1, 2, 3], ω=(0, 0, 4); quay ổn định quanh trục chính lớn nhất. |
| | `tumbling_box` | Tumbling Box | I=[1.2, 2.4, 3.8], ω=(1.5, 2.0, 0.8), damp 0.02; hộp lộn nhào. |
| | `asymmetric_top` | Asymmetric Top | I=[1.5, 3.0, 2.2], ω=(0.4, 1.2, 3.5), damp 0.01; con quay không đối xứng. |
| | `precessing_gyro` | Precessing Gyro | I=[1, 2, 1.2], ω=(0, 0, 5), gravity_torque 1.5; tiến động dưới mô-men trọng lực. |
| **`fpu_chain`** — FPU Nonlinear Chain · Mechanics · Total Energy, Kinetic/Potential Energy, Energy Drift, Recurrence*, Mode Energy Spread, Max Displacement, Steps | `alpha_chain` | Alpha FPU | 128 khối lượng, α=0.25, β=0, mode sin; bất tuyến tính bậc hai. |
| | `beta_chain` | Beta FPU | α=0, β=0.3, mode sin; bất tuyến tính bậc bốn. |
| | `localized_packet` | Localized Wavepacket | α=0.25, β=0.05, gói Gauss giữa chuỗi; gói khu trú lan truyền. |
| | `thermal` | Thermalized Bath | α=0.25, β=0.1, q và v ngẫu nhiên Gauss; trạng thái nhiệt hóa. |
| | `recurrence` | Fermi Recurrence | α=0.25, β=0.15, mode sin nhỏ; năng lượng gần như quay lại trạng thái đầu. |
| **`galton`** — Galton Board & Monte Carlo · Statistical · Galton: Balls Landed, Mean Bin*, Std Dev, Max Bin, Chi² Error; Pi: Pi Estimate*, Abs Error, Points Inside/Total; Walk: Walkers, Total Steps, Mean Radius* | `fair` | Fair Galton | 10 hàng, 6 bóng/frame, bias 0.5, hiện đường chuẩn; bảng cân bằng, xấp xỉ nhị thức. |
| | `biased` | Biased Board | Bias phải 0.68, 10 hàng; phân bố lệch phải. |
| | `wide` | Wide Board | 16 hàng, 12 bóng/frame, speed 1.5; bảng rộng nhiều hàng. |
| | `gaussian` | Gaussian Fit | 14 hàng, 10 bóng/frame; đối chiếu histogram với đường Gauss. |
| | `monte_carlo_pi` | Monte Carlo Pi | Chuyển sang mode Monte Carlo Pi; ước lượng π từ điểm ngẫu nhiên. |
| **`three_body`** — Three-Body Problem · Gravity · Energy*, Momentum, Min Distance, Steps | `figure_eight` | Figure-Eight Choreography | Nghiệm tuần hoàn hình số 8 (Chenciner–Montgomery) cho 3 khối lượng bằng nhau. |
| | `lagrange` | Lagrange Triangle | 3 khối lượng tại đỉnh tam giác đều xoay quanh khối tâm. |
| | `chaotic` | Chaotic Scattering | Vị trí/vận tốc bất đối xứng; tán xạ hỗn loạn với va chạm gần. |
| | `hierarchical` | Hierarchical Binary | Cặp đôi gần nhau cộng khối thứ ba xa; cấu hình phân cấp. |
| | `burrau` | Pythagorean Problem | Khối lượng 3:4:5 tại tam giác vuông 3-4-5; bài toán Burrau hỗn loạn. |
## Sóng, Điện từ & Quang học
| Sim · chỉ số chính | Preset ID | Tên | Minh họa |
|---|---|---|---|
| **`wave`** — Wave Interference · Waves · Frequency, Wavelength, Peak \|u\|, Wave Energy*, Obstacle Cells, Steps | `double_slit` | Double Slit | 2 nguồn, vách khe đôi, biên hấp thụ; giao thoa Young. |
| | `ripple_tank` | Ripple Tank | 1 nguồn, không vách, biên phản xạ; gợn sóng mặt nước. |
| | `standing_modes` | Standing Modes | Không nguồn, biên phản xạ, damping 0.02; sóng dừng cộng hưởng. |
| | `corner_reflection` | Corner Reflection | Không nguồn, biên phản xạ; sóng dội nhiều lần trong góc. |
| | `sonic_boom` | Sonic Boom | Nguồn mặt phẳng nhanh (c=230, f=2.2), biên hấp thụ; nón Mach. |
| **`soliton`** — KdV Solitons · Waves · Max Amplitude*, L2 Norm, Mass, Peaks, Steps | `two_soliton` | Two-Soliton Collision | A₁=1.4, A₂=0.7; hai soliton va chạm đàn hồi và giữ nguyên hình dạng. |
| | `single_soliton` | Single Soliton | A₁=1.2, A₂=0; một soliton sech² lan không tán sắc. |
| | `soliton_train` | Soliton Train | 5 soliton biên độ giảm dần [a, 0.82a, 0.68a, 0.55a, 0.42a]; chúng tách dần theo vận tốc. |
| | `kdv_turbulence` | KdV Turbulence | Chồng chập 10 mode Fourier ngẫu nhiên pha; khí soliton/rối KdV. |
| | `wave_breaking` | Wave Breaking | Bậc thềm tanh + gồ lồi sech²; sóng vỡ tách thành soliton. |
| **`sine_gordon`** — Sine-Gordon Solitons · Waves · Max Amplitude, Soliton Energy*, Kink Count, Speed, Steps | `kink_antikink` | Kink-Antikink Collision | Kink và antikink v=0.4; va chạm, hút rồi nhả bức xạ phonon. |
| | `breather` | Breather Oscillation | Biên dạng sech với v=0; breather dao động khu trú. |
| | `kink_collision` | Kink-Kink Collision | Hai kink ngược hướng v=±0.45; va chạm đàn hồi. |
| | `phonon_packet` | Phonon Wave Packet | Gói Gauss điều biến sóng mang k₀, v=0.3; gói phonon lan truyền. |
| | `sine_gordon_chain` | Sine-Gordon Chain | 4 kink/antikink xen kẽ, v=0.35; chuỗi kink tuần hoàn trên vòng. |
| **`chladni`** — Chladni Plate Modes · Acoustics · Mode, Frequency, Nodal Fraction, Sand Concentration, Plate Energy* | `rectangular` | Rectangular Modes | Tấm chữ nhật (m,n)=(3,4), f=1.2 Hz; hoa văn Chladni chữ nhật. |
| | `square` | Square Symmetry | Tấm vuông (4,4), f=1.6 Hz; đối xứng bốn cạnh. |
| | `circular` | Circular Plate | Tấm tròn (3,4), f=1.4 Hz; mode kiểu Bessel. |
| | `superposition` | Superposition | (3,5), chồng chập 55%, f=1.8 Hz; hoa văn phức hợp. |
| | `high_freq` | High-Frequency Sand | (7,9), f=3.2 Hz, 5000 hạt cát; mode tần số cao, nhiều nút. |
| **`ocean_wave`** — Nonlinear Ocean Waves · Fluid · Wave Height, Steepness, Wave Energy*, Period, Steps | `swell` | Swell | H=0.7 m, λ=48 m, gió 5 m/s; sóng lừng đều. |
| | `storm_sea` | Storm Sea | H=1.8 m, λ=22 m, gió 24 m/s, spectrum 0.9; biển bão dâng cao. |
| | `rogue_wave` | Rogue Wave | H=2.6 m, λ=36 m, gió 14 m/s; sóng dữ khu trú. |
| | `capillary_ripples` | Capillary Ripples | H=0.15 m, λ=5 m, capillary 0.15; gợn mao dẫn. |
| | `ship_wake` | Ship Wake | H=0.9 m, λ=14 m, thêm xung kích tàu; sóng đuôi tàu. |
| **`em_wave`** — 1D Maxwell EM Waves · Electromagnetism · E Energy, B Energy, Total Energy*, Reflection, Transmission, Steps | `vacuum_pulse` | Vacuum Pulse | n=1, slab 0, damp 0.0002; xung EM lan trong chân không. |
| | `dielectric_slab` | Dielectric Slab | n=2, slab 60; phản xạ và truyền qua tấm điện môi. |
| | `fabry_perot` | Fabry-Perot Cavity | n=2.5, slab 90, nguồn liên tục; cộng hưởng khoang Fabry–Pérot. |
| | `standing_wave` | Standing Wave | n=1, nguồn liên tục, biên phản xạ, damp 0; sóng dừng. |
| | `impedance_mismatch` | Impedance Mismatch | n=3.5, slab 30; lệch trở kháng mạnh, phản xạ lớn. |
| **`maxwell_2d`** — 2D Maxwell FDTD · Electromagnetism · Field Energy*, Max \|Ez\|, Steps | `double_slit` | Double Slit Interference | Vách εr cao với 2 khe; giao thoa hai khe. |
| | `lens` | Dielectric Lens | Thấu kính điện môi hình tròn; hội tụ chùm sóng. |
| | `waveguide` | Waveguide | Hai thành εr cao dọc hai biên; dẫn sóng trong ống. |
| | `scattering` | Scattering | 5 chướng ngại tròn εr cao; tán xạ nhiều vật. |
| | `cavity` | Resonant Cavity | Khoang cộng hưởng; mode đứng cộng hưởng. |
| **`fourier_optics`** — Fourier Optics & Diffraction · Optics · Peak Intensity*, Central Width, First Minimum, Fringe Count, Energy, Steps | `single_slit` | Single Slit | Fraunhofer, khe đơn rộng 0.25; nhiễu xạ sinc một khe. |
| | `double_slit` | Double Slit | Fresnel, hai khe (sep 0.45, λ=1.5, z=30); nhiễu xạ Fresnel hai khe. |
| | `airy_disk` | Airy Disk | Fraunhofer, khẩu độ tròn r=0.3; đĩa Airy. |
| | `hex_aperture` | Hexagonal Aperture | Fraunhofer, khẩu độ lục giác; hoa văn nhiễu xạ 6 cạnh. |
| | `grating` | Diffraction Grating | Fraunhofer, cách tử rộng 0.35; nhiều bậc nhiễu xạ sắc nét. |
| **`rayoptics`** — Ray Optics Lab · Optics · Rays Traced, Max Bounces, Focal Estimate*, Dispersion Angle | `convex_lens` | Convex Lens Focus | Thấu kính hội tụ; tia song song hội tụ tại tiêu điểm. |
| | `concave_mirror` | Concave Mirror | Gương cầu lõm; phản xạ hội tụ. |
| | `prism` | Prism Rainbow Dispersion | Lăng kính có tán sắc; tách màu như cầu vồng. |
| | `tir` | Total Internal Reflection | Phản xạ toàn phần tại mặt phân cách. |
| | `bench` | Lens Bench | Băng quang học nhiều phần tử; dựng ảnh qua hệ thấu kính. |
## Địa vật lý, Từ tính & Mẫu tuần hoàn
| Sim · chỉ số chính | Preset ID | Tên | Minh họa |
|---|---|---|---|
| **`seismic`** — 2D Seismic Elastic Waves · Geophysics · Max Amplitude, Energy*, P Front Radius, S Front Radius, Layers, Steps | `earthquake` | Earthquake Point Source | Nguồn điểm, vp=140, vs=80, damp 0.08; sóng P và S lan tỏa. |
| | `layered` | Layered Crust | Layer depth 0.45, contrast 1.7, damp 0.06; phản xạ/khúc xạ qua ranh giới lớp. |
| | `basin` | Basin Amplification | Layer depth 0.6, contrast 1.8, damp 0.04; khuếch đại trong bồn trầm tích. |
| | `fault` | Fault Rupture | Nguồn đứt gãy, strength 1.7, damp 0.05; phát xạ dọc mặt đứt gãy. |
| | `lamb` | Lamb's Problem | Contrast 1.0, damp 0.02; nguồn trên mặt tự do (bài toán Lamb). |
| **`spin_wave`** — Spin Waves & Magnons · Magnetism · Mz magnetization*, Total energy, Precession amplitude, Domain wall width, \|s\| norm error, Steps | `packet` | Spin Wave Packet | Init Packet, J=1.0, B=0.5, K=0.2; gói magnon lan dọc chuỗi. |
| | `domain_wall` | Domain Wall | J=1.0, B=0.05, K=0.35; vách miền 180° cân bằng. |
| | `ferromagnetic_resonance` | Ferromagnetic Resonance | J=0.4, B=1.0, drive 0.35 tại ω=1.0; cộng hưởng FMR. |
| | `antiferromagnetic` | Antiferromagnetic Chain | J=−1.0, B=0.3, K=0; phản sắt từ, magnon tần số cao. |
| | `spin_glass` | Spin Glass | Init Glass, J=1.0, B=0.4, damp 0.04; trật tự spin thủy tinh. |
| **`quasicrystal`** — Quasicrystal & Diffraction · Patterns · Rotational Order*, Peak Count, Contrast, Entropy, Steps | `five_fold` | Five-Fold | n=5, mode real, k=6; hoa văn giả tinh thể 5 trục. |
| | `seven_fold` | Seven-Fold | n=7, k=7, amplitude_mod 0.15, phason 0.4; mẫu 7 trục. |
| | `eight_fold` | Eight-Fold | n=8, k=6; mẫu 8 trục. |
| | `ten_fold` | Ten-Fold | n=10, k=8, amplitude_mod 0.25, phason 0.7; mẫu 10 trục. |
| | `diffraction` | Diffraction Peaks | n=5, mode diffraction; ảnh FFT log với 10 đỉnh nhiễu xạ. |
## Lượng tử (Quantum)
| Sim · chỉ số chính | Preset ID | Tên | Minh họa |
|---|---|---|---|
| **`quantum`** — Quantum Wave Packet · Quantum · Norm ⟨ψ\|ψ⟩, Energy ⟨H⟩, Kinetic E, Potential E, Centroid, Width σ*, Transmitted | `free_packet` | Free Packet | V=0, gói tại (−3, 0), k=(3, 0.6); gói Gauss lan tự do và loe rộng. |
| | `harmonic` | Harmonic Trap | Bẫy điều hòa (strength 1.0), gói k=3.2; gói bị bẫy và dao động. |
| | `double_slit` | Double Slit | Rào cao 8.0 với 2 khe; giao thoa lượng tử hai khe. |
| | `barrier` | Barrier Tunneling | Một rào cao 3.0; xuyên hầm một phần. |
| | `resonant_double_barrier` | Resonant Double Barrier | Hai rào tại x=±0.7, cao 6.0; cộng hưởng xuyên hầm hai rào. |
| | `triple_slit` | Triple Slit | Rào cao 8.0 với 3 khe tại y=0, ±1.2; giao thoa ba khe. |
| | `vortex_pair` | Vortex Pair | Hai xoáy tại (±1.8, 0), hiển thị pha; cặp xoáy lượng tử. |
| **`quantum_walk`** — Discrete Quantum Walk · Quantum · Spread (σ)*, Mean Position, Norm, Peak Probability, Inverse IPR, Entropy, Steps | `hadamard_ballistic` | Hadamard Ballistic | Coin θ=π/4, không decoherence; lan tỏa ballistic σ ∝ t. |
| | `grover_coin` | Grover Coin | Coin θ=1.57 (xấp xỉ π/2); coin Grover, hai đỉnh biên. |
| | `localized` | Localized (Zeno-like) | Coin θ=0.001; gần như khu trú tại chỗ (kiểu hiệu ứng Zeno). |
| | `decoherent` | Dephased / Classical-like | Decoherence 0.15; mất kết hợp, lan tỏa khuếch tán σ ∝ √t. |
| | `wide_packet` | Wide Gaussian Packet | Độ rộng ban đầu 8.0; gói đầu rộng. |
| **`hydrogen`** — Hydrogen Atom Orbitals · Quantum · n, l, m, Energy Eₙ (eV)*, Mean Radius ⟨r⟩, Max Density \|ψ\|², Nodes | `1s` | 1s Ground State | n=1, l=0, m=0, zoom 12 a₀; trạng thái cơ bản đối xứng cầu. |
| | `2s` | 2s | n=2, l=0, m=0, zoom 24 a₀; orbital 2s có một mặt nút cầu. |
| | `2p` | 2p | n=2, l=1, m=0, zoom 24 a₀; orbital 2p dạng thùy. |
| | `3d` | 3d | n=3, l=2, m=0, zoom 40 a₀; orbital 3d nhiều múi. |
| | `4f` | 4f | n=4, l=3, m=0, zoom 60 a₀; orbital 4f nhiều nút góc. |
| | `hybrid` | Hybrid Superposition | n=2, l=1, m=0, bật superposition; chồng chập 2p với trạng thái đối tác. |
| **`bloch`** — Bloch Oscillations · Quantum · Position*, Group Velocity, Norm, Energy, Steps | `bloch_oscillation` | Bloch Oscillation | F=0.35, V₀=2.0, a=8; tâm gói dao động Bloch trong giếng tuần hoàn. |
| | `wannier_stark` | Wannier-Stark Ladder | F=0.8, V₀=3.5, a=6; thang năng lượng Wannier–Stark. |
| | `band_transport` | Band Transport | F=0.15, V₀=0.8, a=12, ts=1.2; vận chuyển gần tự do trong dải. |
| | `breathing_packet` | Breathing Packet | F=0, V₀=2.5, a=8; gói co giãn tuần hoàn. |
| | `landau_zener` | Landau-Zener | F=0.6, V₀=1.5, a=10, dt=0.008, ts=1.5; chuyển mức Landau–Zener. |
| **`gpe`** — Bose-Einstein Condensate · Quantum · Norm (particles)*, Energy, Peak Density, Vortices, Time, Steps | `vortex_lattice` | Vortex Lattice | g=80, 4 xoáy, trap 1.0, bán kính 5.0; mạng xoáy lượng tử. |
| | `dark_soliton` | Dark Soliton | g=60, không xoáy, biên dạng tanh(x/w); soliton tối cắt ngang ngưng tụ. |
| | `breathing_condensate` | Breathing Condensate | g=40, trap 1.4, méo dạng (x²−y²); mode thở của đám mây. |
| | `dipole_oscillation` | Dipole Oscillation | g=35, trap 1.2, gói dịch khỏi tâm; dao động lưỡng cực của khối tâm. |
| | `quantum_turbulence` | Quantum Turbulence | g=120, 12 xoáy (6 cặp), trap 1.2, bán kính 5.5; rối lượng tử nhiều xoáy. |
