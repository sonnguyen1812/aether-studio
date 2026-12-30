# So sánh 17 mô phỏng sóng & lượng tử trong Aether

Tài liệu đối chiếu 17 mô phỏng thuộc nhóm sóng, trường điện từ, địa chấn, quang học và lượng tử trong `crates/aether-core/src/sims/`, dựa trực tiếp trên `META`, `CONTROLS`, `PRESETS`, bộ giải và `metrics()` trong mã nguồn.

## Ma trận so sánh

| Mô phỏng (`id`) | Danh mục | Phương pháp số | Tham số chính | Preset tiêu biểu | Chỉ số đo (chính) |
|---|---|---|---|---|---|
| Wave Interference (`wave`) | Waves | Sai phân hữu hạn 2D (lưới 5 điểm, leapfrog, chia bước CFL ≤ 0,45), biên sponge/Dirichlet hoặc Neumann phản xạ | `wave_speed` (c), `damping` (γ), `frequency`, `source_amp`, `source_mode`, `barrier`, `boundary` | `double_slit`, `ripple_tank`, `standing_modes`, `corner_reflection`, `sonic_boom` | Frequency, Wavelength (c/f), Peak \|u\|, **Wave Energy**, Obstacle Cells, Steps |
| KdV Solitons (`soliton`) | Waves | 1D vòng tuần hoàn N=256, L=64; split-step Fourier (tán sắc bậc 3 trong k-space) + RK4 cho số hạng phi tuyến `u·u_x`, chia bước thích nghi | `amplitude1`, `amplitude2`, `dispersion`, `nonlinearity`, `damping`, `dt`, `time_scale`, `seed` | `two_soliton`, `single_soliton`, `soliton_train`, `kdv_turbulence`, `wave_breaking` | **Max Amplitude**, L2 Norm, Mass, Peaks, Steps |
| 1D Maxwell EM Waves (`em_wave`) | Electromagnetism | FDTD 1D lưới Yee lệch (E_y, B_z), NX=400; biên hấp thụ Mur hoặc PEC, tấm điện môi ε=n², hệ số CFL 0,1–0,9 | `source_mode` (pulse/cw), `pulse_freq`, `pulse_width`, `n_dielectric`, `slab_width`, `damping`, `dt` (CFL), `time_scale` | `vacuum_pulse`, `dielectric_slab`, `fabry_perot`, `standing_wave`, `impedance_mismatch` | E Energy, B Energy, **Total Energy**, Reflection, Transmission, Steps |
| 2D Maxwell FDTD (`maxwell_2d`) | Electromagnetism | FDTD TMz 2D (128×96, C=0,5, 4 bước con), biên sponge 6 ô; cấu trúc εr dựng theo preset, nguồn CW hoặc xung Gauss | `frequency`, `epsilon_bg`, `epsilon_obs`, `source_x`, `source_mode`, `view_mode` (ez/hy/energy), `time_scale`, `seed` | `double_slit`, `lens`, `waveguide`, `scattering`, `cavity` | **Field Energy** (mean E_z²), Max \|E_z\|, Steps |
| Nonlinear Ocean Waves (`ocean_wave`) | Fluid | Chồng chập giải tích 12 sóng phẳng Stokes/Gerstner hướng tính (bậc 2) theo tán sắc hấp dẫn–mao dẫn; 14 phao trôi quỹ đạo + xung bán kính | `wave_height`, `wavelength`, `wind_speed`, `spectrum_width`, `gravity`, `capillary`, `time_scale`, `resolution`, `seed` | `swell`, `storm_sea`, `rogue_wave`, `capillary_ripples`, `ship_wake` | Wave Height (m), Steepness (h·k), **Wave Energy** (J/m²), Period (s), Steps |
| Chladni Plate Modes (`chladni`) | Acoustics | Nghiệm riêng giải tích `sin(mπx)sin(nπy)` hoặc Bessel `J_m(kr)cos(mθ)` (LUT nội suy), chồng chập mode; hạt cát trượt theo `u∇u` có giảm chấn | `mode_m`, `mode_n`, `shape` (rect/circle), `frequency`, `damping`, `superposition`, `sand_particles`, `time_scale` | `rectangular`, `square`, `circular`, `superposition`, `high_freq` | Mode, Frequency, Nodal Fraction, Sand Concentration, **Plate Energy** |
| Fourier Optics & Diffraction (`fourier_optics`) | Optics | FFT2D 64×64: Fraunhofer `\|FFT(a)\|²` và Fresnel qua pha bậc hai `exp(-iπλz(fx²+fy²))` rồi IFFT; hiển thị `ln(1+g·I)` | `wavelength`, `slit_width`, `slit_separation`, `propagate_z`, `mode` (fraunhofer/fresnel), `aperture`, `log_gain`, `time_scale` | `single_slit`, `double_slit`, `airy_disk`, `hex_aperture`, `grating` | **Peak Intensity**, Central Width, First Minimum, Fringe Count, Energy, Steps |
| Ray Optics Lab (`rayoptics`) | Optics | Truy vết tia hình học 2D giải tích (Snell, phản xạ, thấu kính mỏng, gương parabol, lăng kính có tán sắc `n(λ)`, TIR); tính lại theo tham số | `scene` (5 cảnh), `ray_count`, `dispersion`, `lens_focal`, `mirror_curvature`, `bounces`, `show_normals` | `convex_lens`, `concave_mirror`, `prism`, `tir`, `bench` | Rays Traced, Max Bounces, **Focal Estimate** (u), Dispersion Angle (°) |
| Sine-Gordon Solitons (`sine_gordon`) | Waves | 1D vòng tuần hoàn N=256, L=64; velocity-Verlet leapfrog bậc 2 (symplectic) có chia bước CFL `0,4·dx/c` | `wave_speed`, `mass_term`, `damping`, `initial_velocity`, `dt`, `time_scale`, `seed` | `kink_antikink`, `breather`, `kink_collision`, `phonon_packet`, `sine_gordon_chain` | Max Amplitude, **Soliton Energy**, Kink Count, Speed, Steps |
| 2D Seismic Elastic Waves (`seismic`) | Geophysics | FDTD lưới so le vận tốc–ứng suất P-SV 2D (λ, μ từ vp/vs), mặt trên tự do, sponge bậc 2, CFL `0,55/(vp_max√2)` | `preset`, `source_strength`, `vp`, `vs`, `layer_depth`, `layer_contrast`, `damping`, `dt`, `time_scale`, `seed` | `earthquake`, `layered`, `basin`, `fault`, `lamb` | Max Amplitude, **Energy**, P Front Radius, S Front Radius, Layers, Steps |
| Quantum Wave Packet (`quantum`) | Quantum | Schrödinger 2D split-step Fourier (Strang: V/2 → FFT2D động năng → V/2), 128×128 trên `[-8,8]²`; động năng tính qua Parseval | `hbar`, `mass`, `potential_strength`, `barrier_height`, `barrier_width`, `phase_kick`, `packet_width`, `dt`, `color_mode` | `free_packet`, `harmonic`, `double_slit`, `barrier`, `resonant_double_barrier`, `triple_slit`, `vortex_pair` | Norm ⟨ψ\|ψ⟩, Energy ⟨H⟩, Kinetic E, Potential E, Centroid, **Width σ**, Transmitted |
| Discrete Quantum Walk (`quantum_walk`) | Quantum | Quantum walk rời rạc 1D N=256: coin unita `C(θ)` + dịch chuyển L/R; tùy chọn pha ngẫu nhiên per-site (decoherence) gây chuyển tiếp ballistic → khuếch tán | `coin_angle`, `decoherence`, `initial_width`, `time_scale`, `view_mode` (probability/phase), `seed` | `hadamard_ballistic`, `grover_coin`, `localized`, `decoherent`, `wide_packet` | **Spread (σ)**, Mean Position, Norm, Peak Probability, Inverse IPR, Entropy, Steps |
| Hydrogen Atom Orbitals (`hydrogen`) | Quantum | Nghiệm riêng giải tích 3D `R_nl(r)·Y_lm(θ,φ)` (Laguerre liên kết + cầu điều hòa thực), lấy lát cắt 2D `xz/xy/yz`, chồng chập hybrid | `n`, `l`, `m`, `slice`, `superposition`, `phase_mix`, `zoom` (a₀), `resolution`, `seed` | `1s`, `2s`, `2p`, `3d`, `4f`, `hybrid` | n, l, m, **Energy Eₙ** (eV), Mean Radius ⟨r⟩ (a₀), Max Density \|ψ\|², Nodes |
| Bloch Oscillations (`bloch`) | Quantum | 1D split-step Fourier N=256, L=64 cho `V₀cos(2πx/a) − Fx`; kymograph 96 dòng + đường bao xác suất | `force` (F), `lattice_depth` (V₀), `lattice_period` (a), `dt`, `time_scale`, `seed` | `bloch_oscillation`, `wannier_stark`, `band_transport`, `breathing_packet`, `landau_zener` | **Position**, Group Velocity, Norm, Energy, Steps |
| Bose-Einstein Condensate (`gpe`) | Quantum | Gross-Pitaevskii 2D split-step Fourier (64×64, L=16), số hạng phi tuyến `g\|ψ\|²` + bẫy điều hòa; đếm vortex qua số vòng pha plaquette | `nonlinearity` (g), `harmonic_trap`, `trap_radius`, `vortex_count`, `dissipation`, `dt`, `time_scale`, `view_mode`, `seed` | `vortex_lattice`, `dark_soliton`, `breathing_condensate`, `dipole_oscillation`, `quantum_turbulence` | **Norm (particles)**, Energy, Peak Density, Vortices, Time, Steps |
| Spin Waves & Magnons (`spin_wave`) | Magnetism | Chuỗi Heisenberg cổ điển 1D N=56, phương trình LLG (tiến động + Gilbert damping), Euler hiện có chia bước và chuẩn hóa lại \|s\|=1 | `exchange_j`, `field_b`, `anisotropy`, `damping` (α), `twist_angle`, `drive_freq`, `drive_amp`, `time_scale` | `packet`, `domain_wall`, `ferromagnetic_resonance`, `antiferromagnetic`, `spin_glass` | **Mz magnetization**, Total energy, Precession amplitude, Domain wall width, \|s\| norm error, Steps |
| Quasicrystal & Diffraction (`quasicrystal`) | Patterns | Tổng giải tích n sóng phẳng góc `2πi/n` (phason tỉ lệ vàng, điều biên) và FFT2D nhiễu xạ `ln(1+\|FFT\|²)` (64×64 hoặc 128×128) | `fold`, `wave_number`, `amplitude_mod`, `phason`, `mode` (real/diffraction), `resolution`, `time_scale`, `seed` | `five_fold`, `seven_fold`, `eight_fold`, `ten_fold`, `diffraction` | **Rotational Order**, Peak Count, Contrast, Entropy, Steps |

## Phương trình chủ đạo & cấu hình lưới

| Mô phỏng | Phương trình trong `META.equation` | Lưới / kích thước | Biên & hiển thị |
|---|---|---|---|
| `wave` | `∂²u/∂t² + 2γ ∂u/∂t = c²∇²u + S(x,y,t)` | Lưới động `w×h`, 3 mảng f32 + mask u8 | Sponge (10–28 ô, ×0,94) + Dirichlet/Neumann; `write_field` |
| `soliton` | `∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0` | N=256, L=64, DX=0,25 | Tuần hoàn; kymograph 192 dòng (`copper`) |
| `em_wave` | `∂B_z/∂t = −∂E_y/∂x, ∂E_y/∂t = −(1/ε)∂B_z/∂x, ε=n²` | NX=400, 160 dòng lịch sử | Mur hấp thụ hoặc PEC; kymograph + dải E/B |
| `maxwell_2d` | `∂Hx/∂t = −∂Ez/∂y, ∂Hy/∂t = ∂Ez/∂x, ∂Ez/∂t = (1/ε)(∂Hy/∂x − ∂Hx/∂y)` | GX=128, GY=96 (N=12288) | Sponge 6 ô (`1−0,28t²`); xem `ez`/`hy`/`energy` |
| `ocean_wave` | `ω² = g·k + σ·k³` | Không lưới PDE; render theo `resolution` | Miền tuần hoàn `6λ×4λ`, 14 phao; đổ màu caustic + foam |
| `chladni` | `∇⁴u = k⁴u, ψ = sin(mπx)sin(nπy) hoặc J_m(kr)cos(mθ)` | Lưới động `w×h` dựng lại theo mode | Hình chữ nhật hoặc đĩa bán kính 0,5; LUT Bessel 512 |
| `fourier_optics` | `I = \|FFT(aperture)\|²`, Fresnel có pha `−iπλz(fx²+fy²)` | N=64×64 cố định | Biên mở; nén log `ln(1+g·I)`, tính lại khi `dirty` |
| `rayoptics` | `n1 sin θ1 = n2 sin θ2, 1/f = 1/do + 1/di` | Hình học `[-1,1]²`, không lưới | Không gian mở; `DrawList` vẽ tia, chuẩn, thấu kính/gương |
| `sine_gordon` | `∂²u/∂t² = c²∂²u/∂x² − m·sin(u) − γ∂u/∂t` | N=256, L=64, DX=0,25 | Vòng tuần hoàn; kymograph 192 dòng + đồ thị sóng |
| `seismic` | `ρ ∂v/∂t = ∇·σ, ∂σ/∂t = λ(∇·v)I + μ(∇v + ∇vᵀ)` | Lưới động `w×h`, 8 mảng f32 | Mặt trên tự do, sponge bậc 2; render độ lớn vận tốc |
| `quantum` | `iℏ ∂ψ/∂t = [−(ℏ²/2m)∇² + V(x,y)]ψ` | GRID=128, miền `[-8,8]²`, dx=0,125 | Hộp tuần hoàn; xem `magnitude`/`phase`/`real` |
| `quantum_walk` | `\|ψ(t+1)⟩ = S·(I⊗C(θ))\|ψ(t)⟩, C(θ)=[[cosθ,sinθ],[sinθ,−cosθ]]` | N=256 điểm rời rạc | Biên hấp thụ bằng 0; `DrawList` + đường Gauss cổ điển |
| `hydrogen` | `ψ_nlm(r,θ,φ) = R_nl(r)Y_lm(θ,φ), E_n = −13,6/n² eV` | `resolution` 64–512, nội suy song tuyến tính | Lát cắt `xz/xy/yz`, tô pha âm/dương + đường nút |
| `bloch` | `i ∂ψ/∂t = [−1/2 ∂²/∂x² + V₀cos(2πx/a) − Fx]ψ` | N=256, L=64, DX=0,25 | Vòng tuần hoàn; kymograph 96 dòng + đường bao |
| `gpe` | `i ∂ψ/∂t = [−1/2 ∇² + g\|ψ\|² + V(r)]ψ` | N=64×64, L=16, DX=0,25 | Vòng tuần hoàn; xem `density`/`phase`; đếm vortex |
| `spin_wave` | `ds_i/dt = −s_i×H_eff − α s_i×(s_i×H_eff)` | N=56 spin đơn vị 3D | Chuỗi mở; `DrawList` vẽ mũi tên spin + thanh Mz |
| `quasicrystal` | `ψ(r) = Σ_i cos(k_i·r + φ_i), I(q) = log(1+\|FFT(ψ)\|²)` | 64×64 hoặc 128×128 | Biên mở; `write_field` chế độ `real`/`diffraction` |

## Ghi chú quan hệ giữa các mô phỏng

### 1. Sóng cổ điển vs. Sóng lượng tử
- Nhóm cổ điển (`wave`, `em_wave`, `maxwell_2d`, `seismic`, `ocean_wave`, `chladni`, `sine_gordon`) tiến hóa trường thực hoặc trường vector (`E, B`, vận tốc–ứng suất, `u`), năng lượng thường dạng bậc hai dương.
- Nhóm lượng tử (`quantum`, `bloch`, `gpe`) tiến hóa hàm sóng phức `ψ` với pha, chuẩn hóa `⟨ψ|ψ⟩ = 1` và các hiệu ứng giao thoa, xuyên hầm hoặc vortex lượng tử.
- `hydrogen` là nghiệm dừng giải tích của cùng toán tử Schrödinger; `quantum_walk` là bản rời rạc (coin + shift) cho thấy lan truyền ballistic `σ ∝ t` thay vì khuếch tán `σ ∝ √t` khi không có decoherence.

### 2. Tuyến tính vs. Phi tuyến
- Tuyến tính: `wave`, `em_wave`, `maxwell_2d`, `seismic` (λ, μ hằng theo biến dạng), `fourier_optics`, `rayoptics`, `quantum`, `bloch` — cho phép chồng chập nghiệm và bảo toàn năng lượng/norm (sai số rời rạc nhỏ).
- Phi tuyến: `soliton` (KdV: phi tuyến + tán sắc), `sine_gordon` (`sin u`), `gpe` (`g|ψ|²`), `ocean_wave` (Stokes bậc 2), `spin_wave` (LLG, ràng buộc `|s|=1`), `quantum_walk` (coin điều khiển + pha ngẫu nhiên) — sinh soliton, breather, vortex lattice, rogue wave và domain wall.

### 3. Phổ (FFT) vs. Lưới thời gian (FDTD / FD)
- Split-step Fourier (`soliton`, `quantum`, `bloch`, `gpe`, `fourier_optics`) xử lý tán sắc/động năng chính xác theo bước sóng nhờ FFT trên lưới tuần hoàn, không có tán sắc số theo không gian nhưng cần FFT mỗi bước.
- FDTD / sai phân hữu hạn (`wave`, `em_wave`, `maxwell_2d`, `seismic`, `sine_gordon`) thao tác cục bộ, dễ gắn biên hấp thụ (Mur, sponge), vật liệu không đồng nhất (slab điện môi, phân lớp địa chấn) nhưng chịu ràng buộc CFL và tán sắc số.

### 4. Bộ tích phân bảo toàn cấu trúc vs. Mô hình giải tích / bán tĩnh
- Các bộ giải bảo toàn tốt norm/năng lượng: velocity-Verlet (`sine_gordon`), Strang split-step (`quantum`, `bloch`, `gpe`, `soliton`), Yee FDTD (`em_wave`, `maxwell_2d`, `seismic`).
- `spin_wave` dùng Euler hiện + chuẩn hóa lại `|s|=1`; `ocean_wave`, `chladni`, `hydrogen`, `fourier_optics`, `rayoptics`, `quasicrystal` là mô hình giải tích hoặc tính lại theo cờ `dirty`/tham số, không có bộ giải PDE theo bước thời gian.

### 5. Quang hình học, nhiễu xạ sóng và cấu trúc tuần hoàn
- `rayoptics` (tia hình học, Snell, `1/f = 1/do + 1/di`) là giới hạn bước sóng ngắn của `fourier_optics` (FFT Fraunhofer/Fresnel) và `em_wave`/`maxwell_2d` (Maxwell đầy đủ).
- `quasicrystal` dùng cùng phép FFT2D để lộ các đỉnh Bragg sắc nét với đối xứng quay bậc `n` (5, 7, 8, 10). `ocean_wave` và `chladni` mô tả phổ/tán sắc (`ω² = gk + σk³`) và mode riêng của môi trường liên tục.

## Điểm đáng chú ý theo từng mô phỏng

- `wave`: Nguồn harmonic `sin(ωt)` tại 2 nguồn điểm (`double`), 1 nguồn (`single`), mặt phẳng (`plane`) hoặc không nguồn (`none`); `sonic_boom` dùng mặt phẳng `c=230 cell/s`; kéo chuột bơm xung Gauss dọc nét kéo.

- `soliton`: Khởi tạo soliton `A·sech²(κ(x−x0))` với `κ=√(nl·A/2)`; `kdv_turbulence` dựng nhiễu phổ ngẫu nhiên theo `seed`; `wave_breaking` ghép thềm `tanh` và gò `sech²`; render kymograph 192 dòng.

- `em_wave`: Tấm điện môi `ε=n²` nằm giữa miền (`slab_range`); `refl`/`trans` đo năng lượng `E²+B²` hai phía tấm; `fabry_perot` dùng nguồn liên tục `f=0,035`; `standing_wave` dùng biên PEC phản xạ, không damping.

- `maxwell_2d`: `view_mode` gồm `ez`, `hy`, `energy` (`Ez²+Hx²+Hy²`); kéo chuột trái bơm `Ez`, chuột phải vẽ điện môi `epsilon_obs`; `frequency` ánh xạ `ω=0,04·f`, trường kẹp trong `[-20, 20]`.

- `ocean_wave`: Tán sắc `ω=√(gk+σk³)`; 12 thành phần có biên độ tỉ lệ `1/(1+2,2·frac)` chuẩn hóa theo `wave_height·wind_fac`; `ship_wake` đặt xung tại `(1,5λ, 2λ)`; 14 phao trôi theo vận tốc quỹ đạo.

- `chladni`: `shape=circle` dùng `bessel_root(m,n)` và LUT Bessel 512; cát chịu lực `−u∇u·gain` kèm `damp_v`, kéo chuột đẩy cát cục bộ + tăng `pointer_boost`; `high_freq` dùng mode (7, 9), 5000 hạt.

- `fourier_optics`: 5 khẩu độ (`single_slit`, `double_slit`, `circular`, `hexagonal`, `grating`); `double_slit` là preset duy nhất mặc định mode `fresnel` (`z=30`, `λ=1,5`); kéo chuột dịch tâm khẩu độ `(cx, cy)`.

- `rayoptics`: 5 cảnh hình học; lăng kính dùng `ng = 1,52 + disp·(λ−0,5)·4`; `tir` kiểm tra `sin_i > 1/ng` để phản xạ toàn phần; kéo thấu kính đổi `lens_focal` hoặc `mirror_curvature`.

- `sine_gordon`: Kink `4·atan(exp(γ(x−x0)/w))` với `w=1/√m`; năng lượng `∫[½v² + ½c²u_x² + m(1−cos u)]dx`; `Kink Count` đếm nơi `cos u` cắt `−0,8`; render kymograph + đồ thị sóng trực tiếp.

- `seismic`: `basin` tạo đới vận tốc ×0,42 hình elip; `fault` bơm 21 xung dọc đứt gãy; `lamb` đặt nguồn sát mặt trên tự do; `P/S Front Radius` tính từ `vp_eff·t`, `vs_eff·t`.

- `quantum`: 7 preset gồm `resonant_double_barrier` (hai rào tại `|x|=0,7`) và `triple_slit`; `vortex_pair` cấy cặp điện tích ±1; `color_mode` chọn `magnitude`/`phase`/`real`; `Transmitted` là phần norm vượt rào.

- `quantum_walk`: Xác suất cộng từ 4 thành phần phức `(L, R)`; `Spread (σ)` là độ lệch chuẩn vị trí; `localized` dùng `coin_angle=0,001`; `decoherent` dùng `decoherence=0,15`; `grover_coin` dùng `θ=1,57`.

- `hydrogen`: `Eₙ=−13,6/n²` eV, `⟨r⟩=½(3n²−l(l+1))` a₀; `hybrid` bật chồng chập với orbital đối tác theo parity của `seed`; cuộn chuột đổi zoom 4–80 a₀; chuột phải xoay lát cắt.

- `bloch`: Lực hằng `F` tạo dao động Bloch chu kỳ `2π/F`; `lattice_depth` và `lattice_period` dựng mạng cosine; 5 preset phủ từ dao động Bloch, thang Wannier–Stark đến Landau–Zener; kéo chuột tác động pha tuyến tính `k_shift`.

- `gpe`: `vortex_lattice` cấy `vortex_count` lốc xếp lưới vuông; `dark_soliton` nhân `tanh(x/0,85)`; `quantum_turbulence` tạo 6 cặp vortex ngẫu nhiên + pha nhiễu; chuột phải cấy dipole vortex, chuột trái đặt rào Gauss.

- `spin_wave`: `spin_glass` gán liên kết ngẫu nhiên ±J; `antiferromagnetic` dùng `J=−1`; `ferromagnetic_resonance` có `drive_amp=0,35`; `twist_at` xoay spin cục bộ theo bán kính Gauss; cuộn chuột đổi `field_b`.

- `quasicrystal`: Tổng `fold` sóng phẳng với pha phason `φ_i = phason·(1+φ_golden·i)` và điều biên; `diffraction` tính `FFT2D` rồi đếm đỉnh Bragg; kéo chuột dịch tâm và tăng phason.

## Quy ước đọc tham số & chỉ số

- Các tham số dạng `range` đều bị kẹp trong khoảng khai báo ở `CONTROLS`; riêng `soliton`, `sine_gordon`, `quantum_walk` dùng `seed` cho điều kiện đầu hoặc pha ngẫu nhiên.

- Chỉ số in đậm trong cột cuối của bảng đầu là `primary_metric()` dùng cho so sánh/biểu đồ; các chỉ số còn lại nằm trong `metrics()`.

- Các mô phỏng `fourier_optics`, `rayoptics`, `hydrogen`, `quasicrystal` (và phần tính lại của `chladni`) không tiến hóa PDE theo `step()`: kết quả cập nhật khi tham số đổi hoặc cờ `dirty` bật.

- Đơn vị lưới: `wave` và `seismic` đo tốc độ theo `cell/s`, `ocean_wave` theo SI (`m`, `m/s`, `s`), `hydrogen` theo bán kính Bohr `a₀`, các mô phỏng còn lại dùng đơn vị nội tại của miền tính.
