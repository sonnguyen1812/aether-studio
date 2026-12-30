# Aether — Lộ trình tự học 30 ngày (Vật lý tính toán)

> Kế hoạch 30 ngày (5 tuần × 6 ngày) thực hành trực tiếp trên studio **Aether** (Rust → WebAssembly, 89 mô phỏng). Mỗi ngày chọn 1–2 mô phỏng/preset, làm theo tutorial hoặc bài tập tương ứng, ghi lại một chỉ số HUD (xuất CSV/PNG hoặc lưu **Sổ thí nghiệm**) và viết một dòng phản tư cơ chế vật lý. Quy tắc xuyên suốt: đổi **một tham số mỗi lần**, dự đoán xu hướng trước khi chạy, đối chiếu số liệu sau khi chạy.

## Tuần 1 — Cơ học, Hỗn loạn, Chuỗi FPU & Hệ rời rạc
### Ngày 1 — Con lắc kép & Vật rắn 3D
- **Mô phỏng:** `double_pendulum` (`classic`, `near_periodic`) · `rigid_body` (`dzhanibekov`, `stable_spin`).
- **Học liệu & chỉ số:** [mechanics.md](tutorials-vi/mechanics.md) Bài 1–2 · ghi `Total Energy`/`Energy Drift` và `Rotational energy`.
- **Phản tư:** Vì sao năng lượng bảo toàn khi `damping = 0` dù quỹ đạo hỗn loạn, và trục quán tính trung gian `I₂` mất ổn định ra sao?
### Ngày 2 — Chuỗi phi tuyến FPU & tái diễn Fermi
- **Mô phỏng:** `fpu_chain` (`alpha_chain`, `recurrence`), đổi `view_mode` sang `energy` và thử `alpha = 0` (tuyến tính).
- **Học liệu & chỉ số:** [mechanics.md](tutorials-vi/mechanics.md), [fpu-chain-vi.md](fpu-chain-vi.md) · ghi `Recurrence`, `Energy Drift`, `Max Displacement`.
- **Phản tư:** Vì sao lò xo bậc hai α làm năng lượng lan sang các mode rồi tái diễn thay vì nhiệt hóa ngay?
### Ngày 3 — Hệ hấp dẫn hỗn loạn Lorenz & Rössler
- **Mô phỏng:** `lorenz` (`lorenz_classic`, `rossler_spiral`), thử giảm `ρ/c` để xem chuyển sang điểm bất động/chu trình giới hạn.
- **Học liệu & chỉ số:** [chaos.md](tutorials-vi/chaos.md) Bài 1 · ghi `Lyapunov λ`, `Divergence`, `Position`.
- **Phản tư:** Vì sao `Lyapunov λ > 0` đi kèm `Divergence < 0` (co thể tích pha) vẫn tạo hấp dẫn lạ?
### Ngày 4 — Ánh xạ hỗn loạn & phân nhánh chu kỳ
- **Mô phỏng:** `chaos_map` (`logistic_bifurcation`, `period_doubling`, `chaos_windows`).
- **Học liệu & chỉ số:** [chaos.md](tutorials-vi/chaos.md) Bài 2–3, [hon_loan.md](bai-tap-vi/hon_loan.md) Bài 1.1, 2.1 · ghi `Lyapunov λ` và vị trí cửa sổ tuần hoàn.
- **Phản tư:** Cơ chế nhân đôi chu kỳ tại `r ≈ 3` và các cửa sổ tuần hoàn bên trong vùng hỗn loạn.
### Ngày 5 — Ba vật & bảo toàn symplectic
- **Mô phỏng:** `three_body` (`figure_eight`, `burrau`), đối chiếu `softening` nhỏ/lớn.
- **Học liệu & chỉ số:** [mechanics.md](tutorials-vi/mechanics.md) Bài 5, [co_hoc.md](bai-tap-vi/co_hoc.md) Bài 7 · ghi `Energy` và `Steps`.
- **Phản tư:** Vì sao tích phân symplectic giữ `Energy ≈ 1` và `Momentum ≈ 0` ở quỹ đạo số 8?
### Ngày 6 — Giao thông & tự động ô bào
- **Mô phỏng:** `traffic` (`Free Flow`, `Critical Density`, `Traffic Jam`) · `celauto` (`Gosper Glider Gun`, `Pulsar`).
- **Học liệu & chỉ số:** [mechanics.md](tutorials-vi/mechanics.md) Bài 5, [toan_vat_ly.md](bai-tap-vi/toan_vat_ly.md) Bài 1, 7 · ghi `Flow` theo `Density`.
- **Phản tư:** Vì sao `Flow` đạt cực đại ở mật độ trung bình và kẹt xe ảo tự xuất hiện ở mật độ cao?

## Tuần 2 — Sóng, Quang học & Soliton
### Ngày 7 — Sóng phẳng, giao thoa & hoa văn dừng
- **Mô phỏng:** `wave` (`Double Slit`, `Standing Modes`), cuộn chuột đổi `frequency` và so sánh biên `absorbing`/`reflective`.
- **Học liệu & chỉ số:** [quantum_waves.md](tutorials-vi/quantum_waves.md) Bài 1 · ghi `Wavelength`, `Wave Energy`, `Peak |u|`.
- **Phản tư:** Quan hệ `λ = c/f` và vì sao biên phản xạ làm biến dạng vân giao thoa hai khe?
### Ngày 8 — Nhiễu xạ Fraunhofer & đĩa Airy
- **Mô phỏng:** `fourier_optics` (`Single Slit`, `Double Slit`, `Airy Disk`), quét `slit_width` và `slit_separation`.
- **Học liệu & chỉ số:** [fields_optics.md](tutorials-vi/fields_optics.md) Bài 4, [song.md](bai-tap-vi/song.md) Câu 4 · ghi `Central Width`, `First Minimum`.
- **Phản tư:** Vì sao tăng `slit_width` làm vân trung tâm hẹp lại còn tăng `slit_separation` làm vân con dày lên?
### Ngày 9 — Quang hình học: thấu kính & lăng kính
- **Mô phỏng:** `rayoptics` (`convex_lens`, `prism`), thay đổi chiết suất và góc tới.
- **Học liệu & chỉ số:** [fields_optics.md](tutorials-vi/fields_optics.md), [song.md](bai-tap-vi/song.md) Câu 8 · ghi `Focal Estimate`, `Dispersion Angle`.
- **Phản tư:** Cách định luật Snell tạo tiêu điểm hội tụ và tách màu qua lăng kính.
### Ngày 10 — Soliton KdV & va chạm đàn hồi
- **Mô phỏng:** `soliton` (`Single Soliton`, `Two-Soliton Collision`), bật kymograph quan sát va chạm.
- **Học liệu & chỉ số:** [quantum_waves.md](tutorials-vi/quantum_waves.md) Bài 3, [song.md](bai-tap-vi/song.md) Câu 9, 12 · ghi `Peaks`, `Max Amplitude`.
- **Phản tư:** Vì sao cân bằng phi tuyến–tán sắc giữ hình dạng và va chạm soliton chỉ gây lệch pha?
### Ngày 11 — Dòng chảy LBM & dải xoáy Karman
- **Mô phỏng:** `fluid` (`Karman Vortex Street`), quét `Relaxation ω` từ `1.9` xuống `0.6` và tắt `barrier`.
- **Học liệu & chỉ số:** [fluids.md](tutorials-vi/fluids.md) Bài 1, [chat_long.md](bai-tap-vi/chat_long.md) Câu 3 · ghi `Reynolds Re`, `Viscosity ν`, `Max Speed`.
- **Phản tư:** Ở ngưỡng `ω` nào dòng chảy chuyển từ tách xoáy Karman sang ổn định?
### Ngày 12 — Đối lưu Rayleigh–Bénard
- **Mô phỏng:** `rayleigh_benard` (`Conduction`, `Convection Rolls`), xoay `View Mode` qua `Temperature`/`Vorticity`/`Speed`.
- **Học liệu & chỉ số:** [fluids.md](tutorials-vi/fluids.md) Bài 3 · ghi `Nusselt Number`, `Kinetic Energy` theo `Ra`.
- **Phản tư:** Vì sao `Nu ≈ 1` dưới ngưỡng `Ra_c ≈ 1708` và `Nu > 1` khi đối lưu bật?

## Tuần 3 — Chất lưu, Nhiệt động, Điện từ & Plasma
### Ngày 13 — Bất ổn định Rayleigh–Taylor
- **Mô phỏng:** `rayleigh_taylor` (`Single-Mode Mushroom`, `Multi-Mode Fingers`), đổi `Atwood` từ `0.6` lên `0.85` và `view_mode = vorticity`.
- **Học liệu & chỉ số:** [fluids.md](tutorials-vi/fluids.md) Bài 4 · ghi `Mixing Fraction` và `Steps`.
- **Phản tư:** Vì sao `g·A` thúc nấm nhô lên và cặp xoáy đối xứng ở mũ nấm hình thành thế nào?
### Ngày 14 — Khí động học cánh máy bay
- **Mô phỏng:** `airfoil` (`Flat Plate`, `Cambered Wing`), quét góc tấn α và độ cong `camber`.
- **Học liệu & chỉ số:** [fluids.md](tutorials-vi/fluids.md) Bài 5, [chat_long.md](bai-tap-vi/chat_long.md) Câu 5 · ghi `Cl`, `Cd`.
- **Phản tư:** Vì sao `Cl ≈ 2π sin α` và `camber > 0` vẫn tạo `Cl > 0` ở góc tấn bằng 0?
### Ngày 15 — Chu trình nhiệt & sóng xung kích
- **Mô phỏng:** `heat_engine` (`Carnot`, `Otto`) · `shock_tube` (`Sod Shock Tube`).
- **Học liệu & chỉ số:** [chat_long.md](bai-tap-vi/chat_long.md) Câu 7, 11 · ghi hiệu suất nhiệt và cấu trúc sóng xung kích/giãn nở.
- **Phản tư:** Vì sao chu trình Carnot đạt hiệu suất tối đa với cùng `T_hot`, `T_cold`?
### Ngày 16 — Tĩnh điện & lồng Faraday
- **Mô phỏng:** `electrostatic` (`capacitor`, `faraday_cage`), tăng `solver_iterations` theo dõi hội tụ.
- **Học liệu & chỉ số:** [fields_optics.md](tutorials-vi/fields_optics.md) Bài 1–2 · ghi `Solver Residual`, `Total Field Energy`.
- **Phản tư:** Vì sao vỏ dẫn nối đất giữ `φ = 0` và che chắn hoàn toàn điện trường bên trong?
### Ngày 17 — Sóng điện từ 1D & Maxwell FDTD 2D
- **Mô phỏng:** `em_wave` (`Dielectric Slab`, `Impedance Mismatch`) · `maxwell_2d` (`Double Slit Interference`, `Dielectric Lens`).
- **Học liệu & chỉ số:** [fields_optics.md](tutorials-vi/fields_optics.md) Bài 3, [dien_tu.md](bai-tap-vi/dien_tu.md) Bài 5 · ghi `Reflection`, `Field Energy`, `Max |Ez|`.
- **Phản tư:** Đối chiếu hệ số phản xạ `(n−1)/(n+1)` và cách lưới Yee 2D tạo giao thoa–hội tụ sóng.
### Ngày 18 — Plasma PIC & bộ đẩy Boris
- **Mô phỏng:** `plasma_pic` (`landau`, `two_stream`) · `plasma` (`exb`).
- **Học liệu & chỉ số:** [dien_tu.md](bai-tap-vi/dien_tu.md) Bài 7, 10 · ghi `Field Energy`, `Cyclotron r_c`, `Cyclotron ω_c`.
- **Phản tư:** Năng lượng điện trường đi đâu trong tắt dần Landau không va chạm so với bùng nổ hai dòng?

## Tuần 4 — Cơ học Lượng tử, Thống kê & Vật liệu
### Ngày 19 — Gói sóng lượng tử & xuyên hầm
- **Mô phỏng:** `quantum` (`Free Packet`, `Barrier Tunneling`, `Resonant Double Barrier`), quét `barrier_height`/`barrier_width`.
- **Học liệu & chỉ số:** [quantum_waves.md](tutorials-vi/quantum_waves.md) Bài 5, [luong_tu.md](bai-tap-vi/luong_tu.md) Bài 1.1 · ghi `Norm`, `Transmitted`, `Width σ`.
- **Phản tư:** Vì sao split-step Fourier bảo toàn `Norm ≈ 1` và rào đôi cộng hưởng truyền qua tốt hơn rào đơn?
### Ngày 20 — Bước đi lượng tử rời rạc
- **Mô phỏng:** `quantum_walk` (`Hadamard Ballistic`, `Dephased / Classical-like`), xem thêm `view_mode = phase`.
- **Học liệu & chỉ số:** [quantum-walk-vi.md](quantum-walk-vi.md) · ghi `Spread (σ)`, `Norm`, `Entropy`, `Inverse IPR`.
- **Phản tư:** Vì sao giao thoa cho `σ ∝ t` (ballistic) còn khử kết hợp chuyển về khuếch tán `√t`?
### Ngày 21 — Nguyên tử Hydro & dao động Bloch
- **Mô phỏng:** `hydrogen` (`1s`, `2p`, `3d`) · `bloch` (`Bloch Oscillation`, `Wannier-Stark Ladder`).
- **Học liệu & chỉ số:** [luong_tu.md](bai-tap-vi/luong_tu.md) Bài 1.2, 2.1 · ghi `Energy Eₙ`, `Nodes`, chu kỳ `T_B = 2π/F`.
- **Phản tư:** Kiểm chứng `Eₙ = −13.6/n² eV`, `Nodes = n − 1` và sự đồng nhất chu kỳ Bloch giữa hai preset.
### Ngày 22 — Ngưng tụ Bose–Einstein & Ising 2D
- **Mô phỏng:** `gpe` (`Vortex Lattice`) · `ising` (`critical`, `wolff_critical`).
- **Học liệu & chỉ số:** [materials_stats.md](tutorials-vi/materials_stats.md) Bài 1–2, [luong_tu.md](bai-tap-vi/luong_tu.md) Bài 2.5 · ghi `Vortices`, `|Magnetization|`, `Cv`, `χ`.
- **Phản tư:** Lõi xoáy GPE thay đổi thế nào theo độ phi tuyến `g`, và vì sao `Cv`/`χ` đạt đỉnh tại `T_c ≈ 2.269`?
### Ngày 23 — Động lực phân tử & thô hóa Cahn–Hilliard
- **Mô phỏng:** `molecular_dynamics` (`gas`, `liquid`, `crystal`) · `cahn_hilliard` (`spinodal`, `coarsening`).
- **Học liệu & chỉ số:** [materials_stats.md](tutorials-vi/materials_stats.md) Bài 4, [thong_ke.md](bai-tap-vi/thong_ke.md) Bài 1, 2 · ghi `g(r)`, `Free Energy`, `Domain Count`.
- **Phản tư:** Vì sao chất lỏng có đỉnh `g(r)` sắc nhưng không trật tự tầm xa, và `Mean Composition` được bảo toàn?
### Ngày 24 — Quasicrystal & tự tổ chức tới hạn
- **Mô phỏng:** `quasicrystal` (`Five-Fold`, `Diffraction Peaks`) · `sandpile` (`central_point`, `random_rain`).
- **Học liệu & chỉ số:** [thong_ke.md](bai-tap-vi/thong_ke.md) Bài 8, 12 · ghi ảnh FFT đỉnh Bragg 5 cánh, `Last Avalanche`, `Mean Avalanche`.
- **Phản tư:** Vì sao tinh thể tuần hoàn không thể có đối xứng bậc 5, và phân bố luật lũy thừa xuất hiện ở `random_rain` thế nào?

## Tuần 5 — Nấm nhầy, Sinh học, Thần kinh & Thiên văn
### Ngày 25 — Nấm nhầy: mạng tìm kiếm & giải mê cung
- **Mô phỏng:** `slime_mold` (`Foraging Network`, `Maze Shortest Path`), thử `flow_gamma` (`1.0`, `1.8`, `2.5`) và `mortality` (`0.05`, `0.35`, `0.80`).
- **Học liệu & chỉ số:** [slime_mold.md](tutorials-vi/slime_mold.md) Cấp 1–3, [bai-tap-vi/slime_mold.md](bai-tap-vi/slime_mold.md) Bài 4, 5 · ghi `Food Reached`, `Active Veins`, `Path Length`.
- **Phản tư:** Vì sao `flow_gamma > 1` chọn lọc mạch mạnh và `mortality` quá lớn làm đứt mạch tối ưu Tero–Nakagaki?
### Ngày 26 — Nấm nhầy: dòng chảy con thoi & quen kích thích
- **Mô phỏng:** `slime_mold` (`Shuttle Streaming`, `Habituation & Memory`) · `physarum` (`network`, `swirl`).
- **Học liệu & chỉ số:** [slime-mold-vi.md](slime-mold-vi.md), [bai-tap-vi/slime_mold.md](bai-tap-vi/slime_mold.md) Bài 11 · ghi `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`.
- **Phản tư:** Vì sao `Sync Order` tăng dần khi ghép Kuramoto và `Habituation`/`Anticipation` nảy lên ở cửa sổ bỏ sốc chu kỳ 3?
### Ngày 27 — Đàn Boids & mẫu hình Turing
- **Mô phỏng:** `boids` (`murmuration`, `split`) · `turing` (`spots`, `stripes`).
- **Học liệu & chỉ số:** [biology_emergence.md](tutorials-vi/biology_emergence.md) Bài 1–3, [sinh_hoc.md](bai-tap-vi/sinh_hoc.md) Bài 2 · ghi `Order φ`, `Pattern Contrast`, `Dominant Wavelength`.
- **Phản tư:** Quy tắc cục bộ tách–thẳng–liên kết và khuếch tán chất ức chế nhanh hơn chất hoạt hóa tạo trật tự tập thể ra sao?
### Ngày 28 — Mạng nơ-ron Izhikevich & FitzHugh–Nagumo
- **Mô phỏng:** `izhikevich_network` (`tonic_spiking`, `synchronized_burst`) · `fitzhugh_nagumo` (`spiral_wave`).
- **Học liệu & chỉ số:** [sinh_hoc.md](bai-tap-vi/sinh_hoc.md) Bài 5, 6 · ghi `Firing Rate`, `Sync Index`, `Mean Voltage`, `Excited Fraction`.
- **Phản tư:** Vì sao `coupling` mạnh với `noise = 0` ép mạng đồng bộ (`Sync Index → 1`), còn tăng tỉ lệ ức chế kìm hãm phát xung?
### Ngày 29 — Cộng hưởng quỹ đạo & hệ Mặt Trời 3D
- **Mô phỏng:** `orbital_resonance` (`Kirkwood Gaps`, `Trojan Clouds`) · `orbital3d` (`Solar System 3D`, `Trojan Asteroids`).
- **Học liệu & chỉ số:** [astronomy.md](tutorials-vi/astronomy.md) Bài 1, [thien_van.md](bai-tap-vi/thien_van.md) Bài 2 · ghi `Resonant Fraction`, `Mean Radius`, `Escaped Fraction`.
- **Phản tư:** Cách cộng hưởng chuyển động trung bình khoét lỗ hổng Kirkwood và bẫy tiểu hành tinh tại `L4`/`L5`.
### Ngày 30 — Lỗ đen & sóng hấp dẫn chirp
- **Mô phỏng:** `blackhole` (`Einstein Ring`, `Accretion Disk`) · `grav_wave` (`Chirp`).
- **Học liệu & chỉ số:** [astronomy.md](tutorials-vi/astronomy.md) Bài 4–5, [thien_van.md](bai-tap-vi/thien_van.md) Bài 9, 11 · ghi `Shadow Radius`, `GW Frequency`, `Strain Amplitude`.
- **Phản tư:** Vì sao bán kính bóng lỗ đen tăng tuyến tính theo `Mass` còn vòng Einstein chậm hơn (`∝ √M`), và tần số chirp tăng thế nào khi hai khối lượng xích lại gần?

## Đánh giá cuối 30 ngày
- **Sản phẩm nộp:** 5 báo cáo tuần (mục tiêu, preset đã chạy, 2–3 chỉ số kèm CSV/PNG, nhận xét cơ chế) và một bản ghi phản tư ngắn; có thể mở rộng 1 chủ đề yêu thích (`slime_mold`, `fpu_chain`, `ising`, `lorenz`) thành tiểu luận 2–3 trang.
