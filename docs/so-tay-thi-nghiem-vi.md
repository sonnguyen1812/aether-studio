# Sổ tay thí nghiệm Aether (Bản tiếng Việt)

> Hướng dẫn 12 thí nghiệm có cấu trúc trên các mô phỏng hiện có trong Aether.
> Mỗi bài ghi rõ mục tiêu, mô phỏng/preset/thao tác điều khiển, quy trình, chỉ số cần ghi, câu hỏi phân tích, kết quả định tính kỳ vọng và liên kết tài liệu mô phỏng.

---

## Bảng tra nhanh 12 thí nghiệm

| # | Mô phỏng (`sim`) | Trọng tâm | Preset chính | Chỉ số xương sống |
|---|---|---|---|---|
| 1 | `double_pendulum` | Hỗn loạn & độ nhạy | `periodic_small`, `chaotic`, `near_separatrix` | `Energy`, `Lyapunov Estimate`, `Max Angle` |
| 2 | `slime_mold` | Giải mê cung & dòng con thoi | `maze`, `shuttle` | `Active Veins`, `Path Length`, `Sync Order`, `Flow Reversal` |
| 3 | `ising` | Chuyển pha 2D | `ferromagnetic`, `paramagnetic`, `critical`, `wolff_critical` | `|Magnetization|`, `Cv`, `chi`, `Binder U4` |
| 4 | `rayleigh_benard` | Khởi phát đối lưu | `conduction`, `onset`, `rolls` | `Nusselt Number`, `Kinetic Energy`, `Max Speed` |
| 5 | `quantum_walk` | Lan tỏa đạn đạo | `hadamard_ballistic`, `decoherent` | `Spread (σ)`, `Peak Probability`, `Entropy` |
| 6 | `fpu_chain` | Tái hồi Fermi | `recurrence`, `alpha_chain`, `beta_chain` | `Recurrence`, `Energy Drift`, `Total Energy` |
| 7 | `lorenz` | Phân kỳ Lyapunov | `lorenz_classic`, `lorenz_wide` | `Lyapunov λ`, `Divergence`, `Speed |v|` |
| 8 | `wave` | Giao thoa & mode đứng | `double_slit`, `standing_modes` | `Wavelength`, `Wave Energy`, `Peak |u|` |
| 9 | `maxwell_2d` | Khe đôi FDTD 2D | `double_slit`, `scattering` | `Field Energy`, `Max |Ez|` |
| 10 | `orbital_resonance` | Khe Kirkwood & Trojan | `kirkwood`, `trojan` | `Mean Radius`, `Resonant Fraction`, `Escaped Fraction` |
| 11 | `fpu_chain` | Nhiệt hóa & equipartition | `thermal`, `localized_packet` | `Total Energy`, `Kinetic Energy`, `Recurrence` |
| 12 | `bz_reaction` | Sóng xoắn ốc BZ | `spiral_wave`, `broken_wave`, `pacemaker` | `Excited Fraction`, `Wave Speed`, `Mean Inhibitor` |

> Quy tắc vận hành chung: luôn ghi `Seed` (mặc định `1337`), `time_scale` (mặc định `1.0`) và đặt lại (Reset) sau khi đổi tham số làm đặt lại trạng thái hoặc bộ tích lũy thống kê (ví dụ `ising`).

---

## 1. Hỗn loạn con lắc kép (`double_pendulum`)
- **Mục tiêu:** Phân biệt chuyển động tuần hoàn và hỗn loạn; đo độ nhạy gần separatrix và ảnh hưởng của lực cản.
- **Preset & điều khiển:** `periodic_small` (θ1 = 0.25 rad, θ2 = −0.1 rad); `chaotic` (θ1 = 2.094 rad / 120°, θ2 = 0°); `near_separatrix` (θ1 = 2.4 rad, θ2 = −0.2 rad); đặt `damping = 0.2` trên `chaotic`; nudge `theta1` thêm `+1°` (từ 138° lên 139°). Nhấn chuột trái để cú đẩy (`w1 += 1.5, w2 -= 1.05`).
- **Quy trình:** (1) Chạy `periodic_small`, ghi chỉ số sau ~5 s. (2) Chạy `chaotic` ở `damping = 0`, quan sát vệt đuôi và mặt phẳng pha `(theta1, w1)`. (3) Chạy `near_separatrix`, rồi reset và tăng `theta1` thêm 1° để so sánh phân kỳ. (4) Với `chaotic`, đặt `damping = 0.2` và theo dõi suy giảm năng lượng.
- **Chỉ số cần ghi:** `Energy` (chuẩn hóa), `Max Angle` (rad), `Tip Speed`, `Lyapunov Estimate`, `Steps`.
- **Câu hỏi phân tích:** Vì sao `Lyapunov Estimate` chuyển từ gần 0 sang dương khi rời miền góc nhỏ? Sai khác 1° làm thời điểm lật lệch bao lâu?
- **Kết quả kỳ vọng:** `periodic_small` cho quỹ đạo khép kín, `Lyapunov Estimate` nhỏ, `Energy ≈ 1.000`; `chaotic` cho vệt dày đặc, `Lyapunov Estimate > 0`, `Max Angle` có thể vượt π; `damping = 0.2` làm `Energy` giảm dần về 0.
- **Tài liệu:** [`sims-vi/double_pendulum.md`](sims-vi/double_pendulum.md)

## 2. Nấm nhầy: giải mê cung & dòng chảy con thoi (`slime_mold`)
- **Mục tiêu:** Kiểm chứng khu trú đường ngắn nhất (Tero–Nakagaki) và đồng bộ pha tạo dòng chảy đảo chiều.
- **Preset & điều khiển:** `Maze Shortest Path` (Mode `maze`, Seed 1337): chạy `flow_gamma = 1.0`, `1.8`, `2.5` với `mortality = 0.35`; thử thêm `mortality = 0.80` ở γ = 2.5. `Shuttle Streaming` (Mode `streaming`): giữ mặc định, thử `time_scale = 0.2` và `2.0`.
- **Quy trình:** (1) Ở `maze`, mỗi mức γ chạy và ghi tại `Steps = 40, 80, 120`. (2) Ở `streaming`, ghi tại `Steps = 30, 120, 300, 600` và theo dõi dấu `Flow Reversal`.
- **Chỉ số cần ghi:** `Mode`, `Trail Mass`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Steps`.
- **Câu hỏi phân tích:** Vì sao γ cao dọn nhánh thừa nhanh hơn γ = 1.0? `Sync Order` tăng trước hay sau khi `Flow Reversal` đổi dấu đều?
- **Kết quả kỳ vọng:** Ở `maze`, γ = 1.0 còn nhiều nhánh thừa; γ = 1.8–2.5 giảm `Active Veins`, `Path Length` tiến sát đường ngắn nhất. Ở `streaming`, `Sync Order` tăng lên gần 1 và `Flow Reversal` đảo dấu tuần hoàn theo chu kỳ co bóp.
- **Tài liệu:** [`sims-vi/slime_mold.md`](sims-vi/slime_mold.md), [`slime-mold-lab-vi.md`](slime-mold-lab-vi.md)

## 3. Chuyển pha Ising 2D (`ising`)
- **Mục tiêu:** Định vị nhiệt độ tới hạn `Tc ≈ 2.269` và so sánh động học đơn spin với cụm Wolff.
- **Preset & điều khiển:** `ferromagnetic` (T = 1.2), `paramagnetic` (T = 4.5), `critical` (T = 2.269, checkerboard), `wolff_critical` (T = 2.269, Wolff). Quét `temperature` = 1.8, 2.1, 2.269, 2.4, 2.7 (Reset sau mỗi lần đổi T để tích lũy sạch). Tùy chọn: `quench` (T = 0.5) và `kawasaki`.
- **Quy trình:** (1) Chạy `ferromagnetic` và `paramagnetic`, ghi chỉ số. (2) Chạy `critical` so với `wolff_critical`, theo dõi thời gian ổn định của `Cv`, `chi`, `Binder U4`. (3) Quét T qua `Tc` và ghi `|Magnetization|`, `Energy / spin`, `Domain walls`, `Cv`, `chi`, `Binder U4`.
- **Chỉ số cần ghi:** `Magnetization` / `|Magnetization|`, `Energy / spin`, `Domain walls` (%), `Specific Heat Cv`, `Susceptibility chi`, `Binder U4`, `Acceptance`.
- **Câu hỏi phân tích:** Vì sao `Cv` và `chi` đạt đỉnh tại `Tc`? Wolff vượt hiện tượng chậm tới hạn như thế nào?
- **Kết quả kỳ vọng:** Dưới `Tc`: `|M| → 1`, `E/N → −2`, `Domain walls` thấp, `Binder U4 → 0.667`; trên `Tc`: `|M| → 0`, `E/N → 0`, `Domain walls ≈ 50%`, `U4 → 0`. Tại `Tc`, `Cv` và `chi` đạt cực đại; `wolff_critical` hội tụ nhanh hơn hẳn `critical`.
- **Tài liệu:** [`sims-vi/ising.md`](sims-vi/ising.md)

## 4. Ngưỡng khởi phát đối lưu Rayleigh–Bénard (`rayleigh_benard`)
- **Mục tiêu:** Xác định ngưỡng `Ra` xuất hiện đối lưu và quan sát cuộn đối lưu, ảnh hưởng của `Pr`.
- **Preset & điều khiển:** `conduction` (Ra = 1000, buoyancy = 0.5 → Ra_eff = 500), `onset` (Ra = 1800), `rolls` (Ra = 8000). Tăng `rayleigh` qua 1500, 2000, 4000; đổi `view_mode` giữa `temp`, `vorticity`, `speed`; quét `prandtl` = 0.2, 1.0, 5.0, 10.0 trên `rolls`.
- **Quy trình:** (1) Chạy `conduction`, ghi trạng thái ổn định. (2) Tăng dần `rayleigh`, ghi khi nào `Nusselt Number > 1.05` và `Kinetic Energy > 0`. (3) Ở `rolls`, chuyển sang `vorticity` và `speed` để định vị lõi xoáy và dòng phun. (4) Ghi `Nusselt Number`, `Max Speed` theo `prandtl`.
- **Chỉ số cần ghi:** `Nusselt Number`, `Max Speed`, `Kinetic Energy`, `Steps`.
- **Câu hỏi phân tích:** Vì sao dưới ngưỡng `Nu ≈ 1.0`? Dòng phun mạnh nằm ở biên plume nóng hay lạnh? `Pr` làm sắc plume thế nào?
- **Kết quả kỳ vọng:** Dưới ngưỡng, nhiệt phân tầng gần ngang, `Nu ≈ 1.0`, `Kinetic Energy ≈ 0`. Gần `Ra ≈ 1800`, `Nu` vượt 1.05 và cuộn bắt đầu mọc; `rolls` tạo cuộn đối lưu đối xứng; `vorticity`/`speed` cho thấy tia thẳng đứng giữa plume nóng đi lên và lạnh đi xuống.
- **Tài liệu:** [`sims-vi/rayleigh_benard.md`](sims-vi/rayleigh_benard.md)

## 5. Lan truyền đạn đạo của bước lượng tử (`quantum_walk`)
- **Mục tiêu:** So sánh lan tỏa đạn đạo `σ ∝ t` với khuếch tán `σ ∝ √t` khi có khử mạch pha.
- **Preset & điều khiển:** `hadamard_ballistic` (θ = π/4 ≈ 0.785, decoherence = 0, width = 0); `decoherent` (decoherence = 0.12); quét `decoherence` = 0.0, 0.02, 0.06, 0.12, 0.25 tại θ = 0.785; thử `view_mode = phase`, `grover_coin`, `localized`.
- **Quy trình:** (1) Chạy `hadamard_ballistic`, ghi tại `Steps ≈ 10, 20, 40`. (2) Chạy `decoherent`, ghi lại tại cùng mốc bước. (3) Quét `decoherence` tại bước cố định 40. (4) Đổi sang `phase` để xem vân giao thoa.
- **Chỉ số cần ghi:** `Spread (σ)`, `Mean Position`, `Norm`, `Peak Probability`, `Inverse IPR`, `Entropy`, `Steps`.
- **Câu hỏi phân tích:** Tỉ số `σ(40)/σ(20)` bằng ~2 hay ~√2? Khi nào vân giao thoa trong chế độ `phase` biến mất?
- **Kết quả kỳ vọng:** `hadamard_ballistic` cho hai đỉnh đạn đạo đối xứng, `σ` tăng gần tuyến tính theo bước, `Norm ≈ 1.0000` khi chưa chạm biên; `decoherent` làm nhòe vân giao thoa thành gói Gauss lan chậm kiểu `√t`, `Peak Probability` giảm, `Entropy` tăng.
- **Tài liệu:** [`sims-vi/quantum_walk.md`](sims-vi/quantum_walk.md), [`quantum-walk-vi.md`](quantum-walk-vi.md)

## 6. Tái hồi Fermi trong chuỗi FPU (`fpu_chain`)
- **Mục tiêu:** Quan sát hiện tượng tái hồi Fermi–Pasta–Ulam–Tsingou khi năng lượng chưa nhiệt hóa hoàn toàn.
- **Preset & điều khiển:** `recurrence` (α = 0.25, β = 0.15, mode cơ bản); `alpha_chain` (α = 0.25, β = 0.0) để thử giới hạn tuyến tính α = 0 và các mức α = 0.1, 0.5; `beta_chain` (α = 0.0, β = 0.3); giữ `damping = 0`, đổi `view_mode = energy`.
- **Quy trình:** (1) Chạy `recurrence`, theo dõi `Recurrence` giảm sâu rồi leo lại gần 1.0; ghi chu kỳ tái hồi và `Energy Drift`. (2) Reset và thử α = 0 (tuyến tính), α = 0.1, 0.25, 0.5 với β = 0; so sánh chu kỳ. (3) Đổi `view_mode = energy` để xem gói năng lượng khu trú rồi hội tụ lại.
- **Chỉ số cần ghi:** `Recurrence`, `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift` (%), `Max Displacement`, `Steps`.
- **Câu hỏi phân tích:** Vì sao α = β = 0 không bao giờ tái phân bố năng lượng? Tăng phi tuyến làm chu kỳ tái hồi ngắn lại hay dài ra?
- **Kết quả kỳ vọng:** Giới hạn tuyến tính giữ mode cơ bản vĩnh viễn (`Recurrence ≈ 1`); `recurrence` cho `Recurrence` hạ gần 0 rồi trở lại gần 1.0; `Energy Drift` xấp xỉ 0% với `damping = 0`; phi tuyến mạnh hơn làm chu kỳ ngắn lại và dần phá vỡ tái hồi sạch.
- **Tài liệu:** [`sims-vi/fpu_chain.md`](sims-vi/fpu_chain.md), [`fpu-chain-vi.md`](fpu-chain-vi.md)

## 7. Phân kỳ Lyapunov của hấp dẫn Lorenz (`lorenz`)
- **Mục tiêu:** Đo số mũ Lyapunov dương, kiểm tra co thể tích và sự nhạy bước tích phân `dt`.
- **Preset & điều khiển:** `lorenz_classic` (σ = 10, ρ = 28, β = 8/3, dt = 0.004); quét `rho` xuống 24, 20, 15, 10, 5; thử `lorenz_wide` (σ = 16, ρ = 45.92, β = 4.0); đổi `dt` từ 0.004 lên 0.02 rồi 0.0005. Tùy chọn: `rossler_spiral` quét `rho` (c) từ 2.5 đến 5.7.
- **Quy trình:** (1) Chạy `lorenz_classic` đến `Time` đủ lớn (~10–20), ghi `Lyapunov λ`, `Divergence`, `Speed |v|`. (2) Hạ dần `rho` qua 24, 20, 15, 5, quan sát hình dạng vệt và dấu của λ. (3) So sánh `lorenz_wide`. (4) Thử `dt = 0.02` và `dt = 0.0005`.
- **Chỉ số cần ghi:** `Lyapunov λ`, `Divergence`, `Speed |v|`, `Position (x,y,z)`, `Time`.
- **Câu hỏi phân tích:** Vì sao `Divergence = −13.67 < 0` mà hệ vẫn hỗn loạn (`λ > 0`)? `dt = 0.02` gây méo quỹ đạo hay tự reset ra sao?
- **Kết quả kỳ vọng:** `lorenz_classic` có cánh bướm hai múi, `λ ≈ 0.9 > 0`, `Divergence = −σ − 1 − β ≈ −13.67`; hạ `rho < 24.74` thu về điểm cố định với `λ ≤ 0`; `lorenz_wide` rộng và chuyển múi nhanh hơn; `dt = 0.02` làm biến dạng quỹ đạo hoặc kích hoạt tự reset do lỗi cắt cụt bị khuếch đại.
- **Tài liệu:** [`sims-vi/lorenz.md`](sims-vi/lorenz.md)

## 8. Giao thoa sóng và mode riêng (`wave`)
- **Mục tiêu:** Kiểm chứng `λ = c/f` với khoảng cách vân giao thoa và so sánh biên phản xạ với biên hấp thụ.
- **Preset & điều khiển:** `double_slit` (c = 150, f = 1.4, γ = 0.22, `double`, barrier on, absorbing); quét `frequency` = 0.7, 1.4, 2.1, 2.8 Hz và `wave_speed` = 80, 150, 240 tại f = 1.4. `standing_modes` (reflective, γ = 0.02, source none): thử `damping = 0.0` rồi `0.10`, sau đó chuyển `boundary = absorbing`.
- **Quy trình:** (1) Chạy `double_slit`, ghi `Wavelength`, `Peak |u|`, `Wave Energy` và đếm số bó sáng ở biên phải. (2) Lặp lại theo các mức `frequency` và `wave_speed`. (3) Chạy `standing_modes`, so sánh tốc độ suy giảm `Wave Energy` giữa reflective/absorbing và giữa γ = 0.0 với 0.10.
- **Chỉ số cần ghi:** `Frequency`, `Wavelength` (cell), `Peak |u|`, `Wave Energy`, `Obstacle Cells`, `Steps`.
- **Câu hỏi phân tích:** Nhân đôi f tại c = 150 thay đổi số bó vân thế nào so với `d = 0.34h`? Vì sao thành phản xạ giữ mode đứng còn sponge hấp thụ tắt năng lượng nhanh?
- **Kết quả kỳ vọng:** `Wavelength = c/f`; tăng f làm λ ngắn và vân sít nhau hơn; tăng c làm λ dài và bó vân mở rộng. `standing_modes` giữ năng lượng gần như bền khi γ = 0, suy giảm theo `exp(−2γt)` khi γ > 0; biên `absorbing` làm `Wave Energy` và `Peak |u|` tắt nhanh.
- **Tài liệu:** [`sims-vi/wave.md`](sims-vi/wave.md)

## 9. Khe đôi Maxwell FDTD 2D (`maxwell_2d`)
- **Mục tiêu:** Quan sát nhiễu xạ và giao thoa trường điện từ qua hai khe điện môi, so sánh chế độ `cw` và `pulse`.
- **Preset & điều khiển:** `double_slit` (rào tại x = 0.55W, hai khe 5 ô quanh y = 48 ± 8, ε = 20); quét `frequency` = 6.0, 12.0, 18.0, 24.0; đổi `view_mode` qua `ez`, `hy`, `energy`; đổi `source_mode = pulse`. Tùy chọn: `scattering` + chuột phải vẽ vật cản (`epsilon_obs = 8.0`) + chuột trái phóng `Ez = 2.0`.
- **Quy trình:** (1) Chạy `double_slit` ở `cw`, `ez`, ghi `Field Energy` và `Max |Ez|`. (2) Quét `frequency` và đếm số vân sáng phía sau rào. (3) Chuyển `hy`/`energy` và chạy `pulse` để xem gói sóng truyền qua rào và hấp thụ ở viền 4 ô. (4) Vẽ vật cản và quan sát bước sóng co lại trong môi trường ε > 1.
- **Chỉ số cần ghi:** `Field Energy`, `Max |Ez|`, `Steps` (và số vân giao thoa quan sát được).
- **Câu hỏi phân tích:** Vì sao tăng `frequency` làm vân giao thoa sít hơn? Vì sao lớp hấp thụ mềm ×0.985 vẫn để lại đuôi phản xạ nhỏ?
- **Kết quả kỳ vọng:** Hai khe phát ra hai mặt sóng giao thoa phía sau rào; tăng tần số rút ngắn bước sóng và dồn vân sít lại. `hy` vuông pha với `ez`, chế độ `energy` tập trung ở vân cực đại; `pulse` cho gói sóng gọn kèm phản xạ yếu ở biên; trong môi trường ε > 1 sóng chậm lại và bước sóng ngắn hơn.
- **Tài liệu:** [`sims-vi/maxwell_2d.md`](sims-vi/maxwell_2d.md)

## 10. Cộng hưởng quỹ đạo và khe Kirkwood (`orbital_resonance`)
- **Mục tiêu:** Quan sát dọn trống các cộng hưởng mean-motion (3:1, 5:2, 7:3, 2:1) và kiểm tra bẫy Trojan L4.
- **Preset & điều khiển:** `kirkwood` với `asteroids = 600`, `planet_mass = 0.001`, `planet_radius = 2.5`, `trail_length = 80`, `time_scale = 3.0`. Thử `trojan` với `planet_mass = 0.0005` và `0.01`; nhấn chuột trái tại bán kính ~1.8 rồi ~3.8 để dịch quỹ đạo hành tinh.
- **Quy trình:** (1) Chạy `kirkwood` đủ lâu để các vành trống hình thành, ghi `Mean Radius`, `Resonant Fraction`, `Escaped Fraction`. (2) So sánh vị trí khe với các vòng vẽ sẵn `r = R_p / (p/q)^(2/3)`. (3) Chạy `trojan`, đổi `planet_mass` giữa 0.0005 và 0.01, quan sát độ bền đám mây ở 60°. (4) Đổi `planet_radius` và kiểm tra sự dịch chuyển của các khe.
- **Chỉ số cần ghi:** `Mean Radius`, `Resonant Fraction`, `Escaped Fraction`, `Steps`.
- **Câu hỏi phân tích:** Vì sao tiểu hành tinh tại cộng hưởng nhận cú đá lặp lại cùng pha? Thay đổi `planet_radius` dịch khe 3:1 và 2:1 thế nào?
- **Kết quả kỳ vọng:** Các dải trống hình thành gần các vòng cộng hưởng (r ≈ 0.48 R_p cho 3:1, 0.63 R_p cho 2:1, 0.76 R_p cho 3:2); `Resonant Fraction` giảm khi vùng cộng hưởng bị dọn và `Escaped Fraction` tăng do quỹ đạo bị tán xạ. Ở `trojan`, khối lượng hành tinh lớn hơn giữ đám mây L4 chặt hơn quanh 60°.
- **Tài liệu:** [`sims-vi/orbital_resonance.md`](sims-vi/orbital_resonance.md)

## 11. Cân bằng năng lượng và nhiệt hóa chuỗi FPU (`fpu_chain`)
- **Mục tiêu:** Phân biệt trạng thái nhiệt hóa/equipartition với tái hồi và đo ảnh hưởng của lực cản.
- **Preset & điều khiển:** `thermal` (α = 0.25, β = 0.1, nhiễu ngẫu nhiên theo `seed`); thử `seed = 42, 1337, 2024`; tăng phi tuyến `alpha = 1.0, beta = 1.0` trên `recurrence`; chạy `localized_packet` ở `view_mode = energy`; trên `thermal` đặt `damping = 0.005` rồi `0.02`.
- **Quy trình:** (1) Chạy `thermal` với `damping = 0`, ghi `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift`, `Recurrence` theo chu kỳ. (2) So sánh `Recurrence` giữa phi tuyến yếu (`recurrence`) và mạnh (`alpha = 1.0, beta = 1.0`). (3) Quan sát `localized_packet` tách thành các xung khu trú va chạm xuyên qua nhau. (4) Bật `damping = 0.005` và `0.02`, theo dõi thanh năng lượng động/thế (cam/lam).
- **Chỉ số cần ghi:** `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift` (%), `Recurrence`, `Max Displacement`, `Steps`.
- **Câu hỏi phân tích:** Vì sao `Recurrence` gần 0 ở `thermal` nhưng quay về ~1 ở `recurrence`? `damping` rút năng lượng khỏi động năng hay thế năng trước?
- **Kết quả kỳ vọng:** Ở `thermal` với `damping = 0`, `Energy Drift ≈ 0%`, `K` và `U` trao đổi qua lại trong khi `Recurrence` dao động quanh 0 (không tái hồi). Phi tuyến mạnh xóa tái hồi nhanh; `localized_packet` tạo các gói soliton truyền qua nhau; `damping > 0` làm `Total Energy` tắt dần về 0 và chuỗi lắng lại.
- **Tài liệu:** [`sims-vi/fpu_chain.md`](sims-vi/fpu_chain.md), [`fpu-chain-vi.md`](fpu-chain-vi.md)

## 12. Sóng xoắn ốc Belousov–Zhabotinsky (`bz_reaction`)
- **Mục tiêu:** Quan sát hình thành rotor xoắn ốc từ đầu sóng đứt gãy và đo phụ thuộc tốc độ sóng vào `D_u`, `ε`.
- **Preset & điều khiển:** `spiral_wave`, `broken_wave` (chuyển `view_mode = u` và `v`), `target_waves`, `pacemaker`, `turbulence`. Trên `spiral_wave`, tăng `diff_u` lên 0.35 và giảm `epsilon` về 0.01; trên `pacemaker`, tăng `epsilon` lên 0.06 và giảm `feed_rate` xuống 0.04. Tùy chọn: chuột phải phủ `v = 0.8` chặn đầu sóng, chuột trái gieo `u = 1.0`.
- **Quy trình:** (1) Chạy `broken_wave` ở `u` view, quan sát hai đầu tự do cuộn ngược chiều thành hai xoắn ốc. (2) Chạy `spiral_wave` mặc định, ghi `Wave Speed`, `Excited Fraction`, `Mean Inhibitor`; lặp lại với `diff_u = 0.35` và `epsilon = 0.01`. (3) Ở `pacemaker`, thử `epsilon = 0.06`, `feed_rate = 0.04`, theo dõi chu kỳ dao động `Excited Fraction`. (4) Phủ vạch `v = 0.8` cắt ngang sóng để kiểm tra chặn và tái kích thích.
- **Chỉ số cần ghi:** `Excited Fraction`, `Mean Inhibitor`, `Wave Speed`, `Steps`.
- **Câu hỏi phân tích:** Vì sao hai đầu sóng đứt gãy cuộn ngược chiều nhau? `Wave Speed ≈ √(D_u/ε)` tăng/giảm thế nào khi đổi `diff_u` và `epsilon`?
- **Kết quả kỳ vọng:** `broken_wave` tạo hai rotor xoắn ốc đối quay; `spiral_wave` quay đều với `Excited Fraction` dao động tuần hoàn; tăng `diff_u` hoặc giảm `epsilon` làm `Wave Speed` tăng và bước sóng giãn; `pacemaker` phát các vòng mục tiêu đồng tâm, còn vạch `v = 0.8` tạm chặn mặt sóng cho đến khi môi trường hồi phục.
- **Tài liệu:** [`sims-vi/bz_reaction.md`](sims-vi/bz_reaction.md)
