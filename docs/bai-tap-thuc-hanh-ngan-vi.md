# Bài tập thực hành ngắn — Aether Computational Physics Studio

Bộ 10 bài thực hành 20–30 phút dành cho phòng thí nghiệm mô phỏng Aether. Mỗi bài tập trung vào một preset có sẵn: quan sát hành vi định tính, thay đổi đúng một vài tham số điều khiển, và ghi lại chỉ số (metric) hiển thị trên bảng điều khiển để đối chiếu với lý thuyết. Luôn nhấn **Reset** hoặc chọn lại preset trước khi bắt đầu mỗi lượt đo.

---

## Bài 1 — Độ nhạy hỗn loạn của con lắc kép (`double_pendulum`)

- **Mục tiêu**: Phân biệt chế độ gần tuần hoàn với hỗn loạn và quan sát tác động của lực cản.
- **Mô phỏng & Preset**: `double_pendulum` (Con lắc kép hỗn loạn) — preset `periodic_small`, sau đó `chaotic` và `high_energy`.
- **Các bước & điều khiển**:
  1. Chọn `periodic_small` (`theta1 = 0.25 rad`, `theta2 = -0.1 rad`), giữ `damping = 0.0`, chạy ~10 s và ghi `Max Angle`, `Tip Speed`, `Energy`.
  2. Chuyển sang `chaotic` (`theta1 = 2.094 rad ≈ 120°`, `theta2 = 0`), chạy ~10 s; nhấp chuột trái giữa chừng để tạo xung vận tốc góc (`w1 += 1.5`, `w2 -= 1.0`) rồi quan sát.
  3. Trên `high_energy` (`theta1 = 3.05 rad`), tăng `damping` từ `0.0` lên `0.3` và theo dõi `Energy`.
- **Chỉ số cần ghi**: `Energy` (chuẩn hóa `E/|E0|`), `Max Angle`, `Tip Speed`, `Steps`.
- **Kết quả định tính kỳ vọng**: `periodic_small` cho quỹ đạo gần tuần hoàn, `Energy ≈ 1.0` khi không có cản; `chaotic` và `high_energy` có quỹ đạo hỗn loạn lật toàn vòng, xung nhấp chuột làm `Energy` nhảy khỏi 1.0; `damping = 0.3` làm biên độ và `Energy` suy giảm dần.
- **Câu hỏi phản tư**:
  1. Vì sao chỉ một xung vận tốc nhỏ ở giữa chừng lại làm thay đổi hoàn toàn chuỗi lần lật của `chaotic`?
  2. Khi tăng `damping`, `Energy` giảm nhanh hơn ở vùng góc lớn hay nhỏ? Giải thích bằng công của lực cản.

---

## Bài 2 — Chuyển pha trong hệ hút Lorenz (`lorenz`)

- **Mục tiêu**: Nhận biết điểm chuyển từ điểm cố định / chu trình giới hạn sang hỗn loạn và ý nghĩa của số mũ Lyapunov.
- **Mô phỏng & Preset**: `lorenz` (Strange Attractors) — preset `lorenz_classic` (`sigma = 10, rho = 28, beta = 8/3`).
- **Các bước & điều khiển**:
  1. Chạy `lorenz_classic` (~10 s), quan sát hai cánh bướm và ghi `Lyapunov λ`, `Divergence`, `Speed |v|`.
  2. Giảm `rho` lần lượt xuống `10.0` và `0.5` (giữ `sigma = 10, beta = 2.67`), mỗi mức chờ hệ ổn định và ghi lại `Position` cùng `Lyapunov λ`.
  3. Chuyển `attractor` sang `rossler` (`rossler_spiral`), rồi tăng `rho` (tương ứng `c`) từ `2.0` lên `6.0` để quan sát nhân đôi chu kỳ.
- **Chỉ số cần ghi**: `Position (x, y, z)`, `Divergence`, `Lyapunov λ`, `Time`.
- **Kết quả định tính kỳ vọng**: Ở `rho = 28`, `Lyapunov λ > 0` và quỹ đạo chuyển cánh bất định; `Divergence` âm (co thể tích pha); khi `rho` giảm xuống 10 hoặc 0.5, chuyển động thu về điểm cố định, `λ → 0`. Với Rössler, `c` tăng dần tạo chu trình giới hạn rồi bước vào dải hỗn loạn.
- **Câu hỏi phản tư**:
  1. `Divergence` âm trên cả hai cánh bướm có mâu thuẫn với tính hỗn loạn không? Vì sao?
  2. Ở Rössler, dấu hiệu hình ảnh nào báo trước sự chuyển từ chu kỳ đơn sang hỗn loạn?

---

## Bài 3 — Mạng kiếm ăn và tránh hóa chất ở nấm nhầy (`slime_mold`)

- **Mục tiêu**: Quan sát sự hình thành mạng mạch ưu tiên nối các nguồn thức ăn và phản ứng tránh muối.
- **Mô phỏng & Preset**: `slime_mold` (Physarum polycephalum) — preset `foraging_network`, sau đó `chemotaxis`.
- **Các bước & điều khiển**:
  1. Chạy `foraging_network` (chế độ `foraging`, 3 cụm thức ăn quanh tâm) trong ~20–30 s, ghi `Food Reached`, `Active Veins`, `Trail Mass`.
  2. Thử đổi `sensor_offset` từ `9.0` xuống `4.0` (hoặc `turn_angle_deg` từ `45°` lên `70°`), chạy lại và so sánh mạng mạch.
  3. Chuyển sang preset `chemotaxis` (có rào cản chất đẩy dọc giữa `x = GW/2`); dùng chuột phải kéo thêm vệt muối/repellent cản đường, rồi chuột trái đặt thêm thức ăn để dẫn mạng vòng qua.
- **Chỉ số cần ghi**: `Trail Mass`, `Food Reached`, `Active Veins`, `Steps`.
- **Kết quả định tính kỳ vọng**: Mạng nối liền các búi thức ăn với ít nhánh thừa; tăng độ rộng/kích thước cảm biến làm mạch thô hơn hoặc phân nhánh khác; vệt muối khiến agent bẻ hướng vòng sang lối khác thay vì xuyên qua.
- **Câu hỏi phản tư**:
  1. Vì sao các nhánh không có luồng chức năng lại teo dần khi `decay` và `diffusion` hoạt động?
  2. Chế độ `maze` dùng phương trình Tero–Nakagaki (`dD/dt = |Q|^γ - μD`) khác gì cơ chế đa tác nhân ở `foraging`?

---

## Bài 4 — Dao động phi tuyến và tái hiện Fermi trong chuỗi FPU (`fpu_chain`)

- **Mục tiêu**: Quan sát chia sẻ năng lượng giữa các mode và hiện tượng tái hiện (recurrence) của Fermi.
- **Mô phỏng & Preset**: `fpu_chain` (FPU Nonlinear Chain) — preset `alpha_chain` (`alpha = 0.25, beta = 0.0`), rồi `beta_chain` và `thermal`.
- **Các bước & điều khiển**:
  1. Chạy `alpha_chain` (mode sin cơ bản) và theo dõi `Recurrence`; chuyển `view_mode` qua `displacement`, `velocity`, `energy` để thấy năng lượng lan ra các mode.
  2. Chuyển sang `beta_chain` (`alpha = 0.0, beta = 0.3`) và so sánh thời gian để `Recurrence` chạm đáy và quay lại.
  3. Chọn `thermal`, tăng `damping` từ `0.0` lên `0.02` và ghi `Total Energy`, `Energy Drift`.
- **Chỉ số cần ghi**: `Recurrence`, `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift (%)`.
- **Kết quả định tính kỳ vọng**: `alpha_chain` có `Recurrence` giảm sâu rồi quay về gần `1.0` (tái hiện Fermi); với `damping = 0.0`, `Energy Drift` nhỏ; bật `damping = 0.02` làm `Total Energy` tụt đơn điệu và `Recurrence` mất tính tái hiện.
- **Câu hỏi phản tư**:
  1. Tại sao chuỗi FPU không đạt cân bằng nhiệt (equipartition) ngay như mô hình nhiệt động đơn giản dự đoán?
  2. Số hạng bậc bốn `beta` ảnh hưởng thế nào đến tốc độ tán năng lượng so với số hạng bậc hai `alpha`?

---

## Bài 5 — Lan truyền cầu và pha loãng trong bước sóng lượng tử rời rạc (`quantum_walk`)

- **Mục tiêu**: So sánh lan truyền ballistic `σ ~ t` với khuếch tán `σ ~ √t` khi có decoherence.
- **Mô phỏng & Preset**: `quantum_walk` (Discrete Quantum Walk) — preset `hadamard_ballistic`, rồi `decoherent` và `localized`.
- **Các bước & điều khiển**:
  1. Chạy `hadamard_ballistic` (`coin_angle = π/4`, `decoherence = 0`), ghi `Spread (σ)` tại hai mốc `Steps` khác nhau (ví dụ khoảng 60 và 120 bước) và kiểm tra `Norm`.
  2. Chuyển sang `decoherent` (`decoherence = 0.12`), đo `Spread (σ)` ở cùng các mốc `Steps` và so sánh tốc độ tăng.
  3. Thử `localized` (`coin_angle = 0.001`), rồi tăng `initial_width` lên `8.0` (`wide_packet`); chuyển `view_mode = phase` để quan sát pha.
- **Chỉ số cần ghi**: `Spread (σ)`, `Mean Position`, `Norm`, `Peak Probability`, `Inverse IPR`, `Steps`.
- **Kết quả định tính kỳ vọng**: Khi không có decoherence, hai biên lan đều với `σ` tăng gần tuyến tính theo số bước (ballistic) và `Norm ≈ 1.0`; khi `decoherence = 0.12`, biên nhòe và `σ` tăng chậm theo `√t`; `coin_angle ≈ 0` giữ xác suất kẹt gần tâm (`σ` nhỏ).
- **Câu hỏi phản tư**:
  1. Vì sao giao thoa lượng tử cho tốc độ lan nhanh hơn bước ngẫu nhiên cổ điển cùng số bước?
  2. `Peak Probability` và `Inverse IPR` thay đổi thế nào khi bật decoherence? Liên hệ với độ mất tập trung của hàm sóng.

---

## Bài 6 — Nhiễu xạ khe đôi và hội tụ điện môi trong Maxwell 2D (`maxwell_2d`)

- **Mục tiêu**: Quan sát quan hệ giữa tần số nguồn và khoảng vân, cùng vai trò của hằng số điện môi `εr`.
- **Mô phỏng & Preset**: `maxwell_2d` (2D Maxwell FDTD) — preset `double_slit`, sau đó `lens`.
- **Các bước & điều khiển**:
  1. Ở `double_slit`, giữ `source_mode = cw`, `view_mode = ez`; chạy ở `frequency = 6.0`, ghi `Field Energy`, `Max |Ez|` và số vân giao thoa quan sát được phía sau rào.
  2. Tăng `frequency` lên `12.0` rồi `24.0`, chờ trường ổn định, ghi lại các chỉ số và đếm khoảng cách vân.
  3. Chuyển sang `lens` (`epsilon_obs = 6.0`, `source_mode = pulse`), dùng chuột phải kéo tạo thấu kính lồi rồi phóng xung từ trái sang; thử thêm chế độ xem `hy` và `energy`.
- **Chỉ số cần ghi**: `Field Energy` (trung bình `Ez²`), `Max |Ez|`, `Steps`; ghi định tính khoảng vân.
- **Kết quả định tính kỳ vọng**: Tăng `frequency` làm bước sóng ngắn lại nên các vân sáng–tối sít nhau hơn; thấu kính lồi `εr = 6.0` làm chậm pha cục bộ và hội tụ mặt sóng về tiêu điểm, khác hẳn tấm phẳng không làm hội tụ.
- **Câu hỏi phản tư**:
  1. Vì sao vật liệu có `εr > 1` làm chậm vận tốc pha (`v = c/√εr`) và uốn cong tia sóng theo định luật Snell?
  2. Khi tăng `frequency`, vì sao cần đợi lâu hơn mới thấy mẫu giao thoa ổn định?

---

## Bài 7 — Chuyển pha sắt từ–thuận từ trong mô hình Ising (`ising`)

- **Mục tiêu**: Xác định vùng nhiệt độ tới hạn `Tc ≈ 2.269 J/kB` qua sự biến mất của từ hóa tự phát.
- **Mô phỏng & Preset**: `ising` (Ising Model 2D) — preset `ferromagnetic` (`T = 1.2, H = 0.05`), sau đó `critical` (`T = 2.269`) và `paramagnetic` (`T = 4.5`).
- **Các bước & điều khiển**:
  1. Chạy `ferromagnetic`, ghi `Magnetization`, `|Magnetization|`, `Energy / spin`, `Domain walls`.
  2. Dùng con lăn chuột (hoặc chỉnh `temperature` từng bước `1.2 → 1.8 → 2.269 → 2.8 → 4.5`), mỗi mức chờ vài giây và ghi lại `|Magnetization|` và `Domain walls`.
  3. Chuyển sang `critical` và tăng `sweep_speed` lên `24` để quan sát dao động mạnh của `Magnetization`; thử `domain_wall` với `field = 0.0` rồi `+0.3`.
- **Chỉ số cần ghi**: `Magnetization`, `|Magnetization|`, `Energy / spin`, `Domain walls (%)`.
- **Kết quả định tính kỳ vọng**: Ở `T = 1.2`, `|Magnetization| ≈ 1`, `Domain walls` thấp; quanh `T = 2.269`, biên miền tăng vọt và `|m|` dao động lớn quanh 0; ở `T = 4.5`, `|Magnetization| ≈ 0`, cấu hình vô trật tự. Đặt `field = +0.3` làm vách miền dịch chuyển để mở rộng vùng `+1`.
- **Câu hỏi phản tư**:
  1. Vì sao ở `critical` giá trị `|Magnetization|` lại dao động mạnh dù đã chạy nhiều sweep?
  2. Trường ngoài `H ≠ 0` phá vỡ đối xứng `±1` như thế nào, và điều đó thể hiện ra sao ở preset `domain_wall`?

---

## Bài 8 — Ngưỡng đối lưu và cuộn nhiệt trong Rayleigh–Bénard (`rayleigh_benard`)

- **Mục tiêu**: Tìm ngưỡng mất ổn định `Ra_c ≈ 1708` và so sánh cuộn đối lưu với plume rối.
- **Mô phỏng & Preset**: `rayleigh_benard` (Rayleigh–Bénard Convection) — preset `conduction` (`Ra = 1000`), `onset` (`Ra = 1800`), `rolls` (`Ra = 8000`), `turbulent` (`Ra = 40000`).
- **Các bước & điều khiển**:
  1. Chạy `conduction` ở `view_mode = temp`, ghi `Kinetic Energy`, `Max Speed`, `Nusselt Number`.
  2. Chuyển sang `onset` (`Ra = 1800`) và `rolls` (`Ra = 8000`), ghi lại cùng các chỉ số; đổi `view_mode = vorticity` để thấy cặp xoáy ngược chiều.
  3. Chạy `turbulent` (`Ra = 40000, viscosity = 0.05, diffusion = 0.08`); thử nhấp chuột trái (điểm nóng) hoặc chuột phải (điểm lạnh) giữa miền và quan sát vùng xoáy mới.
- **Chỉ số cần ghi**: `Kinetic Energy`, `Max Speed`, `Nusselt Number`, `Steps`.
- **Kết quả định tính kỳ vọng**: `conduction` gần như đứng yên (`Kinetic Energy ≈ 0`, đẳng nhiệt ngang); `onset` bắt đầu xuất hiện cuộn yếu; `rolls` tạo các ô đối lưu ổn định với `Kinetic Energy` và `Nusselt Number` tăng rõ; `turbulent` chuyển sang plume hỗn loạn, biến động mạnh.
- **Câu hỏi phản tư**:
  1. Tại sao `Nusselt Number` tăng khi `Ra` vượt ngưỡng `1708` dù nhiệt độ hai biên cố định?
  2. Giảm `viscosity` và `diffusion` ở cùng `Ra` sẽ làm cấu trúc dòng chảy thay đổi ra sao?

---

## Bài 9 — Cộng hưởng quỹ đạo và khoảng trống Kirkwood (`orbital_resonance`)

- **Mục tiêu**: Quan sát cơ chế dọn sạch cộng hưởng (khoảng trống Kirkwood) và bẫy thiên thể Trojan tại `L4`.
- **Mô phỏng & Preset**: `orbital_resonance` (Orbital Resonances) — preset `kirkwood`, sau đó `trojan` và `plutinos`.
- **Các bước & điều khiển**:
  1. Chạy `kirkwood` với `planet_mass = 0.001` (mặc định), `planet_radius = 2.5`, ghi `Mean Radius`, `Resonant Fraction`, `Steps`.
  2. Tăng `planet_mass` lên `0.005` rồi `0.01` (chờ đủ vòng quỹ đạo) và so sánh độ rộng khoảng trống cộng hưởng.
  3. Chuyển sang `trojan` (quanh `L4`, `60°` đi trước hành tinh) rồi `plutinos` (`r ≈ 3.9`, cộng hưởng 3:2); thử nhấp chuột trái ở bán kính khác để đặt lại `planet_radius`.
- **Chỉ số cần ghi**: `Mean Radius`, `Resonant Fraction` (2:1, 3:1, 3:2), `Steps`.
- **Kết quả định tính kỳ vọng**: Tăng `planet_mass` làm các vành đai tại cộng hưởng thưa hẳn và `Resonant Fraction` giảm khi tiểu hành tinh bị đẩy khỏi cộng hưởng; cụm `trojan` dao động thư giãn quanh `L4` và mất ổn định nếu khối lượng hành tinh quá lớn; `plutinos` co cụm quanh `r ≈ 3.9`.
- **Câu hỏi phản tư**:
  1. Vì sao các tiểu hành tinh tại cộng hưởng `2:1`, `3:1` dễ bị kích thích lệch tâm hơn vùng không cộng hưởng?
  2. Khi thay đổi `planet_radius`, bán kính cộng hưởng 3:2 thay đổi theo tỉ lệ nào?

---

## Bài 10 — Động lượng nhóm, tán sắc và xuyên hầm lượng tử (`quantum`)

- **Mục tiêu**: Kiểm chứng vận tốc nhóm `v = ħk/m`, sự loe rộng gói sóng và hiệu ứng xuyên hầm.
- **Mô phỏng & Preset**: `quantum` (Quantum Wave Packet 2D) — preset `free_packet`, sau đó `barrier` (`V0 = 3`, `kx = 3.2`).
- **Các bước & điều khiển**:
  1. Chạy `free_packet` (`ħ = 0.5, m = 1.0, kx = 3.0, dt = 0.02`), ghi `Centroid`, `Width σ`, `Norm ⟨ψ|ψ⟩`, `Energy ⟨H⟩` tại vài thời điểm khi gói di chuyển sang phải.
  2. Đổi `color_mode` sang `phase` và `real` để quan sát mặt sóng; thử giảm `hbar` xuống `0.25` rồi so sánh tốc độ `Centroid`.
  3. Chuyển sang `barrier` (`V0 = 3`, `potential_strength = 1.0`), giảm `potential_strength` hoặc tăng `barrier_height` lên `6.0` và quan sát phần gói bị phản xạ so với phần truyền qua bên phải.
- **Chỉ số cần ghi**: `Norm ⟨ψ|ψ⟩`, `Energy ⟨H⟩`, `Kinetic E`, `Potential E`, `Centroid`, `Width σ`.
- **Kết quả định tính kỳ vọng**: Trong `free_packet`, `Norm` giữ `≈ 1.0`, `Centroid` tiến theo tốc độ nhóm `vx = ħkx/m = 1.5` (với `ħ = 0.5, kx = 3, m = 1`), `Width σ` tăng dần do tán sắc; ở `barrier`, khi `⟨H⟩ < V0` vẫn thấy phần gói nhỏ xuyên sang phải.
- **Câu hỏi phản tư**:
  1. Vì sao gói sóng tự do ngày càng loe rộng dù `Energy ⟨H⟩` được bảo toàn?
  2. Khi tăng `barrier_height` `V0`, tỉ lệ phần sóng phản xạ và phần xuyên hầm thay đổi thế nào? Liên hệ với bước sóng de Broglie.
